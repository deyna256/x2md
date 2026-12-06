use std::{num::NonZeroUsize, path::PathBuf};
use x2md::{FileFormat, Language, Ocr, OcrMode, OcrPool, convert_to};

#[test]
fn batch_leaves_later_inputs_unrequested_after_an_error() {
    let mut requested = 0;
    let jobs = std::iter::repeat_with(|| {
        requested += 1;
        (PathBuf::from("missing.pdf"), FileFormat::Pdf)
    });
    {
        let mut batch = x2md::convert_many(jobs, Ocr::default());
        assert!(batch.next().unwrap().is_err());
        assert!(batch.next().is_none());
    }
    assert_eq!(requested, 1);
}

#[test]
fn pooled_pdf_and_djvu_match_serial_markdown_and_reports() {
    let pool = OcrPool::new(NonZeroUsize::new(2).unwrap()).unwrap();
    for (input, format, languages) in [
        (
            include_bytes!("fixtures/pdf/mixed.pdf").as_slice(),
            FileFormat::Pdf,
            &[Language::English][..],
        ),
        (
            include_bytes!("fixtures/djvu/ocr-mixed.djvu").as_slice(),
            FileFormat::Djvu,
            &[Language::Russian][..],
        ),
    ] {
        for mode in [OcrMode::Auto, OcrMode::Off, OcrMode::Force] {
            let ocr = Ocr { mode, languages };
            let mut serial = Vec::new();
            let mut pooled = Vec::new();
            let expected = convert_to(input, format, ocr, &mut serial).unwrap();
            let actual = pool.convert_to(input, format, ocr, &mut pooled).unwrap();
            assert_eq!(pooled, serial, "{format:?} {mode:?}");
            assert_eq!(actual.backends, expected.backends);
            assert_eq!(actual.warnings, expected.warnings);
        }
    }
}
