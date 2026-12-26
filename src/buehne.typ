// Bloecke links, Buehne rechts, und darueber ein durchsichtiger Rahmen, der
// beides lebendig macht.

#import "@preview/typstage:0.7.0": anim, bridge-job, embed
#import "@preview/blockst:0.4.1": blockly, makecode, nepo, scratch
#import "figuren.typ": actor, hintergruende-lesen
#import "programm.typ": base64, druecke, ERGEBNIS, ergebnissatz, fuehler-von, FUEHLER, geraet-nutzlast, hauptfigur, jwinf-nutzlast, nutzlast, projekt-nutzlast, pruefen, quelltext, rechne-bild
#import "projekt.typ": mime, projekt

#let boot = read("../assets/buehne-boot.js")
#let stil = read("../assets/buehne.css")
#let calliope-bild = read("../assets/calliope.svg")
#let microbit-bild = read("../assets/microbit.svg")
/// Open Robertas Calliope hat noch eine einzige RGB-LED, die mittlere.
#let roberta-bild = calliope-bild.split("\n").filter(z => not z.contains("id=\"C0\"") and not z.contains("id=\"C2\"")).join("\n")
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

/// Umrisse der Werte, die in einem Block stecken oder rechts an ihm haengen,
/// von dessen Ecke aus gemessen. Zeichen wie das Zahnrad sind keine.
#let angehaengt(n, x, y, s) = gruppen(n).filter(ist-anweisung).map(k => {
  let v = versatz(k)
  let (x, y, s) = (x + v.x * s, y + v.y * s, s * v.s)
  let d = erstes(k).attrs.d
  if d.starts-with("m 0,") { ((x, y, s, d.split("M").first().trim()),) } + angehaengt(k, x, y, s)
}).join(default: ())

#let gehe(n, x, y, s) = {
  let v = versatz(n)
  let (x, y, s) = (x + v.x * s, y + v.y * s, s * v.s)
  if ist-anweisung(n) {
    ((x: x, y: y, s: s, d: erstes(n).attrs.d, an: angehaengt(n, 0, 0, 1)),)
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
    bloecke: t, y: t.first().y + 1.1, b: calc.max(..t.map(rechts)),
    h: calc.max(..t.map(b => b.y + unten(b) * b.s)) - t.first().y - 2.7,
  ))
}

/// Rechte und untere Kante eines Umrisses, Punkt fuer Punkt verfolgt: Blockly
/// und Open Roberta schreiben ihre Seiten als relative Stuecke. Loecher im
/// Umriss beginnen mit einem zweiten M und zaehlen nicht.
#let kanten(d) = {
  let (x, y, b, h, art, z) = (0, 0, 0, 0, "", ())
  let braucht = (m: 2, l: 2, h: 1, v: 1, a: 7, c: 6, s: 4, q: 4, z: 0)
  let erster = true
  // Zeichen wie das Zahnrad sind keine Bloecke.
  if not d.starts-with("m 0,") { return (b: 0, h: 0) }
  for t in d.matches(regex("[A-Za-z]|-?[0-9.]+")) {
    let t = t.text
    if t.match(regex("^[A-Za-z]$")) != none {
      if t == "M" and not erster { break }
      (art, z, erster) = (t, (), false)
      continue
    }
    z.push(float(t))
    let k = lower(art)
    if z.len() < braucht.at(k) { continue }
    let rel = art == k
    if k == "h" { x = z.at(0) + if rel { x } else { 0 } } else if k == "v" { y = z.at(0) + if rel { y } else { 0 } } else {
      let (u, w) = z.slice(-2)
      (x, y) = if rel { (x + u, y + w) } else { (u, w) }
    }
    (b, h, z) = (calc.max(b, x), calc.max(h, y), ())
  }
  (b: b, h: h)
}
/// Bis wohin nach rechts ueberhaupt etwas steht, auch angesteckte Werte.
#let weite(n, x, s) = {
  let v = versatz(n)
  let (x, s) = (x + v.x * s, s * v.s)
  let e = erstes(n)
  calc.max(if e != none and e.tag == "path" { x + kanten(e.attrs.d).b * s } else { 0 }, ..gruppen(n).map(k => weite(k, x, s)))
}

/// Dasselbe fuer Blockly und Open Roberta. Loecher fuer eingesteckte Werte
/// beginnen mit einem zweiten M und werden nicht mit umrandet. Hier ragen Werte rechts aus ihrer
/// Anweisung heraus, und die Hoehe sagt der Umriss. Die Nase misst vier.
#let umrisse-blockly(daten) = {
  let w = xml(daten).find(k => type(k) == dictionary and k.tag == "svg")
  let breit = calc.max(..gruppen(w).map(g => weite(g, 0, 1)))
  gruppen(w).map(g => skripte(g, 0, 0, 1)).join(default: ()).map(t => {
    let t = t.map(b => { let k = kanten(b.d); b + (d: b.d.split("M").first().trim(), mass: (k.b, k.h - 4)) })
    (bloecke: t, y: t.first().y - 1, b: breit + 2,
      h: calc.max(..t.map(b => b.y + (b.mass.at(1) + 4) * b.s)) - t.first().y + 2)
  })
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
#let zaehle(baum) = baum.map(b => 1 + zaehle(b.at("body", default: ())) + b.at("else-ifs", default: ()).map(z => zaehle(z.at("body", default: ()))).sum(default: 0) + zaehle(b.at("else-body", default: ()))).sum(default: 0)

