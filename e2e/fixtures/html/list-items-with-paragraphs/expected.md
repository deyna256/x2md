# Release notes with multi-paragraph entries

This page is a sample for the HTML end-to-end tests of the converter. It checks that a list item which holds more than one paragraph keeps all of its paragraphs, with the first one on the marker line and the following ones indented under it.

The notes below belong to a fictional tool that renames files in bulk. The version numbers, the dates and the behaviour are invented for the sample, and no real product is described here.

## Version four

*   The preview window now shows the new name before the rename is applied.

    Earlier versions wrote the new name only after the files had been moved, so a mistake was visible only when it was already done. The preview shows the old name, the new name and the rule that produced the change, one line per file.

    The preview is read only. It cannot be edited, and it disappears when the rule set is closed.

*   Rules can be reordered without rewriting the whole set.

    The order of the rules decides which rule wins when two rules produce the same name. Moving a rule up or down changes that decision, so the preview has to be refreshed after every move.

    Rules that were moved keep their own settings. Nothing else about them changes.

*   Names that would collide are reported instead of being silently skipped.

    A collision happens when two files would receive the same name in the same directory. Earlier versions kept the first file and skipped the second one without a message, which made the result look complete.

    The report lists every collision with both source names and the name they would have received.

*   The command line accepts a file with rules.

    The file uses the same syntax as the window, one rule per line, with comments starting with a semicolon. Empty lines are ignored, and a rule that cannot be parsed stops the run before any file is touched.

    The file is read once at the start of the run. Editing it while the run is in progress has no effect.

## Version three

*   Undo restores the previous names of the last run.

    The tool writes a small journal before it moves the first file. The journal holds the old name and the new name of every file, and it is kept until the next run replaces it.

    Undo reads that journal, so it can only revert the most recent run. Older runs are not recoverable from the tool itself.

*   Hidden files are handled like any other file.

    A name that starts with a dot is no longer skipped by the default rule set. A rule that should skip such files has to say so, which makes the behaviour visible instead of implicit.

*   Long names are cut at a word boundary.

    When a rule produces a name that is longer than the limit of the file system, the name is shortened at the last space that fits. The extension is always kept, so a file stays openable in the program that made it.

    If the shortened name still collides with another file, the collision report of version four is used. In version three such a file was skipped.

## Upgrade steps

1.  Read the notes for the version you are moving from.

    The notes of one version describe the changes relative to the version before it. Reading only the latest notes hides the changes of every version in between, and those are the ones that usually matter.

2.  Run the tool once in preview mode on a copy of the folder.

    A preview run never touches the files, so it is safe to repeat. It shows the same report a real run would produce, including the collisions.

    Keep the copy until the real run has been checked. A copy is the only backup that does not depend on the tool itself.

3.  Apply the run and keep the journal.

    The journal is the only way back. Do not delete it until the new names have been used and checked in the programs that open the files.

4.  Report anything that looks wrong in the notes.

    A note that describes behaviour the tool does not have is a bug in the notes, and it is worth reporting even when the tool itself works as intended.

Every entry above is written in the same shape on purpose: a short first paragraph that fits on the marker line, then the details. That shape is what the converter has to preserve, and it is also the shape that makes the list readable without expanding anything.

Entries that need more than three paragraphs are a sign that the change is too large for one item. In that case the entry is split, or the details move into a separate document that the entry links to.

## Version two

*   Rules can be saved under a name and loaded again.

    A named rule set is stored in a text file next to the tool. The name of the set is shown in the window title, so a reader can tell which set is open without opening the file.

    Loading a set replaces the current rules. The preview is refreshed after loading, because the rules that were open before are gone.

*   The tool refuses to rename a file onto itself.

    A rule that produces the same name as the source is a mistake, not a request. Earlier versions skipped such files silently, which made the result look smaller than the folder really is.

*   Long paths are handled without truncation.

    A path that is longer than the limit of the file system is reported as an error, with the full path in the message. The tool does not try to shorten a path, because a shortened path points at a file that does not exist.

    The report lists long paths separately, so that they can be fixed before the next run.

*   Symlinks are left alone.

    A link that points at another file is not renamed, and it is not followed. The report mentions every link that was skipped, so the reader knows that the folder was not fully processed.

Version two is the oldest set of notes on this page that is still complete. Older versions were archived, because nobody upgrades from them any more.

## Version one

*   The first release renames files in one directory.

    There is no preview and no journal in this version. The tool prints the new names and renames the files in the same step, so a mistake is visible only afterwards.

    The release notes say so in the first line, because a reader who expects a preview will be surprised.

*   Names that would collide are skipped without a message.

    The behaviour is documented here so that a reader who upgrades understands why the second version added a report. The skipped file stays in place, and nothing is printed about it.

The notes of the first version are short, because the tool was short. They are kept on this page for the same reason as the others: a reader who upgrades from the first version should see every change between that version and the current one.
