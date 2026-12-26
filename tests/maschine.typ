// Prueft die Maschine vom Scratch-Text bis zum Ergebnis. Uebersetzt die Datei,
// sind alle Pruefungen bestanden; sonst nennt der Abbruch die erste, die es
// nicht ist.
#import "../src/lib.typ": *

#let zahl = counter("ok")
#let nahe(a, b) = if type(a) in (int, float) and type(b) in (int, float) { calc.abs(a - b) < 0.001 } else if type(a) == array and type(b) == array { a.len() == b.len() and a.zip(b).all(((x, y)) => nahe(x, y)) } else { a == b }
#let gleich(was, ist, soll) = {
  assert(nahe(ist, soll), message: was + ": ist " + repr(ist) + ", soll " + repr(soll))
  zahl.step()
}
#let lauf(code, ..a) = scratch-result(code, language: "de", ..a)
#let var(code, ..a) = lauf(code, ..a).variables
#let ort(r) = { let f = r.figures.first(); (f.x, f.y, f.direction) }

#context {
  // ── Ort, Richtung, Spur ──
  let quadrat = "Wenn die grüne Flagge angeklickt\nschalte Stift ein\nwiederhole (4) mal\n  gehe (100) er Schritt\n  drehe dich nach rechts um (90) Grad\nende"
  let r = lauf(quadrat)
  gleich("Quadrat endet am Anfang", ort(r), (0, 0, 90))
  gleich("Quadrat hat eine geschlossene Spur", r.trail, (((0, 0), (100, 0), (100, -100), (0, -100), (0, 0)),))
  gleich("Quadrat: vier Durchläufe, vier Bilder, eins zum Prüfen", r.frames, 5)
  let en = scratch-result("when green flag clicked\npen down\nrepeat (4)\n  move (100) steps\n  turn right (90) degrees\nend")
  gleich("Englisch rechnet dasselbe", (ort(en), en.trail, en.frames), (ort(r), r.trail, r.frames))
  gleich("Links herum", ort(lauf("drehe dich nach links um (120) Grad\ngehe (10) er Schritt")), (-5, 8.6603, -30))
  gleich("Richtung bleibt zwischen -180 und 180", ort(lauf("setze Richtung auf (270) Grad")), (0, 0, -90))
  gleich("Koordinaten", ort(lauf("gehe zu x: (30) y: (-40)\nändere x um (5)\nändere y um (5)")), (35, -35, 90))
  gleich("Ein Zipfel bleibt auf der Bühne", ort(lauf("setze x auf (9999)", figure: "box")), (243, 0, 90))
  gleich("Startwerte", ort(lauf("gehe (10) er Schritt", x: 5, y: 6, direction: 0)), (5, 16, 0))
  gleich("Drehe dich zu", ort(lauf("drehe dich zu [Ball v]", actors: (actor("Ball", x: 0, y: -50),))), (0, 0, 180))
  let w = lauf("setze Stiftdicke auf (5)\nschalte Stift ein\nschalte Stift aus\ngehe (50) er Schritt\nschalte Stift ein\ngehe (10) er Schritt")
  gleich("Stift aus lässt Lücken", w.trail, (((0, 0),), ((50, 0), (60, 0))))
  gleich("Lösche alles", lauf("schalte Stift ein\ngehe (50) er Schritt\nlösche alles").trail, ())

  // ── Rand ──
  let ball(..a) = lauf(figure: "ball", ..a)
  let rechts = ball("wiederhole (30) mal\n  gehe (10) er Schritt\n  pralle vom Rand ab\nende")
  // Der Ball hat den Radius 14, der Umkehrpunkt liegt also bei x = 226.
  gleich("Senkrecht auf den Rand: zurück auf demselben Weg", (rechts.figures.first().y, rechts.figures.first().direction), (0, -90))
  gleich("Einfallswinkel gleich Ausfallswinkel", ort(ball("pralle vom Rand ab", x: 235, y: 0, direction: 60)), (226, 0, -60))
  gleich("Oben", ort(ball("pralle vom Rand ab", x: 0, y: 175, direction: 30)), (0, 166, 150))
  gleich("Nicht am Rand: nichts", ort(ball("pralle vom Rand ab", x: 200, direction: 60)), (200, 0, 60))
  gleich("Berührt den Rand", var("setze [a v] auf <wird [Rand v] berührt?>\nsetze x auf (235)\nsetze [b v] auf <wird [Rand v] berührt?>", figure: "ball"), (a: "false", b: "true"))
  let zwei = "setze [a v] auf <wird [Ball v] berührt?>\nsetze x auf (100)\nsetze [b v] auf <wird [Ball v] berührt?>\nsetze [d v] auf (Entfernung von [Ball v])"
  gleich("Berührt eine Figur", var(zwei, figure: "box", actors: (actor("Ball", x: 130),)), (a: "false", b: "true", d: "30"))

  // ── Zeit: 30 Bilder je Sekunde ──
  gleich("Warten", lauf("warte (1) Sekunden").frames, 31)
  gleich("Warte null gibt ein Bild ab", lauf("warte (0) Sekunden").frames, 2)
  gleich("Sagen für Sekunden", (lauf("sage [Hallo] für (2) Sekunden").frames, lauf("sage [Hallo] für (2) Sekunden").figures.first().says), (61, none))
  gleich("Mitten im Sagen", lauf("sage [Hallo] für (2) Sekunden", still: 1).figures.first().says, "Hallo")
  gleich("Ein Bild je Durchlauf", lauf("wiederhole (30) mal\n  ändere x um (1)\nende").frames, 31)
  gleich("Nach einer Sekunde fortlaufend", ort(lauf("wiederhole fortlaufend\n  ändere x um (2)\nende", still: 1)), (60, 0, 90))
  gleich("Ohne sichtbare Änderung läuft die Schleife im selben Bild", lauf("wiederhole (100) mal\n  ändere [n v] um (1)\nende").frames, 1)
  gleich("Gleiten", ort(lauf("gleite in (1) Sek. zu x: (90) y: (30)", still: 0.5)), (42, 14, 90))
  gleich("Gleiten kommt an", ort(lauf("gleite in (1) Sek. zu x: (90) y: (30)")), (90, 30, 90))
  gleich("Stoppuhr", var("setze Stoppuhr zurück\nwarte (0.5) Sekunden\nsetze [t v] auf (Stoppuhr)"), (t: "0.5"))
  gleich("Einzelne Blöcke", lauf(quadrat, still: (blocks: 5)).trail, (((0, 0), (100, 0)),))
  gleich("Eine Endlosschleife ohne Bewegung kommt zurück", lauf("wiederhole fortlaufend\nende", still: 1).running, true)

  // ── Steuerung ──
  gleich("Bis", var("setze [n v] auf (1)\nwiederhole bis <(n) > (100)>\n  setze [n v] auf ((n) * (2))\nende"), (n: "128"))
  gleich("Falls und sonst", var("setze [n v] auf (7)\nfalls <((n) mod (2)) = (0)> , dann\n  setze [a v] auf [gerade]\nsonst\n  setze [a v] auf [ungerade]\nende"), (n: "7", a: "ungerade"))
  gleich("Verschachtelt", var("wiederhole (3) mal\n  wiederhole (4) mal\n    ändere [n v] um (1)\n  ende\nende"), (n: "12"))
  gleich("Wiederhole null mal", var("setze [n v] auf (5)\nwiederhole (0) mal\n  setze [n v] auf (9)\nende"), (n: "5"))
  gleich("Stoppe dieses Skript", var("setze [n v] auf (1)\nstoppe [dieses Skript v]\nsetze [n v] auf (2)"), (n: "1"))
  gleich("Warte bis", var("Wenn die grüne Flagge angeklickt\nwarte bis <(n) = (3)>\nsetze [m v] auf (Stoppuhr)\n\nWenn die grüne Flagge angeklickt\nwarte (1) Sekunden\nsetze [n v] auf (3)"), (n: "3", m: "1"))

  // ── Mehrere Skripte, Nachrichten ──
  gleich("Zwei Skripte zugleich", ort(lauf("Wenn die grüne Flagge angeklickt\nwiederhole (10) mal\n  ändere x um (1)\nende\n\nWenn die grüne Flagge angeklickt\nwiederhole (10) mal\n  ändere y um (2)\nende")), (10, 20, 90))
  gleich("Zugleich heißt im selben Bild", lauf("Wenn die grüne Flagge angeklickt\nwiederhole (10) mal\n  ändere x um (1)\nende\n\nWenn die grüne Flagge angeklickt\nwiederhole (10) mal\n  ändere y um (2)\nende").frames, 11)
  gleich("Senden und warten", var("Wenn die grüne Flagge angeklickt\nsende [los v] an alle und warte\nsetze [b v] auf (a)\n\nWenn ich [los v] empfange\nwarte (0.5) Sekunden\nsetze [a v] auf (1)"), (b: "1", a: "1"))
  gleich("Senden ohne warten", var("Wenn die grüne Flagge angeklickt\nsende [los v] an alle\nsetze [b v] auf (a)\n\nWenn ich [los v] empfange\nsetze [a v] auf (1)"), (b: "0", a: "1"))
  gleich("Lose Blöcke laufen nicht mit", var("Wenn Taste [Leertaste v] gedrückt wird\nsetze [n v] auf (1)"), (n: "0"))
  gleich("Andere Figur", lauf("warte (1) Sekunden", actors: (actor("B", code: "gehe (20) er Schritt"),)).figures.at(1).x, 20)

  // ── Eigene Blöcke ──
  let vieleck = "Wenn die grüne Flagge angeklickt\nVieleck (3) mit Seite (60)\nVieleck (6) mit Seite (30)\n\nDefiniere Vieleck (n) mit Seite (s)\nschalte Stift ein\nwiederhole (n) mal\n  gehe (s) er Schritt\n  drehe dich nach links um ((360) / (n)) Grad\nende\nschalte Stift aus"
  let v = lauf(vieleck)
  gleich("Eigener Block mit Eingaben", (ort(v), v.trail.map(t => t.len())), ((0, 0, 90), (10,))) // beide beginnen am selben Punkt: ein Zug
  gleich("Englisch mit call", scratch-result("when green flag clicked\nJump (7)\n\ndefine Jump (h)\nchange y by (h)").figures.first().y, 7)
  gleich("Rekursion", var("Wenn die grüne Flagge angeklickt\nFak (5)\n\nDefiniere Fak (k)\nfalls <(k) < (2)> , dann\n  setze [f v] auf (1)\nsonst\n  Fak ((k) - (1))\n  setze [f v] auf ((f) * (k))\nende"), (f: "120"))
  gleich("Endlose Rekursion wird abgebrochen", scratch-result("Wenn die grüne Flagge angeklickt\nTief (1)\n\nDefiniere Tief (k)\nTief ((k) + (1))", language: "de", still: 100).running, false)

  // ── Klone ──
  let F = "Wenn die grüne Flagge angeklickt\n"
  let K = "\n\nWenn ich als Klon entstehe\n"
  let drei = F + "wiederhole (3) mal\n  ändere [nr v] um (1)\n  erzeuge Klon von [mir selbst v]\n  ändere x um (10)\nende"
  gleich("Klone erben Ort und Zustand", lauf(drei + K + "ändere y um (5)").clones.map(c => (c.x, c.y)), ((0, 5), (10, 5), (20, 5)))
  gleich("Das Original bleibt", lauf(drei + K + "verstecke dich").figures.map(f => (f.x, f.visible)), ((30, true),))
  gleich("Klon löscht sich", lauf(F + "erzeuge Klon von [mir selbst v]\nwarte (0.1) Sekunden\nerzeuge Klon von [mir selbst v]" + K + "warte (0.2) Sekunden\nlösche diesen Klon", still: 0.25).clones.len(), 1)
  gleich("Das Original lässt sich so nicht löschen", ort(lauf("lösche diesen Klon\nändere x um (1)")), (1, 0, 90))
  gleich("Höchstens 300 Klone wie in Scratch", lauf(F + "wiederhole (400) mal\n  erzeuge Klon von [mir selbst v]\nende").clones.len(), 300)
  gleich("Klon einer anderen Figur", lauf("erzeuge Klon von [B v]", actors: (actor("B", x: 40, code: "Wenn ich als Klon entstehe\nändere x um (1)"),)).clones.map(c => (c.of, c.x)), (("B", 41),))
  let nummer = drei + K + "setze x auf ((nr) * (10))\nwarte (0.5) Sekunden\nändere x um ((nr) * (10))"
  gleich("Eine Variable gilt für alle", lauf(nummer).clones.map(c => c.x), (40, 50, 60))
  gleich("Mit `local` hat jeder Klon seine eigene", lauf(nummer, local: ("nr",)).clones.map(c => c.x), (20, 40, 60))
  gleich("Klone lassen sich berühren", var(F + "erzeuge Klon von [B v]\nwarte (0.2) Sekunden\nfalls <wird [B v] berührt?> , dann\n  setze [t v] auf (1)\nende", actors: (actor("B", x: 200, code: "Wenn ich als Klon entstehe\nsetze x auf (0)"),)), (t: "1"))
  gleich("Klone empfangen Nachrichten", var(drei + "\nsende [los v] an alle und warte\n\nWenn ich [los v] empfange\nändere [n v] um (1)").n, "4")
  gleich("Stoppe alles nimmt die Klone weg", lauf(drei + "\nwarte (0.1) Sekunden\nstoppe [alles v]").clones.len(), 0)
  gleich("Derselbe Startwert, dieselben Klone", ..range(2).map(_ => lauf(drei + K + "gehe zu x: (Zufallszahl von (-99) bis (99)) y: (0)", seed: 5).clones.map(c => c.x)))

  // ── Listen ──
  let L = lauf("lösche alles aus [L v]\nfüge [a] zu [L v] hinzu\nfüge [b] zu [L v] hinzu\nfüge [c] bei (1) in [L v] ein\nersetze Element (2) von [L v] durch [X]\nsetze [e v] auf (Element (3) von [L v])\nsetze [n v] auf (Nummer von [x] in [L v])\nsetze [l v] auf (Länge von [L v])\nsetze [g v] auf (L)\nfalls <[L v] enthält [B] ?> , dann\n  setze [h v] auf (1)\nende\nsetze [weg v] auf (Element (9) von [L v])")
  gleich("Liste ändern", L.lists, (L: ("c", "X", "b")))
  gleich("Liste lesen", L.variables, (e: "b", n: "2", l: "3", g: "cXb", h: "1", weg: ""))
  gleich("Startwert einer Liste", lauf("lösche (2) aus [L v]", variables: (L: (1, 2, 3))).lists, (L: ("1", "3")))
  gleich("Letztes Element", lauf("lösche [letztes v] aus [L v]", variables: (L: (1, 2, 3))).lists, (L: ("1", "2")))
  gleich("Maximum", var("setze [i v] auf (1)\nwiederhole (Länge von [L v]) mal\n  falls <(Element (i) von [L v]) > (max)> , dann\n    setze [max v] auf (Element (i) von [L v])\n  ende\n  ändere [i v] um (1)\nende", variables: (L: (3, 12, 9))).max, "12")

  // ── Bühnenbild ──
  let bild(n) = costume("<svg xmlns='http://www.w3.org/2000/svg' width='4' height='3'></svg>", name: n)
  let bilder = (bild("Tag"), bild("Nacht"))
  gleich("Nächstes Bühnenbild", lauf("wechsle zum nächsten Bühnenbild", backdrops: bilder).backdrop, 2)
  gleich("Wenn das Bühnenbild wechselt", var(F + "wechsle zu Bühnenbild [Nacht v]\n\nWenn das Bühnenbild zu [Nacht v] wechselt\nsetze [n v] auf (1)", backdrops: bilder), (n: "1"))

  gleich("Gezählte Blöcke", lauf("gehe (1) er Schritt\ngehe (1) er Schritt").blocks, 2)

  // ── Operatoren ──
  let op(t, ..a) = var("setze [a v] auf " + t, ..a).a
  gleich("Rechnen", op("(((2) + (3)) * ((7) - (4)))"), "15")
  gleich("Teilen", op("((1) / (4))"), "0.25")
  gleich("Durch null", op("((1) / (0))"), "Infinity")
  gleich("Mod bei negativen Zahlen", op("((-7) mod (3))"), "2")
  gleich("Runden", (op("((2.5) gerundet)"), op("((-2.5) gerundet)")), ("3", "-2"))
  gleich("Wurzel und Sinus", (op("([Wurzel v] von (9))"), op("([sin v] von (30))"), op("([cos v] von (90))")), ("3", "0.5", "0"))
  gleich("Texte", (op("(verbinde [Hallo ] und [Welt])"), op("(Zeichen (2) von [Welt])"), op("(Länge von [Größe])")), ("Hallo Welt", "e", "5"))
  gleich("Vergleiche ohne Groß und Klein", op("<[ABC] = [abc]>"), "true")
  gleich("Zahlen als Zahlen", op("<[10] > [9]>"), "true")
  gleich("Und, oder, nicht", (op("<<(1) = (1)> und <(1) = (2)>>"), op("<<(1) = (1)> oder <(1) = (2)>>"), op("<nicht <(1) = (2)>>")), ("false", "true", "true"))
  gleich("Leere Bedingung ist falsch", op("<nicht <>>"), "true")
  let wuerfel(s) = var("wiederhole (20) mal\n  setze [w v] auf (Zufallszahl von (1) bis (6))\n  falls <<(w) < (1)> oder <(w) > (6)>> , dann\n    setze [schlecht v] auf (1)\n  ende\n  setze [s v] auf ((s) + (w))\nende", seed: s)
  gleich("Zufall bleibt im Bereich", wuerfel(3).schlecht, "0")
  gleich("Gleicher Startwert, gleicher Lauf", wuerfel(3), wuerfel(3))
  assert(wuerfel(3).s != wuerfel(4).s or wuerfel(4).s != wuerfel(5).s, message: "Startwert wirkt nicht")

  // ── Aussehen, Fragen, Startwerte ──
  gleich("Kostüm wechseln", lauf("wechsle zum nächsten Kostüm", figure: ("beetle", "beetle2")).figures.first().costume, 2)
  gleich("Größe und verstecken", (lauf("setze Größe auf (50) %\nändere Größe um (10)\nverstecke dich").figures.first()).pairs().filter(p => p.first() in ("size", "visible")), (("size", 60), ("visible", false)))
  gleich("Fragen", var("frage [Name?] und warte\nsetze [n v] auf (Antwort)", answers: ("Ada",)), (n: "Ada"))
  gleich("Offene Frage: das Bild davor", lauf("frage [Name?] und warte\nsage [weiter]").running, true)
  gleich("Startwert einer Variable", var("ändere [n v] um (1)", variables: (n: 41)), (n: "42"))
}

#set page(width: 9cm, height: auto, margin: 6mm)
#context [Alle #zahl.final().first() Prüfungen bestanden.]
