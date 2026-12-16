# Голос рассказчика

Original fictional chapters authored for this x2md test and released under the repository MIT OR Apache-2.0 terms. The EPUB package is self-contained; external links are examples and are not fetched. The reference is authored from the chapter contents and the x2md guide, independently of converter output.

The package is EPUB 3.0 and was validated with EPUBCheck 5.4.0 without errors or warnings. The package checks `repeated-chapter`; its declared spine sequence is `a, b, expanded`. It contains Russian and English text, headings and links, and combines scenario-specific structures. See `e2e/REPORT.md` for validation and conversion findings.

The valid book has three distinct spine references. `repeated-reference/input.epub`
is a separate intentionally nonconforming edge case with the first itemref
repeated, rejected by EPUBCheck RSC-005. It tests repeated-read behavior.
