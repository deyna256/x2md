# Reading list with absolute links

This page is a sample for the HTML end-to-end tests of the converter. It checks that absolute links with the http and https schemes keep their destination in the Markdown result, and that the text around them is not disturbed.

The page collects links for a fictional reading group that studies how small tools are documented. Every address below points at a reserved example domain, so nothing here refers to a real site, and the converter never fetches any of them.

## Manuals

A manual is the longest document a project writes, and it is usually the one that is read least. The group starts with manuals because they show how a project explains a whole system rather than a single function.

The first manual on the list is the [introduction to the tool](https://example.org/manuals/intro), which explains what the program is for before it explains any command. The second is the [reference manual](https://example.org/manuals/reference), which lists every option in alphabetical order and is used as a dictionary rather than read from start to end.

The third is the [troubleshooting guide](https://example.org/manuals/troubleshooting), a collection of symptoms and their causes. It is the manual that gets opened at the worst moment, so it is written in short paragraphs with headings that match the error messages.

Older material is kept as well. The [manual of the first version](http://example.org/manuals/legacy/v1) is still online, and reading it next to the current one shows how much the project changed its mind about its own interface.

## Articles

Articles explain one idea in a few thousand words. They age faster than manuals, and the group treats them as dated material: useful for the moment they describe, unreliable a year later.

*   [How to name files so that they sort](https://example.org/articles/naming-files) — a short article about prefixes and zero padding.
*   [Quiet output for scripts](https://example.org/articles/quiet-output) — why a tool that prints less is easier to automate.
*   [Configuration files that can be reviewed](https://example.org/articles/config-files) — plain text against binary formats.
*   [Changelog habits of small projects](https://example.org/articles/changelog-habits) — what a release note should contain.
*   [Writing error messages for humans](https://example.org/articles/error-messages) — what a message has to say to be useful.
*   [Documentation that works offline](http://example.org/articles/offline-docs) — an older article that still holds up.

Two of the articles use the http scheme rather than https. That is deliberate: the sample checks that both schemes survive the conversion, and the addresses are never opened by the converter.

## Specifications

Specifications are the driest material on the list and the most valuable. They define what a format is, and a tool that reads the format has to follow them to the letter.

The group reads the [plain text specification](https://example.org/specs/plain-text) first, because it is the shortest and sets the vocabulary for everything else. Then comes the [markup specification](https://example.org/specs/markup), which describes how a document is structured and how the parts are named.

The third specification describes [tables in text formats](https://example.org/specs/tables). It is short, and it answers a question that comes up in every converter: what happens to a row that has fewer cells than the header row.

A fourth document, the [notes on character encoding](https://example.org/specs/encoding-notes), explains why a document that looks fine in one program turns into nonsense in another. The group reads it once a year, mostly as a reminder.

## Repositories

Source repositories are the primary material. Everything else on this page is a summary of something that exists in a repository somewhere.

*   [The converter itself](https://example.org/repos/converter) — the tool the group is studying.
*   [Fixture collection](https://example.org/repos/fixtures) — prepared input files used by the tests.
*   [Documentation site](https://example.org/repos/docs-site) — the sources of the manuals listed above.
*   [Helper scripts](https://example.org/repos/scripts) — small programs that check the fixtures.
*   [Old tools](http://example.org/repos/old-tools) — an archive of programs that are no longer maintained.

A repository is read differently from an article. Nobody reads it from top to bottom; the group opens the directory listing, finds the file whose name matches the question, and reads only that file.

## How the list is used

Once a month the group picks one link and reads it together. The link is chosen from the list above, and after the meeting the list is updated with a short note about what was learned.

Links are kept absolute on purpose. A relative link would break as soon as the page is copied somewhere else, and this page is meant to survive being copied into a reader or an archive.

The converter has to keep the destination exactly as it is written in the page. Nothing is fetched, nothing is resolved and nothing is shortened, so the result can be compared with the source line by line.

When the list grows, old links are moved to an archive page rather than deleted. A link that was useful once is usually useful again when the same question comes back.

## Short notes

*   [Naming things](https://example.org/notes/naming) — a note about consistent names across a project.
*   [Choosing defaults](https://example.org/notes/defaults) — which value to pick when the reader does not choose.
*   [Backups that are checked](https://example.org/notes/backups) — a copy is not a backup until it is restored.
*   [Logs worth keeping](https://example.org/notes/logs) — what a log has to contain to be useful later.
*   [Version numbers](https://example.org/notes/versions) — what each part of a version number promises.
*   [Deprecation notices](https://example.org/notes/deprecation) — how long a name stays after the announcement.
*   [Plain text formats](http://example.org/notes/plain-text) — why a format that can be read in a text editor survives.
*   [Errors and exits](https://example.org/notes/errors) — which exit code means what.
*   [Tests as documentation](https://example.org/notes/tests) — a test that explains a rule is worth two paragraphs.
*   [Reviewing a change](https://example.org/notes/reviews) — what a reviewer looks for first.
*   [Migration guides](https://example.org/notes/migration) — the shortest path from the old version to the new one.
*   [Working offline](http://example.org/notes/offline) — documents that do not need a network to be read.

The notes are shorter than the articles and more stable. Each one states a single rule and the reason behind it, so a reader can quote the note without reading the whole page.

Every address on this page is absolute, and every one of them points at a reserved domain. The converter keeps the destination as it is written, and it never opens a link, so the result can be compared with the source without any network access.

## Older material

*   [Archive of 2019](http://example.org/archive/2019) — the first year of the group.
*   [Archive of 2020](http://example.org/archive/2020) — notes about the first remote meetings.
*   [Archive of 2021](https://example.org/archive/2021) — a year with fewer meetings.
*   [Archive of 2022](https://example.org/archive/2022) — notes about the new reading list.
*   [Archive of 2023](https://example.org/archive/2023) — the year the list was restructured.
*   [Archive of 2024](https://example.org/archive/2024) — notes about the current format.
*   [Index of all years](https://example.org/archive/index) — one page with every archive.
*   [Feed of new notes](https://example.org/archive/feed) — a page that lists the latest additions.

The archive pages use absolute addresses as well, so that a link copied from an old note still opens the right page.

## Reference cards

*   [Git card](https://example.org/cards/git) — the commands used every day.
*   [Shell card](https://example.org/cards/shell) — the options of the common commands.
*   [Markup card](https://example.org/cards/markup) — the elements a converter has to know.
*   [Table card](https://example.org/cards/tables) — how a table is built from rows and cells.
*   [Link card](https://example.org/cards/links) — the parts of an address.
*   [Encoding card](https://example.org/cards/encoding) — what to check when text looks wrong.
*   [Backup card](https://example.org/cards/backup) — the order of the steps.
*   [Legacy card](http://example.org/cards/legacy) — an older card that is still in use.
*   [Release card](https://example.org/cards/release) — what to do before a release.
*   [Review card](https://example.org/cards/review) — what a reviewer looks for.
*   [Error card](https://example.org/cards/errors) — the messages and their causes.
*   [Limits card](https://example.org/cards/limits) — the documented limits in one place.

A card is one page long and is meant to be printed. The addresses above are absolute so that a card can be linked from anywhere, and none of them is opened by the converter.

## Glossaries

*   [Term](https://example.org/glossary/term) — what a term means in this project.
*   [Marker](https://example.org/glossary/marker) — the sign that a converter has to keep.
*   [Fence](https://example.org/glossary/fence) — the line that opens a code block.
*   [Anchor](https://example.org/glossary/anchor) — the name of a place inside a page.
*   [Base](https://example.org/glossary/base) — the address that relative links resolve against.
*   [Label](https://example.org/glossary/label) — the text a reader sees instead of an address.
*   [Row](https://example.org/glossary/row) — one line of a table.
*   [Cell](https://example.org/glossary/cell) — one field of a row.
*   [Legacy term](http://example.org/glossary/legacy) — a term that is no longer used.
*   [Index of terms](https://example.org/glossary/index) — every term on one page.

The glossary is the last section of the page. Every address in it is absolute, like the addresses in the sections above.
