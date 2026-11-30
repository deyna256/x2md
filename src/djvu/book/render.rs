use super::{files::open_file, invalid_document};
use crate::{
    ConversionError,
    error::temporary_error,
    input::{InputFile, copy},
};
use cap_std::fs::Dir;
use djvu_rs::DjVuDocument;
use std::{
    collections::HashSet,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::{NamedTempFile, TempDir, TempPath};

pub(super) struct RenderSource {
    pub input: InputFile,
    indirect: Option<(Dir, Vec<u8>)>,
    includes: Vec<Option<String>>,
    prepared: Option<(TempDir, TempPath)>,
    validated: bool,
}

impl RenderSource {
    pub fn new(
        path: PathBuf,
        indirect: Option<(Dir, Vec<u8>)>,
        includes: Vec<Option<String>>,
    ) -> Self {
        Self {
            input: InputFile::Path(path),
            indirect,
            includes,
            prepared: None,
            validated: false,
        }
    }

    pub fn path(&mut self, document: &DjVuDocument) -> Result<&Path, ConversionError> {
        if !self.validated {
            let components = document.component_directory().map_err(invalid_document)?;
            let names: HashSet<_> = components
                .iter()
                .map(|component| component.id.as_str())
                .collect();
            for name in &self.includes {
                let name = name
                    .as_deref()
                    .ok_or_else(|| invalid_document("Invalid DjVu INCL name."))?
                    .trim_end_matches(|c: char| c == '\0' || c.is_ascii_whitespace());
                if Path::new(name).file_name() != Some(name.as_ref()) || !names.contains(name) {
                    return Err(invalid_document(
                        "DjVu INCL must name a component in the document directory.",
                    ));
                }
            }
            if let Some((directory, index)) = &self.indirect {
                // External rendering only sees private regular files opened through the validated directory.
                let staged = tempfile::tempdir().map_err(|e| temporary_error("DjVu", e))?;
                for component in components {
                    let mut source = open_file(directory, Path::new(&component.id))?;
                    let mut target = File::create(staged.path().join(&component.id))
                        .map_err(|e| temporary_error("DjVu", e))?;
                    copy(&mut source, &mut target, "DjVu")?;
                }
                let mut file =
                    NamedTempFile::new_in(staged.path()).map_err(|e| temporary_error("DjVu", e))?;
                file.write_all(index)
                    .map_err(|e| temporary_error("DjVu", e))?;
                self.prepared = Some((staged, file.into_temp_path()));
            }
            self.validated = true;
        }
        Ok(self
            .prepared
            .as_ref()
            .map_or_else(|| self.input.path(), |(_, path)| path.as_ref()))
    }
}

#[cfg(test)]
mod tests {
    use crate::{Source, djvu::book::Book};

    #[test]
    fn dropping_a_book_removes_its_staged_stream() {
        let book = Book::open(Source::Bytes(include_bytes!(
            "../../../tests/fixtures/djvu/scan-first.djvu"
        )))
        .unwrap();
        let path = book.render_source.input.path().to_path_buf();
        assert!(path.exists());
        drop(book);
        assert!(!path.exists());
    }

    #[test]
    fn indirect_staging_is_lazy_private_and_removed_on_drop() {
        let source = tempfile::tempdir().unwrap();
        let scan = include_bytes!("../../../tests/fixtures/djvu/scan-first.djvu");
        let index =
            djvu_rs::djvm::create_indirect_with_components(&[("index.djvu", scan)]).unwrap();
        std::fs::write(source.path().join("index.djvu"), scan).unwrap();
        let path = source.path().join("book.djvu");
        std::fs::write(&path, index).unwrap();
        let mut book = Book::open(Source::from(path)).unwrap();
        assert!(book.render_source.prepared.is_none());
        let staged = book.render_path().unwrap().to_path_buf();
        let parent = staged.parent().unwrap().to_path_buf();
        assert_ne!(parent, source.path());
        assert_eq!(std::fs::read(parent.join("index.djvu")).unwrap(), scan);
        assert_eq!(book.render_path().unwrap(), staged);
        drop(book);
        assert!(!parent.exists());
        assert!(source.path().join("index.djvu").exists());
    }
}
