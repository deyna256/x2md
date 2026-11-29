use std::path::PathBuf;
use x2md::{FileFormat, Ocr};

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
