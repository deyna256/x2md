use crate::conversion::Chunks;
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, Source};
use roxmltree::{Document, ParsingOptions};
use std::fs::File;
use std::io::{self, BufReader, Cursor, ErrorKind, Read, Seek};
use zip::{ZipArchive, result::ZipError};

mod images;
mod markdown;

pub(crate) type SaveImage<'a> = dyn FnMut(&str, &mut dyn Read) -> io::Result<String> + 'a;

const MAIN: &str = "word/document.xml";
const STYLES: &str = "word/styles.xml";
const NUMBERING: &str = "word/numbering.xml";
const RELS: &str = "word/_rels/document.xml.rels";
const PACKAGE_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const MAX_READER_BYTES: u64 = 128 << 20;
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
    match source {
        Source::Path(path) => {
            let file = File::open(path).map_err(ConversionError::Read)?;
            convert(BufReader::new(file), save)
        }
        Source::Bytes(bytes) => convert(Cursor::new(bytes), save),
        Source::Reader(reader) => {
            let mut bytes = Vec::new();
            reader
                .take(MAX_READER_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(ConversionError::Read)?;
            if bytes.len() as u64 > MAX_READER_BYTES {
                return Err(invalid("DOCX input from a reader exceeds 128 MiB."));
            }
            convert(Cursor::new(bytes), save)
        }
    }
}

fn convert(
    input: impl Read + Seek,
    save: Option<&mut SaveImage<'_>>,
) -> Result<MarkdownChunk, ConversionError> {
    let mut zip = ZipArchive::new(input).map_err(|e| zip_error("ZIP archive", e))?;
    let body = part(&mut zip, MAIN, MAX_BODY_BYTES)?
        .ok_or_else(|| invalid("Missing DOCX word/document.xml."))?;
    let styles = part(&mut zip, STYLES, MAX_METADATA_BYTES)?;
    let numbering = part(&mut zip, NUMBERING, MAX_METADATA_BYTES)?;
    let rels = part(&mut zip, RELS, MAX_METADATA_BYTES)?;
    let rels = rels.as_deref().map(|text| parse(RELS, text)).transpose()?;
    let mut images = save.map(|save| images::exporter(&mut zip, rels.as_ref(), save));

    markdown::render(
        &parse(MAIN, &body)?,
        styles
            .as_deref()
            .map(|text| parse(STYLES, text))
            .transpose()?
            .as_ref(),
        numbering
            .as_deref()
            .map(|text| parse(NUMBERING, text))
            .transpose()?
            .as_ref(),
        rels.as_ref(),
        images
            .as_mut()
            .map(|export| export as &mut images::ExportImage<'_>),
    )
}

fn part(
    zip: &mut ZipArchive<impl Read + Seek>,
    name: &str,
    limit: u64,
) -> Result<Option<String>, ConversionError> {
    let entry = match zip.by_name(name) {
        Ok(entry) => entry,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(zip_error(name, e)),
    };
    let too_large = || {
        invalid(format!(
            "DOCX {name} exceeds its {} MiB limit.",
            limit >> 20
        ))
    };
    if entry.size() > limit {
        return Err(too_large());
    }
    let mut text = String::new();
    entry
        .take(limit + 1)
        .read_to_string(&mut text)
        .map_err(|e| zip_error(name, e.into()))?;
    if text.len() as u64 > limit {
        return Err(too_large());
    }
    Ok(Some(text))
}

fn parse<'a>(name: &str, xml: &'a str) -> Result<Document<'a>, ConversionError> {
    Document::parse_with_options(
        xml,
        ParsingOptions {
            nodes_limit: 1_000_000,
            ..Default::default()
        },
    )
    .map_err(|e| {
        if matches!(e, roxmltree::Error::NodesLimitReached) {
            return invalid(format!("DOCX {name} exceeds its XML node limit."));
        }
        let pos = e.pos();
        invalid(format!(
            "Invalid DOCX XML in {name} at line {}, column {}.",
            pos.row, pos.col
        ))
    })
}

fn zip_error(part: &str, error: ZipError) -> ConversionError {
    match error {
        ZipError::Io(e)
            if !matches!(e.kind(), ErrorKind::UnexpectedEof | ErrorKind::InvalidData) =>
        {
            ConversionError::Read(e)
        }
        _ => invalid(format!("Could not read DOCX {part}.")),
    }
}

fn invalid(reason: impl Into<String>) -> ConversionError {
    ConversionError::InvalidDocument(reason.into())
}
