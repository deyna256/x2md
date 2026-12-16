# Inline code in a command reference

This page is a sample for the HTML end-to-end tests of the converter. It checks that the code element inside a paragraph or a list item is rendered as inline code, and that the text around it keeps its spacing.

The commands below belong to a fictional workstation. They are written the way a reference page writes them: a short description, then the command itself. Nothing on this page is fetched or executed by the converter.

## Working with the repository

The first group reads the state of the repository. None of these commands changes a file, so they are safe to run at any moment. The output of `git status` is the one that is looked at most often.

*   Show the working tree — `git status`.
*   Show the history in one line per commit — `git log --oneline`.
*   Show what changed since the last commit — `git diff`.
*   Show the branches — `git branch`.
*   Create a branch — `git branch feature`.
*   Switch to a branch — `git switch feature`.
*   Merge a branch into the current one — `git merge feature`.
*   Save the current changes for later — `git stash`.

## Building and testing

The second group builds the project and runs its checks. The flag `--locked` forbids changing the lock file, which is what a repeatable build needs.

*   Build the project — `cargo build`.
*   Build with optimisation — `cargo build --release`.
*   Run the tests — `cargo test --locked`.
*   Run one test by name — `cargo test html`.
*   Format the sources — `cargo fmt`.
*   Run the static analysis — `cargo clippy`.
*   Show the dependency tree — `cargo tree`.
*   Remove the build output — `cargo clean`.

## Inspecting files

The third group looks at files without changing them. A file that is too long to read is usually read in parts, with `head` and `tail`.

*   List the directory — `ls -la`.
*   Count the lines of a file — `wc -l input.html`.
*   Show the first lines — `head -n 20 report.md`.
*   Show the last lines — `tail -n 20 report.md`.
*   Search for a word — `grep -r "слово" src`.
*   Compare two files — `diff first.md second.md`.
*   Show the file type — `file archive.tar.gz`.
*   Show the size of a directory — `du -sh logs`.

## Editing text

The fourth group changes text files. A command with the flag `-i` writes the result back into the same file, so a copy is made first.

*   Replace a word in a file — `sed -i "s/old/new/" notes.txt`.
*   Sort the lines — `sort names.txt`.
*   Remove the repeated lines — `uniq names.txt`.
*   Change the case — `tr a-z A-Z`.
*   Cut a column — `cut -d: -f1 list.txt`.
*   Join two files by a column — `join first.txt second.txt`.
*   Number the lines — `nl notes.txt`.
*   Count the words — `wc -w notes.txt`.

## Archives and copies

The fifth group packs and unpacks files. The flag `-v` makes the command print what it does, which is useful when the archive is large.

*   Create an archive — `tar -czf backup.tar.gz src`.
*   List the contents — `tar -tzf backup.tar.gz`.
*   Extract an archive — `tar -xzf backup.tar.gz`.
*   Copy a file — `cp report.md backup.md`.
*   Copy a directory — `cp -r src backup`.
*   Move a file — `mv old.md new.md`.
*   Remove a file — `rm notes.txt`.
*   Synchronise two directories — `rsync -a src backup`.

## Processes and services

The sixth group looks at what is running. The command `ps` is read only, and `kill` is the only one in this group that changes anything.

*   List the processes — `ps aux`.
*   Find a process by name — `pgrep -a converter`.
*   Stop a process — `kill 4242`.
*   Show the service status — `systemctl status service`.
*   Start a service — `systemctl start service`.
*   Stop a service — `systemctl stop service`.
*   Show the journal — `journalctl -u service`.
*   Show the free memory — `free -h`.

## Network checks

The seventh group checks the network. Every command here sends a request, so the result depends on the environment, and the addresses used in the examples are reserved.

*   Check that a host answers — `ping example.org`.
*   Download a page — `curl -o page.html https://example.org/`.
*   Show the response headers — `curl -I https://example.org/`.
*   Check an open port — `nc -z example.org 443`.
*   Resolve a name — `dig example.org`.
*   Show the route — `traceroute example.org`.
*   Show the local addresses — `ip addr`.
*   Copy a file to a server — `scp report.md user@example.org:/backup`.

## Environment and shell

The last group looks at the shell itself. A variable that is set with `export` is visible to the programs that the shell starts.

*   Show the environment — `env`.
*   Set a variable — `export EDITOR=nano`.
*   Show the command history — `history`.
*   Create an alias — `alias ll="ls -la"`.
*   Show the current directory — `pwd`.
*   Change the directory — `cd src`.
*   Show the manual of a command — `man tar`.
*   Show the help of a command — `tar --help`.

## How the page is written

Every command on this page is written inside a code element, and every description is plain text. The two never mix inside one element, so the result has a clear boundary between the prose and the command.

A command that contains a space is still one code span. The converter does not split it, and it does not add anything to the inside of the span, which keeps the command ready to be copied.

The descriptions avoid punctuation that could be mistaken for part of the command. A command ends with the closing backtick of its span, and the sentence ends after it.

## Short forms

Some commands are used so often that they are shortened by an alias. The alias is defined once in the shell configuration, and from then on the short form is used.

*   Status of the tree — `gs`.
*   Log in one line — `gl`.
*   Diff of the last change — `gd`.
*   Build and test — `bt`.
*   List of files — `ll`.
*   Search in sources — `rg`.
*   Show the tree of directories — `tr`.
*   Go one directory up — `up`.
*   Show the free space — `df`.
*   Show the manual — `man`.

An alias is a convenience, not a standard. A script that is written for another machine should use the full command, because the alias may not exist there.
