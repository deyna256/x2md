//! Bounded previews for simple, unrotated PDF images.
use flate2::read::ZlibDecoder;
use jpeg_decoder::{CodingProcess, Decoder};
use pdf_oxide::{PdfDocument, PdfImageHandle, object::Object};
use std::io::Read;

const EDGE: usize = 1024;

pub(super) struct Thumbnail {
    pub width: usize,
    pub pixels: Vec<u8>,
}

pub(super) fn read(
    doc: &PdfDocument,
    index: usize,
    image: &PdfImageHandle<'_>,
) -> Option<Thumbnail> {
    let (w, h) = (image.width as usize, image.height as usize);
    if image.is_inline
        || image.rotation_degrees != 0.
        || image.bits_per_component != 8
        || image.byte_size_compressed > 8 * 1024 * 1024
        || w.min(h) == 0
        || w.max(h) > EDGE * 8
    {
        return None;
    }
    // Handles omit DecodeParms. Only a single direct image resource can be
    // matched unambiguously without interpreting the page content stream.
    let page = doc.get_page(index).ok()?;
    let resources = doc.resolve_object(page.as_dict()?.get("Resources")?).ok()?;
    let objects = doc
        .resolve_object(resources.as_dict()?.get("XObject")?)
        .ok()?;
    let dict = objects.as_dict()?;
    if dict.len() != 1 {
        return None;
    }
    let Object::Stream { dict, data } = doc.resolve_object(dict.values().next()?).ok()? else {
        return None;
    };
    if dict.get("Subtype")?.as_name()? != "Image"
        || ["DecodeParms", "Decode", "Mask", "SMask", "ImageMask"]
            .iter()
            .any(|key| dict.contains_key(*key))
    {
        return None;
    }
    let channels = match dict.get("ColorSpace")?.as_name()? {
        "DeviceGray" => 1,
        "DeviceRGB" => 3,
        _ => return None,
    };
    let step = w.max(h).div_ceil(EDGE).next_power_of_two();
    match dict.get("Filter")?.as_name()? {
        "DCTDecode" => jpeg(&data, w, h, channels, step),
        "FlateDecode" => flate(&data, w, h, channels, step),
        _ => None,
    }
}

fn jpeg(data: &[u8], w: usize, h: usize, channels: usize, step: usize) -> Option<Thumbnail> {
    let mut decoder = Decoder::new(data);
    decoder.read_info().ok()?;
    let info = decoder.info()?;
    // Progressive JPEG retains full-size coefficient buffers even when scaled.
    if info.coding_process != CodingProcess::DctSequential
        || usize::from(info.width) != w
        || usize::from(info.height) != h
        || info.pixel_format.pixel_bytes() != channels
    {
        return None;
    }
    decoder.set_max_decoding_buffer_size(EDGE * EDGE * channels);
    let (width, height) = decoder
        .scale(w.div_ceil(step) as u16, h.div_ceil(step) as u16)
        .ok()?;
    if usize::from(width.max(height)) > EDGE {
        return None;
    }
    let bytes = decoder.decode().ok()?;
    let pixels = if channels == 1 {
        bytes
    } else {
        luma(&bytes).collect()
    };
    Some(Thumbnail {
        width: width.into(),
        pixels,
    })
}

fn luma(rgb: &[u8]) -> impl Iterator<Item = u8> {
    let (pixels, _) = rgb.as_chunks::<3>();
    pixels
        .iter()
        .map(|&[r, g, b]| ((77 * u16::from(r) + 150 * u16::from(g) + 29 * u16::from(b)) >> 8) as u8)
}

fn flate(data: &[u8], w: usize, h: usize, channels: usize, step: usize) -> Option<Thumbnail> {
    let mut decoder = ZlibDecoder::new(data);
    let width = w.div_ceil(step);
    let mut pixels = Vec::with_capacity(width * h.div_ceil(step));
    let mut row = vec![0; w * channels];
    let mut sums = vec![0u32; width];
    for y in 0..h {
        decoder.read_exact(&mut row).ok()?;
        for (sum, group) in sums.iter_mut().zip(row.chunks(step * channels)) {
            *sum += if channels == 1 {
                group.iter().copied().map(u32::from).sum::<u32>()
            } else {
                luma(group).map(u32::from).sum()
            };
        }
        if (y + 1) % step == 0 || y + 1 == h {
            for (x, sum) in sums.iter_mut().enumerate() {
                let count = (y % step + 1) * step.min(w - x * step);
                pixels.push((*sum / count as u32) as u8);
                *sum = 0;
            }
        }
    }
    if decoder.read(&mut [0]).ok()? != 0 {
        return None;
    }
    Some(Thumbnail { width, pixels })
}
