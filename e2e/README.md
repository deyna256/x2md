# File-based end-to-end tests

These tests convert prepared files through the public API and compare the entire
Markdown result with reviewed references. Run all cases or filter by format:

```sh
cargo test --locked --test e2e
cargo test --locked --test e2e txt::
cargo test --locked --test e2e txt::english_notes -- --exact
```

The target also runs with `cargo test --locked` and the existing `just ci`.
CSV, HTML, Markdown, TSV and TXT fixtures are discovered at build time. Each
case is a separate named test, so failures do not stop the remaining cases.

## Layout

```text
e2e/
  build.rs                      # discovers cases and generates named tests
  main.rs                       # one Cargo test target; registers format modules
  support.rs                    # conversion and exact comparison
  txt.rs                        # includes the generated TXT tests
  fixtures/
    txt/
      english-notes/
        input.txt
        expected.md
        README.md
```

Each case has its own directory under `fixtures/<format>/<case>/`. Use lowercase
ASCII letters, digits and hyphens, beginning with a letter; Rust keywords are
not allowed. Hyphens become underscores in test names: `english-notes` becomes
`txt::english_notes`. The format directories are `csv`, `djvu`, `docx`,
`epub`, `html`, `markdown`, `odt`, `pdf`, `pptx`, `tsv` and `txt`.
Remove a format's `.gitkeep` when adding its first case.

## Adding a case

1. Add a complete prepared input as `input.<extension>`. Use `.md` for Markdown
   and `.txt` for TXT. Prefer files saved by document applications or other real
   redistributable documents. Tests read the stored bytes; they do not generate
   documents or download inputs at runtime.
2. Record the input's source or author, redistribution permission, and how it
   was prepared in the case's `README.md`. For application exports, record the
   application/version and retain editable sources when practical. Describe the
   content this case checks and any relevant documented conversion limits.
3. Add `expected.md`. Review the entire result against the original document and
   the [conversion guide](../docs/guide.md). A converter's current output alone
   is not sufficient evidence that the reference is correct. Keep separate cases
   for constructs that are easier to inspect independently, such as formulas.
4. Run the format test and confirm a deliberate reference change makes it fail.
   Restore the approved reference afterwards. Run `just ci` before submitting.

For an enabled format, adding a case requires no Rust changes. To enable another
format, register it in `e2e/build.rs` and include its generated tests from
`e2e/<format>.rs`.

Cargo reports one result per case, for example `txt::english_notes`. Tests may
run in parallel and their display order can vary. A missing input or reference,
conversion error or output difference fails that case and reports its path. The helper
uses OCR Off, so PDF and DjVu cases should contain embedded text. This set does
not evaluate OCR quality. Some native PDF extraction paths still require the
tools documented in the conversion guide.

## References and file bytes

Comparison is exact: no trimming, newline normalization or Markdown rendering.
Blank lines, trailing spaces and final newlines are part of the reference. Git
attributes preserve fixture bytes across checkouts, including deliberate CRLF
samples. Use LF for new text references unless the case requires another ending;
TXT and Markdown references must preserve the input's original bytes.

The helper writes the converted Markdown to `actual.md` next to `expected.md`
before comparing them. Git ignores `actual.md`.

Test runs never rewrite references. For an intentional output change, inspect
the original document, review the complete diff and explain why the new output
is correct before updating `expected.md`. Adding a case must not require changes
to the shared helper, Cargo configuration or CI. The `e2e/` tree is included in
the crate package so the registered target and its fixtures stay together.
