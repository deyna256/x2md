# table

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

UTF-8 without BOM, LF line endings, stored as plain bytes: 24 lines, 890 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `446a3f92a62c19c5bddd263f572734244fb3a7374357bb3266b8b92aa49f4f1f`); it
was not derived from converter output.

## What this case checks

Pipe tables with left, right and center alignment, an escaped `\|`, code and
links in cells, rows with fewer and more cells than the header, and empty cells.
It checks that tables are not rebuilt.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
