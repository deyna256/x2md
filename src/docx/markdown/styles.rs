use super::{W, child, elements, value, warn};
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

pub(super) struct ParagraphStyle<'a, 's> {
    pub(super) heading: Option<usize>,
    pub(super) numbering: Option<(&'a str, &'a str)>,
    pub(super) run: RunStyle<'a, 's>,
}

#[derive(Clone, Copy)]
pub(super) struct RunStyle<'a, 's> {
    inherited: Emphasis,
    characters: &'a StyleGroup<'s>,
}

impl<'s> Styles<'s> {
    pub(super) fn new(styles: Option<&'s Document<'_>>) -> Self {
        let nodes = elements(styles, W, "style")
            .filter_map(|n| Some((n.attribute((W, "styleId"))?, n)))
            .collect();
        let props = styles
            .and_then(|doc| child(doc.root_element(), "docDefaults"))
            .and_then(|n| child(n, "rPrDefault"))
            .and_then(|n| child(n, "rPr"));
        Self {
            defaults: flags(props),
            paragraphs: StyleGroup::new(styles, &nodes, "paragraph"),
            characters: StyleGroup::new(styles, &nodes, "character"),
        }
    }

    pub(super) fn paragraph<'a>(
        &'a self,
        props: Option<Node<'a, '_>>,
        warnings: &mut Vec<ConversionWarning>,
    ) -> ParagraphStyle<'a, 's> {
        let id = props.and_then(|p| value(p, "pStyle"));
        let inherited = self.paragraphs.get(id, warnings);
        let heading = match props
            .and_then(|p| value(p, "outlineLvl"))
            .or(inherited.outline)
        {
            Some(level) => level
                .parse::<usize>()
                .ok()
                .filter(|&level| level < 6)
                .map(|level| level + 1),
            None => inherited.named_heading,
        };
        let num = props.and_then(|p| child(p, "numPr"));
        let numbering = num
            .and_then(|n| value(n, "numId"))
            .or(inherited.num_id)
            .filter(|&id| id != "0")
            .map(|id| {
                (
                    id,
                    num.and_then(|n| value(n, "ilvl"))
                        .or(inherited.num_level)
                        .unwrap_or("0"),
                )
            });
        ParagraphStyle {
            heading,
            numbering,
            run: RunStyle {
                inherited: self.defaults.toggled(inherited.emphasis),
                characters: &self.characters,
            },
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
        let inherited = self
            .inherited
            .toggled(self.characters.get(id, warnings).emphasis);
        Emphasis {
            bold: flag(props, "b").unwrap_or(inherited.bold),
            italic: flag(props, "i").unwrap_or(inherited.italic),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Properties<'s> {
    emphasis: Emphasis,
    outline: Option<&'s str>,
    named_heading: Option<usize>,
    num_id: Option<&'s str>,
    num_level: Option<&'s str>,
}

impl<'s> Properties<'s> {
    fn read(style: Node<'s, '_>) -> Self {
        let props = child(style, "pPr");
        let num = props.and_then(|p| child(p, "numPr"));
        let named_heading = value(style, "name").and_then(|name| {
            let (name, level) = name.split_once(' ')?;
            name.eq_ignore_ascii_case("heading").then_some(())?;
            level
                .parse::<usize>()
                .ok()
                .filter(|level| (1..=6).contains(level))
        });
        Self {
            emphasis: flags(child(style, "rPr")),
            outline: props.and_then(|p| value(p, "outlineLvl")),
            named_heading,
            num_id: num.and_then(|n| value(n, "numId")),
            num_level: num.and_then(|n| value(n, "ilvl")),
        }
    }

    fn inherit(self, parent: Self) -> Self {
        Self {
            emphasis: parent.emphasis.toggled(self.emphasis),
            outline: self.outline.or(parent.outline),
            named_heading: self.named_heading.or(parent.named_heading),
            num_id: self.num_id.or(parent.num_id),
            num_level: self.num_level.or(parent.num_level),
        }
    }
}

struct StyleGroup<'s> {
    properties: HashMap<&'s str, Option<Properties<'s>>>,
    default: Option<Properties<'s>>,
}

impl<'s> StyleGroup<'s> {
    fn new(
        styles: Option<&Document<'_>>,
        nodes: &HashMap<&'s str, Node<'s, '_>>,
        kind: &str,
    ) -> Self {
        let mut properties = HashMap::new();
        let mut chain = Vec::new();
        for (&id, &style) in nodes {
            if style_kind(style) != kind || properties.contains_key(id) {
                continue;
            }
            let mut next = Some(id);
            let mut inherited = Some(Properties::default());
            while let Some(id) = next {
                if let Some(&cached) = properties.get(id) {
                    inherited = cached;
                    break;
                }
                let Some(style) = nodes.get(id).copied().filter(|n| style_kind(*n) == kind) else {
                    break;
                };
                // An unresolved entry also marks a cycle if this walk sees it again.
                properties.insert(id, None);
                chain.push((id, Properties::read(style)));
                next = value(style, "basedOn");
            }
            while let Some((id, own)) = chain.pop() {
                inherited = inherited.map(|parent| own.inherit(parent));
                properties.insert(id, inherited);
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
            .filter_map(|n| properties.get(n.attribute((W, "styleId"))?).copied())
            .next_back()
            .unwrap_or(Some(Properties::default()));
        Self {
            properties,
            default,
        }
    }

    fn get(&self, id: Option<&str>, warnings: &mut Vec<ConversionWarning>) -> Properties<'s> {
        match id
            .and_then(|id| self.properties.get(id).copied())
            .unwrap_or(self.default)
        {
            Some(properties) => properties,
            None => {
                warn(
                    warnings,
                    "docx_style_cycle",
                    "Cyclic Word style inheritance was ignored.",
                );
                Properties::default()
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
