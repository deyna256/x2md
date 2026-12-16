# Speaker notes and XY data: seedling observations

Original fictional presentation created for this test with PptxGenJS and
python-pptx, then opened and saved in LibreOffice Impress 26.8 through UNO.
It is released under the repository's MIT OR Apache-2.0 terms. `source.pptx`
is the editable version before the Impress round trip. The five slides contain
Russian and English text, a list, a table, speaker notes and an XY chart with
separate X coordinates per series. The measurements are illustrative; tests do
not download or recalculate chart data.

The user reviewed the source and x2md result, rejected the initially emitted
layout, and accepted the proposed compact reference for now. `expected.md`
keeps chart data in a Markdown table and notes after their respective slides,
groups related text, and omits excess blank lines. It differs from the current
converter output, so the exact test fails. The missing visual chart and layout,
source-order behavior, and exact differences are documented in `e2e/REPORT.md`.
