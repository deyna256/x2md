use super::{Book, Parsed, invalid_document};
use crate::ConversionError;
use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt, OpenOptionsSyncExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use djvu_rs::{ComponentId, ComponentResolveError, DjVuDocument};
use std::{
    cell::{Cell, RefCell},
    fs,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

mod index;

pub(super) fn open(path: &Path, allow_indirect: bool) -> Result<Book, ConversionError> {
    let path = fs::canonicalize(path).map_err(|err| read_error(path, err))?;
    let (parent, name) = path
        .parent()
        .zip(path.file_name())
        .ok_or_else(|| read_error(&path, io::ErrorKind::IsADirectory.into()))?;
    let directory = Dir::open_ambient_dir(parent, ambient_authority())
        .map_err(|err| read_error(parent, err))?;
    let mut file = open_file(&directory, Path::new(name))?;
    let mut includes = Vec::new();
    let metadata = scan_file(&mut file, &path, None, &mut includes)?;
    #[cfg(not(target_arch = "wasm32"))]
    let mut indirect_index = None;
    let document = Parsed::parse(metadata.into(), |index| {
        if !allow_indirect {
            return Err(invalid_document(
                "Indirect DjVu requires a path to the index and its sibling files.",
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            indirect_index = Some(index.to_vec());
        }
        // One anonymous spool for indirect components avoids holding a descriptor per page.
        file = tempfile::tempfile().map_err(ConversionError::Read)?;
        open_indirect(index, &directory, &mut file, &mut includes)
    })?;
    Ok(Book {
        document,
        text_file: Some(file),
        #[cfg(not(target_arch = "wasm32"))]
        render_source: super::render::RenderSource::new(
            path,
            indirect_index.map(|index| (directory, index)),
            includes,
        ),
    })
}

fn open_indirect(
    bytes: &[u8],
    directory: &Dir,
    spool: &mut fs::File,
    includes: &mut Vec<Option<String>>,
) -> Result<DjVuDocument, ConversionError> {
    let failure = Cell::new(None);
    let spool = RefCell::new(spool);
    let includes = RefCell::new(includes);
    let resolve = |id: &ComponentId| {
        let name = Path::new(&id.name);
        open_file(directory, name)
            .and_then(|mut file| {
                scan_file(
                    &mut file,
                    name,
                    Some(*spool.borrow_mut()),
                    &mut includes.borrow_mut(),
                )
            })
            .map_err(|err| {
                failure.set(Some(err));
                ComponentResolveError::Missing {
                    component: id.clone(),
                }
            })
    };
    DjVuDocument::parse_with_component_resolver(bytes, &resolve)
        .map_err(|err| failure.take().unwrap_or_else(|| invalid_document(err)))
}

fn scan_file(
    file: &mut fs::File,
    name: &Path,
    spool: Option<&mut fs::File>,
    includes: &mut Vec<Option<String>>,
) -> Result<Vec<u8>, ConversionError> {
    index::scan(file, spool, includes).map_err(|err| match err {
        ConversionError::Read(source) => read_error(name, source),
        other => other,
    })
}

#[derive(Debug, thiserror::Error)]
#[error("{path:?}: {source}")]
struct FileReadError {
    path: PathBuf,
    source: io::Error,
}

pub(super) fn open_file(directory: &Dir, name: &Path) -> Result<fs::File, ConversionError> {
    if name.file_name() != Some(name.as_os_str()) {
        return Err(invalid_document(format!(
            "Expected a filename in the DjVu index directory, got {name:?}."
        )));
    }
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No).nonblock(true);
    let file = directory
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
    Ok(file.into_std())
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

pub(super) fn page_text(
    file: &mut fs::File,
    page: &djvu_rs::DjVuPage,
) -> Result<Option<String>, djvu_rs::DocError> {
    // The index contains only descriptors constructed by scan, in original chunk order.
    let (compressed, descriptor) = if let Some(bytes) = page.raw_chunk(b"TXTz") {
        (true, bytes)
    } else if let Some(bytes) = page.raw_chunk(b"TXTa") {
        (false, bytes)
    } else {
        return Ok(None);
    };
    let position = u64::from_be_bytes(descriptor[..8].try_into().unwrap());
    let length = u32::from_be_bytes(descriptor[8..].try_into().unwrap());
    if length == 0 {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(position))?;
    let mut bytes = Vec::new();
    (&mut *file)
        .take(u64::from(length))
        .read_to_end(&mut bytes)?;
    if bytes.len() != length as usize {
        return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
    }
    if compressed {
        bytes = djvu_rs::bzz::bzz_decode(&bytes)?;
    }
    Ok(Some(
        djvu_rs::text::parse_text_layer(&bytes, page.height().into())?.text,
    ))
}
