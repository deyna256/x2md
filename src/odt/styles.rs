use super::{OFFICE, TEXT};
use roxmltree::Node;
use std::collections::HashMap;

const STYLE: &str = "urn:oasis:names:tc:opendocument:xmlns:style:1.0";
const FO: &str = "urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0";

#[derive(Clone, Copy, Default)]
pub(super) struct RunStyle {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub position: Option<(&'static str, &'static str)>,
}

impl RunStyle {
    fn with_fallback(self, base: Self) -> Self {
        Self {
            bold: self.bold.or(base.bold),
            italic: self.italic.or(base.italic),
            position: self.position.or(base.position),
        }
    }

    fn properties(node: Node<'_, '_>) -> Self {
        let Some(props) = node
            .children()
            .find(|n| n.has_tag_name((STYLE, "text-properties")))
        else {
            return Self::default();
        };
        let bold = match props.attribute((FO, "font-weight")) {
            Some("bold") => Some(true),
            Some("normal") => Some(false),
            Some(value) => value.parse::<u16>().ok().map(|n| n >= 600),
            None => None,
        };
        let italic = match props.attribute((FO, "font-style")) {
            Some("italic" | "oblique") => Some(true),
            Some("normal") => Some(false),
            _ => None,
        };
        let position = match props
            .attribute((STYLE, "text-position"))
            .and_then(|v| v.split_ascii_whitespace().next())
        {
            Some("super") => Some(("<sup>", "</sup>")),
            Some("sub") => Some(("<sub>", "</sub>")),
            Some(value) => value
                .strip_suffix('%')
                .and_then(|n| n.parse::<i32>().ok())
                .map(|n| match n.cmp(&0) {
                    std::cmp::Ordering::Greater => ("<sup>", "</sup>"),
                    std::cmp::Ordering::Less => ("<sub>", "</sub>"),
                    std::cmp::Ordering::Equal => ("", ""),
                }),
            None => None,
        };
        Self {
            bold,
            italic,
            position,
        }
    }
}

#[derive(Clone, Copy)]
struct NamedStyle<'a> {
    parent: Option<&'a str>,
    props: RunStyle,
}

#[derive(Default)]
pub(super) struct Styles<'a> {
    paragraph: RunStyle,
    text: HashMap<(&'a str, &'a str), NamedStyle<'a>>,
    numbers: HashMap<(&'a str, usize), Option<usize>>,
}

impl<'a> Styles<'a> {
    pub(super) fn new(content: Node<'a, '_>, styles: Option<Node<'a, '_>>) -> Self {
        let mut result = Self::default();
        for root in styles.into_iter().chain([content]) {
            for node in root
                .children()
                .filter(|n| {
                    n.has_tag_name((OFFICE, "styles"))
                        || n.has_tag_name((OFFICE, "automatic-styles"))
                })
                .flat_map(|n| n.children())
            {
                match (node.tag_name().namespace(), node.tag_name().name()) {
                    (Some(STYLE), "default-style")
                        if node.attribute((STYLE, "family")) == Some("paragraph") =>
                    {
                        result.paragraph = RunStyle::properties(node);
                    }
                    (Some(STYLE), "style") => {
                        if let (Some(family @ ("text" | "paragraph")), Some(name)) = (
                            node.attribute((STYLE, "family")),
                            node.attribute((STYLE, "name")),
                        ) {
                            result.text.insert(
                                (family, name),
                                NamedStyle {
                                    parent: node.attribute((STYLE, "parent-style-name")),
                                    props: RunStyle::properties(node),
                                },
                            );
                        }
                    }
                    (Some(TEXT), "list-style") => {
                        let Some(name) = node.attribute((STYLE, "name")) else {
                            continue;
                        };
                        for level in node
                            .children()
                            .filter(|n| n.tag_name().namespace() == Some(TEXT))
                        {
                            let Some(depth) = level
                                .attribute((TEXT, "level"))
                                .and_then(|value| value.parse().ok())
                            else {
                                continue;
                            };
                            let start = (level.has_tag_name((TEXT, "list-level-style-number"))
                                && level.attribute((STYLE, "num-format")) != Some(""))
                            .then(|| number(level.attribute((TEXT, "start-value"))).unwrap_or(1));
                            result.numbers.insert((name, depth), start);
                        }
                    }
                    _ => {}
                }
            }
        }
        result
    }

    pub(super) fn paragraph(&self, node: Node<'a, '_>) -> RunStyle {
        self.run(node, "paragraph", self.paragraph)
    }

    pub(super) fn run(&self, node: Node<'a, '_>, family: &str, base: RunStyle) -> RunStyle {
        let mut style = RunStyle::default();
        let mut name = node.attribute((TEXT, "style-name"));
        // shortcut: Bound parent traversal to 64 hops, diagnose individual style cycles if needed.
        for _ in 0..64 {
            let Some(entry) = name.and_then(|name| self.text.get(&(family, name))) else {
                break;
            };
            style = style.with_fallback(entry.props);
            name = entry.parent;
        }
        style.with_fallback(base)
    }

    pub(super) fn list_number(&self, name: &str, level: usize) -> Option<usize> {
        self.numbers
            .get(&(name, level))
            .or_else(|| self.numbers.get(&(name, 1)))
            .copied()
            .flatten()
    }
}

pub(super) fn number(value: Option<&str>) -> Option<usize> {
    value?.parse::<usize>().ok().filter(|n| *n <= 999_999_999)
}
