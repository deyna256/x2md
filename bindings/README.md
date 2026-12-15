# Language bindings

The root `x2md` crate owns conversion behavior. Each language adapter lives in
`bindings/<language>/` with its Rust crate, package metadata, language sources,
tests and installation guide. Python is the first adapter; other languages can
follow the same layout when added.

## Adding an adapter

1. Add its crate to the root workspace and depend on the local `x2md` package.
   Keep runtime-specific dependencies in the adapter and the root as the default
   workspace member. Use the root Cargo.lock and inherit workspace version,
   edition, repository and license metadata. Adapter crates are not published to
   crates.io unless they have an independent Rust consumer.
2. Translate language-native inputs, results and errors at this boundary. Call
   the public core API for conversion. Preserve Markdown, warning codes, page
   ordering and structured diagnostics; document any intentionally unsupported
   capabilities. A language wrapper must not reimplement format handlers.
3. Keep input ownership valid throughout iteration and callbacks. Document
   partial-output behavior and who flushes/closes streams. Long native work must
   allow the host runtime to make progress.
4. Compare exported formats with `FileFormat::ALL`, and test the public API,
   errors, Unicode and language-specific resource behavior. Reuse prepared files
   and reviewed Markdown under `e2e/fixtures` and existing files in `tests/fixtures`.
   Golden tests compare the full output without normalization or reference updates.
5. Test the installed distribution outside the checkout. Include the local core
   in source distributions, typing metadata where applicable, and required
   license/dependency notices. Declare supported platforms and runtime tools.
6. Put build, lint and test commands in the adapter's own Justfile. CI runs its
   recipes from that directory. Rust-only development must remain usable without
   its language toolchain. Follow the shared release version; keep
   registry-specific publishing credentials and platform builds separate.

Conversion behavior, OCR dependencies and limits belong in the shared
[conversion guide](../docs/guide.md). Adapter READMEs describe installation,
language-specific usage and supported platforms. The [Python adapter](python/README.md)
is a working example.
