use super::{PageResult, PreparedPage, RenderJob};
use crate::{ConversionError, Language, Ocr, OcrMode, conversion::Chunks};
use std::{
    collections::VecDeque,
    num::NonZeroUsize,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
};

/// A bounded pool for rendering and OCR. Share it across conversions to limit
/// the total number of pages that can be rendered or recognized at once.
pub struct OcrPool {
    jobs: Option<SyncSender<Job>>,
    workers: Vec<JoinHandle<()>>,
    window: usize,
}

impl OcrPool {
    /// Start the requested number of workers. The pool also allows up to that
    /// many queued jobs. Each conversion can look ahead by at most twice this count.
    pub fn new(workers: NonZeroUsize) -> Result<Self, ConversionError> {
        if cfg!(target_arch = "wasm32") {
            return Err(ConversionError::BackendUnavailable(
                "Pooled OCR requires a native target.".into(),
            ));
        }
        let workers = workers.get();
        let window = workers.checked_mul(2).ok_or_else(|| {
            ConversionError::BackendUnavailable("OCR worker count is too large.".into())
        })?;
        let mut handles = Vec::new();
        handles.try_reserve(workers).map_err(|error| {
            ConversionError::BackendUnavailable(format!("Could not reserve OCR workers: {error}"))
        })?;
        let (jobs, receiver) = mpsc::sync_channel(workers);
        let receiver = Arc::new(Mutex::new(receiver));
        let mut pool = Self {
            jobs: Some(jobs),
            workers: handles,
            window,
        };
        for index in 0..workers {
            let receiver = Arc::clone(&receiver);
            let worker = thread::Builder::new()
                .name(format!("x2md-ocr-{}", index + 1))
                .spawn(move || run_worker(&receiver))
                .map_err(|error| {
                    ConversionError::BackendUnavailable(format!(
                        "Could not start OCR worker: {error}"
                    ))
                })?;
            pool.workers.push(worker);
        }
        Ok(pool)
    }

    pub(super) fn finish_pages<'a>(
        &'a self,
        pages: impl Iterator<Item = Result<PreparedPage, ConversionError>> + Send + 'a,
        ocr: Ocr<'a>,
    ) -> Chunks<'a> {
        let mut pages = pages.fuse();
        let mut pending = VecDeque::new();
        let languages = Arc::from(ocr.languages);
        let cancellation = Cancellation::default();
        Box::new(std::iter::from_fn(move || {
            if pending.is_empty() {
                pending.push_back(self.submit(pages.next()?, ocr.mode, &languages, &cancellation));
            }
            if matches!(pending.front(), Some(Pending::Running(_))) {
                while pending.len() < self.window {
                    let Some(page) = pages.next() else { break };
                    pending.push_back(self.submit(page, ocr.mode, &languages, &cancellation));
                }
            }
            pending.pop_front().map(|page| match page {
                Pending::Ready(result) => result,
                Pending::Running(result) => result.recv().unwrap_or_else(|_| Err(worker_stopped())),
            })
        }))
    }

    fn submit(
        &self,
        page: Result<PreparedPage, ConversionError>,
        mode: OcrMode,
        languages: &Arc<[Language]>,
        cancellation: &Cancellation,
    ) -> Pending {
        let render = match page {
            Ok(PreparedPage::Ready(chunk)) => return Pending::Ready(Ok(chunk)),
            Ok(PreparedPage::Render(render)) => render,
            Err(error) => return Pending::Ready(Err(error)),
        };
        let (complete, result) = mpsc::sync_channel(1);
        let job = Job {
            render,
            mode,
            languages: Arc::clone(languages),
            cancelled: Arc::clone(&cancellation.0),
            complete,
        };
        match self
            .jobs
            .as_ref()
            .expect("an open pool has a sender")
            .send(job)
        {
            Ok(()) => Pending::Running(result),
            Err(_) => Pending::Ready(Err(worker_stopped())),
        }
    }
}

