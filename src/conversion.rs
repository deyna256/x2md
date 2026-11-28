use crate::{
    ConversionError, ConversionReport, FileFormat, MarkdownChunk, MarkdownDocument, Ocr, Source,
};
use std::io::Write;

pub(crate) type Chunks<'a> =
    Box<dyn Iterator<Item = Result<MarkdownChunk, ConversionError>> + Send + 'a>;
type Handler = for<'a> fn(Source<'a>, Ocr<'a>) -> Result<Chunks<'a>, ConversionError>;

fn handler(format: FileFormat) -> Result<Handler, ConversionError> {
    match format {
        FileFormat::Txt => Ok(crate::txt::chunks),
        FileFormat::Djvu => Ok(crate::djvu::chunks),
        _ => Err(ConversionError::UnsupportedFormat(format)),
    }
}

/// Read appendable chunks in order. Each handler chooses its chunk size.
pub fn iter_markdown<'a>(
    source: impl Into<Source<'a>>,
    format: FileFormat,
    ocr: Ocr<'a>,
) -> Result<impl Iterator<Item = Result<MarkdownChunk, ConversionError>> + Send + 'a, ConversionError>
{
    let read_chunks = handler(format)?;
    read_chunks(source.into(), ocr)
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
    consume(iter_markdown(source, format, ocr)?, format, |text| {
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
