use std::{fs, path::Path};
use x2md::{FileFormat, Ocr, OcrMode, convert};

pub(crate) fn assert_golden(input: impl AsRef<Path>, format: FileFormat) {
    let input = input.as_ref();
    let reference = input.with_file_name("expected.md");
    let expected = fs::read_to_string(&reference).unwrap_or_else(|error| {
        panic!(
            "Could not read Markdown reference {}: {error}",
            reference.display()
        )
    });
    let document = convert(
        input,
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

        assert_eq!(
            fs::read(directory.path().join("actual.md")).unwrap(),
            text.as_bytes()
        );
    }

    #[test]
    fn mismatch_preserves_actual_output_without_changing_the_reference() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.txt");
        let reference = directory.path().join("expected.md");
        let actual = directory.path().join("actual.md");
        fs::write(&input, "Text.  \r\n").unwrap();
        fs::write(&reference, "Text.\n").unwrap();

        assert!(std::panic::catch_unwind(|| assert_golden(&input, FileFormat::Txt)).is_err());

        assert_eq!(fs::read_to_string(actual).unwrap(), "Text.  \r\n");
        assert_eq!(fs::read_to_string(reference).unwrap(), "Text.\n");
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