impl Drop for OcrPool {
    fn drop(&mut self) {
        drop(self.jobs.take());
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

#[derive(Default)]
struct Cancellation(Arc<AtomicBool>);

impl Drop for Cancellation {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

enum Pending {
    Ready(PageResult),
    Running(Receiver<PageResult>),
}

struct Job {
    render: RenderJob,
    mode: OcrMode,
    languages: Arc<[Language]>,
    cancelled: Arc<AtomicBool>,
    complete: SyncSender<PageResult>,
}

fn run_worker(jobs: &Mutex<Receiver<Job>>) {
    #[cfg(all(feature = "tesseract-lib", not(target_arch = "wasm32")))]
    let mut engine = super::native::TesseractSession::default();
    #[cfg(not(all(feature = "tesseract-lib", not(target_arch = "wasm32"))))]
    let mut engine = super::Tesseract::default();
    while let Some(job) = jobs.lock().ok().and_then(|jobs| jobs.recv().ok()) {
        if !job.cancelled.load(Ordering::Relaxed) {
            let ocr = Ocr {
                mode: job.mode,
                languages: &job.languages,
            };
            let result = (job.render)(&mut engine, ocr);
            let _ = job.complete.send(result);
        }
    }
}

fn worker_stopped() -> ConversionError {
    ConversionError::BackendFailed("An OCR worker stopped before returning its page.".into())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::MarkdownChunk;
    use std::time::Duration;

    const TIMEOUT: Duration = Duration::from_secs(10);

    fn chunk(number: usize) -> MarkdownChunk {
        MarkdownChunk {
            page: NonZeroUsize::new(number),
            ..Default::default()
        }
    }

    #[test]
    fn prepares_later_text_within_the_window_and_keeps_output_in_order() {
        let pool = OcrPool::new(NonZeroUsize::MIN).unwrap();
        let (started, running) = mpsc::channel();
        let (resume, release_ocr) = mpsc::channel();
        let mut release_ocr = Some(release_ocr);
        let (prepared, ready) = mpsc::channel();
        let (output, written) = mpsc::channel();
        let pages = (1..=3).map(move |number| {
            prepared.send(number).unwrap();
            if number == 1 {
                let started = started.clone();
                let release_ocr = release_ocr.take().unwrap();
                Ok(PreparedPage::Render(Box::new(move |_, _| {
                    started.send(()).unwrap();
                    release_ocr.recv_timeout(TIMEOUT).unwrap();
                    Ok(chunk(1))
                })))
            } else {
                Ok(PreparedPage::Ready(chunk(number)))
            }
        });
        thread::scope(|scope| {
            let convert = scope.spawn(|| {
                for page in pool.finish_pages(pages, Ocr::default()) {
                    output.send(page.unwrap().page.unwrap().get()).unwrap();
                }
            });
            running.recv_timeout(TIMEOUT).unwrap();
            assert_eq!(ready.recv_timeout(TIMEOUT).unwrap(), 1);
            assert_eq!(ready.recv_timeout(TIMEOUT).unwrap(), 2);
            assert!(ready.try_recv().is_err());
            assert!(written.try_recv().is_err());
            resume.send(()).unwrap();
            for number in 1..=3 {
                assert_eq!(written.recv_timeout(TIMEOUT).unwrap(), number);
            }
            convert.join().unwrap();
        });
    }

    #[test]
    fn cancellation_skips_a_queued_page() {
        let pool = OcrPool::new(NonZeroUsize::MIN).unwrap();
        let languages = Arc::from([]);
        let running = Cancellation::default();
        let queued = Cancellation::default();
        let (started, active) = mpsc::channel();
        let (resume, release) = mpsc::channel();
        let Pending::Running(first) = pool.submit(
            Ok(PreparedPage::Render(Box::new(move |_, _| {
                started.send(()).unwrap();
                release.recv_timeout(TIMEOUT).unwrap();
                Ok(chunk(1))
            }))),
            OcrMode::Auto,
            &languages,
            &running,
        ) else {
            panic!("expected a submitted page")
        };
        active.recv_timeout(TIMEOUT).unwrap();
        let Pending::Running(second) = pool.submit(
            Ok(PreparedPage::Render(Box::new(|_, _| Ok(chunk(2))))),
            OcrMode::Auto,
            &languages,
            &queued,
        ) else {
            panic!("expected a queued page")
        };
        drop(queued);
        resume.send(()).unwrap();
        assert!(first.recv_timeout(TIMEOUT).unwrap().is_ok());
        assert_eq!(
            second.recv_timeout(TIMEOUT).unwrap_err(),
            mpsc::RecvTimeoutError::Disconnected
        );
    }
}
