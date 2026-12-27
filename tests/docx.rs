use std::io::{self, Cursor, Read, Write};
use tempfile::{NamedTempFile, tempdir};
use x2md::{
    ConversionError, FileFormat, Ocr, OcrMode, Source, convert, convert_docx_to_with_images,
    convert_to,
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MAIN: &str = "word/document.xml";
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const M: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const RELS: &str = "word/_rels/document.xml.rels";
const PACKAGE_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01\x08\0\0\0\0\x3a\x7e\x9b\x55\0\0\0\x0aIDAT\x78\x9c\x63\x60\0\0\0\x02\0\x01\x48\xaf\xa4\x71\0\0\0\0IEND\xae\x42\x60\x82";
const DRAWING: &str = r#"<w:drawing><wp:inline><wp:docPr descr="Plot [1]"/><a:blip r:embed="rImage"/></wp:inline></w:drawing>"#;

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
        r#"<w:document xmlns:w="{W}" xmlns:r="{R}" xmlns:m="{M}" xmlns:a="{A}" xmlns:wp="{WP}"><w:body>{body}</w:body></w:document>"#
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

fn image_fixture(body: &str, relationships: &str, data: Option<&[u8]>) -> Vec<u8> {
    let rels = format!(r#"<Relationships xmlns="{PACKAGE_R}">{relationships}</Relationships>"#);
    let bytes = docx(body, &[(RELS, &rels)]);
    let Some(data) = data else { return bytes };
    let mut zip = ZipWriter::new_append(Cursor::new(bytes)).unwrap();
    zip.start_file(
        "word/media/plot.png",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(data).unwrap();
    zip.finish().unwrap().into_inner()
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
fn keeps_visible_controls_fields_and_revisions_in_order() {
    let bytes = docx(
        r#"<w:p><w:r><w:t>Total: </w:t></w:r>
          <w:sdt><w:sdtPr><w:alias w:val="Amount"/></w:sdtPr><w:sdtContent>
            <w:fldSimple w:instr=" MERGEFIELD amount "><w:r><w:t>100</w:t></w:r></w:fldSimple>
          </w:sdtContent></w:sdt>
          <w:del><w:r><w:delText> USD</w:delText></w:r></w:del>
          <w:ins><w:r><w:t> EUR</w:t></w:r></w:ins>
        </w:p>
        <w:sdt><w:sdtContent><w:p><w:hyperlink r:id="rId1">
          <w:ins><w:r><w:t>Reference</w:t></w:r></w:ins>
        </w:hyperlink></w:p></w:sdtContent></w:sdt>
        <w:tbl><w:sdt><w:sdtContent><w:tr><w:sdt><w:sdtContent><w:tc>
          <w:sdt><w:sdtContent><w:p><w:r><w:t>Table value</w:t></w:r></w:p></w:sdtContent></w:sdt>
        </w:tc></w:sdtContent></w:sdt></w:tr></w:sdtContent></w:sdt></w:tbl>
        <w:p><w:r><w:t>End.</w:t></w:r></w:p>"#,
        &[(RELS, &links("https://example.invalid/docx"))],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "Total: 100 EUR\n\n[Reference](https://example.invalid/docx)\n\n| Table value |\n| --- |\n\nEnd.\n"
    );
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn inherits_heading_and_numbering_properties_unless_overridden() {
    let styles = format!(
        r#"<w:styles xmlns:w="{W}">
          <w:style w:type="paragraph" w:styleId="BaseHeading">
            <w:name w:val="heading 1"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr>
          </w:style>
          <w:style w:type="paragraph" w:styleId="ChildHeading"><w:basedOn w:val="BaseHeading"/></w:style>
          <w:style w:type="paragraph" w:styleId="Title"><w:basedOn w:val="ChildHeading"/></w:style>
          <w:style w:type="paragraph" w:styleId="BaseList">
            <w:pPr><w:numPr><w:numId w:val="1"/></w:numPr></w:pPr>
          </w:style>
          <w:style w:type="paragraph" w:styleId="List"><w:basedOn w:val="BaseList"/></w:style>
        </w:styles>"#,
    );
    let numbering = format!(
        r#"<w:numbering xmlns:w="{W}">
          <w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum>
          <w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>
        </w:numbering>"#,
    );
    let bytes = docx(
        r#"<w:p><w:pPr><w:pStyle w:val="Title"/></w:pPr><w:r><w:t>Title</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="Title"/><w:outlineLvl w:val="2"/></w:pPr><w:r><w:t>Lower</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="BaseHeading"/><w:outlineLvl w:val="9"/></w:pPr><w:r><w:t>Not a heading</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="List"/></w:pPr><w:r><w:t>Item</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="List"/><w:numPr><w:ilvl w:val="0"/></w:numPr></w:pPr><w:r><w:t>Same list</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="List"/><w:numPr><w:numId w:val="0"/></w:numPr></w:pPr><w:r><w:t>Not an item</w:t></w:r></w:p>"#,
        &[
            ("word/styles.xml", &styles),
            ("word/numbering.xml", &numbering),
        ],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "# Title\n\n### Lower\n\nNot a heading\n\n- Item\n- Same list\n\nNot an item\n"
    );
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn keeps_a_literal_exclamation_before_a_link() {
    let bytes = docx(
        r#"<w:p><w:r><w:t>!</w:t></w:r><w:hyperlink r:id="rId1"><w:r><w:t>Manual</w:t></w:r></w:hyperlink></w:p>"#,
        &[(RELS, &links("https://example.invalid/manual"))],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "\\![Manual](https://example.invalid/manual)\n"
    );
}

#[test]
fn preserves_nonbreaking_hyphens() {
    let bytes = docx(
        "<w:p><w:r><w:t>Jean</w:t><w:noBreakHyphen/><w:t>Luc</w:t></w:r></w:p>",
        &[],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(doc.markdown, "Jean\u{2011}Luc\n");
}

#[test]
fn streams_each_png_once_and_keeps_its_document_positions() {
    let second = DRAWING.replace("rImage", "rAgain");
    let bytes = image_fixture(
        &format!(
            r#"<w:p><w:r><w:t>Before </w:t>{DRAWING}<w:t> after.</w:t></w:r></w:p><w:p><w:r>{second}</w:r></w:p>"#
        ),
        &format!(
            r#"<Relationship Id="rImage" Type="{R}/image" Target="media/plot.png"/>
            <Relationship Id="rAgain" Type="{R}/image" Target="/word/media/plot.png"/>"#
        ),
        Some(PNG),
    );
    let mut output = Vec::new();
    let mut saved = Vec::new();
    let report = convert_docx_to_with_images(
        bytes.as_slice(),
        Ocr::default(),
        &mut output,
        |name, image| {
            assert_eq!(name, "image-001.png");
            let mut data = Vec::new();
            io::copy(image, &mut data)?;
            saved.push(data);
            Ok("media/Plot (50%).png".into())
        },
    )
    .unwrap();
    assert_eq!(saved, [PNG]);
    assert_eq!(
        String::from_utf8(output).unwrap(),
        concat!(
            "Before ![Plot \\[1\\]](media/Plot%20\\(50%25\\).png) after.\n\n",
            "![Plot \\[1\\]](media/Plot%20\\(50%25\\).png)\n",
        )
    );
    assert_eq!(report.source_format, FileFormat::Docx);
    assert!(report.warnings.is_empty());
    let plain = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(plain.markdown, "Before  after.\n");
    assert!(plain.report.warnings.is_empty());
}

#[test]
fn missing_external_and_invalid_pngs_keep_alt_text_without_links() {
    let body = format!("<w:p><w:r>{DRAWING}</w:r></w:p>");
    for (target, mode, data) in [
        ("media/plot.png", "", None),
        ("media/plot.png", r#"TargetMode="External""#, Some(PNG)),
        ("media/../media/plot.png", "", Some(PNG)),
        ("media/plot.png", "", Some(b"This is not a PNG".as_slice())),
    ] {
        let bytes = image_fixture(
            &body,
            &format!(r#"<Relationship Id="rImage" Type="{R}/image" Target="{target}" {mode}/>"#),
            data,
        );
        let mut output = Vec::new();
        let report =
            convert_docx_to_with_images(bytes.as_slice(), Ocr::default(), &mut output, |_, _| {
                panic!("nothing to save")
            })
            .unwrap();
        assert_eq!(output, b"Plot \\[1\\]\n");
        let [warning] = report.warnings.as_slice() else {
            panic!("expected an image warning")
        };
        assert_eq!(warning.code, "docx_skipped_image");
    }
}

#[test]
fn rejects_failed_or_incomplete_image_saves_before_writing_markdown() {
    let bytes = image_fixture(
        &format!("<w:p><w:r>{DRAWING}</w:r></w:p>"),
        &format!(r#"<Relationship Id="rImage" Type="{R}/image" Target="media/plot.png"/>"#),
        Some(PNG),
    );
    for (mode, kind) in [
        (0, io::ErrorKind::StorageFull),
        (1, io::ErrorKind::InvalidInput),
        (2, io::ErrorKind::InvalidInput),
        (3, io::ErrorKind::InvalidData),
    ] {
        let mut output = b"existing".to_vec();
        let result = convert_docx_to_with_images(
            bytes.as_slice(),
            Ocr::default(),
            &mut output,
            |_name, reader| match mode {
                0 => Err(io::ErrorKind::StorageFull.into()),
                1 => Ok("media/not-written.png".into()),
                2 => {
                    io::copy(reader, &mut io::sink())?;
                    Ok("../outside.png".into())
                }
                _ => {
                    io::copy(reader, &mut io::sink())?;
                    Err(io::ErrorKind::InvalidData.into())
                }
            },
        );
        assert!(matches!(result, Err(ConversionError::Write(e)) if e.kind() == kind));
        assert_eq!(output, b"existing");
    }
}

#[test]
fn reports_a_corrupt_png_as_an_input_error() {
    let mut bytes = image_fixture(
        &format!("<w:p><w:r>{DRAWING}</w:r></w:p>"),
        &format!(r#"<Relationship Id="rImage" Type="{R}/image" Target="media/plot.png"/>"#),
        Some(PNG),
    );
    let start = ZipArchive::new(Cursor::new(&bytes))
        .unwrap()
        .by_name_raw(b"word/media/plot.png")
        .unwrap()
        .data_start()
        .unwrap() as usize;
    bytes[start + PNG.len() - 1] ^= 1;

    let mut output = b"existing".to_vec();
    let result = convert_docx_to_with_images(
        bytes.as_slice(),
        Ocr::default(),
        &mut output,
        |name, image| {
            io::copy(image, &mut io::sink())?;
            Ok(name.into())
        },
    );
    assert!(
        matches!(result, Err(ConversionError::InvalidDocument(ref reason)) if reason.contains("PNG")),
        "{result:?}"
    );
    assert_eq!(output, b"existing");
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
fn preserves_direct_bold_and_italic_runs_with_explicit_off_values() {
    let bytes = docx(
        r#"<w:p><w:r><w:t>Before </w:t></w:r>
        <w:r><w:rPr><w:b/></w:rPr><w:t>a*</w:t></w:r>
        <w:r><w:rPr><w:i w:val="true"/></w:rPr><w:t>b</w:t></w:r>
        <w:r><w:rPr><w:b w:val="on"/><w:i w:val="1"/><w:vertAlign w:val="superscript"/></w:rPr><w:t>2</w:t></w:r>
        <w:r><w:rPr><w:b/><w:i/></w:rPr></w:r>
        <w:r><w:rPr><w:b w:val="0"/><w:i w:val="off"/></w:rPr><w:t> after.</w:t></w:r></w:p>"#,
        &[],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "Before <strong>a\\*</strong><em>b</em><strong><em><sup>2</sup></em></strong> after.\n"
    );
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn inherits_emphasis_through_styles_and_applies_direct_overrides_last() {
    let styles = format!(
        r#"<w:styles xmlns:w="{W}">
        <w:docDefaults><w:rPrDefault><w:rPr><w:b/></w:rPr></w:rPrDefault></w:docDefaults>
        <w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:rPr><w:i/></w:rPr></w:style>
        <w:style w:type="paragraph" w:styleId="Caption">
          <w:basedOn w:val="Normal"/><w:rPr><w:b/><w:i w:val="off"/></w:rPr>
        </w:style>
        <w:style w:type="character" w:default="1" w:styleId="DefaultRun"><w:rPr><w:b/></w:rPr></w:style>
        <w:style w:type="character" w:styleId="BaseRun"><w:rPr><w:b/></w:rPr></w:style>
        <w:style w:type="character" w:styleId="Term">
          <w:basedOn w:val="BaseRun"/><w:rPr><w:i/></w:rPr>
        </w:style>
    </w:styles>"#
    );
    let bytes = docx(
        r#"<w:p><w:r><w:t>Defaults</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="Caption"/></w:pPr>
          <w:r><w:t>Caption </w:t></w:r>
          <w:r><w:rPr><w:rStyle w:val="Term"/></w:rPr><w:t>term </w:t></w:r>
          <w:r><w:rPr><w:rStyle w:val="BaseRun"/></w:rPr><w:t>base </w:t></w:r>
          <w:r><w:rPr><w:b w:val="0"/><w:i w:val="false"/></w:rPr><w:t>plain</w:t></w:r>
        </w:p>
        <w:tbl><w:tr><w:tc><w:p><w:pPr><w:pStyle w:val="Caption"/></w:pPr>
          <w:hyperlink r:id="rId1"><w:r><w:rPr><w:rStyle w:val="Term"/></w:rPr><w:t>Link</w:t></w:r></w:hyperlink>
        </w:p></w:tc></w:tr></w:tbl>"#,
        &[
            ("word/styles.xml", &styles),
            (RELS, &links("https://example.invalid/docx")),
        ],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        concat!(
            "<em>Defaults</em>\n\n",
            "<strong><em>Caption </em></strong><strong>term </strong><strong><em>base </em></strong>plain\n\n",
            "| [<strong>Link</strong>](https://example.invalid/docx) |\n| --- |\n",
        )
    );
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn ignores_cyclic_styles_and_still_applies_direct_emphasis() {
    let styles = format!(
        r#"<w:styles xmlns:w="{W}">
        <w:style w:type="paragraph" w:styleId="A"><w:basedOn w:val="B"/><w:rPr><w:i/></w:rPr></w:style>
        <w:style w:type="paragraph" w:styleId="B"><w:basedOn w:val="A"/><w:rPr><w:b/></w:rPr></w:style>
    </w:styles>"#
    );
    let bytes = docx(
        r#"<w:p><w:pPr><w:pStyle w:val="A"/></w:pPr><w:r><w:t>Plain</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="B"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>Direct</w:t></w:r></w:p>"#,
        &[("word/styles.xml", &styles)],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(doc.markdown, "Plain\n\n<strong>Direct</strong>\n");
    let [warning] = doc.report.warnings.as_slice() else {
        panic!("expected one style warning")
    };
    assert_eq!(warning.code, "docx_style_cycle");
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

#[test]
fn preserves_footnotes_in_first_reference_order() {
    let notes = format!(
        r#"<w:footnotes xmlns:w="{W}">
          <w:footnote w:type="separator" w:id="0"><w:p><w:r><w:t>Separator</w:t></w:r></w:p></w:footnote>
          <w:footnote w:type="continuationSeparator" w:id="1"><w:p><w:r><w:t>Continuation</w:t></w:r></w:p></w:footnote>
          <w:footnote w:id="3"><w:p><w:r><w:footnoteRef/></w:r><w:r><w:tab/><w:t>Вторая сноска.</w:t></w:r></w:p></w:footnote>
          <w:footnote w:id="9"><w:p><w:r><w:footnoteRef/></w:r><w:r><w:tab/><w:t>First note.</w:t></w:r></w:p></w:footnote>
          <w:footnote w:id="12"><w:p><w:r><w:t>Unreferenced</w:t></w:r></w:p></w:footnote>
        </w:footnotes>"#
    );
    let bytes = docx(
        r#"<w:p><w:r><w:t>First</w:t><w:footnoteReference w:id="9"/><w:t>.</w:t></w:r></w:p>
        <w:tbl><w:tr><w:tc><w:p><w:r><w:t>Второй</w:t><w:footnoteReference w:id="3"/></w:r></w:p></w:tc></w:tr></w:tbl>
        <w:p><w:del><w:r><w:footnoteReference w:id="12"/></w:r></w:del><w:r><w:t>Again</w:t><w:footnoteReference w:id="9"/><w:t>.</w:t></w:r></w:p>"#,
        &[("word/footnotes.xml", &notes)],
    );
    let document = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    let expected = concat!(
        "First[^1].\n\n| Второй[^2] |\n| --- |\n\nAgain[^1].\n\n",
        "[^1]: First note.\n[^2]: Вторая сноска.\n",
    );
    assert_eq!(document.markdown, expected);
    assert!(document.report.warnings.is_empty());
    let mut references = Vec::new();
    let mut definitions = Vec::new();
    for event in pulldown_cmark::Parser::new_ext(
        &document.markdown,
        pulldown_cmark::Options::ENABLE_FOOTNOTES,
    ) {
        match event {
            pulldown_cmark::Event::FootnoteReference(label) => references.push(label.to_string()),
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::FootnoteDefinition(label)) => {
                definitions.push(label.to_string());
            }
            _ => {}
        }
    }
    assert_eq!(references, ["1", "2", "1"]);
    assert_eq!(definitions, ["1", "2"]);
    let mut output = Vec::new();
    let report = convert_to(
        bytes.as_slice(),
        FileFormat::Docx,
        Ocr::default(),
        &mut output,
    )
    .unwrap();
    assert_eq!(output, expected.as_bytes());
    assert!(report.warnings.is_empty());
}

#[test]
fn keeps_footnote_paragraphs_and_their_own_hyperlink_targets() {
    let notes = format!(
        r#"<w:footnotes xmlns:w="{W}" xmlns:r="{R}"><w:footnote w:id="4">
          <w:p><w:r><w:footnoteRef/></w:r><w:r><w:tab/><w:t>Note </w:t></w:r>
            <w:hyperlink r:id="rId1"><w:r><w:rPr><w:b/></w:rPr><w:t>source</w:t></w:r></w:hyperlink></w:p>
          <w:p><w:r><w:t>Second paragraph.</w:t><w:br/><w:t>Next line.</w:t></w:r></w:p>
        </w:footnote></w:footnotes>"#
    );
    let bytes = docx(
        r#"<w:p><w:hyperlink r:id="rId1"><w:r><w:t>Main</w:t></w:r></w:hyperlink><w:r><w:footnoteReference w:id="4"/></w:r></w:p>"#,
        &[
            ("word/footnotes.xml", &notes),
            (RELS, &links("https://example.invalid/main")),
            (
                "word/_rels/footnotes.xml.rels",
                &links("https://example.invalid/note"),
            ),
        ],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        concat!(
            "[Main](https://example.invalid/main)[^1]\n\n",
            "[^1]: Note [<strong>source</strong>](https://example.invalid/note)\n    \n    Second paragraph.<br>Next line.\n"
        )
    );
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn warns_about_unavailable_footnotes_without_dangling_markdown_references() {
    let body =
        r#"<w:p><w:r><w:t>Keep text</w:t><w:footnoteReference w:id="8"/><w:t>.</w:t></w:r></w:p>"#;
    for notes in [
        None,
        Some(format!(
            r#"<w:footnotes xmlns:w="{W}"><w:footnote w:type="separator" w:id="8"><w:p/></w:footnote></w:footnotes>"#
        )),
    ] {
        let parts: Vec<_> = notes
            .as_deref()
            .map(|n| ("word/footnotes.xml", n))
            .into_iter()
            .collect();
        let bytes = docx(body, &parts);
        let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
        assert_eq!(doc.markdown, "Keep text\\[Footnote unavailable\\].\n");
        assert!(
            doc.report
                .warnings
                .iter()
                .any(|w| w.code == "docx_missing_footnote")
        );
    }
}

#[test]
fn rejects_invalid_footnote_parts_without_exposing_note_text() {
    for (notes, expected) in [
        ("<private", "word/footnotes.xml"),
        ("<unrelated/>", "word/footnotes.xml"),
        (
            &format!(
                r#"<w:footnotes xmlns:w="{W}"><w:footnote w:id="2"><w:p/></w:footnote><w:footnote w:id="2"><w:p><w:r><w:t>private</w:t></w:r></w:p></w:footnote></w:footnotes>"#
            ),
            "Duplicate DOCX footnote id",
        ),
    ] {
        let bytes = docx("", &[("word/footnotes.xml", notes)]);
        let mut output = b"existing".to_vec();
        let err = convert_to(
            bytes.as_slice(),
            FileFormat::Docx,
            Ocr::default(),
            &mut output,
        )
        .unwrap_err();
        assert!(
            matches!(err, ConversionError::InvalidDocument(ref s) if s.contains(expected) && !s.contains("private"))
        );
        assert_eq!(output, b"existing");
    }
}

#[test]
fn rejects_oversized_footnotes_before_parsing() {
    let notes = " ".repeat((32 << 20) + 1);
    let bytes = docx("", &[("word/footnotes.xml", &notes)]);
    let error = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap_err();
    assert!(
        matches!(error, ConversionError::InvalidDocument(ref s) if s.contains("word/footnotes.xml") && s.contains("32 MiB"))
    );
}

#[test]
fn skips_only_the_tab_after_a_visible_footnote_marker() {
    let notes = format!(
        r#"<w:footnotes xmlns:w="{W}"><w:footnote w:id="2">
          <w:p><w:r><w:rPr><w:b/></w:rPr><w:footnoteRef/><w:tab/><w:t>Bold note.</w:t></w:r></w:p>
          <w:p><w:r><w:tab/><w:t>Indented paragraph.</w:t></w:r></w:p>
        </w:footnote></w:footnotes>"#
    );
    let bytes = docx(
        r#"<w:p><w:r><w:t>Body</w:t><w:footnoteReference w:id="2"/></w:r></w:p>"#,
        &[("word/footnotes.xml", &notes)],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "Body[^1]\n\n[^1]: <strong>Bold note.</strong>\n    \n    &#9;Indented paragraph.\n"
    );
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn matches_equivalent_decimal_footnote_ids() {
    for (definition, reference) in [
        ("2", "02"),
        ("2", "+2"),
        ("  +0002  ", "2"),
        ("-02", "-2"),
        ("-0", "+000"),
        ("+0009223372036854775808123", "9223372036854775808123"),
    ] {
        let notes = format!(
            r#"<w:footnotes xmlns:w="{W}"><w:footnote w:id="{definition}"><w:p><w:r><w:t>Note</w:t></w:r></w:p></w:footnote></w:footnotes>"#
        );
        let body = format!(
            r#"<w:p><w:r><w:t>Body</w:t><w:footnoteReference w:id="{reference}"/></w:r></w:p>"#
        );
        let bytes = docx(&body, &[("word/footnotes.xml", &notes)]);
        let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
        assert_eq!(
            doc.markdown, "Body[^1]\n\n[^1]: Note\n",
            "definition={definition}, reference={reference}"
        );
        assert!(doc.report.warnings.is_empty());
    }
}

#[test]
fn reuses_numbers_for_equivalent_decimal_footnote_ids() {
    let notes = format!(
        r#"<w:footnotes xmlns:w="{W}"><w:footnote w:id="02"><w:p><w:r><w:t>Note</w:t></w:r></w:p></w:footnote></w:footnotes>"#
    );
    let bytes = docx(
        r#"<w:p><w:r><w:t>Body</w:t><w:footnoteReference w:id="2"/><w:footnoteReference w:id="+2"/><w:footnoteReference w:id="0002"/></w:r></w:p>"#,
        &[("word/footnotes.xml", &notes)],
    );
    let doc = convert(bytes.as_slice(), FileFormat::Docx, Ocr::default()).unwrap();
    assert_eq!(doc.markdown, "Body[^1][^1][^1]\n\n[^1]: Note\n");
    assert!(doc.report.warnings.is_empty());
}

#[test]
fn rejects_duplicate_decimal_footnote_ids_without_partial_output() {
    for (first, second) in [("2", "02"), ("+2", "2"), ("-02", "-2"), ("-0", "+00")] {
        let notes = format!(
            r#"<w:footnotes xmlns:w="{W}"><w:footnote w:id="{first}"><w:p/></w:footnote><w:footnote w:id="{second}"><w:p/></w:footnote></w:footnotes>"#
        );
        let bytes = docx("", &[("word/footnotes.xml", &notes)]);
        let mut output = b"existing output".to_vec();
        let err = convert_to(
            bytes.as_slice(),
            FileFormat::Docx,
            Ocr::default(),
            &mut output,
        )
        .unwrap_err();
        assert!(
            matches!(err,ConversionError::InvalidDocument(ref s) if s.contains("Duplicate DOCX footnote id"))
        );
        assert_eq!(output, b"existing output");
    }
}
