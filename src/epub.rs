use crate::conversion::Chunks;
use crate::package::{self, invalid};
use crate::{ConversionError, ConversionWarning, FileFormat, MarkdownChunk, Ocr, Source, html};
use percent_encoding::percent_decode_str;
use quick_xml::escape::{escape, minimal_escape};
use roxmltree::Node;
use std::{
    borrow::Cow,
    collections::HashMap,
    io::{Read, Seek},
    sync::Arc,
};
use zip::ZipArchive;

const CONTAINER: &str = "urn:oasis:names:tc:opendocument:xmlns:container";
const OPF: &str = "http://www.idpf.org/2007/opf";
const CONTAINER_PATH: &str = "META-INF/container.xml";
const MAX_INDEX: u64 = 4 << 20;
const MAX_BOOK: usize = 128 << 20;
const MAX_MARKUP: usize = 32 << 20;

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    ocr.mode.reject_forced(FileFormat::Epub)?;
    let mut zip = package::open(source, "EPUB")?;
    let Spine { directory, items } = read_spine(&mut zip)?;
    let mut items = items.into_iter().enumerate();
    let mut read_any = items.len() == 0;
    let mut finished = false;
    let mut input_bytes = 0;
    let mut output_bytes = 0;

    Ok(Box::new(std::iter::from_fn(move || {
        if finished {
            return None;
        }
        let Some((index, item)) = items.next() else {
            finished = true;
            return (!read_any).then(|| Err(invalid("No EPUB spine chapter could be read.")));
        };
        let skipped = || {
            Ok(MarkdownChunk {
                warnings: vec![ConversionWarning {
                    code: "epub_skipped_chapter",
                    message: format!("EPUB spine entry {} could not be read.", index + 1),
                    page: None,
                }],
                ..Default::default()
            })
        };
        let Some(item) = item else {
            return Some(skipped());
        };
        let Some(path) = zip_path(&directory, &item.href) else {
            return Some(skipped());
        };
        let chapter = package::text_counted(
            &mut zip,
            "EPUB",
            &path,
            html::MAX_BYTES as u64,
            &mut input_bytes,
        );
        if input_bytes > MAX_BOOK {
            finished = true;
            return Some(Err(invalid("EPUB spine XHTML exceeds 128 MiB.")));
        }
        let chapter = match chapter {
            Ok(Some(chapter)) => chapter,
            Ok(None) | Err(ConversionError::InvalidDocument(_)) => return Some(skipped()),
            Err(error) => {
                finished = true;
                return Some(Err(error));
            }
        };
        let rendered = if item.xhtml {
            render_xhtml(chapter)
        } else {
            html::render(chapter.as_bytes())
        };
        let mut chunk = match rendered {
            Ok(chunk) => chunk,
            Err(ConversionError::InvalidDocument(_)) => return Some(skipped()),
            Err(error) => {
                finished = true;
                return Some(Err(error));
            }
        };
        read_any = true;
        if !chunk.markdown.is_empty() {
            if output_bytes > 0 {
                chunk.markdown.insert(0, '\n');
            }
            output_bytes += chunk.markdown.len();
            if output_bytes > MAX_BOOK {
                finished = true;
                return Some(Err(invalid("EPUB Markdown exceeds 128 MiB.")));
            }
        }
        Some(Ok(chunk))
    })))
}

struct Spine {
    directory: String,
    items: Vec<Option<Chapter>>,
}

#[derive(Clone)]
struct Chapter {
    href: Arc<str>,
    xhtml: bool,
}

