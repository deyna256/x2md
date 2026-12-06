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
