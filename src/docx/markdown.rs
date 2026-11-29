use super::{PACKAGE_R, images::ExportImage, invalid};
use crate::{ConversionError, ConversionWarning, MarkdownChunk};
use roxmltree::{Document, Node};
use std::collections::HashMap;

mod emphasis;
use emphasis::{RunStyle, Styles};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const M: &str = mt_omml::NAMESPACE;
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const MAX_MARKDOWN_BYTES: usize = 64 << 20;

#[derive(Clone, Copy)]
enum MathLayout {
    Paragraph,
    Inline,
    Cell,
}

pub(super) fn render(
    document: &Document<'_>,
    styles: Option<&Document<'_>>,
    numbering: Option<&Document<'_>>,
    rels: Option<&Document<'_>>,
    mut images: Option<&mut ExportImage<'_>>,
) -> Result<MarkdownChunk, ConversionError> {
    let root = document.root_element();
    let body = root
        .has_tag_name((W, "document"))
        .then(|| child(root, "body"))
        .flatten()
        .ok_or_else(|| invalid("Missing DOCX document body in word/document.xml."))?;
    let style_nodes: HashMap<_, _> = elements(styles, W, "style")
        .filter_map(|n| Some((n.attribute((W, "styleId"))?, n)))
        .collect();
    let styles = Styles::new(styles, &style_nodes);
    let numbers: HashMap<_, _> = elements(numbering, W, "num")
        .filter_map(|n| Some((n.attribute((W, "numId"))?, value(n, "abstractNumId")?)))
        .collect();
    let formats: HashMap<_, _> = elements(numbering, W, "abstractNum")
        .filter_map(|n| Some((n.attribute((W, "abstractNumId"))?, n)))
        .flat_map(|(id, n)| {
            n.children()
                .filter(|n| n.has_tag_name((W, "lvl")))
                .filter_map(move |level| {
                    Some(((id, level.attribute((W, "ilvl"))?), value(level, "numFmt")?))
                })
        })
        .collect();
    let links: HashMap<_, _> = elements(rels, PACKAGE_R, "Relationship")
        .filter(|n| {
            n.attribute("TargetMode") == Some("External")
                && n.attribute("Type")
                    .is_some_and(|t| t.ends_with("/hyperlink"))
        })
        .filter_map(|n| Some((n.attribute("Id")?, n.attribute("Target")?)))
        .collect();

    let mut markdown = String::new();
    let mut warnings = Vec::new();
    let mut previous_list = false;
    let mut text = String::new();
    // shortcut: Read direct body blocks; add wrappers and layout features when they are needed.
    for node in body.children() {
        if node.has_tag_name((W, "p")) {
            let props = child(node, "pPr");
            let style_id = props.and_then(|p| value(p, "pStyle"));
            let style = style_id.and_then(|id| style_nodes.get(id).copied());
            let style_props = style.and_then(|s| child(s, "pPr"));
            let heading = props
                .and_then(|p| value(p, "outlineLvl"))
                .or_else(|| style_props.and_then(|p| value(p, "outlineLvl")))
                .and_then(|level| {
                    level
                        .parse::<usize>()
                        .ok()
                        .filter(|&level| level < 6)
                        .map(|level| level + 1)
                })
                .or_else(|| {
                    let (name, level) = style.and_then(|s| value(s, "name"))?.split_once(' ')?;
                    name.eq_ignore_ascii_case("heading").then_some(())?;
                    level
                        .parse::<usize>()
                        .ok()
                        .filter(|level| (1..=6).contains(level))
                });
            let mut marker = "";
            let mut simplified_list = false;
            if heading.is_none()
                && let Some(num) = props
                    .and_then(|p| child(p, "numPr"))
                    .or_else(|| style_props.and_then(|p| child(p, "numPr")))
                && let Some(id) = value(num, "numId").filter(|&id| id != "0")
            {
                let level = value(num, "ilvl").unwrap_or("0");
                let format = numbers
                    .get(id)
                    .and_then(|&id| formats.get(&(id, level)).copied());
                marker = match format {
                    Some("bullet") => "- ",
                    Some("decimal") => "1. ",
                    _ => "",
                };
                // shortcut: Flatten nested items and use Markdown numbering; extend if Word counters matter.
                simplified_list = level != "0" || marker.is_empty();
            }
            let list = !marker.is_empty();
            let layout = if list || heading.is_some() {
                MathLayout::Inline
            } else {
                MathLayout::Paragraph
            };
            text.clear();
            let style = styles.paragraph(style_id, &mut warnings);
            inline(
                &mut text,
                node,
                &links,
                &mut warnings,
                layout,
                &mut images,
                style,
            )?;
            if text.trim().is_empty() {
                continue;
            }
            if simplified_list {
                warn(
                    &mut warnings,
                    "docx_list_simplified",
                    "Some list formatting was not preserved.",
                );
            }
            if !markdown.is_empty() {
                markdown.push_str(if previous_list && list { "\n" } else { "\n\n" });
            }
            if let Some(level) = heading {
                markdown.push_str(&"######"[..level]);
                markdown.push(' ');
            } else if list {
                markdown.push_str(marker);
            } else {
                escape_paragraph_start(&mut text);
            }
            markdown.push_str(text.trim_end_matches('\n'));
            previous_list = list;
        } else if node.has_tag_name((W, "tbl")) {
            table(
                &mut markdown,
                node,
                &links,
                &mut warnings,
                &mut images,
                &styles,
            )?;
            previous_list = false;
        }
        check_size(&markdown)?;
    }
    if !markdown.is_empty() {
        markdown.push('\n');
        check_size(&markdown)?;
    }
    Ok(MarkdownChunk {
        markdown,
        warnings,
        ..Default::default()
    })
}

