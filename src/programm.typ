// Vom Text zum Programm: Blockst liest, die Maschine prueft, und was nicht
// laeuft, wird hier zu einer Meldung, mit der man etwas anfangen kann.

#import "@preview/blockst:0.4.1": scratch-parse
#import "figuren.typ": actor

#let maschine = plugin("../assets/maschine.wasm")
#let base64(b) = str(maschine.als_base64(b))

#let quelltext(code) = {
  let t = if type(code) == content and code.func() == raw { code.text } else { code }
  assert(type(t) == str, message:
    "blockst-stage: the program is Scratch text, as a string or a raw block, not " + str(type(t)) + ".")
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
#let satz(language) = saetze.at(if language.starts-with("de") { "de" } else { "en" })

/// Pruefen und melden. Gibt zurueck, was die Buehne ueber das Programm wissen
/// muss: Tasten, Maus, Fragen, und was uebersprungen wird.
#let pruefen(last, language, unsupported) = {
  assert(unsupported in ("error", "skip"), message:
    "blockst-stage: `unsupported` is \"error\" or \"skip\", not " + repr(unsupported) + ".")
  let r = json(maschine.pruefen(bytes(json.encode(last))))
  let s = satz(language)
  let zeilen = r.fehler.map(f => {
    let wo = if f.zeile > 0 {
      (s.block)(f.zeile, if f.figur > 0 { last.figuren.at(f.figur).name }) + ": "
    }
    wo + (s.at(f.art))(f.text)
  })
  if zeilen.len() > 0 and unsupported == "error" {
    panic("blockst-stage: " + s.kopf + "\n" + zeilen.map(z => "  - " + z).join("\n") + "\n  " + s.trotzdem)
  }
  r.uebersprungen = zeilen
  r
}

/// `still` auf das, was die Maschine versteht.
#let bis(still) = {
  if still == auto { none } else if type(still) in (int, float) { (sekunden: still) } else if type(still) == dictionary and still.keys() == ("blocks",) { (bloecke: still.blocks) } else {
    panic("blockst-stage: `still` is auto, a time in seconds such as 2.5, or (blocks: 12), not " + repr(still) + ".")
  }
}

#let rechne-bild(last, still, seed, answers) = json(maschine.standbild_json(bytes(json.encode(
  last + (bis: bis(still), saat: if seed == auto { 1 } else { seed }, antworten: answers)))))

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
