# large-multibyte-boundary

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

Assembled by a one-off Python script kept in the ignored `.local/` directory
(`generate-large-multibyte-boundary.py`), which is not part of the repository
and reproduces these bytes. UTF-8 without BOM, LF line endings, stored as plain
bytes: 2823 lines, 71715 bytes. No application export, no re-encoding and no
normalization of whitespace or line endings. `expected.md` is a byte-for-byte
copy of `input.md`
(SHA-256 `1b2b4f80c1a886184ad218d749041f8a101387b2443f388182669b1965cb441f`); it
was not derived from converter output.

## What this case checks

A collection of notes of 71715 bytes in which a four-byte emoji starts at byte
offset 65535 (0-based), so it straddles the 64 KiB boundary of the text reader's
first read. It checks that a multi-byte character split across two reads is
decoded without loss.

## Documented limits that apply

`docs/guide.md` (Markdown and plain text): x2md copies UTF-8 text unchanged,
including Markdown syntax, blank lines, trailing spaces and original line
endings. The guide states no size limit for this format. Invalid or truncated
UTF-8 produces an `InvalidDocument` error; this file is valid UTF-8.

The reader reads bounded chunks (a 64 KiB buffer in `src/text.rs`). The emoji at
byte offset 65535 straddles the first full 64 KiB read; a shorter first read
would not exercise the split, and the case would still pass.