#let zaehle-nepo(skripte) = skripte.map(s => s.map(b => 1 + zaehle-nepo(b.rows.filter(z => z.kind == "statement").map(z => z.at("body", default: ())))).sum(default: 0)).sum(default: 0)

/// Worin sich die Blocksprachen fuer den Aufbau unterscheiden: wie Blockst sie
/// setzt und benennt, wie man ihre Umrisse findet, und die Farben von
/// Variable und Durchlaufzaehler.
#let ARTEN = {
  let mc(profil) = (setze: (q, l) => makecode(q, language: l, profile: profil, scale: 100%), titel: "MakeCode",
    alt: "Scratch blocks", umrisse: umrisse-makecode, zaehle: zaehle, wert: "#c4314b", marke: "#0c3d14")
  let jw(profil) = (setze: (q, l) => blockly(q, profile: profil, scale: 100%), titel: "Blockly", alt: "Scratch blocks",
    umrisse: umrisse-blockly, zaehle: zaehle, wert: "#7a4f9e", marke: "#1c2530")
  (
    scratch: (setze: (q, l) => scratch(q, language: l, scale: 100%), titel: "Scratch", alt: "Scratch blocks",
      umrisse: umrisse, zaehle: zaehle, wert: "#ff8c1a", marke: "#8a5200"),
    calliope: mc("makecode-calliope") + (bild: calliope-bild, geraet: "Calliope mini"),
    microbit: mc("makecode") + (bild: microbit-bild, geraet: "micro:bit"),
    nepo: (setze: (q, l) => nepo(q, language: l, scale: 100%), titel: "Open Roberta", alt: "NEPO-Blöcke",
      umrisse: umrisse-blockly, zaehle: zaehle-nepo, wert: "#7d71a8", marke: "#1c2530", bild: roberta-bild, geraet: "Calliope mini"),
    robot: jw("jwinf"),
    turtle: jw("jwinf-turtle"),
  )
}

// ── Das Standbild ───────────────────────────────────────────────────────────

#let ROT = rgb("#ff8c1a")
#let LISTE = rgb("#d9581f")
#let TINTE = rgb("#2b3440")

/// Ein Kostuem mit Effekt: dasselbe Bild, eingewickelt in ein SVG mit Filter.
#let mit-effekt(k, bild, effekt) = {
  let m = measure(bild)
  let (b, h) = (str(m.width.pt()), str(m.height.pt()))
  let (deckt, matrix) = effekt
  bytes("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"" + b + "\" height=\"" + h
    + "\" viewBox=\"0 0 " + b + " " + h + "\">" + if matrix != none {
      ("<filter id=\"f\" x=\"0\" y=\"0\" width=\"1\" height=\"1\" color-interpolation-filters=\"sRGB\"><feColorMatrix type=\"matrix\" values=\""
        + matrix.map(str).join(" ").replace("−", "-") + " 0 0 0 1 0\"/></filter>") }
    + "<g opacity=\"" + str(deckt) + "\"" + if matrix != none { " filter=\"url(#f)\"" } + "><image width=\"" + b + "\" height=\"" + h
    + "\" xlink:href=\"data:" + mime.at(k.art) + ";base64," + base64(k.daten) + "\"/></g></svg>")
}

#let kostuem-setzen(k, f, e) = context {
  let b = k.breite * f.groesse / 100 * e
  let bild = image(k.daten, format: k.art, width: b, alt: k.name)
  let effekt = f.at("effekt", default: none)
  if effekt != none { bild = image(mit-effekt(k, bild, effekt), format: "svg", width: b, alt: k.name) }
  if f.spiegel { bild = scale(x: -100%, bild) }
  // Gemessen, weil `place` die Mitte braucht und nicht die Ecke.
  {
    let m = measure(bild)
    place(top + left, dx: (BREIT / 2 + f.at("px", default: f.x)) * e - m.width / 2, dy: (HOCH / 2 - f.at("py", default: f.y)) * e - m.height / 2,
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
  let f = (x: f.at("px", default: f.x), y: f.at("py", default: f.y))
  let rechts = BREIT / 2 + f.x + halb.b * .7
  let x = if rechts * e + m.width > BREIT * e { (BREIT / 2 + f.x - halb.b * .7) * e - m.width } else { rechts * e }
  let y = (HOCH / 2 - f.y - halb.h * .7) * e - m.height
  place(top + left, dx: calc.max(2 * e, x), dy: calc.max(2 * e, y), inhalt)
}

#let lagetext(position, language) = if not position { () } else if language.starts-with("de") {
  ("x-Position", "y-Position", "Richtung")
} else { ("x position", "y position", "direction") }

