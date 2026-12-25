#!/usr/bin/env bash
# Baut die Beispiele nach build/: HTML zum Vortragen, PDF, Handout.
set -euo pipefail
cd "$(dirname "$0")/.."
P="$(bash scripts/paketpfad.sh)"
for q in examples/*.typ; do
  n="$(basename "$q" .typ)"
  typst compile "$q" "build/$n.html" --root . --format html --features html --package-path "$P" 2>&1 \
    | grep -v -e "html export is under" -e "= hint: \(its behaviour\|do not rely\|see https\)" -e '^$' || true
  typst compile "$q" "build/$n.pdf" --root . --package-path "$P" --input typstage-overflow=error
  typst compile "$q" "build/$n-handout.pdf" --root . --package-path "$P" --input handout=3
done
ls -l build/*.html build/*.pdf
