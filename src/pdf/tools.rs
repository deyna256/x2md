#[cfg(not(target_arch = "wasm32"))]
use crate::ocr::run;
use crate::{ConversionError, ocr::checked};
use std::{
    fs::File,
    io::{BufReader, Seek},
    path::Path,
    process::Command,
};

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

pub(super) const RASTER_EDGE: u32 = 2200;

#[derive(Clone, Copy)]
pub(super) struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub(super) fn visible_image(
    images: &[pdf_oxide::PdfImageHandle<'_>],
    path: &Path,
    number: usize,
    crop: Option<Crop>,
) -> Result<(&'static str, Option<File>), ConversionError> {
    let mut image = tempfile::tempfile().map_err(super::scratch_error)?;
    #[cfg(not(target_arch = "wasm32"))]
    let used_pdfium = super::raster::render_if_needed(images, path, number - 1, crop, &mut image)?;
    #[cfg(target_arch = "wasm32")]
    let used_pdfium = {
        let _ = images;
        false
    };
    let renderer = if used_pdfium {
        "pdfium"
    } else {
        let page = number.to_string();
        let mut command = Command::new("pdftoppm");
        if let Some(c) = crop {
            command.args([
                "-x",
                &c.x.to_string(),
                "-y",
                &c.y.to_string(),
                "-W",
                &c.width.to_string(),
                "-H",
                &c.height.to_string(),
            ]);
        }
        checked(
            command
                .args([
                    "-f",
                    &page,
                    "-l",
                    &page,
                    "-singlefile",
                    "-scale-to",
                    &RASTER_EDGE.to_string(),
                    "-png",
                ])
                .arg(path)
                .stdout(image.try_clone().map_err(super::scratch_error)?),
            "PDF",
            number,
        )?;
        "poppler"
    };
    image.rewind().map_err(super::scratch_error)?;
    if is_blank(&mut image).map_err(|e| {
        ConversionError::BackendFailed(format!(
            "Invalid {renderer} image on PDF page {number}: {e}"
        ))
    })? {
        return Ok((renderer, None));
    }
    image.rewind().map_err(super::scratch_error)?;
    Ok((renderer, Some(image)))
}

// Both renderers produce opaque 8-bit RGB PNGs on a white background.
fn is_blank(image: &mut File) -> Result<bool, png::DecodingError> {
    let mut decoder = png::Decoder::new(BufReader::new(image)).read_info()?;
    while let Some(row) = decoder.next_row()? {
        if row.data().iter().any(|&sample| sample != 255) {
            return Ok(false);
        }
    }
    Ok(true)
}
