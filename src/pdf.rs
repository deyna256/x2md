mod encoding;
#[cfg(not(target_arch = "wasm32"))]
mod input;
#[cfg(not(target_arch = "wasm32"))]
mod raster;
mod tools;

use self::encoding::Mapping;
#[cfg(not(target_arch = "wasm32"))]
use self::input::PageFiles;
use crate::conversion::Chunks;
#[cfg(not(target_arch = "wasm32"))]
use crate::input::InputFile;
use crate::ocr::{OcrEngine, Tesseract};
use crate::{ConversionError, ConversionWarning, MarkdownChunk, Ocr, OcrMode, Source};
use pdf_oxide::{
    PdfDocument, PdfImageHandle,
    extractors::auto::{PageKind, text_quality_gate},
    geometry::Rect,
};
use std::{io, num::NonZeroUsize, path::Path};

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    chunks_with(
        source,
        ocr,
        Tesseract {
            format: "PDF",
            dpi: None,
        },
    )
}

fn chunks_with<'a>(
    source: Source<'a>,
    ocr: Ocr<'a>,
    mut engine: impl OcrEngine + 'a,
) -> Result<Chunks<'a>, ConversionError> {
    #[cfg(not(target_arch = "wasm32"))]
    let file = InputFile::open(source, "PDF")?;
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
    let mut has_text = false;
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
        let (page, path) = (
            single
                .as_ref()
                .map(|d| (d, 0))
                .or_else(|| doc.as_ref().map(|d| (d, index))),
            Some(file.path()),
        );
        #[cfg(target_arch = "wasm32")]
        let (page, path) = (doc.as_ref().map(|d| (d, index)), None);
        let mut chunk = page_chunk(page, path, index + 1, ocr, &mut engine)?;
        #[cfg(not(target_arch = "wasm32"))]
        if single.is_some() {
            chunk.backends.insert(0, "qpdf");
            if split_tagged && index == 0 {
                chunk.warnings.push(ConversionWarning {
                    code: "pdf_structure_tags",
                    message: "Page extraction can omit document-level tags, including heading roles and replacement text.".into(),
                    page: None,
                });
            }
        }
        if !chunk.markdown.is_empty() {
            if has_text {
                chunk.markdown.insert_str(0, "\n\n");
            }
            has_text = true;
        }
        Ok(chunk)
    });
    Ok(Box::new(pages))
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

fn page_chunk(
    page: Option<(&PdfDocument, usize)>,
    path: Option<&Path>,
    number: usize,
    ocr: Ocr<'_>,
    engine: &mut impl OcrEngine,
) -> Result<MarkdownChunk, ConversionError> {
    let mut chunk = MarkdownChunk {
        page: NonZeroUsize::new(number),
        ..Default::default()
    };
    let images = match page {
        Some((doc, index)) if ocr.mode != OcrMode::Force => {
            doc.page_image_handles(index).map_err(pdf_error)?
        }
        Some((doc, index)) => doc.page_image_handles(index).unwrap_or_default(),
        None => Vec::new(),
    };
    if let Some((doc, index)) = page.filter(|_| ocr.mode != OcrMode::Force) {
        chunk.backends.push("pdf_oxide");
        let route = classify(doc, index, &images).map_err(pdf_error)?;
        if ocr.mode == OcrMode::Off || route != TextLayer::NeedsOcr {
            let fallback = route == TextLayer::SuspectEncoding && ocr.mode == OcrMode::Auto;
            let mut text = match doc.to_markdown(index, &Default::default()) {
                Ok(text) => text,
                Err(_) if fallback => String::new(),
                Err(err) => return Err(pdf_error(err)),
            };
            text.truncate(text.trim_end().len());
            match encoding::detect(doc, index, &text) {
                Some(Mapping::Recovered(decoded)) => {
                    chunk.markdown = decoded;
                    chunk.warnings.push(ConversionWarning {
                        code: "pdf_encoding_recovered",
                        message: "Inferred Windows-1251 from the embedded font. Verify the recovered text.".into(),
                        page: chunk.page,
                    });
                }
                None if fallback => {}
                _ => chunk.markdown = text,
            }
            if !chunk.markdown.is_empty() {
                return Ok(chunk);
            }
        }
    }
    let path = path.ok_or_else(|| {
        ConversionError::BackendUnavailable(format!(
            "Rendering PDF page {number} requires a native PDF backend."
        ))
    })?;
    let (renderer, image) = tools::visible_image(&images, path, number)?;
    if !chunk.backends.contains(&renderer) {
        chunk.backends.push(renderer);
    }
    let Some(image) = image else {
        return Ok(chunk);
    };
    let (code, message) = if ocr.mode == OcrMode::Off {
        (
            "missing_text_layer",
            "Page has visible content but no extractable text.",
        )
    } else {
        chunk.backends.push(engine.name());
        let mut text = engine.recognize(image, number, ocr.languages)?;
        text.truncate(text.trim_end().len());
        if !text.is_empty() {
            chunk.markdown = text;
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

fn scratch_error(error: io::Error) -> ConversionError {
    crate::error::temporary_error("PDF", error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Language;
    use std::{fs::File, io::Read};

    #[test]
    fn auto_only_calls_the_selected_engine_for_the_scan() {
        struct Stub(&'static str);
        impl OcrEngine for Stub {
            fn name(&self) -> &'static str {
                "stub"
            }
            fn recognize(
                &mut self,
                mut image: File,
                page: usize,
                languages: &[Language],
            ) -> Result<String, ConversionError> {
                assert_eq!(page, 3);
                assert_eq!(languages, [Language::Russian]);
                let mut signature = [0; 8];
                image.read_exact(&mut signature).unwrap();
                assert_eq!(&signature, b"\x89PNG\r\n\x1a\n");
                Ok(self.0.into())
            }
        }
        let source = Source::Bytes(include_bytes!("../tests/fixtures/pdf/mixed.pdf"));
        let ocr = Ocr {
            mode: OcrMode::Auto,
            languages: &[Language::Russian],
        };
        let pages = chunks_with(source, ocr, Stub("Изображение\n"))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(pages[2].markdown, "\n\nИзображение");
        assert_eq!(pages[2].backends, ["pdf_oxide", "poppler", "stub"]);
        let source = Source::Bytes(include_bytes!("../tests/fixtures/pdf/mixed.pdf"));
        let page = chunks_with(source, ocr, Stub(" \n\t"))
            .unwrap()
            .nth(2)
            .unwrap()
            .unwrap();
        assert!(page.markdown.is_empty());
        assert_eq!(page.warnings[0].code, "ocr_empty");
    }
}
