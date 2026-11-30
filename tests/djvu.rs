use std::io::{self, Cursor, Read};
use std::path::Path;
use std::{error::Error, fs};
use x2md::{
    ConversionError, FileFormat::Djvu, Language, Ocr, OcrMode, Source, convert, convert_to,
    iter_markdown,
};

// Three original synthetic 16×16 pages; the middle page has no text layer.
const BOOK: &[u8] = include_bytes!("fixtures/djvu/book.djvu");
// Same document, stored with its first and last component in reverse physical order.
const REORDERED: &[u8] = include_bytes!("fixtures/djvu/reordered.djvu");
const LAST_PAGE: &[u8] = include_bytes!("fixtures/djvu/indirect/last.djvu");
const FIRST: &str =
    "Это природно-ресурсный район. Другой природно-ресурсный район. Здесь экономика. Экономика.";
const LAST: &str = "Последняя страница.";
const OFF: Ocr<'static> = Ocr {
    mode: OcrMode::Off,
    languages: &[],
};
const SCAN: &[u8] = include_bytes!("fixtures/djvu/scan-first.djvu");
const OCR_BOOK: &[u8] = include_bytes!("fixtures/djvu/ocr-mixed.djvu");

fn scan_with_chunk(id: [u8; 4], data: Vec<u8>) -> Vec<u8> {
    use djvu_rs::iff::{Chunk, EmitPart, partial_emit};
    let chunk = Chunk::Leaf { id, data };
    partial_emit(
        *b"DJVU",
        &[EmitPart::Verbatim(&SCAN[16..]), EmitPart::Chunk(&chunk)],
    )
    .unwrap()
}

#[test]
fn reports_directory_pages_and_repairs_only_attested_words() {
    let ocr = Ocr {
        mode: OcrMode::Off,
        languages: &[Language::Russian],
    };
    let chunks = iter_markdown(REORDERED, Djvu, ocr)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        chunks
            .iter()
            .map(|c| c.page.unwrap().get())
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(chunks[0].markdown, FIRST);
    assert!(chunks[1].markdown.is_empty());
    assert_eq!(chunks[1].warnings[0].code, "missing_text_layer");
    assert_eq!(chunks[1].warnings[0].page, chunks[1].page);
    assert_eq!(chunks[2].markdown, format!("\n\n{LAST}"));
}

#[test]
fn all_sources_and_both_document_layouts_agree() {
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/djvu");
    let expected = convert(BOOK, Djvu, OFF).unwrap();
    assert_eq!(expected.markdown, format!("{FIRST}\n\n{LAST}"));
    assert_eq!(expected.report.warnings.len(), 1);
    let mut reader = Cursor::new([b"skip".as_slice(), BOOK].concat());
    reader.set_position(4);
    for src in [
        Source::Reader(&mut reader),
        files.join("book.djvu").into(),
        files.join("reordered.djvu").into(),
        REORDERED.into(),
        files.join("indirect/index.djvu").into(),
    ] {
        let mut output = Vec::new();
        let report = convert_to(src, Djvu, OFF, &mut output).unwrap();
        assert_eq!(output, expected.markdown.as_bytes());
        assert_eq!(report.backends, ["djvu-rs"]);
        assert_eq!(report.warnings, expected.report.warnings);
    }
}

#[test]
fn collecting_and_batching_follow_the_same_directory_order() {
    let expected = convert(BOOK, Djvu, OFF).unwrap();
    let jobs = [(REORDERED, Djvu), (LAST_PAGE, Djvu)];
    let docs = x2md::convert_many(jobs, OFF)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(docs.len(), jobs.len());
    assert_eq!(docs[0].markdown, expected.markdown);
    assert_eq!(docs[0].report.warnings, expected.report.warnings);
    assert_eq!(docs[1].markdown, LAST);
    assert!(docs[1].report.warnings.is_empty());
    assert!(docs.iter().all(|doc| doc.report.backends == ["djvu-rs"]));
}

