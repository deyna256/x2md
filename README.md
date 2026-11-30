<div align="center">

<h1><img src="docs/assets/mark.png" width="36" height="36" alt=""> x2md</h1>

**Read documents and ebooks as Markdown from Rust.** Stream a PDF page by page, read an EPUB in chapter order, or turn a spreadsheet export into a Markdown table. On scanned PDF pages, x2md can run OCR locally.

[![crates.io](https://img.shields.io/crates/v/x2md.svg)](https://crates.io/crates/x2md)
[![API docs](https://docs.rs/x2md/badge.svg)](https://docs.rs/x2md)
[![CI](https://github.com/deyna256/x2md/actions/workflows/ci.yml/badge.svg)](https://github.com/deyna256/x2md/actions/workflows/ci.yml)

[Quick start](#quick-start) · [Conversion guide](docs/conversion.md) · [Rust API](https://docs.rs/x2md)

</div>

## How does it compare on PDFs?

[![Benchmark of four local converters on 84 PDFs. The chart compares median conversion time and word error rate on 12 scans. Open the benchmark for the values and configurations.](docs/benchmarks/pdf-comparison.png)](docs/benchmarks/README.md)

On this collection, x2md produced non-empty Markdown for **84 of 84 PDFs**, with a median of **0.26 seconds per file**. Xberg had the lowest word error rate on the 12 scans. MarkItDown and OpenDataLoader ran in local configurations without OCR.

[Results, raw measurements and reproduction instructions →](docs/benchmarks/README.md)

## Quick start

```sh
cargo add x2md
```

Write a book to standard output as each chapter is converted.

```rust
use std::io;
use x2md::{ConversionError, FileFormat, Ocr, convert_to};

fn main() -> Result<(), ConversionError> {
    convert_to("book.epub", FileFormat::Epub, Ocr::default(), &mut io::stdout().lock())?;
    Ok(())
}
```

Pass a path, bytes or a reader. Use `convert_to` for a writer, `convert` for a string, or `iter_markdown` to handle each fragment and its warnings. For PDF scans, see the [OCR setup](docs/conversion.md#pdf).

## Supported formats

| Input | What you get |
| --- | --- |
| [PDF](docs/conversion.md#pdf) · [DjVu](docs/conversion.md#djvu) | Pages in order. PDF can recognize scans. DjVu reads its embedded text layer and flags pages without text. |
| [DOCX](docs/conversion.md#docx) · [ODT](docs/conversion.md#odt) | Headings, lists, tables and formulas. Export embedded PNGs with a callback. |
| [EPUB](docs/conversion.md#epub) · [HTML](docs/conversion.md#html) | Book chapters in reading order or the body of a local page. |
| [CSV · TSV](docs/conversion.md#csv-and-tsv) | Markdown tables, one record at a time. |
| [Markdown · TXT](docs/conversion.md#markdown-and-plain-text) | Original UTF-8 text, including spacing and line endings. |

[Contributing](CONTRIBUTING.md) · [MIT license](LICENSE)
