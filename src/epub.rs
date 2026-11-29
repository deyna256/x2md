use crate::conversion::Chunks;
use crate::package::{self, invalid};
use crate::{ConversionError, ConversionWarning, FileFormat, MarkdownChunk, Ocr, Source, html};
use percent_encoding::percent_decode_str;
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
        let Some((index, href)) = items.next() else {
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
        let Some(path) = href.as_deref().and_then(|href| zip_path(&directory, href)) else {
            return Some(skipped());
        };
        let chapter = match package::text(&mut zip, "EPUB", &path, html::MAX_BYTES as u64) {
            Ok(Some(chapter)) => chapter,
            Ok(None) | Err(ConversionError::InvalidDocument(_)) => return Some(skipped()),
            Err(error) => {
                finished = true;
                return Some(Err(error));
            }
        };
        input_bytes += chapter.len();
        if input_bytes > MAX_BOOK {
            finished = true;
            return Some(Err(invalid("EPUB spine XHTML exceeds 128 MiB.")));
        }
        let mut chunk = match html::render(chapter.as_bytes()) {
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
    items: Vec<Option<Arc<str>>>,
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

    let mut hrefs = HashMap::new();
    for item in manifest
        .children()
        .filter(|n| n.has_tag_name((OPF, "item")))
    {
        if let Some(id) = item.attribute("id") {
            let html = matches!(
                item.attribute("media-type"),
                Some("application/xhtml+xml" | "text/html")
            );
            let href = item
                .attribute("href")
                .filter(|_| html)
                .map(Arc::<str>::from);
            if hrefs.insert(id, href).is_some() {
                return Err(invalid("Duplicate item ID in EPUB manifest."));
            }
        }
    }
    let items = spine
        .children()
        .filter(|n| n.has_tag_name((OPF, "itemref")))
        .map(|n| {
            n.attribute("idref")
                .and_then(|id| hrefs.get(id))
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
    if href.starts_with('/') || directory.len() + href.len() > 4096 {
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
            value if value.contains(['/', '\\', ':']) || value.chars().any(char::is_control) => {
                return None;
            }
            _ => path.push(segment),
        }
    }
    Some(path.join("/"))
}
