// Poppler can expose Windows-1251 bytes as Latin-1. A long run is evidence
// for the page; short words on that same page need the same decoding.
pub(super) fn repair_text(text: &str) -> Option<String> {
    fn word(c: char) -> bool {
        c.is_ascii_alphabetic() || matches!(c, 'À'..='ÿ' | '¨' | '¸')
    }
    let evidence = text
        .split(|c| !word(c))
        .any(|s| s.chars().all(|c| matches!(c, 'À'..='ÿ' | '¨' | '¸')) && s.chars().count() >= 4);
    if !evidence {
        return None;
    }

    let mut repaired = String::with_capacity(text.len());
    let mut bytes = Vec::new();
    for line in text.trim_end().split_inclusive('\n') {
        // Short accented words on a Latin line are ambiguous.
        let has_latin = line.bytes().any(|b| b.is_ascii_alphabetic());
        for part in line.split_inclusive(|c| !word(c)) {
            let token = part.trim_end_matches(|c| !word(c));
            if matches!(token, "" | "×" | "÷")
                || token.bytes().any(|b| b.is_ascii_alphabetic())
                || (has_latin && token.chars().count() < 4)
            {
                repaired.push_str(token);
            } else {
                bytes.clear();
                bytes.extend(token.chars().map(|c| c as u8));
                repaired.push_str(
                    &encoding_rs::WINDOWS_1251
                        .decode_without_bom_handling_and_without_replacement(&bytes)?,
                );
            }
            for c in part[token.len()..].chars() {
                if ('\u{80}'..='\u{9f}').contains(&c) {
                    let byte = [c as u8];
                    repaired.push_str(
                        &encoding_rs::WINDOWS_1251
                            .decode_without_bom_handling_and_without_replacement(&byte)?,
                    );
                } else {
                    repaired.push(c);
                }
            }
        }
    }
    Some(repaired)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_short_words_only_with_page_evidence() {
        let source = "Глава\n• Ïðèâåò, ìèð!\nÓÄÊ 61(075.8)\nÁÁÊ 5ÿ73\nÈîä\nDéjà vu à Paris • café\n2 × 3 = 6 ÷ 1";
        let expected = "Глава\n• Привет, мир!\nУДК 61(075.8)\nББК 5я73\nИод\nDéjà vu à Paris • café\n2 × 3 = 6 ÷ 1";
        assert_eq!(repair_text(source).as_deref(), Some(expected));
        assert!(repair_text("Déjà vu\nÈîä").is_none());
    }
}