/// Die Schrift der Buehne ist die von Scratch, gleich was das Dokument benutzt.
#let SCHRIFT = ("Helvetica Neue", "Helvetica", "Arial")

/// Eine Liste mit Nummern; bei einer langen das Stueck, das sich zuletzt aenderte.
#let listenkasten(l, e, laenge: "Länge ", farbe: LISTE, ab: 1) = box(
  fill: luma(96%), stroke: .8 * e + luma(75%), radius: 3 * e, inset: (x: 6 * e, y: 4 * e), {
    set align(center)
    let klein = text.with(size: 12 * e, fill: luma(38%))
    stack(spacing: 4 * e, l.name,
      grid(columns: (auto, auto), column-gutter: 5 * e, row-gutter: 2 * e, align: (right + horizon, left + horizon),
        ..l.zeilen.enumerate().map(((i, z)) => (klein(str(l.ab + i + ab)),
          box(fill: farbe, radius: 3 * e, inset: (x: 6 * e, y: 3 * e), width: 60 * e, height: 17 * e, clip: true, text(fill: white, weight: "bold", z)))).join(default: ())),
      klein(laenge + str(l.laenge)))
  })
/// Eine Variable mit ihrem Namen, oder gross nur ihr Wert. Wo ein Projekt den
/// Platz vorgibt, zaehlen auch die Masse von Scratch, sonst reicht »oben rechts«
/// nicht bis in die Ecke.
#let wertkasten(v, e, ort: none) = {
  let farbe = v.at("farbe", default: ROT)
  if ort != none and ort.gross {
    box(fill: farbe, radius: 4 * e, inset: (x: 5 * e, y: 5 * e), context {
      let t = text(size: 16 * e, fill: white, weight: "bold", v.anzeige)
      box(width: calc.max(measure(t).width, 38 * e), align(center, t))
    })
  } else if ort != none {
    set text(size: 12 * e, weight: "bold", fill: rgb("#575e75"))
    box(fill: rgb("#e6f0ff"), stroke: 1 * e + rgb("#cad1d9"), radius: 4 * e, inset: (x: 8 * e, y: 3 * e),
      grid(columns: 2, column-gutter: 10 * e, align: horizon, v.name,
        box(fill: farbe, radius: 4 * e, inset: (x: 2 * e, y: 4 * e), context {
          let t = text(fill: white, v.anzeige)
          box(width: calc.max(measure(t).width, 36 * e), align(center, t))
        })))
  } else {
    box(fill: luma(96%), stroke: .8 * e + luma(75%), radius: 3 * e, inset: (x: 6 * e, y: 4 * e),
      grid(columns: 2, column-gutter: 7 * e, align: horizon, v.name,
        box(fill: farbe, radius: 3 * e, inset: (x: 6 * e, y: 3 * e), text(fill: white, weight: "bold", v.anzeige))))
  }
}
/// Die Anzeigen der Variablen und Listen: in der Ecke, oder wo ein Projekt sie
/// hinlegt (`orte`), aber nie ueber den Rand hinaus.
#let werteliste(l, e, dir: ttb, listen: (), orte: (:), ..a) = {
  set text(size: 15 * e, fill: TINTE)
  let listen = listen.filter(v => v.da)
  for (v, liste) in l.map(v => (v, false)) + listen.map(v => (v, true)) {
    let o = orte.at(v.name, default: none)
    if o == none { continue }
    let k = if liste { listenkasten(v, e, ..a) } else { wertkasten(v, e, ort: o) }
    context {
      let m = measure(k)
      place(top + left, dx: calc.max(0pt, calc.min(o.x * e, BREIT * e - m.width)), dy: calc.max(0pt, calc.min(o.y * e, HOCH * e - m.height)), k)
    }
  }
  let l = l.filter(v => v.name not in orte)
  let listen = listen.filter(v => v.name not in orte)
  place(top + left, dx: 6 * e, dy: 6 * e, {
    stack(dir: dir, spacing: 4 * e, ..l.map(v => wertkasten(v, e)))
    if listen.len() > 0 {
      if l.len() > 0 { v(4 * e, weak: true) }
      stack(dir: ltr, spacing: 5 * e, ..listen.map(v => listenkasten(v, e, ..a)))
    }
  })
}

