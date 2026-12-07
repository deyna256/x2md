//! Slide content in source shape order, with cached chart data and speaker notes.
//! shortcut: full master/layout inheritance and merged cells are absent; extend for layout-faithful extraction.
use crate::conversion::Chunks;
use crate::package::{self, invalid};
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, Source, markdown as md};
type Result<T> = std::result::Result<T, ConversionError>;
use roxmltree::{Document, Node};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    io::{Read, Seek},
    num::NonZeroUsize,
};
const MAX_CHART_ROWS: usize = 100_000;
const MAX_TABLE_CELLS: usize = 1_000_000;
const MAX_TABLE_BYTES: usize = 32 << 20;
const MAX_SLIDE_MARKDOWN_BYTES: usize = 32 << 20;
const MAX_XML_BYTES: usize = 128 << 20;
const MAX_SUPPORT_XML_BYTES: usize = 4 << 20;
const MAX_SLIDE_XML_BYTES: usize = 32 << 20;
const MAX_GROUP_DEPTH: usize = 128;

struct Relationship {
    target: String,
    kind: String,
    external: bool,
}
impl Relationship {
    fn has_kind(&self, expected: &str) -> bool {
        self.kind.rsplit_once('/').is_some_and(|(namespace, kind)| {
            kind == expected && namespace_matches("r", Some(namespace))
        })
    }
}

fn related_part<'a>(
    relationships: &'a HashMap<String, Relationship>,
    kind: &str,
) -> Result<Option<&'a str>> {
    let mut matching = relationships
        .values()
        .filter(|relationship| !relationship.external && relationship.has_kind(kind));
    let part = matching
        .next()
        .map(|relationship| relationship.target.as_str());
    if matching.next().is_some() {
        return Err(invalid(format!("Ambiguous {kind} relationships")));
    }
    Ok(part)
}

