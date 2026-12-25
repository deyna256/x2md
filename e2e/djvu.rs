//! DjVu end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn hyphenated_words() {
    assert_golden("djvu/hyphenated-words/input.djvu", FileFormat::Djvu);
}

#[test]
fn mixed_text_layers() {
    assert_golden("djvu/mixed-text-layers/input.djvu", FileFormat::Djvu);
}

#[test]
fn multilingual_report() {
    assert_golden("djvu/multilingual-report/input.djvu", FileFormat::Djvu);
}

#[test]
fn page_order() {
    assert_golden("djvu/page-order/input.djvu", FileFormat::Djvu);
}

#[test]
fn paragraph_boundaries() {
    assert_golden("djvu/paragraph-boundaries/input.djvu", FileFormat::Djvu);
}
