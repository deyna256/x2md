# Formula placement: checking instrument readings

Original fictional document created for this test with LibreOffice Writer
26.8 through its UNO API and released under the repository's MIT OR Apache-2.0
terms. It contains Russian and English text, embedded MathML formulas inline,
in table cells and as separate expressions, including a fraction, indices,
powers and a square root. It also contains headings, a table, a numbered list
and an external link. Measurements are illustrative and no external resources
are needed at runtime.

The user reviewed the source and x2md result and approved a reference with a
normal space after the first inline formula. `expected.md` preserves that
reference. The exact test currently fails because x2md writes `&#32;` at this
position, which the user reported as incorrectly displayed. `e2e/REPORT.md`
records the exact difference and its classification.
