use crate::conversion::Chunks;
use crate::package::{self, images::SaveImage, invalid};
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, Source};
use roxmltree::Node;

mod render;
mod styles;

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const TABLE: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";
const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
const MIME: &str = "application/vnd.oasis.opendocument.text";
const CONTENT_XML: &str = "content.xml";
const STYLES_XML: &str = "styles.xml";
const MANIFEST_XML: &str = "META-INF/manifest.xml";
const MAX_METADATA: u64 = 4 << 20;

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    Ok(Box::new(std::iter::once(Ok(chunk(source, ocr, None)?))))
}

pub(crate) fn chunk(
    source: Source<'_>,
    ocr: Ocr<'_>,
    save: Option<&mut SaveImage<'_>>,
) -> Result<MarkdownChunk, ConversionError> {
    ocr.mode.reject_forced(FileFormat::Odt)?;
    let mut zip = package::open(source, "ODT")?;
    let is_text = match package::text(&mut zip, "ODT", "mimetype", 256)? {
        Some(mime) => mime == MIME,
        None => {
            let manifest = package::text(&mut zip, "ODT", MANIFEST_XML, MAX_METADATA)?
                .ok_or_else(|| invalid("Missing ODT package media type."))?;
            let manifest = package::parse("ODT", MANIFEST_XML, &manifest)?;
            let root = manifest.root_element();
            root.has_tag_name((MANIFEST, "manifest"))
                && root.children().any(|n| {
                    n.has_tag_name((MANIFEST, "file-entry"))
                        && n.attribute((MANIFEST, "full-path")) == Some("/")
                        && n.attribute((MANIFEST, "media-type")) == Some(MIME)
                })
        }
    };
    if !is_text {
        return Err(invalid("The package media type is not ODT."));
    }

    let content = package::text(&mut zip, "ODT", CONTENT_XML, 32 << 20)?
        .ok_or_else(|| invalid("Missing ODT content.xml."))?;
    let content = package::parse("ODT", CONTENT_XML, &content)?;
    let root = content.root_element();
    let body = root
        .has_tag_name((OFFICE, "document-content"))
        .then_some(root)
        .and_then(|n| n.children().find(|n| n.has_tag_name((OFFICE, "body"))))
        .and_then(|n| n.children().find(|n| n.has_tag_name((OFFICE, "text"))))
        .ok_or_else(|| invalid("Missing ODT text body in content.xml."))?;
    check_depth(body, 0)?;

    let styles = package::text(&mut zip, "ODT", STYLES_XML, MAX_METADATA)?;
    let styles = styles
        .as_deref()
        .map(|xml| package::parse("ODT", STYLES_XML, xml))
        .transpose()?;
    render::render(
        zip,
        body,
        styles::Styles::new(root, styles.as_ref().map(|doc| doc.root_element())),
        save,
    )
}

fn check_depth(node: Node<'_, '_>, depth: usize) -> Result<(), ConversionError> {
    if depth > 128 {
        return Err(invalid("ODT text body exceeds 128 levels of nesting."));
    }
    for child in node.children().filter(Node::is_element) {
        check_depth(child, depth + 1)?;
    }
    Ok(())
}