struct Package<R: Read + Seek> {
    zip: zip::ZipArchive<R>,
    xml_bytes_read: usize,
}
fn namespace_matches(prefix: &str, namespace: Option<&str>) -> bool {
    match prefix {
        "p" => matches!(
            namespace,
            Some(
                "http://schemas.openxmlformats.org/presentationml/2006/main"
                    | "http://purl.oclc.org/ooxml/presentationml/main"
            )
        ),
        "a" => matches!(
            namespace,
            Some(
                "http://schemas.openxmlformats.org/drawingml/2006/main"
                    | "http://purl.oclc.org/ooxml/drawingml/main"
            )
        ),
        "c" => matches!(
            namespace,
            Some(
                "http://schemas.openxmlformats.org/drawingml/2006/chart"
                    | "http://purl.oclc.org/ooxml/drawingml/chart"
            )
        ),
        "rel" => namespace == Some("http://schemas.openxmlformats.org/package/2006/relationships"),
        "r" => matches!(
            namespace,
            Some(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
                    | "http://purl.oclc.org/ooxml/officeDocument/relationships"
            )
        ),
        _ => false,
    }
}
// These prefixes name vocabularies, independently of prefixes used in the input XML.
fn is_element(node: Node<'_, '_>, qualified_name: &str) -> bool {
    let Some((prefix, name)) = qualified_name.split_once(':') else {
        return false;
    };
    node.is_element()
        && node.tag_name().name() == name
        && namespace_matches(prefix, node.tag_name().namespace())
}
fn child<'a, 'd>(node: Node<'a, 'd>, name: &str) -> Option<Node<'a, 'd>> {
    node.children().find(|child| is_element(*child, name))
}
fn descendant<'a, 'd>(node: Node<'a, 'd>, name: &str) -> Option<Node<'a, 'd>> {
    node.descendants()
        .find(|descendant| is_element(*descendant, name))
}
fn relationship_id<'a>(node: Node<'a, '_>) -> Option<&'a str> {
    node.attributes()
        .find(|attribute| attribute.name() == "id" && namespace_matches("r", attribute.namespace()))
        .map(|attribute| attribute.value())
}
fn parse_xml<'a>(xml: &'a str, part: &str, root: &str) -> Result<Document<'a>> {
    let document = package::parse("PPTX", part, xml)?;
    if !is_element(document.root_element(), root) {
        return Err(invalid(format!("Expected {root} in {part}")));
    }
    Ok(document)
}
fn escape_text(text: &str) -> String {
    let mut escaped = String::new();
    md::push_text(&mut escaped, text);
    escaped
}
fn resolve_target(source_part: &str, target: &str) -> Result<String> {
    let target = percent_encoding::percent_decode_str(target)
        .decode_utf8()
        .map_err(|_| invalid("Invalid PPTX relationship encoding"))?;
    if target.contains('\\') {
        return Err(invalid("invalid package path"));
    }
    let directory = source_part.rsplit_once('/').map_or("", |x| x.0);
    let resolved = if target.starts_with('/') {
        target.to_string()
    } else {
        format!("{directory}/{target}")
    };
    let mut segments = vec![];
    for segment in resolved.split('/') {
        match segment {
            "" | "." => (),
            ".." => {
                if segments.pop().is_none() {
                    return Err(invalid("package path escapes root"));
                }
            }
            _ => segments.push(segment),
        }
    }
    Ok(segments.join("/"))
}
impl<R: Read + Seek> Package<R> {
    fn read_xml(&mut self, name: &str, limit: usize) -> Result<Option<String>> {
        let available = limit.min(MAX_XML_BYTES.saturating_sub(self.xml_bytes_read));
        let Some(bytes) = package::bytes_counted(
            &mut self.zip,
            "PPTX",
            name,
            available as u64,
            &mut self.xml_bytes_read,
        )?
        else {
            return Ok(None);
        };
        if bytes.starts_with(&[255, 254]) || bytes.starts_with(&[254, 255]) {
            if !bytes.len().is_multiple_of(2) {
                return Err(invalid(format!("Odd UTF-16 length in {name}")));
            }
            let little_endian = bytes[0] == 255;
            let units = bytes[2..].as_chunks::<2>().0.iter().map(|pair| {
                if little_endian {
                    u16::from_le_bytes([pair[0], pair[1]])
                } else {
                    u16::from_be_bytes([pair[0], pair[1]])
                }
            });
            let decoded = char::decode_utf16(units)
                .collect::<std::result::Result<String, _>>()
                .map_err(|error| invalid(format!("Invalid UTF-16 in {name}: {error}")))?;
            return Ok(Some(decoded));
        }
        Ok(Some(String::from_utf8(bytes).map_err(|error| {
            invalid(format!("Invalid UTF-8 in {name}: {error}"))
        })?))
    }
    fn required_xml(&mut self, name: &str, limit: usize) -> Result<String> {
        self.read_xml(name, limit)?
            .ok_or_else(|| invalid(format!("missing part {name}")))
    }
    fn relationships(&mut self, part: &str) -> Result<HashMap<String, Relationship>> {
        let relationships_part = if part.is_empty() {
            "_rels/.rels".to_owned()
        } else {
            let (dir, file) = part.rsplit_once('/').unwrap_or(("", part));
            format!("{dir}/_rels/{file}.rels")
                .trim_start_matches('/')
                .to_owned()
        };
        let Some(xml) = self.read_xml(&relationships_part, MAX_SUPPORT_XML_BYTES)? else {
            return Ok(HashMap::new());
        };
        let document = parse_xml(&xml, &relationships_part, "rel:Relationships")?;
        let mut relationships = HashMap::new();
        for node in document
            .descendants()
            .filter(|node| is_element(*node, "rel:Relationship"))
        {
            let id = node
                .attribute("Id")
                .ok_or_else(|| invalid("relationship ID missing"))?;
            let target = node
                .attribute("Target")
                .ok_or_else(|| invalid("relationship target missing"))?;
            let external = node.attribute("TargetMode") == Some("External");
            let target = if external {
                target.to_owned()
            } else {
                resolve_target(part, target)?
            };
            if relationships
                .insert(
                    id.to_owned(),
                    Relationship {
                        target,
                        kind: node
                            .attribute("Type")
                            .ok_or_else(|| {
                                invalid(format!(
                                    "Missing relationship type in {relationships_part}"
                                ))
                            })?
                            .to_owned(),
                        external,
                    },
                )
                .is_some()
            {
                return Err(invalid("duplicate relationship ID"));
            }
        }
        Ok(relationships)
    }
}
fn plain_text(node: Node<'_, '_>) -> String {
    let mut text = String::new();
    for descendant in node.descendants() {
        if is_element(descendant, "a:t") {
            text.push_str(descendant.text().unwrap_or(""));
        } else if is_element(descendant, "a:br")
            || (is_element(descendant, "a:p") && !text.is_empty())
        {
            text.push('\n');
        }
    }
    text
}
fn render_paragraph(
    paragraph: Node<'_, '_>,
    relationships: &HashMap<String, Relationship>,
) -> Result<String> {
    let mut output = String::new();
    for run in paragraph.children().filter(Node::is_element) {
        if is_element(run, "a:br") {
            push_slide_text(&mut output, "<br>")?;
            continue;
        }
        if !(is_element(run, "a:r") || is_element(run, "a:fld")) {
            continue;
        }
        let mut value = String::new();
        push_escaped(&mut value, &plain_text(run), md::push_text)?;
        let properties = child(run, "a:rPr");
        if let Some(rel) = properties
            .and_then(|properties| descendant(properties, "a:hlinkClick"))
            .and_then(relationship_id)
            .and_then(|id| relationships.get(id))
            .filter(|relationship| {
                relationship.external
                    && relationship.has_kind("hyperlink")
                    && md::safe_external_link(&relationship.target)
            })
        {
            let mut destination = String::new();
            push_escaped(&mut destination, &rel.target, md::push_destination)?;
            value = format!("[{value}]({destination})");
        }
        push_slide_text(&mut output, &value)?;
    }
    Ok(output)
}
fn render_body(
    body: Node<'_, '_>,
    relationships: &HashMap<String, Relationship>,
    fallback_bullet: bool,
    cell: bool,
) -> Result<String> {
    let mut output = String::new();
    let mut was_list = false;
    for paragraph in body
        .children()
        .filter(|paragraph| is_element(*paragraph, "a:p"))
    {
        let value = render_paragraph(paragraph, relationships)?;
        if value.is_empty() {
            continue;
        }
        let properties = child(paragraph, "a:pPr");
        let level = properties
            .and_then(|properties| properties.attribute("lvl"))
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0)
            .min(8);
        let no_bullet = properties
            .and_then(|properties| child(properties, "a:buNone"))
            .is_some();
        let numbering = properties.and_then(|properties| child(properties, "a:buAutoNum"));
        let bullet = !no_bullet
            && (fallback_bullet
                || numbering.is_some()
                || properties
                    .and_then(|properties| child(properties, "a:buChar"))
                    .is_some());
        if !output.is_empty() {
            push_slide_text(
                &mut output,
                if cell {
                    "<br>"
                } else if bullet && was_list {
                    "\n"
                } else {
                    "\n\n"
                },
            )?;
        }
        if bullet && !cell {
            push_slide_text(&mut output, &"  ".repeat(level))?;
            if let Some(numbering) = numbering {
                let start = numbering
                    .attribute("startAt")
                    .unwrap_or("1")
                    .trim_ascii()
                    .parse::<u32>()
                    .ok()
                    .filter(|value| (1..=999_999_999).contains(value))
                    .ok_or_else(|| invalid("Invalid PPTX list start value."))?;
                push_slide_text(&mut output, &format!("{start}. "))?;
            } else {
                push_slide_text(&mut output, "- ")?;
            }
        }
        let offset = output.len();
        push_slide_text(&mut output, &value)?;
        if !bullet && !cell {
            md::escape_paragraph_start(&mut output, offset);
        }
        was_list = bullet;
    }
    Ok(output)
}
fn check_table_size(rows: usize, columns: usize) -> Result<()> {
    if rows.saturating_mul(columns) > MAX_TABLE_CELLS {
        return Err(invalid("Table cell limit exceeded"));
    }
    Ok(())
}

