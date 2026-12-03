use crate::{
    ConversionError, ConversionReport, ConversionWarning, FileFormat, MarkdownChunk,
    MarkdownDocument, Ocr, OcrPool, Source,
};
use std::io::{self, Read, Write};

pub(crate) type Chunks<'a> =
    Box<dyn Iterator<Item = Result<MarkdownChunk, ConversionError>> + Send + 'a>;

pub(crate) fn warn(warnings: &mut Vec<ConversionWarning>, code: &'static str, message: &str) {
    if !warnings.iter().any(|warning| warning.code == code) {
        warnings.push(ConversionWarning {
            code,
            message: message.into(),
            page: None,
        });
    }
}

/// Read appendable chunks in order. Each handler chooses its chunk size.
pub fn iter_markdown<'a>(
    source: impl Into<Source<'a>>,
    format: FileFormat,
    ocr: Ocr<'a>,
) -> Result<impl Iterator<Item = Result<MarkdownChunk, ConversionError>> + Send + 'a, ConversionError>
{
    iter_markdown_inner(source.into(), format, ocr, None)
}

fn iter_markdown_inner<'a>(
    source: Source<'a>,
    format: FileFormat,
    ocr: Ocr<'a>,
    pool: Option<&'a OcrPool>,
) -> Result<Chunks<'a>, ConversionError> {
    match format {
        FileFormat::Csv | FileFormat::Tsv => crate::table::chunks(source, format, ocr),
        FileFormat::Txt | FileFormat::Markdown => crate::text::chunks(source, format, ocr),
        FileFormat::Pdf => crate::pdf::chunks(source, ocr, pool),
        FileFormat::Djvu => crate::djvu::chunks(source, ocr, pool),
        FileFormat::Docx => crate::docx::chunks(source, ocr),
        FileFormat::Epub => crate::epub::chunks(source, ocr),
        FileFormat::Html => crate::html::chunks(source, ocr),
        FileFormat::Odt => crate::odt::chunks(source, ocr),
    }
}

impl OcrPool {
    /// Read chunks in document order, preparing later pages while a PDF or DjVu
    /// page is being recognized. Dropping the iterator cancels jobs that have not
    /// started. Running jobs finish and keep their input alive until then.
    pub fn iter_markdown<'a>(
        &'a self,
        source: impl Into<Source<'a>>,
        format: FileFormat,
        ocr: Ocr<'a>,
    ) -> Result<
        impl Iterator<Item = Result<MarkdownChunk, ConversionError>> + Send + 'a,
        ConversionError,
    > {
        iter_markdown_inner(source.into(), format, ocr, Some(self))
    }

    /// Write ordered chunks using this OCR pool. The caller owns and flushes the
    /// writer. An error can leave output from earlier pages.
    pub fn convert_to<'a>(
        &'a self,
        source: impl Into<Source<'a>>,
        format: FileFormat,
        ocr: Ocr<'a>,
        output: &mut (impl Write + ?Sized),
    ) -> Result<ConversionReport, ConversionError> {
        write_chunks(self.iter_markdown(source, format, ocr)?, format, output)
    }
}

/// Collect one document in memory.
pub fn convert<'a>(
    source: impl Into<Source<'a>>,
    format: FileFormat,
    ocr: Ocr<'a>,
) -> Result<MarkdownDocument, ConversionError> {
    collect_document(iter_markdown(source, format, ocr)?, format)
}

fn collect_document(
    chunks: impl Iterator<Item = Result<MarkdownChunk, ConversionError>>,
    format: FileFormat,
) -> Result<MarkdownDocument, ConversionError> {
    let mut markdown = String::new();
    let report = consume(chunks, format, |text| {
        if markdown.is_empty() {
            markdown = text;
        } else {
            markdown.push_str(&text);
        }
        Ok(())
    })?;
    Ok(MarkdownDocument { markdown, report })
}

/// Write each chunk as it arrives. An error can leave partial output.
/// The caller owns the writer and flushes it when required.
/// The returned report retains all warnings. Use [`iter_markdown`] to handle them per chunk.
pub fn convert_to<'a>(
    source: impl Into<Source<'a>>,
    format: FileFormat,
    ocr: Ocr<'a>,
    output: &mut (impl Write + ?Sized),
) -> Result<ConversionReport, ConversionError> {
    write_chunks(iter_markdown(source, format, ocr)?, format, output)
}

/// Write DOCX Markdown and save its embedded PNGs through `save_image`.
///
/// The callback receives a suggested file name unique within this conversion
/// and a stream of the original PNG bytes. Read all bytes before returning a
/// relative path from the Markdown to the saved image. The caller owns the
/// destinations and handles cleanup if an error leaves partial output.
pub fn convert_docx_to_with_images<'a>(
    source: impl Into<Source<'a>>,
    ocr: Ocr<'a>,
    output: &mut (impl Write + ?Sized),
    mut save_image: impl FnMut(&str, &mut dyn Read) -> io::Result<String>,
) -> Result<ConversionReport, ConversionError> {
    let chunk = crate::docx::chunk(source.into(), ocr, Some(&mut save_image))?;
    write_chunks(std::iter::once(Ok(chunk)), FileFormat::Docx, output)
}

