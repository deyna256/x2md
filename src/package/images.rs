use super::{invalid, zip_error};
use crate::ConversionError;
use std::collections::HashMap;
use std::io::{self, ErrorKind, Read, Seek};
use zip::{ZipArchive, result::ZipError};

pub(crate) type SaveImage<'a> = dyn FnMut(&str, &mut dyn Read) -> io::Result<String> + 'a;

const PNG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const MAX_PNG_BYTES: u64 = 32 << 20;
const MAX_TOTAL_BYTES: u64 = 128 << 20;

pub(crate) struct Pngs<'a, 'callback> {
    save: &'a mut SaveImage<'callback>,
    exported: HashMap<String, String>,
    total: u64,
}

impl<'a, 'callback> Pngs<'a, 'callback> {
    pub(crate) fn new(save: &'a mut SaveImage<'callback>) -> Self {
        Self {
            save,
            exported: HashMap::new(),
            total: 0,
        }
    }

    pub(crate) fn export(
        &mut self,
        zip: &mut ZipArchive<impl Read + Seek>,
        format: &str,
        part: &str,
    ) -> Result<Option<String>, ConversionError> {
        if let Some(path) = self.exported.get(part) {
            return Ok(Some(path.clone()));
        }
        let entry_error = |e| zip_error(format, "PNG image", e);
        let mut entry = match zip.by_name(part) {
            Ok(entry) => entry,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(entry_error(error)),
        };
        let size = entry.size();
        if !(PNG.len() as u64..=MAX_PNG_BYTES).contains(&size)
            || self.total + size > MAX_TOTAL_BYTES
        {
            return Ok(None);
        }
        let mut signature = [0; PNG.len()];
        entry
            .read_exact(&mut signature)
            .map_err(|e| entry_error(e.into()))?;
        if &signature != PNG {
            return Ok(None);
        }

        let name = format!("image-{:03}.png", self.exported.len() + 1);
        // Include the signature we already read. Allow one extra byte to detect a bad ZIP size.
        let mut image = ImageReader {
            inner: signature.as_slice().chain(entry).take(size + 1),
            error: None,
        };
        let path = (self.save)(&name, &mut image);
        if let Some(error) = image.error {
            return Err(entry_error(error.into()));
        }
        let path = path.map_err(ConversionError::Write)?;
        let mut stream = image.inner;
        let remaining = stream.limit();
        if remaining > 1 {
            return Err(output_error(
                "The image callback did not read all PNG bytes.",
            ));
        }
        // Read through EOF so the ZIP reader checks its CRC even if the callback stopped at size.
        if remaining == 0
            || io::copy(&mut stream, &mut io::sink()).map_err(|e| entry_error(e.into()))? != 0
        {
            return Err(invalid(format!(
                "{format} PNG data exceeds its declared ZIP size."
            )));
        }
        if !relative_path(&path) {
            return Err(output_error(
                "The image callback must return a safe relative path.",
            ));
        }
        let path = path.replace('%', "%25");
        self.total += size;
        self.exported.insert(part.into(), path.clone());
        Ok(Some(path))
    }
}

struct ImageReader<R> {
    inner: R,
    error: Option<io::Error>,
}

impl<R: Read> Read for ImageReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.inner.read(buf) {
            Err(error) if error.kind() != ErrorKind::Interrupted => {
                // The callback can return errors from either the ZIP reader or its writer.
                let reported = io::Error::new(error.kind(), error.to_string());
                self.error.get_or_insert(error);
                Err(reported)
            }
            result => result,
        }
    }
}

fn output_error(message: &'static str) -> ConversionError {
    ConversionError::Write(io::Error::new(io::ErrorKind::InvalidInput, message))
}

pub(crate) fn relative_path(path: &str) -> bool {
    !path.contains(['\\', ':', '?', '#'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}
