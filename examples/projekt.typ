// Ein Scratch-Projekt auf der Folie, mit seinen Figuren und seinem Code.
// labyrinth.sb3 ist aus Scratch gespeichert denkbar; hier baut es labyrinth.py.
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": *
#set text(lang: "de")
#show: presentation.with(title: [Ein Projekt aus Scratch], subtitle: [Labyrinth])

#let labyrinth = read("labyrinth.sb3", encoding: none)

== Wie steuert man den Käfer?
#sb3-stage(labyrinth, language: "de", sprite: "Käfer", scripts: 1, start: 2)

== Was macht jede Münze?
#sb3-stage(labyrinth, language: "de", sprite: "Münze", start: 2, still: 1)

== Die Figur allein
#scratch-stage(language: "de", figure: sb3-figure(labyrinth, sprite: "Käfer"), start: 2, ```
Wenn die grüne Flagge angeklickt
wiederhole (4) mal
  gehe (80) er Schritt
  wechsle zum nächsten Kostüm
  drehe dich nach links um (90) Grad
ende
```)
