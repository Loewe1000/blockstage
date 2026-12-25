// MakeCode auf dem Calliope mini: sechs Folien fuer den Informatikunterricht.
//
//   bash scripts/beispiele.sh        baut HTML, PDF und Handout nach build/
//
#import "@preview/typstage:0.6.0": *
#import "@preview/blockstage:0.1.0": calliope-stage

#set text(lang: "de", hyphenate: false)
#show <ts-slide-number>: none
#show: presentation.with(
  theme: "labor", class: "IF-07", title: [Der Calliope mini], subtitle: [Ereignisse, Schleifen, Sensoren],
  transition: "fade",
  handout: if "handout" in sys.inputs { int(sys.inputs.handout) } else { false },
)

#let calliope = calliope-stage.with(language: "de", height: 318pt)
#let frage(body) = block(below: 14pt, text(20pt, body))

== Ein Herz, das schlägt
#frage[Was zeigt die LED-Matrix? Beschreibt den Ablauf Schritt für Schritt.]
#calliope(start: 2, speed: "medium", still: 0.5, ```
dauerhaft
  zeige Symbol [Herz v]
  pausiere (ms) (300)
  zeige Symbol [kleines Herz v]
  pausiere (ms) (300)
ende
```)
#speaker-note[
  Darum geht es: »dauerhaft« wiederholt, was darin steht, ohne Ende.
  / 1: Vorhersagen sammeln.
  / 2: Läuft Block für Block. Drei Pfeilspitzen zeigen das echte Tempo.
]

== Knöpfe sind Ereignisse
#frage[Wann läuft welcher Block?]
#calliope(start: 2, press: ((1, "A"), (3, "A"), (5, "A")), still: 7, ```
beim Start
  setze [Punkte v] auf (0)
  zeige Zahl (Punkte)
ende

wenn Knopf [A v] geklickt
  ändere [Punkte v] um (1)
  zeige Zahl (Punkte)
ende

wenn Knopf [B v] geklickt
  setze [Punkte v] auf (0)
  zeige Symbol [Nein v]
ende
```)
#speaker-note[
  Die Knöpfe auf dem Calliope anklicken oder die Tasten A und B drücken.
  In der Sprecheransicht vorher mit M den Zeiger wählen.
]

== Eine Schleife zählt mit
#frage[Welche LED leuchtet zuerst, welche zuletzt?]
#calliope(start: 2, speed: "medium", ```
beim Start
  für [i v] von 0 bis (4)
    Zeichne x (i) y (i)
    pausiere (ms) (300)
  ende
  für [i v] von 0 bis (4)
    Zeichne x ((4) - (i)) y (i)
    pausiere (ms) (300)
  ende
ende
```)

== Würfeln
#frage[Schüttelt den Calliope. Ist der Würfel fair?]
#calliope(start: 2, press: ((0.5, "shake"),), still: 2, ```
wenn [geschüttelt v]
  setze [Wurf v] auf (wähle eine zufällige Zahl von (1) bis (6))
  zeige Zahl (Wurf)
  wenn <(Wurf) = (6)> dann
    setze Farbe auf (Grün v)
  ansonsten
    eingebaute RGB-LEDs ausschalten
  ende
ende
```)

== Ein Nachtlicht
#frage[Ab welcher Helligkeit geht das Licht aus?]
#calliope(start: 2, sensors: (light: 40), still: 1, ```
dauerhaft
  wenn <(Lichtstärke) < (100)> dann
    setze Farbe auf (Gelb v)
    zeige Symbol [Schlafen v]
  ansonsten
    eingebaute RGB-LEDs ausschalten
    zeige Symbol [glücklich v]
  ende
ende
```)
#speaker-note[Den Regler unter dem Calliope langsam nach rechts ziehen und die Grenze suchen.]

== Töne und Laufschrift
#frage[Was passiert nacheinander, was gleichzeitig?]
#calliope(start: 2, still: 2.2, stage-width: 44%, ```
beim Start
  setze Farbe auf (Blau v)
  spiele (Melodie [C E G C5 G E C -] mit Tempo (240) (bpm)) [im Hintergrund v]
  zeige Text [Hallo 7b]
  zeige Symbol [Ja v]
ende
```)
