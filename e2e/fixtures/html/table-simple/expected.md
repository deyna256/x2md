# Tables with a header row

This page is a sample for the HTML end-to-end tests of the converter. It checks that a table with a header row in thead and data rows in tbody keeps every cell, in the same order, with the header row first in the result.

The six tables below describe a fictional document converter. The data is invented for the sample, and no real product is described here.

## Input formats

The first table lists the formats the converter reads. Every row has the same number of cells, and the header row names the columns.

| Format | Extension | Structure | Notes |
| - | - | - | - |
| Plain text | .txt | None | Copied unchanged |
| Markdown | .md | None | Copied unchanged |
| HTML | .html | Body elements | Whole page is read |
| CSV | .csv | Records | First record is the header |
| TSV | .tsv | Records | Tab separated fields |
| Word | .docx | Paragraphs and tables | Styles are ignored |
| OpenDocument | .odt | Paragraphs and tables | Styles are ignored |
| Presentation | .pptx | Slides | One section per slide |
| PDF | .pdf | Text layer | Needs an external tool |
| E-book | .epub | Chapters | Reading order from the spine |
| Scan | .djvu | Pages | Needs an external tool |

The extension column exists because the converter decides the format from the content, not from the name, and the table shows what a reader sees when the two disagree.

## Output options

The second table lists the options that change the result. Each row names an option, the value it accepts and what the value does.

| Option | Values | Effect |
| - | - | - |
| headings | keep, drop | Keeps or removes the heading markers |
| lists | keep, drop | Keeps or removes the list markers |
| tables | keep, drop | Keeps or removes the tables |
| links | keep, labels | Keeps the address or only the label |
| code | fenced, indented | Chooses the shape of a code block |
| images | keep, drop | Keeps or removes the image references |
| footnotes | keep, drop | Keeps or removes the notes |
| metadata | keep, drop | Keeps or removes the front matter |
| line breaks | keep, join | Keeps or joins the hard breaks |
| empty cells | keep, fill | Keeps the empty cells or fills them |
| page breaks | keep, drop | Keeps or removes the page separators |
| encoding | utf-8 | Declares the encoding of the result |

Two options in the table have the same effect on the result but not the same meaning. Keeping a heading and keeping a list both preserve structure, but a reader who drops one of them usually wants the other one to stay.

## Limits

The third table lists the limits of the converter. A limit is a documented promise: input that goes beyond it is rejected with an error instead of producing a partial result.

| Limit | Value | Applies to |
| - | - | - |
| Input size | 8 MiB | Every format |
| Nesting depth | 128 levels | Markup formats |
| Table cells | 1000000 | Tables in every format |
| Link growth | 32 MiB | Pages with a base address |
| Archive entries | 65535 | E-books and packages |
| Path length | 255 bytes | Archive member names |
| Chapter size | 32 MiB | E-book chapters |

The last table is the shortest one, and it is the one that is consulted most often. A reader who hits an error usually looks at the limits before anything else.

## What the result has to keep

Every table on this page has to arrive in the result with its header row, its data rows and the order of the cells. The converter produces compact tables, so the result has no padding and no alignment.

The header row stays the first row of the table, and a delimiter row follows it. Rows that are shorter than the header are padded by the converter, which is a detail of the implementation rather than a promise of the guide.

## Error messages

The fourth table lists the errors a reader can meet. Every row has three cells: the message, the cause and the action.

| Message | Cause | Action |
| - | - | - |
| Input exceeds the size limit | The file is larger than 8 MiB | Split the file |
| Nesting is too deep | The markup nests more than 128 levels | Flatten the structure |
| Table budget exceeded | Too many cells after padding | Split the tables |
| Link growth exceeded | A base address is too long | Shorten the base |
| Invalid encoding | The file is not valid UTF-8 | Re-encode the file |
| Null character found | The file contains a zero byte | Remove the byte |
| Archive is damaged | The archive cannot be opened | Restore the archive |
| Member name is too long | A path inside an archive is longer than 255 bytes | Rename the member |
| Chapter is too large | A chapter is larger than 32 MiB | Split the chapter |
| Reading order is empty | The package has no spine | Rebuild the package |
| Field count differs | A record has a different number of fields | Fix the record |
| Unknown format | The content does not match the format | Choose another format |
| Text layer is missing | The scan has no embedded text | Enable text extraction |
| Tool is not installed | An external tool is missing | Install the tool |
| Permission denied | The file cannot be read | Fix the permissions |

The fifth table lists the parts of a result. It is the shortest table on the page, and it is the one that a reader consults when the output looks incomplete.

| Part | Meaning |
| - | - |
| Markdown | The converted text |
| Source format | The format that was read |
| Backends | The components that produced the result |
| Warnings | The notes collected during the conversion |
| Page count | The number of pages that were read |
| Duration | The time the conversion took |
| Size | The size of the input in bytes |

Every table on this page uses the same structure: a header row in thead and data rows in tbody. The converter turns the header row into the first row of the result and adds a delimiter row after it.

## Keyboard shortcuts

The last table lists the shortcuts of the interface. It is short, and it is the table a reader keeps open in a second window.

| Key | Action |
| - | - |
| Enter | Start the conversion |
| Escape | Stop the conversion |
| Tab | Move to the next field |
| Shift and Tab | Move to the previous field |
| Ctrl and S | Save the result |
| Ctrl and O | Open a file |
| Ctrl and Q | Close the window |
| F1 | Open the manual |

This table closes the page. Every table above it uses the same structure, so the result can be checked table by table.
