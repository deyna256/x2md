use encoding_rs::{WINDOWS_1251, mem};
use pdf_oxide::{
    PdfDocument,
    extractors::TextExtractor,
    fonts::{Encoding, FontInfo},
};
use std::sync::Arc;
use ttf_parser::{RawFace, Tag, os2};

pub(super) enum Mapping {
    WinAnsi,
    Recovered(String),
}

pub(super) fn detect(doc: &PdfDocument, index: usize, text: &str) -> Option<Mapping> {
    if text.is_ascii() || !mem::is_str_latin1(text) {
        return None;
    }
    let font = non_ascii_font(doc, index)?;
    if font.to_unicode.is_none()
        && matches!(&font.encoding, Encoding::Standard(name) if name == "WinAnsiEncoding")
    {
        return Some(Mapping::WinAnsi);
    }
    if font.subtype != "TrueType" || text.contains("](") || text.contains('`') {
        return None;
    }
    let allowed = cyrillic_subset(&font)?;
    let bytes = mem::encode_latin1_lossy(text);
    if bytes.iter().any(|&b| !b.is_ascii() && !allowed[b as usize]) {
        return None;
    }
    let decoded = WINDOWS_1251.decode_without_bom_handling_and_without_replacement(&bytes)?;
    Some(Mapping::Recovered(decoded.into_owned()))
}

// Markdown loses font boundaries. Other fonts are safe only for ASCII spans.
fn non_ascii_font(doc: &PdfDocument, index: usize) -> Option<Arc<FontInfo>> {
    let page = doc.get_page(index).ok()?;
    let resources = doc.resolve_object(page.as_dict()?.get("Resources")?).ok()?;
    let dict = resources.as_dict()?;
    if dict.contains_key("XObject") {
        return None;
    }
    let count = doc.resolve_object(dict.get("Font")?).ok()?.as_dict()?.len();
    let mut extractor = TextExtractor::new();
    doc.load_fonts_public(&resources, &mut extractor).ok()?;
    let fonts = extractor.get_font_set();
    if fonts.len() != count {
        return None;
    }
    if let [(_, font)] = fonts.as_slice() {
        return Some(font.clone());
    }
    let spans = doc.extract_spans(index).ok()?;
    let mut names = spans
        .iter()
        .filter(|s| !s.text.is_ascii())
        .map(|s| &s.font_name);
    let name = names.next()?;
    if names.any(|other| other != name) {
        return None;
    }
    let mut matches = fonts.into_iter().filter(|(_, f)| f.base_font == *name);
    let (_, font) = matches.next()?;
    matches.next().is_none().then_some(font)
}

fn cyrillic_subset(font: &FontInfo) -> Option<[bool; 256]> {
    let face = RawFace::parse(font.embedded_font_data.as_ref()?, 0).ok()?;
    let os = face.table(Tag::from_bytes(b"OS/2"))?;
    // Only Basic Latin and Cyrillic. Latin-1 would make recovery ambiguous.
    if os2::Table::parse(os)?.unicode_ranges().0 != (1 | 1 << 9) {
        return None;
    }
    let map = font.to_unicode.as_ref()?.get()?;
    if map.code_width != 1 || map.len() > 256 {
        return None;
    }
    let mut allowed = [false; 256];
    let mut bytes = Vec::with_capacity(map.len());
    for code in 0..=255 {
        let Some(value) = map.get(&code) else {
            continue;
        };
        let mut chars = value.chars();
        let byte = u8::try_from(chars.next()? as u32).ok()?;
        if chars.next().is_some() || allowed[byte as usize] {
            return None;
        }
        allowed[byte as usize] = true;
        bytes.push(byte);
    }
    if bytes.len() != map.len() {
        return None;
    }
    let decoded = WINDOWS_1251.decode_without_bom_handling_and_without_replacement(&bytes)?;
    if !decoded
        .chars()
        .all(|c| matches!(c, ' '..='~' | 'А'..='я' | 'Ё' | 'ё'))
    {
        return None;
    }
    // OS/2 usFirstCharIndex and usLastCharIndex must agree with the decoded map.
    let first = decoded.encode_utf16().min()?;
    let last = decoded.encode_utf16().max()?;
    (os.get(64..66)? == first.to_be_bytes() && os.get(66..68)? == last.to_be_bytes())
        .then_some(allowed)
}
