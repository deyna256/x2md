# Visible and hidden fields: exhibition preparation

Original fictional document created for this test using LibreOffice Writer
26.8 through its UNO API and released under the repository's MIT OR Apache-2.0
terms. It contains Russian and English text, two visible input fields, a fixed
date field, a conditional hidden-text field, headings, a table, a nested list,
an external link and an embedded MathML formula. The event, date and quantities
are illustrative. No external resources are needed at runtime.

The input and the complete Markdown result were reviewed and approved by the
user. `expected.md` preserves that approved result byte for byte. The two visible
fields and date are present; the hidden marker is not included. Writer stored
the hidden marker in the field's attribute without a text child, so this case
does not by itself prove suppression of a hidden field containing cached text.
