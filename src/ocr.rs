use crate::{ConversionError, Language};
use std::{
    fs::File,
    io,
    process::{Command, Output, Stdio},
};

/// Input is a seekable raster image positioned at its start. Pages are one-based.
pub(crate) trait OcrEngine: Send {
    fn name(&self) -> &'static str;
    fn recognize(
        &mut self,
        image: File,
        page: usize,
        languages: &[Language],
    ) -> Result<String, ConversionError>;
}

pub(crate) struct Tesseract {
    pub format: &'static str,
    pub dpi: Option<u32>,
}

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
        command
            .args(["stdin", "stdout", "--oem", "1", "--psm", "3"])
            .stdin(image);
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
        if let Some(dpi) = self.dpi {
            command.args(["--dpi", &dpi.to_string()]);
        }
        page_text(&mut command, self.format, page)
    }
}

pub(crate) fn page_text(
    command: &mut Command,
    format: &str,
    page: usize,
) -> Result<String, ConversionError> {
    let output = checked(command, format, page)?;
    String::from_utf8(output.stdout).map_err(|_| {
        let tool = command.get_program().to_string_lossy();
        ConversionError::BackendFailed(format!(
            "{tool} returned invalid UTF-8 on {format} page {page}."
        ))
    })
}

pub(crate) fn checked(
    command: &mut Command,
    format: &str,
    page: usize,
) -> Result<Output, ConversionError> {
    let output = run(command)?;
    if !output.status.success() {
        let tool = command.get_program().to_string_lossy();
        return Err(ConversionError::BackendFailed(format!(
            "{tool} failed on {format} page {page} ({}).",
            output.status
        )));
    }
    Ok(output)
}

pub(crate) fn run(command: &mut Command) -> Result<Output, ConversionError> {
    command
        .env("LC_ALL", "C")
        .stderr(Stdio::null())
        .output()
        .map_err(|err| {
            let tool = command.get_program().to_string_lossy();
            if err.kind() == io::ErrorKind::NotFound {
                ConversionError::BackendUnavailable(format!("{tool} is missing from PATH."))
            } else {
                ConversionError::BackendFailed(format!("Could not run {tool}: {err}"))
            }
        })
}
