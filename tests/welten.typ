// Prueft Roboter, Schildkroete, micro:bit und Open Roberta vom Text bis zum
// Ergebnis, wie tests/maschine.typ fuer Scratch.
#import "../src/lib.typ": *

#let zahl = counter("ok")
#let gleich(was, ist, soll) = {
  assert(ist == soll, message: was + ": ist " + repr(ist) + ", soll " + repr(soll))
  zahl.step()
}
#let bild(r) = r.leds.map(z => z.map(l => if l > 0 { "#" } else { "." }).join()).join("|")
#let HERZ = ".#.#.|#####|#####|.###.|..#.."

// ── Roboter ──
#let robo(code, feld, ..a) = robot-result(code, field: feld, ..a)
#let ort(code, feld, ..a) = { let r = robo(code, feld, ..a); (r.x, r.y, r.direction) }
#let ende(code, feld, ..a) = robo(code, feld, ..a).message
#context {
  gleich("gehe folgt dem Blick", ("^", ">", "v", "<").map(z => ort("gehe", "...\n." + z + ".\n...")), ((1, 0, "north"), (2, 1, "east"), (1, 2, "south"), (0, 1, "west")))
  gleich("Himmelsrichtungen drehen mit", ("rechts", "links", "oben", "unten").map(z => ort("gehe nach " + z, "...\n.^.\n...")), ((2, 1, "east"), (0, 1, "west"), (1, 0, "north"), (1, 2, "south")))
  gleich("Drehen", ort("drehe nach rechts\ndrehe nach rechts\ndrehe nach links", ">"), (0, 0, "south"))
  gleich("Ziel", { let r = robo("gehe\ngehe", ">.Z"); (r.solved, r.message, r.blocks) }, (true, "Geschafft!", 2))
  gleich("Ziel verfehlt", { let r = robo("gehe", ">.Z"); (r.solved, r.message) }, (false, "Das Ziel ist noch nicht erreicht."))
  gleich("Wand hält alles an", { let r = robo("gehe\ngehe\ngehe\ndrehe nach links", ">.#"); (r.x, r.direction, r.message, r.running) }, (1, "east", "Halt: Da steht ein Hindernis.", false))
  gleich("Rand", ende("gehe", ">"), "Halt: Hier endet das Gitter.")
  gleich("Aufheben und ablegen", { let r = robo("gehe\nhebe Murmel auf\ngehe\nlege Murmel ab", ">oB"); (r.carries, r.message) }, (0, "Geschafft!"))
  gleich("Nichts da", ende("hebe Murmel auf", ">o"), "Halt: Hier liegt nichts zum Aufheben.")
  gleich("Nichts dabei", ende("lege Murmel ab", ">o"), "Halt: Der Roboter hat nichts zum Ablegen.")
  gleich("Eins und zwei", (ende("gehe", ">o"), ende("gehe", ">oo")), ("Ein Objekt liegt noch da.", "2 Objekte liegen noch da."))
  gleich("Kiste schieben", { let r = robo("schiebe Kiste", ">Kx"); (r.x, r.message) }, (1, "Geschafft!"))
  gleich("Kiste klemmt", ende("schiebe Kiste", ">K#"), "Halt: Die Kiste lässt sich nicht schieben.")
  gleich("Keine Kiste", ende("schiebe Kiste", ">.x"), "Halt: Vor dem Roboter steht keine Kiste.")
  gleich("Bis zum Ziel", ort("wiederhole [bis v] <auf Ziel>\ngehe\nende", ">...Z"), (4, 0, "east"))
  gleich("Solange nicht vor Hindernis", ort("wiederhole [solange v] <nicht <vor Hindernis>>\ngehe\nende", ">...#"), (3, 0, "east"))
  gleich("falls und sonst", ort("wiederhole (4) mal:\nfalls <vor Hindernis>\ndrehe nach rechts\nsonst\ngehe\nende\nende", ">.#\n...\n..."), (1, 2, "south"))
  gleich("Eigene Befehle", robo("hüpfe weiter\nfalls <auf Muschel>\npflücke Muschel\nende", ">o", commands: ("hüpfe weiter": "forward", "auf Muschel": "on-object", "pflücke Muschel": "pick")).message, "Geschafft!")
  gleich("Endlos: am Ende des Feldes ist Schluss", robo("wiederhole [solange v] <wahr>\ngehe\nende", ">...").x, 3)

  // ── Schildkroete ──
  let k(code, ..a) = { let r = turtle-result(code, ..a); (calc.round(r.x), calc.round(r.y), calc.round(r.direction)) }
  gleich("Beginnt nach oben", k("gehe (50) Schritte"), (0, 50, 0))
  gleich("Drehen", k("drehe um (90)° nach rechts ↻\ngehe (30) Schritte\ndrehe um (90)° nach links ↺"), (30, 0, 0))
  gleich("Schrittlänge", k("gehe (5) Schritte", step: 20), (0, 100, 0))
  gleich("Quadrat schließt sich", k("wiederhole (4) mal:\ngehe (100) Schritte\ndrehe um (90)° nach rechts ↻\nende"), (0, 0, 0))
  gleich("Der Stift ist von Anfang an unten", turtle-result("gehe (50) Schritte").trail.len() > 0, true)
  gleich("Stift hoch", turtle-result("hebe Stift ab\ngehe (50) Schritte").trail.len(), 0)
  gleich("Farbe", turtle-result("setze Farbe [#ff0000]\ngehe (50) Schritte").colors, ("#ff0000",))
  gleich("Unterprogramm", k("wiederhole (3) mal:\nstufe ::funktionen\nende\n\num [stufe v]\ngehe (10) Schritte\nende"), (0, 30, 0))
  gleich("Variablen", turtle-result("setze [a v] auf (2)\nerhöhe [a v] um (3)").variables, (a: "5"))

  // ── micro:bit ──
  let mb(code, ..a) = microbit-result(code, language: "de", ..a)
  gleich("Herz", bild(mb("zeige Symbol [Herz v]")), HERZ)
  gleich("Knopf", mb("wenn Knopf [A v] geklickt\nändere [n v] um (1)\nende", press: ((1, "A"),)).variables, (n: "1"))
  gleich("Logo", mb("wenn Logo [gedrückt v]\nändere [n v] um (1)\nende", press: ((1, "logo"), (2, "Logo"))).variables, (n: "2"))
  gleich("Kompass", mb("setze [w v] auf (Kompassausrichtung (°))", sensors: (compass: 123)).variables, (w: "123"))
  gleich("Abgefragter Knopf bleibt kurz unten", mb("dauerhaft\nwenn <Knopf [A v] ist geklickt> dann\nsetze [n v] auf (1)\nende\nende", press: ((1, "A"),), still: 2).variables, (n: "1"))

  // ── Open Roberta ──
  let np(code, ..a) = roberta-result("Start\n" + code, ..a)
  let var(code, ..a) = np(code, ..a).variables
  gleich("Herz bleibt stehen", { let r = np("Zeige Bild Herz"); (bild(r), r.running) }, (HERZ, false))
  gleich("Bild löschen", bild(np("Zeige Bild Herz\nLösche Bildschirm")), ".....|.....|.....|.....|.....")
  gleich("Eigenes Bild", bild(np("Zeige Bild (.#.#./#####/#####/.###./..#..)")), HERZ)
  gleich("Zeichen steht, Text läuft hinaus", (bild(np("Zeige Zeichen 7")), bild(np("Zeige Text 7"))), ("#####|...#.|..#..|.#...|#....", ".....|.....|.....|.....|....."))
  gleich("Variable unter Start", var(" Variable P : Zahl ← 4\nerhöhe P um 3"), (P: "7"))
  gleich("Zählen hört vor der Grenze auf", var(" Variable n : Zahl ← 0\nZähle i von 0 solange Zähler < 10 mit Schrittweite 3\n  erhöhe n um 1\nEnde").n, "4")
  gleich("Wiederholen", var(" Variable n : Zahl ← 0\nWiederhole 5 mal\n  erhöhe n um 2\nEnde"), (n: "10"))
  gleich("Warten in ms", calc.round(np("Warte ms 1500").seconds, digits: 1), 1.5)
  gleich("Taste gedrückt", (((0.5, "A"),), ()).map(p => bild(np("Wiederhole unendlich oft\n  wenn Taste A gedrückt?\n    Zeige Bild Herz\n  Ende\nEnde", press: p, still: 1)) == HERZ), (true, false))
