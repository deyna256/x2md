//! HTML end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn code() {
    assert_golden("html/code/input.html", FileFormat::Html);
}

#[test]
fn headings() {
    assert_golden("html/headings/input.html", FileFormat::Html);
}

#[test]
fn links() {
    assert_golden("html/links/input.html", FileFormat::Html);
}

#[test]
fn lists() {
    assert_golden("html/lists/input.html", FileFormat::Html);
}

#[test]
fn multilingual_article() {
    assert_golden("html/multilingual-article/input.html", FileFormat::Html);
}

#[test]
fn script_and_style() {
    assert_golden("html/script-and-style/input.html", FileFormat::Html);
}

#[test]
fn tables() {
    assert_golden("html/tables/input.html", FileFormat::Html);
}
