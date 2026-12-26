//! Render large JPEG 2000 scans at OCR resolution. PDFium can skip wavelet
//! levels during decoding, before allocating a full-resolution RGB image.
use super::tools::{Crop, RASTER_EDGE};
use crate::ConversionError;
use pdf_oxide::PdfFilter;
use pdfium_render::prelude::{
    PdfBitmap, PdfBitmapFormat, PdfPage, PdfRenderConfig, Pdfium, PdfiumError,
};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
    sync::LazyLock,
};

pub(super) fn pdfium() -> Option<&'static Pdfium> {
    static LIBRARY: LazyLock<Option<Pdfium>> =
        LazyLock::new(|| match Pdfium::bind_to_system_library() {
            Ok(bindings) => Some(Pdfium::new(bindings)),
            Err(PdfiumError::PdfiumLibraryBindingsAlreadyInitialized) => Some(Pdfium::default()),
            Err(_) => None,
        });
    LIBRARY.as_ref()
}

pub(super) fn render_if_needed(
    images: &[pdf_oxide::PdfImageHandle<'_>],
    path: &Path,
    index: usize,
    crop: Option<Crop>,
    output: &mut File,
) -> Result<bool, ConversionError> {
    let Some(library) = pdfium() else {
        return Ok(false);
    };
    let needs_reduction = images.iter().any(|image| {
        u64::from(image.width) * u64::from(image.height) > u64::from(2 * RASTER_EDGE).pow(2)
            && image.filter_chain.contains(&PdfFilter::JPXDecode)
    });
    if !needs_reduction {
        return Ok(false);
    }
    // Poppler remains usable for documents that PDFium cannot open.
    let Some(page_index) = i32::try_from(index).ok() else {
        return Ok(false);
    };
    let Ok(doc) = library.load_pdf_from_file(&path, None) else {
        return Ok(false);
    };
    let Ok(page) = doc.pages().get(page_index) else {
        return Ok(false);
    };
    // pdftoppm uses the MediaBox. PDFium renders the visible (cropped) page.
    if let Ok(crop) = page.boundaries().crop()
        && !page
            .boundaries()
            .media()
            .is_ok_and(|media| media.bounds == crop.bounds)
    {
        return Ok(false);
    }
    encode(&page, crop, output).map_err(|e| {
        ConversionError::BackendFailed(format!("PDFium failed on PDF page {}: {e}", index + 1))
    })?;
    Ok(true)
}

fn encode(
    page: &PdfPage<'_>,
    crop: Option<Crop>,
    output: &mut File,
) -> Result<(), Box<dyn std::error::Error>> {
    let (w, h) = (
        f64::from(page.width().value),
        f64::from(page.height().value),
    );
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return Err("invalid page dimensions".into());
    }
    let scale = f64::from(RASTER_EDGE) / w.max(h);
    let pixels = |points: f64| (points * scale).ceil().clamp(1.0, f64::from(RASTER_EDGE)) as u32;
    let (width, height) = (pixels(w), pixels(h));
    let row_bytes = width as usize * 3;
    let stride = row_bytes.next_multiple_of(4);
    let mut rgb = vec![0; stride * height as usize];
    {
        let mut bitmap =
            PdfBitmap::from_bytes(width as i32, height as i32, PdfBitmapFormat::BGR, &mut rgb)?;
        let config = PdfRenderConfig::new()
            .set_fixed_size_to_bitmap(&bitmap)
            .set_reverse_byte_order(true);
        page.render_into_bitmap_with_config(&mut bitmap, &config)?;
    }
    let crop = crop.unwrap_or(Crop {
        x: 0,
        y: 0,
        width,
        height,
    });
    if crop.x + crop.width > width || crop.y + crop.height > height {
        return Err("crop outside rendered page".into());
    }
    let mut encoder = png::Encoder::new(BufWriter::new(output), crop.width, crop.height);
    encoder.set_color(png::ColorType::Rgb);
    let ppm = (scale * 72.0 / 0.0254) as u32;
    encoder.set_pixel_dims(Some(png::PixelDimensions {
        xppu: ppm,
        yppu: ppm,
        unit: png::Unit::Meter,
    }));
    let mut png = encoder.write_header()?;
    let mut rows = png.stream_writer()?;
    let start = crop.x as usize * 3;
    for row in rgb
        .chunks_exact(stride)
        .skip(crop.y as usize)
        .take(crop.height as usize)
    {
        rows.write_all(&row[start..start + crop.width as usize * 3])?;
    }
    rows.finish()?;
    png.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Seek};

    #[test]
    #[ignore = "requires PDFium"]
    fn renders_large_jpx_with_the_physical_resolution_for_ocr() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pdf/large-jpx.pdf");
        let doc = pdfium()
            .expect("install PDFium")
            .load_pdf_from_file(&source, None)
            .unwrap();
        let page = doc.pages().get(0).unwrap();
        let mut file = tempfile::tempfile().unwrap();
        encode(&page, None, &mut file).unwrap();
        file.rewind().unwrap();
        let png = png::Decoder::new(BufReader::new(file)).read_info().unwrap();
        let info = png.info();
        assert_eq!((info.width, info.height), (2200, 2035));
        let density = info.pixel_dims.unwrap();
        assert_eq!(density.unit, png::Unit::Meter);
        // The fixture is 465 points wide (72 points per inch).
        assert_eq!(density.xppu, (2200.0 * 72.0 / 465.0 / 0.0254) as u32);
        assert_eq!(density.yppu, density.xppu);
    }
}
