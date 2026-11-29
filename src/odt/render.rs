use super::styles::{RunStyle, Styles, number};
use super::{TABLE, TEXT};
use crate::markdown::{escape_paragraph_start, push_destination, push_text};
use crate::package::{
    self,
    images::{Pngs, SaveImage, relative_path},
    invalid,
};
use crate::{ConversionError, ConversionWarning, MarkdownChunk};
use quick_xml::{Reader, events::Event};
use roxmltree::Node;
use std::borrow::Cow;
use std::io::{Read, Seek};
use std::ops::Range;
use zip::ZipArchive;

const DRAW: &str = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
const SVG: &str = "urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0";
const XLINK: &str = "http://www.w3.org/1999/xlink";
const MATH: &str = mt_mathml::NAMESPACE;
const MAX_MARKDOWN: usize = 64 << 20;
const MAX_FORMULA: usize = 1 << 20;

type Result<T> = std::result::Result<T, ConversionError>;

pub(super) fn render<'a>(
    zip: ZipArchive<impl Read + Seek>,
    body: Node<'a, '_>,
    styles: Styles<'a>,
    save: Option<&mut SaveImage<'_>>,
) -> Result<MarkdownChunk> {
    let mut renderer = Renderer {
        zip,
        styles,
        pngs: save.map(Pngs::new),
        warnings: Vec::new(),
    };
    let mut markdown = String::new();
    renderer.blocks(body, &mut markdown, &mut Flow::default())?;
    Ok(MarkdownChunk {
        markdown,
        warnings: renderer.warnings,
        ..Default::default()
    })
}

struct Renderer<'a, 's, 'callback, R> {
    zip: ZipArchive<R>,
    styles: Styles<'a>,
    pngs: Option<Pngs<'s, 'callback>>,
    warnings: Vec<ConversionWarning>,
}

impl<'a, R: Read + Seek> Renderer<'a, '_, '_, R> {
    fn blocks(
        &mut self,
        parent: Node<'a, '_>,
        out: &mut String,
        flow: &mut Flow<'_>,
    ) -> Result<()> {
        for node in parent.children() {
            match tag(node) {
                (TEXT, "p" | "h") | (DRAW, "frame" | "a") => {
                    let start = out.len();
                    let saved = *flow;
                    flow.paragraph(out);
                    let heading = node.has_tag_name((TEXT, "h"));
                    if heading {
                        let level = node
                            .attribute((TEXT, "outline-level"))
                            .and_then(|level| level.parse::<usize>().ok())
                            .unwrap_or(1)
                            .clamp(1, 6);
                        out.push_str(&"######"[..level]);
                        out.push(' ');
                    }
                    let content_start = out.len();
                    self.paragraph(node, out, false)?;
                    if out.len() == content_start {
                        out.truncate(start);
                        *flow = saved;
                    } else {
                        if !heading {
                            escape_paragraph_start(out, content_start);
                        }
                        out.push('\n');
                    }
                }
                (TEXT, "section") if node.attribute((TEXT, "display")) != Some("none") => {
                    self.blocks(node, out, flow)?;
                }
                (TEXT, "numbered-paragraph" | "index-title") => self.blocks(node, out, flow)?,
                (TEXT, "table-of-content") => {
                    if let Some(body) = node
                        .children()
                        .find(|n| n.has_tag_name((TEXT, "index-body")))
                    {
                        self.blocks(body, out, flow)?;
                    }
                }
                (TEXT, "list") => self.list(node, out, flow)?,
                (TABLE, "table") => self.table(node, out, flow)?,
                _ => {}
            }
            room(out, 0)?;
        }
        Ok(())
    }