/// Die Buehne auf Papier, `breite` breit.
#let standbild(zustand, last, figuren, breite, rahmen, lage: (), hintergruende: (), deutsch: true) = {
  let e = breite / BREIT
  let p(x, y) = ((BREIT / 2 + x) * e, (HOCH / 2 - y) * e)
  box(width: breite, height: HOCH * e, clip: true, fill: white, stroke: 1pt + rahmen, radius: 3pt, {
    set text(font: SCHRIFT)
    if hintergruende.len() > 0 {
      let h = hintergruende.at(zustand.hintergrund)
      place(top + left, image(h.daten, format: h.art, width: breite, height: HOCH * e, fit: "cover", alt: h.name))
    }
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
        let (_, fig, k, x, y, dreh, groesse, spiegel, effekt) = s
        kostuem-setzen(figuren.at(fig).kostueme.at(k), (x: x, y: y, dreh: dreh, groesse: groesse, spiegel: spiegel, effekt: effekt), e)
      }
    }
    for f in zustand.figuren.sorted(key: f => -f.ebene) {
      if f.sichtbar { kostuem-setzen(figuren.at(f.von).kostueme.at(f.kostuem), f, e) }
    }
    for (i, f) in zustand.figuren.enumerate() {
      let t = f.at("blase", default: none)
      let frage = if i == 0 { zustand.at("frage", default: none) }
      if t == none { t = frage }
      if t != none and f.sichtbar {
        let k = last.figuren.at(f.von).kostueme.at(f.kostuem)
        blase(t, f.at("denkt", default: false), f, (b: k.b * f.groesse / 200, h: k.h * f.groesse / 200), e)
      }
    }
    let h = zustand.figuren.first()
    let orte = lage.zip((h.x, h.y, h.richtung)).map(((n, z)) => (name: n, farbe: rgb("#4c97ff"),
      anzeige: str(calc.round(z, digits: 1)).replace(".", if lage.last() == "Richtung" { "," } else { "." })))
    werteliste(orte + zustand.variablen.filter(v => v.da), e, listen: zustand.at("listen", default: ()), orte: last.at("orte", default: (:)), laenge: if deutsch { "Länge " } else { "length " })
  })
}

/// Roboter und Gitter auf Papier; das Bild zeichnet die Maschine.
#let robot-standbild(zustand, breite, rahmen) = {
  let e = breite / BREIT
  let w = zustand.welt
  let wert = rgb(ARTEN.robot.wert)
  let satz = ergebnissatz(w)
  box(width: breite, height: HOCH * e, clip: true, fill: white, stroke: 1pt + rahmen, radius: 3pt, {
    set text(font: SCHRIFT)
    place(top + left, image(bytes(w.svg), format: "svg", width: 100%, alt: "Roboter im Gitter"))
    werteliste(dir: ltr, (if w.da { ((name: "trägt", farbe: rgb("#2f7de0"), anzeige: str(w.tasche)),) } else { () })
      + zustand.variablen.filter(v => v.da).map(v => v + (farbe: wert)), e)
    if satz != none {
      place(bottom + center, dy: -6 * e, box(radius: 3 * e, inset: (x: 9 * e, y: 5 * e),
        fill: rgb(if w.ergebnis == "geschafft" { "#2c7a3a" } else if w.gescheitert { "#b3261e" } else { "#56616d" }),
        text(size: 15 * e, fill: white, weight: "medium", satz)))
    }
  })
}

/// Ein Geraet auf Papier. Die Zeichnung ist dieselbe wie im Browser.
#let geraet-standbild(zustand, breite, rahmen, art, ab: false, deutsch: true) = {
  let e = breite / BREIT
  let g = zustand.geraet
  let werte = (AB: if ab { "visible" } else { "hidden" }, T: if g.ton > 0 { "visible" } else { "hidden" }, HZ: str(calc.round(g.ton)) + " Hz")
  for (i, l) in g.led.enumerate() { werte.insert("L" + str(i), str(if l == 0 { 0 } else { .3 + .7 * l * g.hell / 65025 })) }
  for (i, c) in g.rgb.enumerate() {
    werte.insert("C" + str(i), c)
    werte.insert("O" + str(i), str(if c == "#000000" { 0 } else { .3 + .7 * g.rgbhell / 100 }))
  }
  let bild = ARTEN.at(art).bild.replace(regex("\\{(\\w+)\\}"), m => werte.at(m.captures.at(0)))
  box(width: breite, height: HOCH * e, clip: true, fill: white, stroke: 1pt + rahmen, radius: 3pt, {
    set text(font: SCHRIFT)
    place(top + left, image(bytes(bild), format: "svg", width: 100%, alt: ARTEN.at(art).geraet))
    werteliste(zustand.variablen.filter(v => v.da).map(v => v + (farbe: rgb(ARTEN.at(art).wert))), e,
      listen: zustand.at("listen", default: ()), farbe: rgb(ARTEN.at(art).wert), ab: 0, laenge: if deutsch { "Länge " } else { "length " })
  })
}

// ── Alles zusammen ──────────────────────────────────────────────────────────

/// Im `<script>` darf die Zeichenfolge `</` nicht stehen.
#let js(w) = json.encode(w, pretty: false).replace("</", "<\\/").replace("<!--", "<\\!--")

