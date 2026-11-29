use std::io::{self, Read};
use std::path::Path;
use x2md::{
    ConversionError, FileFormat, Language, Ocr, OcrMode, Source, convert, convert_to, iter_markdown,
};

const MIXED: &[u8] = include_bytes!("fixtures/pdf/mixed.pdf");

#[test]
fn routes_each_page_in_order_for_all_ocr_modes() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pdf/mixed.pdf");
    for mode in [OcrMode::Off, OcrMode::Auto, OcrMode::Force] {
        let ocr = Ocr {
            mode,
            languages: &[Language::English],
        };
        let pages = iter_markdown(&path, FileFormat::Pdf, ocr)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            pages
                .iter()
                .map(|p| p.page.unwrap().get())
                .collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
        assert!(pages[0].markdown.contains("Before table"));
        if mode != OcrMode::Force {
            assert!(pages[0].markdown.contains("| Kazan | 730 |"));
            assert_eq!(pages[0].backends, ["pdf_oxide"]);
        }
        assert!(pages[1].markdown.is_empty());
        assert!(pages[3].markdown.starts_with("\n\nLast native page"));
        for (index, page) in pages.iter().enumerate() {
            let recognized = match mode {
                OcrMode::Off => false,
                OcrMode::Auto => index == 2,
                OcrMode::Force => index != 1,
            };
            assert_eq!(page.backends.contains(&"tesseract"), recognized);
            if mode == OcrMode::Off && index == 2 {
                assert_eq!(page.warnings.len(), 1);
                assert_eq!(page.warnings[0].code, "missing_text_layer");
                assert_eq!(page.warnings[0].page, page.page);
                assert!(page.markdown.is_empty());
            } else {
                assert!(page.warnings.is_empty());
            }
        }
        if mode != OcrMode::Off {
            assert!(pages[2].markdown.starts_with("\n\nSCANNED CHAPTER"));
        }
    }
}

#[test]
fn accepts_bytes_and_non_seekable_readers() {
    let ocr = Ocr {
        mode: OcrMode::Off,
        ..Default::default()
    };
    let document = convert(MIXED, FileFormat::Pdf, ocr).unwrap();
    let mut reader = MIXED[..10].chain(&MIXED[10..]);
    let mut out = Vec::new();
    let report = convert_to(Source::Reader(&mut reader), FileFormat::Pdf, ocr, &mut out).unwrap();
    assert_eq!(out, document.markdown.as_bytes());
    assert_eq!(report.source_format, FileFormat::Pdf);
    assert_eq!(report.backends, ["pdf_oxide", "poppler"]);
    assert_eq!(report.warnings, document.report.warnings);
}

#[test]
fn reports_input_and_document_errors_before_writing() {
    let mut out = Vec::new();
    let directory = tempfile::tempdir().unwrap();
    for mode in [OcrMode::Off, OcrMode::Auto, OcrMode::Force] {
        let ocr = Ocr {
            mode,
            ..Ocr::default()
        };
        let err = convert_to(b"invalid".as_slice(), FileFormat::Pdf, ocr, &mut out).unwrap_err();
        assert!(matches!(err, ConversionError::InvalidDocument(_)));
        let err = convert_to("no-such-file.pdf", FileFormat::Pdf, ocr, &mut out).unwrap_err();
        assert!(matches!(err, ConversionError::Read(e) if e.kind() == io::ErrorKind::NotFound));
        let err = convert_to(directory.path(), FileFormat::Pdf, ocr, &mut out).unwrap_err();
        assert!(matches!(err, ConversionError::Read(_)));
        assert!(out.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn unreadable_pdf_preserves_permission_denied_in_every_ocr_mode() {
    use std::{fs, os::unix::fs::PermissionsExt};

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("private.pdf");
    fs::write(&path, MIXED).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&path).is_ok() {
        return; // Privileged users can read mode-000 files.
    }
    for mode in [OcrMode::Off, OcrMode::Auto, OcrMode::Force] {
        let ocr = Ocr {
            mode,
            ..Ocr::default()
        };
        let err = convert(&path, FileFormat::Pdf, ocr).unwrap_err();
        assert!(
            matches!(&err, ConversionError::Read(e) if e.kind() == io::ErrorKind::PermissionDenied),
            "{mode:?}: {err}"
        );
    }
}

#[test]
fn preserves_a_read_error_while_staging_a_stream() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::ConnectionReset.into())
        }
    }
    let mut source = MIXED[..10].chain(Broken);
    assert!(matches!(
        iter_markdown(Source::Reader(&mut source), FileFormat::Pdf, Ocr::default()),
        Err(ConversionError::Read(e)) if e.kind() == io::ErrorKind::ConnectionReset
    ));
}

#[test]
fn a_native_page_number_does_not_hide_a_scan() {
    let source = include_bytes!("fixtures/pdf/scan-with-number.pdf").as_slice();
    let ocr = Ocr {
        mode: OcrMode::Off,
        languages: &[Language::English],
    };
    let native = convert(source, FileFormat::Pdf, ocr).unwrap();
    assert_eq!(native.markdown, "7");
    let auto = convert(
        source,
        FileFormat::Pdf,
        Ocr {
            mode: OcrMode::Auto,
            ..ocr
        },
    )
    .unwrap();
    assert!(auto.markdown.contains("SCANNED CHAPTER"));
    assert_eq!(auto.report.backends, ["pdf_oxide", "poppler", "tesseract"]);
}

