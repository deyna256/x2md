# Contributing to x2md

Write in plain English. Start with the [README](README.md) or
[conversion guide](docs/guide.md) for usage and format details.

## No signatures

Do not add generated-by lines, tool attribution or signatures to commits,
PRs, reviews, issues, comments, documentation or code.

## Issues

Check for an existing issue first. Use the [issue template](.github/ISSUE_TEMPLATE/issue.md)
and give each issue one outcome and a short title. Describe the problem, its
impact and how to check the fix. For conversion bugs, include the format,
x2md version, a small shareable input, and expected and actual Markdown.
Keep credentials and private content out of samples and logs.
Report security vulnerabilities privately to a maintainer.

Add one type label: `bug`, `feature`, `maintenance`, `docs` or `question`.
Add `ci` for CI/tooling work and `good first issue` for small, self-contained tasks.
Close duplicates and declined issues with the matching close reason.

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

| Command | Purpose |
| --- | --- |
| `just format` | Format Rust code |
| `just lint` | Check formatting and run Clippy on all targets |
| `just type` | Check all targets with Cargo |
| `just test` | Run unit tests, integration tests and doctests |
| `just build` | Build the release crate |

Install the PDF/DjVu tools and English/Russian OCR data listed in the
[guide](docs/guide.md#ocr-settings) before running integration tests.
For documentation changes, check links and formatting. Run
`cargo test --doc --locked` when a Rust documentation example changes.

### Tests

Put integration tests in [tests/](tests/) and unit tests beside the code they test.
Prefer tests through the public API. For regressions, use the smallest shareable
input and check the Markdown content or structure that broke.

## Pull requests

Use `#<issue_number>: <action>` as the title when linked to an issue, for example
`#10: stream UTF-8 text files as Markdown`. Use the
[PR template](.github/pull_request_template.md) to explain the problem, change
and checks. Add migration steps for breaking changes and `Closes #<number>`
when the PR completes an issue. Update the description and docs as the code changes.

Open work in progress as a draft. When ready, mark it ready for review and request
[@deyna256](https://github.com/deyna256) or another maintainer. Request another
review after addressing their findings.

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

- The PR explains changes to the public API or format behavior.
- Errors say what failed and where, without private document content.
- New behavior has a test.
- [Required checks](#checks) pass.

## Releases

Update the version in `Cargo.toml` and `Cargo.lock` together. From a clean `main`,
open [Actions → Release](https://github.com/deyna256/x2md/actions/workflows/release.yml)
and select **Run workflow**. Enable **Run release checks without publishing**
to test the release without publishing or creating a tag.

The workflow runs CI and checks the package with `just publish-check`. A full
release publishes to crates.io, tags the tested commit as `v<version>` and creates
a GitHub Release. Pre-release versions are marked on GitHub. An existing tag
and published crate must match the tested commit. To retry, use **Re-run failed
jobs** on the original run.

Publishing uses the configured [crates.io Trusted Publisher](https://crates.io/docs/trusted-publishing):
repository `deyna256/x2md`, workflow `release.yml`, environment `crates-io`.
GitHub OIDC provides a short-lived credential; no repository token secret is needed.
`just package` builds and verifies a local `.crate` archive.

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
