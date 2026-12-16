//! ODT end-to-end cases.

use x2md::{FileFormat, Ocr, OcrMode, convert};

include!(concat!(env!("OUT_DIR"), "/odt.rs"));

mod checks {
    use super::*;

    #[test]
    fn links_symbols_warning() {
        let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("e2e/fixtures/odt/links-symbols/input.odt");
        let document = convert(
            input,
            FileFormat::Odt,
            Ocr {
                mode: OcrMode::Off,
                ..Ocr::default()
            },
        )
        .expect("the link scenario should convert");
        assert!(
            document
                .report
                .warnings
                .iter()
                .any(|warning| warning.code == "odt_skipped_link"),
            "the unsupported FTP destination should produce a warning"
        );
    }
}
