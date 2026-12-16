# lists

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

UTF-8 without BOM, LF line endings, stored as plain bytes: 44 lines, 992 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `fca9921457676c09cd592c3094dba77ae101c4c4a88591229b20b88450df2ff6`); it
was not derived from converter output.

## What this case checks

Task list items, ordered lists that start at 7 and use `1)` markers, `-`, `*`
and `+` bullets, nesting with two and four spaces, a loose item with two
paragraphs and an empty item.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
