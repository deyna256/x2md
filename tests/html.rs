use std::io::{self, Read, Write};
use tempfile::NamedTempFile;
use x2md::{ConversionError, FileFormat, Ocr, OcrMode, Source, convert};

#[test]
fn converts_a_local_html_page_and_ignores_scripts_and_styles() {
    let html = r#"<!doctype html><html><head><title>Page title</title>
        <style>.item { color: blue; }</style></head><body>
        <h2>Guide</h2><script>secret()</script><style>alsoHidden {}</style>
        <ul><li>First<li>Read <a href="../manual.html?lang=en&amp;view=full">manual</a></ul>
        <p>Keep &lt;tags&gt; as text.</p></body></html>"#;
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(html.as_bytes()).unwrap();
    let mut reader = html.as_bytes();
    for source in [
        file.path().into(),
        html.as_bytes().into(),
        Source::Reader(&mut reader),
    ] {
        let doc = convert(source, FileFormat::Html, Ocr::default()).unwrap();
        assert_eq!(
            doc.markdown,
            "## Guide\n\n*   First\n*   Read [manual](../manual.html?lang=en\\&view=full)\n\nKeep \\<tags> as text.\n"
        );
        assert_eq!(doc.report.source_format, FileFormat::Html);
    }
}

#[test]
fn keeps_a_literal_bang_before_an_anchor_and_omits_unsafe_targets() {
    let html = br#"<p><span>!</span><a href="/manual">Manual</a> <a href="jav&#x61;script:bad()">Keep text</a></p>
        <p><img src="data:invalid" alt="Hidden image"><img src="manual.png" alt="Cover"></p>"#;
    let doc = convert(html.as_slice(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "\\![Manual](/manual) Keep text\n\n![Cover](manual.png)\n"
    );
}

#[test]
fn resolves_links_and_images_against_the_first_base_with_an_href() {
    let html = br##"<!DOCTYPE html><head><base target="_self">
        <base href=" https://docs.example.org/v2/ "><base href="https://ignored.example/">
        </head><p>!<a href="../guide.html?view=full&amp;lang=en">A <em>guide</em></a>
        <a href="#notes">Notes</a> <a href="//static.example/a">CDN</a></p>
        <p><img src="fig.png" alt="Figure [1]" title="Quoted &quot;caption&quot;"></p>"##;
    let doc = convert(html.as_slice(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        concat!(
            "\\![A *guide*](https://docs.example.org/guide.html?view=full\\&lang=en) ",
            "[Notes](https://docs.example.org/v2/#notes) [CDN](https://static.example/a)\n\n",
            "![Figure \\[1\\]](https://docs.example.org/v2/fig.png \"Quoted \\\"caption\\\"\")\n",
        ),
    );

    let unusable = br#"<base href="javascript:bad"><base href="https://ignored.example/">
        <p><a href="page.html">Local</a></p>"#;
    let doc = convert(unusable.as_slice(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(doc.markdown, "[Local](page.html)\n");
}

#[test]
fn trims_url_whitespace_but_rejects_embedded_controls() {
    let html = b"<p><a href=\"\n\t https://example.org/a \r\n\">Guide</a> \
        <a href=\"https://example.org/a&#10;b\">No link</a></p>\n\
        <p><img src=\"\n figure.png \t\" alt=\"Figure\"></p>";
    let doc = convert(html.as_slice(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "[Guide](https://example.org/a) No link\n\n![Figure](figure.png)\n"
    );
}

#[test]
fn bounds_growth_from_reusing_a_large_base_url() {
    let path = "long".repeat(128 << 10);
    let links = r#"<a href="here">Link</a> "#.repeat(65);
    let html = format!(r#"<base href="https://example.org/{path}/">{links}"#);
    assert!(matches!(
        convert(html.as_bytes(), FileFormat::Html, Ocr::default()),
        Err(ConversionError::InvalidDocument(reason)) if reason.contains("link") && reason.contains("32 MiB"),
    ));
}

#[test]
fn keeps_bare_pre_indentation_in_a_fenced_code_block() {
    let html = b"<p>Before</p><pre>one\n    <i>two</i>\n<strong>three</strong></pre><p>After</p>";
    let doc = convert(html.as_slice(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "Before\n\n```\none\n    two\nthree\n```\n\nAfter\n"
    );
}

#[test]
fn does_not_pad_short_table_cells_to_the_longest_cell() {
    let html = b"<table><tr><th>Label</th><th>Note</th></tr>\
        <tr><td>A</td><td>A long delivery note</td></tr><tr><td>B</td><td>Short</td></tr></table>";
    let doc = convert(html.as_slice(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "| Label | Note |\n| - | - |\n| A | A long delivery note |\n| B | Short |\n"
    );
}

#[test]
fn accepts_the_padded_table_cell_limit_and_rejects_one_more_row() {
    let header = "<th>H</th>".repeat(1000);
    let rows = "<tr><td>x</td></tr>".repeat(499);
    let html = format!(
        "<table><thead><tr>{header}</tr></thead>\
        <tbody>{rows}</tbody><tfoot>{rows}</tfoot></table>"
    );
    let doc = convert(html.as_bytes(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(doc.markdown.lines().count(), 1000);
    assert_eq!(doc.markdown.matches('x').count(), 998);

    let html = html.replace("</table>", "<tr><td>Overflow</td></tr></table>");
    assert!(matches!(
        convert(html.as_bytes(), FileFormat::Html, Ocr::default()),
        Err(ConversionError::InvalidDocument(reason)) if reason.contains("table") && reason.contains("1,000,000"),
    ));
}

#[test]
fn shares_the_cell_limit_across_tables() {
    let header = "<th>H</th>".repeat(1000);
    let rows = "<tr><td>x</td></tr>".repeat(498);
    let table = format!("<table><tr>{header}</tr>{rows}</table>");
    let html = table.repeat(2);
    let doc = convert(html.as_bytes(), FileFormat::Html, Ocr::default()).unwrap();
    assert_eq!(doc.markdown.matches('x').count(), 996);

    let html = format!("{html}<table><tr><th>Overflow</th></tr></table>");
    assert!(matches!(
        convert(html.as_bytes(), FileFormat::Html, Ocr::default()),
        Err(ConversionError::InvalidDocument(reason)) if reason.contains("table"),
    ));
}

#[test]
fn counts_nested_table_dimensions_separately() {
    let header = "<th>H</th>".repeat(1000);
    let rows = "<tr><td>x</td></tr>".repeat(498);
    let html = format!(
        "<table><tr><th>Outer</th></tr><tr><td>\
        <table><tr>{header}</tr>{rows}</table>Tail</td></tr></table>"
    );
    let doc = convert(html.as_bytes(), FileFormat::Html, Ocr::default()).unwrap();
    assert!(doc.markdown.contains("Outer") && doc.markdown.contains("Tail"));
    assert_eq!(doc.markdown.matches('x').count(), 498);
}

#[test]
fn rejects_invalid_text_and_excessive_nesting() {
    let invalid = convert(b"<p>\xff</p>".as_slice(), FileFormat::Html, Ocr::default()).unwrap_err();
    assert!(
        matches!(invalid, ConversionError::InvalidDocument(reason) if reason.contains("byte 3"))
    );
    let null = convert(b"<p>a\0b</p>".as_slice(), FileFormat::Html, Ocr::default()).unwrap_err();
    assert!(matches!(null, ConversionError::InvalidDocument(reason) if reason.contains("null")));
    let deep = "<div>".repeat(200);
    let err = convert(deep.as_bytes(), FileFormat::Html, Ocr::default()).unwrap_err();
    assert!(matches!(err, ConversionError::InvalidDocument(reason) if reason.contains("nesting")));
}

#[test]
fn rejects_forced_ocr_before_reading_and_preserves_io_errors() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }
    let forced = Ocr {
        mode: OcrMode::Force,
        ..Ocr::default()
    };
    assert!(matches!(
        convert(Source::Reader(&mut Broken), FileFormat::Html, forced),
        Err(ConversionError::UnsupportedOcrMode {
            format: FileFormat::Html,
            mode: OcrMode::Force
        }),
    ));
    assert!(matches!(
        convert(Source::Reader(&mut Broken), FileFormat::Html, Ocr::default()),
        Err(ConversionError::Read(e)) if e.kind() == io::ErrorKind::ConnectionReset,
    ));
}

#[test]
fn limits_bytes_read_from_a_large_page() {
    let mut input = io::repeat(b'x');
    assert!(matches!(
        convert(Source::Reader(&mut input), FileFormat::Html, Ocr::default()),
        Err(ConversionError::InvalidDocument(reason)) if reason.contains("8 MiB"),
    ));
}
