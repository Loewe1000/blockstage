// Bloecke links, Buehne rechts, und darueber ein durchsichtiger Rahmen, der
// beides lebendig macht.

#import "@preview/typstage:0.6.0": anim, bridge-job, embed
#import "@preview/blockst:0.4.1": makecode, scratch
#import "figuren.typ": actor
#import "programm.typ": base64, bis, FUEHLER, druecke, geraet-nutzlast, hauptfigur, nutzlast, pruefen, quelltext, rechne-bild

#let boot = read("../assets/buehne-boot.js")
#let stil = read("../assets/buehne.css")
#let calliope-bild = read("../assets/calliope.svg")
#let wasm-text = base64(read("../assets/maschine.wasm", encoding: none))

#let BREIT = 480
#let HOCH = 360
/// Platz fuer die Knoepfe unter der Buehne.
#let LEISTE = 40pt
/// Um so viel steht der Rahmen ringsum ueber, damit die Umrandung eines
/// Blocks am Rand nicht abgeschnitten wird.
#let UEBER = 5pt
/// Zwischen Skripten, in Blocksts Einheiten: untereinander, nebeneinander, und
/// was Blockst selbst dazwischen frei laesst und hier abgeschnitten wird.
#let ABSTAND = 26
#let SPALTE = 30
#let LUECKE = 10

// ── Wo liegt welcher Block? ─────────────────────────────────────────────────
//
// Blocksts SVG hat keine Kennungen an seinen Bloecken, aber eine feste
// Gestalt: Eine Anweisung ist eine Gruppe, deren erstes Kind ihr Umriss ist.
// Eine Gruppe, die mit einer Gruppe beginnt, ist ein Stapel von Anweisungen,
// also ein Skript oder das Maul einer Klammer. Runde und spitze Bloecke
// beginnen ebenfalls mit ihrem Umriss, stecken aber unmittelbar in einer
// Anweisung und zaehlen darum nicht mit. Gelesen von oben nach unten ergibt
// das dieselbe Zaehlung wie `line` im Baum des Parsers.

#let gruppen(n) = n.children.filter(k => type(k) == dictionary and k.tag == "g")
#let erstes(n) = n.children.find(k => type(k) == dictionary)
#let versatz(n) = {
  let t = n.attrs.at("transform", default: "")
  let v = t.match(regex("translate\(([-0-9.e]+)[ ,]+([-0-9.e]+)\)"))
  let s = t.match(regex("scale\(([-0-9.e]+)\)"))
  (x: if v == none { 0 } else { float(v.captures.at(0)) },
    y: if v == none { 0 } else { float(v.captures.at(1)) },
    s: if s == none { 1 } else { float(s.captures.at(0)) })
}
#let ist-anweisung(n) = { let e = erstes(n); e != none and e.tag == "path" }

#let gehe(n, x, y, s) = {
  let v = versatz(n)
  let (x, y, s) = (x + v.x * s, y + v.y * s, s * v.s)
  if ist-anweisung(n) {
    ((x: x, y: y, s: s, d: erstes(n).attrs.d),)
    for k in gruppen(n) { if not ist-anweisung(k) { gehe(k, x, y, s) } }
  } else {
    for k in gruppen(n) { gehe(k, x, y, s) }
  }
}

/// Ein Skript ist eine Gruppe, deren erste Gruppe eine Anweisung ist.
#let skripte(n, x, y, s) = {
  let v = versatz(n)
  let (x, y, s) = (x + v.x * s, y + v.y * s, s * v.s)
  let g = gruppen(n)
  if g.len() == 0 { () } else if ist-anweisung(g.first()) {
    (g.map(k => gehe(k, x, y, s)).join(),)
  } else { g.map(k => skripte(k, x, y, s)).join() }
}

/// Rechte Kante eines Umrisses: die groesste Linie, dazu die runde Ecke.
#let rechts(b) = {
  let z = b.d.matches(regex("[LH] ?([0-9.]+)")).map(m => float(m.captures.at(0)))
  b.x + (calc.max(0, ..z) + 6) * b.s
}

