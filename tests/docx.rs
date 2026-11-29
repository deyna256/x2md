use std::io::{self, Cursor, Read, Write};
use tempfile::{NamedTempFile, tempdir};
use x2md::{ConversionError, FileFormat, Ocr, OcrMode, Source, convert, convert_to};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const MAIN: &str = "word/document.xml";
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const M: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
const RELS: &str = "word/_rels/document.xml.rels";
const PACKAGE_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

fn zip(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for &(name, text) in parts {
        zip.start_file(name, options).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn docx(body: &str, parts: &[(&str, &str)]) -> Vec<u8> {
    let document = format!(
        r#"<w:document xmlns:w="{W}" xmlns:r="{R}" xmlns:m="{M}"><w:body>{body}</w:body></w:document>"#
    );
    let mut entries = vec![(MAIN, document.as_str())];
    entries.extend_from_slice(parts);
    zip(&entries)
}

fn links(target: &str) -> String {
    format!(
        r#"<Relationships xmlns="{PACKAGE_R}">
        <Relationship Id="rId1" Type="{R}/hyperlink" Target="{target}" TargetMode="External"/>
    </Relationships>"#
    )
}

#[test]
fn converts_docx_structure_in_document_order_from_each_source() {
    let styles = format!(
        r#"<w:styles xmlns:w="{W}">
        <w:style w:styleId="Heading2"><w:name w:val="heading 2"/></w:style>
        <w:style w:styleId="ListBullet"><w:pPr><w:numPr><w:numId w:val="1"/></w:numPr></w:pPr></w:style>
    </w:styles>"#
    );
    let numbering = format!(
        r#"<w:numbering xmlns:w="{W}">
        <w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum>
        <w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum>
        <w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>
        <w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>
    </w:numbering>"#
    );
    let bytes = docx(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>Project heading</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="ListBullet"/></w:pPr><w:r><w:t>First item</w:t></w:r></w:p>
        <w:p><w:pPr><w:numPr><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>Ordered item</w:t></w:r></w:p>
        <w:p><w:hyperlink r:id="rId1"><w:r><w:t>Reference</w:t></w:r></w:hyperlink></w:p>
        <w:tbl>
          <w:tr>
            <w:tc><w:p><w:r><w:t>Name</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>Value</w:t></w:r></w:p></w:tc>
          </w:tr>
          <w:tr>
            <w:tc><w:p><w:r><w:t>Size</w:t></w:r></w:p></w:tc>
            <w:tc><w:p><w:r><w:t>Small</w:t></w:r></w:p></w:tc>
          </w:tr>
        </w:tbl>
        <w:p><w:r><w:t>Tail paragraph</w:t></w:r></w:p>"#,
        &[
            ("word/styles.xml", &styles),
            ("word/numbering.xml", &numbering),
            (RELS, &links("https://example.invalid/docx")),
        ],
    );
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(&bytes).unwrap();
    let mut reader = bytes[..10].chain(&bytes[10..]);
    for source in [
        file.path().into(),
        bytes.as_slice().into(),
        Source::Reader(&mut reader),
    ] {
        let document = convert(source, FileFormat::Docx, Ocr::default()).unwrap();
        assert_eq!(
            document.markdown,
            concat!(
                "## Project heading\n\n- First item\n1. Ordered item\n\n",
                "[Reference](https://example.invalid/docx)\n\n",
                "| Name | Value |\n| --- | --- |\n| Size | Small |\n\nTail paragraph\n",
            )
        );
        assert_eq!(document.report.source_format, FileFormat::Docx);
        assert!(document.report.warnings.is_empty());
    }
}

#[test]
fn preserves_literal_text_and_links_in_markdown_cells() {
    let bytes = docx(
        r#"<w:p><w:r><w:t>**literal stars** &lt;tag&gt;</w:t></w:r></w:p>
        <w:p><w:r><w:t>1. Not a list</w:t></w:r></w:p>
        <w:tbl>
          <w:tr><w:tc><w:p><w:r><w:t>A | B</w:t></w:r></w:p></w:tc></w:tr>
          <w:tr><w:tc><w:p><w:r><w:t>First</w:t><w:br/><w:t>line</w:t></w:r></w:p>
            <w:p><w:hyperlink r:id="rId1"><w:r><w:t>A [link]</w:t></w:r></w:hyperlink></w:p>
          </w:tc></w:tr>
        </w:tbl>"#,
        &[(RELS, &links("https://example.invalid/a_(b)?x=1&amp;y=2"))],
    );
    let document = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        document.markdown,
        concat!(
            "\\*\\*literal stars\\*\\* &lt;tag&gt;\n\n1\\. Not a list\n\n",
            "| A \\| B |\n| --- |\n",
            "| First<br>line<br>[A \\[link\\]](https://example.invalid/a_\\(b\\)?x=1&amp;y=2) |\n",
        )
    );
}

#[test]
fn keeps_word_formulas_in_place_and_inside_table_cells() {
    let bytes = docx(
        r#"<w:p><w:r><w:t>Start </w:t></w:r>
          <m:oMath><m:r><m:t>x</m:t></m:r></m:oMath>
          <m:oMath><m:r><m:t>y</m:t></m:r></m:oMath>
          <w:r><w:t> end.</w:t></w:r></w:p>
        <w:p><m:oMathPara><m:oMath><m:f>
          <m:num><m:r><m:t>a</m:t></m:r></m:num>
          <m:den><m:r><m:t>b</m:t></m:r></m:den>
        </m:f></m:oMath></m:oMathPara></w:p>
        <w:tbl>
          <w:tr><w:tc><w:p><w:r><w:t>Formula</w:t></w:r></w:p></w:tc></w:tr>
          <w:tr><w:tc><w:p><m:oMathPara><m:oMath><m:r><m:t>a|b</m:t></m:r></m:oMath></m:oMathPara></w:p></w:tc></w:tr>
        </w:tbl>
        <w:p><w:r><w:t>Tail.</w:t></w:r></w:p>"#,
        &[],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        concat!(
            "Start $x$ $y$ end.\n\n",
            "$$\n\\frac{a}{b}\n$$\n\n",
            "| Formula |\n| --- |\n| $\\displaystyle \\text{a\\|b}$ |\n\nTail.\n",
        )
    );
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn preserves_word_run_indices_and_literal_dollars() {
    let bytes = docx(
        r#"<w:p><w:r><w:t>A</w:t></w:r>
        <w:r><w:rPr><w:vertAlign w:val="subscript"/></w:rPr><w:t>i</w:t></w:r>
        <w:r><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:t>2</w:t></w:r>
        <w:r><w:t> costs $5.</w:t></w:r></w:p>"#,
        &[],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(doc.markdown, "A<sub>i</sub><sup>2</sup> costs \\$5.\n");
}

#[test]
fn marks_unsupported_formulas_without_exposing_their_text_in_warnings() {
    let bytes = docx(
        r#"<w:p><w:r><w:t>Before </w:t></w:r>
        <m:oMath><m:unknown><m:t>private</m:t></m:unknown></m:oMath>
        <w:r><w:t> after.</w:t></w:r></w:p>"#,
        &[],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(doc.markdown, "Before \\[Unsupported formula\\] after.\n");
    let [warning] = doc.report.warnings.as_slice() else {
        panic!("expected a warning")
    };
    assert_eq!(warning.code, "docx_math_unsupported");
    assert!(!warning.message.contains("private"));
}

#[test]
fn keeps_link_labels_and_reports_missing_or_unsupported_targets() {
    let body =
        r#"<w:p><w:hyperlink r:id="rId1"><w:r><w:t>Reference</w:t></w:r></w:hyperlink></w:p>"#;
    for bytes in [
        docx(body, &[]),
        docx(body, &[(RELS, &links("file:///private.docx"))]),
    ] {
        let document = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
        assert_eq!(document.markdown, "Reference\n");
        let [warning] = document.report.warnings.as_slice() else {
            panic!("expected one warning")
        };
        assert_eq!(warning.code, "docx_skipped_link");
        assert!(!warning.message.contains("private"));
    }
}

#[test]
fn rejects_broken_zip_and_xml_without_writing_partial_markdown() {
    let truncated =
        format!(r#"<w:document xmlns:w="{W}"><w:body><w:p><w:r><w:t>private</w:t></w:r></w:p>"#);
    for (bytes, part) in [
        (b"Not a ZIP file".to_vec(), "ZIP archive"),
        (zip(&[]), MAIN),
        (zip(&[(MAIN, "private")]), MAIN),
        (zip(&[(MAIN, &truncated)]), MAIN),
        (zip(&[(MAIN, "<unrelated/>")]), MAIN),
    ] {
        let mut output = b"existing output".to_vec();
        let error = convert_to(
            bytes.as_slice(),
            FileFormat::Docx,
            Ocr::default(),
            &mut output,
        )
        .unwrap_err();
        assert!(
            matches!(error, ConversionError::InvalidDocument(reason) if reason.contains(part) && !reason.contains("private"))
        );
        assert_eq!(output, b"existing output");
    }

    let empty = docx("<w:p/>", &[]);
    let document = convert(empty.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert!(document.markdown.is_empty() && document.report.warnings.is_empty());
}

#[test]
fn rejects_forced_ocr_before_reading_and_keeps_io_errors() {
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
        convert(Source::Reader(&mut Broken), FileFormat::Docx, forced),
        Err(ConversionError::UnsupportedOcrMode {
            format: FileFormat::Docx,
            mode: OcrMode::Force
        }),
    ));
    assert!(matches!(
        convert(Source::Reader(&mut Broken), FileFormat::Docx, Ocr::default()),
        Err(ConversionError::Read(e)) if e.kind() == io::ErrorKind::ConnectionReset,
    ));
    let dir = tempdir().unwrap();
    assert!(matches!(
        convert(dir.path().join("missing.docx"), FileFormat::Docx, Ocr::default()),
        Err(ConversionError::Read(e)) if e.kind() == io::ErrorKind::NotFound,
    ));
}

#[test]
fn rejects_an_oversized_xml_part() {
    let styles = " ".repeat((4 << 20) + 1);
    let bytes = docx("", &[("word/styles.xml", &styles)]);
    assert!(matches!(
        convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()),
        Err(ConversionError::InvalidDocument(reason)) if reason.contains("word/styles.xml") && reason.contains("4 MiB"),
    ));
}
