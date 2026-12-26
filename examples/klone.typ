// Klone, Buehnenbild und Listen.
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": costume, scratch-stage

#set text(lang: "de", hyphenate: false)
#show <ts-slide-number>: none
#show: presentation.with(
  theme: "labor", class: "IF-08", title: [Viele aus einer], subtitle: [Klone und Listen],
  transition: "fade",
  handout: if "handout" in sys.inputs { int(sys.inputs.handout) } else { false },
)

#let nacht = costume(name: "Nacht", "<svg xmlns='http://www.w3.org/2000/svg' width='480' height='360'><rect width='480' height='360' fill='#24364b'/><path d='M0 300 Q120 270 240 300 T480 295 V360 H0z' fill='#e6edf3'/></svg>")
#let flocke = costume(width: 18, "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-10 -10 20 20'><path d='M0-9V9M-7.8-4.5L7.8 4.5M-7.8 4.5L7.8-4.5' stroke='#fff' stroke-width='2.6' stroke-linecap='round'/></svg>")
#let frage(body) = block(below: 14pt, text(20pt, body))

== Es schneit
#frage[Eine Figur genügt: Jede Flocke ist ein Klon mit eigenem Tempo.]
#scratch-stage(language: "de", figure: flocke, y: 170, backdrops: nacht, local: ("Schritt",), monitors: none,
  start: 2, seed: 4, height: 300pt, ```
Wenn die grüne Flagge angeklickt
verstecke dich
wiederhole fortlaufend
  setze x auf (Zufallszahl von (-230) bis (230))
  setze [Schritt v] auf (Zufallszahl von (2) bis (6))
  erzeuge Klon von [mir selbst v]
  warte (0.1) Sekunden
ende

Wenn ich als Klon entstehe
zeige dich
wiederhole bis <(y-Position) < (-150)>
  ändere y um ((0) - (Schritt))
ende
lösche diesen Klon
```)

== Das Maximum finden
#frage[Welche Zahl steht am Ende in `max`, und wie oft ändert sie sich?]
#scratch-stage(language: "de", variables: (Zahlen: (12, 7, 31, 18, 40, 5)), start: 2, speed: "medium", height: 304pt, ```
Wenn die grüne Flagge angeklickt
setze [i v] auf (1)
setze [max v] auf (Element (1) von [Zahlen v])
wiederhole (Länge von [Zahlen v]) mal
  falls <(Element (i) von [Zahlen v]) > (max)> , dann
    setze [max v] auf (Element (i) von [Zahlen v])
  ende
  ändere [i v] um (1)
ende
```)
