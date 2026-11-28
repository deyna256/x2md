use crate::conversion::Chunks;
use crate::{ConversionError, FileFormat, MarkdownChunk, Ocr, OcrMode, Source};
use encoding_rs::{DecoderResult, UTF_8};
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
    let mut decoder = UTF_8.new_decoder_without_bom_handling();
    let mut buffer = vec![0; 64 * 1024];
    let mut offset = 0_u64;
    let mut done = false;

    Box::new(std::iter::from_fn(move || {
        let mut markdown = String::new();
        while !done {
            let read = match reader.read(&mut buffer) {
                Ok(n) => n,
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) => {
                    done = true;
                    return Some(Err(ConversionError::Read(err)));
                }
            };
            done = read == 0;
            let capacity = decoder
                .max_utf8_buffer_length_without_replacement(read)
                .expect("a 64 KiB read fits in a String");
            markdown.reserve(capacity);
            let (status, _) =
                decoder.decode_to_string_without_replacement(&buffer[..read], &mut markdown, done);
            // Strict UTF-8 preserves every byte, so decoded length is also the source offset.
            offset += markdown.len() as u64;
            match status {
                DecoderResult::InputEmpty if markdown.is_empty() => continue,
                DecoderResult::InputEmpty => {
                    return Some(Ok(MarkdownChunk {
                        markdown,
                        ..Default::default()
                    }));
                }
                DecoderResult::Malformed(..) => {
                    done = true;
                    return Some(Err(ConversionError::InvalidDocument(format!(
                        "Invalid UTF-8 at byte {offset}."
                    ))));
                }
                DecoderResult::OutputFull => unreachable!("reserved the decoder's upper bound"),
            }
        }
        None
    }))
}
