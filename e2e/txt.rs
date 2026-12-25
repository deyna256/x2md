//! TXT end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn combining_characters() {
    assert_golden("txt/combining-characters/input.txt", FileFormat::Txt);
}

#[test]
fn mixed_direction_text() {
    assert_golden("txt/mixed-direction-text/input.txt", FileFormat::Txt);
}

#[test]
fn multilingual_report() {
    assert_golden("txt/multilingual-report/input.txt", FileFormat::Txt);
}

#[test]
fn technical_notes() {
    assert_golden("txt/technical-notes/input.txt", FileFormat::Txt);
}

#[test]
fn unicode_symbols() {
    assert_golden("txt/unicode-symbols/input.txt", FileFormat::Txt);
}
