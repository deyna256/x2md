use crate::conversion::Chunks;
use crate::package::{self, invalid};
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, Source};
use std::io::{self, Read};
use zip::result::ZipError;

mod images;
mod markdown;

pub(crate) type SaveImage<'a> = dyn FnMut(&str, &mut dyn Read) -> io::Result<String> + 'a;

const MAIN: &str = "word/document.xml";
const STYLES: &str = "word/styles.xml";
const NUMBERING: &str = "word/numbering.xml";
const RELS: &str = "word/_rels/document.xml.rels";
const PACKAGE_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const MAX_BODY_BYTES: u64 = 32 << 20;
const MAX_METADATA_BYTES: u64 = 4 << 20;

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    Ok(Box::new(std::iter::once(Ok(chunk(source, ocr, None)?))))
}

pub(crate) fn chunk(
    source: Source<'_>,
    ocr: Ocr<'_>,
    save: Option<&mut SaveImage<'_>>,
) -> Result<MarkdownChunk, ConversionError> {
    ocr.mode.reject_forced(FileFormat::Docx)?;
    let mut zip = package::open(source, "DOCX")?;
    let body = package::text(&mut zip, "DOCX", MAIN, MAX_BODY_BYTES)?
        .ok_or_else(|| invalid("Missing DOCX word/document.xml."))?;
    let styles = package::text(&mut zip, "DOCX", STYLES, MAX_METADATA_BYTES)?;
    let numbering = package::text(&mut zip, "DOCX", NUMBERING, MAX_METADATA_BYTES)?;
    let rels = package::text(&mut zip, "DOCX", RELS, MAX_METADATA_BYTES)?;
    let rels = rels
        .as_deref()
        .map(|text| package::parse("DOCX", RELS, text))
        .transpose()?;
    let mut images = save.map(|save| images::exporter(&mut zip, rels.as_ref(), save));

    markdown::render(
        &package::parse("DOCX", MAIN, &body)?,
        styles
            .as_deref()
            .map(|text| package::parse("DOCX", STYLES, text))
            .transpose()?
            .as_ref(),
        numbering
            .as_deref()
            .map(|text| package::parse("DOCX", NUMBERING, text))
            .transpose()?
            .as_ref(),
        rels.as_ref(),
        images
            .as_mut()
            .map(|export| export as &mut images::ExportImage<'_>),
    )
}

fn zip_error(part: &str, error: ZipError) -> ConversionError {
    package::zip_error("DOCX", part, error)
}
