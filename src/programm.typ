// Vom Text zum Programm: Blockst liest, die Maschine prueft, und was nicht
// laeuft, wird hier zu einer Meldung, mit der man etwas anfangen kann.

#import "@preview/blockst:0.4.1": makecode-parse, scratch-parse
#import "figuren.typ": actor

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

/// Die Eingabe der Maschine. Braucht einen Kontext, der Bilder wegen.
#let nutzlast(figuren, language, variables, monitors) = (
  figuren: figuren.map(f => (
    name: f.name, x: f.x, y: f.y, richtung: f.richtung, groesse: f.groesse, sichtbar: f.sichtbar, dreh: f.dreh,
    baum: if f.code == none { () } else { scratch-parse(quelltext(f.code), language: language) },
    kostueme: f.kostueme.map(k => (name: k.name, rund: k.rund) + mass(k)),
  )),
  variablen: variables,
  anzeige: if monitors == auto { none } else if monitors == none { () } else { monitors },
)

/// Was die Fuehler anzeigen, wenn niemand sie verstellt, und ihr Bereich.
#let FUEHLER = (temperature: (21, -5, 50), light: (128, 0, 255), sound: (0, 0, 255), x: (0, -1023, 1023), y: (0, -1023, 1023), z: (-1023, -1023, 1023))

/// Dasselbe fuer einen Calliope: ein Programm, keine Figuren.
#let geraet-nutzlast(code, language, variables, monitors, sensors) = {
  for (n, w) in sensors {
    assert(n in FUEHLER and type(w) in (int, float), message:
      "blockstage: `sensors` sets " + FUEHLER.keys().join(", ") + " to a number, not " + repr(n) + ": " + repr(w) + ".")
  }
  (
    geraet: true,
    figuren: ((name: "Calliope", sichtbar: false, kostueme: (),
      baum: makecode-parse(quelltext(code), language: language, profile: "makecode-calliope")),),
    fuehler: FUEHLER.pairs().map(((n, w)) => (n, sensors.at(n, default: w.at(0)))).to-dict(),
    variablen: variables,
    anzeige: if monitors == auto { none } else if monitors == none { () } else { monitors },
  )
}

