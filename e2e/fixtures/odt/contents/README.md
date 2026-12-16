# Stored table of contents: observatory session plan

Original fictional document created for this test with LibreOffice Writer
26.8 through its UNO API and released under the repository's MIT OR Apache-2.0
terms. It contains Russian and English text, a stored multi-level table of
contents with internal links and page numbers, headings, a table, a nested
list, an external link and an embedded MathML formula. The event, times and
quantities are illustrative. No external resources are needed at runtime.

The user reviewed the source and x2md output, noticed literal `&#9;` in the
contents, and preferred the proposed reference with readable page numbers,
nested entries and links to the Markdown headings. `expected.md` preserves
that reference. The exact test currently fails: x2md emits the stored Writer
identifiers without matching targets, loses the displayed hierarchy, and uses
numeric entities for tab characters. In an isolated Obsidian reading-mode check,
the original link did not navigate; three links in the proposed reference did.
Heading markup in the reference uses ordinary Markdown headings so Obsidian can
resolve the link targets. See `e2e/REPORT.md` for reproduction and the exact
differences.
