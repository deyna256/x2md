# unicode-astral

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

UTF-8 without BOM, LF line endings, stored as plain bytes: 22 lines, 779 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `d13008985743a5536e0705dbeb77d5b610cc08dd38d96c7d9416c6f78e0e4176`); it
was not derived from converter output.

## What this case checks

Emoji, a ZWJ sequence, a flag, a skin-tone modifier, a combining accent, U+2028
and U+2029 separators, mixed scripts with right-to-left Hebrew, and NFC and NFD
forms of the same word. It checks that no Unicode normalization happens.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
