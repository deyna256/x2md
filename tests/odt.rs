use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use std::io::{self, Cursor, Read, Write};
use tempfile::NamedTempFile;
use x2md::{
    ConversionError, FileFormat::Odt, Ocr, OcrMode, Source, convert, convert_odt_to_with_images,
    convert_to,
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const MIME: &[u8] = b"application/vnd.oasis.opendocument.text";
const STYLE: &str = "urn:oasis:names:tc:opendocument:xmlns:style:1.0";
const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01\x08\0\0\0\0\x3a\x7e\x9b\x55\0\0\0\x0aIDAT\x78\x9c\x63\x60\0\0\0\x02\0\x01\x48\xaf\xa4\x71\0\0\0\0IEND\xae\x42\x60\x82";

fn package<'a>(parts: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in parts {
        let method = if name == "mimetype" {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        zip.start_file(
            name,
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn content(body: &str, automatic_styles: &str) -> String {
    format!(
        r#"<office:document-content
        xmlns:office="{OFFICE}" xmlns:text="{TEXT}" xmlns:style="{STYLE}"
        xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"
        xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"
        xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0"
        xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:math="http://www.w3.org/1998/Math/MathML">
      <office:automatic-styles>{automatic_styles}</office:automatic-styles>
      <office:body><office:text>{body}</office:text></office:body></office:document-content>"#
    )
}

fn odt(body: &str, automatic_styles: &str, parts: &[(&str, &[u8])]) -> Vec<u8> {
    let content = content(body, automatic_styles);
    package(
        [("mimetype", MIME), ("content.xml", content.as_bytes())]
            .into_iter()
            .chain(parts.iter().copied()),
    )
}

#[test]
fn converts_writer_structure_in_document_order_from_each_source() {
    let bytes = odt(
        r#"<text:section text:name="Section"><text:h text:outline-level="2">Project heading</text:h>
        <text:list><text:list-item><text:p>First item</text:p></text:list-item></text:list></text:section>
        <text:p>!<text:a xlink:href="https://example.invalid/a_(b)?x=1&amp;y=2">Reference</text:a></text:p>
        <table:table><table:table-header-rows><table:table-row>
          <table:table-cell><text:p>Name</text:p></table:table-cell>
          <table:table-cell><text:p>Value</text:p></table:table-cell>
        </table:table-row></table:table-header-rows><table:table-row>
          <table:table-cell><text:p>Size</text:p></table:table-cell>
          <table:table-cell><text:p>Small</text:p></table:table-cell>
        </table:table-row></table:table>
        <text:p>Tail paragraph</text:p>"#,
        "",
        &[],
    );
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(&bytes).unwrap();
    let mut reader = bytes[..8].chain(&bytes[8..]);
    for input in [
        file.path().into(),
        bytes.as_slice().into(),
        Source::Reader(&mut reader),
    ] {
        let document = convert(input, Odt, Ocr::default()).unwrap();
        assert_eq!(
            document.markdown,
            concat!(
                "## Project heading\n\n- First item\n\n",
                "\\![Reference](https://example.invalid/a_\\(b\\)?x=1&amp;y=2)\n\n",
                "| Name | Value |\n| --- | --- |\n| Size | Small |\n\nTail paragraph\n",
            )
        );
        assert_eq!(document.report.source_format, Odt);
        assert!(document.report.warnings.is_empty());
    }
}

#[test]
fn preserves_continuation_paragraphs_nested_lists_and_inherited_formatting() {
    let styles = format!(
        r#"<office:document-styles xmlns:office="{OFFICE}" xmlns:text="{TEXT}"
        xmlns:style="{STYLE}" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0">
      <office:styles>
        <text:list-style style:name="Numbered">
          <text:list-level-style-number text:level="1" text:start-value="3" style:num-format="1"/>
          <text:list-level-style-bullet text:level="2" text:bullet-char="*"/>
        </text:list-style>
        <style:style style:name="Bold" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>
        <style:style style:name="Plain" style:family="text"><style:text-properties fo:font-weight="normal" fo:font-style="normal"/></style:style>
      </office:styles></office:document-styles>"#
    );
    let bytes = odt(
        r#"<text:list text:style-name="Numbered"><text:list-item>
          <text:p>First</text:p><text:p>Still the first item</text:p>
          <text:list><text:list-item><text:p>Nested</text:p></text:list-item></text:list>
        </text:list-item><text:list-item><text:p>Second</text:p></text:list-item></text:list>
        <text:p>Some <text:span text:style-name="T1">bold italic<text:span text:style-name="Plain"> plain</text:span></text:span> text<text:s text:c="2"/>ends<text:tab/>here<text:line-break/>x<text:span text:style-name="Super">2</text:span>.</text:p>"#,
        r#"<style:style style:name="T1" style:family="text" style:parent-style-name="Bold"><style:text-properties xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" fo:font-style="italic"/></style:style>
        <style:style style:name="Super" style:family="text"><style:text-properties style:text-position="super 58%"/></style:style>"#,
        &[("styles.xml", styles.as_bytes())],
    );
    let document = convert(bytes.as_slice(), Odt, Ocr::default()).unwrap();
    assert_eq!(
        document.markdown,
        concat!(
            "3. First\n\n   Still the first item\n\n   - Nested\n4. Second\n\n",
            "Some <strong><em>bold italic</em></strong> plain text&#32;&#32;ends&#9;here<br>x<sup>2</sup>.\n",
        )
    );
}

#[test]
fn keeps_visible_fields_without_revealing_hidden_values() {
    let bytes = odt(
        r#"<text:p>Price: <text:variable-set text:display="none" text:name="price" office:value-type="float" office:value="625">625</text:variable-set>undisclosed.</text:p>
           <text:p>Visible: <text:variable-set text:display="value" text:name="shown" office:value-type="float" office:value="42">42</text:variable-set>.</text:p>"#,
        "",
        &[],
    );
    let document = convert(bytes.as_slice(), Odt, Ocr::default()).unwrap();
    assert_eq!(document.markdown, "Price: undisclosed.\n\nVisible: 42.\n");
}

#[test]
fn preserves_the_stored_contents_and_standalone_numbered_paragraphs() {
    let bytes = odt(
        r##"<text:table-of-content text:name="TOC">
          <text:table-of-content-source><text:index-title-template>Template only</text:index-title-template></text:table-of-content-source>
          <text:index-body><text:index-title><text:p>Contents</text:p></text:index-title>
          <text:p><text:a xlink:href="#first">First chapter</text:a></text:p></text:index-body>
        </text:table-of-content>
        <text:numbered-paragraph text:level="1" text:list-id="steps"><text:p>Draft</text:p></text:numbered-paragraph>
        <text:numbered-paragraph text:level="1" text:list-id="steps"><text:p>Publish</text:p></text:numbered-paragraph>"##,
        "",
        &[],
    );
    let document = convert(bytes.as_slice(), Odt, Ocr::default()).unwrap();
    assert_eq!(
        document.markdown,
        "Contents\n\n[First chapter](#first)\n\nDraft\n\nPublish\n"
    );
}

#[test]
fn keeps_a_nested_list_attached_to_an_item_that_starts_empty() {
    let bytes = odt(
        r#"<text:list><text:list-item><text:p>First</text:p></text:list-item>
        <text:list-item><text:p/><text:list><text:list-item><text:p>Child</text:p></text:list-item></text:list></text:list-item>
        <text:list-item><text:p>Third</text:p></text:list-item></text:list>"#,
        "",
        &[],
    );
    let document = convert(bytes.as_slice(), Odt, Ocr::default()).unwrap();
    let mut depth = 0;
    let mut items = Vec::new();
    for event in Parser::new(&document.markdown) {
        match event {
            Event::Start(Tag::List(_)) => depth += 1,
            Event::End(TagEnd::List(_)) => depth -= 1,
            Event::Start(Tag::Item) => items.push(depth),
            _ => {}
        }
    }
    assert_eq!(items, [1, 1, 2, 1], "{}", document.markdown);
}

#[test]
fn expands_repeated_rows_and_cells_without_shifting_values() {
    let bytes = odt(
        r#"<table:table><table:table-header-rows><table:table-row>
          <table:table-cell><text:p>A</text:p></table:table-cell><table:table-cell><text:p>B</text:p></table:table-cell>
          <table:table-cell><text:p>C</text:p></table:table-cell>
        </table:table-row></table:table-header-rows><table:table-row-group>
          <table:table-row table:number-rows-repeated="2">
            <table:table-cell table:number-columns-repeated="2"><text:p>12</text:p></table:table-cell>
            <table:table-cell><text:p>35</text:p></table:table-cell>
          </table:table-row>
          <table:table-row>
            <table:table-cell table:number-columns-spanned="2"><text:p>Merged | left</text:p></table:table-cell>
            <table:covered-table-cell/>
            <table:table-cell><text:p>Last</text:p><text:p>Line</text:p></table:table-cell>
          </table:table-row>
        </table:table-row-group></table:table>"#,
        "",
        &[],
    );
    let document = convert(bytes.as_slice(), Odt, Ocr::default()).unwrap();
    assert_eq!(
        document.markdown,
        concat!(
            "| A | B | C |\n| --- | --- | --- |\n",
            "| 12 | 12 | 35 |\n| 12 | 12 | 35 |\n| Merged \\| left |  | Last<br>Line |\n",
        )
    );
}

#[test]
fn renders_mathml_from_a_packaged_formula_and_preserves_surrounding_text() {
    // Writer emits a MathML 1.01 doctype in embedded formula parts.
    let formula = br#"<?xml version="1.0" encoding="UTF-8"?>
        <!DOCTYPE math:math PUBLIC "-//OpenOffice.org//DTD Modified W3C MathML 1.01//EN" "math.dtd">
        <math:math xmlns:math="http://www.w3.org/1998/Math/MathML"><math:semantics>
          <math:mfrac><math:mn>1</math:mn><math:mn>2</math:mn></math:mfrac>
          <math:annotation math:encoding="StarMath 5.0">1 over 2</math:annotation>
        </math:semantics></math:math>"#;
    let bytes = odt(
        r#"<text:p>Before <draw:frame><draw:object xlink:href="./Object%201"/></draw:frame> after.</text:p>
        <text:p><draw:frame><draw:object xlink:href="../missing"/></draw:frame></text:p>"#,
        "",
        &[("Object 1/content.xml", formula)],
    );
    let document = convert(bytes.as_slice(), Odt, Ocr::default()).unwrap();
    assert_eq!(
        document.markdown,
        "Before $\\frac{1}{2}$ after.\n\n\\[Unsupported object\\]\n"
    );
    assert_eq!(document.report.warnings[0].code, "odt_object_unsupported");
}

#[test]
fn exports_each_original_png_once_in_document_order() {
    let bytes = odt(
        r#"<text:p>Before <draw:frame><draw:image xlink:href="Pictures/one%20pixel.png"/>
          <svg:desc>Chart [1]</svg:desc></draw:frame> after.</text:p>
        <text:p><draw:a xlink:href="https://example.invalid/chart"><draw:frame><draw:image xlink:href="./Pictures/one pixel.png"/><svg:title>Again</svg:title></draw:frame></draw:a></text:p>"#,
        "",
        &[("Pictures/one pixel.png", PNG)],
    );
    let mut output = Vec::new();
    let mut calls = 0;
    let report = convert_odt_to_with_images(
        bytes.as_slice(),
        Ocr::default(),
        &mut output,
        |name, reader| {
            calls += 1;
            let mut image = Vec::new();
            reader.read_to_end(&mut image)?;
            assert_eq!(name, "image-001.png");
            assert_eq!(image, PNG);
            Ok("media/chart one.png".into())
        },
    )
    .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(report.source_format, Odt);
    assert!(report.warnings.is_empty());
    assert_eq!(output, b"Before ![Chart \\[1\\]](media/chart%20one.png) after.\n\n[![Again](media/chart%20one.png)](https://example.invalid/chart)\n");
    assert_eq!(
        convert(bytes.as_slice(), Odt, Ocr::default())
            .unwrap()
            .markdown,
        "Before Chart \\[1\\] after.\n\n[Again](https://example.invalid/chart)\n"
    );
}

#[test]
fn rejects_wrong_types_and_bad_content_but_accepts_an_empty_document() {
    let content = content("", "");
    for wrong_type in [
        b"application/vnd.oasis.opendocument.spreadsheet".as_slice(),
        b"application/vnd.oasis.opendocument.presentation",
    ] {
        let bytes = package([
            ("mimetype", wrong_type),
            ("content.xml", content.as_bytes()),
        ]);
        assert!(
            matches!(convert(bytes.as_slice(), Odt, Ocr::default()), Err(ConversionError::InvalidDocument(reason)) if reason.contains("media type"))
        );
    }
    for bytes in [
        package([("mimetype", MIME)]),
        package([("mimetype", MIME), ("content.xml", b"<invalid".as_slice())]),
        package([
            ("mimetype", MIME),
            (
                "content.xml",
                content
                    .replace("office:text", "office:spreadsheet")
                    .as_bytes(),
            ),
        ]),
    ] {
        let mut out = Vec::new();
        assert!(
            matches!(convert_to(bytes.as_slice(), Odt, Ocr::default(), &mut out), Err(ConversionError::InvalidDocument(reason)) if reason.contains("content.xml"))
        );
        assert!(out.is_empty());
    }
    let manifest = br#"<m:manifest xmlns:m="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><m:file-entry m:full-path="/" m:media-type="application/vnd.oasis.opendocument.text"/></m:manifest>"#;
    let bytes = package([
        ("content.xml", content.as_bytes()),
        ("META-INF/manifest.xml", manifest.as_slice()),
    ]);
    assert!(
        convert(bytes.as_slice(), Odt, Ocr::default())
            .unwrap()
            .markdown
            .is_empty()
    );
}

#[test]
fn bounds_repeat_expansion_and_leaves_unsafe_link_labels_as_text() {
    let bytes = odt(
        r#"<table:table><table:table-row table:number-rows-repeated="9999999999">
          <table:table-cell table:number-columns-repeated="2"><text:p>1</text:p></table:table-cell>
        </table:table-row></table:table>"#,
        "",
        &[],
    );
    assert!(
        matches!(convert(bytes.as_slice(), Odt, Ocr::default()), Err(ConversionError::InvalidDocument(reason)) if reason.contains("ODT"))
    );
    let bytes = odt(
        r##"<text:p><text:a xlink:href="javascript:bad">Unsafe</text:a> then <text:a xlink:href="../guide#part">Guide</text:a>.</text:p>"##,
        "",
        &[],
    );
    let document = convert(bytes.as_slice(), Odt, Ocr::default()).unwrap();
    assert_eq!(document.markdown, "Unsafe then [Guide](../guide#part).\n");
    assert_eq!(document.report.warnings[0].code, "odt_skipped_link");
}

#[test]
fn rejects_forced_ocr_before_opening_the_source_and_keeps_read_errors() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.odt");
    let force = Ocr {
        mode: OcrMode::Force,
        ..Ocr::default()
    };
    assert!(matches!(
        convert(&missing, Odt, force),
        Err(ConversionError::UnsupportedOcrMode {
            format: Odt,
            mode: OcrMode::Force
        })
    ));
    assert!(
        matches!(convert(&missing, Odt, Ocr::default()), Err(ConversionError::Read(e)) if e.kind() == io::ErrorKind::NotFound)
    );
}

#[test]
fn bounds_the_total_xml_read_from_distinct_packaged_formulas() {
    let formula = format!(
        "<math xmlns=\"http://www.w3.org/1998/Math/MathML\"><semantics><mi>x</mi><annotation>{}</annotation></semantics></math>",
        "P".repeat(512 << 10)
    );
    let names: Vec<_> = (0..260).map(|i| format!("Object{i}/content.xml")).collect();
    let parts: Vec<_> = names
        .iter()
        .map(|name| (name.as_str(), formula.as_bytes()))
        .collect();
    let body = format!(
        "<text:p>{}</text:p>",
        (0..260)
            .map(|i| format!(r#"<draw:frame><draw:object xlink:href="./Object{i}"/></draw:frame>"#))
            .collect::<String>()
    );
    let input = odt(&body, "", &parts);
    assert!(matches!(convert(input.as_slice(), Odt, Ocr::default()),
        Err(ConversionError::InvalidDocument(reason)) if reason.contains("formula XML exceeds 128 MiB")));
}
