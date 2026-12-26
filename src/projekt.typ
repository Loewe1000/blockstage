// Scratch-Projekte: aus der Datei .sb3 werden Figuren mit Kostuemen,
// Startwerten und Skripten, wie `scratch-stage` sie von Hand bekommt.

#import "@preview/blockst:0.4.1": sb3, scratch-parse
#import "figuren.typ": art-von, hintergruende-lesen

#let bilder = plugin("../assets/bilder.wasm")
#let maschine = plugin("../assets/maschine.wasm")
#let datei(daten, name) = bilder.aus_zip(daten, bytes(name))

#let LEER = bytes("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"2\" height=\"2\" viewBox=\"0 0 2 2\"></svg>")
#let mime = (svg: "image/svg+xml", png: "image/png", jpg: "image/jpeg", gif: "image/gif", webp: "image/webp")

/// Natuerliche Breite und Hoehe eines Bildes, wie der Aufloeser sie sieht.
#let groesse(daten) = {
  let m = bilder.maske(daten, bytes(""))
  (float.from-bytes(m.slice(0, 4)), float.from-bytes(m.slice(4, 8)))
}

#let kostuem(daten, k) = {
  let d = datei(daten, k.at("md5ext", default: k.assetId + "." + k.dataFormat))
  let (b, h) = groesse(d)
  let res = k.at("bitmapResolution", default: 1)
  // Ein leer gelassenes Kostuem hat keine Groesse, und kein Bild vertraegt das.
  if b <= 0 or h <= 0 { return (daten: LEER, art: "svg", breite: 2, rund: false, genau: true, name: k.name) }
  (daten: d, art: art-von(d), breite: b / res, rund: false, genau: true, name: k.name,
    mx: (b / 2 - k.rotationCenterX) / res, my: (k.rotationCenterY - h / 2) / res)
}

/// Ein Buehnenbild liegt mit seinem Drehpunkt in der Mitte und fuellt die
/// Buehne nicht unbedingt. Passt es nicht genau, kommt es in ein Bild, das passt.
#let buehnenbild(daten, k) = {
  let d = datei(daten, k.at("md5ext", default: k.assetId + "." + k.dataFormat))
  let (b, h) = groesse(d)
  let res = k.at("bitmapResolution", default: 1)
  let (b, h, cx, cy) = (b / res, h / res, k.rotationCenterX / res, k.rotationCenterY / res)
  if b <= 0 or h <= 0 { return (daten: LEER, art: "svg", breite: 480, rund: false, name: k.name) }
  if calc.abs(b - 480) < 1 and calc.abs(h - 360) < 1 and calc.abs(cx - 240) < 1 and calc.abs(cy - 180) < 1 {
    return (daten: d, art: art-von(d), breite: 480, rund: false, name: k.name)
  }
  let z = n => str(calc.round(n, digits: 3)).replace("−", "-")
  (daten: bytes("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"480\" height=\"360\" viewBox=\"0 0 480 360\"><image x=\""
    + z(240 - cx) + "\" y=\"" + z(180 - cy) + "\" width=\"" + z(b) + "\" height=\"" + z(h) + "\" xlink:href=\"data:" + mime.at(art-von(d))
    + ";base64," + str(maschine.als_base64(d)) + "\"/></svg>"), art: "svg", breite: 480, rund: false, name: k.name)
}

#let lies(project) = {
  assert(type(project) == bytes, message:
    "blockstage: a Scratch project comes in as bytes. Write `read(\"game.sb3\", encoding: none)`, not " + repr(type(project)) + ".")
  json(datei(project, ""))
}

#let waehle(ziele, sprite, sonst) = {
  if sprite == auto { return sonst }
  let i = ziele.position(t => lower(t.name) == lower(sprite) or t.isStage and lower(sprite) in ("stage", "bühne"))
  assert(i != none, message: "blockstage: the project has no sprite \"" + sprite + "\". It has: " + ziele.map(t => t.name).join(", ") + ".")
  i
}

/// The costumes of a sprite, for `figure:`.
///
/// `project` is a Scratch project (`.sb3`) or a single sprite (`.sprite3`) as
/// `read("cat.sprite3", encoding: none)` returns it. `sprite` picks one by its
/// name, `auto` takes the first. The costume the sprite wears in the project
/// comes first.
#let sb3-figure(project, sprite: auto) = {
  let j = lies(project)
  let ziele = j.at("targets", default: (j + (isStage: false),)).filter(t => not t.isStage)
  assert(ziele.len() > 0, message: "blockstage: the project has no sprites.")
  let t = ziele.at(waehle(ziele, sprite, 0))
  let k = t.costumes.map(kostuem.with(project))
  let i = calc.min(t.at("currentCostume", default: 0), k.len() - 1)
  k.slice(i) + k.slice(0, i)
}