    fn list(&mut self, list: Node<'a, '_>, out: &mut String, flow: &mut Flow<'_>) -> Result<()> {
        let items = list
            .children()
            .filter(|n| matches!(tag(*n), (TEXT, "list-item" | "list-header")));
        if items.clone().next().is_none() {
            return Ok(());
        }
        flow.container(out);
        let mut ancestors = list.ancestors().filter(|n| n.has_tag_name((TEXT, "list")));
        let level = ancestors.clone().count();
        let mut ordered = ancestors
            .find_map(|n| n.attribute((TEXT, "style-name")))
            .and_then(|name| self.styles.list_number(name, level));
        // shortcut: Use decimal Markdown numbering, extend if custom counters or numbering across lists matter.
        for item in items {
            if item.has_tag_name((TEXT, "list-header")) {
                self.blocks(
                    item,
                    out,
                    &mut Flow {
                        margin: flow.margin,
                        marker: "",
                    },
                )?;
                separate(out);
                continue;
            }
            let decimal;
            let marker = if let Some(next) = ordered {
                let value = number(item.attribute((TEXT, "start-value"))).unwrap_or(next);
                ordered = Some(value.saturating_add(1));
                decimal = format!("{}. ", if value <= 999_999_999 { value } else { 1 });
                &decimal
            } else {
                "- "
            };
            let mut item_flow = Flow {
                margin: flow.margin + marker.len(),
                marker,
            };
            self.blocks(item, out, &mut item_flow)?;
            item_flow.finish_marker(out);
            room(out, 0)?;
        }
        Ok(())
    }

    fn table(&mut self, table: Node<'a, '_>, out: &mut String, flow: &mut Flow<'_>) -> Result<()> {
        let mut rows = Vec::new();
        table_rows(table, &mut rows);
        let mut columns = 0;
        for row in &rows {
            let width = cells(*row).try_fold(0usize, |width, cell| {
                width
                    .checked_add(count(cell.attribute((TABLE, "number-columns-repeated")))?)
                    .ok_or_else(output_limit)
            })?;
            columns = columns.max(width);
        }
        if columns == 0 {
            return Ok(());
        }

        flow.container(out);
        // shortcut: Use the first row as the header; switch to HTML tables if spans must survive.
        for (index, row) in rows.into_iter().enumerate() {
            let start = out.len();
            indent(out, flow.margin);
            out.push('|');
            let mut remaining = columns;
            for cell in cells(row) {
                let copies = count(cell.attribute((TABLE, "number-columns-repeated")))?;
                remaining -= copies;
                let start = out.len();
                out.push(' ');
                if cell.has_tag_name((TABLE, "table-cell")) {
                    let mut first = true;
                    for p in cell
                        .descendants()
                        .filter(|n| matches!(tag(*n), (TEXT, "p" | "h")))
                    {
                        // Keep text from nested lists and tables, but not from notes or comments.
                        if !p.ancestors().skip(1).take_while(|n| *n != cell).all(|n| {
                            matches!(
                                tag(n),
                                (
                                    TABLE,
                                    "table"
                                        | "table-row"
                                        | "table-cell"
                                        | "table-row-group"
                                        | "table-rows"
                                        | "table-header-rows"
                                ) | (
                                    TEXT,
                                    "section"
                                        | "list"
                                        | "list-item"
                                        | "list-header"
                                        | "numbered-paragraph"
                                )
                            )
                        }) {
                            continue;
                        }
                        if !first {
                            out.push_str("<br>");
                        }
                        first = false;
                        self.paragraph(p, out, true)?;
                    }
                }
                out.push_str(" |");
                repeat_range(out, start..out.len(), copies - 1)?;
            }
            repeat(out, "  |", remaining)?;
            out.push('\n');
            let end = out.len();
            let copies = count(row.attribute((TABLE, "number-rows-repeated")))?;
            if index == 0 {
                indent(out, flow.margin);
                out.push('|');
                repeat(out, " --- |", columns)?;
                out.push('\n');
            }
            repeat_range(out, start..end, copies - 1)?;
        }
        Ok(())
    }

    fn paragraph(&mut self, node: Node<'a, '_>, out: &mut String, cell: bool) -> Result<()> {
        let mut inline = Inline {
            start: out.len(),
            out,
            space: false,
            cell,
        };
        let style = self.styles.paragraph(node);
        match tag(node) {
            (DRAW, "frame") => self.frame(node, &mut inline),
            (DRAW, "a") => self.link(node, &mut inline, style),
            _ => self.inline(node, &mut inline, style),
        }
    }