#let saetze = (
  de: (
    kopf: "Dieses Programm kann die Bühne nicht ausführen.",
    block: (nr, figur) => "Block " + str(nr) + (if figur != none { " von »" + figur + "«" }),
    unbekannt: t => "»" + t + "« ist kein Scratch-Block. Vertippt? Einen eigenen Block vorher mit »Definiere …« anlegen.",
    fehlt: t => "»" + t + "« kennt Scratch, aber diese Bühne kann es nicht (noch nicht: Listen, Klone, Klänge, Bühnenbilder, Grafikeffekte, Farben berühren).",
    variable: t => "»" + t + "« wird gelesen, aber nirgends gesetzt. Entweder ist ein Block vertippt, oder es fehlt »setze [" + t + " v] auf (0)« oder `variables: (\"" + t + "\": 0)`.",
    ende: t => "»" + t + "« schließt nichts. Ist der Anfang der Schleife vertippt?",
    taste: t => "Die Taste »" + t + "« gibt es nicht. Es gehen Leertaste, Pfeil nach oben, unten, links, rechts, Eingabe, beliebige und einzelne Zeichen.",
    figur: t => "Eine Figur »" + t + "« gibt es nicht. Weitere Figuren kommen mit `actors: (actor(\"" + t + "\", …),)` dazu.",
    kostuem: t => "Ein Kostüm »" + t + "« hat die Figur nicht.",
    auswahl: t => "Die Auswahl »" + t + "« kennt die Bühne nicht.",
    auswahl-block: t => "In einem Auswahlfeld kann hier kein Block stecken: »" + t + "«.",
    anzeige: t => "`monitors` nennt die Variable »" + t + "«, aber das Programm hat keine mit diesem Namen.",
    doppelt: t => "»" + t + "« ist zweimal definiert.",
    trotzdem: "Mit `unsupported: \"skip\"` werden diese Blöcke übersprungen.",
  ),
  en: (
    kopf: "The stage cannot run this program.",
    block: (nr, figur) => "Block " + str(nr) + (if figur != none { " of \"" + figur + "\"" }),
    unbekannt: t => "\"" + t + "\" is not a Scratch block. A typo? A custom block needs a \"define …\" first.",
    fehlt: t => "\"" + t + "\" is a Scratch block, but this stage cannot run it (not yet: lists, clones, sounds, backdrops, graphic effects, touching colors).",
    variable: t => "\"" + t + "\" is read but never set. Either a block is misspelled, or `set [" + t + " v] to (0)` or `variables: (\"" + t + "\": 0)` is missing.",
    ende: t => "\"" + t + "\" closes nothing. Is the start of the loop misspelled?",
    taste: t => "There is no key \"" + t + "\". Known are space, up, down, left and right arrow, enter, any and single characters.",
    figur: t => "There is no figure \"" + t + "\". Add figures with `actors: (actor(\"" + t + "\", …),)`.",
    kostuem: t => "The figure has no costume \"" + t + "\".",
    auswahl: t => "The stage does not know the choice \"" + t + "\".",
    auswahl-block: t => "A drop-down cannot hold a block here: \"" + t + "\".",
    anzeige: t => "`monitors` names the variable \"" + t + "\", but the program has none of that name.",
    doppelt: t => "\"" + t + "\" is defined twice.",
    trotzdem: "With `unsupported: \"skip\"` these blocks are skipped.",
  ),
)
/// Was am Calliope anders heisst.
#let geraetesaetze = (
  de: (
    kopf: "Dieses Programm kann der Calliope hier nicht ausführen.",
    unbekannt: t => "»" + t + "« ist kein MakeCode-Block. Vertippt? Der Wortlaut muss dem Editor entsprechen, etwa »zeige Zahl (0)«.",
    fehlt: t => "»" + t + "« kennt MakeCode, aber dieser Calliope kann es nicht (noch nicht: Funk, Motoren, Servos, Grove-Sensoren, Funktionen, Listen, abbrechen).",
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
    fehlt: t => "\"" + t + "\" is a MakeCode block, but this Calliope cannot run it (not yet: radio, motors, servos, Grove sensors, functions, lists, break).",
    sonstwenn: t => "Blockst cannot typeset \"" + t + "\". Start a new \"if\" inside \"else\" instead.",
    knopf: t => "There is no button or pin \"" + t + "\" here. Known are A, B, A+B and P0 to P3.",
    symbol: t => "There is no icon \"" + t + "\". Examples: heart, small heart, yes, no, happy, sad, house, butterfly.",
    matrix: t => "\"show leds\" takes 25 characters # and ., such as [.#.#.|#####|#####|.###.|..#..], not \"" + t + "\".",
    geste: t => "The gesture \"" + t + "\" is not available. Known are shake, tilt left, tilt right, logo up and logo down.",
    klang: t => "\"" + t + "\" cannot be played. Known is \"(melody [C D E F - - - -] at tempo (120) (bpm))\" with the notes C to B, C5 and -.",
  ),
)
#let satz(language, geraet: false) = {
  let k = if language.starts-with("de") { "de" } else { "en" }
  saetze.at(k) + if geraet { geraetesaetze.at(k) }
}

