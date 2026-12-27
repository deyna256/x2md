# Contributing to x2md

Write in plain English. Start with the [README](README.md) or
[conversion guide](docs/guide.md) for usage and format details.

## License

Unless explicitly stated otherwise, contributions intentionally submitted for
inclusion in x2md are dual-licensed under [MIT](LICENSE-MIT) and
[Apache-2.0](LICENSE-APACHE), without additional terms or conditions.

## No signatures

Do not add generated-by lines, tool attribution or signatures to commits,
PRs, reviews, issues, comments, documentation or code.

## Issues

Check for an existing issue first. Use the [issue template](.github/ISSUE_TEMPLATE/issue.md)
and give each issue one outcome and a short title. Describe the problem and its
impact. Under **Done when**, explain how to verify the result. Keep proposed
solutions separate from these requirements.

For conversion bugs, include the format, x2md version, a small shareable input,
and expected and actual Markdown.
Keep credentials and private content out of samples and logs.
Report security vulnerabilities privately to a maintainer.

Add one type label: `bug`, `feature`, `maintenance`, `docs` or `question`.
Add `ci` for CI/tooling work and `good first issue` for small, self-contained tasks.
Close duplicates and declined issues with the matching close reason.
Link duplicates to the original issue.

## Branches

For issue work, branch from `main` and use the issue number as the branch name:

```sh
git switch main
git switch -c 1
```

Keep the branch focused on that issue. Without an issue, use a short name such
as `readme-typo`.

### Commits

Use a one-line English commit message: `#1: preserve headings when converting DOCX`.
Without an issue, omit the number: `fix a typo in the README`.
Keep commits focused, inspect the staged diff and omit the commit body.

## Checks

Install stable Rust, rustfmt, Clippy and `just`. Run `just ci` before submitting
code changes. [CI](.github/workflows/ci.yml) runs lint and tests on pull requests
and also builds the release crate on `main`.

Documentation-only changes skip builds. Markdown inputs and references under
`e2e/fixtures/` count as test data.

| Changed files | Rust checks | Python checks |
| --- | --- | --- |
| Rust tests, examples or E2E helpers | Yes | None |
| Shared fixtures in `tests/fixtures/` or `e2e/fixtures/` | Yes | Linux only |
| Python tests, including `release_tests.py` | No | Linux only |
| Rust core, root `Cargo.toml`, `Cargo.lock` or Rust toolchain | Yes | Full |
| Python adapter code, dependencies or packaging | No | Full |

Both Python modes run `just lint test-release` in `bindings/python/`.
Linux-only checks then run `just test`. Full checks build the source archive
and test installed wheels on Linux, macOS and Windows.

CI combines checks for mixed changes. Full Python checks take precedence
and always run for changes to the CI, Python or release workflows.
Releases and release previews run all checks.

| Command | Purpose |
| --- | --- |
| `just format` | Format Rust code |
| `just lint` | Check formatting and run Clippy on all targets |
| `just type` | Check all targets with Cargo |
| `just test` | Run unit tests, integration tests and doctests |
| `just build` | Build the release crate |