fn render_table(
    rows: impl Iterator<Item = Vec<String>>,
    row_count: usize,
    columns: usize,
) -> Result<String> {
    check_table_size(row_count, columns)?;
    if columns == 0 {
        return Ok(String::new());
    }
    let mut output = String::new();
    for (row_index, row) in rows.enumerate() {
        if row_index >= row_count {
            return Err(invalid("Inconsistent table height"));
        }
        if row.len() > columns {
            return Err(invalid("Inconsistent table width"));
        }
        let row_bytes = row.iter().fold(columns.saturating_add(2), |bytes, cell| {
            bytes.saturating_add(cell.len())
        });
        let separator_bytes = if row_index == 0 {
            columns.saturating_mul(4).saturating_add(2)
        } else {
            0
        };
        if output
            .len()
            .saturating_add(row_bytes)
            .saturating_add(separator_bytes)
            > MAX_TABLE_BYTES
        {
            return Err(invalid("Table byte limit exceeded"));
        }
        output.push('|');
        for column in 0..columns {
            output.push_str(row.get(column).map_or("", String::as_str));
            output.push('|');
        }
        output.push('\n');
        if row_index == 0 {
            output.push('|');
            for _ in 0..columns {
                output.push_str("---|");
            }
            output.push('\n');
        }
    }
    Ok(output)
}
fn chart_points(node: Node<'_, '_>, part: &str) -> Result<BTreeMap<usize, String>> {
    let mut points = BTreeMap::new();
    for point in node
        .descendants()
        .filter(|point| is_element(*point, "c:pt"))
    {
        let index = point
            .attribute("idx")
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|index| *index < MAX_CHART_ROWS)
            .ok_or_else(|| invalid(format!("Invalid chart point index in {part}")))?;
        let value = child(point, "c:v")
            .ok_or_else(|| invalid(format!("Missing chart point value in {part}")))?
            .text()
            .unwrap_or("");
        if points.insert(index, value.to_owned()).is_some() {
            return Err(invalid(format!(
                "Duplicate chart point index {index} in {part}"
            )));
        }
    }
    Ok(points)
}
#[derive(Default, PartialEq, Eq)]
struct ChartCategories {
    // OOXML stores the leaf level first, then its ancestors.
    levels: Vec<BTreeMap<usize, String>>,
    count: usize,
}
impl ChartCategories {
    fn parse(node: Node<'_, '_>, part: &str) -> Result<Self> {
        let Some(cache) = descendant(node, "c:multiLvlStrCache") else {
            let points = chart_points(node, part)?;
            let count = points.keys().next_back().map_or(0, |index| index + 1);
            return Ok(Self {
                levels: vec![points],
                count,
            });
        };
        let levels = cache
            .children()
            .filter(|node| is_element(*node, "c:lvl"))
            .map(|node| chart_points(node, part))
            .collect::<Result<Vec<_>>>()?;
        let highest = levels
            .iter()
            .filter_map(|level| level.keys().next_back())
            .max()
            .map_or(0, |index| index + 1);
        let count = match child(cache, "c:ptCount") {
            Some(node) => node
                .attribute("val")
                .and_then(|value| value.trim().parse::<usize>().ok())
                .filter(|count| *count <= MAX_CHART_ROWS && *count >= highest)
                .ok_or_else(|| invalid(format!("Invalid category count in {part}")))?,
            None => highest,
        };
        check_table_size(count, levels.len())?;
        Ok(Self { levels, count })
    }
    fn label(&self, index: usize) -> Cow<'_, str> {
        if index >= self.count {
            return Cow::Borrowed("");
        }
        let Some(leaf) = self.levels.first() else {
            return Cow::Borrowed("");
        };
        let leaf = leaf.get(&index).map_or("", String::as_str);
        if self.levels.len() == 1 {
            return Cow::Borrowed(leaf);
        }
        let mut labels = Vec::new();
        let mut parent_start = 0;
        for level in self.levels[1..].iter().rev() {
            // A subgroup from an earlier parent must not cross a parent boundary.
            if let Some((start, label)) = level.range(parent_start..=index).next_back() {
                parent_start = *start;
                if !label.is_empty() {
                    labels.push(label.as_str());
                }
            }
        }
        if !leaf.is_empty() {
            labels.push(leaf);
        }
        Cow::Owned(labels.join(" / "))
    }
}

