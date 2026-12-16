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
    let actual = input.with_file_name("actual.md");
    fs::write(&actual, &document.markdown).unwrap_or_else(|error| {
        panic!(
            "Could not write Markdown output {}: {error}",
            actual.display()
        )
    });
    assert_eq!(
        document.markdown,
        expected,
        "Markdown differs for {}; actual output: {}",
        input.display(),
        actual.display()
    );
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
    }

    #[test]
    #[should_panic(expected = "Markdown differs for")]
    fn rejects_a_reference_with_different_whitespace() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        fs::write(&input, "Text.  \r\n").unwrap();
        fs::write(directory.path().join("expected.md"), "Text.\n").unwrap();

        assert_golden(input, FileFormat::Txt);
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
