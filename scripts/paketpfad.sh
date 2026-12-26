#!/usr/bin/env bash
# Legt unter build/pakete einen eigenen Paketpfad an, ohne irgendetwas zu
# installieren. typstage 0.7.0 gibt es auf Universe noch nicht; hier steht ein
# Verweis auf die lokale Fassung. Gibt den Pfad aus.
set -euo pipefail
cd "$(dirname "$0")/.."
# Solange 0.7.0 nicht installiert ist, gilt die Kopie unter build/.
O="$HOME/Library/Application Support/typst/packages/schule/typstage/0.7.0"
[ -d "$O" ] || O="$PWD/build/typstage-0.7.0"
QUELLE="${TYPSTAGE:-$O}"
P=build/pakete/preview
mkdir -p "$P/typstage" "$P/blockstage"
# Nur, was noch fehlt: Zwei Skripte duerfen zugleich laufen.
verweis() { [ "$(readlink "$2" 2>/dev/null)" = "$1" ] || ln -sfn "$1" "$2"; }
verweis "$QUELLE" "$P/typstage/0.7.0"
verweis "$PWD" "$P/blockstage/0.1.0"
# Mit BLOCKST=/pfad/zu/preview/blockst/0.4.1 gilt jene Fassung statt der von Universe.
if [ -n "${BLOCKST:-}" ]; then mkdir -p "$P/blockst"; verweis "$BLOCKST" "$P/blockst/0.4.1"; else rm -f "$P/blockst/0.4.1"; fi
echo "$PWD/build/pakete"