    fn inline(
        &mut self,
        parent: Node<'a, '_>,
        line: &mut Inline<'_>,
        style: RunStyle,
    ) -> Result<()> {
        for node in parent.children() {
            if node.is_text() {
                line.text(node.text().unwrap_or_default(), style)?;
            } else {
                match tag(node) {
                    (TEXT, _) if node.attribute((TEXT, "display")) == Some("none") => {}
                    (TEXT, "s") => {
                        line.flush_space();
                        repeat(line.out, "&#32;", count(node.attribute((TEXT, "c")))?)?;
                    }
                    (TEXT, "tab") => {
                        line.flush_space();
                        line.out.push_str("&#9;");
                    }
                    (TEXT, "line-break") => {
                        line.space = false;
                        line.out.push_str("<br>");
                    }
                    (TEXT | DRAW, "a") => self.link(node, line, style)?,
                    // shortcut: Omit note bodies, add Markdown footnotes if needed.
                    (
                        TEXT,
                        "note" | "tracked-changes" | "change" | "change-start" | "change-end",
                    ) => {}
                    (TEXT, "hidden-text")
                        if matches!(node.attribute((TEXT, "is-hidden")), Some("true" | "1")) => {}
                    (TEXT, _) => self.inline(node, line, self.styles.run(node, "text", style))?,
                    (DRAW, "frame") => self.frame(node, line)?,
                    (MATH, "math") => self.math(latex(node), line),
                    _ => {}
                }
            }
            room(line.out, 0)?;
        }
        Ok(())
    }

    fn link(&mut self, node: Node<'a, '_>, line: &mut Inline<'_>, style: RunStyle) -> Result<()> {
        let url = node
            .attribute((XLINK, "href"))
            .map(str::trim)
            .filter(|url| safe_link(url));
        if url.is_some() {
            line.flush_space();
            line.out.push('[');
        }
        self.inline(node, line, self.styles.run(node, "text", style))?;
        if let Some(url) = url {
            line.out.push_str("](");
            push_limited(line.out, url, push_destination)?;
            line.out.push(')');
        } else {
            self.warn(
                "odt_skipped_link",
                "A hyperlink target is missing or unsupported.",
            );
        }
        Ok(())
    }

    fn frame(&mut self, frame: Node<'a, '_>, line: &mut Inline<'_>) -> Result<()> {
        if let Some(object) = frame.children().find(|n| n.has_tag_name((DRAW, "object"))) {
            let formula = if let Some(math) = object
                .descendants()
                .find(|n| n.has_tag_name((MATH, "math")))
            {
                latex(math)
            } else if let Some(path) = object.attribute((XLINK, "href")).and_then(local_part) {
                let part = format!("{path}/content.xml");
                match package::text(&mut self.zip, "ODT", &part, MAX_FORMULA as u64) {
                    Ok(xml) => xml.as_deref().and_then(packaged_latex),
                    Err(error @ ConversionError::Read(_)) => return Err(error),
                    Err(_) => None,
                }
            } else {
                None
            };
            self.math(formula, line);
            return Ok(());
        }

        let desc = frame
            .children()
            .find(|n| n.has_tag_name((SVG, "desc")))
            .and_then(|n| n.text())
            .filter(|text| !text.trim().is_empty())
            .or_else(|| {
                frame
                    .children()
                    .find(|n| n.has_tag_name((SVG, "title")))
                    .and_then(|n| n.text())
            })
            .unwrap_or_default();
        if let Some(image) = frame.children().find(|n| n.has_tag_name((DRAW, "image"))) {
            if let Some(pngs) = &mut self.pngs {
                // shortcut: Export embedded PNGs from Pictures/, extend when other image formats are needed.
                let path = image
                    .attribute((XLINK, "href"))
                    .and_then(local_part)
                    .filter(|path| {
                        path.starts_with("Pictures/")
                            && path
                                .rsplit_once('.')
                                .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("png"))
                    });
                if let Some(path) = path
                    && let Some(saved) = pngs.export(&mut self.zip, "ODT", &path)?
                {
                    line.flush_space();
                    line.out.push_str("![");
                    line.text(desc, RunStyle::default())?;
                    line.space = false;
                    line.out.push_str("](");
                    push_limited(line.out, &saved, push_destination)?;
                    line.out.push(')');
                    return Ok(());
                }
                self.warn(
                    "odt_skipped_image",
                    "A drawing could not be exported as an embedded PNG.",
                );
            }
            line.text(desc, RunStyle::default())?;
        } else if let Some(text) = frame
            .children()
            .find(|n| n.has_tag_name((DRAW, "text-box")))
        {
            for (index, p) in text
                .children()
                .filter(|n| matches!(tag(*n), (TEXT, "p" | "h")))
                .enumerate()
            {
                if index != 0 {
                    line.space = false;
                    line.out.push_str("<br>");
                }
                self.inline(p, line, self.styles.paragraph(p))?;
            }
        } else {
            line.text(desc, RunStyle::default())?;
        }
        Ok(())
    }

    fn math(&mut self, formula: Option<String>, line: &mut Inline<'_>) {
        line.flush_space();
        if let Some(formula) = formula {
            if line.out.ends_with('$') {
                line.out.push(' ');
            }
            line.out.push('$');
            for c in formula.trim().chars() {
                match c {
                    '|' if line.cell => line.out.push_str(r"\|"),
                    '\r' | '\n' => line.out.push(' '),
                    _ => line.out.push(c),
                }
            }
            line.out.push('$');
        } else {
            line.out.push_str(r"\[Unsupported object\]");
            self.warn(
                "odt_object_unsupported",
                "An embedded object could not be converted to LaTeX.",
            );
        }
    }

    fn warn(&mut self, code: &'static str, message: &str) {
        if !self.warnings.iter().any(|warning| warning.code == code) {
            self.warnings.push(ConversionWarning {
                code,
                message: message.into(),
                page: None,
            });
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Flow<'a> {
    margin: usize,
    marker: &'a str,
}

impl Flow<'_> {
    fn paragraph(&mut self, out: &mut String) {
        if self.marker.is_empty() {
            separate(out);
        }
        indent(out, self.margin - self.marker.len());
        out.push_str(std::mem::take(&mut self.marker));
    }

    fn finish_marker(&mut self, out: &mut String) {
        if !self.marker.is_empty() {
            self.paragraph(out);
            out.push('\n');
        }
    }

    fn container(&mut self, out: &mut String) {
        if self.marker.is_empty() {
            separate(out);
        } else {
            // A blank line after an otherwise empty marker ends the item before its child list.
            self.finish_marker(out);
        }
    }
}