fn table(
    out: &mut String,
    table: Node<'_, '_>,
    links: &HashMap<&str, &str>,
    warnings: &mut Vec<ConversionWarning>,
    images: &mut Option<&mut ExportImage<'_>>,
    styles: &Styles<'_>,
) -> Result<(), ConversionError> {
    let rows = table.children().filter(|n| n.has_tag_name((W, "tr")));
    let columns = rows
        .clone()
        .map(|row| row.children().filter(|n| n.has_tag_name((W, "tc"))).count())
        .max()
        .unwrap_or(0);
    if columns == 0 {
        return Ok(());
    }
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    for (index, row) in rows.enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push('|');
        let mut count = 0;
        for cell in row.children().filter(|n| n.has_tag_name((W, "tc"))) {
            if child(cell, "tcPr")
                .is_some_and(|p| child(p, "gridSpan").is_some() || child(p, "vMerge").is_some())
                || child(cell, "tbl").is_some()
            {
                warn(
                    warnings,
                    "docx_table_simplified",
                    "Some table formatting was not preserved.",
                );
            }
            out.push(' ');
            for (index, p) in cell
                .descendants()
                .filter(|n| n.has_tag_name((W, "p")))
                .enumerate()
            {
                if index > 0 {
                    out.push_str("<br>");
                }
                let style =
                    styles.paragraph(child(p, "pPr").and_then(|n| value(n, "pStyle")), warnings);
                inline(out, p, links, warnings, MathLayout::Cell, images, style)?;
            }
            out.push_str(" |");
            count += 1;
        }
        if count != columns {
            warn(
                warnings,
                "docx_table_simplified",
                "Some table formatting was not preserved.",
            );
        }
        if index == 0 {
            for _ in count..columns {
                out.push_str("  |");
            }
            out.push_str("\n|");
            for _ in 0..columns {
                out.push_str(" --- |");
            }
        }
        check_size(out)?;
    }
    Ok(())
}

