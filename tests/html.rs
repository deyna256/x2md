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
