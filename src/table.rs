use crate::conversion::Chunks;
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, OcrMode, Source};
use csv::{ReaderBuilder, StringRecord};
use std::fs::File;
use std::io::{self, Read};

pub(crate) fn chunks<'a>(
    source: Source<'a>,
    format: FileFormat,
    ocr: Ocr<'a>,
) -> Result<Chunks<'a>, ConversionError> {
    if ocr.mode == OcrMode::Force {
        return Err(ConversionError::UnsupportedOcrMode {
            format,
            mode: ocr.mode,
        });
    }
    let delimiter = if format == FileFormat::Csv {
        b','
    } else {
        b'\t'
    };
    Ok(match source {
        Source::Path(path) => rows(File::open(path).map_err(ConversionError::Read)?, delimiter),
        Source::Bytes(bytes) => rows(bytes, delimiter),
        Source::Reader(reader) => rows(reader, delimiter),
    })
}

fn rows<'a>(input: impl Read + Send + 'a, delimiter: u8) -> Chunks<'a> {
    let mut reader = ReaderBuilder::new()
        .has_headers(false)
        .delimiter(delimiter)
        .from_reader(TableInput {
            inner: input,
            first_read: true,
        });
    let mut record = StringRecord::new();
    let mut done = false;
    Box::new(std::iter::from_fn(move || {
        if done {
            return None;
        }
        let number = reader.position().record() + 1;
        match reader.read_record(&mut record) {
            Ok(false) => {
                done = true;
                None
            }
            Ok(true) => Some(Ok(MarkdownChunk {
                markdown: render_row(&record, number == 1),
                ..Default::default()
            })),
            Err(error) => {
                done = true;
                Some(Err(record_error(number, error)))
            }
        }
    }))
}

fn record_error(number: u64, error: csv::Error) -> ConversionError {
    let reason = match error.into_kind() {
        csv::ErrorKind::Io(err) => return ConversionError::Read(err),
        csv::ErrorKind::Utf8 { err, .. } => format!(
            "Record {number}, field {} is not valid UTF-8.",
            err.field() + 1
        ),
        csv::ErrorKind::UnequalLengths {
            expected_len, len, ..
        } => format!(
            "Wrong number of fields in record {number} (expected {expected_len}, found {len})."
        ),
        _ => format!("Could not parse record {number}."),
    };
    ConversionError::InvalidDocument(reason)
}

fn render_row(fields: &StringRecord, header: bool) -> String {
    let mut row = String::from("|");
    for field in fields {
        row.push(' ');
        let mut chars = field.char_indices().peekable();
        while let Some((index, ch)) = chars.next() {
            match ch {
                '\r' => {
                    chars.next_if(|&(_, ch)| ch == '\n');
                    row.push_str("<br>");
                }
                '\n' => row.push_str("<br>"),
                ' ' if index == 0 || index + 1 == field.len() => row.push_str("&#32;"),
                '\t' => row.push_str("&#9;"),
                '&' => row.push_str("&amp;"),
                '<' => row.push_str("&lt;"),
                '\\' => row.push_str("&#92;"),
                '|' | '*' | '_' | '~' | '`' | '[' | ']' => {
                    row.push('\\');
                    row.push(ch);
                }
                _ => row.push(ch),
            }
        }
        row.push_str(" |");
    }
    row.push('\n');
    if header {
        row.push('|');
        for _ in 0..fields.len() {
            row.push_str(" --- |");
        }
        row.push('\n');
    }
    row
}

// csv-core checks for a BOM only in its first buffer. Keep a split BOM together
// with the first data byte so a BOM-only read does not look like end of input.
struct TableInput<R> {
    inner: R,
    first_read: bool,
}

impl<R: Read> Read for TableInput<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut used = 0;
        while used < buf.len() {
            match self.inner.read(&mut buf[used..]) {
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
                Ok(0) => break,
                Ok(n) => used += n,
            }
            if !self.first_read || !b"\xef\xbb\xbf".starts_with(&buf[..used]) {
                self.first_read = false;
                break;
            }
        }
        Ok(used)
    }
}
