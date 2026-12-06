use crate::conversion::Chunks;
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, Source};
use htmd::{
    Element, HtmlToMarkdown,
    element_handler::{Context, ContextKind, HandlerResult, Handlers},
    node::Node,
    options::Options,
};
use std::{
    fs::File,
    io::Read,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};
use url::Url;

pub(crate) const MAX_BYTES: usize = 8 << 20;
pub(crate) const MAX_DEPTH: usize = 128;
const MAX_TABLE_CELLS: usize = 1_000_000;
const MAX_LINK_GROWTH: usize = 32 << 20;
const LINK_BOUNDARY: char = '\0';

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    ocr.mode.reject_forced(FileFormat::Html)?;
    let owned;
    let bytes = match source {
        Source::Bytes(bytes) => bytes,
        Source::Path(path) => {
            owned = read(File::open(path).map_err(ConversionError::Read)?)?;
            &owned
        }
        Source::Reader(reader) => {
            owned = read(reader)?;
            &owned
        }
    };
    Ok(Box::new(std::iter::once(Ok(render(bytes)?))))
}

fn read(reader: impl Read) -> Result<Vec<u8>, ConversionError> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(ConversionError::Read)?;
    Ok(bytes)
}

pub(crate) fn render(bytes: &[u8]) -> Result<MarkdownChunk, ConversionError> {
    if bytes.len() > MAX_BYTES {
        return Err(invalid("HTML input exceeds 8 MiB."));
    }
    let text = std::str::from_utf8(bytes).map_err(|err| {
        invalid(format!(
            "Invalid UTF-8 in HTML at byte {}.",
            err.valid_up_to()
        ))
    })?;
    render_markup(text)
}

pub(crate) fn render_markup(text: &str) -> Result<MarkdownChunk, ConversionError> {
    if text.contains(LINK_BOUNDARY) {
        return Err(invalid("HTML contains a null character."));
    }
    static CONVERTER: OnceLock<HtmlToMarkdown> = OnceLock::new();
    let default = CONVERTER.get_or_init(|| converter(None));
    let tree = default
        .html_to_tree(text)
        .map_err(|_| invalid("Could not parse HTML."))?;
    check_limits(tree.root())?;
    let base = document_base(&tree.root()).map(|url| {
        Arc::new(Base {
            url,
            growth: AtomicUsize::new(0),
        })
    });
    let with_base = base.as_ref().map(|base| converter(Some(Arc::clone(base))));
    let mut markdown = with_base
        .as_ref()
        .unwrap_or(default)
        .convert(tree)
        .map_err(|_| invalid("Could not convert HTML to Markdown."))?;
    if base.is_some_and(|base| base.growth.load(Relaxed) > MAX_LINK_GROWTH) {
        return Err(invalid(
            "Resolving HTML links exceeds the 32 MiB growth limit.",
        ));
    }
    if markdown.contains("!\0") {
        markdown = markdown.replace("!\0", "\\!");
    }
    markdown.retain(|c| c != LINK_BOUNDARY);
    if !markdown.is_empty() {
        markdown.push('\n');
    }
    Ok(MarkdownChunk {
        markdown,
        backends: vec!["htmd"],
        ..Default::default()
    })
}

struct Base {
    url: Url,
    growth: AtomicUsize,
}

fn converter(base: Option<Arc<Base>>) -> HtmlToMarkdown {
    HtmlToMarkdown::builder()
        .scripting_enabled(false)
        .options(Options {
            bare_pre_as_code_block: true,
            pad_table_cells: false,
            ..Options::default()
        })
        .skip_tags(vec![
            "head", "script", "style", "template", "iframe", "object", "embed",
        ])
        .add_handler(
            vec!["em", "i", "strong", "b"],
            |handlers: &dyn Handlers, element: &Element| {
                if element.context.literal {
                    Some(handlers.walk_children(element.node, element.context))
                } else {
                    handlers.fallback(element)
                }
            },
        )
        .add_handler(
            vec!["a", "img"],
            move |handlers: &dyn Handlers, element: &Element| {
                safe_link(handlers, element, base.as_deref())
            },
        )
        .build()
}

fn document_base(root: &Node<'_>) -> Option<Url> {
    let document = root.children();
    let html = document
        .iter()
        .find(|node| node.tag_name() == Some("html"))?;
    let children = html.children();
    let head = children
        .iter()
        .find(|node| node.tag_name() == Some("head"))?;
    let children = head.children();
    let first = children
        .iter()
        .find(|node| node.tag_name() == Some("base") && node.attr("href").is_some())?;
    let href = first.attr("href")?;
    let href = href.trim_ascii();
    if !allowed_url(href, false) {
        return None;
    }
    let base = Url::parse(href).ok()?;
    matches!(base.scheme(), "http" | "https").then_some(base)
}

