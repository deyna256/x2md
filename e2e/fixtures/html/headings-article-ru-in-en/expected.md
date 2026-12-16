# Notes on Russian typography

This page is a sample for end-to-end converter checks. It checks that the translated article maintains the hierarchy of headings from the first to the third level, and the paragraphs below them appear in the result in the same order and without distortion.

Typography is a set of small rules that make text easier to read. These rules do not argue about the meaning: they only talk about how to place spaces, quotes and dashes so that the eye does not stumble out of the blue.

Below are notes about four things that are most often found in Russian text: quotation marks, dashes, the letter е and non-breaking spaces. Each note is short because the rules are simple.

## Quotes

In Russian text, the main quotation marks are guillemets (« »). They open and close in different directions, and therefore cannot be confused with an apostrophe or quotation marks from English text.

If more quotation marks are needed inside the guillemets (« »), low-high quotes („ “) are placed. For example: “He said “hi” and left.” The second level of quotation marks is required, otherwise it is difficult for the reader to understand where direct speech ends.

Quotes are not needed in code or file names. The folder name is written as it is, without guillemets (« »), because the quotation marks there would be part of the name, and not a text design.

### Most common mistakes

The most common mistake is English quotation marks in Russian text. They look the same at the beginning and at the end, and the reader has to count them to figure out where the quote opens.

The second mistake is the quotation marks around a word that already has its meaning. If the word is already at the beginning of the sentence or indented, quotation marks only get in the way.

## Dash and hyphen

A dash is a character that is separated by spaces on both sides. A hyphen is a short character that is not separated by spaces and serves only to connect parts of a word: “in Russian,” “because of,” “someone.”

A dash is placed between the subject and the predicate when there is no verb between them: “A dash is a pause sign.” It also separates the introductory construction: “It would seem that everything is simple - but it is not.”

In lists, a dash is placed at the beginning of a line if the list is created manually. In automatic lists, dashes are not needed: there is a marker that is placed by the program.

### Em dash and en dash

In Russian text, an em dash is usually used. The en dash remains for numeric ranges: “pages 10–15”, “years 1990–1995”. There are no spaces in such places.

If you don't have the required symbol at hand, it is better to use a hyphen with spaces than to leave the text without a symbol. But in a finished publication such a compromise is unacceptable: the text must be proofread.

## Letter e

The letter e is a separate letter of the alphabet, and not a decoration above the letter e. The words “flight”, “tree”, “volume”, “reception” without it are read differently, and sometimes are understood differently: “everything” and “everything” are different words.

In the text that is being prepared for publication, e is placed wherever it appears. An exception is made only for surnames and names, where traditionally they are written e, and for texts that, for technical reasons, cannot contain this sign.

When converting documents, the letter ё is often lost: old encodings do not contain it, and automatic replacement does not always work. Therefore, its presence in the result is a simple and reliable sign that the text arrived without distortion.

### How to check text on ё

The easiest way is to look for words in the text where the letter e is stressed. If there are a lot of such words, but there are none of them, the text is either intentionally depleted or has lost its sign during recoding.

The second way is to check the text with the original source. If there is an e in the original source, but as a result it is not there, it means that the conversion was lossy, and this is a reason to figure out at what step the sign disappeared.

## Non-breaking spaces

A non-breaking space is placed where a line break would be an error: after a preposition, before a number with a unit of measurement, between initials and surname. It is not visible in the text, but holds the words together.

Too many non-breaking spaces are no less harmful than their absence: the line stops wrapping and empty spaces appear on the screen. The rule is simple - place them only where transfer is truly unacceptable.

*   After short prepositions and conjunctions: “in the house”, “and sound”.
*   Before the number with the unit of measurement: “5 kg”, “20 pages”.
*   Between the initials and surname in the signature.
*   In abbreviations that cannot be broken: “and so on.”

These four notes do not exhaust typography, but cover cases that occur in any text. The rest is a matter of attentiveness and the habit of proofreading the result before publication.

## Proofreading

Proofreading is the final pass through a text that is done by a person, not a program. The program catches extra spaces and missing quotes, but does not catch semantic errors and poor word order.

It’s better to read out loud: this way you can hear repetitions, long periods and places where the text stumbles. If a phrase has to be reread twice, it needs to be rewritten and not left to the reader.

Proofreading is done after the text has been collected in its entirety. Editing individual paragraphs as you write produces smooth text that falls apart when assembled into a document.

### What do they check first?

They check quotes and dashes first, because they break most often and are immediately noticeable. Then there are spaces around punctuation marks and non-breaking spaces in numbers.

After this, read the text for repetitions. A word that appears in neighboring sentences is replaced or removed from one of the sentences.

### What is the last thing to check?

Lastly, the letter ё and abbreviations are checked. These errors are not visible during a quick reading, but they are the ones that betray negligence when the text is published.

It is useful to compare the result with the original source line by line. This way, not only lost characters are found, but also missing paragraphs, which is much more important.

## Text and conversion

When converting a document to another format, typography suffers first. Quotation marks become straight lines, dashes become hyphens, and non-breaking spaces disappear.

Therefore, the conversion result is always read again, even if the original text has been read. The tool does not know which characters are important to the author, and replaces them with those that are easier to process.

## Lists and enumerations

In lists, typography is no less visible than in paragraphs. A clause begins with a small letter if it continues a sentence, and with a capital letter if it is independent. You cannot mix both rules in one list.

Punctuation is placed at the end of a clause only when clauses end with a period. If the items are short and without a period, then the entire list looks easier.

### Numbering

A numbered list reads like an order of actions, while a bulleted list reads like a set of equal things. Numbering is appropriate where order changes meaning: in instructions, in recipes, in installation steps.

If the order is not important, numbering only gets in the way: the reader begins to look for a connection between neighboring points that does not exist.

### Nested Lists

A nested list is a sign that the material should be divided into sections. One level of nesting is acceptable, two is already a reason to think about the structure of the document.

Each nesting level should differ from the neighboring one not only in indentation, but also in wording: the level heading speaks about the topic, and the paragraph speaks about a specific subject.
