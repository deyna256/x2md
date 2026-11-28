use std::io::{self, Cursor, Read, Write};
use tempfile::NamedTempFile;
use x2md::{ConversionError, FileFormat, Ocr, OcrMode, Source, convert, convert_to, iter_markdown};

#[test]
fn converts_csv_and_tsv_files_without_changing_columns_or_numbers() {
    let table = "| ID | City | Note |\n| --- | --- | --- |\n| 0012 | Москва, РФ |  |\n";
    for (format, input) in [
        (FileFormat::Csv, "ID,City,Note\r\n0012,\"Москва, РФ\",\r\n"),
        (FileFormat::Tsv, "ID\tCity\tNote\n0012\tМосква, РФ\t"),
    ] {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(input.as_bytes()).unwrap();
        let doc = convert(file.path(), format, Ocr::default()).unwrap();
        assert_eq!(doc.markdown, table);
        assert_eq!(doc.report.source_format, format);
    }
}

#[test]
fn keeps_multiline_and_markdown_content_inside_one_cell() {
    let input =
        b"value,detail\nx,\"one\r\ntwo\nthree\rfour \"\"yes\"\" |\\| &lt; <br> [x] *y* `z`\"";
    let doc = convert(input.as_slice(), FileFormat::Csv, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "| value | detail |\n| --- | --- |\n| x | one<br>two<br>three<br>four \"yes\" \\|&#92;\\| &amp;lt; &lt;br> \\[x\\] \\*y\\* \\`z\\` |\n"
    );
}

#[test]
fn handles_empty_input_and_header_only_tables() {
    for (input, expected) in [
        ("", ""),
        ("\u{feff}", ""),
        ("one\ttwo", "| one | two |\n| --- | --- |\n"),
    ] {
        assert_eq!(
            convert(input.as_bytes(), FileFormat::Tsv, Ocr::default())
                .unwrap()
                .markdown,
            expected
        );
    }
}

#[test]
fn preserves_padding_and_quoted_tabs_in_tsv_cells() {
    let input = b"key\tvalue\na\t\" x\ty \"";
    let doc = convert(input.as_slice(), FileFormat::Tsv, Ocr::default()).unwrap();
    assert_eq!(
        doc.markdown,
        "| key | value |\n| --- | --- |\n| a | &#32;x&#9;y&#32; |\n"
    );
}

#[test]
fn yields_buffered_rows_before_reading_more_input() {
    let mut tail = Cursor::new(b"3,4\n");
    let mut reader = b"a,b\n1,2\n".as_slice().chain(&mut tail);
    let mut chunks =
        iter_markdown(Source::Reader(&mut reader), FileFormat::Csv, Ocr::default()).unwrap();
    assert_eq!(
        chunks.next().unwrap().unwrap().markdown,
        "| a | b |\n| --- | --- |\n"
    );
    assert_eq!(chunks.next().unwrap().unwrap().markdown, "| 1 | 2 |\n");
    drop(chunks);
    assert_eq!(tail.position(), 0);
}

#[test]
fn reports_late_record_errors_and_preserves_the_rows_already_written() {
    for (bad, reason) in [
        (b"private".as_slice(), "record 3 (expected 2, found 1)"),
        (b"x,y,z", "record 3 (expected 2, found 3)"),
        (b"x,\xff", "Record 3, field 2 is not valid UTF-8"),
    ] {
        let input = [b"a,b\n1,2\n".as_slice(), bad].concat();
        let mut output = Vec::new();
        let err = convert_to(
            input.as_slice(),
            FileFormat::Csv,
            Ocr::default(),
            &mut output,
        )
        .unwrap_err();
        assert!(
            matches!(err, ConversionError::InvalidDocument(s) if s.contains(reason) && !s.contains("private"))
        );
        assert_eq!(output, b"| a | b |\n| --- | --- |\n| 1 | 2 |\n");
    }
}

#[test]
fn iterator_stops_after_an_invalid_record() {
    for input in [b"a,b\nbad\n3,4".as_slice(), b"a,b\nx,\xff\n3,4"] {
        let mut chunks = iter_markdown(input, FileFormat::Csv, Ocr::default()).unwrap();
        assert!(chunks.next().unwrap().is_ok());
        assert!(matches!(
            chunks.next(),
            Some(Err(ConversionError::InvalidDocument(_)))
        ));
        assert!(chunks.next().is_none());
    }
}

#[test]
fn rejects_forced_ocr_for_both_formats_before_opening_input() {
    let ocr = Ocr {
        mode: OcrMode::Force,
        ..Ocr::default()
    };
    for format in [FileFormat::Csv, FileFormat::Tsv] {
        assert!(matches!(
            convert("missing", format, ocr),
            Err(ConversionError::UnsupportedOcrMode { format: f, mode: OcrMode::Force }) if f == format
        ));
    }
}

struct ShortReads<'a> {
    bytes: &'a [u8],
    interrupt: bool,
}
impl Read for ShortReads<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.interrupt = !self.interrupt;
        if self.interrupt {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let count = buf.len().min(1);
        self.bytes.read(&mut buf[..count])
    }
}

#[test]
fn parses_a_quoted_header_after_a_split_bom_and_retries_interrupted_reads() {
    let mut reader = ShortReads {
        bytes: "\u{feff}\"a,b\",c\n1,2".as_bytes(),
        interrupt: false,
    };
    let doc = convert(Source::Reader(&mut reader), FileFormat::Csv, Ocr::default()).unwrap();
    assert_eq!(doc.markdown, "| a,b | c |\n| --- | --- |\n| 1 | 2 |\n");
}

#[test]
fn preserves_the_input_error_kind() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }
    let mut input = b"a\tb\n".as_slice().chain(Broken);
    let mut chunks =
        iter_markdown(Source::Reader(&mut input), FileFormat::Tsv, Ocr::default()).unwrap();
    assert!(chunks.next().unwrap().is_ok());
    assert!(
        matches!(chunks.next(), Some(Err(ConversionError::Read(e))) if e.kind() == io::ErrorKind::ConnectionReset)
    );
    assert!(chunks.next().is_none());
}
