# Links and symbols: exhibition catalogue checklist

Original fictional document created for this test with LibreOffice Writer
26.8 through its UNO API and released under the repository's MIT OR Apache-2.0
terms. It contains Russian and English text, HTTPS and mailto hyperlinks with
punctuation and query parameters, an FTP hyperlink, Markdown punctuation in
text and table cells, a numbered list and an embedded MathML formula. The
addresses and catalogue are illustrative; tests do not fetch external resources.

The input and the complete Markdown result were reviewed and approved by the
user. `expected.md` preserves that approved result byte for byte. The FTP URL
is not among the supported link schemes: the converter keeps its label, omits
the destination and reports `odt_skipped_link`. The named test uses the golden helper for Markdown and separately asserts
the warning through the public API.
