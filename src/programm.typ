// Vom Text zum Programm: Blockst liest, die Maschine prueft, und was nicht
// laeuft, wird hier zu einer Meldung, mit der man etwas anfangen kann.

#import "@preview/blockst:0.4.1": blockly-parse, makecode-parse, nepo-parse, scratch-parse
#import "figuren.typ": actor, hintergruende-lesen
#import "projekt.typ": bilder, projekt

#let maschine = plugin("../assets/maschine.wasm")
#let base64(b) = str(maschine.als_base64(b))

#let quelltext(code) = {
  let t = if type(code) == content and code.func() == raw { code.text } else { code }
  assert(type(t) == str, message:
    "blockstage: the program is block text, as a string or a raw block, not " + str(type(t)) + ".")
  t
}

/// Hoehe eines Kostuems in Schritten. Braucht einen Kontext.
#let mass(k) = {
  let m = measure(image(k.daten, format: k.art, width: k.breite * 1pt))
  (b: k.breite, h: m.height / 1pt)
}

/// Fragt das Programm nach Farben oder Beruehrungen, reisen die Bildpunkte mit.
#let mit-punkten(last, figuren, grund) = {
  let r = json(maschine.pruefen(bytes(json.encode(last))))
  let maske(k) = base64(bilder.maske(k.daten, bytes(if r.farbe { "farbe" } else { "" })))
  last.figuren = last.figuren.zip(figuren).map(((l, f)) => l + (kostueme: l.kostueme.zip(f.kostueme).map(((l, k)) => {
    l + if r.farbe or k.at("genau", default: false) or r.beruehrt and not k.rund { (maske: maske(k)) }
  })))
  last + if r.farbe { (farbig: true, gruende: grund.map(maske)) }
}

/// Die Eingabe der Maschine. Braucht einen Kontext, der Bilder wegen.
/// `mehr`: was nur ein Scratch-Projekt mitbringt.
#let nutzlast(figuren, language, variables, monitors, backdrops: (), local: (), mehr: (:)) = mit-punkten((
  art: "scratch",
  hintergruende: backdrops.map(b => b.name),
  eigen: if type(local) == str { (local,) } else { local },
  figuren: figuren.map(f => (
    name: f.name, x: f.x, y: f.y, richtung: f.richtung, groesse: f.groesse, sichtbar: f.sichtbar, dreh: f.dreh,
    baum: if f.code == none { () } else { scratch-parse(quelltext(f.code), language: language) },
    kostueme: f.kostueme.map(k => (name: k.name, rund: k.rund) + mass(k) + for n in ("mx", "my", "genau") { if n in k { ((n): k.at(n)) } }),
  ) + if "rest" in f {
    (rest: scratch-parse(f.rest, language: language), buehne: f.buehne, kostuem: f.kostuem, ebene: f.ebene, werte: f.werte)
  }),
  variablen: variables,
  anzeige: if monitors == auto { none } else if monitors == none { () } else { monitors },
) + mehr, figuren, backdrops)

/// Dasselbe fuer ein Projekt, wie `projekt` es liest.
#let projekt-nutzlast(p, language, variables, monitors) = nutzlast(p.figuren, language, p.variablen + variables,
  if monitors == auto { p.anzeige } else { monitors }, backdrops: p.hintergruende, local: p.eigen,
  mehr: (hintergrund: p.hintergrund, anzeigevon: p.von, orte: p.orte))

/// Was die Fuehler anzeigen, wenn niemand sie verstellt, und ihr Bereich.
#let FUEHLER = (temperature: (21, -5, 50), light: (128, 0, 255), sound: (0, 0, 255), x: (0, -1023, 1023), y: (0, -1023, 1023), z: (-1023, -1023, 1023), compass: (0, 0, 359))
/// Open Roberta misst Licht und Lautstaerke in Prozent.
#let fuehler-von(art) = FUEHLER + if art == "nepo" { (light: (50, 0, 100), sound: (0, 0, 100)) }

