use crate::{FileFormat, OcrMode};
use std::{error::Error, fmt, io};

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn temporary_error(format: &str, error: io::Error) -> ConversionError {
    ConversionError::BackendFailed(format!(
        "Could not access temporary {format} storage: {error}"
    ))
}

#[derive(Debug)]
#[non_exhaustive]
pub enum ConversionError {
    UnsupportedFormat(FileFormat),
    UnsupportedVersion {
        component: &'static str,
        found: u8,
        supported: u8,
    },
    UnsupportedOcrMode {
        format: FileFormat,
        mode: OcrMode,
    },
    Read(io::Error),
    Write(io::Error),
    InvalidDocument(String),
    BackendUnavailable(String),
    BackendFailed(String),
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat(format) => write!(f, "No handler for {format:?}."),
            Self::UnsupportedVersion {
                component,
                found,
                supported,
            } => write!(
                f,
                "Unsupported {component} version {found}. Supported version is {supported}."
            ),
            Self::UnsupportedOcrMode { format, mode } => {
                write!(f, "{format:?} does not support OCR mode {mode:?}.")
            }
            Self::Read(err) => write!(f, "Could not read the input: {err}"),
            Self::Write(err) => write!(f, "Could not write the output: {err}"),
            Self::InvalidDocument(reason) => write!(f, "Invalid document: {reason}"),
            Self::BackendUnavailable(reason) => write!(f, "Backend unavailable: {reason}"),
            Self::BackendFailed(reason) => write!(f, "Backend failed: {reason}"),
        }
    }
}

impl Error for ConversionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read(err) | Self::Write(err) => Some(err),
            _ => None,
        }
    }
}
