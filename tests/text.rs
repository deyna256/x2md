use std::io::{self, Cursor, Read, Write};
use tempfile::NamedTempFile;
use x2md::{ConversionError, FileFormat, Ocr, OcrMode, Source, convert, convert_to, iter_markdown};

#[test]
fn preserves_utf8_and_line_endings_through_all_sources() {
    let text = "\u{feff}# Глава 📚\r\n\r\n- вторая  \rтретья\n\nбез переноса";
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(text.as_bytes()).unwrap();

    for format in [FileFormat::Txt, FileFormat::Markdown] {
        let document = convert(file.path(), format, Ocr::default()).unwrap();
        assert_eq!(document.markdown, text);
        assert_eq!(document.report.source_format, format);

        let mut output = Vec::new();
        convert_to(text.as_bytes(), format, Ocr::default(), &mut output).unwrap();
        assert_eq!(output, text.as_bytes());

        // One byte at a time splits every multibyte character across reads.
        let mut reader = OneByte(text.bytes().map(Ok));
        let mut joined = String::new();
        for chunk in iter_markdown(Source::Reader(&mut reader), format, Ocr::default()).unwrap() {
            joined.push_str(&chunk.unwrap().markdown);
        }
        assert_eq!(joined, text);
    }
}

struct OneByte<I>(I);
impl<I: Iterator<Item = io::Result<u8>>> Read for OneByte<I> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Some(byte) = self.0.next().transpose()? else {
            return Ok(0);
        };
        buf[0] = byte;
        Ok(1)
    }
}

#[test]
fn emits_complete_text_while_a_character_is_split_between_reads() {
    let text = "a😀z";
    for split in 2..5 {
        let (left, right) = text.as_bytes().split_at(split);
        let mut reader = left.chain(right);
        let mut chunks =
            iter_markdown(Source::Reader(&mut reader), FileFormat::Txt, Ocr::default()).unwrap();
        assert_eq!(chunks.next().unwrap().unwrap().markdown, "a");
        let remainder: String = chunks.map(|chunk| chunk.unwrap().markdown).collect();
        assert_eq!(remainder, "😀z");
    }
}

#[test]
fn preserves_a_whole_file_across_buffer_boundaries() {
    // The first byte of the emoji is the last byte of the first 64 KiB read.
    let mut text = "a".repeat(64 * 1024 - 1);
    text.push_str("📚\r\n");
    for line in 0..10_000 {
        text.push_str(&format!("Строка {line}\r\n"));
    }
    text.push_str("Конец");
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(text.as_bytes()).unwrap();

    let mut joined = String::new();
    for chunk in iter_markdown(file.path(), FileFormat::Txt, Ocr::default()).unwrap() {
        joined.push_str(&chunk.unwrap().markdown);
    }
    assert_eq!(joined, text);
    let document = convert(file.path(), FileFormat::Txt, Ocr::default()).unwrap();
    assert_eq!(document.markdown, text);
}

#[test]
fn yields_part_of_a_long_line_and_leaves_the_rest_unread() {
    let long_line = "я".repeat(1_000_000);
    let mut reader = Cursor::new(long_line.as_bytes());
    reader.set_position(2);
    let mut chunks =
        iter_markdown(Source::Reader(&mut reader), FileFormat::Txt, Ocr::default()).unwrap();
    let first = chunks.next().unwrap().unwrap().markdown;
    drop(chunks);
    assert!(!first.is_empty());
    assert!(first.len() < long_line.len() - 2);
    assert!(long_line[2..].starts_with(&first));
    assert_eq!(reader.position(), 2 + first.len() as u64);
}

#[test]
fn rejects_invalid_and_truncated_utf8_at_the_original_byte_offset() {
    for tail in [&[0xff][..], &[0xf0, 0x9f], &[0xe2, b'a']] {
        let mut reader = OneByte(b"ok".iter().chain(tail).map(|&b| Ok(b)));
        let mut output = Vec::new();
        let error = convert_to(
            Source::Reader(&mut reader),
            FileFormat::Txt,
            Ocr::default(),
            &mut output,
        )
        .unwrap_err();
        assert!(
            matches!(error, ConversionError::InvalidDocument(ref reason) if reason.contains("byte 2."))
        );
        assert_eq!(output, b"ok");
    }

    let mut reader = "я".as_bytes().chain(&b"abc\xff"[..]);
    let error = convert(Source::Reader(&mut reader), FileFormat::Txt, Ocr::default()).unwrap_err();
    assert!(
        matches!(error, ConversionError::InvalidDocument(reason) if reason.contains("byte 5."))
    );
}

#[test]
fn retries_interrupted_reads_and_stops_after_a_read_error() {
    let mut reader = OneByte(
        [
            Err(io::ErrorKind::Interrupted.into()),
            Ok(b'A'),
            Err(io::ErrorKind::BrokenPipe.into()),
            Ok(b'B'),
        ]
        .into_iter(),
    );
    let mut chunks =
        iter_markdown(Source::Reader(&mut reader), FileFormat::Txt, Ocr::default()).unwrap();
    assert_eq!(chunks.next().unwrap().unwrap().markdown, "A");
    assert!(
        matches!(chunks.next(), Some(Err(ConversionError::Read(e))) if e.kind() == io::ErrorKind::BrokenPipe)
    );
    assert!(chunks.next().is_none());
}

#[test]
fn accepts_empty_text_and_rejects_forced_ocr_before_opening_a_file() {
    let ocr = Ocr {
        mode: OcrMode::Force,
        ..Default::default()
    };
    for format in [FileFormat::Txt, FileFormat::Markdown] {
        assert_eq!(
            convert(b"".as_slice(), format, Ocr::default())
                .unwrap()
                .markdown,
            ""
        );
        assert!(matches!(
            convert("missing", format, ocr),
            Err(ConversionError::UnsupportedOcrMode { format: rejected, mode: OcrMode::Force })
                if rejected == format
        ));
    }
}
