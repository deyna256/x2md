# code-with-markdown-syntax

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
null bytes: 200 lines, 6177 bytes. The page is not exported from an
application and is not generated at run time; the test reads the stored bytes.

## What this case checks

Language: English. Code blocks that contain Markdown syntax: heading markers, list markers, a link, a table, a fence, a rule, a quotation and tags written as text. The case checks that none of it becomes structure and that a block which contains a fence gets a longer fence.

## Reference

`expected.md` was written from the page and `docs/guide.md` and compared
with the complete converter output. Syntax that the guide does not describe
(escaping, list markers, the table delimiter, padding of short rows) follows
the converter output after the page itself was checked against it.

## Documented limits that apply

`docs/guide.md` (HTML): x2md omits `script` and `style` content and never
fetches linked resources. The page is far below the 8 MiB input limit, the
128-level nesting limit and the 1,000,000-cell table budget.
