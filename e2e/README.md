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
      footnotes/
        input.docx
        expected.md
      formulas/
        input.docx
        expected.md
    pdf/
      unicode-text/
        input.pdf
        expected.md
```

Each case has its own directory under `fixtures/<format>/<case>/`. Use lowercase
descriptive names with hyphens. The format directories are `csv`, `djvu`, `docx`,
`epub`, `html`, `markdown`, `odt`, `pdf`, `pptx`, `tsv` and `txt`.
Remove a format's `.gitkeep` when adding its first case.

## Adding a case

Each case should test something new. Combine languages in one document unless
the writing system, encoding or reading direction needs its own test.

Commit only `input.<extension>` and `expected.md` in each case directory.
Keep scripts and recorded output out of the PR.
Check binary files for extra pages, unused attachments and private metadata.

1. Choose a document you can share. Prefer files saved by a document editor.
   Use `.md` for Markdown and `.txt` for TXT. Tests read the saved file without
   generating or downloading it.
2. Write `expected.md` and check it in full against the original document
   and the [conversion guide](../docs/guide.md).
3. Python finds case directories automatically. In Rust, add a named test
   to `e2e/<format>.rs` using the shared helper. Here is a DOCX example.

   ```rust,ignore
   use crate::support::assert_golden;
   use x2md::FileFormat;

   #[test]
   fn footnotes() {
       assert_golden("docx/footnotes/input.docx", FileFormat::Docx);
   }
   ```

4. Find the case in the output of `cargo test --locked --test e2e -- --list`.
   Run it with `--exact` as shown above and check that one test ran.
   - If it passes, briefly change `expected.md` to confirm the test fails.
     Restore the original file.
   - If it already fails, check the difference against the source document. Follow
     the [test-only PR rules](../CONTRIBUTING.md#test-only-prs) if the fix
     will come later.
5. Run `just ci` before submitting.

A case fails if either file is missing, conversion fails or the Markdown
differs. The helper turns OCR off, so use PDF and DjVu files with embedded
text. Some PDFs still need the tools listed in the conversion guide.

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
