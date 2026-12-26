use super::thumbnail;
use pdf_oxide::{
    PdfDocument, PdfImageHandle,
    extractors::auto::{PageKind, text_quality_gate},
    geometry::Rect,
    layout::TextSpan,
};

const MIN_REGION_FRACTION: f32 = 0.05;
const MIN_PREVIEW_FRACTION: f32 = 0.005;

#[derive(Debug, PartialEq)]
pub(super) enum TextLayer {
    Usable,
    Regions(Vec<Rect>),
    NeedsOcr,
    SuspectEncoding,
}

impl TextLayer {
    fn from_regions(regions: Vec<Rect>) -> Self {
        if regions.is_empty() {
            Self::Usable
        } else {
            Self::Regions(regions)
        }
    }
}

// The registry classifier decodes raster pixels. For illustrated pages use the
// placed image bounds and the text layer, including any existing OCR sidecar.
pub(super) fn classify(
    doc: &PdfDocument,
    index: usize,
    images: &[PdfImageHandle<'_>],
) -> pdf_oxide::error::Result<TextLayer> {
    if images.is_empty() {
        let class = doc.classify_page(index)?;
        return Ok(if class.kind != PageKind::Scanned {
            TextLayer::Usable
        } else if class.signals.text_glyph_count > 0 {
            TextLayer::SuspectEncoding
        } else {
            TextLayer::NeedsOcr
        });
    }
    let (x0, y0, x1, y1) = doc.get_page_visible_box(index)?;
    let bounds = Rect::from_points(x0, y0, x1, y1);
    let spans = visible_spans(doc, index, bounds)?;
    if spans.is_empty() {
        return Ok(TextLayer::NeedsOcr);
    }

    let mut regions = scan_regions(bounds, images.iter().map(|image| image.bbox));
    let text = spans
        .iter()
        .map(|s| s.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    if text_quality_gate(&text).is_some() {
        return Ok(if regions.is_empty() {
            TextLayer::SuspectEncoding
        } else {
            TextLayer::NeedsOcr
        });
    }

    // Keep a standalone page number or a short label on a scan (e.g. Page 7)
    // in the full-page OCR path. Preserve headings outside the scan.
    let margin = bounds.height * 0.1;
    let body = Rect::new(
        bounds.x,
        bounds.y + margin,
        bounds.width,
        bounds.height - 2. * margin,
    );
    if !regions.is_empty()
        && spans.iter().all(|s| !body.intersects(&s.bbox))
        && is_page_number(&text, &spans, &regions)
    {
        return Ok(TextLayer::NeedsOcr);
    }

    if let [image] = images
        && bounds.contains_rect(&image.bbox)
        && image.bbox.area() >= bounds.area() * MIN_PREVIEW_FRACTION
        && let Some(thumb) = thumbnail::read(doc, index, image)
        && let Some(route) = classify_preview(&thumb, image.bbox, body, &spans)
    {
        return Ok(route);
    }

    regions.retain_mut(|rect| {
        let (mut low, mut high) = (rect.y, rect.bottom());
        for span in &spans {
            let line = span.bbox;
            if !rect.contains_point(&line.center()) {
                continue;
            }
            // A layer over the body, including invisible OCR, takes precedence.
            if body.intersects(&line) {
                return false;
            }
            if line.y >= body.bottom() {
                high = high.min(line.y);
            } else {
                low = low.max(line.bottom());
            }
        }
        rect.y = low;
        rect.height = high - low;
        rect.area() >= bounds.area() * MIN_REGION_FRACTION
    });
    Ok(TextLayer::from_regions(regions))
}

fn is_page_number(text: &str, spans: &[TextSpan], regions: &[Rect]) -> bool {
    let mut words = text.split_whitespace();
    let numeric = |word: &str| word.chars().all(char::is_numeric);
    match (words.next(), words.next(), words.next()) {
        (Some(number), None, _) => numeric(number),
        (Some(a), Some(b), None) => {
            (numeric(a) || numeric(b))
                && regions
                    .iter()
                    .any(|r| spans.iter().all(|s| r.contains_point(&s.bbox.center())))
        }
        _ => false,
    }
}

// If only the margins overlap the scan, let the geometry pass trim them.
fn classify_preview(
    thumb: &thumbnail::Thumbnail,
    rect: Rect,
    body: Rect,
    spans: &[TextSpan],
) -> Option<TextLayer> {
    let Some(mut lines) = text_lines(thumb, rect) else {
        return Some(TextLayer::Usable);
    };
    let overlaps = |s: &TextSpan| rect.contains_point(&s.bbox.center());
    if !spans.iter().any(overlaps) {
        return Some(TextLayer::Regions(vec![rect]));
    }
    if !spans
        .iter()
        .any(|s| overlaps(s) && body.intersects(&s.bbox))
    {
        return None;
    }
    lines.retain(|line| {
        !spans.iter().any(|s| {
            overlaps(s) && (s.bbox.center().y - line.center().y).abs() <= s.bbox.height * 0.8
        })
    });
    Some(TextLayer::from_regions(lines))
}

// A uniform image has no ink. Otherwise locate horizontal bands with
// repeated foreground/background transitions in consecutive rows.
fn text_lines(thumb: &thumbnail::Thumbnail, rect: Rect) -> Option<Vec<Rect>> {
    let pixels = &thumb.pixels;
    let min = *pixels.iter().min()?;
    let max = *pixels.iter().max()?;
    if max - min <= 1 {
        return None;
    }
    let threshold = min + (max - min) / 2;
    let height = pixels.len() / thumb.width;
    let dy = rect.height / height as f32;
    let mut lines: Vec<Rect> = Vec::new();
    let mut start = None;
    // Two transitions suffice for a single stroke. Long uninterrupted bands
    // (e.g. the vertical rules of a grid) are unlikely to be text lines.
    for (y, row) in pixels
        .chunks_exact(thumb.width)
        .chain(std::iter::once(&[][..]))
        .enumerate()
    {
        if row
            .windows(2)
            .filter(|p| (p[0] <= threshold) != (p[1] <= threshold))
            .nth(1)
            .is_some()
        {
            start.get_or_insert(y);
        } else if let Some(first) = start.take()
            && y - first >= 2
            && (y - first) * 5 < height * 2
        {
            // Leave up to four PDF points around the ink. Split a narrow
            // gap equally so a crop never repeats text from its neighbour.
            const PAD: f32 = 4.;
            let low = rect.bottom() - y as f32 * dy - PAD;
            let mut high = rect.bottom() - first as f32 * dy + PAD;
            if let Some(previous) = lines.last_mut()
                && high > previous.y
            {
                high = high.midpoint(previous.y);
                previous.height = previous.bottom() - high;
                previous.y = high;
            }
            lines.push(Rect::new(rect.x, low, rect.width, high - low));
        }
    }
    // Clip only after splitting the gaps, even on very small scans.
    for line in &mut lines {
        *line = rect.intersection(line)?;
    }
    (!lines.is_empty()).then_some(lines)
}

pub(super) fn visible_spans(
    doc: &PdfDocument,
    index: usize,
    bounds: Rect,
) -> pdf_oxide::error::Result<Vec<TextSpan>> {
    let mut spans = doc.extract_spans(index)?;
    // Image placements stay in PDF coordinates. pdf_oxide rotates only some
    // spans into display coordinates, relative to the uncropped media box.
    if spans.iter().any(|s| s.page_rotation_applied != 0) {
        let (left, low, right, high) = doc.get_page_media_box(index)?;
        for span in &mut spans {
            let r = span.bbox;
            span.bbox = match span.page_rotation_applied {
                90 => Rect::new(
                    right - (r.bottom() - low),
                    low + (r.x - left),
                    r.height,
                    r.width,
                ),
                180 => Rect::new(
                    right - (r.right() - left),
                    high - (r.bottom() - low),
                    r.width,
                    r.height,
                ),
                270 => Rect::new(
                    left + (r.y - low),
                    high - (r.right() - left),
                    r.height,
                    r.width,
                ),
                _ => r,
            };
        }
    }
    spans.retain(|s| !s.text.trim().is_empty() && bounds.intersects(&s.bbox));
    Ok(spans)
}

fn scan_regions(page: Rect, images: impl Iterator<Item = Rect>) -> Vec<Rect> {
    let mut regions: Vec<Rect> = Vec::new();
    for mut rect in images.filter_map(|r| page.intersection(&r)) {
        // A tile can bridge two earlier placements. Recheck after each union.
        while let Some(i) = regions.iter().position(|other| {
            rect.intersects(other)
                || rect.union(other).area() <= (rect.area() + other.area()) * (1. + f32::EPSILON)
        }) {
            rect = rect.union(&regions.swap_remove(i));
        }
        regions.push(rect);
    }
    // Apply the size threshold after joining tiles, never to the sum of logos.
    regions.retain(|r| r.area() >= page.area() * MIN_REGION_FRACTION);
    regions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::tools;
    use std::path::Path;

    fn fixture() -> &'static Path {
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/pdf/regions.pdf"
        ))
    }

    fn route(doc: &PdfDocument, index: usize) -> TextLayer {
        classify(doc, index, &doc.page_image_handles(index).unwrap()).unwrap()
    }

    #[test]
    fn padding_cannot_include_ink_from_the_next_line() {
        let thumb = thumbnail::Thumbnail {
            width: 3,
            pixels: (0..20)
                .flat_map(|y| match y {
                    5..=7 | 10..=12 => [255, 0, 255],
                    _ => [255; 3],
                })
                .collect(),
        };
        let lines = text_lines(&thumb, Rect::new(0., 0., 3., 20.)).unwrap();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].y >= 10.);
        assert!(lines[1].bottom() <= 12.);
        assert!(!lines[0].intersects(&lines[1]));
    }

    #[test]
    fn thumbnails_detect_missing_lines_and_small_scans() {
        let doc = PdfDocument::from_bytes(
            include_bytes!("../../tests/fixtures/pdf/thumbnails.pdf").to_vec(),
        )
        .unwrap();
        for i in [0, 1] {
            let TextLayer::Regions(regions) = route(&doc, i) else {
                panic!("missing scan on page {i}")
            };
            let [line] = regions.as_slice() else {
                panic!("{regions:?}")
            };
            assert!(line.y > 570. && line.y <= 610.);
            assert!(line.bottom() >= 619. && line.bottom() < 650.);
        }
        assert_eq!(route(&doc, 2), TextLayer::Usable);
        // Progressive JPEG and a PNG predictor require the geometry fallback.
        for i in [3, 5] {
            let images = doc.page_image_handles(i).unwrap();
            assert!(thumbnail::read(&doc, i, &images[0]).is_none());
        }
        assert_eq!(route(&doc, 6), TextLayer::Usable); // Empty table grid.
        assert!(matches!(route(&doc, 7), TextLayer::Regions(_))); // Single digit.
        assert_eq!(
            route(&doc, 4),
            TextLayer::Regions(vec![Rect::new(50., 500., 60., 80.)])
        );
    }

    #[test]
    fn receipt_needs_ocr_only_where_the_scan_has_no_text_layer() {
        let doc = PdfDocument::from_bytes(
            include_bytes!("../../tests/fixtures/pdf/receipt.pdf").to_vec(),
        )
        .unwrap();
        assert_eq!(route(&doc, 0), TextLayer::Usable);
        assert_eq!(
            route(&doc, 1),
            TextLayer::Regions(vec![Rect::new(30., 90., 340., 60.)])
        );
    }

    #[test]
    fn a_long_heading_does_not_hide_a_small_scan_at_any_rotation() {
        let doc = PdfDocument::open(fixture()).unwrap();
        for i in 0..4 {
            assert_eq!(
                route(&doc, i),
                TextLayer::Regions(vec![Rect::new(10., 560., 250., 140.)])
            );
        }
        assert_eq!(route(&doc, 4), TextLayer::Usable); // Rotated invisible layer.
        assert_eq!(route(&doc, 5), TextLayer::Usable); // Logo.
    }

    #[test]
    fn a_header_and_footer_leave_the_scanned_body_uncovered() {
        let doc = PdfDocument::open(fixture()).unwrap();
        assert_eq!(
            route(&doc, 7),
            TextLayer::Regions(vec![Rect::new(0., 24., 600., 751.)])
        );
    }

    #[test]
    fn native_annotations_count_as_text_over_a_scan() {
        let doc = PdfDocument::from_bytes(
            include_bytes!("../../tests/fixtures/pdf/large-jpx.pdf").to_vec(),
        )
        .unwrap();
        assert_eq!(route(&doc, 2), TextLayer::Usable);
    }

    #[test]
    fn an_empty_raster_is_discarded_before_ocr() {
        let doc = PdfDocument::open(fixture()).unwrap();
        let images = doc.page_image_handles(6).unwrap();
        assert!(
            tools::visible_image(&images, fixture(), 7, None)
                .unwrap()
                .1
                .is_none()
        );
    }

    #[test]
    fn joins_clipped_tiles_and_overlaps_once_but_keeps_columns_apart() {
        let page = Rect::new(0., 0., 600., 800.);
        let column = Rect::new(320., 100., 250., 450.);
        let tiles = [
            Rect::new(-10., 100., 260., 80.),
            Rect::new(0., 250., 250., 80.),
            Rect::new(0., 180., 250., 80.),
            column,
            column,
        ];
        assert_eq!(
            scan_regions(page, tiles.into_iter()),
            [Rect::new(0., 100., 250., 230.), column]
        );
    }
}
