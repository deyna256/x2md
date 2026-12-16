# fenced-code

## Source

Synthetic sample created for this project for this case. It is not taken from any
third-party document, application export or download.

## Redistribution permission

The file was made for the project and is published with it under the MIT
licence (`LICENSE-MIT`). The permission covers `input.md` and the identical
`expected.md`.

## Personal data

None. The file holds no names, addresses or identifiers.

## How the file was prepared

UTF-8 without BOM, LF line endings, stored as plain bytes: 47 lines, 625 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `99ca05b32b18695c525b01d7ab18a18ae264c1d0eacc15d0748ce8b6b1dc0064`); it
was not derived from converter output.

## What this case checks

Backtick and tilde fences with info strings, a four-backtick fence that contains
a three-backtick fence, an indented code block, code with Markdown syntax and a
`<script>` tag, and a fence that stays open to the end of the file with a blank
line inside it.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
