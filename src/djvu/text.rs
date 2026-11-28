use std::collections::HashSet;

pub(super) fn markdown(text: String, after_text: bool) -> String {
    let boundaries = ['\0', '\u{000b}', '\u{000c}', '\u{001d}', '\u{001f}'];
    if !after_text && text.trim().len() == text.len() && !text.contains(boundaries) {
        return repair_breaks(text);
    }
    let mut markdown = String::with_capacity(text.len() + 2);
    for paragraph in text.split(boundaries) {
        let paragraph = paragraph.trim();
        if !paragraph.is_empty() {
            if after_text || !markdown.is_empty() {
                markdown.push_str("\n\n");
            }
            markdown.push_str(paragraph);
        }
    }
    repair_breaks(markdown)
}

const MATH_OPERATORS: &[char] = &[
    '=', '+', '-', '*', '/', '<', '>', '≤', '≥', '≠', '≈', '×', '÷', '−',
];

// Only join a break when the same page supplies an intact spelling.
fn repair_breaks(text: String) -> String {
    let mut words: Option<HashSet<String>> = None;
    let mut output = String::new();
    let mut start = 0;
    for (pos, _) in text.match_indices('-') {
        let tail = &text[pos + 1..];
        let next = tail.trim_start_matches([' ', '\t', '\r', '\n']);
        let gap = &tail[..tail.len() - next.len()];
        let line_break = gap.trim_matches([' ', '\t']);
        if gap.is_empty() || !matches!(line_break, "" | "\r" | "\n" | "\r\n") {
            continue;
        }
        let separator = |c: char| !c.is_alphabetic() && c != '-';
        let left = text[..pos].rsplit(separator).next().unwrap_or_default();
        let right = next.split(separator).next().unwrap_or_default();
        if left.is_empty() || !right.starts_with(char::is_lowercase) {
            continue;
        }
        let before = text[..pos - left.len()].trim_end_matches([' ', '\t', '(', '[']);
        let after = next[right.len()..].trim_start_matches([' ', '\t', ')', ']']);
        if before.ends_with(MATH_OPERATORS) || after.starts_with(MATH_OPERATORS) {
            continue;
        }
        let words = words.get_or_insert_with(|| {
            text.split(separator)
                .filter(|w| !w.is_empty())
                .map(str::to_lowercase)
                .collect()
        });
        let hyphenated = words.contains(&format!("{left}-{right}").to_lowercase());
        // A single-letter operand can be subtraction; an attested "n-node" keeps the sign.
        let possible_minus = line_break.is_empty()
            && (left.chars().nth(1).is_none() || right.chars().nth(1).is_none());
        if hyphenated
            || (!possible_minus && words.contains(&format!("{left}{right}").to_lowercase()))
        {
            output.push_str(&text[start..pos]);
            if hyphenated {
                output.push('-');
            }
            start = pos + 1 + gap.len();
        }
    }
    if start == 0 {
        return text;
    }
    output.push_str(&text[start..]);
    output
}

#[cfg(test)]
mod tests {
    use super::markdown;

    #[test]
    fn keeps_uncertain_breaks_and_paragraph_boundaries() {
        let text = "some thing something some-\nthing\x1funknown- word\x0b some-\n\nthing";
        assert_eq!(
            markdown(text.into(), false),
            "some thing something something\n\nunknown- word\n\nsome-\n\nthing"
        );
        assert_eq!(markdown(" \0\x0b\x1d\x1f ".into(), true), "");
    }

    #[test]
    fn preserves_subtraction_even_when_the_product_name_occurs_on_the_page() {
        for formula in [
            "ab = a*b; a- b = difference",
            "offset = set*off; off- set = difference",
            "xyzw\nxy- zw ≤ limit",
            "offset\noff-\nset = difference",
            "offset; value = (off- set)",
        ] {
            assert_eq!(markdown(formula.into(), false), formula);
        }
        assert_eq!(
            markdown("n-node and n- node".into(), false),
            "n-node and n-node"
        );
        assert_eq!(
            markdown("offset = 0. Экономика Эконо- мика".into(), false),
            "offset = 0. Экономика Экономика"
        );
    }

    #[test]
    fn repairs_across_one_line_ending_and_preserves_blank_lines_verbatim() {
        for ending in ["\n", "\r", "\r\n"] {
            let text = format!("something some-{ending}thing");
            assert_eq!(markdown(text, false), "something something");
            for second in ["\n", "\r", "\r\n"] {
                let blank = format!("something some-{ending} \t{second}thing");
                assert_eq!(markdown(blank.clone(), false), blank);
            }
        }
    }
}
