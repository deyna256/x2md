use crate::conversion::Chunks;
use crate::{ConversionError, MarkdownChunk, Ocr, OcrMode};
#[cfg(not(target_arch = "wasm32"))]
use crate::{ConversionWarning, Language};
#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;
use std::{
    io,
    process::{Command, Output, Stdio},
};

#[cfg(all(feature = "tesseract-lib", not(target_arch = "wasm32")))]
mod native;
mod queue;
pub use queue::OcrPool;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct OcrImage {
    pub file: File,
    pub dpi: Option<u32>,
}

/// Input is a seekable raster image positioned at its start. Pages are one-based.
pub(crate) trait OcrEngine: Send {
    #[cfg(not(target_arch = "wasm32"))]
    fn name(&self) -> &'static str;
    #[cfg(not(target_arch = "wasm32"))]
    fn supports_tiff(&mut self) -> bool {
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn recognize(
        &mut self,
        image: OcrImage,
        format: &str,
        page: usize,
        languages: &[Language],
    ) -> Result<String, ConversionError>;
}

#[derive(Default)]
pub(crate) struct Tesseract {
    #[cfg(not(target_arch = "wasm32"))]
    supports_tiff: Option<bool>,
}

impl OcrEngine for Tesseract {
    #[cfg(not(target_arch = "wasm32"))]
    fn name(&self) -> &'static str {
        "tesseract"
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn supports_tiff(&mut self) -> bool {
        *self.supports_tiff.get_or_insert_with(|| {
            run(Command::new("tesseract").arg("--version")).is_ok_and(|output| {
                output.status.success()
                    && String::from_utf8_lossy(&output.stdout).contains("libtiff")
            })
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn recognize(
        &mut self,
        image: OcrImage,
        format: &str,
        page: usize,
        languages: &[Language],
    ) -> Result<String, ConversionError> {
        let mut command = Command::new("tesseract");
        command
            .args(["stdin", "stdout", "--oem", "1", "--psm", "3"])
            .stdin(image.file);
        if !languages.is_empty() {
            command.arg("-l").arg(language_names(languages));
        }
        if let Some(dpi) = image.dpi {
            command.args(["--dpi", &dpi.to_string()]);
        }
        page_text(&mut command, format, page)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn language_names(languages: &[Language]) -> String {
    languages
        .iter()
        .map(|lang| match lang {
            Language::English => "eng",
            Language::Russian => "rus",
        })
        .collect::<Vec<_>>()
        .join("+")
}

type PageResult = Result<MarkdownChunk, ConversionError>;
type RenderJob = Box<dyn FnOnce(&mut dyn OcrEngine, Ocr<'_>) -> PageResult + Send>;

pub(crate) enum PreparedPage {
    Ready(MarkdownChunk),
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Render(RenderJob),
}

#[cfg(not(target_arch = "wasm32"))]
impl PreparedPage {
    pub(crate) fn render(
        mut chunk: MarkdownChunk,
        format: &'static str,
        normalize: fn(String) -> String,
        render: impl FnOnce(
            &mut dyn OcrEngine,
        ) -> Result<(&'static str, Option<OcrImage>), ConversionError>
        + Send
        + 'static,
    ) -> Self {
        Self::Render(Box::new(move |engine, ocr| {
            let (renderer, image) = render(engine)?;
            if !chunk.backends.contains(&renderer) {
                chunk.backends.push(renderer);
            }
            let Some(image) = image else { return Ok(chunk) };
            let (code, message) = if ocr.mode == OcrMode::Off {
                (
                    "missing_text_layer",
                    "Page has visible content but no extractable text.",
                )
            } else {
                chunk.backends.push(engine.name());
                let page = chunk.page.expect("a raster has a page number").get();
                chunk.markdown = normalize(engine.recognize(image, format, page, ocr.languages)?);
                if !chunk.markdown.is_empty() {
                    return Ok(chunk);
                }
                ("ocr_empty", "OCR found no text on a visible page.")
            };
            chunk.warnings.push(ConversionWarning {
                code,
                message: message.into(),
                page: chunk.page,
            });
            Ok(chunk)
        }))
    }
}

pub(crate) fn finish_pages<'a>(
    pages: impl Iterator<Item = Result<PreparedPage, ConversionError>> + Send + 'a,
    ocr: Ocr<'a>,
    pool: Option<&'a OcrPool>,
    mut engine: impl OcrEngine + 'a,
) -> Chunks<'a> {
    if let Some(pool) = pool.filter(|_| ocr.mode != OcrMode::Off) {
        return pool.finish_pages(pages, ocr);
    }
    Box::new(pages.map(move |page| match page? {
        PreparedPage::Ready(chunk) => Ok(chunk),
        PreparedPage::Render(render) => render(&mut engine, ocr),
    }))
}

pub(crate) fn separate_pages<'a>(pages: Chunks<'a>) -> Chunks<'a> {
    let mut has_text = false;
    Box::new(pages.map(move |page| {
        let mut chunk = page?;
        if !chunk.markdown.is_empty() {
            if has_text {
                chunk.markdown.insert_str(0, "\n\n");
            }
            has_text = true;
        }
        Ok(chunk)
    }))
}

pub(crate) fn page_text(
    command: &mut Command,
    format: &str,
    page: usize,
) -> Result<String, ConversionError> {
    let output = checked(command, format, page)?;
    String::from_utf8(output.stdout).map_err(|_| {
        let tool = command.get_program().to_string_lossy();
        ConversionError::BackendFailed(format!(
            "{tool} returned invalid UTF-8 on {format} page {page}."
        ))
    })
}

pub(crate) fn checked(
    command: &mut Command,
    format: &str,
    page: usize,
) -> Result<Output, ConversionError> {
    let output = run(command)?;
    if !output.status.success() {
        let tool = command.get_program().to_string_lossy();
        return Err(ConversionError::BackendFailed(format!(
            "{tool} failed on {format} page {page} ({}).",
            output.status
        )));
    }
    Ok(output)
}

pub(crate) fn run(command: &mut Command) -> Result<Output, ConversionError> {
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