#let SCHRITTE = ("start", "stop", "pause", "resume", "step")

/// The stage as a plain picture, for a worksheet or a slide that needs no run.
///
/// Takes the arguments of `scratch-stage` that describe the program, and a
/// `width`.
#let scratch-still(
  code, language: "en", width: 240pt, figure: "arrow", figure-name: "Figur", x: 0, y: 0, direction: 90, size: 100, visible: true,
  actors: (), variables: (:), local: (), backdrops: (), monitors: auto, still: auto, seed: auto, answers: (), unsupported: "error",
) = context {
  let figuren = (hauptfigur(code, figure, x, y, direction, size, visible, name: figure-name),) + actors
  let bilder = hintergruende-lesen(backdrops)
  let last = nutzlast(figuren, language, variables, monitors, backdrops: bilder, local: local)
  let _ = pruefen(last, language, unsupported)
  standbild(rechne-bild(last, still, seed, answers), last, figuren, width.to-absolute(), luma(70%), hintergruende: bilder,
    deutsch: language.starts-with("de"))
}

/// Was Scratch und Calliope gemeinsam haben: Bloecke, Standbild, Rahmen und
/// die Auftraege. `nutzlast` und `papier` sagen, was sie unterscheidet.
#let aufbau(
  quelle, nutzlast, figuren, papier, language: none, name: none, start: none, steps: (), zoom: (), still: auto, seed: auto, speed: auto,
  lage: false, answers: (), hintergruende: (), height: none, stage-width: auto, gutter: 0pt, max-scale: 100%, unsupported: "error",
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
  // Ein Wert allein gilt vom Aufruf der Folie an.
  let zoom = if type(zoom) == array { zoom } else { ((1, zoom),) }
  for b in zoom {
    assert(type(b) == array and b.len() == 2 and type(b.at(0)) == int and b.at(0) >= 1 and (b.at(1) in (auto, "follow", "stage") or type(b.at(1)) == int
      or type(b.at(1)) == str and b.at(1).match(regex("^\\d+(-\\d+)?$")) != none), message:
      "blockstage: `zoom` are pairs of a step number and what to look at: a script such as 2, blocks such as \"4-9\", \"follow\", \"stage\" for a large stage, or auto for everything."
      + " An example is `((2, 1), (3, \"4-9\"), (4, auto))`, not " + repr(b) + ".")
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
    let art = ARTEN.at(last.art)
    let befund = pruefen(last, language, unsupported)
    let papier = papier(rechne-bild(last, still, seed, answers), last, sw)
    let tempo = if speed != auto { speed } else if (befund.tasten + befund.knoepfe + befund.gesten + befund.fuehler).len() > 0 or befund.maus { "full" } else {
      let e = rechne-bild(last, auto, seed, answers)
      if e.bloecke <= 40 and (not e.lebt or e.at("frage", default: none) != none) { "medium" } else { "full" }
    }

    // Blockst gibt sein SVG nicht heraus, setzt es aber als Bild, und ein Bild
    // verraet seine Quelle. Alles Weitere entsteht darum in dieser Regel.
    show image: it => {
      if it.alt != art.alt or type(it.source) != bytes { return it }
      let teile = (art.umrisse)(it.source)
      let v = verteile(teile, bb / .75pt, h / .75pt, max-scale / 100%)
      let f = .75 * v.f
      let bloecke = teile.zip(v.orte).map(((t, o)) => t.bloecke.map(b => (
        (b.x + o.x) * f + UEBER.pt(), (b.y - t.y + o.y) * f + UEBER.pt(), b.s * f, b.d,
        // Nur bei Blockly und Open Roberta ragen Werte ueber ihren Block hinaus.
        ..if "mass" in b { (..b.mass, b.an) }))).join()
      // Zum Hineinfahren zeichnet der Rahmen die Bloecke selbst; das Bild von
      // Typst bleibt dann fuer Uebersicht und Papier.
      let nah = zoom.any(z => z.at(1) not in ("stage", auto)) or f < .75 * .85 * calc.min(1, max-scale / 100%)
      let anzahl = teile.map(t => t.bloecke.len())
      let ziel(w) = if w == auto { none } else if w in ("follow", "stage") { w } else if type(w) == int {
        assert(w >= 1 and w <= teile.len(), message: "blockstage: `zoom` asks for script " + str(w) + ", but the program has " + str(teile.len()) + ".")
        (anzahl.slice(0, w - 1).sum(default: 0) + 1, anzahl.slice(0, w).sum())
      } else {
        let (von, bis) = (w.split("-").first(), w.split("-").last()).map(int)
        assert(1 <= von and von <= bis and bis <= anzahl.sum(), message:
          "blockstage: `zoom` asks for the blocks " + w + ", but they are numbered from 1 to " + str(anzahl.sum()) + ", from top to bottom.")
        (von, bis)
      }
      let blicke = zoom.map(((n, w)) => ziel(w))
      let passt = bloecke.len() == (art.zaehle)(last.figuren.first().baum)
      let dok = (
        "<!doctype html><meta charset=\"utf-8\"><style>" + stil + "</style><body><script>\nvar DATEN=" + js((
          name: name,
          programm: last,
          kostueme: figuren.map(g => g.kostueme.map(k => "data:" + mime.at(k.art) + ";base64," + base64(k.daten))),
          hintergruende: hintergruende.map(k => "data:" + mime.at(k.art) + ";base64," + base64(k.daten)),
          tasten: befund.tasten, maus: befund.maus,
          saat: if seed == auto { none } else { seed },
          tempo: tempo,
          lage: lage,
          farben: (art.wert, art.marke),
          blicke: blicke,
          texte: if last.art == "robot" { ERGEBNIS },
          geraet: if geraet { (bild: art.bild, abfrage: befund.abfrage, nepo: last.nepo, knoepfe: befund.knoepfe, gesten: befund.gesten,
            fuehler: befund.fuehler.map(n => (n, FUEHLER.keys().position(k => k == n), ..fuehler-von(last.art).at(n).slice(1)))) },
          deutsch: language.starts-with("de"),
          uebersprungen: befund.uebersprungen,
          buehne: (x: (sx + UEBER).pt(), y: UEBER.pt(), b: sw.pt(), h: sh.pt()),
          masstab: f / .75,
          umrisse: if passt { bloecke } else { () },
          ..if nah { (nah: (svg: str(it.source), b: bb.pt(), h: h.pt(), k: calc.max(1, .75 * calc.max(1, max-scale / 100%) / f), f: f,
            teile: teile.zip(v.orte).map(((t, o)) => (o.x * f + UEBER.pt(), o.y * f + UEBER.pt(), t.b, t.h, t.y)))) },
        )) + ",WASM=\"" + wasm-text + "\";\n" + boot + "</script>"
      )
      block(width: platz.width, height: h, spacing: 0pt, {
        for (i, (t, o)) in teile.zip(v.orte).enumerate() {
          let bild = image(ausschnitt(it.source, t), format: "svg",
            width: t.b * f * 1pt, alt: if i == 0 { art.titel + ": " + quelle } else { "" })
          place(top + left, dx: o.x * f * 1pt, dy: o.y * f * 1pt, if nah [#block(bild)<ts-model-still>] else { bild })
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
    block(width: 100%, height: h, spacing: 0pt, (art.setze)(quelle, language))
  })
  // Auf demselben Schritt erst hinsehen, dann laufen lassen.
  for (i, (n, _)) in zoom.enumerate() {
    bridge-job(name, (tu: "blick", nr: i), at: str(n))
    if n > 1 { place(anim(at: n, enter: "none", box(width: 1pt, height: 1pt))) }
  }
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
/// - `variables` gives variables a start value; an array makes it a list.
///   `monitors` names the variables and lists shown on the stage; `auto` shows
///   every one the program sets.
/// - `local` names the variables that every figure and every clone has for
///   itself, Scratch's "for this sprite only".
/// - `backdrops` is one `costume(..)` or a list of them, filling the stage. The
///   first one shows at the start.
/// - `start` is the typstage step on which the program starts by itself. `none`
///   waits for the flag.
/// - `steps` is a list of pairs `(step, command)` for more than that, with the
///   commands `"start"`, `"stop"`, `"pause"`, `"resume"` and `"step"`, which
///   runs a single block. All of them are repeatable when paging back.
/// - `zoom` looks at a part of a long program: a list of pairs `(step, part)`,
///   where a part is the number of a script such as `2`, blocks such as
///   `"4-9"`, counted from top to bottom, `"follow"` to stay with the block that
///   is running, or `auto` for the whole program. `"stage"` covers the slide
///   with the stage, as large as it gets. One part alone holds from the
///   beginning. Blocks that had to shrink can also be clicked to look closer,
///   and the last button below the stage enlarges it.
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
  backdrops: (),
  variables: (:),
  local: (),
  monitors: auto,
  start: none,
  steps: (),
  zoom: (),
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
  let bilder = hintergruende-lesen(backdrops)
  aufbau(
    quelltext(code), () => nutzlast(figuren, language, variables, monitors, backdrops: bilder, local: local), figuren,
    (z, last, b) => standbild(z, last, figuren, b, luma(70%), lage: lagetext(position, language), hintergruende: bilder,
      deutsch: language.starts-with("de")),
    hintergruende: bilder,
    language: language, name: name, start: start, steps: steps, zoom: zoom, still: still, seed: seed, speed: speed, lage: position,
    answers: answers, height: height, stage-width: stage-width, gutter: gutter, max-scale: max-scale, unsupported: unsupported,
  )
}

/// A stage out of a Scratch project as a plain picture. Takes the arguments of
/// `sb3-stage` that describe the program, and a `width`.
#let sb3-still(
  project, sprite: auto, scripts: auto, language: "en", width: 240pt, variables: (:), monitors: auto, still: auto, seed: auto, answers: (),
  unsupported: auto,
) = context {
  let p = projekt(project, sprite, scripts, language, unsupported)
  let last = projekt-nutzlast(p, language, variables, monitors)
  let _ = pruefen(last, language, unsupported)
  standbild(rechne-bild(last, still, seed, answers), last, p.figuren, width.to-absolute(), luma(70%), hintergruende: p.hintergruende,
    deutsch: language.starts-with("de"))
}

/// A Scratch project that runs on the slide: scripts of one sprite on the left,
/// the whole project on the stage.
///
/// - `project` is the file saved from Scratch, `read("game.sb3", encoding: none)`.
/// - `sprite` names the sprite whose scripts are shown, or `"Stage"`; `auto`
///   takes the first one that has any.
/// - `scripts` picks some of them by number, such as `1` or `(1, 3)`. The other
///   scripts and all other sprites run as well, they are just not shown.
/// - `variables` replaces start values of the project. `monitors: auto` shows
///   what the project shows.
/// - `unsupported: auto` leaves out sounds, volume and the drag mode, which the
///   stage does not have, and stops at any other block it cannot run. `"error"`
///   names the sounds too, `"skip"` leaves everything out.
///
/// Everything else is as in `scratch-stage`.
#let sb3-stage(
  project, sprite: auto, scripts: auto, language: "en", name: "scratch", variables: (:), monitors: auto, start: none, steps: (), zoom: (), still: auto,
  seed: auto, speed: auto, position: false, answers: (), height: 330pt, stage-width: auto, gutter: 18pt, max-scale: 100%, unsupported: auto,
) = {
  assert(seed == auto or type(seed) == int and seed >= 0, message:
    "blockstage: `seed` is a whole number from 0 on, or auto, not " + repr(seed) + ".")
  let p = projekt(project, sprite, scripts, language, unsupported)
  aufbau(
    p.figuren.first().code, () => projekt-nutzlast(p, language, variables, monitors), p.figuren,
    (z, last, b) => standbild(z, last, p.figuren, b, luma(70%), lage: lagetext(position, language), hintergruende: p.hintergruende,
      deutsch: language.starts-with("de")),
    hintergruende: p.hintergruende,
    language: language, name: name, start: start, steps: steps, zoom: zoom, still: still, seed: seed, speed: speed, lage: position,
    answers: answers, height: height, stage-width: stage-width, gutter: gutter, max-scale: max-scale, unsupported: unsupported,
  )
}

/// Zeichnet die Platine auch einen Knopf A+B?
#let hat-ab(befund) = "ab" in befund.knoepfe

/// The device as a plain picture: `calliope-still`, `microbit-still` and
/// `roberta-still`. Takes the arguments of the stage that describe the program,
/// a `width`, and `press`, the inputs that come before the picture.
#let geraet-still(
  art, code, language: "en", width: 240pt, variables: (:), monitors: auto, sensors: (:), press: (), still: auto, seed: auto, unsupported: "error",
) = context {
  let last = geraet-nutzlast(code, language, variables, monitors, sensors, art: art)
  let b = pruefen(last, language, unsupported)
  geraet-standbild(rechne-bild(last + (druecke: druecke(press)), still, seed, ()), width.to-absolute(), luma(70%), art, ab: hat-ab(b), deutsch: language.starts-with("de"))
}
#let calliope-still = geraet-still.with("calliope")
#let microbit-still = geraet-still.with("microbit")
#let roberta-still = geraet-still.with("nepo", language: "de")

/// A program that runs on the slide on a device with working buttons and
/// sensors: its blocks on the left, the device on the right.
///
/// `calliope-stage` and `microbit-stage` take MakeCode text as Blockst's
/// `makecode` reads it, `roberta-stage` takes Open Roberta's for the Calliope
/// mini as `nepo` reads it. `sensors` gives sensors another start value, such as
/// `(temperature: 30, light: 10)`; `x`, `y` and `z` are the acceleration.
/// Every sensor the program reads gets a slider. `press` are the inputs before
/// the picture on paper, see `calliope-result`. All other arguments are those of
/// `scratch-stage`.
#let geraet-stage(
  art,
  code,
  language: "en",
  name: auto,
  variables: (:),
  monitors: auto,
  sensors: (:),
  press: (),
  start: none,
  steps: (),
  zoom: (),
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
    quelltext(code), () => geraet-nutzlast(code, language, variables, monitors, sensors, art: art) + (druecke: druecke(press)), (),
    (z, last, b) => geraet-standbild(z, b, luma(70%), art, ab: hat-ab(pruefen(last, language, unsupported)), deutsch: language.starts-with("de")),
    language: language, name: if name == auto { art } else { name }, start: start, steps: steps, zoom: zoom, still: still, seed: seed, speed: speed,
    height: height, stage-width: stage-width, gutter: gutter, max-scale: max-scale, unsupported: unsupported,
  )
}
#let calliope-stage = geraet-stage.with("calliope")
#let microbit-stage = geraet-stage.with("microbit")
#let roberta-stage = geraet-stage.with("nepo", language: "de", max-scale: 160%)