/// Dasselbe fuer ein Geraet: ein Programm, keine Figuren. `art` ist "calliope"
/// oder "microbit" (MakeCode) oder "nepo" (Open Roberta auf dem Calliope).
#let geraet-nutzlast(code, language, variables, monitors, sensors, art: "calliope") = {
  let FUEHLER = fuehler-von(art)
  for (n, w) in sensors {
    assert(n in FUEHLER and type(w) in (int, float), message:
      "blockstage: `sensors` sets " + FUEHLER.keys().join(", ") + " to a number, not " + repr(n) + ": " + repr(w) + ".")
  }
  (
    art: art, geraet: true, nepo: art == "nepo", microbit: art == "microbit",
    figuren: ((name: "Calliope", sichtbar: false, kostueme: (),
      baum: if art == "nepo" { nepo-parse(quelltext(code), language: language) } else {
        makecode-parse(quelltext(code), language: language, profile: if art == "microbit" { "makecode" } else { "makecode-calliope" }) }),),
    fuehler: FUEHLER.pairs().map(((n, w)) => (n, sensors.at(n, default: w.at(0)))).to-dict(),
    variablen: variables,
    anzeige: if monitors == auto { none } else if monitors == none { () } else { monitors },
  )
}

/// Was `commands` einem Block an Bedeutung geben kann.
#let BEFEHLE = (
  forward: "forward", back: "backwards", left: "left", right: "right", around: "turnAround",
  east: "east", west: "west", north: "north", south: "south", pick: "withdrawObject", drop: "dropObject", push: "pushObject",
  obstacle: "obstacleInFront", obstacle-east: "obstacleEast", obstacle-west: "obstacleWest", obstacle-north: "obstacleNorth",
  obstacle-south: "obstacleSouth", box-ahead: "pushableInFront", on-object: "onObject", on-container: "onContainer",
  on-goal: "onGoal", on-number: "onNumber", on-board: "onWritable", number: "readNumber",
)

/// Dasselbe fuer die Bloecke des Jugendwettbewerbs: mit `feld` ein Roboter,
/// ohne die Schildkroete.
#let jwinf-nutzlast(code, feld, commands, schritt, figuren, variables, monitors) = {
  for (t, b) in commands {
    assert(b in BEFEHLE, message: "blockstage: `commands` gives a block one of the meanings " + BEFEHLE.keys().join(", ")
      + ", not " + repr(b) + " for \"" + t + "\".")
  }
  let feld = if feld != none {
    let t = if type(feld) == array { feld } else { quelltext(feld).split("\n") }
    t.map(z => z.trim()).filter(z => z != "")
  }
  let robo = feld != none
  let q = quelltext(code)
  (
    art: if robo { "robot" } else { "turtle" }, jwinf: true, feld: feld, schritt: schritt,
    befehle: commands.pairs().map(((t, b)) => (t, BEFEHLE.at(b))).to-dict(),
    figuren: if robo { ((name: "Roboter", sichtbar: false, kostueme: (), baum: blockly-parse(q, profile: "jwinf")),) } else {
      figuren.map(f => (name: f.name, x: f.x, y: f.y, richtung: f.richtung, groesse: f.groesse, sichtbar: f.sichtbar, dreh: f.dreh,
        baum: blockly-parse(q, profile: "jwinf-turtle"),
        kostueme: f.kostueme.map(k => (name: k.name, rund: k.rund) + mass(k))))
    },
    variablen: variables,
    anzeige: if monitors == auto { none } else if monitors == none { () } else { monitors },
  )
}

