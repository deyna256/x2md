# body-only-script-and-style

## Source

Written by hand for this repository as a synthetic sample page. No
third-party material: no text, markup, script or style is taken from another
site or document.

## Redistribution permission

The page is original work of the project and is published with the project
under the MIT licence (`LICENSE-MIT`). The permission covers `input.html`, the
inline `script` and `style` blocks inside it and the derived
`expected.md`.

## Personal data

None. The page holds no names, e-mail addresses, telephone numbers, postal addresses or identifiers.

## How the file was prepared

Written by hand as UTF-8 text with LF line endings, no byte order mark and no
null bytes: 202 lines, 3519 bytes. The page is not exported from an
application and is not generated at run time; the test reads the stored bytes.

## What this case checks

Language: English. A body that consists only of script and style elements. The converter produces nothing, so the reference is an empty file without a final line break.

The page has no visible text at all, so the length of the input comes from the two elements the converter omits.

## Reference

`expected.md` was written from the page and `docs/guide.md` and compared
with the complete converter output. Syntax that the guide does not describe
(escaping, list markers, the table delimiter, padding of short rows) follows
the converter output after the page itself was checked against it.

## Documented limits that apply

`docs/guide.md` (HTML): x2md omits `script` and `style` content and never
fetches linked resources. The page is far below the 8 MiB input limit, the
128-level nesting limit and the 1,000,000-cell table budget.
