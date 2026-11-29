use crate::{ConversionError, Source};
use std::{
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::{NamedTempFile, TempPath};

// Poppler needs random access. Keep a stable filename for a borrowed stream
// without holding the document in memory or copying path inputs.
pub(super) enum PdfFile {
    Path(PathBuf),
    Staged(TempPath),
}

impl PdfFile {
    pub(super) fn open(source: Source<'_>) -> Result<Self, ConversionError> {
        match source {
            Source::Path(path) => Ok(Self::Path(
                path.canonicalize().map_err(ConversionError::Read)?,
            )),
            Source::Bytes(mut bytes) => Self::stage(&mut bytes),
            Source::Reader(reader) => Self::stage(reader),
        }
    }

    fn stage(reader: &mut dyn Read) -> Result<Self, ConversionError> {
        let mut file =
            BufWriter::new(NamedTempFile::with_suffix(".pdf").map_err(super::scratch_error)?);
        let mut buffer = [0; 8192];
        loop {
            let read = match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(ConversionError::Read(e)),
            };
            file.write_all(&buffer[..read])
                .map_err(super::scratch_error)?;
        }
        let file = file
            .into_inner()
            .map_err(|e| super::scratch_error(e.into_error()))?;
        Ok(Self::Staged(file.into_temp_path()))
    }

    pub(super) fn path(&self) -> &Path {
        match self {
            Self::Path(path) => path,
            Self::Staged(path) => path,
        }
    }
}

/// qpdf opens the source once per group. Keep the page PDFs on disk and give
/// pdf_oxide only the requested one, even when several pages share large images.
pub(super) struct PageFiles {
    directory: tempfile::TempDir,
    first: Option<usize>,
}

impl PageFiles {
    pub(super) fn new() -> Result<Self, ConversionError> {
        Ok(Self {
            directory: tempfile::tempdir().map_err(super::scratch_error)?,
            first: None,
        })
    }

    pub(super) fn open(
        &mut self,
        path: &Path,
        index: usize,
        count: usize,
    ) -> Result<pdf_oxide::PdfDocument, ConversionError> {
        // Keep groups below ten so qpdf uses unpadded, local page numbers.
        const GROUP: usize = 8;
        let first = index - index % GROUP;
        if self.first != Some(first) {
            super::tools::split_pages(
                path,
                first + 1,
                count.min(first.saturating_add(GROUP)),
                self.directory.path(),
            )?;
            self.first = Some(first);
        }
        let filename = format!("page-{}.pdf", index - first + 1);
        pdf_oxide::PdfDocument::open(self.directory.path().join(filename)).map_err(super::pdf_error)
    }
}