/// Wie eine Aufgabe des Roboters ausgegangen ist; bei Paaren gilt der zweite
/// Satz ab zwei Stueck.
#let ERGEBNIS = (
  gitter: "Halt: Hier endet das Gitter.",
  wand: "Halt: Da steht ein Hindernis.",
  nichts: "Halt: Hier liegt nichts zum Aufheben.",
  leer: "Halt: Der Roboter hat nichts zum Ablegen.",
  keinekiste: "Halt: Vor dem Roboter steht keine Kiste.",
  klemmt: "Halt: Die Kiste lässt sich nicht schieben.",
  keinetafel: "Halt: Hier ist keine Tafel zum Beschreiben.",
  keinezahl: "Halt: Auf diesem Feld steht keine Zahl.",
  ziel: "Das Ziel ist noch nicht erreicht.",
  liegt: ("Ein Objekt liegt noch da.", "{n} Objekte liegen noch da."),
  daneben: ("Ein Objekt fehlt noch im Behälter.", "{n} Objekte fehlen noch im Behälter."),
  tasche: ("Ein Objekt trägt der Roboter noch.", "{n} Objekte trägt der Roboter noch."),
  platz: ("Eine Kiste steht noch nicht richtig.", "{n} Kisten stehen noch nicht richtig."),
  geschafft: "Geschafft!",
)
#let ergebnissatz(w) = if "ergebnis" in w {
  let s = ERGEBNIS.at(w.ergebnis)
  if type(s) == array { s.at(calc.min(w.rest, 2) - 1).replace("{n}", str(w.rest)) } else { s }
}