#[test]
fn distinguishes_io_and_invalid_documents() {
    struct Unreadable;
    impl Read for Unreadable {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::PermissionDenied.into())
        }
    }
    assert!(
        matches!(convert(Source::Reader(&mut Unreadable), Djvu, OFF), Err(ConversionError::Read(err)) if err.kind()==io::ErrorKind::PermissionDenied)
    );
    let index = include_bytes!("fixtures/djvu/indirect/index.djvu");
    let mut reader = Cursor::new(index);
    for input in [Source::Bytes(index), Source::Reader(&mut reader)] {
        assert!(matches!(
            convert(input, Djvu, OFF),
            Err(ConversionError::InvalidDocument(msg)) if msg.contains("path to the index")
        ));
    }
    assert!(matches!(
        convert(b"invalid".as_slice(), Djvu, OFF),
        Err(ConversionError::InvalidDocument(_))
    ));
}

#[test]
fn image_only_page_produces_only_a_warning() {
    let blank = include_bytes!("fixtures/djvu/indirect/blank.djvu");
    let doc = convert(blank.as_slice(), Djvu, OFF).unwrap();
    assert!(doc.markdown.is_empty());
    assert_eq!(doc.report.warnings.len(), 1);
    assert_eq!(doc.report.warnings[0].page.unwrap().get(), 1);
}

#[test]
fn routes_native_scanned_and_blank_pages_in_every_mode_and_source() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/djvu/ocr-mixed.djvu");
    for mode in [OcrMode::Auto, OcrMode::Off, OcrMode::Force] {
        let mut reader = Cursor::new(OCR_BOOK);
        for source in [
            Source::from(&path),
            Source::Bytes(OCR_BOOK),
            Source::Reader(&mut reader),
        ] {
            let pages = iter_markdown(
                source,
                Djvu,
                Ocr {
                    mode,
                    languages: &[Language::Russian, Language::English],
                },
            )
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
            assert_eq!(pages.len(), 5);
            for (index, page) in pages.iter().enumerate() {
                assert_eq!(page.page.unwrap().get(), index + 1);
                let scanned = matches!(index, 1 | 3);
                let rendered =
                    mode == OcrMode::Force || (mode == OcrMode::Auto && (scanned || index == 2));
                assert_eq!(page.backends.contains(&"djvulibre"), rendered);
                assert_eq!(page.backends.contains(&"tesseract"), rendered && scanned);
                if scanned && mode != OcrMode::Off {
                    let marker = if index == 1 {
                        "CONTROL FIRST"
                    } else {
                        "CONTROL SECOND"
                    };
                    assert!(
                        page.markdown.contains(marker),
                        "{mode:?}: {}",
                        page.markdown
                    );
                    assert!(page.markdown.contains("Робот видит препятствие"));
                } else if index == 0 && mode != OcrMode::Force {
                    assert_eq!(page.markdown, FIRST);
                } else if index == 4 && mode != OcrMode::Force {
                    assert_eq!(page.markdown, format!("\n\n{LAST}"));
                } else {
                    assert!(page.markdown.is_empty());
                }
                if mode == OcrMode::Off && (scanned || index == 2) {
                    assert_eq!(page.warnings[0].code, "missing_text_layer");
                    assert_eq!(page.warnings[0].page, page.page);
                } else {
                    assert!(page.warnings.is_empty());
                }
            }
        }
    }
}

#[test]
fn auto_recognizes_valid_empty_and_whitespace_text_layers() {
    for text in ["", " \t\r\n"] {
        for id in [*b"TXTa", *b"TXTz"] {
            let mut layer = (text.len() as u32).to_be_bytes()[1..].to_vec();
            layer.extend_from_slice(text.as_bytes());
            layer.push(1);
            if id == *b"TXTz" {
                layer = djvu_rs::bzz_encode::bzz_encode(&layer);
            }
            let bytes = scan_with_chunk(id, layer);
            let off = convert(bytes.as_slice(), Djvu, OFF).unwrap();
            assert!(off.markdown.is_empty());
            assert_eq!(off.report.warnings[0].code, "missing_text_layer");
            let auto = convert(bytes.as_slice(), Djvu, Ocr::default()).unwrap();
            assert!(auto.markdown.contains("CONTROL FIRST"));
            assert!(auto.report.backends.contains(&"tesseract"));
            assert!(auto.report.warnings.is_empty());
        }
    }
}

