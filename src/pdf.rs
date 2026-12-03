mod encoding;
#[cfg(not(target_arch = "wasm32"))]
mod input;
#[cfg(not(target_arch = "wasm32"))]
mod raster;
mod tools;

use self::encoding::repair_text;
#[cfg(not(target_arch = "wasm32"))]
use self::input::PageFiles;
#[cfg(not(target_arch = "wasm32"))]
use crate::ConversionWarning;
use crate::conversion::Chunks;
#[cfg(not(target_arch = "wasm32"))]
use crate::input::InputFile;
use crate::ocr::{OcrEngine, PreparedPage, Tesseract, finish_pages, separate_pages};
use crate::{ConversionError, MarkdownChunk, Ocr, OcrMode, OcrPool, Source};
use pdf_oxide::{
    PdfDocument, PdfImageHandle,
    extractors::auto::{PageKind, text_quality_gate},
    geometry::Rect,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{io, sync::Arc};
use std::{num::NonZeroUsize, path::Path};

pub(crate) fn chunks<'a>(
    source: Source<'a>,
    ocr: Ocr<'a>,
    pool: Option<&'a OcrPool>,
) -> Result<Chunks<'a>, ConversionError> {
    chunks_with(source, ocr, pool, Tesseract::default())
}

fn chunks_with<'a>(
    source: Source<'a>,
    ocr: Ocr<'a>,
    pool: Option<&'a OcrPool>,
    engine: impl OcrEngine + 'a,
) -> Result<Chunks<'a>, ConversionError> {
    #[cfg(not(target_arch = "wasm32"))]
    let file = Arc::new(InputFile::open(source, "PDF")?);
    #[cfg(not(target_arch = "wasm32"))]
    let (doc, count, mut files, split_tagged) = {
        let large = file.path().metadata().map_err(ConversionError::Read)?.len() > 8 * 1024 * 1024;
        if large || ocr.mode == OcrMode::Force {
            let (count, tagged) = tools::document_info(file.path())?;
            let metadata = ocr.mode != OcrMode::Force || raster::pdfium().is_some();
            let files = (metadata && large).then(PageFiles::new).transpose()?;
            let doc = if metadata && !large {
                PdfDocument::open(file.path()).ok()
            } else {
                None
            };
            (
                doc,
                count,
                files,
                large && tagged && ocr.mode != OcrMode::Force,
            )
        } else {
            let (doc, count) = open_text(PdfDocument::open(file.path()))?;
            (doc, count, None, false)
        }
    };
    #[cfg(target_arch = "wasm32")]
    let (doc, count) = {
        if ocr.mode == OcrMode::Force {
            return Err(ConversionError::BackendUnavailable(
                "Forced PDF OCR requires Poppler and Tesseract on a native target.".into(),
            ));
        }
        let bytes = match source {
            Source::Path(path) => std::fs::read(path).map_err(ConversionError::Read)?,
            Source::Bytes(bytes) => bytes.to_vec(),
            Source::Reader(reader) => {
                let mut bytes = Vec::new();
                reader
                    .read_to_end(&mut bytes)
                    .map_err(ConversionError::Read)?;
                bytes
            }
        };
        open_text(PdfDocument::from_bytes(bytes))?
    };
    let pages = (0..count).map(move |index| {
        #[cfg(not(target_arch = "wasm32"))]
        let single = if let Some(files) = &mut files {
            let result = files.open(file.path(), index, count);
            if ocr.mode == OcrMode::Force {
                result.ok()
            } else {
                Some(result?)
            }
        } else {
            None
        };
        #[cfg(not(target_arch = "wasm32"))]
        let page = single
            .as_ref()
            .map(|d| (d, 0))
            .or_else(|| doc.as_ref().map(|d| (d, index)));
        #[cfg(target_arch = "wasm32")]
        let page = doc.as_ref().map(|d| (d, index));
        let chunk = MarkdownChunk {
            page: NonZeroUsize::new(index + 1),
            #[cfg(not(target_arch = "wasm32"))]
            backends: single.is_some().then_some("qpdf").into_iter().collect(),
            ..Default::default()
        };
        prepare_page(
            page,
            chunk,
            ocr.mode,
            #[cfg(not(target_arch = "wasm32"))]
            &file,
        )
    });
    let pages = separate_pages(finish_pages(pages, ocr, pool, engine));
    #[cfg(not(target_arch = "wasm32"))]
    if split_tagged {
        return Ok(Box::new(pages.map(|page| {
            let mut chunk = page?;
            if chunk.page == NonZeroUsize::new(1) {
                chunk.warnings.push(ConversionWarning {
                    code: "pdf_structure_tags",
                    message: "Page extraction can omit document-level tags, including heading roles and replacement text.".into(),
                    page: None,
                });
            }
            Ok(chunk)
        })));
    }
    Ok(pages)
}

fn open_text(
    doc: pdf_oxide::error::Result<PdfDocument>,
) -> Result<(Option<PdfDocument>, usize), ConversionError> {
    let doc = doc.map_err(pdf_error)?;
    if !doc.is_authenticated() {
        return Err(ConversionError::InvalidDocument(
            "PDF requires a password.".into(),
        ));
    }
    let count = doc.page_count().map_err(pdf_error)?;
    Ok((Some(doc), count))
}