/// Alles, was die Buehne von einem Projekt braucht: Figuren (die gezeigte
/// zuerst), Buehnenbilder, Startwerte, Anzeigen.
#let projekt(project, sprite, scripts, language, unsupported) = {
  let j = lies(project)
  assert("targets" in j, message: "blockstage: this is a single sprite. `sb3-stage` takes a whole project (.sb3); for a sprite there is `sb3-figure`.")
  let katalog = sb3.sb3-scripts-catalog(project, language: language)
  // Nur was mit einem Kopfblock beginnt, laeuft; loses Gepuzzel bleibt weg.
  let ziele = j.targets.map(t => {
    let k = katalog.find(k => k.target_name == t.name and k.is_stage == t.isStage)
    let s = if k == none { () } else { k.scripts }
    let s = s.map(s => {
      let z = s.parsed_text.split("\n")
      (nr: s.local_number, text: z.filter(z => not z.trim().starts-with("//")).join("\n", default: ""),
        fremd: z.filter(z => z.trim().starts-with("// ") and "opcode" in z).map(z => z.split(":").last().trim()))
    }).filter(s => s.text.trim() != "" and scratch-parse(s.text, language: language).first().shape.contains("hat"))
    t + (skripte: s)
  })
  let haupt = waehle(ziele, sprite, {
    let i = ziele.position(t => not t.isStage and t.skripte.len() > 0)
    if i == none { calc.max(0, ..ziele.enumerate().filter(((_, t)) => t.skripte.len() > 0).map(((i, _)) => i)) } else { i }
  })
  let h = ziele.at(haupt)
  assert(h.skripte.len() > 0, message: "blockstage: \"" + h.name + "\" has no scripts to show. These have: "
    + ziele.filter(t => t.skripte.len() > 0).map(t => t.name).join(", ", default: "none") + ".")
  let gezeigt = if scripts == auto { h.skripte.map(s => s.nr) } else if type(scripts) == int { (scripts,) } else { scripts }
  for n in gezeigt {
    assert(h.skripte.any(s => s.nr == n), message: "blockstage: \"" + h.name + "\" has no script " + repr(n) + ". `scripts` picks from:\n"
      + h.skripte.map(s => "  " + str(s.nr) + ": " + s.text.split("\n").first()).join("\n"))
  }
  let fremd = ziele.map(t => t.skripte.map(s => s.fremd).flatten()).flatten().dedup()
  assert(unsupported == "skip" or fremd.len() == 0, message:
    "blockstage: the project uses blocks that Blockst does not know: " + fremd.join(", ") + ". `unsupported: \"skip\"` leaves them out.")
  let text(l) = l.map(s => s.text).join("\n\n", default: "")
  let werte(t) = t.at("variables", default: (:)).values().map(v => (v.at(0), v.at(1))).to-dict()
  let listen(t) = t.at("lists", default: (:)).values().map(v => (v.at(0), v.at(1))).to-dict()
  let figur(t, zeigt) = {
    let da = if zeigt { gezeigt.map(n => t.skripte.find(s => s.nr == n)) } else { t.skripte }
    let rest = if zeigt { t.skripte.filter(s => s.nr not in gezeigt) } else { () }
    (
      name: t.name, code: text(da), rest: text(rest), buehne: t.isStage,
      kostueme: if t.isStage { () } else { t.costumes.map(kostuem.with(project)) },
      kostuem: if t.isStage { 0 } else { t.currentCostume }, ebene: t.at("layerOrder", default: 0),
      x: t.at("x", default: 0), y: t.at("y", default: 0), richtung: t.at("direction", default: 90), groesse: t.at("size", default: 100),
      sichtbar: not t.isStage and t.at("visible", default: true),
      dreh: ("left-right": "links-rechts", "don't rotate": "fest").at(t.at("rotationStyle", default: "all around"), default: "rundum"),
      werte: if t.isStage { (:) } else { werte(t) },
    )
  }
  let andere = ziele.enumerate().filter(((i, t)) => i != haupt and not (t.isStage and t.skripte.len() == 0)).map(((_, t)) => t)
  let reihe = (h,) + andere
  let buehne = j.targets.find(t => t.isStage)
  let sprites = j.targets.filter(t => not t.isStage)
  let da = j.at("monitors", default: ()).filter(m => m.visible and m.opcode in ("data_variable", "data_listcontents"))
  let name(m) = m.params.at("VARIABLE", default: m.params.at("LIST", default: ""))
  (
    figuren: (figur(h, true),) + andere.map(t => figur(t, false)),
    hintergruende: buehne.costumes.map(buehnenbild.with(project)),
    hintergrund: buehne.currentCostume,
    variablen: sprites.map(t => werte(t) + listen(t)).join(default: (:)) + werte(buehne) + listen(buehne),
    eigen: sprites.map(t => werte(t).keys()).flatten().dedup(),
    anzeige: da.map(name).dedup(),
    von: da.filter(m => m.at("spriteName", default: none) != none).map(m => (name(m), reihe.position(t => t.name == m.spriteName))).filter(((_, i)) => i != none).to-dict(),
    orte: da.map(m => (name(m), (x: m.at("x", default: none), y: m.at("y", default: none), gross: m.at("mode", default: "") == "large")))
      .filter(((_, o)) => o.x != none and o.y != none).to-dict(),
    fremd: fremd,
  )
}