/// Pruefen und melden. Gibt zurueck, was die Buehne ueber das Programm wissen
/// muss: Tasten, Maus, Fragen, und was uebersprungen wird.
#let pruefen(last, language, unsupported) = {
  assert(unsupported in ("error", "skip"), message:
    "blockstage: `unsupported` is \"error\" or \"skip\", not " + repr(unsupported) + ".")
  let r = json(maschine.pruefen(bytes(json.encode(last))))
  let s = satz(language, geraet: last.at("geraet", default: false))
  let zeilen = r.fehler.map(f => {
    let wo = if f.zeile > 0 {
      (s.block)(f.zeile, if f.figur > 0 { last.figuren.at(f.figur).name }) + ": "
    }
    wo + (s.at(f.art))(f.text)
  })
  if zeilen.len() > 0 and unsupported == "error" {
    panic("blockstage: " + s.kopf + "\n" + zeilen.map(z => "  - " + z).join("\n") + "\n  " + s.trotzdem)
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
  last + (bis: bis(still), saat: if seed == auto { 1 } else { seed }, antworten: answers)))))

/// Eingaben fuers Papier: Zeit in Bildern, Art, Name oder Nummer, Wert.
#let druecke(l) = l.map(((zeit, was)) => {
  let b = calc.round(zeit * 30)
  if type(was) == dictionary {
    let ((n, w),) = was.pairs()
    assert(n in FUEHLER, message: "blockstage: `press` knows no sensor " + repr(n) + ".")
    (b, "w", FUEHLER.keys().position(k => k == n), w)
  } else {
    let k = lower(was).replace("+", "")
    if k in ("shake", "left", "right", "front", "back") { (b, "g", k, 0) } else {
      assert(k in ("a", "b", "ab", "p0", "p1", "p2", "p3"), message: "blockstage: `press` knows no button " + repr(was) + ".")
      (b, "t", k, 0)
    }
  }
})

#let hauptfigur(code, figure, x, y, direction, size, visible, name: "Figur") = actor(
  name, code: code, figure: figure, x: x, y: y, direction: direction, size: size, visible: visible)

/// Run a program at compile time and return where it ended.
///
/// The result has `figures` (a dictionary per figure with `x`, `y`,
/// `direction`, `size`, `visible`, `says`), `variables`, `seconds`, `frames`,
/// `running` and `trail`, the pen's lines as lists of points. Needs a context.
#let scratch-result(
  code, language: "en", figure: "arrow", x: 0, y: 0, direction: 90, size: 100, visible: true,
  actors: (), variables: (:), still: auto, seed: auto, answers: (),
) = {
  let last = nutzlast((hauptfigur(code, figure, x, y, direction, size, visible),) + actors, language, variables, auto)
  let _ = pruefen(last, language, "error")
  let z = rechne-bild(last, still, seed, answers)
  (
    figures: z.figuren.map(f => (x: f.x, y: f.y, direction: f.richtung, size: f.groesse, visible: f.sichtbar,
      costume: f.kostuem + 1, says: f.at("blase", default: none))),
    variables: z.variablen.map(v => (v.name, v.wert)).to-dict(),
    seconds: z.bild / 30, frames: z.bild, blocks: z.schritt, running: z.lebt,
    trail: z.spur.filter(s => s.at(0) == 0).map(s => s.at(4).chunks(2)),
  )
}

/// Run a MakeCode program for the Calliope mini at compile time.
///
/// `press` is a list of inputs as pairs `(seconds, what)`, with a button
/// (`"A"`, `"B"`, `"A+B"`, `"P0"`), `"shake"` or a sensor value `(light: 20)`.
/// The result has `leds` (five rows of brightnesses), `rgb`, `tone` in hertz,
/// `variables`, `seconds`, `blocks` and `running`. Needs a context.
#let calliope-result(
  code, language: "en", variables: (:), sensors: (:), press: (), still: auto, seed: auto,
) = {
  let last = geraet-nutzlast(code, language, variables, auto, sensors)
  let _ = pruefen(last, language, "error")
  let z = rechne-bild(last + (druecke: druecke(press)), still, seed, ())
  (
    leds: z.geraet.led.chunks(5), rgb: z.geraet.rgb, tone: z.geraet.ton,
    variables: z.variablen.map(v => (v.name, v.wert)).to-dict(),
    seconds: z.bild / 30, blocks: z.bloecke, running: z.lebt,
  )
}