fn prepare_page(
    page: Option<(&PdfDocument, usize)>,
    mut chunk: MarkdownChunk,
    mode: OcrMode,
    #[cfg(not(target_arch = "wasm32"))] input: &Arc<InputFile>,
) -> Result<PreparedPage, ConversionError> {
    let number = chunk.page.expect("a PDF page has a number").get();
    #[cfg(not(target_arch = "wasm32"))]
    let path: Option<&Path> = Some(input.path());
    #[cfg(target_arch = "wasm32")]
    let path: Option<&Path> = None;
    let images = match page {
        Some((doc, index)) if mode != OcrMode::Force => {
            doc.page_image_handles(index).map_err(pdf_error)?
        }
        Some((doc, index)) => doc.page_image_handles(index).unwrap_or_default(),
        None => Vec::new(),
    };
    if let Some((doc, index)) = page.filter(|_| mode != OcrMode::Force) {
        chunk.backends.push("pdf_oxide");
        let route = classify(doc, index, &images).map_err(pdf_error)?;
        if route == TextLayer::SuspectEncoding
            && let Some(path) = path
        {
            chunk.backends.push("poppler");
            if let Some(text) = repair_text(&tools::poppler_text(path, number)?) {
                chunk.markdown = text;
                return Ok(PreparedPage::Ready(chunk));
            }
        }
        if mode == OcrMode::Off || route == TextLayer::Usable {
            chunk.markdown = trim_end(
                doc.to_markdown(index, &Default::default())
                    .map_err(pdf_error)?,
            );
            if !chunk.markdown.is_empty() {
                return Ok(PreparedPage::Ready(chunk));
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    return Err(ConversionError::BackendUnavailable(format!(
        "Rendering PDF page {number} requires a native PDF backend."
    )));
    #[cfg(not(target_arch = "wasm32"))]
    {
        let needs_reduction = raster::has_large_jpx(&images);
        let input = Arc::clone(input);
        Ok(PreparedPage::render(
            chunk,
            "PDF",
            trim_end,
            move |engine| {
                tools::visible_image(input.path(), number, needs_reduction, || {
                    mode == OcrMode::Off || engine.supports_tiff()
                })
            },
        ))
    }
}

fn trim_end(mut text: String) -> String {
    text.truncate(text.trim_end().len());
    text
}

#[derive(PartialEq)]
enum TextLayer {
    Usable,
    NeedsOcr,
    SuspectEncoding,
}

// The registry classifier decodes raster pixels. For illustrated pages use the
// placed image bounds and the text layer, including any existing OCR sidecar.
fn classify(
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
    let (x0, y0, x1, y1) = doc.get_page_media_box(index)?;
    let bounds = Rect::from_points(x0, y0, x1, y1);
    let image_area: f32 = images
        .iter()
        .filter_map(|image| bounds.intersection(&image.bbox))
        .map(|rect| rect.area())
        .sum();
    // Use the same word boundaries as pdf_oxide's native quality check.
    let words = doc.extract_words(index)?;
    let text = words
        .iter()
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let text = text.trim();
    let illustrated = image_area >= 0.05 * bounds.area();
    Ok(
        if text.is_empty() || (illustrated && text.chars().take(24).count() < 24) {
            TextLayer::NeedsOcr
        } else if text_quality_gate(text).is_some() {
            if illustrated {
                TextLayer::NeedsOcr
            } else {
                TextLayer::SuspectEncoding
            }
        } else {
            TextLayer::Usable
        },
    )
}

fn pdf_error(error: pdf_oxide::error::Error) -> ConversionError {
    match error {
        pdf_oxide::error::Error::Io(err) => ConversionError::Read(err),
        _ => ConversionError::InvalidDocument(error.to_string()),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn scratch_error(error: io::Error) -> ConversionError {
    crate::error::temporary_error("PDF", error)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::{Language, ocr::OcrImage};
    use std::io::Read;

    #[test]
    fn auto_only_calls_the_selected_engine_for_the_scan() {
        struct Stub(&'static str);
        impl OcrEngine for Stub {
            fn name(&self) -> &'static str {
                "stub"
            }
            fn recognize(
                &mut self,
                mut image: OcrImage,
                format: &str,
                page: usize,
                languages: &[Language],
            ) -> Result<String, ConversionError> {
                assert_eq!(page, 3);
                assert_eq!(format, "PDF");
                assert_eq!(languages, [Language::Russian]);
                let mut signature = [0; 8];
                image.file.read_exact(&mut signature).unwrap();
                assert_eq!(&signature, b"\x89PNG\r\n\x1a\n");
                Ok(self.0.into())
            }
        }
        let source = Source::Bytes(include_bytes!("../tests/fixtures/pdf/mixed.pdf"));
        let ocr = Ocr {
            mode: OcrMode::Auto,
            languages: &[Language::Russian],
        };
        let pages = chunks_with(source, ocr, None, Stub("Изображение\n"))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(pages[2].markdown, "\n\nИзображение");
        assert_eq!(pages[2].backends, ["pdf_oxide", "poppler", "stub"]);
        let source = Source::Bytes(include_bytes!("../tests/fixtures/pdf/mixed.pdf"));
        let page = chunks_with(source, ocr, None, Stub(" \n\t"))
            .unwrap()
            .nth(2)
            .unwrap()
            .unwrap();
        assert!(page.markdown.is_empty());
        assert_eq!(page.warnings[0].code, "ocr_empty");
    }
}
