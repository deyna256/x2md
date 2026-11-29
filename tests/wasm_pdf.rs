#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]

use std::io::Read;
use wasm_bindgen_test::wasm_bindgen_test;
use x2md::{ConversionError, FileFormat, Ocr, OcrMode, Source, convert};

#[wasm_bindgen_test]
fn extracts_embedded_text_without_a_filesystem() {
    let pdf = include_bytes!("fixtures/pdf/illustrated-table.pdf");
    let mut reader = pdf[..10].chain(&pdf[10..]);
    for source in [Source::Bytes(pdf), Source::Reader(&mut reader)] {
        let document = convert(source, FileFormat::Pdf, Ocr::default()).unwrap();
        assert!(document.markdown.contains("# Quarterly report"));
        assert!(document.markdown.contains("Kazan 730"));
        assert_eq!(document.report.backends, ["pdf_oxide"]);
    }
}

#[wasm_bindgen_test]
fn reports_unavailable_ocr_without_touching_the_filesystem() {
    let scan = include_bytes!("fixtures/pdf/scan-with-number.pdf").as_slice();
    let result = convert(scan, FileFormat::Pdf, Ocr::default());
    assert!(matches!(
        result,
        Err(ConversionError::BackendUnavailable(_))
    ));
    let off = Ocr {
        mode: OcrMode::Off,
        ..Ocr::default()
    };
    assert_eq!(convert(scan, FileFormat::Pdf, off).unwrap().markdown, "7");
    let force = Ocr {
        mode: OcrMode::Force,
        ..Ocr::default()
    };
    let result = convert("unused.pdf", FileFormat::Pdf, force);
    assert!(matches!(
        result,
        Err(ConversionError::BackendUnavailable(_))
    ));
}
