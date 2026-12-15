mod streams;

use core::{FileFormat, Language, Ocr, OcrMode, Source};
use ouroboros::self_referencing;
use pyo3::exceptions::{PyException, PyTypeError, PyValueError};
use pyo3::gc::{PyTraverseError, PyVisit};
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::PyBytes;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use streams::Stream;
use x2md_core as core;

pyo3::create_exception!(x2md, ConversionError, PyException);

enum Input {
    Path(PathBuf),
    Bytes(PyBackedBytes),
    Reader(Stream),
}

struct Job {
    input: Input,
    format: FileFormat,
    mode: OcrMode,
    languages: Vec<Language>,
}

type RawJob = (String, Py<PyAny>, String, String, Vec<String>);

impl Job {
    fn new(py: Python<'_>, (kind, source, format, mode, languages): RawJob) -> PyResult<Self> {
        let input = match kind.as_str() {
            "Path" => Input::Path(source.extract(py)?),
            "Bytes" => {
                let bytes = source.into_bound(py).cast_into::<PyBytes>()?;
                // An exact bytes object cannot point back to its iterator through attributes.
                let bytes = if bytes.is_exact_instance_of::<PyBytes>() {
                    bytes
                } else {
                    PyBytes::new(py, bytes.as_bytes())
                };
                Input::Bytes(bytes.into())
            }
            "Reader"
                if source
                    .bind(py)
                    .getattr_opt("read")?
                    .is_some_and(|read| read.is_callable()) =>
            {
                Input::Reader(Stream(Arc::new(source)))
            }
            _ => {
                return Err(PyTypeError::new_err(
                    "expected a path, bytes or binary reader",
                ));
            }
        };
        let format = match format.as_str() {
            "Markdown" => FileFormat::Markdown,
            "Txt" => FileFormat::Txt,
            "Docx" => FileFormat::Docx,
            "Epub" => FileFormat::Epub,
            "Pdf" => FileFormat::Pdf,
            "Djvu" => FileFormat::Djvu,
            "Csv" => FileFormat::Csv,
            "Tsv" => FileFormat::Tsv,
            "Html" => FileFormat::Html,
            "Odt" => FileFormat::Odt,
            "Pptx" => FileFormat::Pptx,
            _ => return Err(PyValueError::new_err("unknown format")),
        };
        let mode = match mode.as_str() {
            "Auto" => OcrMode::Auto,
            "Off" => OcrMode::Off,
            "Force" => OcrMode::Force,
            _ => return Err(PyValueError::new_err("unknown OCR mode")),
        };
        let languages = languages
            .iter()
            .map(|s| match s.as_str() {
                "English" => Ok(Language::English),
                "Russian" => Ok(Language::Russian),
                _ => Err(PyValueError::new_err("unknown OCR language")),
            })
            .collect::<PyResult<_>>()?;
        Ok(Self {
            input,
            format,
            mode,
            languages,
        })
    }

    fn args(&mut self) -> (Source<'_>, FileFormat, Ocr<'_>) {
        let source = match &mut self.input {
            Input::Path(p) => Source::from(p.as_path()),
            Input::Bytes(b) => Source::Bytes(b),
            Input::Reader(r) => Source::Reader(r),
        };
        (
            source,
            self.format,
            Ocr {
                mode: self.mode,
                languages: &self.languages,
            },
        )
    }
}

fn error(py: Python<'_>, error: core::ConversionError) -> PyErr {
    use core::ConversionError::*;
    let exc = ConversionError::new_err(error.to_string());
    let value = exc.value(py);
    let details = || -> PyResult<()> {
        if let InvalidDocument(reason) | BackendUnavailable(reason) | BackendFailed(reason) = &error
        {
            value.setattr("reason", reason)?;
        }
        let kind = match error {
            UnsupportedFormat(format) => {
                value.setattr(
                    "format",
                    py.import("x2md")?
                        .getattr("FileFormat")?
                        .getattr(format!("{format:?}"))?,
                )?;
                "UnsupportedFormat"
            }
            UnsupportedOcrMode { format, mode } => {
                let module = py.import("x2md")?;
                value.setattr(
                    "format",
                    module
                        .getattr("FileFormat")?
                        .getattr(format!("{format:?}"))?,
                )?;
                value.setattr(
                    "mode",
                    module.getattr("OcrMode")?.getattr(format!("{mode:?}"))?,
                )?;
                "UnsupportedOcrMode"
            }
            UnsupportedVersion {
                component,
                found,
                supported,
            } => {
                value.setattr("component", component)?;
                value.setattr("found", found)?;
                value.setattr("supported", supported)?;
                "UnsupportedVersion"
            }
            Read(e) => {
                let cause = PyErr::from(e);
                if !cause.is_instance_of::<PyException>(py) {
                    return Err(cause);
                }
                exc.set_cause(py, Some(cause));
                "Read"
            }
            Write(e) => {
                let cause = PyErr::from(e);
                if !cause.is_instance_of::<PyException>(py) {
                    return Err(cause);
                }
                exc.set_cause(py, Some(cause));
                "Write"
            }
            InvalidDocument(_) => "InvalidDocument",
            BackendUnavailable(_) => "BackendUnavailable",
            BackendFailed(_) => "BackendFailed",
            _ => "Unknown",
        };
        value.setattr("kind", kind)
    };
    details().err().unwrap_or(exc)
}