fn inline(
    out: &mut String,
    paragraph: Node<'_, '_>,
    links: &HashMap<&str, &str>,
    warnings: &mut Vec<ConversionWarning>,
    math_layout: MathLayout,
    images: &mut Option<&mut ExportImage<'_>>,
    style: RunStyle<'_, '_>,
) -> Result<(), ConversionError> {
    for node in paragraph.children() {
        if node.has_tag_name((W, "r")) {
            run(out, node, warnings, images, style)?;
        } else if node.has_tag_name((M, "oMath")) || node.has_tag_name((M, "oMathPara")) {
            math(out, node, math_layout, warnings)?;
        } else if node.has_tag_name((W, "hyperlink")) {
            let url = node
                .attribute((R, "id"))
                .and_then(|id| links.get(id).copied())
                .filter(|url| {
                    url.split_once(':').is_some_and(|(scheme, rest)| {
                        ["http", "https", "mailto"]
                            .iter()
                            .any(|kind| scheme.eq_ignore_ascii_case(kind))
                            && !rest.is_empty()
                    }) && !url.chars().any(char::is_control)
                });
            if url.is_some() {
                out.push('[');
            }
            for child in node.children().filter(|n| n.has_tag_name((W, "r"))) {
                run(out, child, warnings, images, style)?;
            }
            if let Some(url) = url {
                out.push_str("](");
                push_destination(out, url);
                out.push(')');
                check_size(out)?;
            } else {
                warn(
                    warnings,
                    "docx_skipped_link",
                    "A hyperlink target is missing or unsupported.",
                );
            }
        }
    }
    Ok(())
}

fn math(
    out: &mut String,
    node: Node<'_, '_>,
    layout: MathLayout,
    warnings: &mut Vec<ConversionWarning>,
) -> Result<(), ConversionError> {
    let fragment = &node.document().input_text()[node.range()];
    let latex = mt_omml::parse(fragment)
        .ok()
        .map(|formula| mt_tex::to_latex_standard(&formula));
    let Some(latex) = latex.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
        out.push_str(r"\[Unsupported formula\]");
        warn(
            warnings,
            "docx_math_unsupported",
            "A Word formula could not be converted to LaTeX.",
        );
        return check_size(out);
    };

    let display = node.has_tag_name((M, "oMathPara"));
    if display && matches!(layout, MathLayout::Paragraph) {
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push_str("\n\n");
        }
        out.push_str("$$\n");
        out.push_str(latex);
        out.push_str("\n$$\n\n");
    } else {
        if out.ends_with('$') {
            out.push(' ');
        }
        out.push('$');
        if display {
            out.push_str(r"\displaystyle ");
        }
        for c in latex.chars() {
            match c {
                '|' if matches!(layout, MathLayout::Cell) => out.push_str(r"\|"),
                '\r' | '\n' => out.push(' '),
                _ => out.push(c),
            }
        }
        out.push('$');
    }
    check_size(out)
}

fn run(
    out: &mut String,
    run: Node<'_, '_>,
    warnings: &mut Vec<ConversionWarning>,
    images: &mut Option<&mut ExportImage<'_>>,
    style: RunStyle<'_, '_>,
) -> Result<(), ConversionError> {
    let start = out.len();
    let props = child(run, "rPr");
    let emphasis = style.emphasis(props, warnings);
    let tags = [
        emphasis.bold.then_some(("<strong>", "</strong>")),
        emphasis.italic.then_some(("<em>", "</em>")),
        match props.and_then(|p| value(p, "vertAlign")) {
            Some("superscript") => Some(("<sup>", "</sup>")),
            Some("subscript") => Some(("<sub>", "</sub>")),
            _ => None,
        },
    ];
    for (open, _) in tags.iter().flatten() {
        out.push_str(open);
    }
    let content_start = out.len();
    for node in run
        .children()
        .filter(|n| n.tag_name().namespace() == Some(W))
    {
        match node.tag_name().name() {
            "t" => push_text(out, node.text().unwrap_or_default()),
            "drawing" | "pict" | "object" => {
                let Some(export) = images.as_deref_mut() else {
                    continue;
                };
                drawing(out, node, export, warnings)?;
            }
            "tab" => out.push_str("&#9;"),
            "br" | "cr" => out.push_str("<br>"),
            _ => continue,
        }
        check_size(out)?;
    }
    if out.len() == content_start {
        out.truncate(start);
    } else {
        for (_, close) in tags.into_iter().rev().flatten() {
            out.push_str(close);
        }
    }
    check_size(out)
}

