pub(super) fn markdown(text: String, after_text: bool) -> String {
    let boundaries = ['\0', '\u{000b}', '\u{000c}', '\u{001d}', '\u{001f}'];
    if !after_text && text.trim().len() == text.len() && !text.contains(boundaries) {
        return text;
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
    markdown
}
