//! Build a text-only index for djvu-rs. Keep the page headers and directory it
//! validates, replacing text payloads with file ranges and seeking over the artwork.
use super::invalid_document;
use crate::ConversionError;
use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
    ops::Range,
};

fn truncated() -> ConversionError {
    invalid_document("Truncated DjVu FORM or chunk.")
}

pub(super) fn scan(
    input: &mut (impl Read + Seek),
    mut spool: Option<&mut File>,
    includes: &mut Vec<Option<String>>,
) -> Result<Vec<u8>, ConversionError> {
    let size = input
        .seek(SeekFrom::End(0))
        .map_err(ConversionError::Read)?;
    input.rewind().map_err(ConversionError::Read)?;
    if size < 16 {
        return Err(truncated());
    }
    let mut reader = BufReader::new(input);
    let mut header = [0; 12];
    reader
        .read_exact(&mut header)
        .map_err(ConversionError::Read)?;
    if &header[..8] != b"AT&TFORM" {
        return Err(invalid_document("Missing DjVu FORM header."));
    }
    let end = 12 + u64::from(u32::from_be_bytes(header[8..].try_into().unwrap()));
    if end > size {
        return Err(truncated());
    }
    let mut output = header.to_vec();
    form(
        &mut reader,
        12..end,
        &mut output,
        &mut spool,
        includes,
        true,
    )?;
    Ok(output)
}

fn form(
    input: &mut (impl Read + Seek),
    range: Range<u64>,
    out: &mut Vec<u8>,
    spool: &mut Option<&mut File>,
    includes: &mut Vec<Option<String>>,
    root: bool,
) -> Result<(), ConversionError> {
    if range.end - range.start < 4 {
        return Err(truncated());
    }
    let length_field = out.len() - 4;
    let mut kind = [0; 4];
    input.read_exact(&mut kind).map_err(ConversionError::Read)?;
    out.extend(kind);
    let catalog = root && &kind == b"DJVM";
    let mut components = HashMap::new();
    let mut directory = None;
    let mut pos = range.start + 4;
    while pos + 8 <= range.end {
        input
            .seek(SeekFrom::Start(pos))
            .map_err(ConversionError::Read)?;
        let mut header = [0; 8];
        input
            .read_exact(&mut header)
            .map_err(ConversionError::Read)?;
        let len = u32::from_be_bytes(header[4..].try_into().unwrap());
        let start = pos + 8;
        let end = start + u64::from(len);
        if end > range.end {
            return Err(truncated());
        }
        let id = &header[..4];
        let at = out.len();
        out.extend(header);
        match id {
            b"FORM" if catalog => {
                components.insert(pos, at);
                form(input, start..end, out, spool, includes, false)?;
            }
            b"DIRM" if catalog => {
                if directory.is_some() {
                    return Err(invalid_document("Multiple DjVu directories."));
                }
                copy(input, len, out)?;
                directory = Some(at + 8..out.len());
            }
            b"TXTa" | b"TXTz" => {
                let offset = if let Some(file) = spool {
                    let offset = file.stream_position().map_err(ConversionError::Read)?;
                    copy(input, len, *file)?;
                    offset
                } else {
                    start
                };
                out.extend(offset.to_be_bytes());
                out.extend(len.to_be_bytes());
            }
            b"INCL" => {
                let mut name = Vec::new();
                input
                    .take(u64::from(len.min(4096)))
                    .read_to_end(&mut name)
                    .map_err(ConversionError::Read)?;
                includes.push(
                    (len <= 4096)
                        .then(|| String::from_utf8(name).ok())
                        .flatten(),
                );
                out.truncate(at);
            }
            b"NAVM" if catalog => copy(input, len, out)?,
            b"INFO" => copy(input, len.min(10), out)?,
            b"PM44" | b"BM44" => copy(input, len.min(9), out)?,
            _ if matches!(&kind, b"PM44" | b"BM44") => {} // retain IDs for legacy page validation
            _ => {
                out.truncate(at);
            }
        }
        if out.len() > at {
            let kept = u32::try_from(out.len() - at - 8).map_err(invalid_document)?;
            out[at + 4..at + 8].copy_from_slice(&kept.to_be_bytes());
            if kept % 2 == 1 {
                out.push(0);
            }
        }
        pos = end + u64::from(len % 2);
    }
    if let Some(directory) = directory {
        relocate_directory(&mut out[directory], &components)?;
    }
    let kept = u32::try_from(out.len() - length_field - 4).map_err(invalid_document)?;
    out[length_field..length_field + 4].copy_from_slice(&kept.to_be_bytes());
    Ok(())
}

fn copy(
    input: &mut impl Read,
    length: u32,
    output: &mut impl io::Write,
) -> Result<(), ConversionError> {
    let copied = io::copy(&mut input.take(length.into()), output).map_err(ConversionError::Read)?;
    if copied != u64::from(length) {
        return Err(truncated());
    }
    Ok(())
}

// DIRM offsets point to the original FORM headers. Preserve that mapping in
// the compact index so the normal parser can validate and restore page order.
fn relocate_directory(
    data: &mut [u8],
    components: &HashMap<u64, usize>,
) -> Result<(), ConversionError> {
    let [0x81, rest @ ..] = data else {
        return Ok(()); // Parsed handles unsupported versions and indirect catalogs.
    };
    let bad = || invalid_document("Invalid DjVu component offset table.");
    let (count, rest) = rest.split_at_mut_checked(2).ok_or_else(bad)?;
    let count = usize::from(u16::from_be_bytes(count.try_into().unwrap()));
    let offsets = rest.get_mut(..count * 4).ok_or_else(bad)?;
    for field in offsets.as_chunks_mut::<4>().0 {
        let original = u32::from_be_bytes(*field);
        let mapped = *components.get(&u64::from(original)).ok_or_else(bad)?;
        *field = u32::try_from(mapped).map_err(|_| bad())?.to_be_bytes();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// Count physical reads from a sparse file with an irrelevant 16 MiB chunk;
    /// indexing must seek across that payload even when an OCR layer follows it.
    #[test]
    fn index_skips_image_bytes() {
        struct Counted {
            file: File,
            read: usize,
        }
        impl Read for Counted {
            fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
                let n = self.file.read(bytes)?;
                self.read += n;
                Ok(n)
            }
        }
        impl Seek for Counted {
            fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
                self.file.seek(position)
            }
        }
        let page = include_bytes!("../../../../tests/fixtures/djvu/indirect/last.djvu");
        let image_size = 16u32 << 20;
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(&page[..8]).unwrap();
        file.write_all(&(page.len() as u32 - 12 + image_size + 8).to_be_bytes())
            .unwrap();
        file.write_all(b"DJVUBGjp").unwrap();
        file.write_all(&image_size.to_be_bytes()).unwrap();
        file.seek_relative(image_size.into()).unwrap();
        file.write_all(&page[16..]).unwrap();
        let mut input = Counted { file, read: 0 };
        let index = scan(&mut input, None, &mut Vec::new()).unwrap();
        assert!(index.windows(4).any(|tag| tag == b"TXTz"));
        assert!(input.read < 64 * 1024, "read {} bytes", input.read);
    }
}
