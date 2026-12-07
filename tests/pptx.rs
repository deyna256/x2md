use x2md::{ConversionError, FileFormat, Ocr};
fn convert(path: &std::path::Path) -> Result<String, ConversionError> {
    x2md::convert(path, FileFormat::Pptx, Ocr::default()).map(|document| document.markdown)
}
use std::io::Write;
use tempfile::NamedTempFile;
use zip::{ZipWriter, write::SimpleFileOptions};

const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

type Deck = NamedTempFile;
fn deck(slide: &str, extra: &[(&str, String)]) -> Deck {
    let file = NamedTempFile::new().unwrap();
    let mut parts = std::collections::BTreeMap::from([
        (
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{REL}"><Relationship Id="main" Type="{R}/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#
            ),
        ),
        (
            "ppt/presentation.xml",
            format!(
                r#"<p:presentation xmlns:p="{P}" xmlns:r="{R}"><p:sldIdLst><p:sldId id="256" r:id="slide"/></p:sldIdLst></p:presentation>"#
            ),
        ),
        (
            "ppt/_rels/presentation.xml.rels",
            format!(
                r#"<Relationships xmlns="{REL}"><Relationship Id="slide" Type="{R}/slide" Target="slides/slide1.xml"/></Relationships>"#
            ),
        ),
        ("ppt/slides/slide1.xml", slide.to_owned()),
    ]);
    parts.extend(extra.iter().map(|(name, value)| (*name, value.clone())));
    let mut archive = ZipWriter::new(file.reopen().unwrap());
    for (name, value) in parts {
        archive
            .start_file(name, SimpleFileOptions::default())
            .unwrap();
        archive.write_all(value.as_bytes()).unwrap();
    }
    archive.finish().unwrap();
    file
}
fn slide(shapes: &str) -> String {
    format!(
        r#"<p:sld xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{R}"><p:cSld><p:spTree>{shapes}</p:spTree></p:cSld></p:sld>"#
    )
}
fn text_shape(text: &str) -> String {
    format!("<p:sp><p:txBody><a:p><a:r><a:t>{text}</a:t></a:r></a:p></p:txBody></p:sp>")
}

#[test]
fn supports_paths_bytes_readers_and_writer_with_diagnostics() {
    let input = deck(&slide(&text_shape("Hello &amp; goodbye")), &[]);
    let expected = convert(input.path()).unwrap();
    let bytes = std::fs::read(input.path()).unwrap();
    let document = x2md::convert(bytes.as_slice(), FileFormat::Pptx, Ocr::default()).unwrap();
    assert_eq!(document.markdown, expected);
    assert!(expected.contains("Hello &amp; goodbye"));
    assert_eq!(document.report.backends, ["pptx"]);
    assert_eq!(document.report.source_format, FileFormat::Pptx);
    let mut reader = std::io::Cursor::new(bytes);
    let mut output = Vec::new();
    x2md::convert_to(
        x2md::Source::Reader(&mut reader),
        FileFormat::Pptx,
        Ocr::default(),
        &mut output,
    )
    .unwrap();
    assert_eq!(output, expected.as_bytes());
}

#[test]
fn yields_slides_in_declared_order_and_stops_after_a_late_error() {
    let presentation = format!(
        r#"<p:presentation xmlns:p="{P}" xmlns:r="{R}"><p:sldIdLst><p:sldId id="256" r:id="second"/><p:sldId id="257" r:id="slide"/><p:sldId id="258" r:id="bad"/></p:sldIdLst></p:presentation>"#
    );
    let relationships = format!(
        r#"<Relationships xmlns="{REL}"><Relationship Id="slide" Type="{R}/slide" Target="slides/slide1.xml"/><Relationship Id="second" Type="{R}/slide" Target="slides/slide2.xml"/><Relationship Id="bad" Type="{R}/slide" Target="slides/bad.xml"/></Relationships>"#
    );
    let input = deck(
        &slide(&text_shape("First filename")),
        &[
            ("ppt/presentation.xml", presentation),
            ("ppt/_rels/presentation.xml.rels", relationships),
            ("ppt/slides/slide2.xml", slide("")),
            ("ppt/slides/bad.xml", "<broken".into()),
        ],
    );
    let mut chunks = x2md::iter_markdown(input.path(), FileFormat::Pptx, Ocr::default()).unwrap();
    let blank = chunks.next().unwrap().unwrap();
    assert_eq!(blank.page.unwrap().get(), 1);
    assert!(blank.markdown.trim().is_empty());
    let first = chunks.next().unwrap().unwrap();
    assert_eq!(first.page.unwrap().get(), 2);
    assert!(first.markdown.contains("First filename"));
    assert!(matches!(
        chunks.next().unwrap(),
        Err(ConversionError::InvalidDocument(_))
    ));
    assert!(chunks.next().is_none());
    assert!(chunks.next().is_none());
}

