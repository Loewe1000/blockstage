#!/usr/bin/env bash
# Alle Pruefungen. Voraussetzung: bash scripts/build.sh ist gelaufen.
#   Maschine     vom Scratch-Text zum Ergebnis, beim Uebersetzen
#   Meldungen    was bei falschen Programmen dasteht
#   README       jedes Beispiel daraus
#   Chrome       Tasten, Stopp, Einzelschritt, zwei Fenster
set -euo pipefail
cd "$(dirname "$0")/.."
P="$(bash scripts/paketpfad.sh)"
typst compile tests/maschine.typ build/maschine.pdf --root . --package-path "$P" & m=$!
typst compile tests/calliope.typ build/calliope-pruefung.pdf --root . --package-path "$P" 2> >(grep -A9 "^error") & g=$!
typst compile tests/welten.typ build/welten.pdf --root . --package-path "$P" 2> >(grep -A9 "^error") & w=$!
bash tests/meldungen.sh "$P" & f=$!
node scripts/readme.js pruefen & r=$!
typst compile tests/chrome.typ build/chrome.html --root . --format html --features html --package-path "$P" 2>/dev/null
node tests/chrome.js build/chrome.html
wait $m && echo "Maschine: bestanden"
wait $g && echo "Calliope: bestanden"
wait $w && echo "Roboter, micro:bit, Open Roberta: bestanden"
wait $f
wait $r
