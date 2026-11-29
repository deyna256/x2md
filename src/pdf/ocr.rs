use super::tools::page_text;
use crate::{ConversionError, Language};
use std::{fs::File, process::Command};

/// Input is a seekable PNG positioned at its start. Pages are one-based.
pub(super) trait OcrEngine: Send {
    fn name(&self) -> &'static str;
    fn recognize(
        &mut self,
        image: File,
        page: usize,
        languages: &[Language],
    ) -> Result<String, ConversionError>;
}

pub(super) struct Tesseract;

impl OcrEngine for Tesseract {
    fn name(&self) -> &'static str {
        "tesseract"
    }
    fn recognize(
        &mut self,
        image: File,
        page: usize,
        languages: &[Language],
    ) -> Result<String, ConversionError> {
        let mut command = Command::new("tesseract");
        command.args(["stdin", "stdout", "--oem", "1"]).stdin(image);
        if !languages.is_empty() {
            let names = languages
                .iter()
                .map(|lang| match lang {
                    Language::English => "eng",
                    Language::Russian => "rus",
                })
                .collect::<Vec<_>>()
                .join("+");
            command.arg("-l").arg(names);
        }
        page_text(&mut command, page)
    }
}
