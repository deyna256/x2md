# Styles and symbols: water observation report

Original fictional document created for this test with LibreOffice Writer
26.8 through its UNO API and released under the repository's MIT OR Apache-2.0
terms. It contains Russian and English text, italic and bold formatting,
subscript and superscript, a table with pipes and a multiline cell, an external
link with query parameters, a numbered list and an embedded MathML formula.
The station and measurements are illustrative. No external resources are
needed at runtime.

The user reviewed the input and conversion result and identified the literal
entity spellings in the pH paragraph as incorrect in their Markdown viewing
application. `expected.md` records their approved alternative with `<`, `>`
and `&` in that paragraph. The exact test currently fails because x2md emits
`&lt;`, `&gt;` and `&amp;`. The user reported the issue in Obsidian reading mode without community plugins that change Markdown rendering. An isolated
Obsidian 1.15.0 profile and a CommonMark parser displayed the same conversion
with decoded symbols; the reason for the difference between environments is
not yet known. See `e2e/REPORT.md` for reproduction and the exact discrepancy.
