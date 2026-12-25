//! PPTX end-to-end cases.

use crate::support::assert_golden;
use x2md::{FileFormat, Ocr, iter_markdown};

#[test]
fn multilingual_slides() {
    assert_golden("pptx/multilingual-slides/input.pptx", FileFormat::Pptx);
}

#[test]
fn slide_order() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/e2e/fixtures/pptx/slide-order/input.pptx"
    );
    let slides = iter_markdown(path, FileFormat::Pptx, Ocr::default())
        .expect("open presentation")
        .collect::<Result<Vec<_>, _>>()
        .expect("read slides");

    // The full Markdown cannot distinguish an empty slide from a skipped one.
    assert_eq!(slides.len(), 4);
    for (index, slide) in slides.iter().enumerate() {
        assert_eq!(slide.page.map(|page| page.get()), Some(index + 1));
    }
    assert!(slides[1].markdown.contains("BACKUP-17"));
    assert!(slides[2].markdown.trim().is_empty());
    assert!(slides[3].markdown.contains("Перед открытием канала"));
    assert_golden(path, FileFormat::Pptx);
}

#[test]
fn object_order() {
    assert_golden("pptx/object-order/input.pptx", FileFormat::Pptx);
}

#[test]
fn tables() {
    assert_golden("pptx/tables/input.pptx", FileFormat::Pptx);
}

#[test]
fn links_and_images() {
    assert_golden("pptx/links-and-images/input.pptx", FileFormat::Pptx);
}

#[test]
fn xy_chart() {
    assert_golden("pptx/xy-chart/input.pptx", FileFormat::Pptx);
}

#[test]
fn chart_categories() {
    assert_golden("pptx/chart-categories/input.pptx", FileFormat::Pptx);
}
