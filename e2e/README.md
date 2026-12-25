# File-based end-to-end tests

These tests convert prepared files through the public API and compare the entire
Markdown result with reviewed references. Run all cases or filter by format:

```sh
cargo test --locked --test e2e
cargo test --locked --test e2e txt::
cargo test --locked --test e2e txt::multilingual_report -- --exact
```

The target also runs with `cargo test --locked` and the existing `just ci`.

## Layout

```text
e2e/
  main.rs                       # one Cargo test target; registers format modules
  support.rs                    # shared conversion and exact comparison
  docx.rs                       # named DOCX tests
  pdf.rs                        # named PDF tests; other formats follow this pattern
  fixtures/
    docx/
      report/
        input.docx
        expected.md
      formulas/
        input.docx
        expected.md
    pdf/
      native-report/
        input.pdf
        expected.md
```

Each case has its own directory under `fixtures/<format>/<case>/`. Use lowercase
descriptive names with hyphens. The format directories are `csv`, `djvu`, `docx`,
`epub`, `html`, `markdown`, `odt`, `pdf`, `pptx`, `tsv` and `txt`.
Remove a format's `.gitkeep` when adding its first case.

## Adding a case

1. Add a complete prepared input as `input.<extension>`. Use `.md` for Markdown
   and `.txt` for TXT. Prefer files saved by document applications or other real
   redistributable documents. Tests read the stored bytes; they do not generate
   documents or download inputs at runtime.
2. Add `expected.md`. Review the entire result against the original document and
   the [conversion guide](../docs/guide.md). A converter's current output alone
   is not sufficient evidence that the reference is correct. Keep separate cases
   for constructs that are easier to inspect independently, such as formulas.
3. Add a named test in `e2e/<format>.rs` using the shared helper. For example,
   the DOCX module would contain:

   ```rust,ignore
   use crate::support::assert_golden;
   use x2md::FileFormat;

   #[test]
   fn report() {
       assert_golden("docx/report/input.docx", FileFormat::Docx);
   }
   ```

4. Run the case and confirm a deliberate reference change makes it fail. Restore
   the approved reference afterwards. Run `just ci` before submitting.

Missing inputs, missing references, conversion errors and differences fail the
test. Each named case appears separately, for example `docx::report`. The helper
uses OCR Off, so PDF and DjVu cases should contain embedded text. This set does
not evaluate OCR quality. Some native PDF extraction paths still require the
tools documented in the conversion guide.

## References and file bytes

Comparison is exact: no trimming, newline normalization or Markdown rendering.
Blank lines, trailing spaces and final newlines are part of the reference. Git
attributes preserve fixture bytes across checkouts, including deliberate CRLF
samples. Use LF for new text references unless the case requires another ending;
TXT and Markdown references must preserve the input's original bytes.

On a mismatch, the helper reports the first differing line and column and shows
a short excerpt from each string starting there. It writes no files.

Test runs never rewrite references. For an intentional output change, inspect
the original document, review the complete diff and explain why the new output
is correct before updating `expected.md`. Adding a case must not require changes
to the shared helper, Cargo configuration or CI. The `e2e/` tree is included in
the crate package so the registered target and its fixtures stay together.
