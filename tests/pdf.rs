use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use x2md::{
    ConversionError, FileFormat, Language, Ocr, OcrMode, Source, convert, convert_to, iter_markdown,
};

const MIXED: &[u8] = include_bytes!("fixtures/pdf/mixed.pdf");

#[test]
fn preserves_winansi_text_even_when_the_page_looks_misencoded() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pdf/latin.pdf");
    for mode in [OcrMode::Off, OcrMode::Auto] {
        let doc = convert(
            &path,
            FileFormat::Pdf,
            Ocr {
                mode,
                ..Ocr::default()
            },
        )
        .unwrap();
        assert_eq!(doc.report.backends, ["pdf_oxide"]);
        assert!(doc.report.warnings.is_empty());
        for text in [
            "ÅÄÖÜ ÐØÆÑ × ÷ 2026",
            "áéíóú àèìòù âêîôû",
            "×××× ÷÷÷÷",
            "Ïðèâåò, ìèð! ¨æ è ¸ëêà.",
        ] {
            assert!(doc.markdown.contains(text), "{text}");
        }
    }
}

#[test]
fn reports_cyrillic_recovery_only_for_the_conflicting_font() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("e2e/fixtures/pdf");
    for mode in [OcrMode::Off, OcrMode::Auto] {
        let ocr = Ocr {
            mode,
            ..Ocr::default()
        };
        for case in ["cyrillic-encoding", "cyrillic-cid"] {
            let dir = fixtures.join(case);
            let doc = convert(dir.join("input.pdf"), FileFormat::Pdf, ocr).unwrap();
            let expected = std::fs::read_to_string(dir.join("expected.md")).unwrap();
            assert_eq!(doc.markdown, expected, "{case}");
            assert_eq!(doc.report.backends, ["pdf_oxide"]);
            assert_eq!(doc.report.warnings.len(), 1);
            let warning = &doc.report.warnings[0];
            assert_eq!(warning.code, "pdf_encoding_recovered");
            assert_eq!(warning.page.unwrap().get(), 1);
        }
        for case in ["mixed-encoding", "unicode-text"] {
            let path = fixtures.join(case).join("input.pdf");
            let doc = convert(path, FileFormat::Pdf, ocr).unwrap();
            assert_eq!(doc.report.backends, ["pdf_oxide"]);
            assert!(doc.report.warnings.is_empty(), "{case}");
            assert!(doc.markdown.contains("Café"));
        }
    }
}

fn assert_auto_recovers_text(case: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("e2e/fixtures/pdf")
        .join(case);
    let ocr = Ocr {
        mode: OcrMode::Auto,
        languages: &[Language::Russian, Language::English],
    };
    let doc = convert(dir.join("input.pdf"), FileFormat::Pdf, ocr).unwrap();
    let expected = std::fs::read_to_string(dir.join("expected.md")).unwrap();
    assert_eq!(doc.markdown, expected);
    assert_eq!(doc.report.backends, ["pdf_oxide", "poppler", "tesseract"]);
}

#[test]
fn auto_recovers_mixed_encoding_without_changing_prices_or_accents() {
    assert_auto_recovers_text("mixed-encoding");
}

#[test]
fn auto_distinguishes_cyrillic_and_latin_glyphs_with_the_same_unicode_value() {
    assert_auto_recovers_text("cyrillic-latin-collision");
}

#[test]
fn auto_recovers_type3_text_without_joining_separate_digits() {
    assert_auto_recovers_text("cyrillic-type3");
}

#[test]
fn auto_keeps_native_text_and_warns_when_english_ocr_cannot_recover_russian() {
    let source = include_bytes!("../e2e/fixtures/pdf/mixed-encoding/input.pdf").as_slice();
    let ocr = Ocr {
        mode: OcrMode::Auto,
        languages: &[Language::English],
    };
    let off = Ocr {
        mode: OcrMode::Off,
        ..ocr
    };
    let native = convert(source, FileFormat::Pdf, off).unwrap();
    let auto = convert(source, FileFormat::Pdf, ocr).unwrap();
    assert_eq!(auto.markdown, native.markdown);
    assert!(auto.report.backends.contains(&"tesseract"));
    assert_eq!(auto.report.warnings.len(), 1);
    assert_eq!(auto.report.warnings[0].page.unwrap().get(), 1);
}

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
fn auto_reads_a_scanned_paragraph_only_when_its_text_layer_is_missing() {
    // Both receipts look identical. Only the first has text behind the scan.
    let source = include_bytes!("fixtures/pdf/receipt.pdf").as_slice();
    let ocr = Ocr {
        mode: OcrMode::Auto,
        languages: &[Language::English],
    };
    let pages = iter_markdown(source, FileFormat::Pdf, ocr)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let receipt = "Receipt from Café Central, 15 May 2026\n\n\
                   Payment received in full.\n\n\
                   Total: 2 × 35.90 = 71.80 EUR";
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].markdown, receipt);
    assert_eq!(pages[0].backends, ["pdf_oxide"]);
    assert!(pages[0].warnings.is_empty());
    assert_eq!(pages[1].markdown, format!("\n\n{receipt}"));
    assert_eq!(pages[1].backends, ["pdf_oxide", "poppler", "tesseract"]);
}

