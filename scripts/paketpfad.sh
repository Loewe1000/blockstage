#!/usr/bin/env bash
# Legt unter build/pakete einen eigenen Paketpfad an, ohne irgendetwas zu
# installieren. typstage 0.6.0 gibt es auf Universe noch nicht; hier steht ein
# Verweis auf die lokale Fassung. Gibt den Pfad aus.
set -euo pipefail
cd "$(dirname "$0")/.."
QUELLE="${TYPSTAGE:-$HOME/Library/Application Support/typst/packages/schule/typstage/0.6.0}"
P=build/pakete/preview
mkdir -p "$P/typstage" "$P/blockst-stage"
ln -sfn "$QUELLE" "$P/typstage/0.6.0"
ln -sfn "$PWD" "$P/blockst-stage/0.1.0"
echo "$PWD/build/pakete"
