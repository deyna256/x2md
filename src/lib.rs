//! Convert documents and ebooks to Markdown.
//! The caller selects the format and owns the output.

//! ```no_run
//! use std::{io::Write, path::Path};
//! use x2md::{convert_to, ConversionError, ConversionReport, FileFormat, Ocr};
//!
//! fn convert_job(input: &Path, output: &mut impl Write) -> Result<ConversionReport, ConversionError> {
//!     convert_to(input, FileFormat::Djvu, Ocr::default(), output)
//! }
//! ```

mod conversion;
mod djvu;
mod docx;
mod epub;
mod error;
mod html;
#[cfg(not(target_arch = "wasm32"))]
mod input;
mod markdown;
mod ocr;
mod odt;
mod package;
mod pdf;
mod pptx;
mod table;
mod text;

use std::borrow::Cow;
use std::io::Read;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

pub use conversion::{
    convert, convert_docx_to_with_images, convert_many, convert_odt_to_with_images, convert_to,
    iter_markdown,
};
pub use error::ConversionError;

/// Input formats supported by x2md.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FileFormat {
    Markdown,
    Txt,
    Docx,
    Epub,
    Pdf,
    Djvu,
    Csv,
    Tsv,
    Html,
    Odt,
    Pptx,
}

impl FileFormat {
    /// All supported input formats.
    ///
    /// The slice can grow as formats are added. Its order is unspecified.
    pub const ALL: &'static [Self] = &[
        Self::Markdown,
        Self::Txt,
        Self::Docx,
        Self::Epub,
        Self::Pdf,
        Self::Djvu,
        Self::Csv,
        Self::Tsv,
        Self::Html,
        Self::Odt,
        Self::Pptx,
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Language {
    English,
    Russian,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OcrMode {
    Off,
    #[default]
    Auto,
    Force,
}

impl OcrMode {
    fn reject_forced(self, format: FileFormat) -> Result<(), ConversionError> {
        match self {
            Self::Auto | Self::Off => Ok(()),
            Self::Force => Err(ConversionError::UnsupportedOcrMode { format, mode: self }),
        }
    }
}

/// An empty language list selects the format's default OCR language.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ocr<'a> {
    pub mode: OcrMode,
    pub languages: &'a [Language],
}

/// A path may be borrowed or owned. A string slice denotes a path.
/// A borrowed reader must be `Send` and is consumed from its current position.
pub enum Source<'a> {
    Path(Cow<'a, Path>),
    Bytes(&'a [u8]),
    Reader(&'a mut (dyn Read + Send)),
}

impl<'a> From<&'a Path> for Source<'a> {
    fn from(path: &'a Path) -> Self {
        Self::Path(Cow::Borrowed(path))
    }
}

impl From<PathBuf> for Source<'_> {
    fn from(path: PathBuf) -> Self {
        Self::Path(Cow::Owned(path))
    }
}

impl<'a> From<&'a PathBuf> for Source<'a> {
    fn from(path: &'a PathBuf) -> Self {
        path.as_path().into()
    }
}

impl<'a> From<&'a str> for Source<'a> {
    fn from(path: &'a str) -> Self {
        Path::new(path).into()
    }
}

impl<'a> From<&'a [u8]> for Source<'a> {
    fn from(bytes: &'a [u8]) -> Self {
        Self::Bytes(bytes)
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct ConversionWarning {
    pub code: &'static str,
    pub message: String,
    pub page: Option<NonZeroUsize>,
}

/// Append `markdown` unchanged, including separators. Empty chunks may carry warnings.
#[derive(Debug, Default)]
pub struct MarkdownChunk {
    pub markdown: String,
    pub page: Option<NonZeroUsize>,
    pub backends: Vec<&'static str>,
    pub warnings: Vec<ConversionWarning>,
}

/// Diagnostics from one conversion. Backends are listed in order of first use.
#[derive(Debug)]
pub struct ConversionReport {
    pub source_format: FileFormat,
    pub backends: Vec<&'static str>,
    pub warnings: Vec<ConversionWarning>,
}

#[derive(Debug)]
pub struct MarkdownDocument {
    pub markdown: String,
    pub report: ConversionReport,
}
