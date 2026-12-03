use self::book::Book;
use crate::conversion::Chunks;
use crate::ocr::{PreparedPage, Tesseract, finish_pages, separate_pages};
use crate::{ConversionError, ConversionWarning, MarkdownChunk, Ocr, OcrMode, OcrPool, Source};
use std::num::NonZeroUsize;

mod book;
#[cfg(not(target_arch = "wasm32"))]
mod raster;
mod text;

pub(crate) fn chunks<'a>(
    source: Source<'a>,
    ocr: Ocr<'a>,
    pool: Option<&'a OcrPool>,
) -> Result<Chunks<'a>, ConversionError> {
    #[cfg(target_arch = "wasm32")]
    if ocr.mode == OcrMode::Force {
        return Err(ConversionError::BackendUnavailable(
            "DjVu OCR requires DjVuLibre and Tesseract on a native target.".into(),
        ));
    }
    let mut book = Book::open(source)?;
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
            chunk.markdown = text::markdown(text);
        }
        if !chunk.markdown.is_empty() {
            return Ok(PreparedPage::Ready(chunk));
        }
        if ocr.mode == OcrMode::Off {
            chunk.warnings.push(ConversionWarning {
                code: "missing_text_layer",
                message: "Page has no extractable text.".into(),
                page,
            });
            return Ok(PreparedPage::Ready(chunk));
        }
        #[cfg(target_arch = "wasm32")]
        return Err(ConversionError::BackendUnavailable(format!(
            "Recognizing DjVu page {} requires DjVuLibre and Tesseract on a native target.",
            index + 1
        )));
        #[cfg(not(target_arch = "wasm32"))]
        raster::prepare_page(&mut book, index + 1, chunk)
    });
    Ok(separate_pages(finish_pages(
        pages,
        ocr,
        pool,
        Tesseract::default(),
    )))
}
