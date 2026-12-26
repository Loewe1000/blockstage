#!/usr/bin/env bash
# Stellt unter build/universe den Ordner fuer typst/packages zusammen und
# uebersetzt daraus jedes Beispiel der README. Laedt nichts hoch.
set -euo pipefail
cd "$(dirname "$0")/.."
V="$(sed -n 's/^version = "\(.*\)"/\1/p' typst.toml)"
Z="build/universe/preview/blockstage/$V"
P="$(bash scripts/paketpfad.sh)"
rm -rf build/universe && mkdir -p "$Z" build/universe/preview/typstage build/readme
git ls-files README.md LICENSE LICENSE-THIRD-PARTY typst.toml src assets docs | tar cf - -T - | tar xf - -C "$Z"
chmod 644 "$Z"/assets/*
for t in "$P"/preview/typstage/*; do ln -sfn "$(readlink "$t")" "build/universe/preview/typstage/$(basename "$t")"; done
node scripts/readme.js pruefen
laeufe=()
for q in build/readme/[0-9].typ; do
  typst compile "$q" "${q%.typ}-u.pdf" --root . --package-path build/universe --input typstage-overflow=error & laeufe+=($!)
done
for l in "${laeufe[@]}"; do wait "$l"; done
(cd "$Z" && find . -type f | sort && du -sh .)
