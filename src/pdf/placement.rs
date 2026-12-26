//! Map disjoint scans to verified paragraph breaks before invoking OCR.
use super::{
    regions::visible_spans,
    tools::{Crop, RASTER_EDGE},
};
use crate::ConversionError;
use pdf_oxide::{PdfDocument, geometry::Rect, layout::TextSpan};

pub(super) fn plan(
    doc: &PdfDocument,
    index: usize,
    mut scans: Vec<Rect>,
    markdown: &str,
) -> Option<Vec<(usize, Crop)>> {
    if doc.get_page_rotation(index).ok()? != 0 {
        return None;
    }
    let (x0, y0, x1, y1) = doc.get_page_visible_box(index).ok()?;
    let spans = visible_spans(doc, index, Rect::from_points(x0, y0, x1, y1)).ok()?;
    let (x0, y0, x1, y1) = doc.get_page_media_box(index).ok()?;
    let media = Rect::from_points(x0, y0, x1, y1);
    // PDF y increases upwards. Both scans and insertion points must agree
    // on a single top-to-bottom reading order.
    scans.sort_by(|a, b| b.y.total_cmp(&a.y));
    let mut result = Vec::with_capacity(scans.len());
    let mut previous_y = media.bottom();
    let mut previous_offset = 0;
    for scan in scans {
        if scan.bottom() > previous_y || !media.contains_rect(&scan) {
            return None;
        }
        let offset = boundary(&spans, scan, markdown)?;
        if offset < previous_offset {
            return None;
        }
        result.push((offset, crop(media, scan)?));
        previous_y = scan.y;
        previous_offset = offset;
    }
    Some(result)
}

// Copy each native slice once, even when several scans share a boundary.
pub(super) fn merge(
    markdown: &str,
    plan: Vec<(usize, Crop)>,
    mut recognize: impl FnMut(Crop) -> Result<String, ConversionError>,
) -> Result<String, ConversionError> {
    let mut output = String::with_capacity(markdown.len());
    let mut cursor = 0;
    for (offset, crop) in plan {
        let text = recognize(crop)?;
        let text = text.trim_start();
        if text.is_empty() {
            continue;
        }
        output.push_str(&markdown[cursor..offset]);
        cursor = offset;
        if offset == markdown.len() {
            output.push_str("\n\n");
        }
        output.push_str(text);
        if offset < markdown.len() {
            output.push_str("\n\n");
        }
    }
    output.push_str(&markdown[cursor..]);
    Ok(output)
}

fn boundary(spans: &[TextSpan], scan: Rect, markdown: &str) -> Option<usize> {
    let mut above = None;
    let mut below = None;
    for s in spans {
        if s.bbox.y >= scan.bottom() {
            if above.is_none_or(|a: &TextSpan| s.bbox.y < a.bbox.y) {
                above = Some(s);
            }
        } else if s.bbox.bottom() <= scan.y {
            if below.is_none_or(|b: &TextSpan| s.bbox.bottom() > b.bbox.bottom()) {
                below = Some(s);
            }
        } else {
            return None;
        }
    }
    // A neighbouring line must identify a unique paragraph. Never rewrite
    // its inline Markdown, even when it contains links or emphasis.
    let anchor = |s: &TextSpan| {
        let y = s.bbox.center().y;
        let mut row = spans
            .iter()
            .filter(|other| other.bbox.y < y && y < other.bbox.bottom());
        if row.nth(1).is_some() {
            return None;
        }
        let mut hits = markdown.match_indices(s.text.trim());
        let (pos, _) = hits.next()?;
        hits.next().is_none().then_some(pos)
    };
    let start = match above {
        Some(s) => {
            let pos = anchor(s)?;
            markdown[pos..]
                .find("\n\n")
                .map_or(markdown.len(), |i| pos + i + 2)
        }
        None => 0,
    };
    let end = match below {
        Some(s) => {
            let pos = anchor(s)?;
            markdown[..pos].rfind("\n\n").map_or(0, |i| i + 2)
        }
        None => markdown.len(),
    };
    (start == end).then_some(start)
}

fn crop(page: Rect, scan: Rect) -> Option<Crop> {
    // pdftoppm scales the MediaBox and measures crop offsets from its top left.
    let scale = RASTER_EDGE as f32 / page.width.max(page.height);
    let x = ((scan.x - page.x) * scale).round() as u32;
    let y = ((page.bottom() - scan.bottom()) * scale).round() as u32;
    let right = ((scan.right() - page.x) * scale).round() as u32;
    let bottom = ((page.bottom() - scan.y) * scale).round() as u32;
    if right <= x || bottom <= y || right > RASTER_EDGE || bottom > RASTER_EDGE {
        return None;
    }
    Some(Crop {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}