#let saetze = (
  de: (
    kopf: "Dieses Programm kann die Bühne nicht ausführen.",
    block: (nr, figur) => "Block " + str(nr) + (if figur != none { " von »" + figur + "«" }),
    verdeckt: " in den nicht gezeigten Skripten",
    unbekannt: t => "»" + t + "« ist kein Scratch-Block. Vertippt? Einen eigenen Block vorher mit »Definiere …« anlegen.",
    fehlt: t => "»" + t + "« kennt Scratch, aber diese Bühne kann es nicht (nicht dabei: Klänge, Musik, Video, Ziehen mit der Maus).",
    klang: t => "»" + t + "« kennt Scratch, aber diese Bühne kann es nicht (nicht dabei: Klänge, Musik, Video, Ziehen mit der Maus).",
    variable: t => "»" + t + "« wird gelesen, aber nirgends gesetzt. Entweder ist ein Block vertippt, oder es fehlt »setze [" + t + " v] auf (0)« oder `variables: (\"" + t + "\": 0)`.",
    ende: t => "»" + t + "« schließt nichts. Ist der Anfang der Schleife vertippt?",
    taste: t => "Die Taste »" + t + "« gibt es nicht. Es gehen Leertaste, Pfeil nach oben, unten, links, rechts, Eingabe, beliebige und einzelne Zeichen.",
    figur: t => "Eine Figur »" + t + "« gibt es nicht. Weitere Figuren kommen mit `actors: (actor(\"" + t + "\", …),)` dazu.",
    kostuem: t => "Ein Kostüm »" + t + "« hat die Figur nicht.",
    auswahl: t => "Die Auswahl »" + t + "« kennt die Bühne nicht.",
    auswahl-block: t => "In einem Auswahlfeld kann hier kein Block stecken: »" + t + "«.",
    anzeige: t => "`monitors` nennt die Variable »" + t + "«, aber das Programm hat keine mit diesem Namen.",
    doppelt: t => "»" + t + "« ist zweimal definiert.",
    effekt: t => "Den Effekt »" + t + "« kann die Bühne nicht. Es gehen Farbe, Helligkeit und Durchsichtigkeit.",
    hintergrund: t => (if t == "" { "Die Bühne hat keine Bühnenbilder." } else { "Ein Bühnenbild »" + t + "« gibt es nicht." })
      + " Sie kommen mit `backdrops: (costume(read(\"wald.svg\"), name: \"Wald\"),)` dazu.",
    eigen: t => "`local` nennt die Variable »" + t + "«, aber das Programm hat keine mit diesem Namen.",
    trotzdem: "Mit `unsupported: \"skip\"` werden diese Blöcke übersprungen.",
  ),
  en: (
    kopf: "The stage cannot run this program.",
    block: (nr, figur) => "Block " + str(nr) + (if figur != none { " of \"" + figur + "\"" }),
    verdeckt: " in the scripts not shown",
    unbekannt: t => "\"" + t + "\" is not a Scratch block. A typo? A custom block needs a \"define …\" first.",
    fehlt: t => "\"" + t + "\" is a Scratch block, but this stage cannot run it (not included: sounds, music, video, dragging).",
    klang: t => "\"" + t + "\" is a Scratch block, but this stage cannot run it (not included: sounds, music, video, dragging).",
    variable: t => "\"" + t + "\" is read but never set. Either a block is misspelled, or `set [" + t + " v] to (0)` or `variables: (\"" + t + "\": 0)` is missing.",
    ende: t => "\"" + t + "\" closes nothing. Is the start of the loop misspelled?",
    taste: t => "There is no key \"" + t + "\". Known are space, up, down, left and right arrow, enter, any and single characters.",
    figur: t => "There is no figure \"" + t + "\". Add figures with `actors: (actor(\"" + t + "\", …),)`.",
    kostuem: t => "The figure has no costume \"" + t + "\".",
    auswahl: t => "The stage does not know the choice \"" + t + "\".",
    auswahl-block: t => "A drop-down cannot hold a block here: \"" + t + "\".",
    anzeige: t => "`monitors` names the variable \"" + t + "\", but the program has none of that name.",
    doppelt: t => "\"" + t + "\" is defined twice.",
    effekt: t => "The stage has no effect \"" + t + "\". Known are color, brightness and ghost.",
    hintergrund: t => (if t == "" { "The stage has no backdrops." } else { "There is no backdrop \"" + t + "\"." })
      + " Add them with `backdrops: (costume(read(\"forest.svg\"), name: \"forest\"),)`.",
    eigen: t => "`local` names the variable \"" + t + "\", but the program has none of that name.",
    trotzdem: "With `unsupported: \"skip\"` these blocks are skipped.",
  ),
)
/// Was am Calliope anders heisst.
#let geraetesaetze = (
  de: (
    kopf: "Dieses Programm kann der Calliope hier nicht ausführen.",
    unbekannt: t => "»" + t + "« ist kein MakeCode-Block. Vertippt? Der Wortlaut muss dem Editor entsprechen, etwa »zeige Zahl (0)«.",
    fehlt: t => "»" + t + "« kennt MakeCode, aber dieser Calliope kann es nicht (nicht dabei: Funk, Motoren, Servos, Grove-Sensoren).",
    schleifelos: t => "»" + t + "« gehört in eine Schleife. »dauerhaft« ist keine: Es beginnt von selbst immer wieder.",
    sonstwenn: t => "»" + t + "« kann Blockst nicht setzen. Stattdessen im »ansonsten« ein neues »wenn« beginnen.",
    knopf: t => "Einen Knopf oder Pin »" + t + "« gibt es hier nicht. Es gehen A, B, A+B und P0 bis P3.",
    symbol: t => "Ein Symbol »" + t + "« gibt es nicht. Beispiele: Herz, kleines Herz, Ja, Nein, glücklich, traurig, Haus, Schmetterling.",
    matrix: t => "»zeige LEDs« braucht 25 Zeichen aus # und Punkt, etwa [.#.#.|#####|#####|.###.|..#..], nicht »" + t + "«.",
    geste: t => "Die Bewegung »" + t + "« gibt es hier nicht. Es gehen: geschüttelt, nach links, rechts, vorne und hinten neigen.",
    klang: t => "»" + t + "« kann hier nicht klingen. Es geht »(Melodie [C D E F - - - -] mit Tempo (120) (bpm))« mit den Noten C bis B, C5 und -.",
  ),
  en: (
    kopf: "The Calliope here cannot run this program.",
    unbekannt: t => "\"" + t + "\" is not a MakeCode block. A typo? The wording has to be the editor's, such as \"show number (0)\".",
    fehlt: t => "\"" + t + "\" is a MakeCode block, but this Calliope cannot run it (not included: radio, motors, servos, Grove sensors).",
    schleifelos: t => "\"" + t + "\" belongs into a loop. \"forever\" is none: it starts over by itself.",
    sonstwenn: t => "Blockst cannot typeset \"" + t + "\". Start a new \"if\" inside \"else\" instead.",
    knopf: t => "There is no button or pin \"" + t + "\" here. Known are A, B, A+B and P0 to P3.",
    symbol: t => "There is no icon \"" + t + "\". Examples: heart, small heart, yes, no, happy, sad, house, butterfly.",
    matrix: t => "\"show leds\" takes 25 characters # and ., such as [.#.#.|#####|#####|.###.|..#..], not \"" + t + "\".",
    geste: t => "The gesture \"" + t + "\" is not available. Known are shake, tilt left, tilt right, logo up and logo down.",
    klang: t => "\"" + t + "\" cannot be played. Known is \"(melody [C D E F - - - -] at tempo (120) (bpm))\" with the notes C to B, C5 and -.",
  ),
)
/// Was die anderen Arten davon noch unterscheidet.
#let artsaetze = (
  microbit: (
    de: (
      kopf: "Dieses Programm kann der micro:bit hier nicht ausführen.",
      fehlt: t => "»" + t + "« kennt MakeCode, aber dieser micro:bit kann es nicht (nicht dabei: Funk, Servos).",
      knopf: t => "Einen Knopf oder Pin »" + t + "« gibt es hier nicht. Es gehen A, B, A+B und P0 bis P2.",
      logo: t => "Beim Logo geht hier nur »gedrückt«, nicht »" + t + "«.",
    ),
    en: (
      kopf: "The micro:bit here cannot run this program.",
      fehlt: t => "\"" + t + "\" is a MakeCode block, but this micro:bit cannot run it (not included: radio, servos).",
      knopf: t => "There is no button or pin \"" + t + "\" here. Known are A, B, A+B and P0 to P2.",
      logo: t => "The logo only knows \"pressed\" here, not \"" + t + "\".",
    ),
  ),
  nepo: (
    de: (
      fehlt: t => "»" + t + "« kennt Open Roberta, aber dieser Calliope kann es nicht (noch nicht: Funk, Grove-Sensoren).",
      leer: _ => "Hier fehlt ein Block in einem Steckplatz.",
      listenplatz: t => "In »" + t + "« muss an der Stelle der Liste eine Listenvariable stecken, angelegt unter »Start« mit »Variable Werte : Liste Zahl«.",
      variable: t => "»" + t + "« wird gelesen, aber nirgends angelegt. Entweder ist ein Block vertippt, oder unter »Start« fehlt »Variable " + t + " : Zahl ← 0«.",
      knopf: t => "Eine Taste oder einen Pin »" + t + "« gibt es hier nicht. Es gehen A, B, A+B und 0 bis 3.",
      geste: t => "Die Lage »" + t + "« gibt es hier nicht. Es gehen aufrecht, kopfüber, auf der Vorderseite, auf der Rückseite, geschüttelt und frei fallend.",
      klang: t => "Den Ton »" + t + "« gibt es nicht. Es gehen C4 bis H4.",
      doppelt: t => "»" + t + "« gibt es zweimal, ein Programm hat nur einen Anfang.",
      funktion: t => "»" + t + "« wird aufgerufen, aber »Funktion " + t + "« gibt es nicht.",
      ohnewert: t => "»" + t + "« soll hier etwas liefern, die Funktion endet aber ohne »gib zurück«.",
      funktionslos: t => "»" + t + "« gehört in eine Funktion.",
    ),
    en: (
      fehlt: t => "\"" + t + "\" is an Open Roberta block, but this Calliope cannot run it (not yet: radio, Grove sensors).",
      leer: _ => "A socket is missing its block here.",
      listenplatz: t => "The list in \"" + t + "\" has to be a list variable, declared in the start block.",
      variable: t => "\"" + t + "\" is read but never created. Either a block is misspelled, or the start block misses its declaration.",
      klang: t => "There is no tone \"" + t + "\". Known are C4 to H4.",
      doppelt: t => "There is more than one start block.",
      funktion: t => "\"" + t + "\" is called, but there is no \"function " + t + "\".",
      ohnewert: t => "\"" + t + "\" should give a value here, but the function ends without \"return\".",
      funktionslos: t => "\"" + t + "\" belongs into a function.",
    ),
  ),
  robot: (de: (
    kopf: "Dieses Programm kann der Roboter nicht ausführen.",
    unbekannt: t => "»" + t + "« ist hier kein Befehl. Vertippt? Heißt er in der Aufgabe so, dann sagt `commands: (\"" + t + "\": \"pick\")`, was er tut.",
    fuehler: t => "»" + t + "« ist hier keine Bedingung. Heißt sie in der Aufgabe so, dann sagt `commands: (\"" + t + "\": \"on-object\")`, was sie prüft.",
    fehlt: t => "»" + t + "« kennt der Wettbewerb, aber dieser Roboter kann es nicht (noch nicht: springen, Plattformen, Laser, Listen, Texte, zurückgebende Funktionen).",
    nurkroete: t => "»" + t + "« gehört der Schildkröte. Dafür gibt es `turtle-stage`.",
    variable: t => "»" + t + "« wird gelesen, aber nirgends gesetzt. Entweder ist ein Block vertippt, oder es fehlt »setze [" + t + " v] auf (0)«.",
    solange: t => "»" + t + "« braucht ein Auswahlfeld: »wiederhole [solange v] <…>« oder »wiederhole [bis v] <…>«.",
    sonstwenn: t => "»" + t + "« kann Blockst nicht setzen. Stattdessen unter »sonst« ein neues »falls« beginnen.",
    rgb: t => "»" + t + "« kann Blockst nicht setzen. Es geht »setze Farbe [#ff0000]«.",
    start: t => "»" + t + "« gehört ganz an den Anfang und nur einmal.",
    defort: t => "»" + t + "« gehört nicht in ein anderes Programm. Davor fehlt eine Leerzeile oder ein »ende«.",
    feldmass: t => "`field` ist " + t + " Felder groß. Es gehen 1 bis 30 in jede Richtung.",
    feldzeile: t => "Die Zeile »" + t + "« in `field` ist kürzer oder länger als die anderen.",
    feldzeichen: t => "Das Zeichen »" + t + "« gibt es in `field` nicht. Es gehen . # > < ^ v Z o B K x * T und 0 bis 9.",
    feldrobo: t => "In `field` steht genau ein Roboter, als > < ^ oder v. Hier sind es " + t + ".",
  )),
)
#let artsaetze = artsaetze + (turtle: (de: artsaetze.robot.de + (
  kopf: "Dieses Programm kann die Schildkröte nicht ausführen.",
  unbekannt: t => "»" + t + "« ist kein Befehl der Schildkröte. Vertippt? Der Pfeil gehört zu »drehe um (90)° nach rechts ↻«, der Stift heißt »hebe Stift ab« und »setze Stift auf«.",
  fuehler: t => "»" + t + "« ist hier keine Bedingung. Vertippt?",
  fehlt: t => "»" + t + "« kennt der Wettbewerb, aber diese Schildkröte kann es nicht (noch nicht: Eingabewert, Listen, Texte, zurückgebende Funktionen).",
  nurfeld: t => "»" + t + "« gehört dem Roboter. Dafür gibt es `robot-stage`.",
)))
#let satz(language, geraet: false, art: none) = {
  let k = if language.starts-with("de") { "de" } else { "en" }
  saetze.at(k) + if geraet { geraetesaetze.at(k) } + if art in artsaetze { artsaetze.at(art).at(k, default: (:)) }
}