struct Inline<'a> {
    start: usize,
    out: &'a mut String,
    space: bool,
    cell: bool,
}

impl Inline<'_> {
    fn flush_space(&mut self) {
        if std::mem::take(&mut self.space)
            && self.out.len() > self.start
            && !self.out.ends_with("<br>")
        {
            self.out.push(' ');
        }
    }

    fn text(&mut self, text: &str, style: RunStyle) -> Result<()> {
        let value = text.trim_ascii();
        if value.is_empty() {
            self.space |= !text.is_empty();
            return Ok(());
        }
        self.space |= text.starts_with(|c: char| c.is_ascii_whitespace());
        self.flush_space();
        let tags = [
            (style.bold == Some(true)).then_some(("<strong>", "</strong>")),
            (style.italic == Some(true)).then_some(("<em>", "</em>")),
            style.position,
        ];
        for (open, _) in tags.iter().flatten() {
            self.out.push_str(open);
        }
        for (index, word) in value.split_ascii_whitespace().enumerate() {
            if index > 0 {
                self.out.push(' ');
            }
            push_limited(self.out, word, push_text)?;
        }
        for (_, close) in tags.into_iter().rev().flatten() {
            self.out.push_str(close);
        }
        self.space = text.ends_with(|c: char| c.is_ascii_whitespace());
        Ok(())
    }
}

fn tag<'a>(node: Node<'a, '_>) -> (&'a str, &'a str) {
    let tag = node.tag_name();
    (tag.namespace().unwrap_or_default(), tag.name())
}

fn table_rows<'a, 'input>(table: Node<'a, 'input>, rows: &mut Vec<Node<'a, 'input>>) {
    for node in table.children() {
        match tag(node) {
            (TABLE, "table-row") => rows.push(node),
            (TABLE, "table-header-rows" | "table-rows" | "table-row-group") => {
                table_rows(node, rows)
            }
            _ => {}
        }
    }
}