fn read_spine(zip: &mut ZipArchive<impl Read + Seek>) -> Result<Spine, ConversionError> {
    if package::text(zip, "EPUB", "mimetype", 256)?.as_deref() != Some("application/epub+zip") {
        return Err(invalid("Missing or invalid EPUB media type."));
    }
    let container = package::text(zip, "EPUB", CONTAINER_PATH, MAX_INDEX)?
        .ok_or_else(|| invalid("Missing EPUB META-INF/container.xml."))?;
    let container = package::parse("EPUB", CONTAINER_PATH, &container)?;
    let root = container.root_element();
    let path = root
        .has_tag_name((CONTAINER, "container"))
        .then_some(root)
        .and_then(|n| {
            n.children()
                .find(|n| n.has_tag_name((CONTAINER, "rootfiles")))
        })
        .and_then(|n| {
            n.children().find(|n| {
                n.has_tag_name((CONTAINER, "rootfile"))
                    && n.attribute("media-type") == Some("application/oebps-package+xml")
            })
        })
        .and_then(|n| n.attribute("full-path"))
        .and_then(|path| zip_path("", path))
        .ok_or_else(|| invalid("Missing or invalid EPUB package path in container.xml."))?;
    let opf = match package::text(zip, "EPUB", &path, MAX_INDEX) {
        Ok(Some(text)) => text,
        Ok(None) | Err(ConversionError::InvalidDocument(_)) => {
            return Err(invalid("Missing or unreadable EPUB package document."));
        }
        Err(error) => return Err(error),
    };
    let opf = package::parse("EPUB", "package document", &opf)?;
    let root = opf.root_element();
    if !root.has_tag_name((OPF, "package")) {
        return Err(invalid("Invalid EPUB package document root."));
    }
    let manifest = root
        .children()
        .find(|n| n.has_tag_name((OPF, "manifest")))
        .ok_or_else(|| invalid("Missing EPUB manifest."))?;
    let spine = root
        .children()
        .find(|n| n.has_tag_name((OPF, "spine")))
        .ok_or_else(|| invalid("Missing EPUB spine."))?;

    let mut chapters = HashMap::new();
    for item in manifest
        .children()
        .filter(|n| n.has_tag_name((OPF, "item")))
    {
        if let Some(id) = item.attribute("id") {
            let mime = item.attribute("media-type").unwrap_or_default();
            let xhtml = mime.eq_ignore_ascii_case("application/xhtml+xml");
            let chapter = item
                .attribute("href")
                .filter(|_| xhtml || mime.eq_ignore_ascii_case("text/html"))
                .map(|href| Chapter {
                    href: href.into(),
                    xhtml,
                });
            if chapters.insert(id, chapter).is_some() {
                return Err(invalid("Duplicate item ID in EPUB manifest."));
            }
        }
    }
    let items = spine
        .children()
        .filter(|n| n.has_tag_name((OPF, "itemref")))
        .map(|n| {
            n.attribute("idref")
                .and_then(|id| chapters.get(id))
                .cloned()
                .flatten()
        })
        .collect();
    let directory = path
        .rsplit_once('/')
        .map_or("", |(directory, _)| directory)
        .into();
    Ok(Spine { directory, items })
}

fn zip_path(directory: &str, href: &str) -> Option<String> {
    // Only local references can name an entry; decode each URL segment before resolving dots.
    let href = href.split(['?', '#']).next()?;
    if href.starts_with('/') {
        return None;
    }
    let mut path: Vec<_> = directory
        .split('/')
        .filter(|s| !s.is_empty())
        .map(Cow::Borrowed)
        .collect();
    let mut segments = href.split('/').peekable();
    while let Some(segment) = segments.next() {
        let segment = percent_decode_str(segment).decode_utf8().ok()?;
        match segment.as_ref() {
            "" => return None,
            "." if segments.peek().is_some() => {}
            ".." if segments.peek().is_some() => {
                path.pop()?;
            }
            "." | ".." => return None,
            value
                if value.len() > u8::MAX as usize
                    || value.contains(['/', '\\', ':'])
                    || value.chars().any(char::is_control) =>
            {
                return None;
            }
            _ => path.push(segment),
        }
    }
    let path = path.join("/");
    (path.len() <= u16::MAX as usize).then_some(path)
}

fn render_xhtml(chapter: String) -> Result<MarkdownChunk, ConversionError> {
    let xml = package::xml_without_prolog(&chapter)
        .ok_or_else(|| invalid("Invalid EPUB XHTML prolog."))?;
    let doc = package::parse("EPUB", "XHTML chapter", xml)?;
    // An XML empty element is closed even when its HTML counterpart is not void.
    let mut markup = String::with_capacity(xml.len());
    append_html(doc.root_element(), &mut markup, 1)?;
    drop(doc);
    drop(chapter);
    html::render_markup(&markup)
}

fn append_html(node: Node<'_, '_>, out: &mut String, depth: usize) -> Result<(), ConversionError> {
    if depth > html::MAX_DEPTH {
        return Err(invalid("EPUB XHTML nesting exceeds 128 levels."));
    }
    if node.is_element() {
        let name = node.tag_name().name();
        out.push('<');
        out.push_str(name);
        for attr in node.attributes() {
            let prefix = match attr.namespace() {
                None => "",
                Some("http://www.w3.org/XML/1998/namespace") => "xml:",
                Some("http://www.w3.org/1999/xlink") => "xlink:",
                _ => continue,
            };
            out.push(' ');
            out.push_str(prefix);
            out.push_str(attr.name());
            out.push_str("=\"");
            out.push_str(&escape(attr.value()));
            out.push('"');
        }
        out.push('>');
        for child in node.children() {
            append_html(child, out, depth + 1)?;
        }
        if !matches!(
            name,
            "area"
                | "base"
                | "br"
                | "col"
                | "embed"
                | "hr"
                | "img"
                | "input"
                | "link"
                | "meta"
                | "param"
                | "source"
                | "track"
                | "wbr"
        ) {
            out.push_str("</");
            out.push_str(name);
            out.push('>');
        }
    } else if node.is_text() {
        out.push_str(&minimal_escape(node.text().unwrap_or_default()));
    }
    if out.len() > MAX_MARKUP {
        return Err(invalid("Normalized EPUB XHTML exceeds 32 MiB."));
    }
    Ok(())
}
