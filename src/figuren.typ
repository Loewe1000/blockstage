// Figuren: ein Bild, seine Groesse in Schritten und wie es sich beruehren
// laesst. Alle mitgelieferten zeigen nach rechts, das ist in Scratch 90 Grad.

#let svg(b, h, inhalt) = (
  "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"" + str(b * 4) + "\" height=\"" + str(h * 4)
    + "\" viewBox=\"0 0 " + str(b) + " " + str(h) + "\">" + inhalt + "</svg>"
)

/// Um was fuer ein Bild es sich handelt, sagen seine ersten Bytes.
#let art-von(daten) = {
  let kopf = array(daten.slice(0, calc.min(12, daten.len())))
  if kopf.slice(0, 2) == (0x89, 0x50) { "png" } else if kopf.slice(0, 2) == (0xff, 0xd8) { "jpg" } else if kopf.slice(0, 3) == (0x47, 0x49, 0x46) { "gif" } else if kopf.slice(0, 4) == (0x52, 0x49, 0x46, 0x46) { "webp" } else { "svg" }
}

/// A costume: a picture, its width in stage units, and its shape for touching.
///
/// `source` is what `read` returns: the text of an SVG, or the bytes of a PNG,
/// JPEG, GIF, WebP or SVG (`read("ship.png", encoding: none)`). The figure
/// should face right.
#let costume(source, width: 48, round: false, name: none) = {
  assert(type(source) in (str, bytes), message:
    "blockstage: costume() takes the file itself, not " + str(type(source))
    + ". Write `costume(read(\"figure.svg\"))` or `costume(read(\"figure.png\", encoding: none))`.")
  if type(source) == str and not source.contains("<svg") {
    panic("blockstage: costume(\"" + source + "\") is no SVG text. For a file, write `costume(read(\"…\"))`; "
      + "for a built-in one, pass `costumes." + source + "` or just its name to `figure`.")
  }
  let daten = if type(source) == str { bytes(source) } else { source }
  (daten: daten, art: art-von(daten), breite: width, rund: round, name: name)
}

/// The built-in costumes: `arrow`, `beetle`, `beetle2`, `ball`, `paddle`, `box`,
/// `turtle`.
#let costumes = (
  arrow: costume(name: "arrow", width: 36, svg(36, 30,
    "<path d=\"M3 3 L34 15 L3 27 L10 15 Z\" fill=\"#2f6db5\" stroke=\"#173a63\" stroke-width=\"2\" stroke-linejoin=\"round\"/>")),
  // Von oben gesehen; die beiden Fassungen unterscheiden sich in den Beinen.
  ..range(2).map(i => {
    let v = if i == 0 { 3 } else { -3 }
    let bein(x, d) = ("<path d=\"M" + str(x) + " 20 L" + str(x + d) + " 4 M" + str(x) + " 20 L" + str(x - d) + " 36\"/>")
    (if i == 0 { "beetle" } else { "beetle2" }, costume(name: if i == 0 { "beetle" } else { "beetle2" }, width: 52, svg(52, 40,
      "<g stroke=\"#26323f\" stroke-width=\"2.4\" stroke-linecap=\"round\" fill=\"none\">"
        + bein(14, v) + bein(23, -v) + bein(32, v) + "<path d=\"M42 16 L49 11 M42 24 L49 29\"/></g>"
        + "<circle cx=\"40\" cy=\"20\" r=\"6.5\" fill=\"#26323f\"/>"
        + "<ellipse cx=\"22\" cy=\"20\" rx=\"17\" ry=\"12.5\" fill=\"#2f8f83\" stroke=\"#1b5b53\" stroke-width=\"2\"/>"
        + "<path d=\"M5 20 H39\" stroke=\"#1b5b53\" stroke-width=\"1.6\"/>")))
  }).to-dict(),
  ball: costume(name: "ball", width: 28, round: true, svg(28, 28,
    "<circle cx=\"14\" cy=\"14\" r=\"12.6\" fill=\"#d9822b\" stroke=\"#8a4d12\" stroke-width=\"2\"/>")),
  paddle: costume(name: "paddle", width: 84, svg(84, 14,
    "<rect x=\"1\" y=\"1\" width=\"82\" height=\"12\" rx=\"5\" fill=\"#3f5873\" stroke=\"#22364a\" stroke-width=\"2\"/>")),
  turtle: costume(name: "turtle", width: 40, svg(40, 32,
    "<g fill=\"#6d9a4c\" stroke=\"#33502a\" stroke-width=\"1.6\"><ellipse cx=\"34\" cy=\"16\" rx=\"5\" ry=\"4.2\"/>"
      + "<ellipse cx=\"26\" cy=\"5\" rx=\"5\" ry=\"3\" transform=\"rotate(-35 26 5)\"/><ellipse cx=\"26\" cy=\"27\" rx=\"5\" ry=\"3\" transform=\"rotate(35 26 27)\"/>"
      + "<ellipse cx=\"8\" cy=\"6.5\" rx=\"4.4\" ry=\"2.8\" transform=\"rotate(35 8 6.5)\"/><ellipse cx=\"8\" cy=\"25.5\" rx=\"4.4\" ry=\"2.8\" transform=\"rotate(-35 8 25.5)\"/></g>"
      + "<ellipse cx=\"17\" cy=\"16\" rx=\"13.5\" ry=\"11\" fill=\"#8a7a45\" stroke=\"#4d4220\" stroke-width=\"1.8\"/>"
      + "<path d=\"M12 10.5H22L26 16 22 21.5H12L8 16Z\" fill=\"#a7965c\" stroke=\"#4d4220\" stroke-width=\"1.4\"/>")),
  box: costume(name: "box", width: 36, svg(36, 36,
    "<rect x=\"1.5\" y=\"1.5\" width=\"33\" height=\"33\" rx=\"3\" fill=\"#8b6fb0\" stroke=\"#54407a\" stroke-width=\"2\"/>")),
)