struct ChartSeries {
    name: String,
    categories: ChartCategories,
    values: BTreeMap<usize, String>,
}
impl ChartSeries {
    fn row_count(&self) -> usize {
        self.categories
            .count
            .max(self.values.keys().next_back().map_or(0, |index| index + 1))
    }
    fn value(&self, index: usize) -> &str {
        self.values.get(&index).map_or("", String::as_str)
    }
}

fn render_chart(xml: &str, part: &str) -> Result<String> {
    let document = parse_xml(xml, part, "c:chartSpace")?;
    let root = document.root_element();
    let mut output = descendant(root, "c:title")
        .map(|node| format!("### Chart: {}\n\n", escape_text(&plain_text(node))))
        .unwrap_or_default();
    let mut series = Vec::new();
    for node in root.descendants().filter(|node| is_element(*node, "c:ser")) {
        let name = child(node, "c:tx")
            .and_then(|node| descendant(node, "c:v"))
            .and_then(|node| node.text())
            .unwrap_or("Series")
            .to_owned();
        let categories = child(node, "c:cat")
            .or_else(|| child(node, "c:xVal"))
            .map(|node| ChartCategories::parse(node, part))
            .transpose()?
            .unwrap_or_default();
        let values = child(node, "c:val")
            .or_else(|| child(node, "c:yVal"))
            .map(|node| chart_points(node, part))
            .transpose()?
            .unwrap_or_default();
        series.push(ChartSeries {
            name,
            categories,
            values,
        });
    }
    let shared_categories = series
        .windows(2)
        .all(|pair| pair[0].categories == pair[1].categories);
    if shared_categories {
        let count = series.iter().map(ChartSeries::row_count).max().unwrap_or(0);
        let rows = (0..count + 1).map(|row| {
            if row == 0 {
                return std::iter::once("Category".to_owned())
                    .chain(series.iter().map(|series| escape_text(&series.name)))
                    .collect();
            }
            let index = row - 1;
            std::iter::once(escape_text(
                &series
                    .first()
                    .map_or(Cow::Borrowed(""), |series| series.categories.label(index)),
            ))
            .chain(series.iter().map(|series| escape_text(series.value(index))))
            .collect()
        });
        output.push_str(&render_table(rows, count + 1, series.len() + 1)?);
    } else {
        let count = series.iter().fold(1usize, |count, series| {
            count.saturating_add(series.row_count())
        });
        let header = vec![
            "Series".to_owned(),
            "X / Category".to_owned(),
            "Y / Value".to_owned(),
        ];
        let rows = std::iter::once(header).chain(series.iter().flat_map(|series| {
            (0..series.row_count()).map(move |index| {
                vec![
                    escape_text(&series.name),
                    escape_text(&series.categories.label(index)),
                    escape_text(series.value(index)),
                ]
            })
        }));
        output.push_str(&render_table(rows, count, 3)?);
    }
    Ok(output)
}
fn placeholder_kind<'a>(shape: Node<'a, '_>) -> Option<&'a str> {
    descendant(shape, "p:ph").map(|placeholder| placeholder.attribute("type").unwrap_or("obj"))
}

