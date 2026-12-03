use crate::{ConversionError, Source, error::temporary_error};
use std::{
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::{NamedTempFile, TempDir, TempPath};

// External renderers need random access. Keep a stable filename for a borrowed stream
// without holding the document in memory or copying path inputs.
pub(crate) enum InputFile {
    Path(PathBuf),
    Staged(TempPath),
    StagedDirectory {
        index: TempPath,
        _directory: TempDir,
    },
}

impl InputFile {
    pub(crate) fn open(source: Source<'_>, format: &str) -> Result<Self, ConversionError> {
        match source {
            Source::Path(path) => Ok(Self::Path(
                path.canonicalize().map_err(ConversionError::Read)?,
            )),
            Source::Bytes(mut bytes) => Self::stage(&mut bytes, format),
            Source::Reader(reader) => Self::stage(reader, format),
        }
    }

    fn stage(reader: &mut dyn Read, format: &str) -> Result<Self, ConversionError> {
        let mut file = BufWriter::new(
            NamedTempFile::with_suffix(format!(".{}", format.to_lowercase()))
                .map_err(|e| temporary_error(format, e))?,
        );
        copy(reader, &mut file, format)?;
        let file = file
            .into_inner()
            .map_err(|e| temporary_error(format, e.into_error()))?;
        Ok(Self::Staged(file.into_temp_path()))
    }

    pub(crate) fn path(&self) -> &Path {
        match self {
            Self::Path(path) => path,
            Self::Staged(path) => path,
            Self::StagedDirectory { index, .. } => index,
        }
    }
}

pub(crate) fn copy(
    reader: &mut (impl Read + ?Sized),
    output: &mut impl Write,
    format: &str,
) -> Result<(), ConversionError> {
    let mut buffer = [0; 8192];
    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(ConversionError::Read(e)),
        };
        output
            .write_all(&buffer[..read])
            .map_err(|e| temporary_error(format, e))?;
    }
    Ok(())
}
