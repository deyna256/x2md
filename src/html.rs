use crate::conversion::Chunks;
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, Source};
use htmd::{
    Element, HtmlToMarkdown,
    element_handler::{HandlerResult, Handlers},
    node::Node,
};
use std::{fs::File, io::Read, sync::OnceLock};

const MAX_BYTES: usize = 8 << 20;
const MAX_DEPTH: usize = 128;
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
    if text.contains(LINK_BOUNDARY) {
        return Err(invalid("HTML contains a null character."));
    }
    static CONVERTER: OnceLock<HtmlToMarkdown> = OnceLock::new();
    let converter = CONVERTER.get_or_init(|| {
        HtmlToMarkdown::builder()
            .scripting_enabled(false)
            .skip_tags(vec![
                "head", "script", "style", "template", "iframe", "object", "embed",
            ])
            .add_handler(vec!["a", "img"], safe_link)
            .build()
    });
    let tree = converter
        .html_to_tree(text)
        .map_err(|_| invalid("Could not parse HTML."))?;
    check_depth(tree.root())?;
    let mut markdown = converter
        .convert(tree)
        .map_err(|_| invalid("Could not convert HTML to Markdown."))?;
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

fn check_depth(mut node: Node<'_>) -> Result<(), ConversionError> {
    let mut depth = 0;
    loop {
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

fn safe_link(handlers: &dyn Handlers, element: &Element<'_>) -> Option<HandlerResult> {
    let anchor = element.tag == "a";
    if let Some(target) = element.node.attr(if anchor { "href" } else { "src" }) {
        let scheme = target
            .trim_start()
            .split(['/', '?', '#'])
            .next()
            .and_then(|segment| segment.split_once(':'))
            .map(|(scheme, _)| scheme);
        let allowed = if anchor {
            &["http", "https", "mailto", "tel"][..]
        } else {
            &["http", "https"][..]
        };
        if target.contains('\\')
            || target.chars().any(char::is_control)
            || scheme
                .is_some_and(|scheme| !allowed.iter().any(|ok| scheme.eq_ignore_ascii_case(ok)))
        {
            return anchor.then(|| handlers.walk_children(element.node, element.context));
        }
        let mut result = handlers.fallback(element)?;
        // Keep literal `!` from combining with the following anchor into an image.
        if anchor && !element.context.literal && result.content.starts_with('[') {
            result.content.insert(0, LINK_BOUNDARY);
        }
        return Some(result);
    }
    handlers.fallback(element)
}

fn invalid(reason: impl Into<String>) -> ConversionError {
    ConversionError::InvalidDocument(reason.into())
}
