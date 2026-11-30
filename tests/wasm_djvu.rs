#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]

use wasm_bindgen_test::wasm_bindgen_test;
use x2md::{ConversionError, FileFormat::Djvu, Ocr, OcrMode, Source, convert};

#[wasm_bindgen_test]
fn embedded_text_needs_no_filesystem_or_ocr_tools() {
    let bytes = include_bytes!("fixtures/djvu/indirect/last.djvu");
    let mut reader = bytes.as_slice();
    for source in [Source::Bytes(bytes), Source::Reader(&mut reader)] {
        let document = convert(source, Djvu, Ocr::default()).unwrap();
        assert_eq!(document.markdown, "Последняя страница.");
        assert_eq!(document.report.backends, ["djvu-rs"]);
    }
}

#[wasm_bindgen_test]
fn off_keeps_scan_warnings_and_ocr_reports_the_native_dependency() {
    let scan = include_bytes!("fixtures/djvu/scan-first.djvu");
    let off = Ocr {
        mode: OcrMode::Off,
        languages: &[],
    };
    let document = convert(scan.as_slice(), Djvu, off).unwrap();
    assert!(document.markdown.is_empty());
    assert_eq!(document.report.warnings[0].code, "missing_text_layer");
    assert!(matches!(
        convert(scan.as_slice(), Djvu, Ocr::default()),
        Err(ConversionError::BackendUnavailable(_))
    ));
    let force = Ocr {
        mode: OcrMode::Force,
        languages: &[],
    };
    assert!(matches!(
        convert("unused.djvu", Djvu, force),
        Err(ConversionError::BackendUnavailable(_))
    ));
}
