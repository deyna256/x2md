use super::book::Book;
use crate::{
    ConversionError, MarkdownChunk,
    error::temporary_error,
    ocr::{OcrImage, PreparedPage, checked},
};
use image::{ColorType, ImageDecoder, codecs::pnm::PnmDecoder};
use std::{
    fs::File,
    io::{BufReader, Seek},
    path::Path,
    process::Command,
};

const EDGE: u32 = 2200;

pub(super) fn prepare_page(
    book: &mut Book,
    number: usize,
    chunk: MarkdownChunk,
) -> Result<PreparedPage, ConversionError> {
    let (long_edge, source_dpi) = book.resolution(number - 1)?;
    let dpi = ((u64::from(source_dpi) * u64::from(EDGE) + u64::from(long_edge) / 2)
        / u64::from(long_edge.max(1)))
    .clamp(1, u64::from(u32::MAX)) as u32;
    let input = book.render_input()?;
    Ok(PreparedPage::render(
        chunk,
        "DjVu",
        super::text::markdown,
        move |_| {
            let image = visible_image(input.path(), number)?;
            Ok((
                "djvulibre",
                image.map(|file| OcrImage {
                    file,
                    dpi: Some(dpi),
                }),
            ))
        },
    ))
}

fn visible_image(path: &Path, number: usize) -> Result<Option<File>, ConversionError> {
    let mut image = tempfile::tempfile().map_err(|e| temporary_error("DjVu", e))?;
    checked(
        Command::new("ddjvu")
            .args([
                "-format=pgm",
                &format!("-page={number}"),
                &format!("-size={EDGE}x{EDGE}"),
            ])
            .arg(path)
            .stdout(image.try_clone().map_err(|e| temporary_error("DjVu", e))?),
        "DjVu",
        number,
    )?;
    image.rewind().map_err(|e| temporary_error("DjVu", e))?;
    let blank = is_blank(&mut image).map_err(|e| {
        ConversionError::BackendFailed(format!("Invalid ddjvu image on DjVu page {number}: {e}"))
    })?;
    image.rewind().map_err(|e| temporary_error("DjVu", e))?;
    Ok((!blank).then_some(image))
}

fn is_blank(image: &mut File) -> Result<bool, Box<dyn std::error::Error>> {
    if image.metadata()?.len() > u64::from(EDGE) * u64::from(EDGE) + 1024 {
        return Err("image exceeds the raster size limit".into());
    }
    let decoder = PnmDecoder::new(BufReader::new(image))?;
    let (width, height) = decoder.dimensions();
    if !(1..=EDGE).contains(&width)
        || !(1..=EDGE).contains(&height)
        || decoder.color_type() != ColorType::L8
    {
        return Err("expected a bounded 8-bit grayscale image".into());
    }
    let mut pixels = vec![0; decoder.total_bytes() as usize];
    decoder.read_image(&mut pixels)?;
    Ok(pixels.iter().all(|&pixel| pixel == 255))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn validates_pgm_before_allocating_and_distinguishes_white_from_visible_pixels() {
        for (data, blank) in [
            (b"P5\n2 1\n255\n\xff\xff".as_slice(), true),
            (b"P5\n2 1\n255\n\xff\xfe".as_slice(), false),
        ] {
            let mut file = tempfile::tempfile().unwrap();
            file.write_all(data).unwrap();
            file.rewind().unwrap();
            assert_eq!(is_blank(&mut file).unwrap(), blank);
        }
        for data in [
            b"P5\n2201 1\n255\n".as_slice(),
            b"P5\n2 1\n255\n\xff".as_slice(),
            b"P5\n1 1\n65535\n\xff\xff".as_slice(),
            b"P6\n1 1\n255\n\xff\xff\xff".as_slice(),
        ] {
            let mut file = tempfile::tempfile().unwrap();
            file.write_all(data).unwrap();
            file.rewind().unwrap();
            assert!(is_blank(&mut file).is_err());
        }
        let mut file = tempfile::tempfile().unwrap();
        file.set_len(u64::from(EDGE).pow(2) + 1025).unwrap();
        assert!(is_blank(&mut file).is_err());
    }
}
