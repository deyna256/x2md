//! PDF end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn bidirectional_text() {
    assert_golden("pdf/bidirectional-text/input.pdf", FileFormat::Pdf);
}

#[test]
fn cjk_text() {
    assert_golden("pdf/cjk-text/input.pdf", FileFormat::Pdf);
}

#[test]
fn complex_tables() {
    assert_golden("pdf/complex-tables/input.pdf", FileFormat::Pdf);
}

#[test]
fn cyrillic_cid() {
    assert_golden("pdf/cyrillic-cid/input.pdf", FileFormat::Pdf);
}

#[test]
fn cyrillic_encoding() {
    assert_golden("pdf/cyrillic-encoding/input.pdf", FileFormat::Pdf);
}

#[test]
fn cyrillic_latin_collision() {
    assert_golden("pdf/cyrillic-latin-collision/input.pdf", FileFormat::Pdf);
}

#[test]
fn cyrillic_type3() {
    assert_golden("pdf/cyrillic-type3/input.pdf", FileFormat::Pdf);
}

#[test]
fn mixed_encoding() {
    assert_golden("pdf/mixed-encoding/input.pdf", FileFormat::Pdf);
}

#[test]
fn mixed_text_layers() {
    assert_golden("pdf/mixed-text-layers/input.pdf", FileFormat::Pdf);
}

#[test]
fn multicolumn_layout() {
    assert_golden("pdf/multicolumn-layout/input.pdf", FileFormat::Pdf);
}

#[test]
fn multilingual_report() {
    assert_golden("pdf/multilingual-report/input.pdf", FileFormat::Pdf);
}

#[test]
fn unicode_text() {
    assert_golden("pdf/unicode-text/input.pdf", FileFormat::Pdf);
}
