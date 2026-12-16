# Code blocks with indentation

This page is a sample for the HTML end-to-end tests of the converter. It checks that a code block written as pre and code keeps the indentation of every line, including the blank lines between the statements.

The four listings below are written by hand for this sample. They describe a small tool that renames files in bulk, and they are meant to be read as text: nothing on this page is executed by the converter.

## A script that collects the names

The first listing reads a directory and prints the names that will change. The indentation shows the structure of the loop, and the blank line before the return statement separates the two halves of the function.

```
def collect_names(folder, suffix):
    names = []
    for entry in sorted(folder):
        if not entry.endswith(suffix):
            continue
        if entry.startswith("."):
            continue
        names.append(entry)
    return names


def preview(folder, suffix, prefix):
    for name in collect_names(folder, suffix):
        new_name = prefix + name[len(suffix):]
        if new_name == name:
            print("skip", name)
        else:
            print(name, "->", new_name)


if __name__ == "__main__":
    preview(["notes.txt", "draft.txt", ".hidden.txt"], ".txt", "final-")
```

The function returns a list, so the caller can decide what to do with the names. The second function prints the preview and does not touch the disk.

## The same task in a shell script

The second listing does the same work with shell commands. The indentation is two spaces, and the loop body is kept on one line where it fits.

```
#!/bin/sh
set -eu

folder="$1"
suffix="$2"
prefix="$3"

for name in "$folder"/*"$suffix"
do
  base=$(basename "$name")
  case "$base" in
    .*) continue ;;
  esac
  new="$prefix${base%"$suffix"}"
  if [ "$new" != "$base" ]
  then
    printf '%s -> %s\n' "$base" "$new"
  fi
done
```

The script stops at the first error because of the option that is set on the second line. Without it a missing folder would produce an empty loop and no message.

## A configuration file

The third listing is a configuration file. Its indentation carries meaning: a key that is written four spaces deeper belongs to the section above it.

```
project:
    name: rename-tool
    version: 1.4.0
    maintainer: team

paths:
    source: ./src
    target: ./out
    temporary: ./tmp

rules:
    - match: ".txt"
      prefix: "final-"
    - match: ".md"
      prefix: "doc-"
    - match: ".log"
      prefix: "old-"

limits:
    maximum_length: 120
    keep_extension: true
```

The file is read from top to bottom, and a later section overrides an earlier one. That is why the limits section is at the end: it is the place where a project puts the values that must win.

## What the result has to keep

Every line of the four listings has to arrive in the result unchanged. The leading spaces are part of the code, and so are the blank lines inside the blocks.

The result wraps each block in a fence, so a reader can copy the code without losing the indentation. The text before and after a block stays a normal paragraph.

Nothing inside the blocks is escaped, because code is not prose. The only thing the converter adds is the fence itself.

## A small program that renames files

The fourth listing is a complete program. It is longer than the others, and it shows a block whose lines are indented in three different ways.

```
package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

type rule struct {
	suffix string
	prefix string
}

func (r rule) apply(name string) (string, bool) {
	if !strings.HasSuffix(name, r.suffix) {
		return name, false
	}
	base := strings.TrimSuffix(name, r.suffix)
	return r.prefix + base + r.suffix, true
}

func main() {
	rules := []rule{
		{suffix: ".txt", prefix: "final-"},
		{suffix: ".md", prefix: "doc-"},
	}

	folder := "."
	if len(os.Args) > 1 {
		folder = os.Args[1]
	}

	entries, err := os.ReadDir(folder)
	if err != nil {
		fmt.Println("cannot read folder:", err)
		return
	}

	for _, entry := range entries {
		if entry.IsDir() {
			continue
		}
		name := entry.Name()
		for _, r := range rules {
			if newName, ok := r.apply(name); ok {
				fmt.Println(filepath.Join(folder, name), "->", newName)
				break
			}
		}
	}
}
```

The listing uses tabs for the indentation of the function bodies, and spaces inside the composite literals. Both kinds of whitespace are part of the code and both have to survive the conversion.

The program never renames anything. It prints the pairs of names, so the listing can be read as an example without running it.

## How the blocks differ

The four listings differ in language, in length and in the kind of whitespace they use. What they have in common is that every line inside them is literal text.

The result wraps each block in a fence and leaves the lines alone. The paragraphs between the blocks describe what the reader sees, and they are converted like any other paragraph.

A converter that reindented a code block would break the program in the listing, and a converter that dropped a blank line would change the shape of the code. Neither happens here.
