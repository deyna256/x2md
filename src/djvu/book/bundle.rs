use crate::ConversionError;
use djvu_rs::iff::IffChunk;
use std::collections::HashMap;

// djvu-rs 0.46 pairs DIRM entries with FORMs in physical order.
pub(super) fn in_directory_order(
    bytes: &[u8],
    chunks: &[IffChunk<'_>],
    dirm: &[u8],
) -> Result<Option<Vec<u8>>, ConversionError> {
    let invalid =
        || ConversionError::InvalidDocument("Invalid DjVu component offset table.".into());
    let [_, hi, lo, rest @ ..] = dirm else {
        return Err(invalid());
    };
    let count = usize::from(u16::from_be_bytes([*hi, *lo]));
    let table = rest.get(..count * 4).ok_or_else(invalid)?;
    let offsets = table
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_be_bytes(*b) as usize);
    // parse_form borrows each payload from bytes, just after its 8-byte chunk header.
    let start = |data: &[u8]| data.as_ptr().addr() - bytes.as_ptr().addr() - 8;
    let forms = chunks.iter().filter(|c| c.id == *b"FORM");
    if offsets.clone().eq(forms.clone().map(|c| start(c.data))) {
        return Ok(None);
    }

    let mut by_offset: HashMap<_, _> = forms.map(|c| (start(c.data), c.data)).collect();
    if by_offset.len() != count {
        return Err(invalid());
    }
    let mut ordered = Vec::with_capacity(bytes.len());
    ordered.extend_from_slice(&bytes[..16]); // AT&T, FORM header, DJVM
    let append = |out: &mut Vec<u8>, data: &[u8]| {
        let from = start(data);
        out.extend_from_slice(&bytes[from..from + 8 + data.len()]);
        if !out.len().is_multiple_of(2) {
            out.push(0);
        }
    };
    let table_start = ordered.len() + 8 + 3; // DIRM header, flags and component count
    append(&mut ordered, dirm);
    for c in chunks
        .iter()
        .filter(|c| c.id != *b"DIRM" && c.id != *b"FORM")
    {
        append(&mut ordered, c.data);
    }
    for (index, offset) in offsets.enumerate() {
        let component = by_offset.remove(&offset).ok_or_else(invalid)?;
        let position = u32::try_from(ordered.len()).map_err(|_| invalid())?;
        let field = table_start + index * 4;
        ordered[field..field + 4].copy_from_slice(&position.to_be_bytes());
        append(&mut ordered, component);
    }
    let form_len = u32::try_from(ordered.len() - 12).map_err(|_| invalid())?;
    ordered[8..12].copy_from_slice(&form_len.to_be_bytes());
    Ok(Some(ordered))
}
