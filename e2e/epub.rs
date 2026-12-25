//! EPUB end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn empty_chapter() {
    assert_golden("epub/empty-chapter/input.epub", FileFormat::Epub);
}

#[test]
fn epub2_reading_order() {
    assert_golden("epub/epub2-reading-order/input.epub", FileFormat::Epub);
}

#[test]
fn epub3_multilingual() {
    assert_golden("epub/epub3-multilingual/input.epub", FileFormat::Epub);
}

#[test]
fn nested_paths() {
    assert_golden("epub/nested-paths/input.epub", FileFormat::Epub);
}

#[test]
fn nonlinear_chapter() {
    assert_golden("epub/nonlinear-chapter/input.epub", FileFormat::Epub);
}