/// Pruefen und melden. Gibt zurueck, was die Buehne ueber das Programm wissen
/// muss: Tasten, Maus, Fragen, und was uebersprungen wird.
#let pruefen(last, language, unsupported) = {
  assert(unsupported in ("error", "skip", auto), message:
    "blockstage: `unsupported` is \"error\" or \"skip\", not " + repr(unsupported) + ".")
  let r = json(maschine.pruefen(bytes(json.encode(last))))
  let s = satz(language, geraet: last.at("geraet", default: false), art: last.art)
  let zeilen = r.fehler.map(f => {
    let name = if f.figur > 0 { last.figuren.at(f.figur).name }
    // Hohe Nummern gehoeren zu Skripten, die laufen, aber nicht dastehen.
    let wo = if f.zeile > 1048576 { (s.block)(f.zeile - 1048576, last.figuren.at(f.figur).name) + s.verdeckt + ": " } else if f.zeile > 0 { (s.block)(f.zeile, name) + ": " }
    wo + (s.at(f.art))(f.text)
  })
  // `auto` laesst nur weg, was man ohnehin nur hoeren wuerde.
  let ernst = if unsupported == "error" { zeilen } else if unsupported == auto { zeilen.zip(r.fehler).filter(((_, f)) => f.art != "klang").map(((z, _)) => z) } else { () }
  if ernst.len() > 0 {
    panic("blockstage: " + s.kopf + "\n" + ernst.map(z => "  - " + z).join("\n") + "\n  " + s.trotzdem)
  }
  r.uebersprungen = zeilen
  r
}

