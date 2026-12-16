# Markdown syntax inside script and style

This page is a sample for the HTML end-to-end tests of the converter. It checks that Markdown syntax written inside a script or a style element never reaches the result, so a heading marker, a list marker, a link, a table row and a fence stay hidden.

The visible part of the page is short on purpose. Everything that looks like Markdown on this page is inside the two elements that the converter omits, and the result contains only the heading and the paragraphs that a reader can see.

## What is hidden

The style element of this page holds rules whose content property contains Markdown syntax. Those rules are never applied to anything in the sample, and their text is not part of the document body.

The script element holds a template that is assembled from strings with Markdown syntax. The script is never executed by the converter, and its text is not part of the document body either.

## What is visible

Everything in this section and in the sections above is visible. It is plain text without any markup, so the result of the conversion is easy to read and easy to compare with the source.

The visible text contains the words heading, list, link, table and fence, but it contains no markers of Markdown syntax. That makes the difference between the hidden and the visible part obvious in the result.

### A third level heading

The page also carries a heading of the third level, so that the visible part has a hierarchy of its own. The hidden part has no headings at all, because a heading inside a script is text, not structure.

Nothing else on this page needs to be converted. The sample exists to show that the converter keeps the visible text and drops the hidden text, without adding anything of its own.
