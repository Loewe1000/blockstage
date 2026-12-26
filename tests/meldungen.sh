#!/usr/bin/env bash
# Falsche Programme muessen beim Uebersetzen mit einem verstaendlichen Satz
# scheitern. Je Fall: Teil der Meldung | Argumente | Programm (\n = Zeile).
set -uo pipefail
P="$1"; T="build/meldungen"; mkdir -p "$T"; schlecht=0; n=0; scratch=scratch-still; sprache='language: "de",'
# Jeder Fall uebersetzt fuer sich; einige laufen zugleich.
fall() {
  n=$((n + 1))
  pruefe "$n" "$scratch" "$sprache" "$@" &
  [ $((n % 6)) -ne 0 ] || wait
}
pruefe() {
  local q="$T/$1.typ"; rm -f "$T/$1.fehler"
  { echo '#import "@preview/blockstage:0.1.0": *'
    printf '#%s(%s %s "%s")\n' "$2" "$3" "$5" "$6"; } > "$q"
  local aus; aus="$(typst compile "$q" "$T/$1.pdf" --root . --package-path "$P" 2>&1)"
  if ! grep -qF -- "$4" <<<"$aus"; then
    { echo "FEHLER Meldung $1, erwartet: $4"; head -8 <<<"$aus" | cut -c1-300; } | tee "$T/$1.fehler"
  fi
}
K='Wenn die grüne Flagge angeklickt\n'
fall 'Block 2: »hüpfe« ist kein Scratch-Block' '' "${K}hüpfe"
fall 'aber diese Bühne kann es nicht' '' "${K}spiele Klang [Meow v]"
fall '»Punkte« wird gelesen, aber nirgends gesetzt' '' "${K}sage (Punkte)"
fall 'Eine Figur »Ball« gibt es nicht' '' "${K}wiederhole bis <wird [Ball v] berührt?>\ngehe (1) er Schritt\nende"
fall 'Ein Bühnenbild »Wald« gibt es nicht' 'backdrops: (costume(name: "Tag", "<svg></svg>"),),' "${K}wechsle zu Bühnenbild [Wald v]"
fall 'nennt die Variable »tempo«' 'local: ("tempo",),' "${K}setze [n v] auf (1)"
fall 'schließt nichts' '' "${K}gehe (10) er Schritt\nende"
fall 'Die Taste »F13« gibt es nicht' '' "${K}warte bis <Taste [F13 v] gedrückt?>"
fall 'keine mit diesem Namen' 'monitors: ("Leben",),' "${K}setze [n v] auf (1)"
fall 'is no SVG text' 'figure: costume("katze.svg"),' "${K}gehe (1) er Schritt"
scratch=scratch-still
gfall() { scratch=calliope-still; fall "$@"; scratch=scratch-still; }
gfall '»hüpfe« ist kein MakeCode-Block' '' 'hüpfe'
gfall 'dieser Calliope kann es nicht' '' 'Nachricht [los] über Funk senden'
gfall 'im »ansonsten« ein neues »wenn« beginnen' '' 'wenn <wahr> dann\nansonsten wenn <wahr> dann\nende'
gfall '»abbrechen« gehört in eine Schleife' '' 'dauerhaft\nabbrechen\nende'
gfall 'Ein Symbol »Hrz« gibt es nicht' '' 'zeige Symbol [Hrz v]'
gfall 'braucht 25 Zeichen' '' 'zeige LEDs [#.#]'
gfall 'Die Bewegung »6g« gibt es hier nicht' '' 'wenn [6g v]\nende'
gfall 'kann hier nicht klingen' '' 'spiele (Melodie [C X] mit Tempo (120) (bpm)) [bis zum Ende v]'
gfall '`sensors` sets temperature' 'sensors: (wind: 3),' 'zeige Zahl (1)'
scratch=microbit-still
fall 'gibt es hier nicht. Es gehen A, B, A+B und P0 bis P2.' '' 'wenn Pin [P3 v] gedrückt\nende'
fall 'Beim Logo geht hier nur »gedrückt«' '' 'wenn Logo [losgelassen v]\nende'
sprache=; scratch=robot-still; F='field: ">..Z",'
fall '»hüpfe« ist hier kein Befehl' "$F" 'hüpfe'
fall 'ist hier keine Bedingung' "$F" 'falls <auf Mond>\ngehe\nende'
fall 'gehört der Schildkröte' "$F" 'gehe (10) Schritte'
fall 'gives a block one of the meanings' "$F commands: (\"hüpfe\": \"jump\")," 'hüpfe'
fall 'steht genau ein Roboter' 'field: "...",' 'gehe'
fall 'kürzer oder länger' 'field: ">..\n....",' 'gehe'
fall 'Das Zeichen »?«' 'field: ">.?",' 'gehe'
fall 'is the plan of the grid' '' 'gehe'
scratch=turtle-still
fall 'gehört dem Roboter' '' 'gehe nach oben'
fall '»weg« wird gelesen, aber nirgends gesetzt' '' 'gehe (weg) Schritte'
scratch=roberta-still
fall 'wird gelesen, aber nirgends angelegt' '' 'Start\nerhöhe P um 1'
fall 'aber dieser Calliope kann es nicht' '' 'Start\nZeige Text (Länge von P)'
wait
for i in $(seq "$n"); do [ ! -s "$T/$i.fehler" ] || schlecht=$((schlecht + 1)); done
echo "Meldungen: $((n - schlecht)) von $n bestanden"
exit $((schlecht > 0))
