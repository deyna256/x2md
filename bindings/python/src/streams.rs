use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use scoped_tls_hkt::{ReborrowMut, scoped_thread_local};
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};

pub struct Stream(pub std::sync::Arc<Py<PyAny>>);

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        Python::attach(|py| {
            let data = self.0.call_method1(py, "read", (buf.len(),))?;
            let bytes = data
                .bind(py)
                .cast::<PyBytes>()
                .map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidData, "read() must return bytes")
                })?
                .as_bytes();
            let dest = buf.get_mut(..bytes.len()).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "read() returned more bytes than requested",
                )
            })?;
            dest.copy_from_slice(bytes);
            Ok(bytes.len())
        })
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        Python::attach(|py| {
            let n: usize = self
                .0
                .call_method1(py, "write", (PyBytes::new(py, buf),))?
                .extract(py)?;
            if n > buf.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid write count",
                ));
            }
            Ok(n)
        })
    }

    fn write_all(&mut self, mut buf: &[u8]) -> io::Result<()> {
        let mut size = buf.len();
        while !buf.is_empty() {
            match self.write(&buf[..size.min(buf.len())]) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(n) => {
                    // A short-writing sink only needs the prefix it can consume.
                    size = n;
                    buf = &buf[n..];
                }
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            }
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        Python::attach(|py| Ok(self.0.call_method0(py, "flush").map(|_| ())?))
    }
}

// The ZIP reader is borrowed only during the callback. A saved Python handle must expire.
struct ActiveImage<'a> {
    id: u64,
    reader: &'a mut dyn Read,
}

impl<'a, 'b: 'a> ReborrowMut<'a> for ActiveImage<'b> {
    type Result = ActiveImage<'a>;

    fn reborrow_mut(&'a mut self) -> Self::Result {
        ActiveImage {
            id: self.id,
            reader: self.reader,
        }
    }
}

scoped_thread_local!(static mut IMAGE: for<'a> ActiveImage<'a>);

#[pyclass(frozen)]
struct ImageReader(u64);

#[pymethods]
impl ImageReader {
    #[pyo3(signature = (size=-1))]
    fn read<'py>(&self, py: Python<'py>, size: isize) -> PyResult<Bound<'py, PyBytes>> {
        if !IMAGE.is_set() {
            return Err(PyValueError::new_err(
                "image reader is outside its callback",
            ));
        }
        let bytes = IMAGE.with(|active| -> PyResult<_> {
            if active.id != self.0 {
                return Err(PyValueError::new_err(
                    "image reader is outside its callback",
                ));
            }
            let mut data = Vec::new();
            let limit = u64::try_from(size).unwrap_or(u64::MAX);
            active.reader.take(limit).read_to_end(&mut data)?;
            Ok(data)
        })?;
        Ok(PyBytes::new(py, &bytes))
    }
}

pub fn save_image(callback: &Py<PyAny>, name: &str, reader: &mut dyn Read) -> io::Result<String> {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    IMAGE.set(ActiveImage { id, reader }, || {
        Python::attach(|py| Ok(callback.call1(py, (name, ImageReader(id)))?.extract(py)?))
    })
}
