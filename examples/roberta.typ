// Open Roberta (NEPO) auf dem Calliope mini.
//
//   bash scripts/beispiele.sh        baut HTML, PDF und Handout nach build/
//
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": roberta-stage

#set text(lang: "de", hyphenate: false)
#show <ts-slide-number>: none
#show: presentation.with(
  theme: "labor", class: "IF-08", title: [Open Roberta], subtitle: [Der Calliope mini fragt seine Tasten ab],
  transition: "fade",
  handout: if "handout" in sys.inputs { int(sys.inputs.handout) } else { false },
)

#let frage(body) = block(below: 14pt, text(20pt, body))
#let roberta = roberta-stage.with(height: 304pt)

== Ein Herz, das schlägt
#frage[Was zeigt die LED-Matrix? Beschreibt den Ablauf Schritt für Schritt.]
#roberta(start: 2, speed: "medium", still: 0.3, ```
Start
Wiederhole unendlich oft
  Zeige Bild Herz
  Warte ms 500
  Lösche Bildschirm
  Warte ms 500
Ende
```)

== Eine Taste abfragen
#frage[Was passiert, solange niemand die Taste drückt?]
#roberta(start: 2, press: ((0.5, "A"),), still: 0.6, ```
Start
Wiederhole unendlich oft
  wenn Taste A gedrückt?
    Zeige Bild Lächeln
  sonst
    Lösche Bildschirm
  Ende
Ende
```)
#speaker-note[
  Hier gibt es kein Ereignis »Knopf geklickt«: Das Programm fragt in jeder Runde neu.
  Angehalten bleibt die Taste nach dem Anklicken unten, bis sie noch einmal angeklickt wird.
]

== Punkte zählen
#frage[Warum steht die Variable schon unter »Start«?]
#roberta(start: 2, press: ((0.5, "A"), (3, "A")), still: 5, ```
Start
  Variable Punkte : Zahl ← 0
Wiederhole unendlich oft
  Warte bis Taste A gedrückt?
  erhöhe Punkte um 1
  Zeige Text Punkte
Ende
```)

== Ein Nachtlicht
#frage[Ab wie viel Prozent geht das Licht aus?]
#roberta(start: 2, sensors: (light: 10), still: 0.5, ```
Start
Wiederhole unendlich oft
  wenn gib Wert % Lichtsensor < 30
    Schalte RGB LED an Farbe (#ffcc00)
  sonst
    Schalte RGB LED aus
  Ende
Ende
```)

== Töne und ein Zähler
#frage[Welche Zahlen erscheinen?]
#roberta(start: 2, ```
Start
Spiele Achtelnote C4
Spiele Achtelnote E4
Spiele Viertelnote G4
Zähle i von 0 solange Zähler < 10 mit Schrittweite 3
  Zeige Zeichen i
  Warte ms 400
Ende
```)
