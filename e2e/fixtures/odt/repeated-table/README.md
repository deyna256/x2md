# Repeated table rows: field equipment log

Original fictional document created for this test with LibreOffice Writer
26.8 through its UNO API and released under the repository's MIT OR Apache-2.0
terms. It contains Russian and English text, headings, a table, a nested list,
an external link and an embedded MathML formula. The equipment and quantities
are illustrative; tests do not fetch external resources.

`writer-source.odt` is the Writer-saved document containing three identical
reserve rows. In `input.odt` those rows are encoded as a single ODF row with
`table:number-rows-repeated="3"`; the other document content is unchanged.
The ONLYOFFICE importer expanded the row into three; the installed LibreOffice
Writer displayed one row for that compact representation.

The user reviewed the source and x2md result and approved the result as
`expected.md`. The expected Markdown contains three reserve rows. The named
golden test compares the complete Markdown byte for byte.
