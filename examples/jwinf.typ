// Roboter und Schildkroete mit den Bloecken des Jugendwettbewerbs Informatik.
//
//   bash scripts/beispiele.sh        baut HTML, PDF und Handout nach build/
//
#import "@preview/typstage:0.6.0": *
#import "@preview/blockstage:0.1.0": robot-stage, turtle-stage

#set text(lang: "de", hyphenate: false)
#show <ts-slide-number>: none
#show: presentation.with(
  theme: "labor", class: "IF-06", title: [Roboter und Schildkröte], subtitle: [Schleifen, Bedingungen, Unterprogramme],
  transition: "fade",
  handout: if "handout" in sys.inputs { int(sys.inputs.handout) } else { false },
)

#let frage(body) = block(below: 14pt, text(20pt, body))
#let roboter = robot-stage.with(height: 318pt)
#let kroete = turtle-stage.with(height: 318pt)

== Kommt der Roboter ans Ziel?
#frage[Lauft das Programm im Kopf durch. Auf welchem Feld endet es?]
#roboter(start: 2, field: ```
#####
>..##
##..Z
#####
```, ```
Roboter-Programm
gehe
gehe
drehe nach rechts
gehe
drehe nach links
gehe
gehe
```)
#speaker-note[
  / 1: Jeder schreibt sein Endfeld auf.
  / 2: Läuft Block für Block. Das Ergebnis steht am Ende unter dem Gitter.
]

== Hier stimmt etwas nicht
#frage[Welcher Block ist falsch?]
#roboter(start: 2, field: ```
......
>.#.Z.
......
```, ```
Roboter-Programm
gehe nach rechts
gehe nach unten
wiederhole (3) mal:
  gehe nach rechts
ende
gehe nach oben
gehe nach unten
```)

== Alle Murmeln einsammeln
#frage[Wie oft wird die Bedingung geprüft?]
#roboter(start: 2, field: ```
>o.oo.o
```, ```
Roboter-Programm
wiederhole (6) mal:
  gehe
  falls <auf Objekt>
    hebe Murmel auf
  ende
ende
```)

== Eine Kiste schieben
#frage[Warum reicht »schiebe Kiste« zweimal?]
#roboter(start: 2, field: ```
#######
#..K.x#
#^....#
#######
```, ```
Roboter-Programm
gehe
drehe nach rechts
gehe nach rechts
wiederhole (2) mal:
  schiebe Kiste
ende
```)

== Ein Quadrat
#frage[Was müsst ihr für ein Sechseck ändern?]
#kroete(start: 2, x: -60, y: -60, ```
Schildkröten-Programm
wiederhole (4) mal:
  gehe (120) Schritte
  drehe um (90)° nach rechts ↻
ende
```)

== Eine Blüte aus Quadraten
#frage[Wie viele Quadrate zeichnet die Schildkröte?]
#kroete(start: 2, speed: "full", stage-width: 47%, ```
Schildkröten-Programm
wiederhole (8) mal:
  quadrat ::funktionen
  drehe um (45)° nach rechts ↻
ende

um [quadrat v]
  setze Farbe [#2f6db5]
  wiederhole (4) mal:
    gehe (90) Schritte
    drehe um (90)° nach rechts ↻
  ende
ende
```)
#speaker-note[»quadrat« ist ein Unterprogramm: einmal beschrieben, achtmal benutzt.]

== Immer größer
#frage[Welche Zahl steht am Ende in »weg«?]
#kroete(start: 2, speed: "full", ```
Schildkröten-Programm
setze [weg v] auf (10)
wiederhole [solange v] <(weg) < (200)>
  gehe (weg) Schritte
  drehe um (90)° nach links ↺
  erhöhe [weg v] um (10)
ende
```)
