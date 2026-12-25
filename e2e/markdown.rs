//! Markdown end-to-end cases.

use crate::support::assert_golden;
use x2md::FileFormat;

#[test]
fn mixed_line_endings() {
    assert_golden("markdown/mixed-line-endings/input.md", FileFormat::Markdown);
}

#[test]
fn multilingual_readme() {
    assert_golden(
        "markdown/multilingual-readme/input.md",
        FileFormat::Markdown,
    );
}

#[test]
fn technical_document() {
    assert_golden("markdown/technical-document/input.md", FileFormat::Markdown);
}

#[test]
fn whitespace() {
    assert_golden("markdown/whitespace/input.md", FileFormat::Markdown);
}
