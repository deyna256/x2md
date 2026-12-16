# Markdown syntax inside code blocks

This page is a sample for the HTML end-to-end tests of the converter. It checks that a code block which contains Markdown syntax is copied literally, so that a heading marker, a list marker and a fence stay text instead of becoming structure.

The listings below are written by hand for this sample. They show what a page looks like when a document about Markdown is itself converted, and they are the kind of content that breaks a converter which escapes too much or too little.

## A document inside a block

The first listing is a small Markdown document. Every line of it would become structure if it were outside the block, and every line has to stay text inside it.

```
# Release notes for the tool

The tool renames files in bulk.

* It reads a directory.
* It builds the new names.
* It shows a preview.

See [the manual](https://example.org/manual) for the details.

| Option | Meaning |
| - | - |
| prefix | text added in front |
| suffix | text added at the end |
```

The table inside the block is a table only for a reader who reads the block as Markdown. In the result it is four lines of text, and the vertical bars are ordinary characters.

## A fence inside a block

The second listing contains a fenced block of its own. The outer fence has to be longer than the inner one, otherwise the inner fence would close the block early.

````
Here is a short document with a fenced block:

```text
This text is inside the inner fence.
```

The outer block continues after the inner one.
````

The converter chooses the length of the outer fence from the content of the block. Nothing else about the block changes: the lines keep their order, and the inner fence keeps its three backticks.

## Tags as text

The third listing contains markup that is written as text. In the source page the angle brackets are written as entities, so the browser shows the characters instead of building elements.

```
<div class="note">
  <p>This paragraph is text inside a code block.</p>
  <ul>
    <li>It is not a list.</li>
  </ul>
</div>

<script>
  var marker = "this is text, not a script";
</script>
```

The result shows the angle brackets as characters. A converter that dropped them would lose the most important part of the listing, and a converter that turned them into elements would lose the indentation around them.

## Characters that matter

Three kinds of characters appear in the listings: the hash sign at the start of a line, the asterisk at the start of a list item, and the backtick in a fence. None of them is special inside a code block.

The same is true for the vertical bar and the square brackets of a link. They are written here on purpose, so that a converter which escapes them inside a block is caught by this page.

## What the result has to keep

The result contains the three blocks with their lines in the same order, with the same indentation and with the same characters. The fence around the second block is longer than the fence around the other two, because its content needs it.

The paragraphs between the blocks stay paragraphs. Nothing from inside a block leaks into the text around it, and nothing from the text around a block leaks into it.

## A larger document inside a block

The fourth listing is a longer Markdown document. It contains every marker that a converter could mistake for structure, in one place.

````
# Notes about the archive

The archive is built from the sources in this folder.

## What is inside

* The sources of the tool.
* The fixtures used by the tests.
* The documentation of the format.

## What is not inside

* Build output.
* Temporary files.
* Local configuration.

### Links

See [the manual](https://example.org/manual) and
[the changelog](https://example.org/changelog) for details.

### A table

| Column | Meaning |
| - | - |
| name | the name of the item |
| size | the size in bytes |

### A fence

```text
The inner fence is part of the text.
```

### A rule and a quotation

---

> The archive is built from the sources in this folder.
````

The listing shows that the markers do not depend on the size of the block. A longer document with the same markers behaves exactly like the short one.

## Characters that are not markers

Not every special character is a marker. A plus sign, a dash inside a word and a colon at the end of a line are ordinary characters, and the listings contain them as well.

The distinction matters, because a converter that escapes too much would fill the result with backslashes that nobody asked for. Inside a code block nothing is escaped, and nothing is added.

## What the result has to keep

The result contains four blocks. Two of them are wrapped in a fence of three backticks, and the two whose content contains a fence of three backticks are wrapped in a longer fence.

The lines inside the blocks keep their order, their indentation and their characters. The paragraphs around the blocks stay paragraphs.

A reader who copies a block out of the result gets exactly the text that was written in the source page, which is the whole purpose of a code block.

The last word of the page belongs to the block, not to the converter.
