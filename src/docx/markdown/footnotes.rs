use super::styles::Styles;
use super::{
    MathLayout, References, W, check_size, child, elements, hyperlinks, inline, visible_children,
};
use crate::conversion::warn;
use crate::markdown::escape_paragraph_start;
use crate::package::invalid;
use crate::{ConversionError, ConversionWarning};
use roxmltree::{Document, Node, NodeId};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Default)]
pub(super) struct Footnotes<'a, 'i> {
    definitions: HashMap<Cow<'a, str>, Node<'a, 'i>>,
    numbers: HashMap<NodeId, usize>,
    pub(super) used: Vec<Node<'a, 'i>>,
    pub(super) after_marker: bool,
}

impl<'a, 'i> Footnotes<'a, 'i> {
    pub(super) fn new(document: Option<&'a Document<'i>>) -> Result<Self, ConversionError> {
        if document.is_some_and(|doc| !doc.root_element().has_tag_name((W, "footnotes"))) {
            return Err(invalid(
                "Invalid DOCX footnotes root in word/footnotes.xml.",
            ));
        }
        let mut notes = Self::default();
        for node in elements(document, W, "footnote")
            .filter(|n| n.attribute((W, "type")).is_none_or(|kind| kind == "normal"))
        {
            if let Some(id) = node.attribute((W, "id")).and_then(decimal_id)
                && notes.definitions.insert(id, node).is_some()
            {
                return Err(invalid("Duplicate DOCX footnote id in word/footnotes.xml."));
            }
        }
        Ok(notes)
    }

    pub(super) fn reference(
        &mut self,
        out: &mut String,
        node: Node<'_, '_>,
        warnings: &mut Vec<ConversionWarning>,
    ) -> Result<(), ConversionError> {
        let Some(&definition) = node
            .attribute((W, "id"))
            .and_then(decimal_id)
            .and_then(|id| self.definitions.get(id.as_ref()))
        else {
            out.push_str(r"\[Footnote unavailable\]");
            warn(
                warnings,
                "docx_missing_footnote",
                "A footnote reference has no available definition.",
            );
            return check_size(out);
        };
        let number = *self.numbers.entry(definition.id()).or_insert_with(|| {
            self.used.push(definition);
            self.used.len()
        });
        write!(out, "[^{number}]").expect("writing to String cannot fail");
        check_size(out)
    }
}

pub(super) fn append(
    out: &mut String,
    notes: Vec<Node<'_, '_>>,
    styles: &Styles<'_>,
    rels: Option<&Document<'_>>,
    warnings: &mut Vec<ConversionWarning>,
) -> Result<(), ConversionError> {
    let mut references = References {
        links: hyperlinks(rels),
        footnotes: Footnotes::default(),
    };
    for (index, note) in notes.into_iter().enumerate() {
        let mut text = String::new();
        for paragraph in visible_children(note, true).filter(|n| n.has_tag_name((W, "p"))) {
            let style = styles.paragraph(child(paragraph, "pPr"), warnings);
            references.footnotes.after_marker = false;
            let mut content = String::new();
            inline(
                &mut content,
                paragraph,
                &mut references,
                warnings,
                MathLayout::Paragraph,
                &mut None,
                style.run,
            )?;
            if content.trim().is_empty() {
                continue;
            }
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            let mut content = content.trim_end_matches('\n').to_owned();
            escape_paragraph_start(&mut content, 0);
            text.push_str(&content);
            check_size(&text)?;
        }
        if !out.is_empty() {
            out.push_str(if index == 0 { "\n\n" } else { "\n" });
        }
        write!(out, "[^{}]: ", index + 1).expect("writing to String cannot fail");
        for (line, content) in text.split('\n').enumerate() {
            if line > 0 {
                out.push_str("\n    ");
            }
            out.push_str(content);
            check_size(out)?;
        }
    }
    Ok(())
}

fn decimal_id(value: &str) -> Option<Cow<'_, str>> {
    // ST_DecimalNumber is an XML integer, without a machine-integer size limit.
    let value = value.trim_matches([' ', '\t', '\r', '\n']);
    let (negative, digits) = match value.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, value.strip_prefix('+').unwrap_or(value)),
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let significant = digits.trim_start_matches('0');
    if significant.is_empty() {
        Some(Cow::Borrowed("0"))
    } else if !negative {
        Some(Cow::Borrowed(significant))
    } else if significant.len() == digits.len() {
        Some(Cow::Borrowed(value))
    } else {
        Some(Cow::Owned(format!("-{significant}")))
    }
}
