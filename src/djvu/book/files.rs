use super::{Book, invalid_document};
use crate::ConversionError;
use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use djvu_rs::{ComponentId, ComponentResolveError, DjVuDocument};
use std::{
    cell::Cell,
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

pub(super) fn open(path: &Path) -> Result<Book, ConversionError> {
    let path = fs::canonicalize(path).map_err(|err| read_error(path, err))?;
    let (parent, name) = path
        .parent()
        .zip(path.file_name())
        .ok_or_else(|| read_error(&path, io::ErrorKind::IsADirectory.into()))?;
    let directory = Dir::open_ambient_dir(parent, ambient_authority())
        .map_err(|err| read_error(parent, err))?;
    let bytes = read_file(&directory, Path::new(name))?;
    Book::parse(bytes.into(), |index| open_indirect(index, &directory))
}

fn open_indirect(bytes: &[u8], directory: &Dir) -> Result<DjVuDocument, ConversionError> {
    let failure = Cell::new(None);
    let resolve = |id: &ComponentId| {
        read_file(directory, Path::new(&id.name)).map_err(|err| {
            failure.set(Some(err));
            ComponentResolveError::Missing {
                component: id.clone(),
            }
        })
    };
    DjVuDocument::parse_with_component_resolver(bytes, &resolve)
        .map_err(|err| failure.take().unwrap_or_else(|| invalid_document(err)))
}

#[derive(Debug, thiserror::Error)]
#[error("{path:?}: {source}")]
struct FileReadError {
    path: PathBuf,
    source: io::Error,
}

fn read_file(directory: &Dir, name: &Path) -> Result<Vec<u8>, ConversionError> {
    if name.file_name() != Some(name.as_os_str()) {
        return Err(invalid_document(format!(
            "Expected a filename in the DjVu index directory, got {name:?}."
        )));
    }
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No).nonblock(true);
    let mut file = directory
        .open_with(name, &options)
        .map_err(|err| read_error(name, err))?;
    if !file
        .metadata()
        .map_err(|err| read_error(name, err))?
        .is_file()
    {
        return Err(invalid_document(format!(
            "Expected a regular DjVu file, got {name:?}."
        )));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|err| read_error(name, err))?;
    Ok(bytes)
}

fn read_error(path: &Path, source: io::Error) -> ConversionError {
    ConversionError::Read(io::Error::new(
        source.kind(),
        FileReadError {
            path: path.into(),
            source,
        },
    ))
}