/// `still` auf das, was die Maschine versteht.
#let bis(still) = {
  if still == auto { none } else if type(still) in (int, float) { (sekunden: still) } else if type(still) == dictionary and still.keys() == ("blocks",) { (bloecke: still.blocks) } else {
    panic("blockstage: `still` is auto, a time in seconds such as 2.5, or (blocks: 12), not " + repr(still) + ".")
  }
}

#let rechne-bild(last, still, seed, answers) = json(maschine.standbild_json(bytes(json.encode(
  last + (bis: bis(still), saat: if seed == auto { 1 } else { seed }, antworten: answers,
    datum: (datetime.today() - datetime(year: 1970, month: 1, day: 1)).days() * 86400000)))))

/// Eingaben fuers Papier: Zeit in Bildern, Art, Name oder Nummer, Wert.
#let druecke(l) = l.map(((zeit, was)) => {
  let b = calc.round(zeit * 30)
  if type(was) == dictionary {
    let ((n, w),) = was.pairs()
    assert(n in FUEHLER, message: "blockstage: `press` knows no sensor " + repr(n) + ".")
    (b, "w", FUEHLER.keys().position(k => k == n), w)
  } else {
    let k = lower(was).replace("+", "")
    if k in ("shake", "left", "right", "front", "back", "up", "down", "facedown", "faceup", "fall") { (b, "g", k, 0) } else {
      assert(k in ("a", "b", "ab", "p0", "p1", "p2", "p3", "logo"), message: "blockstage: `press` knows no button " + repr(was) + ".")
      (b, "t", k, 0)
    }
  }
})

