<p align="center">
  <img src="assets/banner.svg" alt="x2md — Many formats. One Markdown." width="960">
</p>

<p align="center">
  <strong>Document conversion for Rust and Python.</strong><br>
  Turn PDFs, slides, documents and ebooks into Markdown for search, LLMs and publishing.
</p>

<p align="center">
  <a href="https://crates.io/crates/x2md"><img src="https://img.shields.io/crates/v/x2md?style=flat-square&color=2458eb" alt="crates.io"></a>
  <a href="https://pypi.org/project/x2md/"><img src="https://img.shields.io/pypi/v/x2md?style=flat-square&color=2458eb" alt="PyPI"></a>
  <a href="https://pypi.org/project/x2md/"><img src="https://img.shields.io/badge/python-3.10%2B-2458eb?style=flat-square" alt="Python 3.10+"></a>
  <a href="https://docs.rs/x2md"><img src="https://img.shields.io/docsrs/x2md?style=flat-square&color=2458eb" alt="API documentation"></a>
  <a href="https://docs.astral.sh/uv/"><img src="https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/astral-sh/uv/main/assets/badge/v0.json&style=flat-square" alt="uv"></a>
  <a href="https://docs.astral.sh/ruff/"><img src="https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/astral-sh/ruff/main/assets/badge/v2.json&style=flat-square" alt="Ruff"></a>
  <a href="https://github.com/deyna256/x2md/actions/workflows/ci.yml"><img src="https://github.com/deyna256/x2md/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI status"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2458eb?style=flat-square" alt="MIT OR Apache-2.0 license"></a>
</p>

<p align="center">
  <a href="#formats">Formats</a> · <a href="#try-it">Try it</a> · <a href="#benchmarks">Benchmarks</a> · <a href="docs/guide.md">Conversion guide</a> · <a href="https://docs.rs/x2md">API reference</a>
</p>

- **Keep useful structure.** Extract headings, lists, links and tables where the format supports them.
- **Run locally.** Use Rust or Python, recognize scans with local OCR, and keep conversion on your machine.
- **Process in pieces.** Read PDF and DjVu pages, PPTX slides or EPUB chapters as chunks.

## Formats

| Input | What you get |
| --- | --- |
| **PDF** | Native text and structure; OCR for scanned pages |
| **DjVu** | Embedded text; OCR for scanned pages |
| **PPTX** | Slide text, lists, tables, cached chart data and speaker notes |
| **DOCX** | Headings, lists, tables, links, formulas and footnotes; optional PNG export |
| **ODT** | Text, lists, tables, styles and formulas; optional PNG export |
| **EPUB** | Book content in reading order |
| **HTML** | Headings, lists, links, code and tables |
| **CSV / TSV** | Markdown tables |
| **Markdown / TXT** | UTF-8 content, unchanged |

Complex layouts are simplified, and support varies by format. OCR returns text.
[See supported content, limits and setup →](docs/guide.md)