/// Ein Ereignisblock hat oben keine Kerbe: Nach der Ecke geht es gerade weiter.
#let ist-ereignis(b) = b.d.match(regex("^m 0,4 a 4 4 0 0,1 4,-4 H")) != none

/// Untere Kante eines Umrisses von MakeCode; Anweisungen haben dort eine Nase.
#let unten(b) = (calc.max(0, ..b.d.matches(regex("V ?([0-9.]+)")).map(m => float(m.captures.at(0))))
  + if ist-ereignis(b) { 4 } else { 12 })

/// Umrisse aller Anweisungen im SVG von Blockst, je Skript, in der
/// Reihenfolge des Quelltexts, und der Ausschnitt, den jedes Skript braucht.
#let umrisse(daten) = {
  let w = xml(daten).find(k => type(k) == dictionary and k.tag == "svg")
  let hoehe = float(w.attrs.height)
  let teile = gruppen(w).map(g => skripte(g, 0, 0, 1)).join(default: ())
  let oben = teile.map(t => t.first().y - 2)
  teile.enumerate().map(((i, t)) => (
    bloecke: t, y: oben.at(i),
    b: calc.max(..t.map(rechts)),
    h: if i + 1 < teile.len() { oben.at(i + 1) - oben.at(i) - LUECKE } else { hoehe - oben.at(i) },
  ))
}

/// Dasselbe fuer MakeCode. Dort umschliesst jeder Ereignisblock sein Skript,
/// und ohne Leerzeile stossen sie aneinander; die Hoehe sagt darum der Umriss.
#let umrisse-makecode(daten) = {
  let w = xml(daten).find(k => type(k) == dictionary and k.tag == "svg")
  gruppen(w).map(g => skripte(g, 0, 0, 1)).join(default: ()).map(t => {
    // Ein Skript beginnt links; eingerueckt steht, was darin steckt.
    let links = t.first().x
    let teile = ()
    for b in t { if b.x <= links + .01 and ist-ereignis(b) or teile.len() == 0 { teile.push((b,)) } else { teile.last().push(b) } }
    teile
  }).join(default: ()).map(t => (
    // Einen halben Strich nach innen, sonst faerbt der Nachbar den Rand.
    bloecke: t, y: t.first().y + .6, b: calc.max(..t.map(rechts)),
    h: calc.max(..t.map(b => b.y + unten(b) * b.s)) - t.first().y - 2.2,
  ))
}

/// Skripte auf Spalten verteilen, sodass die Bloecke moeglichst gross werden.
/// Die Reihenfolge bleibt. Gibt den Faktor und je Skript seinen Ort zurueck.
#let verteile(teile, breite, hoehe, hoechstens) = {
  let hoehen = teile.map(t => t.h)
  let bestes = none
  // Jede Summe benachbarter Hoehen kommt als Spaltenhoehe infrage.
  for i in range(teile.len()) {
    for j in range(i, teile.len()) {
      let grenze = hoehen.slice(i, j + 1).sum() + (j - i) * ABSTAND
      if grenze < calc.max(..hoehen) { continue }
      let (x, y, sb, orte, hh) = (0, 0, 0, (), 0)
      for t in teile {
        if y > 0 and y + t.h > grenze + .01 { x += sb + SPALTE; y = 0; sb = 0 }
        orte.push((x: x, y: y))
        y += t.h + ABSTAND
        hh = calc.max(hh, y - ABSTAND)
        sb = calc.max(sb, t.b)
      }
      let f = calc.min(hoechstens, breite / (x + sb), hoehe / hh)
      if bestes == none or f > bestes.f + .001 { bestes = (f: f, orte: orte) }
    }
  }
  bestes
}

