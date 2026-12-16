# blank-lines-and-trailing-spaces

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

UTF-8 without BOM, LF line endings and no final newline, stored as plain bytes:
15 lines, 383 bytes. No application export, no re-encoding and no normalization
of whitespace or line endings. `expected.md` is a byte-for-byte copy of
`input.md`
(SHA-256 `96f96b3812b1dbc252b37d609f9259d144d41a894e0207871b8be112d5d0a25a`); it
was not derived from converter output.

## What this case checks

Three blank lines in a row, a line of spaces, a line with a tab, trailing spaces
of two and four characters, a trailing tab and a file without a final newline.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
