# blockquote-and-html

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

UTF-8 without BOM, LF line endings, stored as plain bytes: 33 lines, 903 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `3101435274bb9e16a5e959e0e93ede489478801ff97982eaefaa35eca90a9ca4`); it
was not derived from converter output.

## What this case checks

Nested block quotes with a lazy continuation, a raw HTML block, an HTML comment,
and `script` and `style` blocks that contain Markdown syntax. It checks that raw
HTML is copied unchanged.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