#[test]
fn ocr_follows_directory_order_when_scan_components_are_physically_reversed() {
    let last = include_bytes!("fixtures/djvu/scan-last.djvu").as_slice();
    let bundle = djvu_rs::djvm::merge(&[SCAN, last]).unwrap();
    let dirm = bundle.windows(4).position(|tag| tag == b"DIRM").unwrap();
    let first = u32::from_be_bytes(bundle[dirm + 11..dirm + 15].try_into().unwrap()) as usize;
    let second = u32::from_be_bytes(bundle[dirm + 15..dirm + 19].try_into().unwrap()) as usize;
    assert!(first < second);
    let mut reversed = bundle[..first].to_vec();
    reversed.extend_from_slice(&bundle[second..]);
    reversed.extend_from_slice(&bundle[first..second]);
    let new_first = (first + bundle.len() - second) as u32;
    reversed[dirm + 11..dirm + 15].copy_from_slice(&new_first.to_be_bytes());
    reversed[dirm + 15..dirm + 19].copy_from_slice(&(first as u32).to_be_bytes());
    for mode in [OcrMode::Auto, OcrMode::Force] {
        let pages = iter_markdown(
            reversed.as_slice(),
            Djvu,
            Ocr {
                mode,
                languages: &[Language::English],
            },
        )
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
        assert_eq!(pages.len(), 2);
        for (index, marker) in ["CONTROL FIRST", "CONTROL SECOND"].iter().enumerate() {
            assert_eq!(pages[index].page.unwrap().get(), index + 1);
            assert!(pages[index].markdown.contains(marker));
            assert!(pages[index].warnings.is_empty());
            assert_eq!(pages[index].markdown.starts_with("\n\n"), index != 0);
        }
    }
}

#[test]
fn force_ignores_an_invalid_text_layer_and_auto_preserves_its_error() {
    let bytes = scan_with_chunk(*b"TXTz", vec![0xff, 0xff]);
    assert!(matches!(
        convert(bytes.as_slice(), Djvu, Ocr::default()),
        Err(ConversionError::InvalidDocument(_))
    ));
    let document = convert(
        bytes.as_slice(),
        Djvu,
        Ocr {
            mode: OcrMode::Force,
            languages: &[Language::English],
        },
    )
    .unwrap();
    assert!(document.markdown.contains("CONTROL FIRST"));
}

#[test]
fn recognizes_indirect_scans_with_index_and_escaped_component_names() {
    for name in ["index.djvu", "page%2fscan.djvu", "страница с пробелом.djvu"] {
        let temp = tempfile::tempdir().unwrap();
        let index = djvu_rs::djvm::create_indirect_with_components(&[(name, SCAN)]).unwrap();
        fs::write(temp.path().join(name), SCAN).unwrap();
        let path = temp.path().join("book.djvu");
        fs::write(&path, &index).unwrap();
        let document = convert(&path, Djvu, Ocr::default()).unwrap();
        assert!(document.markdown.contains("CONTROL FIRST"), "{name}");
        assert!(document.report.warnings.is_empty());
    }
}

#[test]
fn rendering_rejects_external_includes_without_affecting_text_only_conversion() {
    for name in ["../outside.djvi", "/tmp/outside.djvi", "unlisted.djvi"] {
        let bytes = scan_with_chunk(*b"INCL", name.as_bytes().to_vec());
        assert!(
            convert(bytes.as_slice(), Djvu, OFF)
                .unwrap()
                .markdown
                .is_empty()
        );
        for mode in [OcrMode::Auto, OcrMode::Force] {
            let error = convert(
                bytes.as_slice(),
                Djvu,
                Ocr {
                    mode,
                    languages: &[],
                },
            )
            .unwrap_err();
            assert!(
                matches!(error, ConversionError::InvalidDocument(message) if message.contains("INCL"))
            );
        }
    }
}