#[cfg(unix)]
#[test]
fn auto_requires_tesseract_only_for_scanned_pages() {
    use std::{env, os::unix::fs::symlink, process::Command};

    // Restrict PATH in a child so other tests can still run Tesseract.
    if env::var_os("X2MD_PDF_NO_TESSERACT").is_none() {
        let tools = tempfile::tempdir().unwrap();
        let renderer = env::split_paths(&env::var_os("PATH").unwrap())
            .map(|dir| dir.join("pdftoppm"))
            .find(|path| path.is_file())
            .expect("pdftoppm is required");
        symlink(
            renderer.canonicalize().unwrap(),
            tools.path().join("pdftoppm"),
        )
        .unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("X2MD_PDF_NO_TESSERACT", "1")
            .env("PATH", tools.path())
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }

    let mut pages = iter_markdown(MIXED, FileFormat::Pdf, Ocr::default()).unwrap();
    let first = pages.next().unwrap().unwrap();
    assert_eq!(first.backends, ["pdf_oxide"]);
    assert!(first.markdown.contains("| Kazan | 730 |"));
    assert!(pages.next().unwrap().unwrap().markdown.is_empty());
    let error = pages.next().unwrap().unwrap_err();
    assert!(matches!(error, ConversionError::BackendUnavailable(s) if s.contains("tesseract")));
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
fn opening_a_pdf_skips_the_attachment() {
    fn bytes_read_by_thread() -> u64 {
        std::fs::read_to_string("/proc/thread-self/io")
            .unwrap()
            .lines()
            .find_map(|line| line.strip_prefix("rchar: "))
            .unwrap()
            .parse()
            .unwrap()
    }

    let directory = tempfile::tempdir().unwrap();
    let large = with_attachment(Path::new("tests/fixtures/pdf/mixed.pdf"), directory.path());
    let before = bytes_read_by_thread();
    let ocr = Ocr {
        mode: OcrMode::Off,
        ..Ocr::default()
    };
    let pages = iter_markdown(&large, FileFormat::Pdf, ocr).unwrap();
    let bytes = bytes_read_by_thread() - before;
    assert!(
        bytes < ATTACHMENT_SIZE,
        "opening the PDF read {bytes} bytes"
    );
    let expected = convert(MIXED, FileFormat::Pdf, ocr).unwrap();
    let pages = pages.collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(pages.len(), 4);
    assert!(pages.iter().all(|page| page.backends.contains(&"qpdf")));
    let markdown: String = pages.into_iter().map(|page| page.markdown).collect();
    assert_eq!(markdown, expected.markdown);
}

#[test]
fn preserves_page_order_across_extraction_batches() {
    let directory = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pdf/mixed.pdf");
    let small = directory.path().join("ten-pages.pdf");
    assert!(
        std::process::Command::new("qpdf")
            .args(["--empty", "--pages"])
            .arg(source)
            // Page 9 must differ from every page in the first batch to expose stale files.
            .args(["4,4,4,4,4,4,4,4,1,4", "--"])
            .arg(&small)
            .status()
            .unwrap()
            .success()
    );
    let large = with_attachment(&small, directory.path());
    let ocr = Ocr {
        mode: OcrMode::Off,
        ..Ocr::default()
    };
    let expected = iter_markdown(&small, FileFormat::Pdf, ocr)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let actual = iter_markdown(&large, FileFormat::Pdf, ocr)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(expected.len(), 10);
    assert_eq!(actual.len(), 10);
    assert!(actual[7].markdown.contains("Last native page"));
    assert!(actual[8].markdown.contains("Before table"));
    for (index, (small, large)) in expected.iter().zip(&actual).enumerate() {
        assert_eq!(small.page.unwrap().get(), index + 1);
        assert_eq!(large.page, small.page);
        assert_eq!(large.markdown, small.markdown, "page {}", index + 1);
        assert!(large.backends.contains(&"qpdf"));
    }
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
    let large = with_attachment(&source, directory.path());
    let mut reader = std::fs::File::open(large).unwrap();
    let document = convert(Source::Reader(&mut reader), FileFormat::Pdf, ocr).unwrap();
    assert!(document.markdown.contains("A section heading"));
    assert_eq!(document.report.warnings.len(), 1);
    assert_eq!(document.report.warnings[0].code, "pdf_structure_tags");
    assert_eq!(document.report.warnings[0].page, None);
}

const ATTACHMENT_SIZE: u64 = 16 << 20;

fn with_attachment(source: &Path, directory: &Path) -> PathBuf {
    let attachment = directory.join("attachment.json");
    let mut file = std::fs::File::create(&attachment).unwrap();
    file.write_all(b"[]").unwrap();
    io::copy(&mut io::repeat(b' ').take(ATTACHMENT_SIZE), &mut file).unwrap();
    drop(file);
    let large = directory.join("large.pdf");
    assert!(
        std::process::Command::new("qpdf")
            .arg(source)
            .args(["--compress-streams=n", "--add-attachment"])
            .arg(attachment)
            .arg("--")
            .arg(&large)
            .status()
            .unwrap()
            .success()
    );
    assert!(large.metadata().unwrap().len() >= ATTACHMENT_SIZE);
    large
}
