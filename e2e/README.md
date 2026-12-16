# File-based end-to-end tests

The PPTX fixtures convert stored documents through the public API with OCR
Off and compare the entire Markdown output with independently reviewed references.
The [investigation report](REPORT.md) records known discrepancies.

```sh
cargo test --locked --test e2e
cargo test --locked --test e2e pptx::
cargo test --locked --test e2e pptx::english_text -- --exact
cargo test --locked --test e2e generator::tests::
```

Each case lives at `e2e/fixtures/pptx/<case>/` with an `input.pptx`,
`expected.md`, and a provenance README. New case directories are discovered at
build time and become individually named standard Cargo tests. A directory name
must begin with a lowercase ASCII letter and contain only lowercase ASCII letters,
digits and hyphens; hyphens become underscores in test names. Rust keywords and
name collisions are rejected. The generator and its four tests run as part of the
existing e2e target. The build script requires this format's fixture directory to
exist and contain cases, including during ordinary builds and dependency builds.

The helper reads the reference before conversion, writes `actual.md` alongside it,
and compares complete strings without normalization. It never writes the reference.
The output file is ignored by Git and excluded from packages. Concurrent runs of the
same case write to the same output path; the fixture directory must be writable.
Review intentional changes against the original document before updating a reference.
