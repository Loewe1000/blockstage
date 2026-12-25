// MakeCode auf dem BBC micro:bit.
//
//   bash scripts/beispiele.sh        baut HTML, PDF und Handout nach build/
//
#import "@preview/typstage:0.6.0": *
#import "@preview/blockstage:0.1.0": microbit-stage

#set text(lang: "de", hyphenate: false)
#show <ts-slide-number>: none
#show: presentation.with(
  theme: "labor", class: "IF-07", title: [Der micro:bit], subtitle: [Knöpfe, Logo, Kompass],
  transition: "fade",
  handout: if "handout" in sys.inputs { int(sys.inputs.handout) } else { false },
)

#let frage(body) = block(below: 14pt, text(20pt, body))
#let microbit = microbit-stage.with(language: "de", height: 318pt)

== Ein Zähler
#frage[Was tun die beiden Knöpfe, was tut das Logo?]
#microbit(start: 2, press: ((1, "A"), (2, "A"), (3, "A"), (4, "B")), still: 6, ```
wenn Knopf [A v] geklickt
  ändere [Zahl v] um (1)
  zeige Zahl (Zahl)
ende

wenn Knopf [B v] geklickt
  ändere [Zahl v] um (-1)
  zeige Zahl (Zahl)
ende

wenn Logo [gedrückt v]
  setze [Zahl v] auf (0)
  Bildschirminhalt löschen
ende
```)

== Ein Kompass
#frage[Bei welchen Winkeln zeigt der micro:bit ein N?]
#microbit(start: 2, sensors: (compass: 20), still: 1, ```
dauerhaft
  setze [Winkel v] auf (Kompassausrichtung (°))
  wenn <<(Winkel) < (45)> oder <(Winkel) > (315)>> dann
    zeige Text [N]
  ansonsten
    Bildschirminhalt löschen
  ende
ende
```)
#speaker-note[Den Regler unter dem micro:bit langsam ziehen und die Grenzen suchen.]

== Schere, Stein, Papier
#frage[Wie wahrscheinlich ist die Schere?]
#microbit(start: 2, press: ((0.5, "shake"),), still: 2, ```
wenn [geschüttelt v]
  setze [Hand v] auf (wähle eine zufällige Zahl von (1) bis (3))
  wenn <(Hand) = (1)> dann
    zeige Symbol [Schere v]
  ansonsten
    wenn <(Hand) = (2)> dann
      zeige Symbol [Quadrat v]
    ansonsten
      zeige Symbol [kleines Quadrat v]
    ende
  ende
ende
```)
