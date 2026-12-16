# readme-like-ru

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

UTF-8 without BOM, LF line endings, stored as plain bytes: 49 lines, 1220 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `73521300c261e4e68b9c21602993ed96139b4270e9fa0d587059773cb1c9df93`); it
was not derived from converter output.

## What this case checks

A complete Russian README-style document: h1–h3 headings, bullet and numbered
lists, inline links, a fenced code block, a table, blank lines and a hard break
made of two trailing spaces. It covers the constructs this issue requires in one
file and checks that they are copied byte for byte.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
