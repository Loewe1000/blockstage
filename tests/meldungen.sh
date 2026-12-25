#!/usr/bin/env bash
# Falsche Programme muessen beim Uebersetzen mit einem verstaendlichen Satz
# scheitern. Je Fall: Teil der Meldung | Argumente | Programm (\n = Zeile).
set -uo pipefail
P="$1"; T="build/meldungen"; mkdir -p "$T"; schlecht=0; n=0; scratch=scratch-still
fall() {
  n=$((n + 1)); local q="$T/$n.typ"
  { echo '#import "@preview/blockstage:0.1.0": *'
    printf '#%s(language: "de", %s "%s")\n' "$scratch" "$2" "$3"; } > "$q"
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
scratch=scratch-still
gfall() { scratch=calliope-still; fall "$@"; scratch=scratch-still; }
gfall '»hüpfe« ist kein MakeCode-Block' '' 'hüpfe'
gfall 'dieser Calliope kann es nicht' '' '(4) -mal wiederholen\nabbrechen\nende'
gfall 'im »ansonsten« ein neues »wenn« beginnen' '' 'wenn <wahr> dann\nansonsten wenn <wahr> dann\nende'
gfall 'Ein Symbol »Hrz« gibt es nicht' '' 'zeige Symbol [Hrz v]'
gfall 'braucht 25 Zeichen' '' 'zeige LEDs [#.#]'
gfall 'Die Bewegung »6g« gibt es hier nicht' '' 'wenn [6g v]\nende'
gfall 'kann hier nicht klingen' '' 'spiele (Melodie [C X] mit Tempo (120) (bpm)) [bis zum Ende v]'
gfall '`sensors` sets temperature' 'sensors: (wind: 3),' 'zeige Zahl (1)'
echo "Meldungen: $((n - schlecht)) von $n bestanden"
exit $((schlecht > 0))
