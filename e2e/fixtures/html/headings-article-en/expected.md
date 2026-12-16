# Keeping a changelog for a small library

This page is a sample for the HTML end-to-end tests of the converter. It checks that an English article keeps its heading hierarchy, from the first level down to the third, and that the paragraphs written under those headings reach the Markdown result in the same order.

A changelog is the shortest honest record of what changed between two releases of a library. It is not a marketing page and it is not a copy of the commit history. It is a small file that a reader opens when they ask a plain question: what is different now, and do I have to change anything in my own code because of it?

The file earns its place only when it stays short enough to be read in one sitting. A changelog that repeats every commit is a diary; a changelog that lists only the changes a user can feel is a tool. The rest of this article describes how a small project keeps the second kind.

## Why the file exists

Release notes answer a question that the version number cannot. Two releases can both be minor versions and still differ in what they ask from the people who upgrade. One release adds a function, the other renames an argument. Without a written record the difference is discovered in the middle of an upgrade, which is the worst moment to discover it.

The file also protects the maintainers from their own memory. Six months after a release nobody remembers whether a change was deliberate or accidental, and the commit message that explains it has scrolled far away from the release it belongs to. A changelog keeps the explanation next to the version where the reader will look for it.

Finally, the file is the place where a project admits what it broke. A line that says a behaviour changed is worth more than a silent release that happens to be compatible, because it tells the reader where to look when something stops working.

### What readers look for first

Most readers arrive with a specific worry. They have an application that builds today, and they want to know whether it will still build tomorrow. They scan for the words that describe their situation: the name of a function, the name of an option, the name of a file they load at start. A changelog that names things precisely is scanned in seconds; a changelog that speaks in generalities is read twice and then ignored.

The second thing readers look for is the shape of the change. Adding a function is safe, changing a default is risky, removing a name is a decision. A good entry says which of the three happened without making the reader guess.

## What an entry contains

An entry is a short block under the version it belongs to. It starts with the version number and the date, then lists the changes in the order of their importance to the reader, not in the order in which the commits happened.

*   The version number and the release date.
*   The changes that a user can observe from outside the library.
*   The changes that require the reader to edit their own code.
*   The fixes for behaviour that was wrong in the previous release.
*   A short note about anything that is known to be incomplete.

Everything else belongs somewhere else. Internal refactoring, test fixtures that were extended and comments that were reworded do not change what a reader sees, so they stay out of the file unless they change a documented promise.

### Dates and version numbers

The date is written in a form that sorts well and reads the same in every locale. A plain year, month and day in that order is enough. The date answers a second question that the version number cannot: how old is this release, and how long has the behaviour I depend on existed?

The version number follows the rule the project has chosen, and the changelog follows the same rule. If the project promises that a change of the middle number never removes a documented name, then an entry that removes one under a middle number change is a bug in the release, not a detail of the file.

## Writing entries that stay useful

An entry is written for the reader who will meet it years later, with none of the context of the release in their head. That reader needs the name of the thing that changed, the old behaviour, the new behaviour and the action they have to take. Four pieces of information, one or two sentences, no adjectives.

Adjectives are the first thing to cut. A change is not a welcome improvement, it is a change. The reader will decide whether it is welcome once they know what it does to their code.

The second thing to cut is the history of the fix. The reader does not need to know how many attempts the change took. They need to know what the library does now.

### Sentences that age well

A sentence ages well when it describes behaviour rather than intentions. "The option now accepts an empty list" is still true in three years. "We plan to make the option more flexible" is not true the moment the plan changes, and it was never a description of behaviour in the first place.

The same rule applies to promises about the future. A changelog records what a release is, not what the next release might be. If a deprecation is announced, the entry says that the name still works and that it will be removed in a later release; it does not guess the version.

## Reviewing the file before a release

The review happens once, right before the release is tagged, and it is done by someone who did not write most of the entries. A second pair of eyes notices the entry that only makes sense to its author.

During the review each entry is checked against the diff of the release. If the diff changes a documented name and the entry does not mention it, the entry is wrong. If the entry describes a change that the diff does not contain, the entry is wrong in the other direction.

The review also looks at the order of the entries. The change that will affect the most readers goes first, even if it was the last commit of the release.

### The last pass

The last pass reads only the headings and the first line of each entry, the way a hurried reader would. If the file still makes sense in that form, it is ready. If a reader would have to read the whole entry to learn whether it matters to them, the first line is rewritten.

After the release is tagged the file is not edited again. Corrections go into the next release, where they can be dated, because a changelog that is quietly rewritten is a changelog that cannot be trusted.

## Keeping the file small

A small file is kept small by refusing entries, not by shortening them. When a change has no effect outside the library, it does not get a line. When a release contains no change a reader can observe, the entry says so in one sentence and moves on.

The other habit that keeps the file small is grouping. Five fixes for the same defect become one entry that names the defect once, instead of five entries that repeat the same background.

A changelog that follows these rules is rarely longer than a few screens, and it is read. That is the whole point of writing it.

## Common mistakes

The first mistake is writing the file after the release. Entries written from memory lose the details that mattered, and the reader arrives at a release note that says less than the release did. The file is written while the diff is still open.

The second mistake is describing the work instead of the result. A reader who upgrades does not care how many lines were changed; they care what the library does now and whether their own code still works.

The third mistake is hiding a breaking change inside a list of improvements. A breaking change gets its own entry, and it is the first entry of the release, because it is the line that decides whether the reader upgrades today or waits.

### Entries that describe intentions

An entry that says a function is now more flexible tells the reader nothing they can act on. The entry has to name the argument that was added and the value it accepts.

Intentions belong in a roadmap, not in a changelog. The changelog is a record of what exists, and it is read by people who need facts.

### Entries that describe the fix

The same rule applies to fixes. The entry names the symptom that disappeared, not the function that was repaired. A reader who never saw the symptom can skip the entry in one second, which is exactly what they should be able to do.

## Where the file lives

The file lives next to the source code, in the root of the repository, under a name that is easy to guess. A changelog that is hidden in a documentation folder is found only by people who already know it exists.

It is written in the same language as the rest of the project documentation, and it uses the same terms. A file that switches vocabulary in the middle of a release is harder to search, because the reader has to guess which word was used this time.

Finally, the file is included in the release archive. A reader who works from an offline copy should find the changelog there, without opening a browser.