#let ist-kostuem(k) = type(k) == dictionary and "daten" in k

/// Was als `figure` angegeben werden darf, auf eine Liste von Kostuemen.
#let kostueme-lesen(f) = {
  let l = if type(f) == array { f } else { (f,) }
  l.enumerate().map(((i, k)) => {
    let k = if type(k) == str {
      assert(k in costumes, message:
        "blockstage: there is no built-in figure \"" + k + "\". There are: " + costumes.keys().join(", ")
        + ". For a file of your own, write `costume(read(\"…\"))`.")
      costumes.at(k)
    } else {
      assert(ist-kostuem(k), message:
        "blockstage: `figure` takes a name, a costume(…) or a list of them, not " + str(type(k)) + ".")
      k
    }
    if k.name == none { k.name = "Kostüm" + str(i + 1) }
    k
  })
}

/// Was als `backdrops` angegeben werden darf: eines oder mehrere.
#let hintergruende-lesen(b) = {
  let l = if type(b) == array { b } else { (b,) }
  l.enumerate().map(((i, h)) => {
    assert(ist-kostuem(h), message:
      "blockstage: `backdrops` takes `costume(read(\"forest.svg\"), name: \"forest\")` or a list of them, not " + repr(type(h)) + ".")
    h + (name: if h.name == none { "Bühnenbild" + str(i + 1) } else { h.name })
  })
}

/// A figure on the stage besides the one whose blocks are shown.
///
/// `code` is Scratch text like the main program's, or `none` for a figure that
/// just stands there. The main program reaches it by its `name`, for example
/// in `<wird [Ball v] berührt?>`.
#let actor(
  name,
  code: none,
  figure: "ball",
  x: 0,
  y: 0,
  direction: 90,
  size: 100,
  visible: true,
  rotation: "all around",
) = {
  let dreh = ("all around": "rundum", "left-right": "links-rechts", "don't rotate": "fest")
  assert(rotation in dreh, message:
    "blockstage: `rotation` is one of " + dreh.keys().map(repr).join(", ") + ", not " + repr(rotation) + ".")
  (name: name, code: code, kostueme: kostueme-lesen(figure), x: x, y: y, richtung: direction,
    groesse: size, sichtbar: visible, dreh: dreh.at(rotation))
}