#[test]
fn rejects_forced_ocr_before_opening_the_input() {
    let ocr = Ocr {
        mode: x2md::OcrMode::Force,
        ..Ocr::default()
    };
    assert!(matches!(
        x2md::convert(&b"invalid"[..], FileFormat::Pptx, ocr),
        Err(ConversionError::UnsupportedOcrMode {
            format: FileFormat::Pptx,
            ..
        })
    ));
}

#[test]
fn preserves_slide_text_lists_tables_links_and_speaker_notes() {
    let shapes = r#"<p:sp><p:nvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Title</a:t></a:r></a:p></p:txBody></p:sp>
    <p:sp><p:txBody><a:p><a:pPr><a:buChar char="•"/></a:pPr><a:r><a:t>Item</a:t></a:r></a:p><a:p><a:r><a:rPr><a:hlinkClick r:id="link"/></a:rPr><a:t>Site</a:t></a:r></a:p></p:txBody></p:sp>
    <p:graphicFrame><a:tbl><a:tr><a:tc><a:txBody><a:p><a:r><a:t>A|B</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl></p:graphicFrame>"#;
    let notes = format!(
        r#"<p:notes xmlns:p="{P}" xmlns:a="{A}"><p:cSld><p:spTree><p:sp><p:nvSpPr><p:nvPr><p:ph type="body"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Speaker text</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:notes>"#
    );
    let rels = format!(
        r#"<Relationships xmlns="{REL}"><Relationship Id="link" Type="{R}/hyperlink" Target="https://example.com" TargetMode="External"/><Relationship Id="notes" Type="{R}/notesSlide" Target="../notesSlides/notes1.xml"/></Relationships>"#
    );
    let input = deck(
        &slide(shapes),
        &[
            ("ppt/slides/_rels/slide1.xml.rels", rels),
            ("ppt/notesSlides/notes1.xml", notes),
        ],
    );
    let markdown = convert(input.path()).unwrap();
    for expected in [
        "## Title",
        "- Item",
        "[Site](https://example.com)",
        "|A\\|B|",
        "### Notes\n\nSpeaker text",
    ] {
        assert!(markdown.contains(expected), "missing {expected}");
    }
}
#[test]
fn rejects_a_slide_from_a_foreign_xml_namespace() {
    let xml = slide(&text_shape("Wrong format")).replace(P, "urn:foreign");
    let input = deck(&xml, &[]);
    let error = convert(input.path()).expect_err("a foreign XML element is not a PowerPoint slide");
    assert!(error.to_string().contains("ppt/slides/slide1.xml"));
}