/// Das SVG von Blockst, beschnitten auf ein Skript.
#let ausschnitt(daten, t) = {
  let (b, h) = (str(t.b), str(t.h))
  bytes(str(daten).replace(regex("^(\s*<svg[^>]*?) width=\"[^\"]*\" height=\"[^\"]*\"\s*viewBox=\"[^\"]*\""),
    m => m.captures.at(0) + " width=\"" + b + "\" height=\"" + h + "\" viewBox=\"0 " + str(t.y) + " " + b + " " + h + "\"", count: 1))
}

/// Wie viele Anweisungen der Baum hat. Stimmt die Zahl nicht mit den Umrissen
/// ueberein, hat Blockst sein SVG umgebaut, und es wird nichts hervorgehoben
/// statt das Falsche.
#let zaehle(baum) = baum.map(b => 1 + zaehle(b.at("body", default: ())) + zaehle(b.at("else-body", default: ()))).sum(default: 0)

// ── Das Standbild ───────────────────────────────────────────────────────────

#let ROT = rgb("#ff8c1a")
#let TINTE = rgb("#2b3440")

#let kostuem-setzen(k, f, e) = {
  let b = k.breite * f.groesse / 100 * e
  let bild = image(k.daten, format: k.art, width: b, alt: k.name)
  if f.spiegel { bild = scale(x: -100%, bild) }
  // Gemessen, weil `place` die Mitte braucht und nicht die Ecke.
  context {
    let m = measure(bild)
    place(top + left, dx: (BREIT / 2 + f.x) * e - m.width / 2, dy: (HOCH / 2 - f.y) * e - m.height / 2,
      rotate(f.dreh * 1deg, bild))
  }
}

#let blase(t, denkt, f, halb, e) = context {
  let inhalt = box(fill: white, stroke: (paint: luma(55%), thickness: 1.2 * e, dash: if denkt { "dotted" }),
    radius: 9 * e, inset: (x: 10 * e, y: 7 * e),
    { set par(justify: false, leading: .5em); set text(size: 17 * e, fill: TINTE, hyphenate: false)
      let frei = measure(t)
      if frei.width > 190 * e { block(width: 190 * e, t) } else { t } })
  let m = measure(inhalt)
  let rechts = BREIT / 2 + f.x + halb.b * .7
  let x = if rechts * e + m.width > BREIT * e { (BREIT / 2 + f.x - halb.b * .7) * e - m.width } else { rechts * e }
  let y = (HOCH / 2 - f.y - halb.h * .7) * e - m.height
  place(top + left, dx: calc.max(2 * e, x), dy: calc.max(2 * e, y), inhalt)
}

#let lagetext(position, language) = if not position { () } else if language.starts-with("de") {
  ("x-Position", "y-Position", "Richtung")
} else { ("x position", "y position", "direction") }

#let ROT-MC = rgb("#c4314b")
/// Die Anzeigen der Variablen in der Ecke.
#let werteliste(l, e) = place(top + left, dx: 6 * e, dy: 6 * e, {
  set text(size: 15 * e, fill: TINTE)
  stack(spacing: 4 * e, ..l.map(v => box(
    fill: luma(96%), stroke: .8 * e + luma(75%), radius: 3 * e, inset: (x: 6 * e, y: 4 * e),
    grid(columns: 2, column-gutter: 7 * e, align: horizon, v.name,
      box(fill: v.at("farbe", default: ROT), radius: 3 * e, inset: (x: 6 * e, y: 3 * e), text(fill: white, weight: "bold", v.anzeige))))))
})