#let hauptfigur(code, figure, x, y, direction, size, visible, name: "Figur") = actor(
  name, code: code, figure: figure, x: x, y: y, direction: direction, size: size, visible: visible)

/// Was das Programm hinterlaesst, in Worten nach aussen.
#let scratch-ergebnis(last, still, seed, answers) = {
  let z = rechne-bild(last, still, seed, answers)
  let figur(f) = (x: f.x, y: f.y, direction: f.richtung, size: f.groesse, visible: f.sichtbar,
    costume: f.kostuem + 1, says: f.at("blase", default: none))
  (
    figures: z.figuren.filter(f => not f.klon).map(f => (name: last.figuren.at(f.von).name) + figur(f)),
    clones: z.figuren.filter(f => f.klon).map(f => (of: last.figuren.at(f.von).name) + figur(f)),
    variables: z.variablen.map(v => (v.name, v.wert)).to-dict(),
    lists: z.at("listen", default: ()).map(l => (l.name, l.werte)).to-dict(),
    backdrop: z.hintergrund + 1,
    seconds: z.bild / 30, frames: z.bild, blocks: z.bloecke, running: z.lebt,
    trail: z.spur.filter(s => s.at(0) == 0).map(s => s.at(4).chunks(2)),
  )
}

/// Run a program at compile time and return where it ended.
///
/// The result has `figures` (a dictionary per figure with `name`, `x`, `y`,
/// `direction`, `size`, `visible`, `says`), `clones` (the same with `of`),
/// `variables`, `lists`, `backdrop`, `seconds`, `frames`, `running` and `trail`, the pen's lines as lists of points. Needs a context.
#let scratch-result(
  code, language: "en", figure: "arrow", x: 0, y: 0, direction: 90, size: 100, visible: true,
  actors: (), variables: (:), local: (), backdrops: (), still: auto, seed: auto, answers: (),
) = {
  let last = nutzlast((hauptfigur(code, figure, x, y, direction, size, visible),) + actors, language, variables, auto,
    backdrops: hintergruende-lesen(backdrops), local: local)
  let _ = pruefen(last, language, "error")
  scratch-ergebnis(last, still, seed, answers)
}

