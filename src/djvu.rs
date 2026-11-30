use self::book::Book;
use crate::conversion::Chunks;
use crate::{ConversionError, ConversionWarning, MarkdownChunk, Ocr, OcrMode, Source};
use std::num::NonZeroUsize;

mod book;
#[cfg(not(target_arch = "wasm32"))]
mod raster;
mod text;
#[cfg(not(target_arch = "wasm32"))]
use crate::ocr::{OcrEngine, Tesseract};

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    #[cfg(target_arch = "wasm32")]
    if ocr.mode == OcrMode::Force {
        return Err(ConversionError::BackendUnavailable(
            "DjVu OCR requires DjVuLibre and Tesseract on a native target.".into(),
        ));
    }
    let mut book = Book::open(source)?;
    let mut has_text = false;
    let pages = (0..book.page_count()).map(move |index| {
        let text = if ocr.mode == OcrMode::Force {
            None
        } else {
            book.page_text(index).map_err(|err| {
                ConversionError::InvalidDocument(format!("DjVu page {}: {err}", index + 1))
            })?
        };
        let page = NonZeroUsize::new(index + 1);
        let mut chunk = MarkdownChunk {
            page,
            backends: vec!["djvu-rs"],
            ..Default::default()
        };
        if let Some(text) = text {
            chunk.markdown = text::markdown(text, has_text);
        }
        if chunk.markdown.is_empty() {
            if ocr.mode == OcrMode::Off {
                chunk.warnings.push(ConversionWarning {
                    code: "missing_text_layer",
                    message: "Page has no extractable text.".into(),
                    page,
                });
            } else {
                #[cfg(target_arch = "wasm32")]
                return Err(ConversionError::BackendUnavailable(format!(
                    "Recognizing DjVu page {} requires DjVuLibre and Tesseract on a native target.",
                    index + 1
                )));
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let (image, dpi) = raster::visible_image(&mut book, index + 1)?;
                    chunk.backends.push("djvulibre");
                    if let Some(image) = image {
                        let mut engine = Tesseract {
                            format: "DjVu",
                            dpi: Some(dpi),
                        };
                        chunk.backends.push(engine.name());
                        chunk.markdown = text::markdown(
                            engine.recognize(image, index + 1, ocr.languages)?,
                            has_text,
                        );
                        if chunk.markdown.is_empty() {
                            chunk.warnings.push(ConversionWarning {
                                code: "ocr_empty",
                                message: "OCR found no text on a visible page.".into(),
                                page,
                            });
                        }
                    }
                }
            }
        }
        if !chunk.markdown.is_empty() {
            has_text = true;
        }
        Ok(chunk)
    });
    Ok(Box::new(pages))
}
