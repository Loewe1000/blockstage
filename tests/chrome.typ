// Deck fuer tests/chrome.js: je Folie ein Verhalten der Buehne.
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#set text(lang: "de")
#show: presentation.with(title: [Pruefdeck])

== Tasten
#scratch-stage(language: "de", start: 2, ```
Wenn die grüne Flagge angeklickt
setze [Schritte v] auf (0)
wiederhole fortlaufend
  falls <Taste [Pfeil nach rechts v] gedrückt?> , dann
    ändere x um (5)
    ändere [Schritte v] um (1)
  ende
ende
```)

== Endlos
#scratch-stage(language: "de", start: 2, monitors: none, ```
Definiere tief (n)
call tief ((n) + (1))

Wenn die grüne Flagge angeklickt
setze [n v] auf (0)
wiederhole fortlaufend
  ändere [n v] um (1)
ende

Wenn die grüne Flagge angeklickt
call tief (1)

Wenn die grüne Flagge angeklickt
wiederhole fortlaufend
  drehe dich nach rechts um (3) Grad
ende
```)

== Frage
#scratch-stage(language: "de", start: 2, answers: ("Ada",), ```
Wenn die grüne Flagge angeklickt
frage [Wie heißt du?] und warte
sage (verbinde [Hallo ] und (Antwort))
```)

== Zwei
#side-by-side(
  scratch-stage(language: "de", name: "a", start: 2, height: 250pt, ```
  Wenn die grüne Flagge angeklickt
  gehe (50) er Schritt
  ```),
  scratch-stage(language: "en", name: "b", start: 3, height: 250pt, ```
  when green flag clicked
  move (70) steps
  ```),
)

== Einzeln
#scratch-stage(language: "de", steps: ((2, "step"), (3, "step"), (4, "step"), (5, "step")), ```
Wenn die grüne Flagge angeklickt
gehe (10) er Schritt
warte (2) Sekunden
gehe (10) er Schritt
gehe (10) er Schritt
```)

== Zufall
#scratch-stage(language: "de", start: 2, height: 300pt,
  figure: costume(bytes("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 40'><rect width='40' height='40' fill='#775599'/></svg>"), width: 40),
  actors: (actor("Zweite", x: -100, code: ```
  Wenn die grüne Flagge angeklickt
  schalte Stift ein
  wiederhole fortlaufend
    gehe zu x: (Zufallszahl von (-200) bis (200)) y: (Zufallszahl von (-150) bis (150))
    warte (0.2) Sekunden
  ende
  ```),), ```
Wenn die grüne Flagge angeklickt
wiederhole fortlaufend
  falls <Taste [Pfeil nach oben v] gedrückt?> , dann
    ändere y um (4)
  ende
  ändere x um (Zufallszahl von (-5) bis (5))
ende
```)

== Gleiten
#scratch-stage(language: "de", ```
Wenn die grüne Flagge angeklickt
gehe (50) er Schritt
gleite in (1) Sek. zu x: (150) y: (0)
gehe (10) er Schritt
```)

== Calliope
#calliope-stage(language: "de", sensors: (light: 40), ```
beim Start
  setze [n v] auf (0)
ende

wenn Knopf [A v] geklickt
  ändere [n v] um (1)
  zeige Zahl (n)
ende

wenn Knopf [A+B v] geklickt
  ändere [n v] um (100)
ende

wenn [geschüttelt v]
  zeige Symbol [Herz v]
  spiele Ton (Hz) (440)
ende

dauerhaft
  setze [Licht v] auf (Lichtstärke)
ende
```)

== Calliope Block für Block
#calliope-stage(language: "de", steps: ((2, "step"), (3, "step"), (4, "step"), (5, "step")), ```
beim Start
  zeige Symbol [Herz v]
  (2) -mal wiederholen
    zeige Text [ab]
  ende
ende
```)

== Roboter
#robot-stage(start: 2, field: ">.oZ#", ```
gehe
gehe
hebe Murmel auf
gehe
gehe
```)

== Schildkroete Block für Block
#turtle-stage(steps: ((2, "step"), (3, "step"), (4, "step")), ```
wiederhole (4) mal:
  gehe (50) Schritte
  drehe um (90)° nach rechts ↻
ende
```)

== microbit
#microbit-stage(language: "de", ```
wenn Logo [gedrückt v]
  ändere [n v] um (1)
ende
dauerhaft
  setze [w v] auf (Kompassausrichtung (°))
ende
```)

== Roberta
#roberta-stage(speed: "medium", ```
Start
  Variable n : Zahl ← 0
Wiederhole unendlich oft
  wenn Taste A gedrückt?
    erhöhe n um 1
  sonst
    Lösche Bildschirm
  Ende
Ende
```)

== Melodie
#calliope-stage(language: "de", speed: "medium", ```
beim Start
  spiele (Melodie [C E G C5] mit Tempo (240) (bpm)) [im Hintergrund v]
  zeige Symbol [Herz v]
  zeige Symbol [Ja v]
ende
wenn [geschüttelt v]
  zeige Symbol [Nein v]
ende
```)

== Angehängt
#roberta-stage(```
Start
wenn Taste A gedrückt?
  Zeige Bild Herz
sonst
  Zeige Bild Lächeln
Ende
Zeige Text "ab"
```)

== Klone
#scratch-stage(language: "de", backdrops: costume("<svg xmlns='http://www.w3.org/2000/svg' width='480' height='360'><rect width='480' height='360' fill='#224466'/></svg>"), ```
Wenn die grüne Flagge angeklickt
verstecke dich
wiederhole fortlaufend
  gehe zu x: (Zufallszahl von (-200) bis (200)) y: (170)
  ändere Effekt [Farbe v] um (20)
  erzeuge Klon von [mir selbst v]
  warte (0.2) Sekunden
ende

Wenn ich als Klon entstehe
zeige dich
wiederhole (40) mal
  ändere y um (-8)
ende
lösche diesen Klon
```)

== Liste
#scratch-stage(language: "de", variables: (Zahlen: (4, 9)), ```
Wenn die grüne Flagge angeklickt
wiederhole (8) mal
  füge (Länge von [Zahlen v]) zu [Zahlen v] hinzu
ende
ersetze Element (1) von [Zahlen v] durch [x]
```)

== Mauszeiger
#scratch-stage(language: "de", start: 2, ```
Wenn die grüne Flagge angeklickt
wiederhole fortlaufend
  gehe zu [Mauszeiger v]
  falls <Maustaste gedrückt?> , dann
    ändere Größe um (1)
  ende
ende
```)

== Näher heran
#scratch-stage(language: "de", start: 2, speed: "slow", zoom: ((2, "follow"), (3, "20-22"), (4, auto)),
  "Wenn die grüne Flagge angeklickt\n" + range(1, 31).map(i => "gehe (" + str(i) + ") er Schritt").join("\n"))

== Große Bühne
#scratch-stage(language: "de", zoom: ((2, "stage"), (3, auto)), start: 2, speed: "full", position: true, ```
Wenn die grüne Flagge angeklickt
wiederhole fortlaufend
  gehe zu [Mauszeiger v]
ende
```)

== Danach
Nichts.