fn chart_from_plot(plot: &str) -> Deck {
    chart_with_instances(plot, 1)
}
fn chart_with_instances(plot: &str, instances: usize) -> Deck {
    let shapes = r#"<p:graphicFrame xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart r:id="chart"/></p:graphicFrame>"#;
    deck(
        &slide(&shapes.repeat(instances)),
        &[
            (
                "ppt/slides/_rels/slide1.xml.rels",
                format!(
                    r#"<Relationships xmlns="{REL}"><Relationship Id="chart" Type="{R}/chart" Target="../charts/chart1.xml"/></Relationships>"#
                ),
            ),
            (
                "ppt/charts/chart1.xml",
                format!(
                    r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart><c:plotArea>{plot}</c:plotArea></c:chart></c:chartSpace>"#
                ),
            ),
        ],
    )
}
fn chart_deck(index: &str, series_count: usize, category: &str) -> Deck {
    let series = format!(r#"<c:ser><c:tx><c:v>Sales</c:v></c:tx><c:cat><c:strLit><c:pt idx="0"><c:v>{category}</c:v></c:pt></c:strLit></c:cat><c:val><c:numLit><c:pt idx="{index}"><c:v>10</c:v></c:pt></c:numLit></c:val></c:ser>"#).repeat(series_count);
    chart_from_plot(&format!("<c:barChart>{series}</c:barChart>"))
}
fn cache_points(points: &[(usize, &str)]) -> String {
    points
        .iter()
        .map(|(index, value)| format!(r#"<c:pt idx="{index}"><c:v>{value}</c:v></c:pt>"#))
        .collect()
}
fn xy_series(name: &str, x: &[(usize, &str)], y: &[(usize, &str)]) -> String {
    format!(
        "<c:ser><c:tx><c:v>{name}</c:v></c:tx><c:xVal><c:numLit>{}</c:numLit></c:xVal><c:yVal><c:numLit>{}</c:numLit></c:yVal></c:ser>",
        cache_points(x),
        cache_points(y)
    )
}
#[test]
fn rejects_chart_indices_that_overflow_the_row_count() {
    let input = chart_deck(&usize::MAX.to_string(), 1, "North");
    let error =
        convert(input.path()).expect_err("an oversized chart index must not wrap or disappear");
    assert!(error.to_string().contains("ppt/charts/chart1.xml"));
}

#[test]
fn rejects_a_chart_whose_relationship_is_missing() {
    let shapes = r#"<p:graphicFrame xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart r:id="missing"/></p:graphicFrame>"#;
    let input = deck(&slide(shapes), &[]);
    assert!(
        convert(input.path()).is_err(),
        "a referenced chart must not silently disappear"
    );
}

#[test]
fn preserves_valid_chart_data() {
    let input = chart_deck("0", 1, "North");
    let markdown = convert(input.path()).unwrap();
    assert!(markdown.contains("|North|10|"));
}

#[test]
fn rejects_malformed_or_excessive_chart_indices() {
    for index in ["-1", "not-a-number", "100000"] {
        let input = chart_deck(index, 1, "North");
        assert!(
            convert(input.path()).is_err(),
            "accepted chart index {index}"
        );
    }
}

#[test]
fn limits_the_grid_created_by_sparse_chart_data() {
    let input = chart_deck("99999", 10, "North");
    let error =
        convert(input.path()).expect_err("a tiny cache must not expand into an unbounded table");
    assert!(error.to_string().contains("cell limit"));
}

#[test]
fn preserves_an_empty_chart_category() {
    let input = chart_deck("0", 1, "");
    let markdown = convert(input.path()).expect("an empty category is still a data point");
    assert!(markdown.contains("||10|"));
}

#[test]
fn rejects_a_foreign_office_document_relationship() {
    let input = deck(
        &slide(&text_shape("Wrong relationship")),
        &[(
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{REL}"><Relationship Id="main" Type="urn:foreign/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#
            ),
        )],
    );
    assert!(
        convert(input.path()).is_err(),
        "a matching suffix does not make a relationship an Office document"
    );
}

#[test]
fn rejects_ambiguous_main_relationships() {
    let input = deck(
        &slide(&text_shape("Ambiguous document")),
        &[(
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{REL}"><Relationship Id="first" Type="{R}/officeDocument" Target="ppt/presentation.xml"/><Relationship Id="second" Type="{R}/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#
            ),
        )],
    );
    let error = convert(input.path())
        .expect_err("choosing a main document must not depend on hash iteration order");
    assert!(error.to_string().contains("Ambiguous officeDocument"));
}

#[test]
fn rejects_a_small_ragged_table_that_expands_past_the_cell_budget() {
    let wide_row = format!("<a:tr>{}</a:tr>", "<a:tc/>".repeat(1001));
    let rows = format!("{wide_row}{}", "<a:tr/>".repeat(1000));
    let input = deck(
        &slide(&format!(
            "<p:graphicFrame><a:tbl>{rows}</a:tbl></p:graphicFrame>"
        )),
        &[],
    );
    let error = convert(input.path())
        .map(|_| ())
        .expect_err("padding must respect the same cell budget as charts");
    assert!(error.to_string().contains("Table cell limit"));
}

#[test]
fn bounds_the_bytes_created_by_table_escaping() {
    let value = "\\".repeat(7 << 20);
    let table = format!(
        "<p:graphicFrame><a:tbl><a:tr><a:tc><a:txBody><a:p><a:r><a:t>{value}</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl></p:graphicFrame>"
    );
    let input = deck(&slide(&table), &[]);
    let error = convert(input.path())
        .map(|_| ())
        .expect_err("one cell must not bypass the output byte budget");
    assert!(
        error.to_string().contains("Table byte limit")
            || error.to_string().contains("Markdown limit")
    );
}

#[test]
fn preserves_each_xy_series_coordinates() {
    let a = xy_series("A", &[(0, "1"), (1, "2")], &[(0, "10"), (1, "20")]);
    let b = xy_series("B", &[(0, "100"), (1, "200")], &[(0, "30"), (1, "40")]);
    let input = chart_from_plot(&format!("<c:scatterChart>{a}{b}</c:scatterChart>"));
    let markdown = convert(input.path()).unwrap();
    for row in ["|A|1|10|", "|A|2|20|", "|B|100|30|", "|B|200|40|"] {
        assert!(markdown.contains(row), "missing coordinate row {row}");
    }
}

#[test]
fn preserves_multilevel_categories_and_parent_spans() {
    let leaf = cache_points(&[(0, "Jan"), (1, "Feb"), (2, "Jan"), (3, "Feb")]);
    let parent = cache_points(&[(0, "2026"), (2, "2027")]);
    let values = cache_points(&[(0, "10"), (1, "20"), (2, "30"), (3, "40")]);
    let series = format!(
        "<c:ser><c:tx><c:v>Sales</c:v></c:tx><c:cat><c:multiLvlStrRef><c:multiLvlStrCache><c:ptCount val=\"4\"/><c:lvl>{leaf}</c:lvl><c:lvl>{parent}</c:lvl></c:multiLvlStrCache></c:multiLvlStrRef></c:cat><c:val><c:numLit>{values}</c:numLit></c:val></c:ser>"
    );
    let input = chart_from_plot(&format!("<c:barChart>{series}</c:barChart>"));
    let markdown =
        convert(input.path()).expect("indices in different category levels are independent");
    for row in [
        "|2026 / Jan|10|",
        "|2026 / Feb|20|",
        "|2027 / Jan|30|",
        "|2027 / Feb|40|",
    ] {
        assert!(markdown.contains(row), "missing category row {row}");
    }
}

#[test]
fn keeps_shared_xy_axes_in_the_compact_table() {
    let x = [(0, "1"), (1, "2")];
    let a = xy_series("A", &x, &[(0, "10"), (1, "20")]);
    let b = xy_series("B", &x, &[(0, "30"), (1, "40")]);
    let input = chart_from_plot(&format!("<c:scatterChart>{a}{b}</c:scatterChart>"));
    let markdown = convert(input.path()).unwrap();
    assert!(markdown.contains("|Category|A|B|"));
    assert!(markdown.contains("|1|10|30|"));
    assert!(markdown.contains("|2|20|40|"));
}

#[test]
fn preserves_repeated_and_unsorted_xy_coordinates() {
    let a = xy_series("A", &[(0, "2"), (1, "2")], &[(0, "10"), (1, "20")]);
    let b = xy_series("B", &[(0, "100"), (1, "50")], &[(0, "30"), (1, "40")]);
    let input = chart_from_plot(&format!("<c:scatterChart>{a}{b}</c:scatterChart>"));
    let markdown = convert(input.path()).unwrap();
    let rows = ["|A|2|10|", "|A|2|20|", "|B|100|30|", "|B|50|40|"];
    let positions: Vec<_> = rows
        .iter()
        .map(|row| markdown.find(row).expect("lost a point"))
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
}

fn hierarchical_series(levels: &[String], count: usize, values: &[(usize, &str)]) -> String {
    let levels: String = levels
        .iter()
        .map(|level| format!("<c:lvl>{level}</c:lvl>"))
        .collect();
    format!(
        "<c:ser><c:tx><c:v>Sales</c:v></c:tx><c:cat><c:multiLvlStrRef><c:multiLvlStrCache><c:ptCount val=\"{count}\"/>{levels}</c:multiLvlStrCache></c:multiLvlStrRef></c:cat><c:val><c:numLit>{}</c:numLit></c:val></c:ser>",
        cache_points(values)
    )
}

#[test]
fn does_not_carry_a_subgroup_into_a_different_parent() {
    let levels = [
        cache_points(&[(0, "Jan"), (1, "Feb"), (2, "Mar")]),
        cache_points(&[(0, "Q1")]),
        cache_points(&[(0, "2026"), (2, "2027")]),
    ];
    let series = hierarchical_series(&levels, 3, &[(0, "10"), (1, "20"), (2, "30")]);
    let input = chart_from_plot(&format!("<c:barChart>{series}</c:barChart>"));
    let markdown = convert(input.path()).unwrap();
    assert!(markdown.contains("|2026 / Q1 / Jan|10|"));
    assert!(markdown.contains("|2026 / Q1 / Feb|20|"));
    assert!(markdown.contains("|2027 / Mar|30|"));
    assert!(!markdown.contains("2027 / Q1"));
}

#[test]
fn preserves_parent_labels_when_leaf_labels_are_missing() {
    let levels = [
        cache_points(&[(0, "Jan"), (3, "Apr")]),
        cache_points(&[(0, "2026")]),
    ];
    let series = hierarchical_series(&levels, 4, &[(0, "10"), (1, "20"), (2, "30"), (3, "40")]);
    let input = chart_from_plot(&format!("<c:barChart>{series}</c:barChart>"));
    let markdown = convert(input.path()).unwrap();
    assert!(markdown.contains("|2026 / Jan|10|"));
    assert!(markdown.contains("|2026|20|"));
    assert!(markdown.contains("|2026|30|"));
    assert!(markdown.contains("|2026 / Apr|40|"));
}

#[test]
fn still_rejects_duplicate_indices_within_one_level() {
    let levels = [
        cache_points(&[(0, "Jan"), (0, "Feb")]),
        cache_points(&[(0, "2026")]),
    ];
    let series = hierarchical_series(&levels, 1, &[(0, "10")]);
    let input = chart_from_plot(&format!("<c:barChart>{series}</c:barChart>"));
    let error = convert(input.path())
        .map(|_| ())
        .expect_err("duplicates within a level are invalid");
    assert!(error.to_string().contains("Duplicate chart point index"));
}

#[test]
fn bounds_hierarchy_expansion_before_rendering_labels() {
    let levels = vec![cache_points(&[(0, "A")]); 11];
    let series = hierarchical_series(&levels, 100000, &[(0, "10")]);
    let input = chart_from_plot(&format!("<c:barChart>{series}</c:barChart>"));
    let error = convert(input.path())
        .map(|_| ())
        .expect_err("hierarchy work must be bounded too");
    assert!(error.to_string().contains("cell limit"));
}

#[test]
fn bounds_the_combined_size_of_independent_series() {
    let series: String = ["A", "B", "C", "D"]
        .iter()
        .map(|name| xy_series(name, &[(99999, name)], &[(99999, "10")]))
        .collect();
    let input = chart_from_plot(&format!("<c:scatterChart>{series}</c:scatterChart>"));
    let error = convert(input.path())
        .map(|_| ())
        .expect_err("separate series must share one output budget");
    assert!(error.to_string().contains("cell limit"));
}

#[test]
fn bounds_the_bytes_created_by_repeated_parent_labels() {
    let parent = "A".repeat(1 << 20);
    let leaf: Vec<_> = (0..100).map(|index| (index, "Month")).collect();
    let levels = [cache_points(&leaf), cache_points(&[(0, &parent)])];
    let series = hierarchical_series(&levels, 100, &[(0, "10")]);
    let input = chart_from_plot(&format!("<c:barChart>{series}</c:barChart>"));
    let error = convert(input.path())
        .map(|_| ())
        .expect_err("small cached data must not expand without a byte bound");
    assert!(error.to_string().contains("Table byte limit"));
}

#[test]
fn bounds_the_combined_markdown_of_repeated_charts_on_one_slide() {
    let parent = "P".repeat(1 << 17);
    let series = hierarchical_series(
        &[
            cache_points(&[(0, "Jan"), (99, "Dec")]),
            cache_points(&[(0, &parent)]),
        ],
        100,
        &[(0, "10")],
    );
    let input = chart_with_instances(&format!("<c:barChart>{series}</c:barChart>"), 4);
    let error = convert(input.path())
        .map(|_| ())
        .expect_err("bounded tables must not create an unbounded slide");
    assert!(error.to_string().contains("Slide Markdown limit"));
}

#[test]
fn keeps_link_text_but_omits_unsafe_destinations() {
    let shapes = r#"<p:sp><p:txBody><a:p><a:r><a:rPr><a:hlinkClick r:id="link"/></a:rPr><a:t>Click</a:t></a:r></a:p></p:txBody></p:sp>"#;
    for target in [
        "javascript:alert(1)",
        "data:text/html,test",
        "file:///etc/passwd",
        "https:",
        "https://example.com/&#10;bad",
    ] {
        let rels = format!(
            r#"<Relationships xmlns="{REL}"><Relationship Id="link" Type="{R}/hyperlink" Target="{target}" TargetMode="External"/></Relationships>"#
        );
        let input = deck(
            &slide(shapes),
            &[("ppt/slides/_rels/slide1.xml.rels", rels)],
        );
        let markdown = convert(input.path()).unwrap();
        assert_eq!(markdown.trim(), "Click");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn rejects_repeated_long_links_without_aborting_under_a_memory_limit() {
    const CHILD: &str = "X2MD_PPTX_LINK_MEMORY_TEST";
    if std::env::var_os(CHILD).is_some() {
        let runs =
            r#"<a:r><a:rPr><a:hlinkClick r:id="link"/></a:rPr><a:t>x</a:t></a:r>"#.repeat(4000);
        let target = format!("https://example.com/{}", "p".repeat(64 << 10));
        let shapes = format!("<p:sp><p:txBody><a:p>{runs}</a:p></p:txBody></p:sp>");
        let rels = format!(
            r#"<Relationships xmlns="{REL}"><Relationship Id="link" Type="{R}/hyperlink" Target="{target}" TargetMode="External"/></Relationships>"#
        );
        let input = deck(
            &slide(&shapes),
            &[("ppt/slides/_rels/slide1.xml.rels", rels)],
        );
        assert!(
            matches!(convert(input.path()), Err(ConversionError::InvalidDocument(reason)) if reason.contains("Markdown limit"))
        );
        return;
    }
    let output = std::process::Command::new("sh")
        .args([
            "-c",
            "set -e\nulimit -c 0\nulimit -v 524288\nexec \"$@\"",
            "pptx-memory-test",
        ])
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "rejects_repeated_long_links_without_aborting_under_a_memory_limit",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "PPTX subprocess failed ({}): {} {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn validates_list_start_numbers_before_emitting_markdown() {
    for (start, expected) in [
        ("7", Some("7. Item")),
        ("&lt;img src=x onerror=alert(1)&gt;", None),
        ("0", None),
        ("-1", None),
        ("1000000000", None),
    ] {
        let shape = format!(
            r#"<p:sp><p:txBody><a:p><a:pPr><a:buAutoNum type="arabicPeriod" startAt="{start}"/></a:pPr><a:r><a:t>Item</a:t></a:r></a:p></p:txBody></p:sp>"#
        );
        let input = deck(&slide(&shape), &[]);
        match expected {
            Some(expected) => assert_eq!(convert(input.path()).unwrap().trim(), expected),
            None => assert!(
                matches!(convert(input.path()), Err(ConversionError::InvalidDocument(reason)) if reason.contains("list start"))
            ),
        }
    }
}
