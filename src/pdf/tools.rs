use crate::ConversionError;
use std::{
    fs::File,
    io::{self, BufReader, Seek},
    path::Path,
    process::{Command, Output, Stdio},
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
        number,
    )
}

pub(super) const RASTER_EDGE: u32 = 2200;

pub(super) fn visible_image(
    images: &[pdf_oxide::PdfImageHandle<'_>],
    path: &Path,
    number: usize,
) -> Result<(&'static str, Option<File>), ConversionError> {
    let mut image = tempfile::tempfile().map_err(super::scratch_error)?;
    #[cfg(not(target_arch = "wasm32"))]
    let used_pdfium = super::raster::render_if_needed(images, path, number - 1, &mut image)?;
    #[cfg(target_arch = "wasm32")]
    let used_pdfium = {
        let _ = images;
        false
    };
    let renderer = if used_pdfium {
        "pdfium"
    } else {
        let page = number.to_string();
        checked(
            Command::new("pdftoppm")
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

pub(super) fn page_text(command: &mut Command, page: usize) -> Result<String, ConversionError> {
    let output = checked(command, page)?;
    utf8(output, &command.get_program().to_string_lossy(), page)
}

fn utf8(output: Output, tool: &str, page: usize) -> Result<String, ConversionError> {
    String::from_utf8(output.stdout).map_err(|_| {
        ConversionError::BackendFailed(format!("{tool} returned invalid UTF-8 on PDF page {page}."))
    })
}

fn checked(command: &mut Command, page: usize) -> Result<Output, ConversionError> {
    let output = run(command)?;
    if !output.status.success() {
        let tool = command.get_program().to_string_lossy();
        return Err(ConversionError::BackendFailed(format!(
            "{tool} failed on PDF page {page} ({}).",
            output.status
        )));
    }
    Ok(output)
}

fn run(command: &mut Command) -> Result<Output, ConversionError> {
    command
        .env("LC_ALL", "C")
        .stderr(Stdio::null())
        .output()
        .map_err(|err| {
            let tool = command.get_program().to_string_lossy();
            if err.kind() == io::ErrorKind::NotFound {
                ConversionError::BackendUnavailable(format!("{tool} is missing from PATH."))
            } else {
                ConversionError::BackendFailed(format!("Could not run {tool}: {err}"))
            }
        })
}
