// Scratch auf der Folie: fuenf Folien fuer den Informatikunterricht.
//
//   bash scripts/beispiele.sh        baut HTML, PDF und Handout nach build/
//
#import "@preview/typstage:0.6.0": *
#import "@preview/blockstage:0.1.0": actor, scratch-stage

#set text(lang: "de", hyphenate: false)
#show <ts-slide-number>: none
#show: presentation.with(
  theme: "labor", class: "IF-07", title: [Programme, die laufen], subtitle: [Schleifen, Variablen, Ereignisse],
  transition: "fade",
  // --input handout=3 setzt drei Folien je Blatt
  handout: if "handout" in sys.inputs { int(sys.inputs.handout) } else { false },
)

#let buehne = scratch-stage.with(language: "de", figure: "beetle", height: 318pt)
#let frage(body) = block(below: 14pt, text(20pt, body))

== Ein Quadrat zeichnen
#frage[Welche Figur läuft der Käfer ab? Zeichnet sie zuerst selbst.]
#buehne(start: 2, x: -60, y: 60, ```
Wenn die grüne Flagge angeklickt
lösche alles
setze Stiftdicke auf (4)
schalte Stift ein
wiederhole (4) mal
  gehe (120) er Schritt
  drehe dich nach rechts um (90) Grad
  warte (0.5) Sekunden
ende
```)
#speaker-note[
  Darum geht es: Eine Schleife ersetzt viermal denselben Block.
  / 1: Vermutungen sammeln, noch nicht starten.
  / 2: Das Programm läuft von selbst los. Mit der Flagge beliebig oft wiederholen.
  / Hinweis: Das langsame Tempo (eine Pfeilspitze) lässt Zeit, jeden Block laut mitzusprechen. Drei sind das Tempo von Scratch.
]

== Vom Quadrat zum Vieleck
#frage[Was ändert sich, wenn die Zahl der Ecken wächst?]
#buehne(start: 2, x: -45, y: -90, ```
Definiere Vieleck (n) mit Seite (s)
wiederhole (n) mal
  gehe (s) er Schritt
  drehe dich nach links um ((360) / (n)) Grad
  warte (0.3) Sekunden
ende

Wenn die grüne Flagge angeklickt
lösche alles
setze Stiftdicke auf (4)
schalte Stift ein
setze [Ecken v] auf (3)
wiederhole (4) mal
  call Vieleck (Ecken) mit Seite (75)
  ändere [Ecken v] um (1)
ende
```)
#speaker-note[
  Darum geht es: Der Drehwinkel hängt von der Eckenzahl ab, 360° geteilt durch n.
  / 2: Es entstehen Dreieck, Viereck, Fünfeck und Sechseck an derselben Seite.
  / Fehler: Viele rechnen mit dem Innenwinkel statt mit dem Außenwinkel.
]

== Vom Rand abprallen
#frage[Zwei Skripte laufen gleichzeitig. Wofür ist welches zuständig?]
#buehne(start: 2, direction: 60, still: 9, ```
Wenn die grüne Flagge angeklickt
wiederhole fortlaufend
  gehe (6) er Schritt
  pralle vom Rand ab
ende

Wenn die grüne Flagge angeklickt
lösche alles
setze Stiftdicke auf (3)
schalte Stift ein
wiederhole fortlaufend
  warte (1) Sekunden
  ändere Stift [Farbe v] um (12)
ende
```)
#speaker-note[
  Darum geht es: Skripte mit demselben Kopfblock laufen nebeneinander.
  / 2: Fragen: „Was passiert, wenn man das zweite Skript weglässt?“
  / Hinweis: Das Programm endet nie. Mit Pause anhalten oder weiterblättern.
]

== Den Ball fangen
#frage[Steuere den Fänger mit den Pfeiltasten. Welcher Block fragt die Taste ab?]
#buehne(
  figure: "paddle", figure-name: "Fänger", y: -150, still: 1.2,
  variables: (Punkte: 0),
  actors: (actor("Ball", x: 60, y: 150, code: ```
  Wenn die grüne Flagge angeklickt
  gehe zu x: (Zufallszahl von (-200) bis (200)) y: (150)
  wiederhole bis <(y-Position) < (-165)>
    ändere y um ((-4) - ((Punkte) / (3)))
    falls <wird [Fänger v] berührt?> , dann
      ändere [Punkte v] um (1)
      gehe zu x: (Zufallszahl von (-200) bis (200)) y: (150)
    ende
  ende
  sage [Vorbei!] für (1) Sekunden
  stoppe [alles v]
  ```),),
  ```
Wenn die grüne Flagge angeklickt
setze [Punkte v] auf (0)
gehe zu x: (0) y: (-150)
wiederhole fortlaufend
  falls <Taste [Pfeil nach rechts v] gedrückt?> , dann
    ändere x um (9)
  ende
  falls <Taste [Pfeil nach links v] gedrückt?> , dann
    ändere x um (-9)
  ende
ende
```)
#speaker-note[
  Darum geht es: Eingaben abfragen, immer wieder, in einer Endlosschleife.
  / 1: Mit der grünen Flagge starten. Solange das Spiel läuft, gehören die Pfeiltasten ihm; Esc gibt sie der Folie zurück.
  / Hinweis: Der Ball hat ein eigenes Skript, das hier nicht zu sehen ist.
]

== Wo steckt der Fehler?
#frage[Das Programm soll ein Quadrat zeichnen. Verfolgt Block für Block, was geschieht.]
#buehne(
  steps: range(2, 9).map(n => (n, "step")) + ((9, "resume"),), x: -160, y: 60, ```
Wenn die grüne Flagge angeklickt
lösche alles
setze Stiftdicke auf (4)
schalte Stift ein
wiederhole (4) mal
  gehe (80) er Schritt
ende
drehe dich nach rechts um (90) Grad
```)
#solution[Der Block „drehe dich“ steht hinter der Schleife. Er gehört hinein.]
#speaker-note[
  Darum geht es: Ein Programm lesen, indem man es Schritt für Schritt ausführt.
  / 2: Die ersten sieben Klicks führen je einen Block aus. Vor jedem Klick fragen: „Was passiert jetzt?“
  / 9: Der Rest läuft in einem Zug: vier Strecken hintereinander, die Drehung kommt zu spät.
  / Hinweis: Die Knöpfe unter der Bühne gehen auch einen Block zurück.
]
