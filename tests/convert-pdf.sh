#!/usr/bin/env bash
set -euo pipefail

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export X2MD_PDF_WORKER=/usr/bin/cat X2MD_PAGE_SECONDS=30
ordinary="$tmp/report 30.pdf"
literal="$tmp/"'report ${X2MD_PAGE_SECONDS}.pdf'
echo ordinary > "$ordinary"
echo literal > "$literal"

for input in "$ordinary" "$literal"; do
    examples/convert-pdf "$input" "$tmp/output.md"
    cmp "$input" "$tmp/output.md"
done
