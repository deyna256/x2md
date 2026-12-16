# cyrillic

## Source

Synthetic sample created for this project for this case. It is not taken from any
third-party document, application export or download.

## Redistribution permission

The file was made for the project and is published with it under the MIT
licence (`LICENSE-MIT`). The permission covers `input.md` and the identical
`expected.md`.

## Personal data

None. The file holds no names, addresses or identifiers; link addresses use the
reserved example.com domain.

## How the file was prepared

UTF-8 without BOM, LF line endings, stored as plain bytes: 29 lines, 1074 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `569cead8cd17d8184b795407428db3d126beb00ac49282ca7452d1cfb1db2fcc`); it
was not derived from converter output.

## What this case checks

Cyrillic text in a heading, a paragraph, a list, a code block and a link, with
`ё`, «ёлочки», „лапки“, an em dash and a non-breaking space (U+00A0).

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