/// Die Buehne auf Papier, `breite` breit.
#let standbild(zustand, last, figuren, breite, rahmen, lage: ()) = {
  let e = breite / BREIT
  let p(x, y) = ((BREIT / 2 + x) * e, (HOCH / 2 - y) * e)
  box(width: breite, height: HOCH * e, clip: true, fill: white, stroke: 1pt + rahmen, radius: 3pt, {
    for s in zustand.spur {
      if s.at(0) == 0 {
        let (_, farbe, deckt, dicke, punkte) = s
        let punkte = punkte.chunks(2).map(((x, y)) => p(x, y))
        let farbe = rgb(farbe).transparentize(100% - deckt * 100%)
        if punkte.len() == 1 {
          let (x, y) = punkte.first()
          place(top + left, dx: x - dicke / 2 * e, dy: y - dicke / 2 * e, circle(radius: dicke / 2 * e, fill: farbe))
        } else {
          place(top + left, curve(stroke: (paint: farbe, thickness: dicke * e, cap: "round", join: "round"),
            curve.move(punkte.first()), ..punkte.slice(1).map(q => curve.line(q))))
        }
      } else {
        let (_, fig, k, x, y, dreh, groesse, spiegel) = s
        kostuem-setzen(figuren.at(fig).kostueme.at(k), (x: x, y: y, dreh: dreh, groesse: groesse, spiegel: spiegel), e)
      }
    }
    // Die Hauptfigur zuletzt: Sie liegt oben.
    for (i, f) in zustand.figuren.enumerate().rev() {
      if f.sichtbar { kostuem-setzen(figuren.at(i).kostueme.at(f.kostuem), f, e) }
    }
    for (i, f) in zustand.figuren.enumerate() {
      let t = f.at("blase", default: none)
      let frage = if i == 0 { zustand.at("frage", default: none) }
      if t == none { t = frage }
      if t != none and f.sichtbar {
        let k = last.figuren.at(i).kostueme.at(f.kostuem)
        blase(t, f.at("denkt", default: false), f, (b: k.b * f.groesse / 200, h: k.h * f.groesse / 200), e)
      }
    }
    let h = zustand.figuren.first()
    let orte = lage.zip((h.x, h.y, h.richtung)).map(((n, z)) => (name: n, farbe: rgb("#4c97ff"),
      anzeige: str(calc.round(z, digits: 1)).replace(".", if lage.last() == "Richtung" { "," } else { "." })))
    werteliste(orte + zustand.variablen.filter(v => v.da), e)
  })
}

/// Der Calliope auf Papier. Die Zeichnung ist dieselbe wie im Browser.
#let calliope-standbild(zustand, breite, rahmen, ab: false) = {
  let e = breite / BREIT
  let g = zustand.geraet
  let werte = (AB: if ab { "visible" } else { "hidden" }, T: if g.ton > 0 { "visible" } else { "hidden" }, HZ: str(calc.round(g.ton)) + " Hz")
  for (i, l) in g.led.enumerate() { werte.insert("L" + str(i), str(if l == 0 { 0 } else { .3 + .7 * l * g.hell / 65025 })) }
  for (i, c) in g.rgb.enumerate() {
    werte.insert("C" + str(i), c)
    werte.insert("O" + str(i), str(if c == "#000000" { 0 } else { .3 + .7 * g.rgbhell / 100 }))
  }
  let bild = calliope-bild.replace(regex("\\{(\\w+)\\}"), m => werte.at(m.captures.at(0)))
  box(width: breite, height: HOCH * e, clip: true, fill: white, stroke: 1pt + rahmen, radius: 3pt, {
    place(top + left, image(bytes(bild), format: "svg", width: 100%, alt: "Calliope mini"))
    werteliste(zustand.variablen.filter(v => v.da).map(v => v + (farbe: ROT-MC)), e)
  })
}

// ── Alles zusammen ──────────────────────────────────────────────────────────

/// Im `<script>` darf die Zeichenfolge `</` nicht stehen.
#let js(w) = json.encode(w, pretty: false).replace("</", "<\\/").replace("<!--", "<\\!--")
#let mime = (svg: "image/svg+xml", png: "image/png", jpg: "image/jpeg", gif: "image/gif", webp: "image/webp")

#let SCHRITTE = ("start", "stop", "pause", "resume", "step")

