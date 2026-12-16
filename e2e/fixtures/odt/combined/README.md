# Combined table content: garden seed delivery

Original fictional document created for this test with LibreOffice Writer
26.8 through its UNO API and released under the repository's MIT OR Apache-2.0
terms. It contains Russian and English text, headings and a table whose cells
combine a nested numbered list, an embedded MathML formula, a link, styled text
and multiple paragraphs. Another numbered list and an external link follow
the table. The delivery, numbers and addresses are illustrative; tests do not
fetch external resources.

The user reviewed the source and x2md result and requested the nested numbered
list and a normal space after the formula. `expected.md` preserves the approved
reference using HTML list elements within the Markdown table; nesting was
checked in Obsidian reading mode. The exact test currently fails: x2md emits
the list items as flat text with `<br>` and writes `&#32;` after the formula.
See `e2e/REPORT.md` for reproduction and the exact discrepancy.
