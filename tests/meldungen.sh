#!/usr/bin/env bash
# Falsche Programme muessen beim Uebersetzen mit einem verstaendlichen Satz
# scheitern. Je Fall: Teil der Meldung | Argumente | Programm (\n = Zeile).
set -uo pipefail
P="$1"; T="build/meldungen"; mkdir -p "$T"; schlecht=0; n=0
fall() {
  n=$((n + 1)); local q="$T/$n.typ"
  { echo '#import "@preview/blockst-stage:0.1.0": *'
    printf '#scratch-still(language: "de", %s "%s")\n' "$2" "$3"; } > "$q"
  local aus; aus="$(typst compile "$q" "$T/$n.pdf" --root . --package-path "$P" 2>&1)"
  if ! grep -qF -- "$1" <<<"$aus"; then
    schlecht=$((schlecht + 1)); echo "FEHLER Meldung $n, erwartet: $1"; head -8 <<<"$aus"
  fi
}
K='Wenn die grüne Flagge angeklickt\n'
fall 'Block 2: »hüpfe« ist kein Scratch-Block' '' "${K}hüpfe"
fall 'aber diese Bühne kann es nicht' '' "${K}erzeuge Klon von [mir selbst v]"
fall '»Punkte« wird gelesen, aber nirgends gesetzt' '' "${K}sage (Punkte)"
fall 'Eine Figur »Ball« gibt es nicht' '' "${K}wiederhole bis <wird [Ball v] berührt?>\ngehe (1) er Schritt\nende"
fall 'schließt nichts' '' "${K}gehe (10) er Schritt\nende"
fall 'Die Taste »F13« gibt es nicht' '' "${K}warte bis <Taste [F13 v] gedrückt?>"
fall 'keine mit diesem Namen' 'monitors: ("Leben",),' "${K}setze [n v] auf (1)"
fall 'is no SVG text' 'figure: costume("katze.svg"),' "${K}gehe (1) er Schritt"
echo "Meldungen: $((n - schlecht)) von $n bestanden"
exit $((schlecht > 0))
