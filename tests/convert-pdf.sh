#!/usr/bin/env bash
set -euo pipefail

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
mkdir "$tmp/scratch space"
export TMPDIR="$tmp/scratch space"
export X2MD_PDF_WORKER=/usr/bin/cat X2MD_PAGE_SECONDS=30
ordinary="$tmp/report 30.pdf"
literal="$tmp/"'report ${X2MD_PAGE_SECONDS}.pdf'
echo ordinary > "$ordinary"
echo literal > "$literal"

for input in "$ordinary" "$literal"; do
    examples/convert-pdf "$input" "$tmp/output.md"
    cmp "$input" "$tmp/output.md"
    [[ -z $(find "$TMPDIR" -mindepth 1 -print -quit) ]]
done

# Exercise a real page timeout after qpdf has staged pages on disk.
cargo build --locked --example pdf_worker
truncate -s 16M "$tmp/attachment.bin"
qpdf tests/fixtures/pdf/mixed.pdf --compress-streams=n \
    --add-attachment "$tmp/attachment.bin" -- "$tmp/large.pdf"
mkdir "$tmp/bin"
printf '#!/bin/sh\nsleep 4\n' > "$tmp/bin/tesseract"
chmod +x "$tmp/bin/tesseract"
printf 'existing output\n' > "$tmp/expected.md"
cp "$tmp/expected.md" "$tmp/output.md"
printf 'caller data\n' > "$tmp/scratch space/keep.txt"
launcher="$PWD/examples/convert-pdf"
worker="$PWD/target/debug/examples/pdf_worker"
for scratch in "$TMPDIR" 'scratch space'; do
    status=0
    (
        cd "$tmp"
        TMPDIR="$scratch" PATH="$tmp/bin:$PATH" X2MD_PDF_WORKER="$worker" \
            X2MD_PAGE_SECONDS=1 "$launcher" "$tmp/large.pdf" "$tmp/output.md" eng
    ) || status=$?
    [[ $status == 124 ]]
    cmp "$tmp/expected.md" "$tmp/output.md"
    [[ $(cat "$TMPDIR/keep.txt") == "caller data" ]]
    if [[ -n $(find "$TMPDIR" -mindepth 1 ! -name keep.txt -print -quit) ]]; then
        echo "Timed-out worker left temporary document data in TMPDIR" >&2
        exit 1
    fi
done

# A service-wide timeout kills the process tree instead of exiting through Rust.
status=0
PATH="$tmp/bin:$PATH" X2MD_PDF_WORKER="$worker" X2MD_PAGE_SECONDS=30 \
    X2MD_JOB_SECONDS=1 "$launcher" "$tmp/large.pdf" "$tmp/output.md" eng \
    2> "$tmp/job-timeout.log" || status=$?
cat "$tmp/job-timeout.log"
[[ $status != 0 ]]
grep -Fq "Finished with result: timeout" "$tmp/job-timeout.log"
cmp "$tmp/expected.md" "$tmp/output.md"
[[ $(cat "$TMPDIR/keep.txt") == "caller data" ]]
[[ -z $(find "$TMPDIR" -mindepth 1 ! -name keep.txt -print -quit) ]]
