pub(crate) fn safe_external_link(url: &str) -> bool {
    url.split_once(':').is_some_and(|(scheme, rest)| {
        ["http", "https", "mailto"]
            .iter()
            .any(|kind| scheme.eq_ignore_ascii_case(kind))
            && !rest.is_empty()
    }) && !url.chars().any(char::is_control)
}

pub(crate) fn push_text(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\\' => out.push_str("&#92;"),
            '\t' => out.push_str("&#9;"),
            '\r' | '\n' => out.push_str("<br>"),
            '|' | '[' | ']' | '*' | '_' | '`' | '~' | '#' | '$' | '!' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
}

// Text and destination escaping expand each input byte by at most five bytes.
pub(crate) fn push_limited(
    out: &mut String,
    mut text: &str,
    limit: usize,
    push: fn(&mut String, &str),
) -> bool {
    if out.len() > limit {
        return false;
    }
    if text.len() <= (limit - out.len()) / 5 {
        push(out, text);
        return true;
    }
    let mut escaped = String::new();
    while !text.is_empty() {
        let end = text.floor_char_boundary(text.len().min(4096));
        let (part, rest) = text.split_at(end);
        escaped.clear();
        push(&mut escaped, part);
        if escaped.len() > limit - out.len() {
            return false;
        }
        out.push_str(&escaped);
        text = rest;
    }
    true
}

pub(crate) fn push_inline_math(out: &mut String, latex: &str, cell: bool, display: bool) {
    if out.ends_with('$') {
        out.push(' ');
    }
    out.push('$');
    if display {
        out.push_str(r"\displaystyle ");
    }
    for c in latex.chars() {
        match c {
            '|' if cell => out.push_str(r"\|"),
            '\r' | '\n' => out.push(' '),
            _ => out.push(c),
        }
    }
    out.push('$');
}

pub(crate) fn push_destination(out: &mut String, destination: &str) {
    for c in destination.chars() {
        match c {
            '(' | ')' => {
                out.push('\\');
                out.push(c);
            }
            ' ' => out.push_str("%20"),
            '<' => out.push_str("%3C"),
            '>' => out.push_str("%3E"),
            '\\' => out.push_str("%5C"),
            '|' => out.push_str("%7C"),
            '&' => out.push_str("&amp;"),
            _ => out.push(c),
        }
    }
}

pub(crate) fn escape_paragraph_start(text: &mut String, offset: usize) {
    let raw = &text[offset..];
    let trimmed = raw.trim_start_matches(' ');
    let spaces = raw.len() - trimmed.len();
    let start = offset + spaces;
    if trimmed.starts_with(['+', '-']) {
        text.insert(start, '\\');
    } else {
        let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
        if (1..=9).contains(&digits) && matches!(trimmed.as_bytes().get(digits), Some(b'.' | b')'))
        {
            text.insert(start + digits, '\\');
        }
    }
    if spaces >= 4 {
        text.replace_range(offset..offset + 1, "&#32;");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_escaping_without_rejecting_an_exact_fit_or_splitting_unicode() {
        let text = format!("{}é\\", "a".repeat(4095));
        let mut expected = String::new();
        push_text(&mut expected, &text);
        let mut actual = String::new();
        assert!(push_limited(&mut actual, &text, expected.len(), push_text));
        assert_eq!(actual, expected);
        let mut limited = String::new();
        assert!(!push_limited(
            &mut limited,
            &text,
            expected.len() - 1,
            push_text
        ));
        assert!(limited.len() < expected.len());
        let mut destination = String::new();
        assert!(!push_limited(&mut destination, "&&", 9, push_destination));
        assert!(destination.len() <= 9);
    }
}