The root is a Cargo workspace. Default commands check the Rust core; language
adapters have explicit commands and do not add toolchain requirements to normal
Rust development. For Python, install uv and run `just lint`, `just test` and
`just package` from `bindings/python/`. See the
[adapter conventions](https://github.com/deyna256/x2md/blob/main/bindings/README.md)
and [Python guide](https://github.com/deyna256/x2md/blob/main/bindings/python/README.md).

Install the PDF/DjVu tools and English/Russian OCR data listed in the
[guide](docs/guide.md#ocr-settings) before running integration tests.
For documentation changes, check links and formatting. Run
`cargo test --doc --locked` when a Rust documentation example changes.

### Tests

Put focused integration tests in [tests/](tests/) and unit tests beside the code
they test. Put prepared-file conversion tests in [e2e/](e2e/README.md), following
its fixture layout and reference-review rules. Prefer tests through the public
API. For regressions, use the smallest shareable input and check the Markdown
content or structure that broke.

### Test-driven development

1. Write a test for the behavior you expect.
2. Run it before changing the code. Check that the test ran and failed for
   the reason you expected.
3. Make the smallest fix that passes the test. Clean up the code, then run
   the related tests and [project checks](#checks).

Never skip a test, weaken a check or change the expected output just to pass CI.

### Rust test builds

Cargo builds a separate test binary for each top-level `tests/*.rs` file.
Keep file-based cases in the shared `e2e` target. Put test-only dependencies
in `[dev-dependencies]`.

Cargo runs `build.rs` even when building the library without tests.
Do not use it to find fixtures or generate tests.

## Pull requests

Target `main`. For issue work, use the same title format as a commit, for example
`#10: stream UTF-8 text files as Markdown`. Use the [PR template](.github/pull_request_template.md)
to explain the problem, the change and how you checked it. Mention any checks
you skipped. Include migration steps for breaking changes. Keep the description
and docs up to date as the PR changes.

End the PR description with `Closes #<number>` for each completed issue, one
per line. GitHub closes these issues on merge into `main`. A number in the
title alone does not close an issue.

Use `Refs #<number>` for related issues or partial work. For example, a PR
that completes test coverage for #10 and exposes a bug tracked in #11
should use `Refs #11` and `Closes #10`.

Open work in progress as a draft. When ready, mark it ready for review;
GitHub automatically requests reviews from code owners. After addressing
feedback, request another review or leave a comment if that option is unavailable.

## Reviews

Check the change against the issue and the [checklist](#review-checklist).
Put findings about specific lines in inline comments. Use the review body for
the verdict and findings that span files.

Mark non-blocking comments with **Nit:** for optional style changes or
**Question:** when you need an answer to judge the code. Other findings block merge.

Use these sections, omitting empty ones:

- **Summary:** what changed and whether it is ready.
- **Blocking:** `file:line`, the impact and a fix or check for each problem.
- **Non-blocking:** nits, questions and follow-ups.
- **Checked:** checks run and anything not verified.

Request changes for blocking findings. Otherwise, approve and say which nits
still need attention. Open a separate issue for work outside the PR's scope.

### Review checklist

- Each issue marked `Closes` meets all its **Done when** criteria.
- The PR explains changes to the public API or format behavior.
- Errors say what failed and where, without private document content.
- New behavior has a test.
- The diff against `main` contains only files and changes needed for this PR.
- [Required checks](#checks) pass unless the [test-only exception](#test-only-prs) applies.

### Test-only PRs

A PR that changes only tests and fixtures may add a failing test for an
existing bug or an agreed change in behavior. Run it against the unchanged
converter. In the PR description, list failures already on `main` separately.
Explain each new failure, link the issue tracking the fix and note any checks
that stopped early.

This exception does not cover build errors, missing tools, unexpected skips
or regressions. Repository merge rules still apply.

## Releases

Update `workspace.package.version` in `Cargo.toml` and the root `Cargo.lock`
together. The core and language adapters inherit this version. From a clean `main`,
open [Actions → Release](https://github.com/deyna256/x2md/actions/workflows/release.yml)
and select **Run workflow**. Enable **Run release checks without publishing**
to test the release without publishing or creating a tag.

The workflow runs CI, including Python wheel checks, and checks the Rust package
with `just publish-check`. A full release tags the tested commit as `v<version>`
and creates a draft GitHub Release, publishes to crates.io and PyPI, then publishes
the GitHub Release after both succeed. Pre-release versions are marked on GitHub.
An existing tag and published crate must match the tested commit.

To retry, use **Re-run failed jobs** on the original run, retaining its tested
distribution artifacts. Matching PyPI uploads are skipped by filename and SHA-256;
conflicting uploads stop the release. A failed publication leaves the tag and
draft available for retry. A preview builds and checks packages without creating
tags, releases or uploads.

Publishing uses the configured [crates.io Trusted Publisher](https://crates.io/docs/trusted-publishing):
repository `deyna256/x2md`, workflow `release.yml`, environment `crates-io`.
GitHub OIDC provides a short-lived credential; no repository token secret is needed.
`just package` builds and verifies a local `.crate` archive.

For the existing PyPI `x2md` project, configure a GitHub Actions Trusted Publisher
with owner `deyna256`, repository `x2md`, workflow filename `release.yml`, and
environment `pypi`. Python publication uses the wheels and sdist from the same
successful CI run. Keep the old `x2md-py` publisher until the first release from
this repository succeeds, then remove its authorization.

## Documentation

Keep shared docs in Markdown and describe implemented behavior separately from plans.

| Document | Purpose |
| --- | --- |
| [README](README.md) | What x2md does and how to start |
| [Conversion guide](docs/guide.md) | API behavior, supported content, limits and tool setup |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to propose, make and review changes |

Update docs and links with the change. Give each rule one home.

### Local working documents

Keep research, drafts and plans in the ignored `.local/` directory. Do not commit
or force-add them. Move agreed decisions and their reasons into shared docs.
Local proposals need agreement before they become requirements. Shared docs
must work in a fresh clone and must not link to local notes.