#[test]
fn corpus_layouts_preserve_text_pages_and_warnings_for_every_source() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/djvu");
    let cases: &[(&str, &[u8], &[&str])] = &[
        (
            "progressive-scans.djvu",
            include_bytes!("fixtures/djvu/progressive-scans.djvu"),
            &["", "", ""],
        ),
        (
            "mixed-text.djvu",
            include_bytes!("fixtures/djvu/mixed-text.djvu"),
            &["Первая страница.", "", "\n\nLast page."],
        ),
        (
            "shared-thumbnail.djvu",
            include_bytes!("fixtures/djvu/shared-thumbnail.djvu"),
            &["Shared first.", "\n\nShared last."],
        ),
        (
            "legacy-gray.djvu",
            include_bytes!("fixtures/djvu/legacy-gray.djvu"),
            &[""],
        ),
        (
            "legacy-color.djvu",
            include_bytes!("fixtures/djvu/legacy-color.djvu"),
            &[""],
        ),
    ];
    for &(name, bytes, expected) in cases {
        for mode in [OcrMode::Auto, OcrMode::Off, OcrMode::Force] {
            let mut reader = Cursor::new(bytes);
            for (kind, source) in [
                ("path", Source::from(fixtures.join(name))),
                ("bytes", Source::Bytes(bytes)),
                ("reader", Source::Reader(&mut reader)),
            ] {
                let context = format!("{name}, {mode:?}, {kind}");
                let pages = iter_markdown(
                    source,
                    Djvu,
                    Ocr {
                        mode,
                        languages: &[],
                    },
                )
                .unwrap_or_else(|error| panic!("{context}: {error}"))
                .collect::<Result<Vec<_>, _>>()
                .unwrap_or_else(|error| panic!("{context}: {error}"));
                assert_eq!(pages.len(), expected.len(), "{context}");
                for (index, (page, text)) in pages.iter().zip(expected).enumerate() {
                    assert_eq!(page.page.unwrap().get(), index + 1, "{context}");
                    let text = if mode == OcrMode::Force { "" } else { *text };
                    assert_eq!(page.markdown, text, "{context}, page {}", index + 1);
                    let visible_color = name == "legacy-color.djvu";
                    let warning = text.is_empty() && (mode == OcrMode::Off || visible_color);
                    assert_eq!(page.warnings.len(), usize::from(warning), "{context}");
                    if warning {
                        let code = if mode == OcrMode::Off {
                            "missing_text_layer"
                        } else {
                            "ocr_empty"
                        };
                        assert_eq!(page.warnings[0].code, code, "{context}");
                        assert_eq!(page.warnings[0].page, page.page, "{context}");
                    }
                    assert_eq!(
                        page.backends.contains(&"djvulibre"),
                        mode == OcrMode::Force || (text.is_empty() && mode == OcrMode::Auto),
                        "{context}"
                    );
                }
            }
        }
    }
}

#[test]
fn missing_indirect_component_reports_its_name_before_output() {
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/djvu/indirect");
    let temp = tempfile::tempdir().unwrap();
    for name in ["index.djvu", "first.djvu", "blank.djvu"] {
        fs::copy(files.join(name), temp.path().join(name)).unwrap();
    }
    let index = temp.path().join("index.djvu");
    let mut output = Vec::new();
    let error = convert_to(&index, Djvu, OFF, &mut output).unwrap_err();
    assert!(output.is_empty());
    assert!(error.to_string().contains("last.djvu"));
    let ConversionError::Read(io) = error else {
        panic!("expected a read error")
    };
    assert_eq!(io.kind(), io::ErrorKind::NotFound);
    assert!(io.source().unwrap().downcast_ref::<io::Error>().is_some());
    assert!(iter_markdown(index, Djvu, OFF).is_err());
}

