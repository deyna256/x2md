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
    sync::Arc,
};
use tempfile::NamedTempFile;

pub(super) struct RenderSource {
    pub input: Arc<InputFile>,
    indirect: Option<(Dir, Vec<u8>)>,
    includes: Vec<Option<String>>,
    validated: bool,
}

impl RenderSource {
    pub fn new(
        path: PathBuf,
        indirect: Option<(Dir, Vec<u8>)>,
        includes: Vec<Option<String>>,
    ) -> Self {
        Self {
            input: Arc::new(InputFile::Path(path)),
            indirect,
            includes,
            validated: false,
        }
    }

    pub fn input(&mut self, document: &DjVuDocument) -> Result<Arc<InputFile>, ConversionError> {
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
                self.input = Arc::new(InputFile::StagedDirectory {
                    index: file.into_temp_path(),
                    _directory: staged,
                });
            }
            self.validated = true;
        }
        Ok(Arc::clone(&self.input))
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
        assert!(!book.render_source.validated);
        let render_input = book.render_input().unwrap();
        let staged = render_input.path();
        let parent = staged.parent().unwrap().to_path_buf();
        assert_ne!(parent, source.path());
        assert_eq!(std::fs::read(parent.join("index.djvu")).unwrap(), scan);
        assert_eq!(book.render_input().unwrap().path(), staged);
        drop(book);
        assert!(staged.exists());
        drop(render_input);
        assert!(!parent.exists());
        assert!(source.path().join("index.djvu").exists());
    }
}
