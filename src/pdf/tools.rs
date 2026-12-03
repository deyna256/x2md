#[cfg(not(target_arch = "wasm32"))]
use crate::ocr::{OcrImage, checked, run};
use crate::{ConversionError, ocr::page_text};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    fs::File,
    io::{BufRead, BufReader, Seek},
};
use std::{path::Path, process::Command};

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn document_info(path: &Path) -> Result<(usize, bool), ConversionError> {
    let output = run(Command::new("pdfinfo").arg(path))?;
    if !output.status.success() {
        use std::io::Read;

        // pdfinfo uses exit code 1 for both unreadable inputs and malformed PDFs.
        if output.status.code() == Some(1) {
            File::open(path)
                .and_then(|mut file| file.read(&mut [0]))
                .map_err(ConversionError::Read)?;
        }
        return Err(ConversionError::InvalidDocument(
            "Poppler could not open the PDF.".into(),
        ));
    }
    let info = String::from_utf8_lossy(&output.stdout);
    let pages = info
        .lines()
        .rev()
        .find_map(|s| s.strip_prefix("Pages:")?.trim().parse().ok())
        .ok_or_else(|| {
            ConversionError::BackendFailed("pdfinfo did not return a page count.".into())
        })?;
    let tagged = info.lines().any(|line| {
        line.strip_prefix("Tagged:")
            .is_some_and(|value| value.trim() == "yes")
    });
    Ok((pages, tagged))
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn split_pages(
    path: &Path,
    first: usize,
    last: usize,
    directory: &Path,
) -> Result<(), ConversionError> {
    checked(
        Command::new("qpdf")
            .current_dir(directory)
            .args(["--warning-exit-0", "--empty", "--pages"])
            .arg(path)
            .arg(format!("{first}-{last}"))
            .args(["--", "--split-pages", "page-%d.pdf"]),
        "PDF",
        first,
    )?;
    Ok(())
}

pub(super) fn poppler_text(path: &Path, number: usize) -> Result<String, ConversionError> {
    let page = number.to_string();
    page_text(
        Command::new("pdftotext")
            .args(["-enc", "UTF-8", "-f", &page, "-l", &page, "-nopgbrk"])
            .arg(path)
            .arg("-"),
        "PDF",
        number,
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) const RASTER_EDGE: u32 = 2200;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn visible_image(
    path: &Path,
    number: usize,
    needs_reduction: bool,
    prefer_tiff: impl FnOnce() -> bool,
) -> Result<(&'static str, Option<OcrImage>), ConversionError> {
    let mut image = tempfile::tempfile().map_err(super::scratch_error)?;
    let used_pdfium =
        needs_reduction && super::raster::render_if_available(path, number - 1, &mut image)?;
    let (renderer, used_tiff) = if used_pdfium {
        ("pdfium", false)
    } else {
        (
            "poppler",
            render_poppler(path, number, &mut image, prefer_tiff())?,
        )
    };
    image.rewind().map_err(super::scratch_error)?;
    let blank = if used_tiff {
        tiff_is_blank(BufReader::new(&mut image))
    } else {
        png_is_blank(&mut image).map_err(Into::into)
    };
    if blank.map_err(|e| {
        ConversionError::BackendFailed(format!(
            "Invalid {renderer} image on PDF page {number}: {e}"
        ))
    })? {
        return Ok((renderer, None));
    }
    image.rewind().map_err(super::scratch_error)?;
    Ok((
        renderer,
        Some(OcrImage {
            file: image,
            dpi: None,
        }),
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn render_poppler(
    path: &Path,
    number: usize,
    image: &mut File,
    prefer_tiff: bool,
) -> Result<bool, ConversionError> {
    let page = number.to_string();
    let command = |flags: &[&str], image: &File| -> Result<Command, ConversionError> {
        let mut command = Command::new("pdftoppm");
        command
            .args(["-f", &page, "-l", &page, "-singlefile", "-scale-to"])
            .arg(RASTER_EDGE.to_string())
            .args(flags)
            .arg(path)
            .stdout(image.try_clone().map_err(super::scratch_error)?);
        Ok(command)
    };
    if prefer_tiff {
        // PackBits makes the OCR handoff cheaper while retaining RGB and DPI.
        let output = run(&mut command(
            &["-tiff", "-tiffcompression", "packbits"],
            image,
        )?)?;
        if output.status.success() {
            return Ok(true);
        }
        // Poppler builds without libtiff can still render through libpng.
        image.set_len(0).map_err(super::scratch_error)?;
        image.rewind().map_err(super::scratch_error)?;
    }
    checked(&mut command(&["-png"], image)?, "PDF", number)?;
    Ok(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn tiff_is_blank(image: impl BufRead + Seek) -> Result<bool, Box<dyn std::error::Error>> {
    use tiff::{
        ColorType,
        decoder::{Decoder, DecodingResult},
    };

    let mut decoder = Decoder::new(image)?;
    let (width, height) = decoder.dimensions()?;
    // Poppler can round the scaled media box up by one pixel.
    let max_edge = RASTER_EDGE + 1;
    if !(1..=max_edge).contains(&width)
        || !(1..=max_edge).contains(&height)
        || decoder.colortype()? != ColorType::RGB(8)
    {
        return Err("expected a bounded 8-bit RGB image".into());
    }
    let strips = decoder.strip_count()?;
    if strips == 0 {
        return Err("raster has no strips".into());
    }
    for strip in 0..strips {
        let DecodingResult::U8(pixels) = decoder.read_chunk(strip)? else {
            return Err("expected 8-bit RGB samples".into());
        };
        if pixels.iter().any(|&sample| sample != 255) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(not(target_arch = "wasm32"))]
fn png_is_blank(image: &mut File) -> Result<bool, png::DecodingError> {
    let mut decoder = png::Decoder::new(BufReader::new(image)).read_info()?;
    while let Some(row) = decoder.next_row()? {
        if row.data().iter().any(|&sample| sample != 255) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::io::Cursor;
    use tiff::encoder::{Compression, TiffEncoder, colortype};

    #[test]
    fn checks_all_packbits_strips_for_visible_content() {
        for last_sample in [255, 254] {
            let mut tiff = Cursor::new(Vec::new());
            let mut encoder = TiffEncoder::new(&mut tiff)
                .unwrap()
                .with_compression(Compression::Packbits);
            let mut image = encoder.new_image::<colortype::RGB8>(2, 2).unwrap();
            image.rows_per_strip(1).unwrap();
            let mut pixels = [255; 12];
            pixels[11] = last_sample;
            image.write_data(&pixels).unwrap();
            tiff.rewind().unwrap();
            assert_eq!(tiff_is_blank(tiff).unwrap(), last_sample == 255);
        }
    }
}