**Working with scans?** PDF and DjVu OCR use local Tesseract and rendering tools.
[PDF setup](docs/guide.md#pdf) · [DjVu setup](docs/guide.md#djvu)

## Try it

Both examples convert HTML from memory and print `# Hello`. No external tools
or API keys are needed for these examples.

### Python

```sh
pip install x2md
```

```python
from x2md import FileFormat, convert

document = convert(b"<h1>Hello</h1>", FileFormat.Html)
print(document.markdown)
```

See the [Python guide](https://github.com/deyna256/x2md/blob/main/bindings/python/README.md)
for file inputs, streams, supported platforms and runtime tools.

### Rust

Inside a Rust project, run `cargo add x2md` and paste this into `src/main.rs`:

```rust
use x2md::{FileFormat, Ocr, convert};

fn main() -> Result<(), x2md::ConversionError> {
    let input = b"<h1>Hello</h1>";
    let document = convert(input.as_slice(), FileFormat::Html, Ocr::default())?;
    print!("{}", document.markdown);
    Ok(())
}
```

Use a file path instead of bytes to convert a document. Both languages also
support readers, writing to a destination and iterating over chunks.
[Rust API and streaming](docs/guide.md#api) · [API reference](https://docs.rs/x2md)

## Benchmarks

Same local files, full Markdown output. Published Python packages:
**x2md 0.1.4** and **Microsoft MarkItDown 0.1.10**, on synthetic English reports.

![Across 21 synthetic inputs: x2md conversion after initialization was at least 8.5 times faster; peak process memory was 28–37 MiB versus 116–147 MiB; both tools passed the content checks.](assets/benchmark-comparison.svg)

**Per-format results: conversion time and peak process memory.** Each input below
has 100 pages (PDF), slides (PPTX), rows (CSV) or sections (other formats).

| Format | x2md | MarkItDown |
| --- | ---: | ---: |
| PDF | **59.8 ms**<br>36.8 MiB | **512 ms**<br>119.0 MiB |
| DOCX | **4.91 ms**<br>31.9 MiB | **479 ms**<br>145.1 MiB |
| PPTX | **4.34 ms**<br>28.9 MiB | **276 ms**<br>130.8 MiB |
| HTML | **1.53 ms**<br>28.7 MiB | **120 ms**<br>122.2 MiB |
| EPUB | **3.42 ms**<br>29.2 MiB | **121 ms**<br>118.7 MiB |
| CSV | **0.0575 ms**<br>28.7 MiB | **6.62 ms**<br>116.2 MiB |
| TXT | **0.0193 ms**<br>28.3 MiB | **7.24 ms**<br>116.2 MiB |

Times reuse an initialized converter. Memory includes Python, imports and repeated
conversions. Lower is better for both. The overview covers all three input sizes;
the table shows the largest size. Content checks cover reference words, record
order and selected Markdown constructs; they do not establish semantic accuracy
or layout fidelity. OCR, multilingual content, images and complex layouts are not
evaluated. Inspect the examples and test your own documents to assess output quality.

Inspect small examples:

- **PDF:** [input](https://github.com/deyna256/x2md/blob/main/benchmarks/corpus/report-small.pdf) · [x2md Markdown](https://github.com/deyna256/x2md/blob/main/benchmarks/results/2026-12-16/outputs/report-small-pdf-x2md-1.md) · [MarkItDown Markdown](https://github.com/deyna256/x2md/blob/main/benchmarks/results/2026-12-16/outputs/report-small-pdf-markitdown-2.md)
- **DOCX:** [input](https://github.com/deyna256/x2md/blob/main/benchmarks/corpus/report-small.docx) · [x2md Markdown](https://github.com/deyna256/x2md/blob/main/benchmarks/results/2026-12-16/outputs/report-small-docx-x2md-2.md) · [MarkItDown Markdown](https://github.com/deyna256/x2md/blob/main/benchmarks/results/2026-12-16/outputs/report-small-docx-markitdown-2.md)

<details>
<summary>How this was measured</summary>

Linux, AMD Ryzen 5 5500U, Python 3.13.14, December 16, 2026.
Times are medians across three independent workers with five timed conversions
each. Both engines read the same path and return a complete Markdown string.
x2md receives an explicit format; MarkItDown includes automatic format detection.

</details>

[All 21 cases and saved Markdown](https://github.com/deyna256/x2md/blob/main/benchmarks/results/2026-12-16/report.md) ·
[Methodology and reproduction](https://github.com/deyna256/x2md/blob/main/benchmarks/README.md) ·
[Raw measurements](https://github.com/deyna256/x2md/blob/main/benchmarks/results/2026-12-16/results.json)

## License

Licensed under either the [MIT license](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option.

---

[Conversion guide](docs/guide.md) · [API reference](https://docs.rs/x2md) ·
[Report a conversion bug](https://github.com/deyna256/x2md/issues/new?template=issue.md) ·
[Contribute](CONTRIBUTING.md) · [Benchmarks](#benchmarks) · [License](#license)
