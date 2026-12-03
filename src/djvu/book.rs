#[cfg(not(target_arch = "wasm32"))]
use crate::input::InputFile;
use crate::{ConversionError, Source};
use djvu_rs::{DjVuDocument, DocError, Document, iff};
use std::{borrow::Cow, sync::Arc};

mod bundle;
#[cfg(any(unix, windows, target_os = "wasi"))]
mod files;
#[cfg(not(target_arch = "wasm32"))]
mod render;

pub(super) struct Book {
    document: Parsed,
    #[cfg(any(unix, windows, target_os = "wasi"))]
    text_file: Option<std::fs::File>,
    #[cfg(not(target_arch = "wasm32"))]
    render_source: render::RenderSource,
}

enum Parsed {
    Bundled(Document),
    Eager(DjVuDocument),
}

impl Book {
    pub(super) fn open(source: Source<'_>) -> Result<Self, ConversionError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let allow_indirect = matches!(&source, Source::Path(_));
            let input = InputFile::open(source, "DjVu")?;
            let mut book = files::open(input.path(), allow_indirect)?;
            book.render_source.input = Arc::new(input);
            Ok(book)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let bytes = match source {
                #[cfg(any(unix, windows, target_os = "wasi"))]
                Source::Path(path) => return files::open(&path, true),
                #[cfg(not(any(unix, windows, target_os = "wasi")))]
                Source::Path(path) => {
                    Cow::Owned(std::fs::read(path).map_err(ConversionError::Read)?)
                }
                Source::Bytes(bytes) => Cow::Borrowed(bytes),
                Source::Reader(reader) => {
                    let mut bytes = Vec::new();
                    reader
                        .read_to_end(&mut bytes)
                        .map_err(ConversionError::Read)?;
                    Cow::Owned(bytes)
                }
            };
            let document = Parsed::parse(bytes, |_| {
                Err(invalid_document(
                    "Indirect DjVu requires a path to the index and its sibling files.",
                ))
            })?;
            Ok(Self {
                document,
                #[cfg(any(unix, windows, target_os = "wasi"))]
                text_file: None,
            })
        }
    }

    pub(super) fn page_count(&self) -> usize {
        self.document.inner().page_count()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn render_input(&mut self) -> Result<Arc<InputFile>, ConversionError> {
        self.render_source.input(self.document.inner())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn resolution(&self, index: usize) -> Result<(u32, u16), ConversionError> {
        let page = self
            .document
            .inner()
            .page(index)
            .map_err(invalid_document)?;
        Ok((u32::from(page.width().max(page.height())), page.dpi()))
    }

    pub(super) fn page_text(&mut self, index: usize) -> Result<Option<String>, DocError> {
        let page = self.document.inner().page(index)?;
        #[cfg(any(unix, windows, target_os = "wasi"))]
        if let Some(file) = &mut self.text_file {
            return files::page_text(file, page);
        }
        let layer = if matches!(self.document, Parsed::Bundled(_)) && self.page_count() > 1 {
            // The clone shares bundled bytes and drops its materialized chunks after this read.
            page.clone().text_layer_shared()?
        } else {
            let layer = page.text_layer_shared()?;
            page.evict_render_cache();
            layer
        };
        Ok(layer.map(|layer| Arc::unwrap_or_clone(layer).text))
    }
}

impl Parsed {
    fn parse(
        bytes: Cow<'_, [u8]>,
        open_indirect: impl FnOnce(&[u8]) -> Result<DjVuDocument, ConversionError>,
    ) -> Result<Self, ConversionError> {
        let form = iff::parse_form(&bytes).map_err(invalid_document)?;
        if form.form_type != *b"DJVM" {
            return DjVuDocument::parse(&bytes)
                .map(Self::Eager)
                .map_err(invalid_document);
        }
        let mut directories = form.chunks.iter().filter(|c| c.id == *b"DIRM");
        let dirm = directories
            .next()
            .ok_or_else(|| invalid_document("Missing DjVu directory."))?;
        if directories.next().is_some() {
            return Err(invalid_document("Multiple DjVu directories."));
        }
        let flags = dirm
            .data
            .first()
            .ok_or_else(|| invalid_document("Empty DjVu directory."))?;
        let version = flags & 0x7f;
        if version != 1 {
            return Err(ConversionError::UnsupportedVersion {
                component: "DjVu DIRM",
                found: version,
                supported: 1,
            });
        }
        if flags & 0x80 == 0 {
            return open_indirect(&bytes).map(Self::Eager);
        }
        let reordered = bundle::in_directory_order(&bytes, &form.chunks, dirm.data)?;
        Document::from_bytes(reordered.unwrap_or_else(|| bytes.into_owned()))
            .map(Self::Bundled)
            .map_err(invalid_document)
    }

    fn inner(&self) -> &DjVuDocument {
        match self {
            Self::Bundled(doc) => doc.inner(),
            Self::Eager(doc) => doc,
        }
    }
}

fn invalid_document(reason: impl std::fmt::Display) -> ConversionError {
    ConversionError::InvalidDocument(reason.to_string())
}
