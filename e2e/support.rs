use std::{fs, path::Path};
use x2md::{FileFormat, Ocr, OcrMode, convert};

pub(crate) fn assert_golden(input: impl AsRef<Path>, format: FileFormat) {
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("e2e/fixtures")
        .join(input);
    let reference = input.with_file_name("expected.md");
    let expected = fs::read_to_string(&reference).unwrap_or_else(|error| {
        panic!(
            "Could not read Markdown reference {}: {error}",
            reference.display()
        )
    });
    let document = convert(
        &input,
        format,
        Ocr {
            mode: OcrMode::Off,
            ..Ocr::default()
        },
    )
    .unwrap_or_else(|error| panic!("Could not convert {}: {error}", input.display()));
    if document.markdown != expected {
        panic!(
            "Markdown differs for {}\n{}",
            input.display(),
            first_difference(&expected, &document.markdown)
        );
    }
}

fn first_difference(expected: &str, actual: &str) -> String {
    let offset: usize = expected
        .chars()
        .zip(actual.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let prefix = &expected[..offset];
    let line = prefix.matches('\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
    let preview = |text: &str| match &text[offset..] {
        "" => "<EOF>".to_owned(),
        rest => format!("{:?}", rest.chars().take(40).collect::<String>()),
    };
    format!(
        "line {line}, column {column}\nexpected: {}\n  actual: {}",
        preview(expected),
        preview(actual)
    )
}

mod tests {
    use super::*;

    #[test]
    fn compares_complete_utf8_text_without_changing_whitespace() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        let text = "Русский **text**.  \r\n\r\nEnd.\r\n";
        fs::write(&input, text).unwrap();
        fs::write(directory.path().join("expected.md"), text).unwrap();

        assert_golden(input, FileFormat::Txt);

        assert!(!directory.path().join("actual.md").exists());
    }

    #[test]
    fn mismatch_leaves_fixtures_unchanged() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        let reference = directory.path().join("expected.md");
        fs::write(&input, "Text.  \r\n").unwrap();
        fs::write(&reference, "Text.\n").unwrap();

        assert!(std::panic::catch_unwind(|| assert_golden(&input, FileFormat::Txt)).is_err());

        assert!(!directory.path().join("actual.md").exists());
        assert_eq!(fs::read_to_string(reference).unwrap(), "Text.\n");
    }

    #[test]
    fn shows_whitespace_and_eof_at_unicode_character_positions() {
        assert_eq!(
            first_difference("A\nЯ\r\n", "A\nЯ \n"),
            "line 2, column 2\nexpected: \"\\r\\n\"\n  actual: \" \\n\""
        );
        assert!(first_difference("end", "end\n").contains("expected: <EOF>"));
        assert!(first_difference("end\n", "end").contains("actual: <EOF>"));
    }

    #[test]
    fn limits_long_lines_without_splitting_unicode_characters() {
        let diff = first_difference(&"а".repeat(10000), &"б".repeat(10000));
        assert!(diff.contains("line 1, column 1"));
        assert!(diff.len() < 300);
    }

    #[test]
    #[should_panic(expected = "Could not convert")]
    fn fails_when_the_input_is_missing() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("expected.md"), "Text.\n").unwrap();

        assert_golden(directory.path().join("missing.txt"), FileFormat::Txt);
    }

    #[test]
    #[should_panic(expected = "Could not read Markdown reference")]
    fn fails_when_the_reference_is_missing() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        fs::write(&input, "Text.\n").unwrap();

        assert_golden(input, FileFormat::Txt);
    }
}
