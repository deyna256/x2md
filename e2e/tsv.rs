//! TSV end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn markdown_escaping() {
    assert_golden("tsv/markdown-escaping/input.tsv", FileFormat::Tsv);
}

#[test]
fn multiline_fields() {
    assert_golden("tsv/multiline-fields/input.tsv", FileFormat::Tsv);
}

#[test]
fn multilingual_table() {
    assert_golden("tsv/multilingual-table/input.tsv", FileFormat::Tsv);
}

#[test]
fn quoted_tabs() {
    assert_golden("tsv/quoted-tabs/input.tsv", FileFormat::Tsv);
}
