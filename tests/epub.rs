use std::io::{Cursor, Read, Write};
use tempfile::NamedTempFile;
use x2md::{
    ConversionError, FileFormat::Epub, Ocr, OcrMode, Source, convert, convert_to, iter_markdown,
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const FIRST: &str =
    r#"<item id="first" href="../Text/z%20first.xhtml" media-type="application/xhtml+xml"/>"#;
const SECOND: &str =
    r#"<item id="second" href="../Text/a-second.xhtml" media-type="application/xhtml+xml"/>"#;
const CONTAINER: &str = r#"<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0">
    <rootfiles><rootfile full-path="OPS/book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

fn book(manifest: &str, spine: &str, chapters: &[(&str, &[u8])]) -> Vec<u8> {
    let package = format!(
        r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
        <metadata/><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, content) in [
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("OPS/book.opf", package.as_bytes()),
    ]
    .into_iter()
    .chain(chapters.iter().copied())
    {
        zip.start_file(name, options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn converts_chapters_in_spine_order_from_each_source() {
    let bytes = book(
        &format!("{SECOND}{FIRST}"),
        r#"<itemref idref="first"/><itemref idref="second" linear="no"/>"#,
        &[
            ("Text/a-second.xhtml", br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><h2 id="note">Second chapter</h2><p>The sequel.</p></body></html>"#),
            ("Text/z first.xhtml", br#"<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Hidden title</title></head><body><h1>First chapter</h1><p>The <em>first</em> piece. <a href="a-second.xhtml#note">Note</a></p></body></html>"#),
        ],
    );
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(&bytes).unwrap();
    let mut reader = bytes[..20].chain(&bytes[20..]);
    let expected = "# First chapter\n\nThe *first* piece. [Note](a-second.xhtml#note)\n\n## Second chapter\n\nThe sequel.\n";
    for input in [
        file.path().into(),
        bytes.as_slice().into(),
        Source::Reader(&mut reader),
    ] {
        let document = convert(input, Epub, Ocr::default()).unwrap();
        assert_eq!(document.markdown, expected);
        assert_eq!(document.report.source_format, Epub);
        assert!(document.report.warnings.is_empty());
    }
    let mut output = Vec::new();
    convert_to(file.path(), Epub, Ocr::default(), &mut output).unwrap();
    assert_eq!(output, expected.as_bytes());
}

#[test]
fn keeps_xhtml_content_after_self_closing_style_and_script_elements() {
    let bytes = book(
        FIRST,
        r#"<itemref idref="first"/>"#,
        &[(
            "Text/z first.xhtml",
            br#"<?xml version="1.0"?>
<!DOCTYPE html SYSTEM "https://example.invalid/xhtml.dtd">
<html xmlns="http://www.w3.org/1999/xhtml">
<head><style/><title>Hidden title</title></head>
<body><script/><h1>Chapter</h1><p>The <em>paragraph</em>.</p></body>
</html>"#,
        )],
    );
    let document = convert(bytes.as_slice(), Epub, Ocr::default()).unwrap();
    assert_eq!(document.markdown, "# Chapter\n\nThe *paragraph*.\n");
    assert!(document.report.warnings.is_empty());
}

#[test]
fn matches_chapter_media_types_without_case_and_keeps_html_recovery() {
    let manifest = format!(
        "{}{}",
        FIRST.replace("application/xhtml+xml", "application/XHTML+XML"),
        SECOND.replace("application/xhtml+xml", "Text/HTML"),
    );
    let bytes = book(
        &manifest,
        r#"<itemref idref="first"/><itemref idref="second"/>"#,
        &[
            ("Text/z first.xhtml", b"<p>XHTML chapter.</p>"),
            ("Text/a-second.xhtml", b"<p>HTML chapter.<p>Still readable."),
        ],
    );
    let document = convert(bytes.as_slice(), Epub, Ocr::default()).unwrap();
    assert_eq!(
        document.markdown,
        "XHTML chapter.\n\nHTML chapter.\n\nStill readable.\n"
    );
    assert!(document.report.warnings.is_empty());
}

#[test]
fn resolves_a_long_percent_encoded_href_to_the_shorter_zip_path() {
    let href = format!(
        "{}chapter.xhtml",
        format!("{}/", "%D1%8F".repeat(105)).repeat(7)
    );
    let path = format!(
        "OPS/{}chapter.xhtml",
        format!("{}/", "\u{44f}".repeat(105)).repeat(7)
    );
    assert_eq!((href.len(), path.len()), (4_430, 1_494));
    let bytes = book(
        &format!(r#"<item id="first" href="{href}" media-type="application/xhtml+xml"/>"#),
        r#"<itemref idref="first"/>"#,
        &[(&path, b"<h1>Chapter at the decoded path</h1>")],
    );
    let document = convert(bytes.as_slice(), Epub, Ocr::default()).unwrap();
    assert_eq!(document.markdown, "# Chapter at the decoded path\n");
    assert!(document.report.warnings.is_empty());
}

#[test]
fn yields_chapters_separately_and_warns_for_a_missing_chapter() {
    let bytes = book(
        &format!(
            r#"{FIRST}{SECOND}<item id="missing" href="private.xhtml" media-type="application/xhtml+xml"/>"#
        ),
        r#"<itemref idref="first"/><itemref idref="missing"/><itemref idref="second"/>"#,
        &[
            ("Text/z first.xhtml", b"<p>Start</p>"),
            ("Text/a-second.xhtml", b"<p>Finish</p>"),
        ],
    );
    let mut chunks = iter_markdown(bytes.as_slice(), Epub, Ocr::default()).unwrap();
    assert_eq!(chunks.next().unwrap().unwrap().markdown, "Start\n");
    let skipped = chunks.next().unwrap().unwrap();
    assert!(skipped.markdown.is_empty());
    let [warning] = skipped.warnings.as_slice() else {
        panic!("expected a chapter warning")
    };
    assert_eq!(warning.code, "epub_skipped_chapter");
    assert!(warning.message.contains("entry 2") && !warning.message.contains("private"));
    assert_eq!(chunks.next().unwrap().unwrap().markdown, "\nFinish\n");
    assert!(chunks.next().is_none());
    let document = convert(bytes.as_slice(), Epub, Ocr::default()).unwrap();
    assert_eq!(document.markdown, "Start\n\nFinish\n");
    assert_eq!(document.report.warnings, skipped.warnings);
}

#[test]
fn distinguishes_unreadable_chapters_from_a_valid_empty_book() {
    let manifest = format!("{FIRST}{SECOND}");
    let spine = r#"<itemref idref="first"/><itemref idref="second"/>"#;
    for chapter in [b"<p>\xff</p>".as_slice(), b"<p>Not closed"] {
        let bytes = book(&manifest, spine, &[("Text/a-second.xhtml", chapter)]);
        assert!(matches!(convert(bytes.as_slice(), Epub, Ocr::default()),
            Err(ConversionError::InvalidDocument(reason)) if reason.contains("No EPUB spine chapter")));
    }

    let bytes = book(
        &manifest,
        spine,
        &[
            ("Text/z first.xhtml", b"<html><body/></html>"),
            (
                "Text/a-second.xhtml",
                b"<html><head><title>Empty</title></head><body></body></html>",
            ),
        ],
    );
    let document = convert(bytes.as_slice(), Epub, Ocr::default()).unwrap();
    assert!(document.markdown.is_empty() && document.report.warnings.is_empty());
}

#[test]
fn rejects_external_or_escaping_spine_urls() {
    let bytes = book(
        r#"<item id="outside" href="../%2e%2e/secret.xhtml" media-type="application/xhtml+xml"/>
           <item id="remote" href="https://example.invalid/remote.xhtml" media-type="application/xhtml+xml"/>
           <item id="encoded" href="..%2fchapter.xhtml" media-type="application/xhtml+xml"/>"#,
        r#"<itemref idref="outside"/><itemref idref="remote"/><itemref idref="encoded"/>"#,
        &[
            ("secret.xhtml", b"Secret"),
            ("chapter.xhtml", b"Chapter"),
            ("remote.xhtml", b"Remote"),
        ],
    );
    let mut output = Vec::new();
    assert!(
        matches!(convert_to(bytes.as_slice(), Epub, Ocr::default(), &mut output),
        Err(ConversionError::InvalidDocument(reason)) if reason.contains("No EPUB spine chapter"))
    );
    assert!(output.is_empty());
}

#[test]
fn rejects_bad_packages_and_forced_ocr_and_preserves_read_errors() {
    let bytes = book(&format!("{FIRST}{FIRST}"), "", &[]);
    for (input, message) in [
        (b"not a zip".as_slice(), "ZIP archive"),
        (bytes.as_slice(), "manifest"),
    ] {
        assert!(
            matches!(convert(input, Epub, Ocr::default()), Err(ConversionError::InvalidDocument(reason)) if reason.contains(message))
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing.epub");
    let force = Ocr {
        mode: OcrMode::Force,
        ..Ocr::default()
    };
    assert!(matches!(
        convert(&path, Epub, force),
        Err(ConversionError::UnsupportedOcrMode {
            format: Epub,
            mode: OcrMode::Force
        })
    ));
    assert!(
        matches!(convert(&path, Epub, Ocr::default()), Err(ConversionError::Read(e)) if e.kind() == std::io::ErrorKind::NotFound)
    );
}

#[test]
fn html_content_selection_does_not_remove_epub_chapter_content() {
    use x2md::{ConversionOptions, HtmlContent};

    for media_type in ["text/html", "application/xhtml+xml"] {
        let manifest =
            format!(r#"<item id="first" href="chapter.html" media-type="{media_type}"/>"#);
        let bytes = book(
            &manifest,
            r#"<itemref idref="first"/>"#,
            &[(
                "OPS/chapter.html",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body>
                <nav>Chapter navigation</nav><main><p>Chapter body.</p></main>
                <footer>Chapter notes</footer></body></html>"#,
            )],
        );
        let options = ConversionOptions {
            html_content: HtmlContent::Main,
            ..Default::default()
        };
        let document = convert(bytes.as_slice(), Epub, options).unwrap();
        let original = convert(bytes.as_slice(), Epub, Ocr::default()).unwrap();

        assert_eq!(document.markdown, original.markdown);
        assert!(document.markdown.contains("Chapter navigation"));
        assert!(document.markdown.contains("Chapter notes"));
        assert!(document.report.warnings.is_empty());
    }
}
