//! One supervised job. Markdown goes to stdout and diagnostics to stderr.
use std::{
    env,
    error::Error,
    io::{self, BufWriter, Write},
    num::NonZeroU64,
    path::PathBuf,
    process,
    sync::mpsc,
    thread,
    time::Duration,
};
use x2md::{FileFormat, Language, Ocr, OcrPool, iter_markdown};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("expected a PDF path")?);
    let languages = args
        .map(|name| match name.to_str() {
            Some("rus") => Ok(Language::Russian),
            Some("eng") => Ok(Language::English),
            _ => Err("expected eng or rus"),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let ocr = Ocr {
        languages: &languages,
        ..Ocr::default()
    };
    let pool = match env::var("X2MD_OCR_WORKERS") {
        Ok(workers) => Some(OcrPool::new(workers.parse()?)?),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(error.into()),
    };
    let mut pages: Box<dyn Iterator<Item = _>> = match &pool {
        Some(pool) => Box::new(pool.iter_markdown(path, FileFormat::Pdf, ocr)?),
        None => Box::new(iter_markdown(path, FileFormat::Pdf, ocr)?),
    };
    let timeout: NonZeroU64 = env::var("X2MD_PAGE_SECONDS")
        .unwrap_or_else(|_| "30".into())
        .parse()?;
    let (page_started, next_page) = mpsc::sync_channel(0);
    thread::spawn(move || {
        let mut current = 1usize;
        loop {
            match next_page.recv_timeout(Duration::from_secs(timeout.get())) {
                Ok(page) => current = page,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    eprintln!("PDF page {current} exceeded {timeout} seconds");
                    process::exit(124);
                }
            }
        }
    });
    let mut out = BufWriter::new(io::stdout().lock());
    for number in 1.. {
        page_started.send(number)?;
        let Some(chunk) = pages.next() else { break };
        let chunk = chunk?;
        for warning in chunk.warnings {
            eprintln!("PDF page {number}: {}", warning.message);
        }
        out.write_all(chunk.markdown.as_bytes())?;
    }
    out.flush()?;
    Ok(())
}
