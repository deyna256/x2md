# x2md

x2md is a Rust library for converting documents and ebooks to Markdown. A worker can
link the crate directly. It supports DjVu, DOCX, EPUB, HTML, Markdown, ODT,
plain text, CSV and TSV.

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

## DOCX

Use `FileFormat::Docx` for the main body of a Word document. Headings, flat
bulleted and numbered lists, external `http`, `https` and `mailto` links, and
simple tables follow the order of the source. The first table row becomes the
Markdown header. Literal Markdown punctuation is escaped. A missing or unsupported
link target leaves the label as text and adds a warning. Nested lists are flattened
and merged cells are simplified. The handler omits headers and footers and does
not fetch linked content.

The handler keeps the visible content of content controls, simple fields, and
tracked insertions and moves. It does not include deleted revision content.
Heading levels and list properties follow paragraph styles and their `basedOn`
chains unless overridden on the paragraph.

Bold and italic use `<strong>` and `<em>` after applying document defaults,
paragraph and character styles, and direct run formatting. `basedOn` chains
respect Word's toggle rules; direct run formatting takes precedence. Cyclic
chains are ignored with a warning. Table and numbering styles are not resolved
for bold and italic.

Word formulas (OMML) in paragraphs become LaTeX math with `$...$` or `$$...$$`
delimiters. Formulas in table cells stay inline so the table remains valid.
Ordinary Word superscript and subscript runs use `<sup>` and `<sub>`. Use a
Markdown renderer with LaTeX math support. If a formula cannot be converted,
the handler writes a visible placeholder and records `docx_math_unsupported`.

Use `convert_docx_to_with_images` to export embedded PNGs alongside the
Markdown. The caller supplies a callback that reads each PNG stream, saves it
under the suggested name or another name, and returns a safe path relative to
the Markdown file. `std::io::copy` can write each PNG without buffering it in
memory. Each PNG from `word/media/` is saved once per conversion and referenced
in document order, without re-encoding. Images are limited to 32 MiB each and
128 MiB total. Missing, external or unsupported drawings leave alt text or a
placeholder and a warning. The other conversion functions omit images.

The handler uses `zip` and `roxmltree` to read UTF-8 XML at the standard Word
paths. It does not copy the entire archive when given a path or a byte slice.
`Source::Reader` buffers at most 128 MiB of input because ZIP needs seeking.
Limits are 32 MiB for `word/document.xml`, 4 MiB for each supporting XML part,
one million nodes per XML part, and 64 MiB of Markdown. The handler returns one
chunk after parsing and rendering. Invalid ZIP or XML returns `InvalidDocument`;
a valid empty body succeeds. `OcrMode::Force` returns `UnsupportedOcrMode` before
reading the input.

## ODT

Use `FileFormat::Odt` for a packaged OpenDocument Text file from Writer. The
handler reads the text body in order, including headings, bulleted and numbered
lists, links, tables, and the stored table of contents. Additional paragraphs
and nested lists stay in their original list item. Standalone numbered paragraphs
keep their text, without recreating their counters. Custom counters and
continuations across lists are simplified. The first table row becomes the
Markdown header. Repeated rows and cells expand in place,
and covered cells keep their column positions but do not retain spans.

Named and automatic styles supply bold, italic, superscript and subscript.
The handler preserves visible field values but omits fields marked hidden.
MathML in the body and in local embedded formula parts becomes inline LaTeX.
Unsupported objects leave a marker and an `odt_object_unsupported` warning.
The handler does not include headers, footers, comments or footnotes, or fetch
linked content. Unsafe links keep their label and produce a warning.

Use `convert_odt_to_with_images` to save embedded PNGs from `Pictures/` without
re-encoding, with the same callback and limits as DOCX. The other conversion
functions keep only image descriptions, when available.

ODT returns one chunk. A path or byte slice avoids copying the ZIP archive;
`Source::Reader` buffers up to 128 MiB for seeking. The handler checks the
package media type and text body and rejects spreadsheets and presentations.
Limits are 32 MiB for `content.xml`, 4 MiB per supporting XML part, 1 MiB per
formula, one million nodes per ODT XML part, 128 levels in the body, and 64 MiB
of Markdown. A valid empty document succeeds. `OcrMode::Force` is rejected
before reading the input.

## CSV and TSV

Use `FileFormat::Csv` for commas and `FileFormat::Tsv` for tabs. The handler
reads UTF-8 and uses the first record as the table header. Quoting follows the
Rust `csv` crate for both formats. Empty fields and leading zeros are preserved.
A line break inside a quoted field becomes `<br>` in the Markdown cell.

`iter_markdown` yields the header with its separator, then one row per record.
Memory use depends on record size. Empty input yields no table. Invalid UTF-8
or a different number of fields produces `InvalidDocument` with the record
number. `OcrMode::Force` returns `UnsupportedOcrMode` before reading the input.

## HTML

Use `FileFormat::Html` to convert a local UTF-8 page's body to Markdown. The
HTML5 parser accepts omitted closing tags. The handler preserves headings,
lists, code indentation, and link destinations, and emits compact tables.
The first `<base href>` in the head resolves relative links and images if it
is an absolute HTTP(S) URL. Without a usable base, paths stay relative.
The handler omits script and style content and never fetches linked resources.
Unsafe link schemes leave only the link label; unsafe images are omitted.

The handler builds a DOM and returns one chunk. Input is limited to 8 MiB
and 128 levels of DOM nesting. Base URL expansion can add at most 32 MiB to
link destinations. Exceeding a limit, invalid UTF-8, or null bytes produces an
`InvalidDocument` error.
`OcrMode::Force` returns `UnsupportedOcrMode` before reading the input.

## EPUB

Use `FileFormat::Epub` for an EPUB 2 or 3 book with UTF-8 XHTML chapters. The
handler opens the first package document in `META-INF/container.xml` and reads
local HTML chapters in `spine` order, including non-linear entries. It does not
sort filenames or follow the navigation table. XHTML is parsed as XML without
resolving DTD entities and normalized for the shared Markdown renderer;
`text/html` uses the HTML5 parser directly. Media types in the manifest are
matched without regard to case. External resources are never fetched.

`iter_markdown` and `convert_to` process one chapter at a time, with a blank
line between non-empty chapters. An unreadable chapter produces an
`epub_skipped_chapter` warning with its position in the spine. A non-empty
spine with no readable chapters returns `InvalidDocument`; a readable empty
chapter is not an error. CSS, SVG spine entries, manifest fallbacks, and DRM are
not supported. Images are not exported and links between chapters are not
rewritten to anchors in the resulting Markdown.

A path or byte slice avoids copying the ZIP. `Source::Reader` buffers up to
128 MiB of archive data for seeking. Each index XML part is limited to 4 MiB,
each chapter to 8 MiB before parsing, and normalized XHTML to 32 MiB per
chapter. Total chapter input and Markdown output are capped at 128 MiB each.
ZIP path limits apply after decoding: 255 bytes per component and 65,535 bytes
per resolved path. `OcrMode::Force` is rejected before reading input.

## Markdown and plain text

Pass `FileFormat::Markdown` or `FileFormat::Txt` to copy UTF-8 text verbatim,
including Markdown syntax, blank lines, trailing spaces and original line endings.
Both formats use the streaming UTF-8 decoder from `encoding_rs`.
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