type Warning = (&'static str, String, Option<usize>);
type Report = (String, Vec<&'static str>, Vec<Warning>);
type Chunk = (String, Option<usize>, Vec<&'static str>, Vec<Warning>);

fn warnings(items: Vec<core::ConversionWarning>) -> Vec<Warning> {
    items
        .into_iter()
        .map(|w| (w.code, w.message, w.page.map(usize::from)))
        .collect()
}
fn report(r: core::ConversionReport) -> Report {
    (
        format!("{:?}", r.source_format),
        r.backends,
        warnings(r.warnings),
    )
}

#[pyfunction]
fn convert(py: Python<'_>, args: RawJob) -> PyResult<(String, Report)> {
    let mut job = Job::new(py, args)?;
    let doc = py
        .detach(move || {
            let (src, fmt, ocr) = job.args();
            core::convert(src, fmt, ocr)
        })
        .map_err(|e| error(py, e))?;
    Ok((doc.markdown, report(doc.report)))
}

#[pyfunction]
fn convert_to(py: Python<'_>, args: RawJob, output: Py<PyAny>) -> PyResult<Report> {
    let mut job = Job::new(py, args)?;
    py.detach(move || {
        let (src, fmt, ocr) = job.args();
        core::convert_to(src, fmt, ocr, &mut Stream(Arc::new(output)))
    })
    .map(report)
    .map_err(|e| error(py, e))
}

#[pyfunction]
fn with_images(
    py: Python<'_>,
    args: RawJob,
    output: Py<PyAny>,
    callback: Py<PyAny>,
) -> PyResult<Report> {
    let mut job = Job::new(py, args)?;
    py.detach(move || {
        let (src, fmt, ocr) = job.args();
        let mut output = Stream(Arc::new(output));
        let save = |name: &str, reader: &mut dyn std::io::Read| {
            streams::save_image(&callback, name, reader)
        };
        match fmt {
            FileFormat::Docx => core::convert_docx_to_with_images(src, ocr, &mut output, save),
            FileFormat::Odt => core::convert_odt_to_with_images(src, ocr, &mut output, save),
            _ => Err(core::ConversionError::UnsupportedFormat(fmt)),
        }
    })
    .map(report)
    .map_err(|e| error(py, e))
}

type CoreChunks<'a> =
    Box<dyn Iterator<Item = Result<core::MarkdownChunk, core::ConversionError>> + Send + 'a>;

// The native iterator borrows its input and OCR languages across Python next() calls.
#[self_referencing]
struct OwnedChunks {
    job: Job,
    #[borrows(mut job)]
    #[covariant]
    chunks: CoreChunks<'this>,
}

#[pyclass]
struct Chunks {
    inner: Mutex<Option<OwnedChunks>>,
    // Shares the reader's single Python reference with the job for cyclic GC traversal.
    reader: Option<Arc<Py<PyAny>>>,
}

#[pymethods]
impl Chunks {
    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        if let Some(reader) = &self.reader {
            visit.call(reader.as_ref())?;
        }
        Ok(())
    }

    fn __clear__(&mut self) {
        self.inner
            .get_mut()
            .expect("exclusive iterator access")
            .take();
        self.reader.take();
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&mut self, py: Python<'_>) -> PyResult<Option<Chunk>> {
        let Some(inner) = self.inner.get_mut().expect("exclusive iterator access") else {
            return Ok(None);
        };
        py.detach(|| inner.with_chunks_mut(|chunks| chunks.next()))
            .transpose()
            .map(|item| {
                item.map(|c| {
                    (
                        c.markdown,
                        c.page.map(usize::from),
                        c.backends,
                        warnings(c.warnings),
                    )
                })
            })
            .map_err(|e| error(py, e))
    }
}

#[pyfunction]
fn iter_markdown(py: Python<'_>, args: RawJob) -> PyResult<Chunks> {
    let job = Job::new(py, args)?;
    let reader = match &job.input {
        Input::Reader(stream) => Some(Arc::clone(&stream.0)),
        _ => None,
    };
    let inner = py
        .detach(move || {
            OwnedChunks::try_new(job, |job| {
                let (src, fmt, ocr) = job.args();
                Ok(Box::new(core::iter_markdown(src, fmt, ocr)?) as CoreChunks<'_>)
            })
        })
        .map_err(|e| error(py, e))?;
    Ok(Chunks {
        inner: Mutex::new(Some(inner)),
        reader,
    })
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add(
        "SUPPORTED_FORMATS",
        FileFormat::ALL
            .iter()
            .map(|format| format!("{format:?}"))
            .collect::<Vec<_>>(),
    )?;
    module.add("ConversionError", module.py().get_type::<ConversionError>())?;
    module.add_function(wrap_pyfunction!(convert, module)?)?;
    module.add_function(wrap_pyfunction!(convert_to, module)?)?;
    module.add_function(wrap_pyfunction!(iter_markdown, module)?)?;
    module.add_function(wrap_pyfunction!(with_images, module)?)?;
    Ok(())
}
