use super::{W, child, value, warn};
use crate::ConversionWarning;
use roxmltree::{Document, Node};
use std::collections::HashMap;

#[derive(Clone, Copy, Default)]
pub(super) struct Emphasis {
    pub(super) bold: bool,
    pub(super) italic: bool,
}

impl Emphasis {
    fn toggled(self, style: Self) -> Self {
        Self {
            bold: self.bold ^ style.bold,
            italic: self.italic ^ style.italic,
        }
    }
}

pub(super) struct Styles<'a> {
    defaults: Emphasis,
    paragraphs: StyleGroup<'a>,
    characters: StyleGroup<'a>,
}

#[derive(Clone, Copy)]
pub(super) struct RunStyle<'a, 's> {
    inherited: Emphasis,
    characters: &'a StyleGroup<'s>,
}

impl<'s> Styles<'s> {
    pub(super) fn new(
        styles: Option<&'s Document<'_>>,
        nodes: &HashMap<&'s str, Node<'s, '_>>,
    ) -> Self {
        let props = styles
            .and_then(|doc| child(doc.root_element(), "docDefaults"))
            .and_then(|n| child(n, "rPrDefault"))
            .and_then(|n| child(n, "rPr"));
        Self {
            defaults: flags(props),
            paragraphs: StyleGroup::new(styles, nodes, "paragraph"),
            characters: StyleGroup::new(styles, nodes, "character"),
        }
    }

    pub(super) fn paragraph(
        &self,
        id: Option<&str>,
        warnings: &mut Vec<ConversionWarning>,
    ) -> RunStyle<'_, 's> {
        RunStyle {
            inherited: self.defaults.toggled(self.paragraphs.get(id, warnings)),
            characters: &self.characters,
        }
    }
}

impl RunStyle<'_, '_> {
    pub(super) fn emphasis(
        self,
        props: Option<Node<'_, '_>>,
        warnings: &mut Vec<ConversionWarning>,
    ) -> Emphasis {
        let id = props.and_then(|p| value(p, "rStyle"));
        let inherited = self.inherited.toggled(self.characters.get(id, warnings));
        Emphasis {
            bold: flag(props, "b").unwrap_or(inherited.bold),
            italic: flag(props, "i").unwrap_or(inherited.italic),
        }
    }
}

struct StyleGroup<'s> {
    toggles: HashMap<&'s str, Option<Emphasis>>,
    default: Option<Emphasis>,
}

impl<'s> StyleGroup<'s> {
    fn new(
        styles: Option<&Document<'_>>,
        nodes: &HashMap<&'s str, Node<'s, '_>>,
        kind: &str,
    ) -> Self {
        let mut toggles = HashMap::new();
        let mut chain = Vec::new();
        for (&id, &style) in nodes {
            if style_kind(style) != kind || toggles.contains_key(id) {
                continue;
            }
            let mut next = Some(id);
            let mut inherited = Some(Emphasis::default());
            while let Some(id) = next {
                if let Some(&cached) = toggles.get(id) {
                    inherited = cached;
                    break;
                }
                let Some(style) = nodes.get(id).copied().filter(|n| style_kind(*n) == kind) else {
                    break;
                };
                // An unresolved entry also marks a cycle if this walk sees it again.
                toggles.insert(id, None);
                chain.push((id, flags(child(style, "rPr"))));
                next = value(style, "basedOn");
            }
            while let Some((id, own)) = chain.pop() {
                inherited = inherited.map(|parent| parent.toggled(own));
                toggles.insert(id, inherited);
            }
        }

        let default = styles
            .into_iter()
            .flat_map(|doc| doc.root_element().children())
            .filter(|n| {
                n.has_tag_name((W, "style"))
                    && style_kind(*n) == kind
                    && matches!(n.attribute((W, "default")), Some("true" | "on" | "1"))
            })
            .filter_map(|n| toggles.get(n.attribute((W, "styleId"))?).copied())
            .next_back()
            .unwrap_or(Some(Emphasis::default()));
        Self { toggles, default }
    }

    fn get(&self, id: Option<&str>, warnings: &mut Vec<ConversionWarning>) -> Emphasis {
        match id
            .and_then(|id| self.toggles.get(id).copied())
            .unwrap_or(self.default)
        {
            Some(emphasis) => emphasis,
            None => {
                warn(
                    warnings,
                    "docx_style_cycle",
                    "Cyclic Word style inheritance was ignored.",
                );
                Emphasis::default()
            }
        }
    }
}

fn style_kind<'a>(style: Node<'a, '_>) -> &'a str {
    style.attribute((W, "type")).unwrap_or("paragraph")
}

fn flags(props: Option<Node<'_, '_>>) -> Emphasis {
    // In a style, true flips the inherited value and false leaves it alone.
    Emphasis {
        bold: flag(props, "b") == Some(true),
        italic: flag(props, "i") == Some(true),
    }
}

fn flag(props: Option<Node<'_, '_>>, name: &str) -> Option<bool> {
    match child(props?, name)?.attribute((W, "val")) {
        None | Some("true" | "on" | "1") => Some(true),
        Some("false" | "off" | "0") => Some(false),
        _ => None,
    }
}
