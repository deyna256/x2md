use crate::ConversionError;
use std::path::Path;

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
