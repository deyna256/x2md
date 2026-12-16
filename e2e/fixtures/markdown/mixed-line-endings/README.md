# mixed-line-endings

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

UTF-8 without BOM, mixed line endings (9 LF, 5 CRLF and 1 lone CR; the file ends
with CRLF), stored as plain bytes: 14 lines, 263 bytes. No application export,
no re-encoding and no normalization of whitespace or line endings. `expected.md`
is a byte-for-byte copy of `input.md`
(SHA-256 `8fd72dae0706e7040e84fb835b7d2d425f67624fbad02d9fd91481e0784fb987`); it
was not derived from converter output.

## What this case checks

LF, CRLF and one lone CR in a single file that ends with CRLF. It checks that
every original line ending is kept.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