/// Write ODT Markdown and save its embedded PNGs through `save_image`.
/// The callback follows the same contract as in [`convert_docx_to_with_images`].
pub fn convert_odt_to_with_images<'a>(
    source: impl Into<Source<'a>>,
    ocr: Ocr<'a>,
    output: &mut (impl Write + ?Sized),
    mut save_image: impl FnMut(&str, &mut dyn Read) -> io::Result<String>,
) -> Result<ConversionReport, ConversionError> {
    let chunk = crate::odt::chunk(source.into(), ocr, Some(&mut save_image))?;
    write_chunks(std::iter::once(Ok(chunk)), FileFormat::Odt, output)
}

fn write_chunks(
    chunks: impl Iterator<Item = Result<MarkdownChunk, ConversionError>>,
    format: FileFormat,
    output: &mut (impl Write + ?Sized),
) -> Result<ConversionReport, ConversionError> {
    consume(chunks, format, |text| {
        output
            .write_all(text.as_bytes())
            .map_err(ConversionError::Write)
    })
}

/// Convert one input at a time in caller order, stopping after the first error.
pub fn convert_many<'a, S: Into<Source<'a>>>(
    inputs: impl IntoIterator<Item = (S, FileFormat)>,
    ocr: Ocr<'a>,
) -> impl Iterator<Item = Result<MarkdownDocument, ConversionError>> {
    let mut jobs = inputs.into_iter().fuse();
    let mut stopped = false;
    std::iter::from_fn(move || {
        if stopped {
            return None;
        }
        let (source, format) = jobs.next()?;
        let result = convert(source, format, ocr);
        stopped = result.is_err();
        Some(result)
    })
}

fn consume(
    chunks: impl Iterator<Item = Result<MarkdownChunk, ConversionError>>,
    format: FileFormat,
    mut append: impl FnMut(String) -> Result<(), ConversionError>,
) -> Result<ConversionReport, ConversionError> {
    let mut report = ConversionReport {
        source_format: format,
        backends: Vec::new(),
        warnings: Vec::new(),
    };
    for chunk in chunks {
        let chunk = chunk?;
        append(chunk.markdown)?;
        for backend in chunk.backends {
            if !report.backends.contains(&backend) {
                report.backends.push(backend);
            }
        }
        report.warnings.extend(chunk.warnings);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ConversionWarning;
    use std::{io, num::NonZeroUsize};

    #[test]
    fn collects_diagnostics_from_empty_chunks_and_appends_text_verbatim() {
        let warning = ConversionWarning {
            code: "partial",
            message: "Unreadable page".into(),
            page: NonZeroUsize::new(2),
        };
        let chunks = [
            MarkdownChunk {
                markdown: "Глава".into(),
                backends: vec!["reader"],
                ..Default::default()
            },
            MarkdownChunk {
                warnings: vec![warning],
                ..Default::default()
            },
            MarkdownChunk {
                markdown: "\n\nBody".into(),
                backends: vec!["reader", "ocr"],
                ..Default::default()
            },
        ];
        let document = collect_document(chunks.into_iter().map(Ok), FileFormat::Pdf).unwrap();
        assert_eq!(document.markdown, "Глава\n\nBody");
        let report = document.report;
        assert_eq!(report.source_format, FileFormat::Pdf);
        assert_eq!(report.backends, ["reader", "ocr"]);
        assert_eq!(report.warnings.len(), 1);
        assert_eq!(report.warnings[0].page.unwrap().get(), 2);
    }

    #[test]
    fn reuses_the_buffer_of_the_only_nonempty_chunk() {
        let markdown = String::from("Глава");
        let buffer = markdown.as_ptr();
        let chunks = [
            MarkdownChunk::default(),
            MarkdownChunk {
                markdown,
                ..Default::default()
            },
            MarkdownChunk::default(),
        ];
        let document = collect_document(chunks.into_iter().map(Ok), FileFormat::Docx).unwrap();
        assert_eq!(document.markdown, "Глава");
        assert_eq!(document.markdown.as_ptr(), buffer);
    }

    #[test]
    fn stops_pulling_chunks_when_the_destination_fails() {
        let mut requested = 0;
        let chunks = (0..3).map(|_| {
            requested += 1;
            Ok(MarkdownChunk {
                markdown: "page".into(),
                ..Default::default()
            })
        });
        let error = consume(chunks, FileFormat::Pdf, |_| {
            Err(ConversionError::Write(io::ErrorKind::BrokenPipe.into()))
        })
        .unwrap_err();
        assert!(
            matches!(error, ConversionError::Write(e) if e.kind() == io::ErrorKind::BrokenPipe)
        );
        assert_eq!(requested, 1);
    }

    #[test]
    fn propagates_a_late_handler_error_after_emitting_previous_text() {
        let chunks = [
            Ok(MarkdownChunk {
                markdown: "first".into(),
                ..Default::default()
            }),
            Err(ConversionError::InvalidDocument("bad page".into())),
        ];
        let mut text = String::new();
        let result = consume(chunks.into_iter(), FileFormat::Pdf, |part| {
            text.push_str(&part);
            Ok(())
        });
        assert!(matches!(result, Err(ConversionError::InvalidDocument(_))));
        assert_eq!(text, "first");
    }
}
