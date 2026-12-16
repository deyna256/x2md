# Heading levels in one document

This page is a sample for the HTML end-to-end tests of the converter. It checks that a single document can carry all six heading levels, one after the other, and that each level keeps its own depth in the Markdown result.

A document that uses every level is unusual in real life, but it is the clearest way to see how a converter treats the hierarchy. Each section below explains what the level is for, so the page reads like a short style guide rather than a list of markers.

## Level two

The second level names a section of the document. A long article usually has between three and eight sections of this kind, and each of them can stand on its own when the reader skims the page.

When a section grows past a few screens, it is split with a third level heading instead of a new second level heading, so the reader can still see the shape of the whole document in one glance.

### Level three

The third level names a part of a section. It is the deepest level that most documents need, because a reader can hold that much structure in memory while reading.

A third level heading that repeats the words of its parent is a sign that the section should have been a paragraph instead. The heading should add information, not repeat it.

#### Level four

The fourth level is used inside long reference documents, where a section has to be divided again. It is common in manuals and in specifications, and rare in articles.

At this depth the reader has usually lost the outline of the document, so a table of contents at the top becomes more useful than the headings themselves.

##### Level five

The fifth level appears in generated documentation, where the structure comes from the source code rather than from an author. A parameter of a function, a field of a record or a nested option can each earn a heading of this depth.

Authors who reach the fifth level by hand should ask whether the document has grown too deep. The answer is often that two documents would be easier to read than one.

###### Level six

The sixth level is the last one HTML offers. It is the level of the smallest note that still deserves a heading of its own, such as a remark about one field of a form.

Converters that keep the depth of the heading let the reader see this difference. A converter that flattens the hierarchy would make the last four sections look identical, and the document would lose the structure it was written with.

## Writing the headings

A heading is a short noun phrase. It names the thing the section is about, and it does not try to explain it. The explanation belongs in the paragraphs below.

Headings in one document should follow one pattern. If most of them start with a verb, a heading that starts with a noun looks out of place even when it is accurate.

### Headings and paragraphs

Every heading in a well written document is followed by at least one paragraph. A heading with nothing under it is a promise the document does not keep.

The first paragraph after a heading should be readable on its own, without the heading, because many readers arrive in the middle of the page from a search result.

#### Headings in a table of contents

A table of contents is built from the headings, so a heading that is too long shows up twice: once in the text and once in the list. Keeping headings short keeps both places readable.

##### Numbering the headings

Numbered headings help when the document is discussed in a meeting, because a number is shorter to say than a title. Numbering is only useful while the numbers stay stable, which means the document must not be reordered often.

###### A note about depth

The deepest level on this page exists to show that all six levels survive the conversion. In a real document it would be used sparingly, and usually only in material that is generated rather than written.

## Appendix

The appendix repeats the hierarchy in a second order, so that a reader who compares the two parts of the page can see that the level of a heading is decided by the tag and not by its position in the document.

Every heading below is followed by a paragraph that explains what kind of text belongs under it. The text is short, because the point of the appendix is the structure, not the content.

### Second level in the appendix

A section of the appendix, at the same depth as the sections above. The wording differs, the depth does not.

#### Third level in the appendix

A part of that section. The heading is one level deeper than the one before it, and the converter has to show the difference.

##### Fourth level in the appendix

A note inside the part. Readers who scan the page see a smaller heading and expect a smaller topic, which is exactly what they get.

###### Fifth level in the appendix

The last level again. Two headings of the same depth appear on this page, and both must come out with the same number of markers.

## How the page was written

The page was written by hand for the test suite. It uses no external material, and every sentence on it exists to give the headings something to carry into the Markdown result.

The order of the levels on the page is the order a reader would meet them in a well structured document, with one exception: the appendix starts again at the second level, which is what happens when a document grows after its first draft.

A converter that keeps the depth of every heading produces a result that can be pasted into any Markdown tool and still show the same outline. A converter that flattens the hierarchy would turn this page into a flat list of bold lines, and the reader would have to guess which section belongs to which.

The paragraphs are deliberately plain. They contain no links, no code and no special characters, so the only thing the result can be judged on is the heading depth and the order of the text.

That is also why the page repeats the same idea in several words: a reader who skims it should still understand what each level is for, and a reviewer who reads the Markdown result should be able to check the depth without opening the HTML.

The last paragraph of the page closes the structure. After it the document ends, and the Markdown result ends with it, without any trailing heading or empty section.

## What a reader takes from the page

A reader who has been through this page knows what each level is for, and that is all the page claims to teach. The headings are the lesson; the paragraphs are the examples.

The same page can be read in two directions. From the top it is a style guide, and from the bottom it is a reminder that the deepest levels exist and are used rarely.

Nothing on the page depends on the converter being right about anything else. There are no links to resolve, no code to fence and no table to align, so a difference in the result can only come from the heading depth or from the order of the text.

That property is what makes the page useful as a test case. A change in the converter that touches headings shows up here as a changed number of markers, and a change that touches the order of blocks shows up as two paragraphs that swapped places.

The page ends here, with a heading of the sixth level above and nothing after it.