fn render_notes(package: &mut Package<impl Read + Seek>, part: &str) -> Result<String> {
    let xml = package.required_xml(part, MAX_SUPPORT_XML_BYTES)?;
    let document = parse_xml(&xml, part, "p:notes")?;
    let relationships = package.relationships(part)?;
    let mut notes = String::new();
    for shape in document
        .descendants()
        .filter(|node| is_element(*node, "p:sp") && placeholder_kind(*node) == Some("body"))
    {
        if let Some(text_body) = child(shape, "p:txBody") {
            push_slide_text(
                &mut notes,
                &render_body(text_body, &relationships, false, false)?,
            )?;
        }
    }
    Ok(notes)
}

fn push_escaped(output: &mut String, text: &str, push: fn(&mut String, &str)) -> Result<()> {
    if md::push_limited(output, text, MAX_SLIDE_MARKDOWN_BYTES, push) {
        Ok(())
    } else {
        Err(invalid("Slide Markdown limit exceeded"))
    }
}

fn push_slide_text(output: &mut String, text: &str) -> Result<()> {
    if output.len().saturating_add(text.len()) > MAX_SLIDE_MARKDOWN_BYTES {
        return Err(invalid("Slide Markdown limit exceeded"));
    }
    output.push_str(text);
    Ok(())
}

fn render_slide(package: &mut Package<impl Read + Seek>, part: &str) -> Result<String> {
    let xml = package.required_xml(part, MAX_SLIDE_XML_BYTES)?;
    let document = parse_xml(&xml, part, "p:sld")?;
    let relationships = package.relationships(part)?;
    let mut output = String::new();
    if let Some(tree) = descendant(document.root_element(), "p:spTree") {
        for shape in tree.children().filter(Node::is_element) {
            render_shape(package, shape, &relationships, &mut output, 0).map_err(|error| {
                match error {
                    ConversionError::InvalidDocument(reason) => {
                        invalid(format!("{part}: {reason}"))
                    }
                    error => error,
                }
            })?;
        }
    }
    if let Some(part) = related_part(&relationships, "notesSlide")? {
        let notes = render_notes(package, part)?;
        if !notes.is_empty() {
            push_slide_text(&mut output, "### Notes\n\n")?;
            push_slide_text(&mut output, &notes)?;
            push_slide_text(&mut output, "\n\n")?;
        }
    }
    Ok(output)
}

