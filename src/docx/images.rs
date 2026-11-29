use super::{PACKAGE_R, SaveImage, invalid, zip_error};
use crate::ConversionError;
use roxmltree::Document;
use std::collections::HashMap;
use std::io::{self, ErrorKind, Read, Seek};
use zip::{ZipArchive, result::ZipError};

pub(super) type ExportImage<'a> = dyn FnMut(&str) -> Result<Option<String>, ConversionError> + 'a;

const PNG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const MAX_PNG_BYTES: u64 = 32 << 20;
const MAX_TOTAL_BYTES: u64 = 128 << 20;

pub(super) fn exporter<'a>(
    zip: &'a mut ZipArchive<impl Read + Seek + 'a>,
    rels: Option<&'a Document<'_>>,
    save: &'a mut SaveImage<'_>,
) -> impl FnMut(&str) -> Result<Option<String>, ConversionError> + 'a {
    let targets: HashMap<_, _> = rels
        .into_iter()
        .flat_map(|doc| doc.root_element().children())
        .filter(|n| {
            n.has_tag_name((PACKAGE_R, "Relationship"))
                && matches!(n.attribute("TargetMode"), None | Some("Internal"))
                && n.attribute("Type").is_some_and(|t| t.ends_with("/image"))
        })
        .filter_map(|n| Some((n.attribute("Id")?, png_part(n.attribute("Target")?)?)))
        .collect();
    let mut exported: HashMap<&str, String> = HashMap::new();
    let mut total = 0;

    move |id| {
        let Some(&part) = targets.get(id) else {
            return Ok(None);
        };
        if let Some(path) = exported.get(part) {
            return Ok(Some(path.clone()));
        }
        let mut entry = match zip.by_name(&format!("word/{part}")) {
            Ok(entry) => entry,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(zip_error("PNG image", error)),
        };
        let size = entry.size();
        if !(PNG.len() as u64..=MAX_PNG_BYTES).contains(&size) || total + size > MAX_TOTAL_BYTES {
            return Ok(None);
        }
        let mut signature = [0; PNG.len()];
        entry
            .read_exact(&mut signature)
            .map_err(|e| zip_error("PNG image", e.into()))?;
        if &signature != PNG {
            return Ok(None);
        }

        let name = format!("image-{:03}.png", exported.len() + 1);
        // Include the signature we already read. Allow one extra byte to detect a bad ZIP size.
        let mut image = ImageReader {
            inner: signature.as_slice().chain(entry).take(size + 1),
            error: None,
        };
        let path = save(&name, &mut image);
        if let Some(error) = image.error {
            return Err(zip_error("PNG image", error.into()));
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
            || io::copy(&mut stream, &mut io::sink())
                .map_err(|e| zip_error("PNG image", e.into()))?
                != 0
        {
            return Err(invalid("DOCX PNG data exceeds its declared ZIP size."));
        }
        if !relative_path(&path) {
            return Err(output_error(
                "The image callback must return a safe relative path.",
            ));
        }
        let path = path.replace('%', "%25");
        total += size;
        exported.insert(part, path.clone());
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

fn png_part(target: &str) -> Option<&str> {
    // shortcut: Read standard Word media paths; resolve other package paths when needed.
    let target = target
        .strip_prefix("/word/")
        .or_else(|| target.strip_prefix("./"))
        .unwrap_or(target);
    let name = target.strip_prefix("media/")?;
    let (_, ext) = name.rsplit_once('.')?;
    (relative_path(target) && ext.eq_ignore_ascii_case("png")).then_some(target)
}

fn relative_path(path: &str) -> bool {
    !path.contains(['\\', ':', '?', '#'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}
