# x2md for Python

Convert documents and ebooks to Markdown with the x2md Rust engine.

```sh
pip install x2md
```

```python
from x2md import FileFormat, convert

document = convert(b"<h1>Hello</h1>", FileFormat.Html)
print(document.markdown)
```

The distribution and import name are both `x2md`. Python 3.10+ is supported.
Wheels target Linux x86-64 (glibc 2.28+), Windows x86-64 and macOS ARM64.
Other environments require a source build with Rust. Free-threaded Python is
not part of the tested platform matrix.

## Formats and runtime tools

Supported inputs are PDF, DjVu, DOCX, ODT, PPTX, EPUB, HTML, CSV, TSV, Markdown
and TXT. See the [conversion guide](https://github.com/deyna256/x2md/blob/main/docs/guide.md) for format behavior,
limits and OCR setup. Installing the Python package does not install Tesseract,
Poppler, qpdf, DjVuLibre, PDFium or OCR language data. Large PDF processing can
require external tools even when OCR is disabled.

## API

`convert(source, format, ocr=Ocr())` returns `MarkdownDocument`, with `markdown`
and a report containing the source format, backends and warnings.
`iter_markdown` yields chunks in document order, including empty chunks carrying
diagnostics. Sources accept path strings, path-like objects, bytes and binary
readers starting at their current position. `Source.Path`, `Source.Bytes` and
`Source.Reader` are available for explicit input selection.

`convert_to(source, format, ocr, output)` writes UTF-8 bytes to a binary writer.
The caller owns flushing; errors can leave partial output. `convert_many(inputs,
ocr=Ocr())` lazily converts `(source, format)` pairs and stops after the first
error. Native conversion releases the interpreter; Python streams and callbacks
reattach when invoked.

```python
from io import BytesIO
from x2md import FileFormat, Language, Ocr, OcrMode, convert_to

output = BytesIO()
report = convert_to(b"name,count\nTea,2", FileFormat.Csv, Ocr(), output)
ocr = Ocr(OcrMode.Force, [Language.Russian, Language.English])
```

`convert_docx_to_with_images(source, ocr, output, save_image)` and
`convert_odt_to_with_images` also export embedded PNGs. The callback receives a
suggested name and a binary reader, and returns a safe relative image path.
Read the image during the callback; the reader expires when it returns.

`ConversionError.kind` identifies the Rust error variant. Warnings have `code`,
`message` and an optional one-based `page`; chunks also have `backends` and
`page`. Missing runtime tools report `BackendUnavailable`.

## Development

From the repository root, install Rust, Python, uv and just, then run:

```sh
cd bindings/python
uv sync --locked
just lint
just test
just package
```

The Python adapter uses the local core and the root Cargo.lock. Its Cargo package
is named `x2md-python` and is not published to crates.io. The Python distribution
version comes from the shared Cargo workspace version.

The Python tests preserve the public API, streaming behavior and typing metadata.
They also read shared repository fixtures and any prepared golden cases under
`e2e/fixtures`.

## Packaging

`just package` writes an sdist to `dist/` inside the adapter directory. CI builds the
platform wheels from this archive and tests installed packages outside the
source package. To check a wheel locally, extract the archive into a fresh
directory and build it with maturin, using the extracted
`bindings/python/Cargo.toml` as the manifest. From the extracted `bindings/python/`
directory, run `just test-wheel /path/to/x2md.whl 3.13`. This recipe installs the
wheel in an isolated environment before running the tests.

The adapter carries copies of the root license texts in `licenses/MIT.txt` and
`licenses/Apache-2.0.txt` because Python license-file patterns are relative to its
package directory. Keep these copies synchronized and preserve the imported
Python copyright and third-party notices when updating dependencies.

The shared release workflow publishes the tested wheels and sdist to PyPI.
Configure the existing project's Trusted Publisher as described in the
contribution instructions below. Release helper checks run with Python 3.13 via
`just test-release`; they cover version agreement and partial-upload retries.

See [adapter conventions](https://github.com/deyna256/x2md/blob/main/bindings/README.md)
for adding another language and
[contribution instructions](https://github.com/deyna256/x2md/blob/main/CONTRIBUTING.md)
for project checks and releases.
