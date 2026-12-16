# links

## Source

Synthetic sample created for this project for this case. It is not taken from any
third-party document, application export or download.

## Redistribution permission

The file was made for the project and is published with it under the MIT
licence (`LICENSE-MIT`). The permission covers `input.md` and the identical
`expected.md`.

## Personal data

None. The file holds no real names, postal addresses or identifiers; the only
e-mail address is `support@example.com` and all link addresses use the reserved
example.com and example.org domains.

## How the file was prepared

UTF-8 without BOM, LF line endings, stored as plain bytes: 35 lines, 1124 bytes.
No application export, no re-encoding and no normalization of whitespace or line
endings. `expected.md` is a byte-for-byte copy of `input.md`
(SHA-256 `093d20939889f299fae7f5bb4d0fe7fef7fa0ce7a22f2270207ee304598fa8e0`); it
was not derived from converter output.

## What this case checks

Inline links with a title, reference and shortcut reference links, autolinks
including `mailto:`, an image, destinations with a space, parentheses and `%20`,
nested brackets, code in link text and a raw HTML `<a>`.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.
