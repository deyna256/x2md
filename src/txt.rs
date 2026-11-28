use crate::conversion::Chunks;
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, OcrMode, Source};
use std::fs::File;
use std::io::{ErrorKind, Read};

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    if ocr.mode == OcrMode::Force {
        return Err(ConversionError::UnsupportedOcrMode {
            format: FileFormat::Txt,
            mode: ocr.mode,
        });
    }
    Ok(match source {
        Source::Path(path) => stream(File::open(path).map_err(ConversionError::Read)?),
        Source::Bytes(bytes) => stream(bytes),
        Source::Reader(reader) => stream(reader),
    })
}

fn stream<'a>(mut reader: impl Read + Send + 'a) -> Chunks<'a> {
    let mut buffer = vec![0; 64 * 1024];
    let mut pending = 0;
    let mut offset = 0_u64;
    let mut done = false;

    Box::new(std::iter::from_fn(move || {
        if done {
            return None;
        }
        loop {
            let read = match reader.read(&mut buffer[pending..]) {
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) => {
                    done = true;
                    return Some(Err(ConversionError::Read(err)));
                }
                Ok(n) => n,
            };
            let bytes = &buffer[..pending + read];
            let Some(chunk) = bytes.utf8_chunks().next() else {
                done = true;
                return None;
            };
            let text = chunk.valid();
            let valid = text.len();
            let tail = &bytes[valid..];
            // Only an unfinished character may carry over to the next read.
            if !tail.is_empty()
                && (read == 0 || str::from_utf8(tail).is_err_and(|err| err.error_len().is_some()))
            {
                done = true;
                return Some(Err(ConversionError::InvalidDocument(format!(
                    "Invalid UTF-8 at byte {}.",
                    offset + valid as u64
                ))));
            }
            pending = tail.len();
            if text.is_empty() {
                continue;
            }
            let markdown = text.to_owned();
            buffer.copy_within(valid..valid + pending, 0);
            offset += valid as u64;
            return Some(Ok(MarkdownChunk {
                markdown,
                ..Default::default()
            }));
        }
    }))
}
