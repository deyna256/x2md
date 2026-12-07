# x2md

x2md is a Rust library for converting documents and ebooks to Markdown. A worker can
link the crate directly. It supports PDF, DjVu, DOCX, EPUB, HTML, Markdown, ODT,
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
to override the default.

- `convert_to` writes fragments in order and retains all warnings for the final report.
  The caller flushes buffered writers. An error after a write can leave partial output.
- `iter_markdown` exposes fragments, page numbers and warnings. Dropping the iterator
  stops requesting more fragments. Each handler chooses how much work a fragment requires.
- `convert` collects a complete `MarkdownDocument` in memory.
- `convert_many` reads jobs lazily, in order, and stops after the first error. For
  custom error handling or writing large documents, call `convert_to` in a loop.

## PPTX

Use `FileFormat::Pptx` for PowerPoint presentations. The handler emits one chunk
per slide in presentation order, including hidden and empty slides. Chunk page
numbers are slide numbers. It reads titles, text, explicit lists, simple tables,
external hyperlinks, picture descriptions, cached chart data and speaker notes.
It uses the same path, byte slice, reader and writer APIs as the other formats.
`Auto` and `Off` use embedded content; `Force` returns `UnsupportedOcrMode`.

Shapes follow their source order. The first table row becomes the Markdown
header. Chart series with different axes retain their own coordinates; nested
category labels become paths such as `2026 / January`. Notes follow slide text
under `### Notes`. Chart workbooks are not recalculated and external data are
not fetched. Images are not rendered or OCRed.

Full master/layout style inheritance, merged cells, SmartArt, alternate content
and inline emphasis are not supported. Body placeholders use a bullet fallback
when no explicit paragraph setting overrides it. Each table is limited to
1,000,000 expanded cells and 32 MiB of Markdown; a whole slide also has a
32 MiB Markdown limit. XML reads are limited to
128 MiB cumulatively, with per-part size, node and nesting limits. Exceeding a
limit returns `InvalidDocument`. A later slide error can leave earlier chunks
already written by `convert_to`.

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
formula, 128 MiB cumulatively for embedded formula XML, one million nodes per
ODT XML part, 128 levels in the body, and 64 MiB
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
and 128 levels of DOM nesting. Tables share a budget of 1,000,000 cells,
estimated by multiplying each table's widest row by its row count, including
a Markdown delimiter row.
Base URL expansion can add at most 32 MiB to link destinations.
Exceeding a limit, invalid UTF-8, or null bytes produces an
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
chapter. Each chapter also uses the HTML renderer's nesting, table and
link-expansion limits. Total chapter input and Markdown output are capped at
128 MiB each.
The chapter input budget counts bytes read even when a chapter is skipped;
repeated spine references count each time the chapter is read.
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

## PDF

Pass `FileFormat::Pdf` to get one chunk per page, including blank pages, in
document order. Nonempty pages are separated by a blank line. The Rust crate
`pdf_oxide` extracts native Markdown, including headings and tables where it
can identify them.

