use crate::{ConversionError, Source};
use quick_xml::{Reader, events::Event};
use roxmltree::{Document, ParsingOptions};
use std::fs::File;
use std::io::{BufReader, Cursor, ErrorKind, Read, Seek};
use zip::{ZipArchive, result::ZipError};

pub(crate) mod images;

const MAX_READER_BYTES: u64 = 128 << 20;

trait PackageInput: Read + Seek + Send {}
impl<T: Read + Seek + Send> PackageInput for T {}

pub(crate) fn open<'a>(
    source: Source<'a>,
    format: &str,
) -> Result<ZipArchive<impl Read + Seek + Send + use<'a>>, ConversionError> {
    let input: Box<dyn PackageInput + 'a> = match source {
        Source::Path(path) => Box::new(BufReader::new(
            File::open(path).map_err(ConversionError::Read)?,
        )),
        Source::Bytes(bytes) => Box::new(Cursor::new(bytes)),
        Source::Reader(reader) => {
            let mut bytes = Vec::new();
            reader
                .take(MAX_READER_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(ConversionError::Read)?;
            if bytes.len() as u64 > MAX_READER_BYTES {
                return Err(invalid(format!(
                    "{format} input from a reader exceeds 128 MiB."
                )));
            }
            Box::new(Cursor::new(bytes))
        }
    };
    ZipArchive::new(input).map_err(|e| zip_error(format, "ZIP archive", e))
}

pub(crate) fn text(
    zip: &mut ZipArchive<impl Read + Seek>,
    format: &str,
    name: &str,
    limit: u64,
) -> Result<Option<String>, ConversionError> {
    let mut bytes_read = 0;
    text_counted(zip, format, name, limit, &mut bytes_read)
}

pub(crate) fn text_counted(
    zip: &mut ZipArchive<impl Read + Seek>,
    format: &str,
    name: &str,
    limit: u64,
    bytes_read: &mut usize,
) -> Result<Option<String>, ConversionError> {
    bytes_counted(zip, format, name, limit, bytes_read)?
        .map(|bytes| {
            String::from_utf8(bytes).map_err(|e| {
                zip_error(
                    format,
                    name,
                    std::io::Error::new(ErrorKind::InvalidData, e).into(),
                )
            })
        })
        .transpose()
}

pub(crate) fn bytes_counted(
    zip: &mut ZipArchive<impl Read + Seek>,
    format: &str,
    name: &str,
    limit: u64,
    bytes_read: &mut usize,
) -> Result<Option<Vec<u8>>, ConversionError> {
    let entry = match zip.by_name(name) {
        Ok(entry) => entry,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(zip_error(format, name, e)),
    };
    let too_large = || {
        let limit = if limit < 1 << 20 {
            format!("{limit} byte")
        } else {
            format!("{} MiB", limit >> 20)
        };
        invalid(format!("{format} {name} exceeds its {limit} limit."))
    };
    if entry.size() > limit {
        return Err(too_large());
    }
    let mut bytes = Vec::new();
    let result = entry.take(limit + 1).read_to_end(&mut bytes);
    // Failed reads and invalid UTF-8 must still consume the caller's input budget.
    *bytes_read = bytes_read.saturating_add(bytes.len());
    result.map_err(|e| zip_error(format, name, e.into()))?;
    if bytes.len() as u64 > limit {
        return Err(too_large());
    }
    Ok(Some(bytes))
}

pub(crate) fn parse<'a>(
    format: &str,
    name: &str,
    xml: &'a str,
) -> Result<Document<'a>, ConversionError> {
    Document::parse_with_options(
        xml,
        ParsingOptions {
            nodes_limit: 1_000_000,
            ..Default::default()
        },
    )
    .map_err(|e| {
        if matches!(e, roxmltree::Error::NodesLimitReached) {
            return invalid(format!("{format} {name} exceeds its XML node limit."));
        }
        let pos = e.pos();
        invalid(format!(
            "Invalid {format} XML in {name} at line {}, column {}.",
            pos.row, pos.col
        ))
    })
}

pub(crate) fn xml_without_prolog(xml: &str) -> Option<&str> {
    // Embedded XML can declare a DTD; don't load it or expand its entities.
    let mut reader = Reader::from_str(xml);
    loop {
        let start = reader.buffer_position() as usize;
        match reader.read_event().ok()? {
            Event::Start(_) | Event::Empty(_) => return Some(&xml[start..]),
            Event::Decl(_) | Event::DocType(_) | Event::PI(_) | Event::Comment(_) => {}
            Event::Text(text) if text.trim_ascii().is_empty() => {}
            _ => return None,
        }
    }
}

fn zip_error(format: &str, part: &str, error: ZipError) -> ConversionError {
    match error {
        ZipError::Io(e)
            if !matches!(e.kind(), ErrorKind::UnexpectedEof | ErrorKind::InvalidData) =>
        {
            ConversionError::Read(e)
        }
        _ => invalid(format!("Could not read {format} {part}.")),
    }
}

pub(crate) fn invalid(reason: impl Into<String>) -> ConversionError {
    ConversionError::InvalidDocument(reason.into())
}