#[cfg(unix)]
#[test]
fn indirect_components_must_be_regular_files_in_the_index_directory() {
    use std::os::unix::fs::symlink;
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("book");
    fs::create_dir(&dir).unwrap();
    let page = temp.path().join("page.djvu");
    fs::write(&page, include_bytes!("fixtures/djvu/indirect/first.djvu")).unwrap();
    let index = dir.join("index.djvu");
    for name in ["../page.djvu", "link.djvu", "folder"] {
        fs::write(&index, djvu_rs::djvm::create_indirect(&[name]).unwrap()).unwrap();
        match name {
            "link.djvu" => symlink(&page, dir.join(name)).unwrap(),
            "folder" => fs::create_dir(dir.join(name)).unwrap(),
            _ => (),
        }
        assert!(
            convert(&index, Djvu, OFF)
                .unwrap_err()
                .to_string()
                .contains(name)
        );
    }
}

#[test]
fn reports_unsupported_directory_versions_before_resolving_pages() {
    let legacy = include_bytes!("fixtures/djvu/book-v0.djvu");
    let mut indirect = include_bytes!("fixtures/djvu/indirect/index.djvu").to_vec();
    let dirm = indirect.windows(4).position(|id| id == b"DIRM").unwrap();
    indirect[dirm + 8] = 2;
    for (input, version) in [(legacy.as_slice(), 0), (indirect.as_slice(), 2)] {
        let mut output = Vec::new();
        let error = convert_to(input, Djvu, OFF, &mut output).unwrap_err();
        assert!(matches!(error, ConversionError::UnsupportedVersion {
            component: "DjVu DIRM", found, supported: 1
        } if found == version));
        assert!(output.is_empty());
    }
}

#[test]
fn rejects_an_invalid_component_offset_before_output() {
    let mut input = BOOK.to_vec();
    let dirm = input.windows(4).position(|tag| tag == b"DIRM").unwrap();
    input[dirm + 11..dirm + 15].copy_from_slice(&0u32.to_be_bytes());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("invalid.djvu");
    fs::write(&path, &input).unwrap();
    for source in [Source::Bytes(&input), path.into()] {
        let mut output = Vec::new();
        let error = convert_to(source, Djvu, OFF, &mut output).unwrap_err();
        assert!(matches!(error, ConversionError::InvalidDocument(_)));
        assert!(output.is_empty());
    }
}

#[test]
fn iterator_can_resume_after_a_page_error_while_writer_stops_at_it() {
    let mut bytes = BOOK.to_vec();
    // Give the last page a plain text chunk whose declared string is longer than its payload.
    let tag = bytes
        .windows(4)
        .rposition(|chunk| chunk == b"TXTz")
        .unwrap();
    bytes[tag..tag + 4].copy_from_slice(b"TXTa");
    bytes[tag + 8..tag + 11].copy_from_slice(&[0, 1, 0]);
    let bytes = djvu_rs::djvm::merge(&[&bytes, LAST_PAGE]).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken-page.djvu");
    fs::write(&path, &bytes).unwrap();
    for source in [Source::Bytes(&bytes), path.into()] {
        let mut pages = iter_markdown(source, Djvu, OFF).unwrap();
        assert_eq!(pages.next().unwrap().unwrap().markdown, FIRST);
        assert_eq!(pages.next().unwrap().unwrap().warnings.len(), 1);
        assert!(
            matches!(pages.next(), Some(Err(ConversionError::InvalidDocument(message))) if message.contains("page 3"))
        );
        let fourth = pages.next().unwrap().unwrap();
        assert_eq!(fourth.page.unwrap().get(), 4);
        assert_eq!(fourth.markdown, format!("\n\n{LAST}"));
        assert!(pages.next().is_none());
    }
    let mut output = Vec::new();
    let err = convert_to(bytes.as_slice(), Djvu, OFF, &mut output).unwrap_err();
    assert_eq!(output, FIRST.as_bytes());
    assert!(matches!(err, ConversionError::InvalidDocument(msg) if msg.contains("page 3")));
}