For scanned pages, install Poppler’s `pdftoppm` and Tesseract 5. Install the
[`tessdata_fast` language files](https://github.com/tesseract-ocr/tessdata_fast)
for the languages you request (`eng.traineddata` or `rus.traineddata`). Set
`TESSDATA_PREFIX` to their directory if it differs from Tesseract’s data
directory. x2md runs the LSTM engine with automatic page segmentation.
An empty language list uses Tesseract’s default. Poppler’s `pdftotext` is
also used to recover text on pages with suspect character mappings. Recovery
uses the surrounding text as evidence. Short words on lines containing Latin
text can remain ambiguous.

| OCR mode | PDF behaviour |
|---|---|
| `Auto` | Classify each page. Use native Markdown for text pages and attempt to recover misdecoded Windows-1251 text on suspect text pages. Keep native Markdown on illustrated text pages. Recognize scanned pages, including scans with only a page number. Text embedded in illustrations can be read with `Force`. |
| `Off` | Extract native or recovered text. Warn with `missing_text_layer` when visible content has no extractable text. |
| `Force` | Count pages with Poppler’s `pdfinfo`, then render each page and recognize all visible content. |

White pages yield an empty chunk. If OCR returns no text on a visible page,
the chunk carries an `ocr_empty` warning. A missing executable produces `BackendUnavailable`. An
engine failure, including missing language data, produces `BackendFailed`.

Pages are converted on demand at a 2200-pixel long edge. On native targets,
x2md can use PDFium to render pages containing a JPEG 2000 image larger than
19.36 megapixels. PDFium can decode these images at reduced resolution. x2md
renders the visible content in color and passes its physical resolution to
Tesseract. Pages with a distinct crop box use Poppler to preserve the full
media box. The chunk reports which renderer ran.

To enable this path, install the [native PDFium shared library, build 8125](https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium%2F8125)
on the system library search path. Poppler handles other pages and remains the
fallback when the library is unavailable. On native targets, files up to 8 MiB
can be opened directly by `pdf_oxide`. For larger files, x2md uses Poppler’s
`pdfinfo` to count pages and qpdf to split up to eight pages at a time into separate
temporary files. The Markdown extractor opens one of those pages at a time. A single page
and its referenced resources can still be large. Rendering uses the original
document to preserve annotations and form values. Splitting a tagged PDF can
lose roles and replacement text (`/ActualText`) stored in the document
structure tree. The first chunk reports `pdf_structure_tags` for these files.
Keep path inputs available and unchanged during iteration. Byte slices and
readers are copied to a temporary file in chunks on native targets. With a byte slice, the
caller also owns the original input buffer. On Linux, a temporary file on
tmpfs can count toward the worker's memory limit. Set `TMPDIR` to a
disk-backed directory to keep large staged inputs off tmpfs.
On wasm32, `Auto` and `Off` read an in-memory snapshot. Byte slices and readers
work without a filesystem. Paths require a host-provided filesystem.
Pages that need rendering or OCR return `BackendUnavailable`, as does
`Force`. Poppler text recovery is available on native targets.
PDF conversion runs without a Python runtime.

### Bounded Linux worker

The example runs one conversion under a systemd user manager with cgroup v2.
Build it once, then pass an input path, an output path and optional OCR languages.

```sh
cargo build --release --locked --example pdf_worker
examples/convert-pdf book.pdf book.md rus eng
```

The launcher limits the process tree to 512 MiB with swap disabled, gives the
job 300 seconds and allows 30 seconds between pages. Set `X2MD_MEMORY_MAX`,
`X2MD_JOB_SECONDS` or `X2MD_PAGE_SECONDS` for a different workload.
systemd reports a memory kill or job timeout on stderr. A page timeout
reports its page number and exits with status 124. The launcher writes to a
temporary file beside the destination and renames it after success. A failed
job leaves an existing output intact.

Reserve a worker slot before opening the input and choose concurrency to fit
the service's memory budget. Direct library calls use the caller's resource
policy and a streaming writer can retain partial output on error.

## DjVu

The handler reads embedded text with `djvu-rs` and recognizes scans with
DjVuLibre and Tesseract. Each chunk is one page, including empty pages, in
DjVu directory order. `DIRM` version 1 is supported; other versions return
`UnsupportedVersion`.

| OCR mode | Behavior |
| --- | --- |
| `Auto` | Keep nonempty embedded text; recognize pages with missing or empty text. |
| `Off` | Read only embedded text, without external tools. Pages without text report `missing_text_layer`. |
| `Force` | Ignore embedded text and recognize visible page content. |

OCR needs `ddjvu`, Tesseract 5 and the requested Russian/English `tessdata_fast`
language files. Set `TESSDATA_PREFIX` if the files are outside Tesseract's data
directory. An empty language list uses Tesseract's default. On Debian/Ubuntu,
install `djvulibre-bin`, `tesseract-ocr`, `tesseract-ocr-eng` and `tesseract-ocr-rus`.

Pages are rendered in grayscale at a 2200-pixel long edge. White pages skip OCR.
Visible pages with no recognized text report `ocr_empty`; sparse or decorative
captions can be missed. OCR does not rebuild headings, formulas or table layout.
Reports list `djvu-rs`, plus `djvulibre` and `tesseract` when used. Missing tools
return `BackendUnavailable`; rendering, OCR or language-data failures return
`BackendFailed`.

Path inputs read text on demand and skip image data during indexing. Keep files
available and unchanged during iteration. On native targets, bytes and readers
use private temporary files, also in Off mode. Temporary files are removed when
the iterator is dropped. The caller sets time and memory limits; use `TMPDIR`
to keep temporary files off memory-backed storage.

An indirect DjVu needs a path to its index and regular component files beside
it. Components are checked before the first page; symlinks are rejected. OCR
uses private copies, and INCL references must name components in the document.

On wasm32, bytes/readers support embedded text without a filesystem; paths need
a host filesystem. Auto returns `BackendUnavailable` when a page needs OCR;
Force returns it before reading the input. Off remains text-only.

Text pages are separated by a blank line. Split words are rejoined only when
the same page contains the intact spelling; uncertain breaks are kept.
The iterator can continue after a page error. `convert` and `convert_to` stop at
the first error; a writer keeps earlier output. Conversion is synchronous;
async workers should use a blocking thread or subprocess.

## Development

Install the PDF tools, DjVuLibre and Russian/English OCR data listed above for the integration tests.
Run `just ci` to check formatting, run Clippy and tests, and build the release crate.
See [Contributing](CONTRIBUTING.md#checks) for individual commands.
