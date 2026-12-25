// Dasselbe Programm zweimal: in einem Zug und Block fuer Block.
#import "@preview/typstage:0.7.0": *
#import "@preview/blockstage:0.1.0": scratch-stage

#set text(lang: "de", hyphenate: false)
#show <ts-slide-number>: none
#show: presentation.with(
  theme: "labor", class: "IF-07", title: [Ein Programm, zwei Abläufe], subtitle: [Am Stück und Block für Block],
  transition: "fade",
  handout: if "handout" in sys.inputs { int(sys.inputs.handout) } else { false },
)

#let frage(body) = block(below: 14pt, text(20pt, body))
#let quadrat = ```
Wenn die grüne Flagge angeklickt
lösche alles
setze Stiftdicke auf (4)
schalte Stift ein
wiederhole (4) mal
  gehe (120) er Schritt
  drehe dich nach rechts um (90) Grad
  warte (0.4) Sekunden
ende
```
#let buehne = scratch-stage.with(quadrat, language: "de", figure: "beetle", height: 304pt, x: -60, y: 60)
// Flagge, lösche, Dicke, Stift, viermal (wiederhole, gehe, drehe, warte), wiederhole
#let klicks = 4 + 4 * 4 + 1

== Am Stück
#frage[Ein Klick, und das ganze Programm läuft.]
#buehne(start: 2, speed: "medium")

== Block für Block
#frage[Jeder Klick führt genau einen Block aus.]
#buehne(steps: range(2, 2 + klicks).map(n => (n, "step")))
