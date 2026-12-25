//! CSV end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn markdown_escaping() {
    assert_golden("csv/markdown-escaping/input.csv", FileFormat::Csv);
}

#[test]
fn multilingual_table() {
    assert_golden("csv/multilingual-table/input.csv", FileFormat::Csv);
}

#[test]
fn multiline_fields() {
    assert_golden("csv/multiline-fields/input.csv", FileFormat::Csv);
}

#[test]
fn quoted_fields() {
    assert_golden("csv/quoted-fields/input.csv", FileFormat::Csv);
}

#[test]
fn whitespace_and_bom() {
    assert_golden("csv/whitespace-and-bom/input.csv", FileFormat::Csv);
}
