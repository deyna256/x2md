use self::book::Book;
use crate::conversion::Chunks;
use crate::{ConversionError, ConversionWarning, FileFormat, MarkdownChunk, Ocr, OcrMode, Source};
use std::num::NonZeroUsize;

mod book;
mod text;

pub(crate) fn chunks<'a>(source: Source<'a>, ocr: Ocr<'a>) -> Result<Chunks<'a>, ConversionError> {
    if ocr.mode == OcrMode::Force {
        return Err(ConversionError::UnsupportedOcrMode {
            format: FileFormat::Djvu,
            mode: ocr.mode,
        });
    }
    let book = Book::open(source)?;
    let mut has_text = false;
    let pages = (0..book.page_count()).map(move |index| {
        let text = book.page_text(index).map_err(|err| {
            ConversionError::InvalidDocument(format!("DjVu page {}: {err}", index + 1))
        })?;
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
            chunk.warnings.push(ConversionWarning {
                code: "missing_text_layer",
                message: "Page has no extractable text.".into(),
                page,
            });
        } else {
            has_text = true;
        }
        Ok(chunk)
    });
    Ok(Box::new(pages))
}