/// The same for a Scratch project: takes the arguments of `sb3-stage` that
/// describe the program. The shown sprite is the first of `figures`; every
/// figure also carries its `name`.
#let sb3-result(
  project, sprite: auto, scripts: auto, language: "en", variables: (:), still: auto, seed: auto, answers: (), unsupported: auto,
) = {
  let last = projekt-nutzlast(projekt(project, sprite, scripts, language, unsupported), language, variables, auto)
  let _ = pruefen(last, language, unsupported)
  scratch-ergebnis(last, still, seed, answers)
}

/// Run a program for the Calliope mini or the micro:bit at compile time:
/// `calliope-result`, `microbit-result` and `roberta-result`.
///
/// `press` is a list of inputs as pairs `(seconds, what)`, with a button
/// (`"A"`, `"B"`, `"A+B"`, `"P0"`), `"shake"` or a sensor value `(light: 20)`.
/// The result has `leds` (five rows of brightnesses), `rgb`, `tone` in hertz,
/// `variables`, `seconds`, `blocks` and `running`. Needs a context.
#let geraet-result(
  art, code, language: "en", variables: (:), sensors: (:), press: (), still: auto, seed: auto,
) = {
  let last = geraet-nutzlast(code, language, variables, auto, sensors, art: art)
  let _ = pruefen(last, language, "error")
  let z = rechne-bild(last + (druecke: druecke(press)), still, seed, ())
  (
    leds: z.geraet.led.chunks(5), rgb: z.geraet.rgb, tone: z.geraet.ton,
    variables: z.variablen.map(v => (v.name, v.wert)).to-dict(),
    lists: z.at("listen", default: ()).map(l => (l.name, l.werte)).to-dict(),
    seconds: z.bild / 30, blocks: z.bloecke, running: z.lebt,
  )
}

#let calliope-result = geraet-result.with("calliope")
#let microbit-result = geraet-result.with("microbit")
#let roberta-result = geraet-result.with("nepo", language: "de")

/// Run a robot program of the Jugendwettbewerb at compile time.
///
/// The result has `x` and `y` (column and row, from 0 at the top left),
/// `direction` (`"east"`, `"south"`, `"west"`, `"north"`), `carries`, `solved`,
/// `message`, `variables`, `blocks` and `running`. Needs a context.
#let robot-result(code, field: none, commands: (:), variables: (:), still: auto, seed: auto) = {
  let last = jwinf-nutzlast(code, field, commands, 1, (), variables, auto)
  let _ = pruefen(last, "de", "error")
  let z = rechne-bild(last, still, seed, ())
  let (x, y, r) = z.welt.robo
  (
    x: int(calc.round(x)), y: int(calc.round(y)), direction: ("east", "south", "west", "north").at(int(r)), carries: z.welt.tasche,
    solved: z.welt.at("ergebnis", default: none) == "geschafft", message: ergebnissatz(z.welt),
    variables: z.variablen.map(v => (v.name, v.wert)).to-dict(), blocks: z.bloecke, running: z.lebt,
  )
}

/// Run a turtle program at compile time. Like `scratch-result`: `x`, `y`,
/// `direction`, `trail`, `variables`, `blocks`, `running`. Needs a context.
#let turtle-result(code, x: 0, y: 0, direction: 0, step: 1, variables: (:), still: auto, seed: auto) = {
  let last = jwinf-nutzlast(code, none, (:), step, (hauptfigur(none, "turtle", x, y, direction, 100, true),), variables, auto)
  let _ = pruefen(last, "de", "error")
  let z = rechne-bild(last, still, seed, ())
  let f = z.figuren.first()
  (
    x: f.x, y: f.y, direction: f.richtung, trail: z.spur.map(s => s.at(4).chunks(2)), colors: z.spur.map(s => s.at(1)),
    variables: z.variablen.map(v => (v.name, v.wert)).to-dict(), blocks: z.bloecke, running: z.lebt,
  )
}
