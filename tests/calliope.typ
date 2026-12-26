// Prueft den Calliope vom MakeCode-Text bis zu LEDs und Variablen, wie
// tests/maschine.typ fuer Scratch.
#import "../src/lib.typ": *

#let zahl = counter("ok")
#let gleich(was, ist, soll) = {
  assert(ist == soll, message: was + ": ist " + repr(ist) + ", soll " + repr(soll))
  zahl.step()
}
#let lauf(code, ..a) = calliope-result(code, language: "de", ..a)
#let var(code, ..a) = lauf(code, ..a).variables
/// Matrix als Text, damit man sie im Test sieht.
#let bild(r) = r.leds.map(z => z.map(l => if l > 0 { "#" } else { "." }).join()).join("|")
#let HERZ = ".#.#.|#####|#####|.###.|..#.."

#context {
  // ── Matrix ──
  let r = lauf("beim Start\n  zeige Symbol [Herz v]\nende")
  gleich("Herz", (bild(r), r.running), (HERZ, false))
  gleich("Ein Symbol steht 600 ms", r.seconds, 19 / 30)
  gleich("Englisch dasselbe", bild(calliope-result("on start\n  show icon [heart v]\nend")), HERZ)
  gleich("zeige LEDs", bild(lauf("zeige LEDs [#...#|.#.#.|..#..|.#.#.|#...#]")), "#...#|.#.#.|..#..|.#.#.|#...#")
  gleich("Pfeil", bild(lauf("zeige Pfeil [Norden v]")), "..#..|.###.|#.#.#|..#..|..#..")
  gleich("Eine Ziffer bleibt stehen", bild(lauf("zeige Zahl (7)")), "#####|...#.|..#..|.#...|#....")
  gleich("Laufschrift beginnt rechts", bild(lauf("zeige Zahl (77)", still: 0.31)), "...##|.....|.....|....#|...#.")
  gleich("und läuft ganz hinaus", (bild(lauf("zeige Text [Hallo]")), lauf("zeige Text [Hallo]").running), (".....|.....|.....|.....|.....", false))
  gleich("Hallo braucht rund fünf Sekunden", calc.round(lauf("zeige Text [Hallo]").seconds), 5)
  gleich("LEDs einzeln", bild(lauf("Zeichne x (1) y (2)\nZeichne x (4) y (0)\nlösche x (1) y (2)\nschalte x (0) y (4) um\nZeichne x (9) y (0)")), "....#|.....|.....|.....|#....")
  gleich("Punkt x y", var("Zeichne x (1) y (2)\nsetze [a v] auf <Punkt x (1) y (2)>\nsetze [b v] auf <Punkt x (0) y (0)>"), (a: "true", b: "false"))
  gleich("Löschen", bild(lauf("zeige Symbol [Herz v]\nBildschirminhalt löschen")), ".....|.....|.....|.....|.....")
  gleich("Säulendiagramm halb voll", bild(lauf("zeichne Säulendiagramm von (128) bis (255) serielle Ausgabe <falsch>")), ".....|.....|.###.|#####|#####")
  gleich("Helligkeit einer LED", lauf("Zeichne x (0) y (0) Helligkeit (99)").leds.first().first(), 99)

  // ── Steuerung ──
  gleich("Index von 0 bis 4 läuft fünfmal", var("für [i v] von 0 bis (4)\n  ändere [n v] um (1)\nende"), (i: "5", n: "5"))
  gleich("Diagonale", bild(lauf("für [i v] von 0 bis (4)\n  Zeichne x (i) y (i)\nende")), "#....|.#...|..#..|...#.|....#")
  gleich("Wiederholen", var("(4) -mal wiederholen\n  ändere [n v] um (2)\nende"), (n: "8"))
  gleich("Während", var("setze [n v] auf (1)\nwährend <(n) < (100)>\n  setze [n v] auf ((n) × (3))\nende"), (n: "243"))
  gleich("Verschachtelt", var("für [i v] von 0 bis (2)\n  (3) -mal wiederholen\n    ändere [n v] um (i)\n  ende\nende"), (i: "3", n: "9"))
  gleich("Wenn und ansonsten", var("wenn <(1) > (2)> dann\n  setze [a v] auf (1)\nansonsten\n  setze [a v] auf (2)\nende"), (a: "2"))
  gleich("Abbrechen", var("für [i v] von 0 bis (9)\n  wenn <(i) = (3)> dann\n    abbrechen\n  ende\n  ändere [s v] um (i)\nende"), (i: "3", s: "3"))
  gleich("Fortsetzen", var("für [i v] von 0 bis (4)\n  wenn <(i) = (3)> dann\n    fortsetzen\n  ende\n  ändere [s v] um (i)\nende"), (i: "5", s: "7"))
  gleich("Abbrechen gilt für die innere Schleife", var("(3) -mal wiederholen\n  während <wahr>\n    ändere [n v] um (1)\n    abbrechen\n  ende\n  ändere [m v] um (1)\nende"), (n: "3", m: "3"))
  let feld = lauf("setze [l v] auf (leeres Array)\n(l) füge Wert (5) am Ende hinzu\n(l) füge Wert (7) am Ende hinzu\nsetze [k v] auf (Array-Länge (l))\nfür Element [w v] von (l)\n  ändere [s v] um (w)\nende")
  gleich("Array", (feld.lists, feld.variables), ((l: ("5", "7")), (k: "2", w: "7", s: "12")))
  gleich("Warten bis", var("beim Start\n  warten bis <Knopf [A v] ist geklickt>\n  setze [a v] auf (1)\nende", still: 1), (a: "0"))
  gleich("dauerhaft beginnt nach »beim Start«", var("dauerhaft\n  ändere [n v] um (1)\n  pausiere (ms) (1000)\nende\nbeim Start\n  pausiere (ms) (2000)\n  setze [n v] auf (10)\nende", still: 2.5), (n: "11"))
  gleich("alle 500 ms", var("alle (500) ms\n  ändere [n v] um (1)\nende", still: 5.1), (n: "11"))

  // Erst ein Blockst nach 0.4.5 liest »ansonsten wenn«; bis dahin meldet es sich (meldungen.sh).
  import "@preview/blockst:0.4.1": makecode-parse
  let zweige = "wenn <(n) > (10)> dann\n  setze [a v] auf (1)\nansonsten wenn <(n) > (5)> dann\n  setze [a v] auf (2)\nansonsten wenn <(n) > (2)> dann\n  setze [a v] auf (3)\nansonsten\n  setze [a v] auf (4)\nende"
  if "else-ifs" in makecode-parse(zweige, language: "de").first() {
    gleich("Ansonsten wenn", (11, 6, 3, 1).map(n => var(zweige, variables: (n: n)).a), ("1", "2", "3", "4"))
  }

  // Funktionen, gefüllte Arrays und Projektdateien liest erst ein Blockst nach 0.4.5.
  import "@preview/blockst:0.4.1" as bl
  if "makecode-project" in dictionary(bl) {
    gleich("Funktion mit Wert", var("beim Start\n  Aufruf plus (5)\n  Aufruf plus (2)\nende\nFunktion plus (z)\n  ändere [n v] um (z)\nende"), (n: "7"))
    gleich("Funktion ruft Funktion", var("beim Start\n  Aufruf a\n  ändere [n v] um (1)\nende\nFunktion b\n  ändere [n v] um (10)\nende\nFunktion a\n  Aufruf b\n  Aufruf b\nende"), (n: "21"))
    gleich("Array von", lauf("setze [l v] auf (Array von (4) (5) (6))").lists, (l: ("4", "5", "6")))
    let p = bl.makecode-project(read("makecode.hex", encoding: none))
    gleich("Projektdatei", (p.name, p.scripts.len() > 1), ("Punkte sammeln", true))
    let _ = lauf(p.scripts.join("\n\n"), press: ((1, "A"),))
  }

  // ── Rechnen ──
  let op(t) = var("setze [a v] auf " + t).a
  gleich("Rechnen", (op("((2) + (3))"), op("((2) - (3))"), op("((2) × (3))"), op("((1) / (4))"), op("((2) ** (5))"), op("(Rest von (-7) / (3))")), ("5", "-1", "6", "0.25", "32", "-1"))
  gleich("Vergleichen", (op("<(1) ≤ (1)>"), op("<(1) ≥ (2)>"), op("<(1) ≠ (2)>"), op("<nicht <wahr>>")), ("true", "false", "true", "false"))
  gleich("min, max, begrenze", (op("([min v] von (3) und (5))"), op("([max v] von (3) und (5))"), op("(begrenze (9) zwischen (1) und (6))"), op("(Betrag von (-4))")), ("3", "5", "6", "4"))
  gleich("Texte", (op("(verbinde [a] [b])"), op("(Länge von [abc])")), ("ab", "3"))

  // ── Eingaben ──
  let zaehl = "beim Start\n  setze [n v] auf (0)\nende\nwenn Knopf [A v] geklickt\n  ändere [n v] um (1)\nende\nwenn Knopf [B v] geklickt\n  ändere [n v] um (10)\nende\nwenn Knopf [A+B v] geklickt\n  ändere [n v] um (100)\nende"
  gleich("Knopf A", var(zaehl, press: ((1, "A"), (1.5, "A"))), (n: "2"))
  gleich("Knopf B", var(zaehl, press: ((1, "B"),)), (n: "10"))
  gleich("A+B zählt nur zusammen", var(zaehl, press: ((1, "A+B"),)), (n: "100"))
  gleich("Drücke stellen sich an", var("wenn Knopf [A v] geklickt\n  ändere [n v] um (1)\n  pausiere (ms) (1000)\nende", press: ((1, "A"), (1.1, "A"), (1.2, "A"))), (n: "3"))
  gleich("Schütteln", bild(lauf("wenn [geschüttelt v]\n  zeige Symbol [Herz v]\nende", press: ((1, "shake"),))), HERZ)
  gleich("Pin", var("wenn Pin [P0 v] gedrückt\n  setze [a v] auf (1)\nende", press: ((1, "P0"),)), (a: "1"))
  gleich("Fühler am Anfang", var("setze [t v] auf (Temperatur (°C))\nsetze [l v] auf (Lichtstärke)\nsetze [x v] auf (Beschleunigung (mg) [x v])", sensors: (light: 7, x: -300)), (t: "21", l: "7", x: "-300"))
  gleich("Fühler ändert sich", var("dauerhaft\n  setze [l v] auf (Lichtstärke)\nende", press: ((1, (light: 9)),), still: 2), (l: "9"))

  // ── Licht und Ton ──
  gleich("RGB", lauf("setze Farbe auf (Rot v)").rgb, ("#ff0000",) * 3)
  gleich("RGB gemischt", lauf("setze Farbe auf (Rot (255) Grün (128) Blau (0))").rgb.first(), "#ff8000")
  gleich("Drei Farben, dann aus", (lauf("setze Farben auf [#ff0000] [#00ff00] [#0000ff] Helligkeit (20)").rgb, lauf("setze Farbe auf (Rot v)\neingebaute RGB-LEDs ausschalten").rgb), (("#ff0000", "#00ff00", "#0000ff"), ("#000000",) * 3))
  let m = "spiele (Melodie [C - G] mit Tempo (120) (bpm)) "
  gleich("Melodie", (0.2, 0.7, 1.2).map(t => lauf(m + "[bis zum Ende v]", still: t).tone), (262, 0, 392))
  gleich("Bis zum Ende wartet, im Hintergrund nicht", (var(m + "[bis zum Ende v]\nsetze [a v] auf (1)", still: 1), var(m + "[im Hintergrund v]\nsetze [a v] auf (1)", still: 1)), ((a: "0"), (a: "1")))
  gleich("Dauerton und Stille", (lauf("spiele Ton (Hz) (440)").tone, lauf("spiele Ton (Hz) (440)\nalle Soundeffekte anhalten").tone), (440, 0))
}

#set page(width: 9cm, height: auto, margin: 6mm)
#context [Alle #zahl.final().first() Prüfungen bestanden.]