fn drawing(
    out: &mut String,
    node: Node<'_, '_>,
    export: &mut ExportImage<'_>,
    warnings: &mut Vec<ConversionWarning>,
) -> Result<(), ConversionError> {
    let alt = node
        .descendants()
        .find(|n| n.has_tag_name((WP, "docPr")))
        .and_then(|n| {
            n.attribute("descr")
                .filter(|s| !s.trim().is_empty())
                .or_else(|| n.attribute("title"))
        })
        .unwrap_or_default();
    let mut saved = false;
    let mut skipped = false;
    for reference in node.descendants().filter(|n| n.has_tag_name((A, "blip"))) {
        let path = match reference.attribute((R, "embed")) {
            Some(id) => export(id)?,
            None => None,
        };
        if let Some(path) = path {
            out.push_str("![");
            push_description(out, alt);
            out.push_str("](");
            push_destination(out, &path);
            out.push(')');
            check_size(out)?;
            saved = true;
        } else {
            skipped = true;
        }
    }
    if !saved || skipped {
        warn(
            warnings,
            "docx_skipped_image",
            "A drawing could not be exported as an embedded PNG.",
        );
    }
    if !saved {
        if alt.trim().is_empty() {
            out.push_str(r"\[Image unavailable\]");
        } else {
            push_description(out, alt);
        }
    }
    Ok(())
}

fn push_description(out: &mut String, text: &str) {
    for (index, word) in text.split_whitespace().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        push_text(out, word);
    }
}

fn push_text(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\\' => out.push_str("&#92;"),
            '\t' => out.push_str("&#9;"),
            '\r' | '\n' => out.push_str("<br>"),
            '|' | '[' | ']' | '*' | '_' | '`' | '~' | '#' | '$' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
}

fn push_destination(out: &mut String, destination: &str) {
    for c in destination.chars() {
        match c {
            '(' | ')' => {
                out.push('\\');
                out.push(c);
            }
            ' ' => out.push_str("%20"),
            '<' => out.push_str("%3C"),
            '>' => out.push_str("%3E"),
            '\\' => out.push_str("%5C"),
            '|' => out.push_str("%7C"),
            '&' => out.push_str("&amp;"),
            _ => out.push(c),
        }
    }
}

fn escape_paragraph_start(text: &mut String) {
    let start = text.len() - text.trim_start_matches(' ').len();
    let trimmed = &text[start..];
    if trimmed.starts_with(['+', '-']) {
        text.insert(start, '\\');
    } else {
        let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
        if (1..=9).contains(&digits) && matches!(trimmed.as_bytes().get(digits), Some(b'.' | b')'))
        {
            text.insert(start + digits, '\\');
        }
    }
    if start >= 4 {
        text.replace_range(..1, "&#32;");
    }
}

fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|n| n.has_tag_name((W, name)))
}

fn value<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    child(node, name)?.attribute((W, "val"))
}

fn elements<'a, 'i>(
    doc: Option<&'a Document<'i>>,
    ns: &'a str,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'i>> {
    doc.into_iter()
        .flat_map(|doc| doc.root_element().children())
        .filter(move |n| n.has_tag_name((ns, name)))
}

fn warn(warnings: &mut Vec<ConversionWarning>, code: &'static str, message: &str) {
    if !warnings.iter().any(|warning| warning.code == code) {
        warnings.push(ConversionWarning {
            code,
            message: message.into(),
            page: None,
        });
    }
}

fn check_size(markdown: &str) -> Result<(), ConversionError> {
    if markdown.len() > MAX_MARKDOWN_BYTES {
        return Err(invalid("DOCX Markdown exceeds 64 MiB."));
    }
    Ok(())
}