// ── Jugendwettbewerb Informatik ─────────────────────────────────────────────

#let feld-pruefen(field) = assert(type(field) in (str, array) or type(field) == content and field.func() == raw, message:
  "blockstage: `field` is the plan of the grid, a raw block with one line per row such as `>..Z`, not " + str(type(field)) + ".")

/// The grid with the robot as a plain picture.
#let robot-still(code, field: none, commands: (:), width: 240pt, variables: (:), monitors: auto, still: auto, seed: auto, unsupported: "error") = context {
  feld-pruefen(field)
  let last = jwinf-nutzlast(code, field, commands, 1, (), variables, monitors)
  let _ = pruefen(last, "de", unsupported)
  robot-standbild(rechne-bild(last, still, seed, ()), width.to-absolute(), luma(70%))
}

/// A robot in a grid, programmed with the blocks of the Jugendwettbewerb
/// Informatik (Blockst's `blockly` with the profile `jwinf`, German).
///
/// - `field` is the plan, one character per cell: `.` empty, `#` obstacle,
///   `>` `v` `<` `^` the robot and where it looks, `Z` goal, `o` object, `B`
///   container, `K` box to push, `x` place for a box, `*` a box on its place,
///   `0` to `9` a number, `T` an empty board to write on. What the program has to
///   achieve follows from it, and the stage says at the end whether it did.
/// - `commands` tells what a block of a particular task means, for example
///   `("hüpfe weiter": "forward", "auf Muschel": "on-object")`. »hebe … auf«,
///   »sammle … ein«, »nimm …«, »lege … ab« and »schiebe …« are understood as is.
///
/// All other arguments are those of `scratch-stage`.
#let robot-stage(
  code, field: none, commands: (:), name: "robot", variables: (:), monitors: auto, start: none, steps: (), zoom: (), still: auto, seed: auto,
  speed: auto, height: 330pt, stage-width: auto, gutter: 18pt, max-scale: 160%, unsupported: "error",
) = {
  feld-pruefen(field)
  aufbau(
    quelltext(code), () => jwinf-nutzlast(code, field, commands, 1, (), variables, monitors), (),
    (z, last, b) => robot-standbild(z, b, luma(70%)),
    language: "de", name: name, start: start, steps: steps, zoom: zoom, still: still, seed: seed, speed: speed,
    height: height, stage-width: stage-width, gutter: gutter, max-scale: max-scale, unsupported: unsupported,
  )
}

