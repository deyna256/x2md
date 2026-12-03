use super::{OcrEngine, OcrImage, language_names};
use crate::{ConversionError, Language};
use std::{ffi::CString, io::Read};
use tesseract_plumbing::{
    TessBaseApi,
    leptonica_plumbing::{Pix, get_imagelib_versions},
    tesseract_sys::TessOcrEngineMode_OEM_LSTM_ONLY,
};

#[derive(Default)]
pub(super) struct TesseractSession {
    session: Option<(Vec<Language>, TessBaseApi)>,
}

impl OcrEngine for TesseractSession {
    fn name(&self) -> &'static str {
        "tesseract"
    }

    fn supports_tiff(&mut self) -> bool {
        get_imagelib_versions()
            .is_some_and(|versions| versions.to_str().is_ok_and(|text| text.contains("libtiff")))
    }

    fn recognize(
        &mut self,
        mut image: OcrImage,
        format: &str,
        page: usize,
        languages: &[Language],
    ) -> Result<String, ConversionError> {
        let failed = |error| {
            ConversionError::BackendFailed(format!(
                "tesseract failed on {format} page {page}: {error}."
            ))
        };
        if self
            .session
            .as_ref()
            .is_none_or(|(current, _)| current != languages)
        {
            let names =
                CString::new(language_names(languages)).expect("language names have no NUL");
            let mut api = TessBaseApi::create();
            api.init_4(
                None,
                (!languages.is_empty()).then_some(names.as_c_str()),
                TessOcrEngineMode_OEM_LSTM_ONLY,
            )
            .map_err(|error| failed(error.to_string()))?;
            api.set_variable(c"tessedit_pageseg_mode", c"3")
                .map_err(|error| failed(error.to_string()))?;
            self.session = Some((languages.to_vec(), api));
        }
        let (_, api) = self
            .session
            .as_mut()
            .expect("Tesseract session is initialized");
        let mut bytes = Vec::new();
        image
            .file
            .read_to_end(&mut bytes)
            .map_err(|error| failed(error.to_string()))?;
        let pix = Pix::read_mem(&bytes).map_err(|error| failed(error.to_string()))?;
        drop(bytes);
        drop(image.file);
        let dpi = CString::new(image.dpi.unwrap_or(0).to_string()).expect("a DPI value has no NUL");
        api.set_variable(c"user_defined_dpi", &dpi)
            .map_err(|error| failed(error.to_string()))?;
        api.set_image_2(&pix);
        let text = api
            .get_utf8_text()
            .map_err(|error| failed(error.to_string()))?;
        text.as_ref()
            .to_str()
            .map(str::to_owned)
            .map_err(|error| failed(error.to_string()))
    }
}