fn render_shape(
    package: &mut Package<impl Read + Seek>,
    shape: Node<'_, '_>,
    relationships: &HashMap<String, Relationship>,
    output: &mut String,
    depth: usize,
) -> Result<()> {
    if depth > MAX_GROUP_DEPTH {
        return Err(invalid("group nesting limit"));
    }
    if is_element(shape, "p:grpSp") {
        for child in shape.children().filter(Node::is_element) {
            render_shape(package, child, relationships, output, depth + 1)?;
        }
        return Ok(());
    }
    if is_element(shape, "p:sp") {
        let placeholder = placeholder_kind(shape).unwrap_or("");
        if ["dt", "hdr", "ftr", "sldNum"].contains(&placeholder) {
            return Ok(());
        }
        if let Some(text_body) = child(shape, "p:txBody") {
            if ["title", "ctrTitle"].contains(&placeholder) {
                push_slide_text(output, "## ")?;
                push_escaped(output, &plain_text(text_body), md::push_text)?;
            } else {
                push_slide_text(
                    output,
                    &render_body(
                        text_body,
                        relationships,
                        ["body", "obj"].contains(&placeholder),
                        false,
                    )?,
                )?
            }
            push_slide_text(output, "\n\n")?;
        }
    } else if is_element(shape, "p:pic") {
        if let Some(alt) = descendant(shape, "p:cNvPr")
            .and_then(|shape| shape.attribute("descr"))
            .filter(|text| !text.trim().is_empty())
        {
            push_escaped(output, alt, md::push_text)?;
            push_slide_text(output, "\n\n")?;
        }
    } else if is_element(shape, "p:graphicFrame") {
        if let Some(table) = descendant(shape, "a:tbl") {
            let rows = table
                .children()
                .filter(|row| is_element(*row, "a:tr"))
                .map(|row| {
                    row.children()
                        .filter(|cell| is_element(*cell, "a:tc"))
                        .map(|cell| {
                            child(cell, "a:txBody")
                                .map(|text_body| render_body(text_body, relationships, false, true))
                                .transpose()
                                .map(Option::unwrap_or_default)
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?;
            let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
            let row_count = rows.len();
            push_slide_text(output, &render_table(rows.into_iter(), row_count, columns)?)?;
            push_slide_text(output, "\n\n")?;
        } else if let Some(chart_node) = descendant(shape, "c:chart") {
            let relationship = relationship_id(chart_node)
                .and_then(|id| relationships.get(id))
                .ok_or_else(|| invalid("chart relationship missing"))?;
            if relationship.external || !relationship.has_kind("chart") {
                return Err(invalid("invalid chart relationship"));
            }
            let xml = package.required_xml(&relationship.target, MAX_SUPPORT_XML_BYTES)?;
            push_slide_text(
                output,
                &render_chart(&xml, &relationship.target).map_err(|error| match error {
                    ConversionError::InvalidDocument(reason) => {
                        invalid(format!("{}: {reason}", relationship.target))
                    }
                    error => error,
                })?,
            )?;
            push_slide_text(output, "\n\n")?;
        }
    }
    Ok(())
}
pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>> {
    ocr.mode.reject_forced(FileFormat::Pptx)?;
    let mut package = Package {
        zip: package::open(source, "PPTX")?,
        xml_bytes_read: 0,
    };
    let package_relationships = package.relationships("")?;
    let main = related_part(&package_relationships, "officeDocument")?
        .ok_or_else(|| invalid("no main relationship"))?;
    let xml = package.required_xml(main, MAX_SUPPORT_XML_BYTES)?;
    let document = parse_xml(&xml, main, "p:presentation")?;
    let relationships = package.relationships(main)?;
    let slides = document
        .descendants()
        .filter(|node| is_element(*node, "p:sldId"))
        .map(|node| {
            let relationship = relationship_id(node)
                .and_then(|id| relationships.get(id))
                .ok_or_else(|| invalid("slide relationship missing"))?;
            if relationship.external || !relationship.has_kind("slide") {
                return Err(invalid("invalid slide relationship"));
            }
            Ok(relationship.target.clone())
        })
        .collect::<Result<Vec<_>>>()?;
    let mut slides = slides.into_iter().enumerate();
    let mut finished = false;
    Ok(Box::new(std::iter::from_fn(move || {
        if finished {
            return None;
        }
        let (index, part) = slides.next()?;
        let result = render_slide(&mut package, &part).map(|mut markdown| {
            markdown.push_str("\n\n");
            MarkdownChunk {
                markdown,
                page: NonZeroUsize::new(index + 1),
                backends: vec!["pptx"],
                ..Default::default()
            }
        });
        finished = result.is_err();
        Some(result)
    })))
}