#[test]
fn an_illustration_preserves_native_markdown() {
    let source = include_bytes!("fixtures/pdf/illustrated-table.pdf").as_slice();
    let native = convert(
        source,
        FileFormat::Pdf,
        Ocr {
            mode: OcrMode::Off,
            ..Ocr::default()
        },
    )
    .unwrap();
    let auto = convert(source, FileFormat::Pdf, Ocr::default()).unwrap();
    assert!(native.markdown.contains("# Quarterly report"));
    assert!(native.markdown.contains("Kazan 730"));
    assert!(native.markdown.contains("Tomsk 855"));
    assert_eq!(auto.markdown, native.markdown);
    assert_eq!(auto.report.backends, ["pdf_oxide"]);
}

#[cfg(target_os = "linux")]
#[test]
fn opening_a_pdf_skips_unreferenced_stream_contents() {
    use std::io::{Seek, SeekFrom, Write};

    fn bytes_read_by_thread() -> u64 {
        std::fs::read_to_string("/proc/thread-self/io")
            .unwrap()
            .lines()
            .find_map(|line| line.strip_prefix("rchar: "))
            .unwrap()
            .parse()
            .unwrap()
    }

    const STREAM_SIZE: u64 = 16 << 20;
    let start = MIXED.windows(6).position(|b| b == b"\nxref\n").unwrap() + 1;
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(&MIXED[..start]).unwrap();
    writeln!(file, "15 0 obj\n<< /Length {STREAM_SIZE} >>\nstream").unwrap();
    file.seek(SeekFrom::Current(STREAM_SIZE as i64)).unwrap();
    writeln!(file, "\nendstream\nendobj").unwrap();
    let offset = file.stream_position().unwrap();
    let trailer = std::str::from_utf8(&MIXED[start..]).unwrap();
    let trailer = trailer.split_once("startxref").unwrap().0;
    let trailer = trailer
        .replace("0 15\n", "0 16\n")
        .replace("/Size 15", "/Size 16");
    let trailer = trailer.replace("trailer\n", &format!("{start:010} 00000 n \ntrailer\n"));
    writeln!(file, "{trailer}startxref\n{offset}\n%%EOF").unwrap();

    let before = bytes_read_by_thread();
    let ocr = Ocr {
        mode: OcrMode::Off,
        ..Ocr::default()
    };
    let pages = iter_markdown(file.path(), FileFormat::Pdf, ocr).unwrap();
    let bytes = bytes_read_by_thread() - before;
    assert!(bytes < STREAM_SIZE, "opening the PDF read {bytes} bytes");
    let expected = convert(MIXED, FileFormat::Pdf, ocr).unwrap();
    let pages = pages.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(pages.len(), 4);
    assert!(pages.iter().all(|page| page.backends.contains(&"qpdf")));
    let markdown: String = pages.into_iter().map(|page| page.markdown).collect();
    assert_eq!(markdown, expected.markdown);
}

#[test]
fn a_jpx_scan_with_a_native_footer_is_classified_for_ocr() {
    let source = include_bytes!("fixtures/pdf/large-jpx.pdf").as_slice();
    let first = iter_markdown(source, FileFormat::Pdf, Ocr::default())
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert!(first.backends.contains(&"tesseract"));
    assert!(first.markdown.contains("LARGE SCAN"));
}

/// Run with the native library on the loader path; CI installs the pinned build.
#[test]
#[ignore = "requires PDFium"]
fn renders_large_jpx_with_crop_rotation_and_annotations() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pdf/large-jpx.pdf");
    for mode in [OcrMode::Auto, OcrMode::Force] {
        let ocr = Ocr {
            mode,
            languages: &[Language::English],
        };
        let pages = iter_markdown(&path, FileFormat::Pdf, ocr)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(pages.len(), 4);
        for i in [0, 3] {
            assert!(pages[i].backends.contains(&"pdfium"), "{:?}", pages[i]);
            assert!(pages[i].markdown.contains("LARGE SCAN"));
        }
        // Poppler includes the label that falls outside this page's CropBox.
        assert!(pages[1].backends.contains(&"poppler"));
        assert!(pages[1].markdown.contains("LARGE SCAN"));
        assert!(pages[2].markdown.contains("VISIBLE NOTE"));
        assert!(pages[2].markdown.contains("FORM VALUE"));
        if mode == OcrMode::Force {
            assert!(pages[2].backends.contains(&"pdfium"));
            assert!(pages[2].markdown.contains("LARGE SCAN"));
        }
    }
}

#[test]
fn reports_when_page_extraction_can_lose_document_tags() {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pdf/tagged-heading.pdf");
    let ocr = Ocr {
        mode: OcrMode::Off,
        ..Ocr::default()
    };
    let small = convert(&source, FileFormat::Pdf, ocr).unwrap();
    assert!(small.markdown.contains("#### A section heading"));
    assert!(small.report.warnings.is_empty());

    let directory = tempfile::tempdir().unwrap();
    let attachment = directory.path().join("attachment.bin");
    std::fs::File::create(&attachment)
        .unwrap()
        .set_len(9 << 20)
        .unwrap();
    let large = directory.path().join("large.pdf");
    assert!(
        std::process::Command::new("qpdf")
            .arg(&source)
            .args(["--compress-streams=n", "--add-attachment"])
            .arg(attachment)
            .arg("--")
            .arg(&large)
            .status()
            .unwrap()
            .success()
    );
    assert!(large.metadata().unwrap().len() > 8 << 20);
    let document = convert(&large, FileFormat::Pdf, ocr).unwrap();
    assert!(document.markdown.contains("A section heading"));
    assert_eq!(document.report.warnings.len(), 1);
    assert_eq!(document.report.warnings[0].code, "pdf_structure_tags");
    assert_eq!(document.report.warnings[0].page, None);
}
