# Contributing to x2md

Use plain English in issues, commits, documentation and code comments. See the [conversion guide](docs/conversion.md) for the public API.

## No signatures

Do not add generated-by lines, tool attribution footers or similar signatures anywhere: not in commits,
pull requests, reviews, comments, issues, documentation or code.

## Issues

Check for an existing issue before opening one. Give each issue one clear outcome and a short title
that describes the problem or intended change.

Report security vulnerabilities privately to a maintainer.

Use the [issue template](.github/ISSUE_TEMPLATE/issue.md) to describe the problem, its impact and how someone can tell it is fixed. For conversion bugs,
include the input format, a small shareable sample and the expected and actual Markdown.

Keep the issue self-contained. Add examples, relevant links and scope limits when useful.
Keep credentials and private document content out of examples and logs.

Give each issue one type label: `bug`, `feature`, `maintenance`, `docs` or `question`. Add `ci` for CI
and developer tooling, and `good first issue` for small, self-contained tasks. Close duplicates and
declined issues with the matching close reason instead of a label.

## Branches

For issue work, branch from `main` and use only the issue number as the branch name. For issue #1:

```sh
git switch main
git switch -c 1
```

Keep the branch focused on its issue. For work without an issue, use a short descriptive name
such as `readme-typo`.

## Commits

Write one line in English, starting with the issue number and an action, for example
`#1: preserve headings when converting DOCX`. For work without an issue, omit the
number, as in `fix a typo in the README`.

Keep each commit focused. Inspect the staged diff. Omit the commit body and [signatures](#no-signatures).

## Checks

Use stable Rust with rustfmt and Clippy, and install `just`.
Run `just ci` before submitting code changes. The [CI workflow](.github/workflows/ci.yml)
runs the lint and test [recipes](Justfile) on pull requests and also builds the release crate on `main`.

| Command | Purpose |
|---|---|
| `just format` | Format the source with rustfmt |
| `just lint` | Check formatting and run Clippy on all targets |
| `just type` | Check all targets with Cargo during development |
| `just test` | Run unit tests, integration tests and doctests |
| `just build` | Build the release crate |

For documentation changes, check affected links and formatting. Run `cargo test --doc --locked`
when a Rust documentation example changes.

## Releases

The release workflow builds the crate from `main`, runs the test suite and
checks the package with `just publish-check`. The version comes from
`Cargo.toml`. Update it and `Cargo.lock` together before releasing a new
version. `just package` builds and verifies the local `.crate` archive.

### First publication on crates.io

1. Sign in to crates.io with GitHub and verify your email. Create a short-lived
   API token with the `publish-new` scope for `x2md`, then run `cargo login`
   locally and paste the token at the prompt.
2. From a clean checkout of the intended release commit on `main`, run
   `just publish-check`, then `just publish`. Revoke the bootstrap token
   after the upload.
3. In the crate's settings on crates.io, add a GitHub Actions trusted publisher
   with repository `deyna256/x2md`, workflow filename `release.yml` and
   environment `crates-io`. The workflow obtains a short-lived publishing
   credential through GitHub OIDC. No repository token secret is needed.

### Run a release

Open [Actions → Release](https://github.com/deyna256/x2md/actions/workflows/release.yml),
choose `main` and select **Run workflow**. Select **Run release checks without
publishing** for a preview. A preview runs CI and verifies the package without
creating a tag or publishing a release.

A release publishes missing versions to crates.io. After publication, it tags
the tested commit as `v<version>` and creates a GitHub Release with generated notes. Run the
workflow on the bootstrap commit to create its tag and GitHub Release.
Pre-release versions are marked as such on GitHub. Use **Re-run failed jobs**
on the original run to retry the same commit. An existing tag must point to
that commit.

[crates.io Trusted Publishing](https://crates.io/docs/trusted-publishing)

## Tests

Put Rust integration tests in [tests/](tests/) and unit tests alongside the code they exercise.
Test through the public interface where possible. For a conversion regression,
use the smallest shareable input that reproduces it and check the affected Markdown content
or structure.

## Pull requests

For a pull request linked to an issue, use `#<issue_number>: <action>` as the title.
Write the action in plain English, for example `#10: stream UTF-8 text files as Markdown`.

Use the [pull request template](.github/pull_request_template.md). Explain the problem, the
change and how you checked it. Include migration steps for breaking changes. Link the issue
with `Closes #<number>` when the PR completes it. Keep the description and docs current as you
revise the code.

Open the pull request as a draft while the work is in progress. When it is ready, mark it ready for review
and request a review from [@deyna256](https://github.com/deyna256) or another maintainer. Do this again after you address
the review's findings, so the reviewer knows the pull request is ready for another look.

## Reviews

Review the change against the issue and the [review checklist](#review-checklist). Explain what
happens, why it matters and how you checked it.

Put every code-anchored finding in an inline comment on the line it concerns and keep the review body
for the verdict and for anything that spans files. Mark a finding that is not blocking with one of
these prefixes:

- **Nit:** small or stylistic; the author may skip it.
- **Question:** you need an answer before you can judge the code.

Everything else blocks the merge until it is resolved.

Use these sections in the review body, and omit a section with nothing in it:

- **Summary:** one sentence on what the change does and whether it is ready.
- **Blocking:** one item per problem, each with `file:line`, the consequence and a concrete fix or check.
- **Non-blocking:** nits, questions and follow-ups worth recording.
- **Checked:** the commands you ran and anything you could not verify.

Request changes only when a finding is blocking. Approve when the rest are nits and say which ones you
expect to be handled. Take work outside the scope of the pull request to a separate issue and link it
instead of growing the review. Do not [sign](#no-signatures) the review or its comments.

### Review checklist

- Explain changes to the public API or the handler contract in the pull request.
- Errors say what failed and where. Keep private document content out of diagnostics.
- New behaviour has a test.
- The [checks for the affected code](#checks) pass.

## Documentation

Keep shared documentation in Markdown. Distinguish planned behaviour from what the code implements.

| document | covers |
|---|---|
| [README](README.md) | what x2md is and how to start |
| [Conversion guide](docs/conversion.md) | public API, format support and runtime dependencies |
| [Benchmark](docs/benchmarks/README.md) | PDF measurements and methodology |
| [CONTRIBUTING.md](CONTRIBUTING.md) | how to propose, make and review a change |

Update affected docs and links in the same change. Give each rule one home.

### Local working documents

Use `.local/` at the repository root for research, drafts and development plans; for example,
`.local/research/` and `.local/plans/`. Git ignores this directory. Do not commit it or force-add its
contents.

Move accepted decisions and their essential reasons into shared documentation. Local proposals do not
become requirements without agreement. Shared docs must not require or link to local notes: a fresh
clone must contain everything needed to understand and work on the project.
