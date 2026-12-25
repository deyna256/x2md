//! DOCX end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn footnotes() {
    assert_golden("docx/footnotes/input.docx", FileFormat::Docx);
}

#[test]
fn formulas() {
    assert_golden("docx/formulas/input.docx", FileFormat::Docx);
}

#[test]
fn merged_cells() {
    assert_golden("docx/merged-cells/input.docx", FileFormat::Docx);
}

#[test]
fn multilingual_report() {
    assert_golden("docx/multilingual-report/input.docx", FileFormat::Docx);
}

#[test]
fn nested_lists() {
    assert_golden("docx/nested-lists/input.docx", FileFormat::Docx);
}