gleich("Lage", bild(np("Warte bis gib geschüttelt Lage\nZeige Bild Herz", press: ((0.5, "shake"),), still: 1)), HERZ)
  let wert(t, ..a) = var(" Variable a : Zahl ← 0\nSetze a auf " + t, ..a).at("a", default: none)
  gleich("Fühler", (("Temperatursensor", "gib Wert ° Temperatursensor"), ("Kompass", "gib Winkel ° Kompasssensor"), ("Mikrofon", "gib Wert % Mikrofon"), ("x", "gib Wert milli-g Beschleunigungssensor x")).map(((_, t)) => wert(t, sensors: (temperature: 30, compass: 90, sound: 20, x: 300))), ("30", "90", "20", "300"))
  gleich("Stärke der Beschleunigung", wert("gib Wert milli-g Beschleunigungssensor Stärke", sensors: (x: 300, y: 400, z: 0)), "500")
  gleich("Zeitgeber", (var(" Variable a : Zahl ← 0\nWarte ms 500\nSetze a auf gib Wert ms Zeitgeber 1"), var(" Variable a : Zahl ← 0\nWarte ms 500\nSetze Zeitgeber 1 zurück\nSetze a auf gib Wert ms Zeitgeber 1")).map(v => float(v.a)).map(z => (z > 450, z < 600)), ((true, true), (false, true)))
  gleich("Pin", bild(np("Warte bis Pin 1 gedrückt?\nZeige Bild Herz", press: ((0.5, "P1"),), still: 1)), HERZ)
  gleich("Rechnen", ("2 + 3", "2 × 3", "7 ÷ 2", "2 ^ 5").map(wert), ("5", "6", "3.5", "32"))
  gleich("Zufall", { let z = float(wert("ganzzahliger Zufallswert zwischen 3 bis 4", seed: 7)); z in (3.0, 4.0) }, true)
  gleich("Bis und solange", ("bis n = 5", "solange n < 5").map(b => var(" Variable n : Zahl ← 0\nWiederhole " + b + "\n  erhöhe n um 1\nEnde").n), ("5", "5"))
  gleich("Vergleiche", ("1 < 2", "2 ≤ 2", "3 ≠ 3", "nicht 1 = 2").map(b => var(" Variable n : Zahl ← 0\nwenn " + b + "\n  Setze n auf 1\nsonst\n  Setze n auf 2\nEnde").n), ("1", "1", "2", "1"))
  gleich("Animation zeigt ihre Bilder je 200 ms", (0.1, 0.3).map(t => bild(np("Zeige Animation Liste : Bild <- Herz Lächeln", still: t))), (HERZ, ".....|.#.#.|.....|#...#|.###."))
  gleich("Kommentar tut nichts", var(" Variable n : Zahl ← 0\nKommentar [Achtung]\nerhöhe n um 1"), (n: "1"))
  // Diese Blöcke und Projektdateien liest erst ein Blockst nach 0.4.5.
  import "@preview/blockst:0.4.1" as bl
  if "nepo-project" in dictionary(bl) {
    let v(code, ..a) = np(code, ..a).variables
    let op(t) = v(" Variable a : Zahl ← 0\nSchreibe a " + t).a
    gleich("Rechenblöcke", (op("(Rest von 10 ÷ 3)"), op("(Quadratwurzel 9)"), op("(Quadrat 5)"), op("(Absolutwert (-4))"), op("(sin 90)"), op("(aufrunden 2.1)"), op("(abrunden 2.9)"), op("(runden 2.5)")),
      ("1", "3", "25", "4", "1", "3", "2", "3"))
    gleich("Eigenschaften", (op("(4 ist gerade)"), op("(4 ist ungerade)"), op("(9 ist teilbar durch 3)")), ("true", "false", "true"))
    gleich("Text aus", op("(Erstelle Text aus \"a\" 5 \"b\")"), "a5b")
    gleich("Abbrechen", v(" Variable n : Zahl ← 0\nWiederhole 5 mal\n  Erhöhe n um 1\n  wenn n = 3\n    Die Schleife abbrechen"), (n: "3"))
    gleich("Für Wert aus Liste", v(" Variable s : Zahl ← 0\n Variable l : Liste Zahl ← (Liste : Zahl ← 2 3 4)\nFür Wert Zahl i aus der Liste l\n  Erhöhe s um i"), (i: "4", s: "9"))
    gleich("LED einzeln", bild(np("Setze LED x 1 y 0 Helligkeit 9")), ".#...|.....|.....|.....|.....")
    gleich("Note A#4", np("Spiele ganze Note A#4", still: 0.5).tone, 466)
    // Funktionen
    let f(ab, funktionen, ..a) = np("  Variable a : Zahl ← 0\n" + ab + "\n" + funktionen, ..a)
    let doppelt = "Funktion doppelt\n  Variable x : Zahl\ngib zurück x + x\n"
    gleich("Funktion mit Ergebnis", f("  Setze a auf doppelt(doppelt(3)) + doppelt(1)", doppelt).variables, (a: "14"))
    gleich("Funktion ohne Ergebnis, vor dem Start", roberta-result("Funktion mehr\n  Variable um : Zahl\n  Erhöhe a um um\nStart\n  Variable a : Zahl ← 1\n  Wiederhole 3 mal\n    mehr(2)").variables, (a: "7"))
    gleich("Parameter lässt sich ändern, die Variable gleichen Namens bleibt", f("  Setze a auf 5\n  Erhöhe a um neu(1)", "Funktion neu\n  Variable a : Zahl\n  Erhöhe a um 10\ngib zurück a").variables, (a: "16"))
    let fak = "Funktion fak\n  Variable n : Zahl\n  wenn n < 2 gib zurück 1\ngib zurück n × fak(n - 1)\n"
    let fib = "Funktion fib\n  Variable n : Zahl\n  wenn n < 2 gib zurück n\ngib zurück fib(n - 1) + fib(n - 2)\n"
    gleich("Ruft sich selbst auf", (f("  Setze a auf fak(5)", fak).variables.a, f("  Setze a auf fib(9)", fib).variables.a), ("120", "34"))
    gleich("Schleife in einer Funktion, die sich selbst aufruft", f("  Setze a auf baum(3, 0)", "Funktion baum\n  Variable n : Zahl\n  Variable s : Zahl\n  Setze s auf 1\n  Zähle i von 0 solange Zähler < n mit Schrittweite 1\n    Erhöhe s um baum(i, 0)\ngib zurück s").variables.a, "8")
    gleich("Bis eine Funktion wahr wird", f("  Wiederhole bis gross(a)\n    Erhöhe a um 1", "Funktion gross\n  Variable n : Zahl\ngib zurück logischer Wert n > 6").variables, (a: "7"))
    gleich("Warten, bis eine Funktion wahr wird", { let r = f("  Warte bis unten()\n  Setze a auf 1", "Funktion unten\ngib zurück Taste A gedrückt?", press: ((0.5, "A"),), still: 1); r.variables }, (a: "1"))
    gleich("Der zweite Teil von und und oder läuft nur, wenn es auf ihn ankommt", ("falsch und zaehle()", "wahr oder zaehle()", "wahr und zaehle()").map(b => f("  wenn " + b + "\n    Erhöhe a um 10", "Funktion zaehle\n  Erhöhe a um 1\ngib zurück wahr").variables.a), ("0", "10", "11"))
    gleich("Sonst wenn mit Funktion", f("  wenn doppelt(1) = 3\n    Setze a auf 1\n  sonst wenn doppelt(2) = 4\n    Setze a auf 2\n  sonst\n    Setze a auf 3", doppelt).variables, (a: "2"))
    gleich("Vorzeitig hinaus, auch aus einer Schleife", f("  bis(3)\n  Erhöhe a um 100", "Funktion bis\n  Variable n : Zahl\n  Wiederhole unendlich oft\n    Erhöhe a um 1\n    wenn a = n gib zurück").variables, (a: "103"))
    gleich("Entweder oder", ("wahr", "falsch").map(b => op("(teste " + b + " wenn wahr 1 wenn falsch 2)")), ("1", "2"))
    gleich("Eine Liste geht als sie selbst hinein", roberta-result("Start\n  Variable l : Liste Zahl ← (Liste : Zahl ← 1 2 3)\n  Variable a : Zahl ← 0\n  kuerze(l)\n  Setze a auf (Länge von l) + laenge(l)\nFunktion kuerze\n  Variable q : Liste Zahl\n  von der Liste q entferne erstes\nFunktion laenge\n  Variable q : Liste Zahl\ngib zurück Länge von q").variables.a, "4")
    let p = bl.nepo-project(read("roberta.xml").replace("mbedActions_motor_on", "mbedActions_display_clear"))
    gleich("Projektdatei", (p.unknown, bild(roberta-result(p.scripts.first(), press: ((0.5, "B"),), still: 0.6))), ((), ".....|.#.#.|.###.|..#..|....."))
  }
  gleich("Englisch", { let r = roberta-result("Start\nshow image heart", language: "en"); bild(r) }, HERZ)
  gleich("Licht in Prozent", (10, 80).map(l => np("wenn gib Wert % Lichtsensor < 30\n  Schalte RGB LED an Farbe (#ffcc00)\nEnde", sensors: (light: l)).rgb.first()), ("#ffcc00", "#000000"))
  gleich("Viertelnote dauert eine halbe Sekunde", { let r = np("Spiele Viertelnote C4\nSpiele Viertelnote C4"); calc.round(r.seconds, digits: 1) }, 1.0)
}

#set page(width: 9cm, height: auto, margin: 6mm)
#context [Alle #zahl.final().first() Prüfungen bestanden.]
