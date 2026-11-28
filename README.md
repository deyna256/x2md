# x2md

x2md is a Rust library for converting documents and ebooks to Markdown. A worker can
link the crate directly. It supports DjVu and UTF-8 plain text.

## Rust API

A Rust worker can use this checkout as a Cargo path dependency:

```toml
[dependencies]
x2md = { path = "../x2md" }
```

```rust
use std::io::Write;
use std::path::Path;
use x2md::{convert_to, ConversionError, ConversionReport, FileFormat, Ocr};

fn convert_job(input: &Path, output: &mut impl Write) -> Result<ConversionReport, ConversionError> {
    convert_to(input, FileFormat::Djvu, Ocr::default(), output)
}
```

Pass a borrowed path, an owned `PathBuf`, a byte slice, or a borrowed binary
reader (`Source::Reader`). Readers must implement `Read + Send` so the chunk
iterator can move between threads.

The caller selects the format and owns the output. Supply `Ocr { mode, languages }`
to override the default. A missing handler returns `ConversionError::UnsupportedFormat`
before reading input or writing output.

- `convert_to` writes fragments in order and retains all warnings for the final report.
  The caller flushes buffered writers. An error after a write can leave partial output.
- `iter_markdown` exposes fragments, page numbers and warnings. Dropping the iterator
  stops requesting more fragments. Each handler chooses how much work a fragment requires.
- `convert` collects a complete `MarkdownDocument` in memory.
- `convert_many` reads jobs lazily, in order, and stops after the first error. For
  custom error handling or writing large documents, call `convert_to` in a loop.

## Plain text

Pass `FileFormat::Txt` to preserve the original UTF-8 text, including blank lines
and line endings. The handler uses the streaming UTF-8 decoder from `encoding_rs`.
`iter_markdown` and `convert_to` read bounded chunks even when
a line spans the entire file. Invalid or truncated UTF-8 produces
`InvalidDocument` with a zero-based byte offset. `OcrMode::Force` returns
`UnsupportedOcrMode` before opening or reading the input.

## DjVu

The built-in handler uses the Rust crate `djvu-rs`. It loads a self-contained DjVu
from a path, bytes or a reader, then decodes the embedded text one page at a time.
Multi-page DjVu documents use the `DIRM` directory. The handler supports version 1
and reports other versions with `ConversionError::UnsupportedVersion`.
Pages follow the DjVu directory order. Both `iter_markdown` and `convert_to` stream
the decoded output. `convert` and each result of `convert_many` collect the same
text and diagnostics in memory.
After a DjVu page fails to decode, `iter_markdown` can advance to the next page.
`convert` and `convert_to` return the first error. A writer keeps any earlier output.

An indirect DjVu needs a path to its index and regular component files beside it.
The handler opens these files relative to the index directory, with symlinks
disabled for components. It reads every component while opening the document,
before yielding a page or writing output. A read error identifies the component.
Self-contained files also stay in memory. Bundles whose components are stored
out of directory order require a temporary reordered copy during opening.

`OcrMode::Auto` and `OcrMode::Off` both use the text layer. A page without
extractable text yields an empty chunk with a `missing_text_layer` warning and
its one-based page number. `OcrMode::Force` returns `UnsupportedOcrMode` before
reading the source. OCR language settings have no effect on embedded text.

Text-bearing pages are separated by a blank line. A word split at a hyphen is
rejoined only when the same page contains the intact spelling, with a hyphenated
spelling taking precedence. When an adjacent operator (such as `=`, `+` or `≤`)
indicates a math expression, the handler preserves its spelling and spacing. Blank lines
separate paragraphs for CR, LF and CRLF line endings.

Conversion is synchronous. In an async worker, run it on the worker's blocking thread pool.

## Development

Run `just ci` to check formatting, run Clippy and tests, and build the release crate.
See [Contributing](CONTRIBUTING.md#checks) for individual commands.