/// The stage as a plain picture, for a worksheet or a slide that needs no run.
///
/// Takes the arguments of `scratch-stage` that describe the program, and a
/// `width`.
#let scratch-still(
  code, language: "en", width: 240pt, figure: "arrow", figure-name: "Figur", x: 0, y: 0, direction: 90, size: 100, visible: true,
  actors: (), variables: (:), monitors: auto, still: auto, seed: auto, answers: (), unsupported: "error",
) = context {
  let figuren = (hauptfigur(code, figure, x, y, direction, size, visible, name: figure-name),) + actors
  let last = nutzlast(figuren, language, variables, monitors)
  let _ = pruefen(last, language, unsupported)
  standbild(rechne-bild(last, still, seed, answers), last, figuren, width.to-absolute(), luma(70%))
}

/// Was Scratch und Calliope gemeinsam haben: Bloecke, Standbild, Rahmen und
/// die Auftraege. `nutzlast` und `papier` sagen, was sie unterscheidet.
#let aufbau(
  quelle, nutzlast, figuren, papier, language: none, name: none, start: none, steps: (), still: auto, seed: auto, speed: auto,
  lage: false, answers: (), height: none, stage-width: auto, gutter: 0pt, max-scale: 100%, unsupported: "error",
) = {
  assert(type(height) == length, message:
    "blockstage: `height` has to be a length such as 330pt, not " + repr(height) + ".")
  assert(speed in (auto, "slow", "medium", "full"), message:
    "blockstage: `speed` is \"slow\", \"medium\", \"full\" or auto, not " + repr(speed) + ".")
  let befehle = if start != none { ((start, "start"),) } + steps
  for b in befehle {
    assert(type(b) == array and b.len() == 2 and type(b.at(0)) == int and b.at(0) >= 1 and b.at(1) in SCHRITTE, message:
      "blockstage: `steps` are pairs of a step number and one of " + SCHRITTE.map(repr).join(", ")
      + ", for example `((2, \"start\"), (3, \"stop\"))`, not " + repr(b) + ".")
  }
  std.layout(platz => {
    let h = height.to-absolute()
    let sw = if stage-width == auto {
      calc.min((h - LEISTE) * BREIT / HOCH, platz.width * .6)
    } else if type(stage-width) == ratio { platz.width * stage-width } else { stage-width.to-absolute() }
    let sh = sw * HOCH / BREIT
    let bb = platz.width - sw - gutter.to-absolute()
    let sx = platz.width - sw

    let last = nutzlast()
    let geraet = last.at("geraet", default: false)
    let befund = pruefen(last, language, unsupported)
    let papier = papier(rechne-bild(last, still, seed, answers), last, sw)
    let tempo = if speed != auto { speed } else if (befund.tasten + befund.knoepfe + befund.gesten + befund.fuehler).len() > 0 or befund.maus { "full" } else {
      let e = rechne-bild(last, auto, seed, answers)
      if e.bloecke <= 40 and (not e.lebt or e.at("frage", default: none) != none) { "medium" } else { "full" }
    }

    // Blockst gibt sein SVG nicht heraus, setzt es aber als Bild, und ein Bild
    // verraet seine Quelle. Alles Weitere entsteht darum in dieser Regel.
    show image: it => {
      if it.alt != "Scratch blocks" or type(it.source) != bytes { return it }
      let teile = if geraet { umrisse-makecode(it.source) } else { umrisse(it.source) }
      let v = verteile(teile, bb / .75pt, h / .75pt, max-scale / 100%)
      let f = .75 * v.f
      let bloecke = teile.zip(v.orte).map(((t, o)) => t.bloecke.map(b => (
        (b.x + o.x) * f + UEBER.pt(), (b.y - t.y + o.y) * f + UEBER.pt(), b.s * f, b.d))).join()
      let passt = bloecke.len() == zaehle(last.figuren.first().baum)
      let dok = (
        "<!doctype html><meta charset=\"utf-8\"><style>" + stil + "</style><body><script>\nvar DATEN=" + js((
          name: name,
          programm: last,
          kostueme: figuren.map(g => g.kostueme.map(k => "data:" + mime.at(k.art) + ";base64," + base64(k.daten))),
          tasten: befund.tasten, maus: befund.maus,
          saat: if seed == auto { none } else { seed },
          tempo: tempo,
          lage: lage,
          geraet: if geraet { (bild: calliope-bild, knoepfe: befund.knoepfe, gesten: befund.gesten,
            fuehler: befund.fuehler.map(n => (n, FUEHLER.keys().position(k => k == n), ..FUEHLER.at(n).slice(1)))) },
          deutsch: language.starts-with("de"),
          uebersprungen: befund.uebersprungen,
          buehne: (x: (sx + UEBER).pt(), y: UEBER.pt(), b: sw.pt(), h: sh.pt()),
          umrisse: if passt { bloecke } else { () },
        )) + ",WASM=\"" + wasm-text + "\";\n" + boot + "</script>"
      )
      block(width: platz.width, height: h, spacing: 0pt, {
        for (i, (t, o)) in teile.zip(v.orte).enumerate() {
          place(top + left, dx: o.x * f * 1pt, dy: o.y * f * 1pt, image(ausschnitt(it.source, t), format: "svg",
            width: t.b * f * 1pt, alt: if i == 0 { (if geraet { "MakeCode: " } else { "Scratch: " }) + quelle } else { "" }))
        }
        // Das Standbild liegt unter dem Rahmen. `ts-model-still` ist typstages
        // Name dafuer: im Vortrag verborgen, in Uebersicht und Druck zu sehen.
        place(top + left, dx: sx, [#block(width: sw, height: sh, papier)<ts-model-still>])
        place(top + left, dx: -UEBER, dy: -UEBER,
          // Die Kiste gibt den Platz vor, denn typstage kuerzt auf die Spalte.
          block(width: platz.width + 2 * UEBER, height: h + 2 * UEBER,
            embed(html: dok, bridge: name, width: 100%, height: h + 2 * UEBER, fallback: [])))
      })
    }
    set par(leading: 0pt, spacing: 0pt, first-line-indent: 0pt)
    block(width: 100%, height: h, spacing: 0pt, if geraet {
      makecode(quelle, language: language, profile: "makecode-calliope", scale: 100%)
    } else { scratch(quelle, language: language, scale: 100%) })
  })
  for (n, was) in befehle {
    bridge-job(name, (tu: was), at: str(n))
    // Ein Auftrag allein zaehlt fuer typstage nicht als Schritt.
    if n > 1 { place(anim(at: n, enter: "none", box(width: 1pt, height: 1pt))) }
  }
}

/// A Scratch program that runs on the slide: its blocks on the left, the stage
/// on the right.
///
/// - `code` is Scratch text as Blockst reads it, a string or a raw block. It is
///   typeset and run from this one source.
/// - `language` is the language of the blocks, `"de"`, `"en"` or any other that
///   Blockst speaks. Drop-down choices are understood in German and English.
/// - `name` is needed only if a slide holds two stages.
/// - `figure` is a built-in name, a `costume(..)`, or a list of them. `x`, `y`,
///   `direction`, `size` and `visible` say how it starts. `figure-name` is what
///   the programs of other figures call it.
/// - `actors` adds more figures, see `actor`.
/// - `variables` gives variables a start value, `monitors` is the list of those
///   shown on the stage; `auto` shows every one the program sets.
/// - `start` is the typstage step on which the program starts by itself. `none`
///   waits for the flag.
/// - `steps` is a list of pairs `(step, command)` for more than that, with the
///   commands `"start"`, `"stop"`, `"pause"`, `"resume"` and `"step"`, which
///   runs a single block. All of them are repeatable when paging back.
/// - `still` picks the picture on paper: `auto` is the end of the run, or four
///   seconds in if it never ends; a number is a time in seconds;
///   `(blocks: 12)` stops after that many blocks.
/// - `seed` fixes the random numbers, `auto` draws new ones for every run.
/// - `speed` is `"slow"` or `"medium"`, one block at a time,
///   or `"full"`, the pace of Scratch. `auto` takes `"medium"`
///   for a program that ends within 40 blocks and `"full"` for longer ones, for
///   endless ones and for those that listen to keys or the mouse.
/// - `position: true` shows x, y and direction of the figure on the stage.
/// - `answers` are what the still types when the program asks.
/// - `height` is the height of the whole, buttons included, `stage-width` the
///   width of the stage. The blocks take the rest and shrink if they must, but
///   never grow beyond `max-scale`.
/// - `unsupported` is `"error"`, or `"skip"` to run a program without the
///   blocks the stage does not know.
#let scratch-stage(
  code,
  language: "en",
  name: "scratch",
  figure: "arrow",
  figure-name: "Figur",
  x: 0,
  y: 0,
  direction: 90,
  size: 100,
  visible: true,
  actors: (),
  variables: (:),
  monitors: auto,
  start: none,
  steps: (),
  still: auto,
  seed: auto,
  speed: auto,
  position: false,
  answers: (),
  height: 330pt,
  stage-width: auto,
  gutter: 18pt,
  max-scale: 100%,
  unsupported: "error",
) = {
  assert(seed == auto or type(seed) == int and seed >= 0, message:
    "blockstage: `seed` is a whole number from 0 on, or auto, not " + repr(seed) + ".")
  let figuren = (hauptfigur(code, figure, x, y, direction, size, visible, name: figure-name),) + actors
  aufbau(
    quelltext(code), () => nutzlast(figuren, language, variables, monitors), figuren,
    (z, last, b) => standbild(z, last, figuren, b, luma(70%), lage: lagetext(position, language)),
    language: language, name: name, start: start, steps: steps, still: still, seed: seed, speed: speed, lage: position,
    answers: answers, height: height, stage-width: stage-width, gutter: gutter, max-scale: max-scale, unsupported: unsupported,
  )
}

/// The Calliope mini as a plain picture. Takes the arguments of
/// `calliope-stage` that describe the program, a `width`, and `press`, the
/// inputs that come before the picture, see `calliope-result`.
#let calliope-still(
  code, language: "en", width: 240pt, variables: (:), monitors: auto, sensors: (:), press: (), still: auto, seed: auto, unsupported: "error",
) = context {
  let last = geraet-nutzlast(code, language, variables, monitors, sensors)
  let b = pruefen(last, language, unsupported)
  calliope-standbild(rechne-bild(last + (druecke: druecke(press)), still, seed, ()), width.to-absolute(), luma(70%), ab: "ab" in b.knoepfe)
}