#let faerbe(z, art) = z + (variablen: z.variablen.map(v => v + (farbe: rgb(ARTEN.at(art).wert))))

/// The turtle's drawing as a plain picture.
#let turtle-still(
  code, width: 240pt, figure: "turtle", x: 0, y: 0, direction: 0, size: 100, step: 1, variables: (:), monitors: auto, still: auto, seed: auto,
  unsupported: "error",
) = context {
  let figuren = (hauptfigur(none, figure, x, y, direction, size, true),)
  let last = jwinf-nutzlast(code, none, (:), step, figuren, variables, monitors)
  let _ = pruefen(last, "de", unsupported)
  standbild(faerbe(rechne-bild(last, still, seed, ()), "turtle"), last, figuren, width.to-absolute(), luma(70%))
}

/// The turtle of the Jugendwettbewerb Informatik (profile `jwinf-turtle`,
/// German). It starts in the middle, looks up, and its pen is down.
///
/// `step` is the length of one step in stage units; the stage is 480 wide and
/// 360 high. `position: true` shows x, y and direction. All other arguments are
/// those of `scratch-stage`.
#let turtle-stage(
  code, name: "turtle", figure: "turtle", x: 0, y: 0, direction: 0, size: 100, step: 1, variables: (:), monitors: auto, start: none, steps: (), zoom: (),
  still: auto, seed: auto, speed: auto, position: false, height: 330pt, stage-width: auto, gutter: 18pt, max-scale: 160%, unsupported: "error",
) = {
  let figuren = (hauptfigur(none, figure, x, y, direction, size, true),)
  aufbau(
    quelltext(code), () => jwinf-nutzlast(code, none, (:), step, figuren, variables, monitors), figuren,
    (z, last, b) => standbild(faerbe(z, "turtle"), last, figuren, b, luma(70%), lage: lagetext(position, "de")),
    language: "de", name: name, start: start, steps: steps, zoom: zoom, still: still, seed: seed, speed: speed, lage: position,
    height: height, stage-width: stage-width, gutter: gutter, max-scale: max-scale, unsupported: unsupported,
  )
}
