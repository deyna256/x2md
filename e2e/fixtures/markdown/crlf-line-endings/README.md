# crlf-line-endings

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

UTF-8 without BOM, CRLF line endings on every line, including the final one,
stored as plain bytes: 12 lines, 344 bytes. No application export, no
re-encoding and no normalization of whitespace or line endings. `expected.md` is
a byte-for-byte copy of `input.md`
(SHA-256 `18e20b588e089df74b3b2c6a0554b22a2f307f0fd3576c9a0e522080955332b4`); it
was not derived from converter output.

## What this case checks

A short document that uses CRLF on every line, including a hard break with two
spaces before CRLF and the final CRLF. It checks that line endings are not
normalized.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