fn check_limits(mut node: Node<'_>) -> Result<(), ConversionError> {
    let mut depth = 0;
    let mut table_cells: usize = 0;
    loop {
        if node.tag_name() == Some("table") {
            let (rows, columns) = table_dimensions(&node);
            // htmd pads short rows and adds a delimiter row to each table.
            table_cells = table_cells.saturating_add(columns.saturating_mul(rows + 1));
            if table_cells > MAX_TABLE_CELLS {
                return Err(invalid("HTML tables exceed 1,000,000 cells after padding."));
            }
        }
        if let Some(child) = node.first_child() {
            depth += 1;
            if depth > MAX_DEPTH {
                return Err(invalid("HTML nesting exceeds 128 levels."));
            }
            node = child;
            continue;
        }
        loop {
            if let Some(sibling) = node.next_sibling() {
                node = sibling;
                break;
            }
            let Some(parent) = node.parent() else {
                return Ok(());
            };
            node = parent;
            depth -= 1;
        }
    }
}

fn table_dimensions(node: &Node<'_>) -> (usize, usize) {
    let mut rows = 0;
    let mut columns = 0;
    let mut count_row = |row: Node<'_>| {
        if row.tag_name() == Some("tr") {
            rows += 1;
            let cells = row
                .children()
                .iter()
                .filter(|cell| matches!(cell.tag_name(), Some("td" | "th")))
                .count();
            columns = columns.max(cells);
        }
    };
    for child in node.children().iter() {
        if matches!(child.tag_name(), Some("thead" | "tbody" | "tfoot")) {
            for row in child.children().iter() {
                count_row(row);
            }
        } else {
            count_row(child);
        }
    }
    (rows, columns)
}

fn safe_link(
    handlers: &dyn Handlers,
    element: &Element<'_>,
    base: Option<&Base>,
) -> Option<HandlerResult> {
    let anchor = element.tag == "a";
    let Some(raw) = element.node.attr(if anchor { "href" } else { "src" }) else {
        return handlers.fallback(element);
    };
    let without_link = || anchor.then(|| handlers.walk_children(element.node, element.context));
    let target = raw.trim_ascii();
    if !allowed_url(target, anchor) {
        return without_link();
    }

    let resolved;
    let target = if let Some(base) = base {
        if base.growth.load(Relaxed) > MAX_LINK_GROWTH {
            return without_link();
        }
        let Ok(url) = base.url.join(target) else {
            return without_link();
        };
        resolved = url;
        if !allowed_url(resolved.as_str(), anchor) {
            return without_link();
        }
        let growth = resolved.as_str().len().saturating_sub(target.len());
        if base.growth.fetch_add(growth, Relaxed) + growth > MAX_LINK_GROWTH {
            return without_link();
        }
        resolved.as_str()
    } else {
        target
    };

    let mut result = if target == &*raw {
        handlers.fallback(element)?
    } else {
        rewritten_link(handlers, element, anchor, target).into()
    };
    // Keep literal `!` from combining with the following anchor into an image.
    if anchor && !element.context.literal && result.content.starts_with('[') {
        result.content.insert(0, LINK_BOUNDARY);
    }
    Some(result)
}

fn allowed_url(target: &str, anchor: bool) -> bool {
    if target.contains('\\') || target.chars().any(char::is_control) {
        return false;
    }
    let scheme = target
        .split(['/', '?', '#'])
        .next()
        .and_then(|part| part.split_once(':'));
    let allowed = if anchor {
        &["http", "https", "mailto", "tel"][..]
    } else {
        &["http", "https"][..]
    };
    scheme.is_none_or(|(scheme, _)| allowed.iter().any(|ok| scheme.eq_ignore_ascii_case(ok)))
}

fn rewritten_link(
    handlers: &dyn Handlers,
    element: &Element<'_>,
    anchor: bool,
    target: &str,
) -> String {
    // htmd's DOM attributes are read-only. Only render the link ourselves when its target changed.
    let mut out = String::from(if anchor { "[" } else { "![" });
    if anchor {
        let label = handlers.walk_children_content(
            element.node,
            Context {
                kind: ContextKind::Inline,
                ..element.context
            },
        );
        if element.context.literal {
            out.push_str(&label);
        } else {
            push_escaped(&mut out, &label, "");
        }
    } else if let Some(alt) = element.node.attr("alt") {
        push_escaped(&mut out, &alt, r"\&[]*_`~!$<");
    }
    out.push_str("](");
    if target.is_empty() {
        out.push_str("<>");
    }
    for c in target.chars() {
        match c {
            ' ' => out.push_str("%20"),
            '<' => out.push_str("%3C"),
            '>' => out.push_str("%3E"),
            '&' | '(' | ')' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    if let Some(title) = element.node.attr("title") {
        out.push_str(" \"");
        push_escaped(&mut out, &title, "\\&\"");
        out.push('"');
    }
    out.push(')');
    out
}

fn push_escaped(out: &mut String, text: &str, special: &str) {
    for c in text.chars() {
        match c {
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            _ => {
                if special.contains(c) {
                    out.push('\\');
                }
                out.push(c);
            }
        }
    }
}

fn invalid(reason: impl Into<String>) -> ConversionError {
    ConversionError::InvalidDocument(reason.into())
}
