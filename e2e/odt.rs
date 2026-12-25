//! ODT end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn combined() {
    assert_golden("odt/combined/input.odt", FileFormat::Odt);
}

#[test]
fn contents() {
    assert_golden("odt/contents/input.odt", FileFormat::Odt);
}

#[test]
fn formula() {
    assert_golden("odt/formula/input.odt", FileFormat::Odt);
}

#[test]
fn merged_cells() {
    assert_golden("odt/merged-cells/input.odt", FileFormat::Odt);
}

#[test]
fn nested_lists() {
    assert_golden("odt/nested-lists/input.odt", FileFormat::Odt);
}

#[test]
fn styles() {
    assert_golden("odt/styles/input.odt", FileFormat::Odt);
}