/// A MakeCode program that runs on the slide: its blocks on the left, a
/// Calliope mini on the right, with working buttons and sensors.
///
/// `code` is MakeCode text as Blockst's `makecode` reads it. `sensors` gives
/// sensors another start value, such as `(temperature: 30, light: 10)`; `x`,
/// `y` and `z` are the acceleration. Every sensor the program reads gets a
/// slider. `press` are the inputs before the picture on paper, see
/// `calliope-result`. All other arguments are those of `scratch-stage`.
#let calliope-stage(
  code,
  language: "en",
  name: "calliope",
  variables: (:),
  monitors: auto,
  sensors: (:),
  press: (),
  start: none,
  steps: (),
  still: auto,
  seed: auto,
  speed: auto,
  height: 330pt,
  stage-width: auto,
  gutter: 18pt,
  max-scale: 100%,
  unsupported: "error",
) = {
  assert(seed == auto or type(seed) == int and seed >= 0, message:
    "blockstage: `seed` is a whole number from 0 on, or auto, not " + repr(seed) + ".")
  aufbau(
    quelltext(code), () => geraet-nutzlast(code, language, variables, monitors, sensors) + (druecke: druecke(press)), (),
    (z, last, b) => calliope-standbild(z, b, luma(70%), ab: last.figuren.first().baum.any(k => k.id == "device_button_event" and k.parts.any(p => p.at("value", default: "") == "A+B"))),
    language: language, name: name, start: start, steps: steps, still: still, seed: seed, speed: speed,
    height: height, stage-width: stage-width, gutter: gutter, max-scale: max-scale, unsupported: unsupported,
  )
}
