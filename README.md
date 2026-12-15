<p align="center">
  <img src="assets/banner.svg" alt="x2md — Many formats. One Markdown." width="960">
</p>

<p align="center">
  <strong>Document conversion for your Rust pipeline.</strong><br>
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
  <a href="#try-it">Try it</a> · <a href="#formats">Formats</a> · <a href="docs/guide.md">Conversion guide</a> · <a href="https://docs.rs/x2md">API reference</a>
</p>

- **One API, familiar files.** PDFs, PowerPoint slides, Word documents, ebooks and more.
- **Keep useful structure.** Extract headings, lists, links and tables where the format supports them.
- **Run locally.** Link a Rust crate, recognize scans with local OCR, and keep conversion on your machine.
- **Process in pieces.** Read PDF and DjVu pages, PPTX slides or EPUB chapters as chunks.

## Try it

Python users can install `x2md` from PyPI. See the [Python API and installation
guide](https://github.com/deyna256/x2md/blob/main/bindings/python/README.md)
for examples and building this checkout.

Inside a Rust project:

```sh
cargo add x2md
```

Paste this into `src/main.rs`. This example needs no OCR setup or API keys.

```rust
use x2md::{FileFormat, Ocr, convert};

fn main() -> Result<(), x2md::ConversionError> {
    let input = br#"
        <h1>Launch checklist</h1>
        <ul><li>Write the docs</li><li>Ship it</li></ul>
        <table><tr><th>Format</th><th>Status</th></tr>
        <tr><td>PPTX</td><td>Ready</td></tr></table>
    "#;

    let document = convert(input.as_slice(), FileFormat::Html, Ocr::default())?;
    print!("{}", document.markdown);
    Ok(())
}
```

**Markdown out:**

```markdown
# Launch checklist

*   Write the docs
*   Ship it

| Format | Status |
| - | - |
| PPTX | Ready |
```

Have a file instead? Pass its path and format:

```rust
let document = convert("report.docx", FileFormat::Docx, Ocr::default())?;
```

Paths, byte slices and readers all use the same API. [Input and output options →](docs/guide.md#api)

## Formats

| Input | What you get | Chunk size |
| --- | --- | --- |
| **PDF** | Native text and structure; OCR for scanned pages | Page |
| **DjVu** | Embedded text; OCR for scanned pages | Page |
| **PPTX** | Slide text, lists, tables, cached chart data and speaker notes | Slide |
| **DOCX** | Headings, lists, tables, links and formulas; optional PNG export | Document |
| **ODT** | Text, lists, tables, styles and formulas; optional PNG export | Document |
| **EPUB** | Book content in reading order | Chapter |
| **HTML** | Headings, lists, links, code and tables | Document |
| **CSV / TSV** | Markdown tables | Header, then row |
| **Markdown / TXT** | UTF-8 content, unchanged | Text chunk |

Complex layouts are simplified, and support varies by format. OCR returns text.
[See supported content, limits and setup →](docs/guide.md)

**Working with scans?** PDF and DjVu OCR use local Tesseract and rendering tools.
[PDF setup](docs/guide.md#pdf) · [DjVu setup](docs/guide.md#djvu)

## Take it one chunk at a time

Process a slide, page or chapter as it arrives. Chunks include Markdown, page numbers
where applicable, backend details and warnings.

```rust
use x2md::{FileFormat, Ocr, iter_markdown};

fn main() -> Result<(), x2md::ConversionError> {
    for chunk in iter_markdown("deck.pptx", FileFormat::Pptx, Ocr::default())? {
        let chunk = chunk?;
        print!("{}", chunk.markdown);
    }
    Ok(())
}
```

Use **`convert`** for a complete Markdown string, **`convert_to`** to write to a destination,
or **`iter_markdown`** to handle chunks yourself. Chunk sizes and memory use depend on
the format; errors can leave partial output. [API details →](docs/guide.md#api)

For Linux services, a [PDF worker](docs/guide.md#bounded-linux-worker) demonstrates
memory limits, timeouts and atomic output.

## License

Licensed under either the [MIT license](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option.

---

[Conversion guide](docs/guide.md) · [API reference](https://docs.rs/x2md) ·
[Report a conversion bug](https://github.com/deyna256/x2md/issues/new?template=issue.md) ·
[Contribute](CONTRIBUTING.md) · [License](#license)