fn cells<'a, 'input>(row: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    row.children()
        .filter(|n| matches!(tag(*n), (TABLE, "table-cell" | "covered-table-cell")))
}

fn indent(out: &mut String, width: usize) {
    out.extend(std::iter::repeat_n(' ', width));
}

fn separate(out: &mut String) {
    if !out.is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
}

fn count(value: Option<&str>) -> Result<usize> {
    match value {
        None => Ok(1),
        Some(value) => value
            .trim_ascii()
            .parse()
            .ok()
            .filter(|n| *n != 0)
            .ok_or_else(|| invalid("Invalid ODT repeat count.")),
    }
}

fn repeat(out: &mut String, text: &str, count: usize) -> Result<()> {
    room(out, text.len().checked_mul(count).ok_or_else(output_limit)?)?;
    for _ in 0..count {
        out.push_str(text);
    }
    Ok(())
}

fn repeat_range(out: &mut String, range: Range<usize>, count: usize) -> Result<()> {
    room(
        out,
        range.len().checked_mul(count).ok_or_else(output_limit)?,
    )?;
    for _ in 0..count {
        out.extend_from_within(range.clone());
    }
    Ok(())
}

fn push_limited(out: &mut String, mut text: &str, push: fn(&mut String, &str)) -> Result<()> {
    // Check long runs during escaping, which can multiply the input size.
    while text.len() > 4096 {
        let (chunk, rest) = text.split_at(text.floor_char_boundary(4096));
        push(out, chunk);
        room(out, 0)?;
        text = rest;
    }
    push(out, text);
    room(out, 0)
}

fn room(out: &str, bytes: usize) -> Result<()> {
    if out.len().saturating_add(bytes) > MAX_MARKDOWN {
        return Err(output_limit());
    }
    Ok(())
}

fn output_limit() -> ConversionError {
    invalid("ODT Markdown exceeds 64 MiB.")
}

fn safe_link(url: &str) -> bool {
    !url.is_empty()
        && !url.chars().any(char::is_control)
        && url.split(['/', '?', '#']).next().is_some_and(|prefix| {
            prefix.split_once(':').is_none_or(|(scheme, _)| {
                ["http", "https", "mailto"]
                    .iter()
                    .any(|known| scheme.eq_ignore_ascii_case(known))
            })
        })
}

fn local_part(href: &str) -> Option<Cow<'_, str>> {
    let href = href.strip_prefix("./").unwrap_or(href);
    if !href.contains('%') {
        return relative_path(href).then_some(Cow::Borrowed(href));
    }
    let mut decoded = Vec::with_capacity(href.len());
    let mut bytes = href.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            decoded.push((high * 16 + low) as u8);
        } else {
            decoded.push(byte);
        }
    }
    let path = String::from_utf8(decoded).ok()?;
    relative_path(&path).then_some(Cow::Owned(path))
}

fn packaged_latex(xml: &str) -> Option<String> {
    // Writer includes a MathML doctype. Skip the prolog without resolving any entities.
    let mut reader = Reader::from_str(xml);
    loop {
        let start = reader.buffer_position() as usize;
        match reader.read_event().ok()? {
            Event::Start(_) | Event::Empty(_) => {
                let doc = package::parse("ODT", "embedded formula", &xml[start..]).ok()?;
                return latex(doc.root_element());
            }
            Event::Decl(_) | Event::DocType(_) | Event::PI(_) | Event::Comment(_) => {}
            Event::Text(text) if text.trim_ascii().is_empty() => {}
            _ => return None,
        }
    }
}

fn latex(math: Node<'_, '_>) -> Option<String> {
    if !math.has_tag_name((MATH, "math")) || math.range().len() > MAX_FORMULA {
        return None;
    }
    let xml = math.document().input_text();
    let fragment = if let Some(semantics) = math
        .children()
        .find(|n| n.has_tag_name((MATH, "semantics")))
    {
        let presentation = semantics.first_element_child()?;
        Cow::Owned(format!("<math>{}</math>", &xml[presentation.range()]))
    } else {
        Cow::Borrowed(&xml[math.range()])
    };
    let formula = mt_mathml::parse(&fragment).ok()?;
    let rendered = mt_tex::to_latex_standard(&formula);
    (!rendered.trim().is_empty()).then_some(rendered)
}
