// Die Buehne im Rahmen. Vor diesem Text stehen DATEN (Programm, Bilder,
// Umrisse, Masse) und WASM, die Maschine als Base64.
//
// Der Lauf ist eine Funktion von Startwert, Eingaben und der Zahl der
// Teilschritte. Darauf beruht alles, was hier ueber zwei Fenster steht: Das
// Pult schickt diese drei Dinge, der Saal rechnet sie nach.
(function () {
"use strict";
var B = 480, H = 360, TAKT = 1000 / 30, GNADE = 1500;
// Wie lange ein Block zu sehen ist. Bei "full" zaehlen Bilder statt Bloecke.
var DAUER = { slow: 1600, medium: 800 };
var DE = DATEN.deutsch, E = DATEN.buehne.b / B;
function wort(de, en) { return DE ? de : en; }
function neu(n, a, e) {
  var x = document.createElement(n);
  for (var k in a) if (k === "text") x.textContent = a[k]; else x.setAttribute(k, a[k]);
  if (e) e.appendChild(x);
  return x;
}

// Weicht das Farbschema der Seite ab (das Pult ist dunkel), malt der Browser
// einen Rahmen deckend statt durchsichtig, und die Bloecke darunter waeren weg.
try { frameElement.style.colorScheme = "light"; } catch (x) {}

// typstage reicht die Maus des Pults als nachgebaute Ereignisse in den Saal.
// Der Saal bekommt aber schon den Stand vom Pult; beides zusammen waere doppelt.
var PULT = false;
try { PULT = parent.location.hash === "#speaker"; } catch (x) {}
if (!PULT) ["pointerdown", "pointermove", "pointerup", "mousedown", "mouseup", "click"].forEach(function (t) {
  addEventListener(t, function (e) { if (!e.isTrusted) { e.stopImmediatePropagation(); e.preventDefault(); } }, true);
});
// Am Pult liegt vor der Folie der Stift, bis jemand den Zeiger waehlt.
function verdeckt() {
  if (!PULT) return false;
  try {
    var r = frameElement.getBoundingClientRect();
    return parent.document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2) !== frameElement;
  } catch (x) { return false; }
}

// ── Aufbau ────────────────────────────────────────────────────────────────
var NS = "http://www.w3.org/2000/svg";
// Zum Hineinfahren liegen die Bloecke im Rahmen, sonst unter ihm im Bild der Folie.
var NAH = DATEN.nah, sicht = neu("div", { id: "sicht" }, document.body), tafel = neu("div", { id: "tafel" }, sicht);
if (NAH) {
  sicht.className = "nah";
  sicht.style.width = NAH.b + 10 + "px"; sicht.style.height = NAH.h + 10 + "px";
  NAH.teile.forEach(function (t) {
    var b = neu("img", { alt: "", draggable: "false" }, tafel);
    b.style.cssText = "left:" + t[0] + "px;top:" + t[1] + "px;width:" + t[2] * NAH.f + "px;height:" + t[3] * NAH.f + "px";
    b.src = "data:image/svg+xml," + encodeURIComponent(NAH.svg.replace(/^(\s*<svg[^>]*?) width="[^"]*" height="[^"]*"\s*viewBox="[^"]*"/,
      function (_, a) { return a + ' width="' + t[2] + '" height="' + t[3] + '" viewBox="0 ' + t[4] + " " + t[2] + " " + t[3] + '"'; }));
  });
}
var marken = tafel.appendChild(document.createElementNS(NS, "svg"));
marken.id = "marken";
// Die Umrandung ist so dick wie es zur Groesse der Bloecke passt.
marken.style.setProperty("--dick", Math.max(.4, Math.min(1.2, DATEN.masstab)));
var buehne = neu("div", { id: "buehne" }, document.body);
buehne.style.cssText = "left:" + DATEN.buehne.x + "px;top:" + DATEN.buehne.y + "px;width:" + DATEN.buehne.b + "px;height:" + DATEN.buehne.h
  + "px;font-size:" + 16 * E + "px";
function leinwand() { var c = neu("canvas", {}, buehne); return { el: c, x: c.getContext("2d") }; }
var spurbild = leinwand(), figurbild = leinwand();
var blasen = neu("div", {}, buehne), anzeigen = neu("div", { id: "anzeigen" }, buehne);
var werte = neu("div", { id: "werte" }, anzeigen), listen = neu("div", { id: "listen" }, anzeigen);
anzeigen.style.cssText = "left:" + 6 * E + "px;top:" + 6 * E + "px;font-size:" + 15 * E + "px";
var frage = neu("div", { id: "frage", hidden: "" }, buehne);
var feld = neu("input", { type: "text", autocomplete: "off", "aria-label": wort("Antwort", "Answer") }, frage);
neu("button", { type: "button", text: "OK" }, frage).addEventListener("click", antworte);

var hinweis = neu("div", { id: "hinweis", hidden: "" }, buehne);
if (DATEN.maus) buehne.style.touchAction = "none";
if (DATEN.uebersprungen.length) buehne.title = DATEN.uebersprungen.join("\n");

document.documentElement.style.setProperty("--wert", DATEN.farben[0]);
document.documentElement.style.setProperty("--marke", DATEN.farben[1]);
document.documentElement.style.setProperty("--liste", DATEN.geraet ? DATEN.farben[0] : "#d9581f");

// ── Das Gitter des Roboters ───────────────────────────────────────────────
var T = DATEN.texte, gitter = null, ergebnis = null;
if (T) {
  document.body.className = "gitter";
  gitter = buehne.insertBefore(document.createElementNS(NS, "svg"), blasen);
  gitter.setAttribute("viewBox", "0 0 " + B + " " + H);
  gitter.innerHTML = "<g><g></g><g></g><g></g></g>";
  ergebnis = neu("div", { id: "ergebnis", hidden: "" }, buehne);
  ergebnis.style.fontSize = 15 * E + "px";
}
var altBoden = "", altWinkel = 0, altN = -1;
function maleGitter() {
  var w = S.welt, g = gitter.firstElementChild, k = g.children, c = w.lage[2] / 40;
  g.setAttribute("transform", "translate(" + w.lage[0] + " " + w.lage[1] + ") scale(" + c + ")");
  if (w.boden !== altBoden) { altBoden = w.boden; k[0].innerHTML = w.boden; }
  if (k[1].children.length !== w.kisten.length) k[1].innerHTML = w.kisten.map(function () { return "<g>" + w.kiste + "</g>"; }).join("");
  if (!k[2].firstChild) k[2].innerHTML = w.figur;
  // Vorwaerts sieht man jeden Zug, zurueck und an den Anfang geht es sofort.
  gitter.classList.toggle("ruckt", S.n < altN || altN < 0);
  altN = S.n;
  w.kisten.forEach(function (o, i) { k[1].children[i].style.transform = "translate(" + (o[0] * 40 + 20) + "px," + (o[1] * 40 + 20) + "px)"; });
  // Immer den kurzen Weg drehen.
  altWinkel += ((w.robo[2] * 90 - altWinkel) % 360 + 540) % 360 - 180;
  k[2].style.transform = "translate(" + (w.robo[0] * 40 + 20) + "px," + (w.robo[1] * 40 + 20) + "px) rotate(" + altWinkel + "deg)";
  var t = w.ergebnis ? T[w.ergebnis] : "";
  if (Array.isArray(t)) t = t[Math.min(w.rest, 2) - 1].replace("{n}", w.rest);
  ergebnis.hidden = !t; ergebnis.textContent = t;
  ergebnis.className = w.ergebnis === "geschafft" ? "gut" : w.gescheitert ? "schlecht" : "";
}

// ── Der Calliope ──────────────────────────────────────────────────────────
// Statt der Figuren liegt seine Zeichnung auf der Buehne. Fuehler und
// Bewegungen, die das Programm benutzt, stehen als Regler und Knoepfe darunter.
var G = DATEN.geraet, teile = {}, regler = [], FW = [], zieht = false;
if (G) baueGeraet();
function baueGeraet() {
  document.body.className = "geraet";
  FW = Object.keys(DATEN.programm.fuehler).map(function (k) { return DATEN.programm.fuehler[k]; });
  var unten = G.gesten.length + G.fuehler.length, hoch = unten ? 312 : H;
  var platte = neu("div", { id: "platte" }, buehne);
  platte.style.height = hoch / H * 100 + "%";
  platte.innerHTML = G.bild.replace(/\{\w+\}/g, "0");
  [].forEach.call(platte.querySelectorAll("[id]"), function (e) { teile[e.id] = e; });
  var svg = platte.firstElementChild;
  svg.removeAttribute("width"); svg.removeAttribute("height");
  teile.svg = svg;
  if (teile.logo) teile.logo.classList.add("logo");
  teile.ab.setAttribute("visibility", G.knoepfe.indexOf("ab") >= 0 ? "visible" : "hidden");
  G.knoepfe.forEach(function (n) {
    var k = teile[n];
    k.classList.add("frei"); k.setAttribute("role", "button"); k.setAttribute("data-knopf", n);
    k.setAttribute("aria-label", wort("Knopf ", "Button ") + (n === "ab" ? "A+B" : n === "logo" ? "Logo" : n.toUpperCase()));
    k.addEventListener("pointerdown", function (e) {
      e.preventDefault();
      try { k.setPointerCapture(e.pointerId); } catch (x) {}
      druecke(n);
    });
    ["pointerup", "pointercancel"].forEach(function (t) { k.addEventListener(t, function () { lasse(n); }); });
  });
  if (!unten) return;
  var fuss = neu("div", { id: "fuss" }, buehne);
  fuss.style.fontSize = 14 * E + "px";
  var NEIGEN = { shake: wort("schütteln", "shake"), left: wort("links neigen", "tilt left"), right: wort("rechts neigen", "tilt right"),
    front: wort("vorne neigen", "tilt forward"), back: wort("hinten neigen", "tilt back"), up: wort("aufrecht", "upright"), down: wort("kopfüber", "upside down"),
    facedown: wort("auf Vorderseite", "face down"), faceup: wort("auf Rückseite", "face up"), fall: wort("fallen", "fall") };
  G.gesten.forEach(function (n) {
    neu("button", { type: "button", text: NEIGEN[n], "data-geste": n }, fuss).addEventListener("click", function () { wach(); nimm(); notiere(["g", n]); });
  });
  var NAME = { temperature: wort("Temperatur", "Temperature"), light: wort("Licht", "Light"), sound: wort("Lautstärke", "Sound"), compass: wort("Kompass", "Compass") };
  G.fuehler.forEach(function (f) {
    var l = neu("label", {}, fuss), t = neu("span", {}, l);
    var r = neu("input", { type: "range", min: f[2], max: f[3], step: 1, "data-fuehler": f[0] }, l);
    regler.push({ i: f[1], r: r, t: t, name: NAME[f[0]] || f[0], mass: f[0] === "temperature" ? " \u00b0C" : f[0] === "compass" ? "\u00b0" : G.nepo && f[0] !== "x" && f[0] !== "y" && f[0] !== "z" ? " %" : f[0].length === 1 ? " mg" : "" });
    function stelle(immer) {
      FW[f[1]] = +r.value; malen = true;
      if (Z.z !== "lauf" && Z.z !== "pause" || !immer && S && S.bild === mausBild) return;
      if (S) mausBild = S.bild;
      nimm(); notiere(["w", f[1], +r.value]);
    }
    r.addEventListener("input", function () { zieht = true; stelle(false); });
    r.addEventListener("change", function () { zieht = false; stelle(true); r.blur(); });
  });
}
// Ein Geraet ist an, sobald man es anfasst.
function wach() { if (Z.z !== "lauf" && Z.z !== "pause") starte(false); }
// Fragt ein Programm die Knoepfe nur ab, muss einer unten sein, wenn der Block
// drankommt. Angehalten bleibt er darum unten, bis man ihn noch einmal drueckt;
// beim langsamen Zusehen ueberdauert er die naechsten zwei Bloecke.
function haftet() { return G.abfrage && Z.z === "pause"; }
function druecke(n) {
  if (haelt[n] && haftet()) { nimm(); delete haelt[n]; notiere(["t", n, 0]); return; }
  wach(); if (haelt[n]) return; nimm(); haelt[n] = 1; notiere(["t", n, 1]);
}
function lasse(n, spaet) {
  if (!haelt[n] || haftet()) return;
  if (G.abfrage && !spaet && DAUER[Z.t] && Z.z === "lauf") { setTimeout(lasse, 2 * DAUER[Z.t], n, true); return; }
  delete haelt[n]; if (!folgt && (Z.z === "lauf" || Z.z === "pause")) notiere(["t", n, 0]); }
function maleGeraet() {
  var g = S.geraet;
  g.led.forEach(function (l, i) { teile["L" + i].setAttribute("opacity", l ? .3 + .7 * l * g.hell / 65025 : 0); });
  g.rgb.forEach(function (c, i) {
    if (!teile["C" + i]) return;
    teile["C" + i].setAttribute("fill", c);
    teile["C" + i].setAttribute("opacity", c === "#000000" ? 0 : .3 + .7 * g.rgbhell / 100);
  });
  var beide = g.unten.indexOf("a") >= 0 && g.unten.indexOf("b") >= 0;
  G.knoepfe.forEach(function (n) { teile[n].classList.toggle("unten", n === "ab" ? beide : g.unten.indexOf(n) >= 0); });
  if (!zieht && (Z.z === "lauf" || Z.z === "pause")) FW = g.fuehler.slice();
  regler.forEach(function (r) {
    r.r.value = FW[r.i];
    r.t.textContent = r.name + " " + String(FW[r.i]).replace("-", "\u2212") + r.mass;
  });
  hoere(g.klang, g.klangnr);
  ruettle(g);
}
// Wer das Geraet bewegt, sieht es sich bewegen.
var bewegt = 0, bewegtIn = "", WEGE = {
  shake: [0, 1, 2, 3, 4, 5, 6, 7, 8].map(function (i) { var a = i % 8 ? (i % 2 ? 1 : -1) * (i > 5 ? 9 : 16) : 0; return "translate(" + a + "px," + -Math.abs(a) / 4 + "px) rotate(" + a / 4 + "deg)"; }),
  left: ["none", "rotate(-16deg)", "rotate(-16deg)", "none"], right: ["none", "rotate(16deg)", "rotate(16deg)", "none"],
  front: ["none", "perspective(700px) rotateX(-38deg)", "perspective(700px) rotateX(-38deg)", "none"],
  back: ["none", "perspective(700px) rotateX(38deg)", "perspective(700px) rotateX(38deg)", "none"],
  down: ["none", "rotate(180deg)", "rotate(180deg)", "none"],
  fall: ["none", "translateY(26px) scale(.93)", "none"]
};
function ruettle(g) {
  var n = g.bewegt || 0;
  if (bewegtIn !== Z.r) { bewegtIn = Z.r; bewegt = 0; }
  if (n > bewegt && WEGE[g.wie]) teile.svg.animate({ transform: WEGE[g.wie].map(function (w) { return w === "none" ? "rotate(0deg)" : w; }) }, { duration: g.wie === "shake" ? 750 : 1000, easing: "ease-in-out" });
  bewegt = n;
}

// Der Klang laeuft nach der Uhr und nicht nach Programmzeit: Block fuer Block
// steht die zwischen zwei Bloecken still, und die erste Note hinge so lange.
// Nur bei vollem Tempo sind beide dasselbe. K ist, was gerade spielt.
var K = null, letzterKlang = 0, klangIn = "", spielteLauf = false, klang = null;
function hoere(k, nr) {
  if (klangIn !== Z.r) { klangIn = Z.r; letzterKlang = 0; if (K) verstumme(); K = null; }
  var lauf = Z.z === "lauf", neuer = k && nr > letzterKlang, hielt = spielteLauf && Z.z === "pause", ging = !spielteLauf && lauf;
  spielteLauf = lauf; letzterKlang = nr;
  if (!k) { if (K) verstumme(); K = null; return; }
  if (neuer) {
    if (K) verstumme();
    var lang = 0; k.noten.forEach(function (n) { lang += n[1]; });
    K = { nr: nr, noten: k.noten, lang: lang * TAKT, immer: k.immer, dauer: k.immer && k.noten.length === 1, ab: performance.now() - (lauf && !DAUER[Z.t] ? k.seit * TAKT : 0), hz: -1 };
    // Angehalten erklingt, was endlos waere, nur einmal.
    K.bis = lauf ? K.immer ? Infinity : K.lang : K.dauer ? 600 : K.lang;
    // Die Tonausgabe zum ersten Mal zu oeffnen kann ueber eine Sekunde dauern.
    // Solange steht die Uhr des Klangs, sonst fehlte sein Anfang.
    K.bei = performance.now() - K.ab;
    spiele();
    K.wartet = performance.now();
  } else if (K && K.nr !== nr) { verstumme(); K = null; }
  else if (K && hielt) { if (K.bei == null) K.bei = performance.now() - K.ab; K.wartet = null; verstumme(); }
  else if (K && ging) {
    if (K.immer) K.bis = Infinity;
    if (K.bei != null) K.ab = performance.now() - K.bei;
    if (!DAUER[Z.t]) K.ab = performance.now() - k.seit * TAKT;
    K.bei = null; spiele();
  }
}
function verstumme() {
  if (!klang) return;
  var t = klang.a.currentTime;
  klang.o.frequency.cancelScheduledValues(t); klang.l.gain.cancelScheduledValues(t);
  klang.l.gain.setTargetAtTime(0, t, .008);
}
// Welche Note zur Zeit z dran ist: Tonhoehe, Beginn, Ende.
function note(z) {
  if (z < 0 || z >= K.bis) return null;
  if (K.dauer) return [K.noten[0][0], 0, K.bis];
  var runde = Math.floor(z / K.lang) * K.lang, b = runde;
  for (var i = 0; i < K.noten.length; i++) { var e = b + K.noten[i][1] * TAKT; if (z < e) return [K.noten[i][0], b, e]; b = e; }
  return null;
}
// Der Ton kommt nur aus dem Saal, sonst spielten zwei Fenster dasselbe. Die
// naechste halbe Sekunde ist immer schon bestellt; das haelt den Takt genau.
function spiele() {
  if (PULT) return;
  try {
    if (!klang) {
      var a = new AudioContext(), o = a.createOscillator(), l = a.createGain();
      o.type = "triangle"; l.gain.value = 0; o.connect(l); l.connect(a.destination); o.start();
      klang = { a: a, o: o, l: l };
    }
    verstumme();
    K.bestellt = null;
    if (klang.a.state === "suspended") klang.a.resume();
  } catch (x) {}
}
function bestelle(jetzt) {
  if (PULT || !klang || klang.a.state !== "running") return;
  if (K.bestellt == null) K.bestellt = jetzt - K.ab;
  var ab = klang.a.currentTime + .02 - (jetzt - K.ab) / 1000, n;
  while (K.bestellt < jetzt - K.ab + 500 && (n = note(K.bestellt + .01))) {
    var t0 = Math.max(klang.a.currentTime, ab + K.bestellt / 1000), e = K.dauer ? Math.min(n[2], K.bestellt + 60000) : n[2], t1 = ab + e / 1000;
    if (n[0] && t1 > t0) {
      klang.o.frequency.setValueAtTime(n[0], t0);
      klang.l.gain.setTargetAtTime(.15, t0, .004);
      // Eine kleine Luecke, sonst klaengen zwei gleiche Noten wie eine lange.
      if (!K.dauer || e === n[2]) klang.l.gain.setTargetAtTime(0, Math.max(t0, t1 - .03), .006);
    }
    K.bestellt = e;
  }
}
function zeigeTon(jetzt) {
  var n = null;
  if (K && K.wartet && (PULT || !klang || klang.a.state === "running" || jetzt - K.wartet > 1000)) { K.ab = jetzt - K.bei; K.bei = K.wartet = null; }
  if (K && K.bei == null) { bestelle(jetzt); n = note(jetzt - K.ab); }
  var hz = n ? n[0] : 0;
  if (hz === zeigeTon.hz) return;
  zeigeTon.hz = hz;
  teile.ton.setAttribute("visibility", hz ? "visible" : "hidden");
  teile.hz.textContent = Math.round(hz) + " Hz";
}

// Vier Knoepfe und das Tempo. Mehr steht hier mit Absicht nicht.
var eng = DATEN.buehne.b < 265;
var leiste = neu("div", { id: "leiste" }, document.body);
leiste.style.cssText = "left:" + DATEN.buehne.x + "px;width:" + DATEN.buehne.b + "px;top:" + (DATEN.buehne.y + DATEN.buehne.h + 8) + "px";
var ZEICHEN = {
  start: "<path d='M3 1.5V15' stroke='#2b3440' stroke-width='1.6' stroke-linecap='round'/><path d='M3.8 2.2h9.7l-2.6 3.4 2.6 3.4H3.8z' fill='#3a9a4b'/>",
  pause: "<path d='M4 3h3v10H4zM9 3h3v10H9z' fill='currentColor'/>",
  weiter: "<path d='M4 2.5 13 8l-9 5.5z' fill='currentColor'/>",
  vor: "<path d='M2.5 3 9.5 8l-7 5zM11 3h2.4v10H11z' fill='currentColor'/>",
  zurueck: "<path d='M13.5 3 6.5 8l7 5zM5 3H2.6v10H5z' fill='currentColor'/>",
  slow: "<path d='M6 3.5 10.5 8 6 12.5' {S}/>",
  medium: "<path d='M3.5 3.5 8 8l-4.5 4.5M8 3.5 12.5 8 8 12.5' {S}/>",
  full: "<path d='M1.5 3.5 6 8l-4.5 4.5M5.8 3.5 10.3 8l-4.5 4.5M10.1 3.5 14.6 8l-4.5 4.5' {S}/>",
  gross: "<path d='M9.5 2.5h4v4M13.3 2.7 9.4 6.6M6.5 13.5h-4v-4M2.7 13.3l3.9-3.9' {S}/>",
  klein: "<path d='M13.7 6.4h-4v-4M9.9 6.2l3.7-3.7M2.3 9.6h4v4M6.1 9.8l-3.7 3.7' {S}/>",
  neu: "<path d='M4.1 4.6A5.3 5.3 0 1 1 2.7 8.4' fill='none' stroke='currentColor' stroke-width='1.8' stroke-linecap='round'/><path d='M1.9 1.9v4.6h4.6z' fill='currentColor'/>"
};
function bildchen(n) { return "<svg viewBox='0 0 16 16'>" + ZEICHEN[n].replace("{S}", "fill='none' stroke='currentColor' stroke-width='1.9' stroke-linecap='round' stroke-linejoin='round'") + "</svg>"; }
function knopf(name, titel, tu) {
  var k = neu("button", { type: "button", title: titel, "aria-label": titel, "data-tu": name }, leiste);
  if (ZEICHEN[name]) k.innerHTML = bildchen(name);
  k.addEventListener("click", tu);
  return k;
}
var kHaupt = knopf("haupt", "", function () { nimm(); if (Z.z === "lauf") Z.z = "pause"; else weiter(); });
kHaupt.className = "haupt";
var kZurueck = knopf("zurueck", wort("Einen Block zurück", "One block back"), function () { nimm(); zurueck(); });
knopf("vor", wort("Einen Block weiter", "One block forward"), function () { nimm(); einzeln(); });
var kNeu = knopf("neu", wort("Zurück zum Anfang", "Back to the beginning"), function () { nimm(); anfang(); });
var TEMPI = [["slow", wort("Langsam", "Slow"), wort("Block für Block, zum Mitsprechen", "Block by block, to talk along")],
             ["medium", wort("Mittel", "Medium"), wort("Block für Block, zum Zusehen", "Block by block, to watch")],
             ["full", wort("Schnell", "Fast"), wort("So schnell wie in Scratch", "As fast as Scratch")]];
var tempo = neu("div", { id: "tempo", role: "group", "aria-label": wort("Tempo", "Speed") }, leiste);
var tKnoepfe = TEMPI.map(function (t, i) {
  var k = neu("button", { type: "button", title: t[1] + ": " + t[2], "aria-label": t[1] }, tempo);
  k.innerHTML = bildchen(t[0]);
  // Auf schmalen Buehnen steht nur das geltende Tempo da und wechselt reihum.
  k.addEventListener("click", function () { nimm(); Z.t = eng ? TEMPI[(i + 1) % 3][0] : t[0]; rest = 0; });
  return k;
});
if (eng) tempo.className = "eng";
if (DATEN.buehne.b < 250) leiste.className = "schmal";
var kGross = knopf("gross", "", function () { vonHand(blick === "stage" ? zuvor : "stage"); });
function malGross(an) {
  var t = an ? wort("Bühne verkleinern", "Shrink the stage") : wort("Bühne groß zeigen", "Enlarge the stage");
  kGross.innerHTML = bildchen(an ? "klein" : "gross"); kGross.title = t; kGross.setAttribute("aria-label", t);
}
malGross(false);
// Ein Druck auf einen Knopf nimmt der Buehne die Tasten nicht weg.
leiste.addEventListener("pointerdown", function (e) { e.preventDefault(); window.focus(); });
leiste.addEventListener("mousedown", function (e) { e.preventDefault(); });

var paare = DATEN.umrisse.map(function (u, i) {
  if (u[6] && u[6].length) return umfasse(u, i);
  return ["unten", "oben"].map(function (k) {
    var p = document.createElementNS(NS, "path");
    p.setAttribute("d", u[3]);
    p.setAttribute("class", k);
    p.setAttribute("transform", "translate(" + u[0] + " " + u[1] + ") scale(" + u[2] + ")");
    return p;
  });
});

// Ein Block mit angesteckten Werten bekommt eine gemeinsame Umrandung: Gemalt
// wird nur, was ausserhalb aller seiner Teile liegt.
function umfasse(u, i) {
  function alle(e, a) {
    [[0, 0, 1, u[3]]].concat(u[6]).forEach(function (t) {
      var p = e.appendChild(document.createElementNS(NS, "path"));
      p.setAttribute("d", t[3]);
      p.setAttribute("transform", "translate(" + (u[0] + t[0] * u[2]) + " " + (u[1] + t[1] * u[2]) + ") scale(" + u[2] * t[2] + ")");
      for (var k in a) p.setAttribute(k, a[k]);
    });
    return e;
  }
  function mach(n, a) { var e = document.createElementNS(NS, n); for (var k in a) e.setAttribute(k, a[k]); return e; }
  var ganz = { x: -20, y: -20, width: 4000, height: 4000 }, m = mach("mask", ganz);
  m.id = "m" + i; m.setAttribute("maskUnits", "userSpaceOnUse");
  m.appendChild(mach("rect", ganz)).style.fill = "#fff";
  alle(m, { style: "fill:#000;stroke:#000;stroke-width:.8px" });
  // Auch der Spalt um den Zapfen, mit dem ein Wert links im Block steckt.
  u[6].forEach(function (t) {
    var p = mach("path", { d: "M-10 1.5H1V22H-10Z", style: "fill:#000;stroke:none" });
    p.setAttribute("transform", "translate(" + (u[0] + t[0] * u[2]) + " " + (u[1] + t[1] * u[2]) + ") scale(" + u[2] * t[2] + ")");
    m.appendChild(p);
  });
  var g = mach("g", { mask: "url(#m" + i + ")" });
  alle(g, { "class": "unten aussen" }); alle(g, { "class": "oben aussen" });
  return [m, g];
}

var bilder = DATEN.kostueme.map(function (l) {
  return l.map(function (q) { var b = new Image(); b.onload = function () { malen = true; }; b.src = q; return b; });
});

// ── Die Maschine ──────────────────────────────────────────────────────────
var W = null, speicher = null, malen = true;
function schicke(text) {
  var b = new TextEncoder().encode(text), p = W.b_platz(b.length);
  new Uint8Array(speicher.buffer, p, b.length).set(b);
  return b.length;
}
function lade() {
  var roh = atob(WASM), b = new Uint8Array(roh.length);
  for (var i = 0; i < roh.length; i++) b[i] = roh.charCodeAt(i);
  WASM = null;
  return WebAssembly.instantiate(b, { typst_env: {
    wasm_minimal_protocol_write_args_to_buffer: function () {},
    wasm_minimal_protocol_send_result_to_host: function () {}
  } }).then(function (r) {
    W = r.instance.exports; speicher = W.memory;
    if (!W.b_lade(schicke(JSON.stringify(DATEN.programm)))) throw new Error("program");
  });
}
// Zustand holen; die Spur kommt nur, soweit sie neu ist.
var S = null, spur = [], epoche = -1, gemalt = 0;
function hole() {
  var n = W.b_zustand(Math.max(0, epoche), epoche < 0 ? 0 : spur.length);
  S = JSON.parse(new TextDecoder().decode(new Uint8Array(speicher.buffer, W.b_puffer(), n)));
  if (S.epoche !== epoche) { spur = []; epoche = S.epoche; gemalt = -1; }
  for (var i = 0; i < S.spur.length; i++) spur.push(S.spur[i]);
}

// ── Der Lauf ──────────────────────────────────────────────────────────────
// Z ist, was man wissen muss, um denselben Lauf nachzurechnen: Kennung,
// Startwert, Protokoll, dazu Zustand und Tempo; `b` zaehlt die Befehle der
// Mediensteuerung, und `e` heisst, dass die Folie den Lauf beim ersten Betreten
// selbst gestartet hat.
var Z = { r: "", s: 1, z: "bereit", t: DATEN.tempo, b: 0, e: 0 }, buch = [], gelesen = 0;
var seit = 0, folgt = false, zielN = 0, letzte = 0, abgelehnt = "", endeUm = -1e9, vorher = 0, rest = 0;

function lebt() { return W.b_lebt() !== 0; }
function zufall() { return Math.floor(Math.random() * 4294967295); }

// Wo die letzten Bloecke begannen. Zurueck heisst: bis dahin neu rechnen.
var pfad = [];
function merke() { pfad.push(W.b_n()); if (pfad.length > 4000) pfad = pfad.slice(2000); }

function bereit() {
  W.b_zurueck(); nachlauf = false;
  Z.r = ""; Z.z = "bereit"; buch = []; gelesen = 0; pfad = []; folgt = false;
}
function kennung() { return zufall().toString(36); }
// Wie `bereit`, aber von Hand: Das Pult nimmt den Saal dabei mit.
function anfang() { bereit(); haelt = {}; Z.r = kennung(); }
function starte(pause) {
  seit = performance.now(); Z.e = 0;
  Z.r = kennung(); Z.s = DATEN.saat == null ? zufall() : DATEN.saat;
  Z.z = pause ? "pause" : "lauf"; buch = []; gelesen = 0; pfad = []; folgt = false;
  nachlauf = false;
  rest = DAUER[Z.t] || 0;   // Der erste Block kommt sofort.
  W.b_flagge(Z.s);
  var d = new Date(); notiere(["d", d.getTime() - d.getTimezoneOffset() * 60000]);
  // typstage stellt einen Start manchmal zweimal zu; was gedrueckt ist, bleibt es.
  for (var t in haelt) notiere(["t", t, 1]);
  if (DATEN.maus && zeiger) notiere(["m", zeiger[0], zeiger[1]]);   // Scratch weiss immer, wo die Maus steht.
  if (G) G.fuehler.forEach(function (f) { if (FW[f[1]] !== DATEN.programm.fuehler[f[0]]) notiere(["w", f[1], FW[f[1]]]); });
}
function stoppe() {
  if (Z.z !== "lauf" && Z.z !== "pause") return;
  notiere(["h"]); Z.z = "ende"; endeUm = performance.now();
}
function weiter() { if (Z.z === "pause") { Z.z = "lauf"; rest = DAUER[Z.t] || 0; if (G && G.abfrage) loslassen(); } else if (Z.z !== "lauf") starte(false); }
function zurueck() {
  if (!pfad.length) return;
  nachlauf = false;
  zielN = pfad.pop();
  buch = buch.filter(function (e) { return e[0] <= zielN && e[1] !== "h"; });
  W.b_flagge(Z.s); gelesen = 0; haelt = {};
  nachrechnen();
  Z.z = "pause";
}
// Ein Block. Wartezeiten vergehen dabei sofort, denn an ihnen gibt es nichts
// zu sehen; nach fuenf Minuten Programmzeit ohne Block ist Schluss.
// „gleite in 1 Sek.“ ist ein Block, dauert aber: Er laeuft Bild fuer Bild zu
// Ende, bevor der naechste drankommt, auch im Einzelschritt.
var nachlauf = false;
function gleite() {
  for (;;) { var e = W.b_mikro(); if (!W.b_gleitet()) { nachlauf = false; return; } if (e === 4 || e === 0) return; }
}
function einBlock() {
  while (nachlauf) gleite();
  for (var bilder = 0; bilder < 9000;) {
    merke();
    var e = W.b_mikro();
    if (e === 1) {
      nachlauf = W.b_gleitet() !== 0;
      if (nachlauf) rest = 0;
      return;
    }
    pfad.pop();
    if (e === 0) { if (!lebt()) { Z.z = "ende"; endeUm = performance.now(); } return; }
    if (e === 4) { bilder++; if (S && S.frage) return; }
  }
}
function einzeln() {
  if (Z.z !== "lauf" && Z.z !== "pause") starte(true);
  Z.z = "pause";
  einBlock();
}
function einBild() {
  for (;;) {
    var n = W.b_n(), e = W.b_mikro();
    if (e === 1) { pfad.push(n); if (pfad.length > 4000) pfad = pfad.slice(2000); }
    if (e === 4) return;
    if (e === 0) { if (!lebt()) { Z.z = "ende"; endeUm = performance.now(); } return; }
  }
}

// Eingaben. Jede bekommt den Teilschritt aufgeschrieben, an dem sie kam.
function wende(e) {
  if (e[1] === "t") W.b_taste(schicke(e[2]), e[3]);
  else if (e[1] === "m") W.b_maus(e[2], e[3]);
  else if (e[1] === "k") W.b_maustaste(e[2]);
  else if (e[1] === "a") W.b_antwort(schicke(e[2]));
  else if (e[1] === "g") W.b_geste(schicke(e[2]));
  else if (e[1] === "w") W.b_fuehler(e[2], e[3]);
  else if (e[1] === "d") W.b_datum(e[2]);
  else if (e[1] === "h") W.b_halt();
}
function notiere(e) { e.unshift(W.b_n()); buch.push(e); gelesen = buch.length; wende(e); }

// Hier greift jemand selbst ein. Was das Pult zu diesem Lauf noch schickt,
// gilt in diesem Fenster nicht mehr; ein neuer Lauf dort holt es zurueck, auch
// ein Befehl der Mediensteuerung.
function nimm() { Z.e = 0; if (folgt) { folgt = false; abgelehnt = Z.r + "/" + Z.b; buch = buch.slice(0, gelesen); } }

// ── Zwei Fenster ──────────────────────────────────────────────────────────
// typstage traegt den Stand vom Pult in den Saal und nicht zurueck; im Saal
// verhallt diese Nachricht. Das Protokoll reist als Ende und alle Sekunde ganz.
var gemeldet = "", blickGemeldet = 0, zaehler = 0;
function melden() {
  if (blickNr !== blickGemeldet) {
    blickGemeldet = blickNr;
    parent.postMessage({ typstage: 1, spiegel: DATEN.name, stand: { blick: blick, nr: blickNr } }, "*");
  }
  if (folgt || !Z.r) return;
  var n = W.b_n(), marke = [Z.r, Z.z, Z.t, n, Z.b, buch.length, blickNr].join();
  if (marke === gemeldet) return;
  gemeldet = marke;
  var ab = zaehler++ % 30 && Z.z === "lauf" ? Math.max(0, buch.length - 40) : 0;
  parent.postMessage({ typstage: 1, spiegel: DATEN.name,
    stand: { blick: blick, nr: blickNr, r: Z.r, s: Z.s, z: Z.z, t: Z.t, n: n, b: Z.b, e: Z.e, ab: ab, buch: buch.slice(ab) } }, "*");
}
// Das Pult wiederholt seinen Stand, auch wenn es ruht. Rechnet der Saal gerade
// selbst, gilt ihm nur ein neuer Stand als Uebernahme, nicht die Wiederholung.
var gesehen = "";
function folge(m) {
  if (m && m.nr && m.nr !== blickGesehen) { blickGesehen = m.nr; blick = m.blick; schau(); }
  if (!m || !m.r) return;
  var marke = [m.r, m.z, m.t, m.n, m.b, m.ab + m.buch.length].join(), alt = marke === gesehen;
  gesehen = marke;
  if (!folgt && alt || m.r + "/" + m.b === abgelehnt) return;
  // Ein Pult, das mitten im Lauf aufgeht, startet das Programm der Folie noch
  // einmal. Das soll dem Saal seinen Lauf nicht nehmen.
  if (m.e && !folgt && Z.z === "lauf" && performance.now() - seit > 2000) return;
  Z.b = m.b;
  letzte = performance.now();
  if (m.z === "bereit") { bereit(); Z.r = m.r; Z.t = m.t; folgt = true; zielN = 0; return; }
  if (m.r !== Z.r) { pfad = []; Z.r = m.r; Z.s = m.s; buch = []; gelesen = 0; W.b_flagge(m.s); loslassen(); }
  else if (m.n < W.b_n()) { W.b_flagge(Z.s); gelesen = 0; }
  if (m.ab > buch.length) { gesehen = ""; return; }   // eine Luecke; das ganze Protokoll kommt gleich
  buch = buch.slice(0, m.ab).concat(m.buch);
  folgt = true; Z.z = m.z; Z.t = m.t; zielN = m.n;
}
function nachrechnen() {
  for (var i = 0; i < 400000; i++) {
    var n = W.b_n();
    while (gelesen < buch.length && buch[gelesen][0] <= n) wende(buch[gelesen++]);
    if (n >= zielN) return;
    W.b_mikro();
  }
}

// ── Tasten und Maus ───────────────────────────────────────────────────────
var haelt = {}, NAMEN = { " ": "space", ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right", Enter: "enter" };
var ALLE = DATEN.tasten.indexOf("any") >= 0;
function name(e) { return NAMEN[e.key] || (e.key.length === 1 ? e.key.toLowerCase() : null); }
function genutzt(t) { return t && (ALLE || DATEN.tasten.indexOf(t) >= 0); }
function loslassen() {
  for (var t in haelt) if (W && Z.z === "lauf" && !folgt) notiere(["t", t, 0]);
  haelt = {};
}
function abgeben() {
  loslassen();
  try { if (document.hasFocus()) { document.activeElement.blur(); parent.focus(); frameElement.blur(); } } catch (x) {}
}
// Am Fenster und in der Fangphase, also vor typstage, das am Dokument horcht
// und eine schon verbrauchte Taste liegen laesst.
addEventListener("keydown", function (e) {
  if (e.metaKey || e.ctrlKey || e.altKey || e.target === feld || !W) return;
  var laeuft = Z.z === "lauf";
  if (e.key === "Escape" && laeuft && DATEN.tasten.length) { e.preventDefault(); abgeben(); return; }
  var t = name(e);
  if (!genutzt(t)) return;
  if (laeuft) {
    e.preventDefault();
    if (!haelt[t]) { nimm(); haelt[t] = 1; notiere(["t", t, 1]); }
  } else if (haelt[t] || Z.z === "ende" && performance.now() - endeUm < GNADE) {
    // Das Spiel ist aus, die Hand liegt noch auf der Taste: nicht blaettern.
    e.preventDefault();
  }
}, true);
addEventListener("keyup", function (e) {
  var t = name(e);
  if (!t || !haelt[t]) return;
  delete haelt[t];
  if (Z.z === "lauf" && !folgt) notiere(["t", t, 0]);
}, true);
addEventListener("blur", loslassen);

function ort(e) {
  // Wie ein Browser Rechtecke unter `zoom` misst, ist nicht ueberall gleich.
  var r = buehne.getBoundingClientRect(), g = gross.an && gross.sicht;
  if (g) r = { left: g[0], top: g[1], width: g[2], height: g[3] };
  return [Math.round((e.clientX - r.left) / r.width * B - B / 2), Math.round(H / 2 - (e.clientY - r.top) / r.height * H)];
}
// Je Programmbild zaehlt eine Bewegung. Kommt eine zweite, wartet sie auf das
// naechste Bild; sonst fehlte, wo die Maus stehen blieb.
var mausBild = -1, mausOffen = null, zeiger = null;
function mausNach() {
  if (!mausOffen || S && S.bild === mausBild) return;
  var p = mausOffen;
  mausOffen = null;
  if (Z.z !== "lauf" || folgt) return;
  if (S) mausBild = S.bild;
  nimm(); notiere(["m", p[0], p[1]]);
}
function maus(e, immer) {
  if (!DATEN.maus) return;
  var p = zeiger = ort(e);
  if (Z.z !== "lauf" || !immer && folgt) return;
  if (!immer && S && S.bild === mausBild) { mausOffen = p; return; }
  mausOffen = null;
  if (S) mausBild = S.bild;
  nimm(); notiere(["m", p[0], p[1]]);
}
buehne.addEventListener("pointerdown", function (e) {
  window.focus();
  if (e.target === feld) return;
  maus(e, true);
  if (DATEN.maus && Z.z === "lauf") notiere(["k", 1]);
});
buehne.addEventListener("pointermove", function (e) { maus(e, false); });
addEventListener("pointerup", function () { if (DATEN.maus && Z.z === "lauf" && !folgt) notiere(["k", 0]); });
// Kein <form>: typstages Rahmen duerfen keine Formulare abschicken.
function antworte() {
  if (!S || !S.frage) return;
  nimm(); notiere(["a", feld.value]); feld.value = "";
  window.focus();
}
feld.addEventListener("keydown", function (e) {
  if (e.key !== "Enter" || e.isComposing) return;
  e.preventDefault(); antworte();
});

// ── Malen ─────────────────────────────────────────────────────────────────
var fein = 0, stufe = 1;
function feinheit(px) {
  if (px) stufe = px;
  var f = Math.min(gross.an ? Math.max(4, 2000 / DATEN.buehne.b) : 4, Math.max(1, stufe * gross.g * (devicePixelRatio || 1)));
  if (f === fein) return;
  fein = f;
  [spurbild, figurbild].forEach(function (c) {
    c.el.width = Math.round(DATEN.buehne.b * f); c.el.height = Math.round(DATEN.buehne.h * f);
  });
  gemalt = -1; malen = true;
}
function flaeche(x) { var k = E * fein; x.setTransform(k, 0, 0, -k, B / 2 * k, H / 2 * k); }
// Bilder mit Farb- oder Helligkeitseffekt. Von Hand gerechnet, denn Safari
// kennt den Filter der Leinwand nicht.
var gefaerbt = {}, gefaerbtZahl = 0;
function faerbe(b, f, k, m) {
  var name = f + "," + k + "," + m;
  if (gefaerbt[name]) return gefaerbt[name];
  if (gefaerbtZahl++ > 300) { gefaerbt = {}; gefaerbtZahl = 0; }
  var c = document.createElement("canvas"), x = c.getContext("2d"), z = Math.min(1, 512 / Math.max(b.naturalWidth, b.naturalHeight));
  c.width = Math.max(1, Math.round(b.naturalWidth * z)); c.height = Math.max(1, Math.round(b.naturalHeight * z));
  x.drawImage(b, 0, 0, c.width, c.height);
  try {
    var d = x.getImageData(0, 0, c.width, c.height), p = d.data;
    for (var i = 0; i < p.length; i += 4) {
      if (!p[i + 3]) continue;
      var r = p[i], g = p[i + 1], bl = p[i + 2];
      for (var j = 0; j < 3; j++) p[i + j] = m[j * 5] * r + m[j * 5 + 1] * g + m[j * 5 + 2] * bl + m[j * 5 + 4] * 255;
    }
    x.putImageData(d, 0, 0);
  } catch (e) { return gefaerbt[name] = b; }
  return gefaerbt[name] = c;
}
function kostuem(x, f, k, px, py, dreh, groesse, spiegel, effekt) {
  var b = bilder[f][k], m = DATEN.programm.figuren[f].kostueme[k];
  if (!b || !b.complete || !b.naturalWidth) return;
  x.save();
  if (effekt) { x.globalAlpha = effekt[0]; if (effekt[1]) b = faerbe(b, f, k, effekt[1]); }
  x.translate(px, py); x.rotate(-dreh * Math.PI / 180);
  x.scale((spiegel ? -1 : 1) * groesse / 100, -groesse / 100);
  x.drawImage(b, -m.b / 2, -m.h / 2, m.b, m.h);
  x.restore();
}
function strich(x, s, p) {
  x.lineCap = "round";
  x.globalAlpha = s[2]; x.strokeStyle = x.fillStyle = s[1]; x.lineWidth = s[3];
  x.beginPath();
  if (p[0] === p[2] && p[1] === p[3]) { x.arc(p[0], p[1], s[3] / 2, 0, 7); x.fill(); }
  else { x.moveTo(p[0], p[1]); x.lineTo(p[2], p[3]); x.stroke(); }
  x.globalAlpha = 1;
}
function maleSpur() {
  var x = spurbild.x;
  if (gemalt < 0) { x.setTransform(1, 0, 0, 1, 0, 0); x.clearRect(0, 0, spurbild.el.width, spurbild.el.height); gemalt = 0; }
  flaeche(x);
  for (; gemalt < spur.length; gemalt++) {
    var s = spur[gemalt];
    if (s[0] === 1) kostuem(x, s[1], s[2], s[3], s[4], s[5], s[6], s[7], s[8]);
    else strich(x, s, s[4]);
  }
}
function maleFiguren() {
  maleSpur();
  var x = figurbild.x;
  x.setTransform(1, 0, 0, 1, 0, 0); x.clearRect(0, 0, figurbild.el.width, figurbild.el.height);
  flaeche(x);
  S.figuren.filter(function (f) { return f.sichtbar; }).sort(function (a, b) { return b.ebene - a.ebene; }).forEach(function (f) {
    kostuem(x, f.von, f.kostuem, f.px == null ? f.x : f.px, f.py == null ? f.y : f.py, f.dreh, f.groesse, f.spiegel, f.effekt);
  });
  var h = DATEN.hintergruende || [];
  if (h.length && S.hintergrund !== altHinter) { altHinter = S.hintergrund; buehne.style.backgroundImage = "url(\"" + h[altHinter] + "\")"; }
}
// Wo ein Scratch-Projekt seine Anzeigen hinlegt, aber nie ueber den Rand hinaus.
var ORTE = DATEN.programm.orte || {};
// Masse in den Einheiten der Buehne, wie immer der Browser unter `zoom` zaehlt.
function breite(d) { return d.offsetWidth * DATEN.buehne.b / buehne.offsetWidth; }
function hoehe(d) { return d.offsetHeight * DATEN.buehne.b / buehne.offsetWidth; }
function stelle(d, o) {
  d.classList.add("platz");
  d.style.left = Math.max(0, Math.min(o.x * E, DATEN.buehne.b - 2 - breite(d))) + "px";
  d.style.top = Math.max(0, Math.min(o.y * E, DATEN.buehne.h - 2 - hoehe(d))) + "px";
}
var altHinter = -1, altListen = "", altBlasen = "", altWerte = "", altMarken = "", altStand = "", altFrage = null;
function male() {
  if (G) maleGeraet(); else if (T) maleGitter(); else maleFiguren();
  maleBlasen();
  var w = S.variablen.filter(function (v) { return v.da; });
  if (DATEN.lage) {
    var h = S.figuren[0];
    w = [[wort("x-Position", "x position"), h.x], [wort("y-Position", "y position"), h.y], [wort("Richtung", "direction"), h.richtung]]
      .map(function (l) { return { name: l[0], anzeige: rund(l[1]), lage: 1 }; }).concat(w);
  }
  if (T && S.welt.da) w = [{ name: "trägt", anzeige: String(S.welt.tasche), traegt: 1 }].concat(w);
  var marke = JSON.stringify(w);
  if (marke !== altWerte) {
    altWerte = marke; werte.textContent = "";
    [].forEach.call(buehne.querySelectorAll(".wert.platz"), function (x) { x.remove(); });
    w.forEach(function (v) {
      var o = !v.lage && ORTE[v.name], d = neu("div", { class: "wert" + (o && o.gross ? " gross" : ""), text: o && o.gross ? "" : v.name + " " }, o ? buehne : werte);
      neu("b", v.lage || v.traegt ? { text: v.anzeige, class: v.lage ? "lage" : "traegt" } : { text: v.anzeige }, d);
      if (o) stelle(d, o);
    });
  }
  var l = (S.listen || []).filter(function (l) { return l.da; });
  marke = JSON.stringify(l);
  if (marke !== altListen) {
    altListen = marke; listen.textContent = "";
    [].forEach.call(buehne.querySelectorAll(".liste.platz"), function (x) { x.remove(); });
    l.forEach(function (l) {
      var o = ORTE[l.name], d = neu("div", { class: "liste" }, o ? buehne : listen);
      neu("span", { text: l.name }, d);
      var t = neu("ol", {}, d);
      l.zeilen.forEach(function (z, i) { var e = neu("li", {}, t); neu("i", { text: String(l.ab + i + (G ? 0 : 1)) }, e); neu("b", { text: z || "\u00a0" }, e); });
      neu("em", { text: wort("Länge ", "length ") + l.laenge }, d);
      if (o) stelle(d, o);
    });
  }
  if ((S.frage || null) !== altFrage) {
    altFrage = S.frage || null; frage.hidden = altFrage === null;
    if (altFrage !== null && document.hasFocus()) feld.focus();
  }
  maleMarken(); maleStand();
  if (blick === "follow") verfolge();
}
function maleBlasen() {
  var l = [];
  S.figuren.forEach(function (f, i) {
    var t = f.blase || (i === 0 && S.frage) || null;
    if (t && f.sichtbar) l.push([f.von, t, !!f.denkt, f.px == null ? f.x : f.px, f.py == null ? f.y : f.py, f.groesse, f.kostuem]);
  });
  var marke = JSON.stringify(l);
  if (marke === altBlasen) return;
  altBlasen = marke; blasen.textContent = "";
  l.forEach(function (b) {
    var m = DATEN.programm.figuren[b[0]].kostueme[b[6]], hb = m.b * b[5] / 200 * .7, hh = m.h * b[5] / 200 * .7;
    var d = neu("div", { class: "blase" + (b[2] ? " denkt" : ""), text: b[1] }, blasen);
    d.style.fontSize = 17 * E + "px";
    var br = breite(d), ho = hoehe(d), links = (B / 2 + b[3] + hb) * E;
    if (links + br > DATEN.buehne.b) links = (B / 2 + b[3] - hb) * E - br;
    d.style.left = Math.max(2, links) + "px";
    d.style.top = Math.max(2, (H / 2 - b[4] - hh) * E - ho) + "px";
  });
}
var MASSE = DATEN.umrisse.map(function (u) {
  var b = 0, h = 0;
  if (u.length > 4) return [u[4], u[5], true];
  u[3].replace(/L ?([\d.]+) ([\d.]+)/g, function (_, x, y) { b = Math.max(b, +x); h = Math.max(h, +y); });
  // MakeCode schreibt seine Kanten waagerecht und senkrecht, dazu die Ecke.
  if (G) u[3].replace(/([HV]) ?([\d.]+)/g, function (_, k, z) { if (k === "H") b = Math.max(b, +z + 4); else h = Math.max(h, +z + 4); });
  return [b, h];
});
function maleMarken() {
  var z = [], an = Z.z === "lauf" || Z.z === "pause";
  if (Z.z === "lauf" && Z.t === "full") z = S.zeilen;
  else if (an) z = S.schritt ? [S.schritt] : [];
  // Bei vollem Tempo flackerte der Zaehler einer endlosen Schleife nur.
  var l = an ? S.schleifen.filter(function (s) { return s[2] || Z.z === "pause" || Z.t !== "full"; }) : [];
  var marke = z.join() + "|" + l.join(";");
  if (marke === altMarken) return;
  altMarken = marke; marken.textContent = "";
  z.forEach(function (n) { var p = paare[n - 1]; if (p) { marken.appendChild(p[0]); marken.appendChild(p[1]); } });
  l.forEach(function (s) { if (paare[s[0] - 1]) durchlauf(s, DATEN.umrisse[s[0] - 1], MASSE[s[0] - 1]); });
}

// ── Naeher heran ──────────────────────────────────────────────────────────
// `blick` sagt, was zu sehen ist: nichts fuer alles, zwei Blocknummern, "follow"
// "stage" fuer die grosse Buehne oder ein Ausschnitt von Hand. `lage` ist, wo die Tafel gerade steht.
var blick = null, zuvor = null, blickNr = 0, blickGesehen = 0, lage = { k: 1, x: 0, y: 0 }, folgtBlock = 0;
function kasten(n) {
  var u = DATEN.umrisse[n - 1], m = MASSE[n - 1];
  return u && [u[0], u[1], u[0] + m[0] * u[2], u[1] + m[1] * u[2]];
}
function stelleTafel(k, x, y) {
  // Hinter dem Rand der Tafel ist nichts zu sehen.
  var b = NAH.b + 10, h = NAH.h + 10;
  lage = { k: k, x: Math.min(0, Math.max(b - b * k, x)), y: Math.min(0, Math.max(h - h * k, y)) };
  tafel.style.transform = k === 1 ? "" : "translate(" + lage.x + "px," + lage.y + "px) scale(" + k + ")";
  sicht.classList.toggle("heran", k > 1);
}
function mitte(k, a) { stelleTafel(k, (NAH.b + 10) / 2 - (a[0] + a[2]) / 2 * k, (NAH.h + 10) / 2 - (a[1] + a[3]) / 2 * k); }
function schau(sofort) {
  vergroessere(blick === "stage", sofort);
  if (blick === "stage") return;
  zuvor = blick;
  if (!NAH) return;
  folgtBlock = 0;
  if (!blick) return stelleTafel(1, 0, 0);
  if (blick === "follow") { verfolge(); if (!folgtBlock) stelleTafel(1, 0, 0); return; }
  if (blick.k) return stelleTafel(blick.k, blick.x, blick.y);
  var r = null;
  for (var n = blick[0]; n <= blick[1]; n++) {
    var a = kasten(n);
    if (a) r = r ? [Math.min(r[0], a[0]), Math.min(r[1], a[1]), Math.max(r[2], a[2]), Math.max(r[3], a[3])] : a;
  }
  if (!r) return stelleTafel(1, 0, 0);
  mitte(Math.max(1, Math.min(NAH.k * 1.25, NAH.b / (r[2] - r[0] + 12), NAH.h / (r[3] - r[1] + 12))), r);
}
// Beim laufenden Block bleiben, aber erst weiterruecken, wenn er dem Rand nahe kommt.
function verfolge() {
  var n = S && (Z.z === "lauf" && Z.t !== "full" || Z.z === "pause") && S.schritt;
  if (!n || n === folgtBlock) return;
  var a = kasten(n), k = Math.max(1, NAH.k);
  if (!a) return;
  a[3] = Math.min(a[3], a[1] + 48 * DATEN.umrisse[n - 1][2]);
  var h = NAH.h, o = a[1] * lage.k + lage.y, u = a[3] * lage.k + lage.y, l = a[0] * lage.k + lage.x;
  if (!folgtBlock || lage.k !== k || o < h * .1 || u > h * .85 || l < 0 || l > NAH.b * .7) {
    stelleTafel(k, 14 - a[0] * k, h / 2 - (a[1] + a[3]) / 2 * k);
  }
  folgtBlock = n;
}

// ── Die grosse Buehne ─────────────────────────────────────────────────────
// Der Rahmen waechst auf die ganze Folie, und die Buehne darin auf das groesste
// Mass, unter dem die Knoepfe noch Platz haben. Die Bloecke bleiben an ihrem
// Ort und werden zugedeckt. typstage setzt die Masse des Rahmens bei jeder
// Aenderung des Fensters neu; ein Stilblatt mit `!important` geht dem vor.
// Vergroessert wird mit `zoom` und nicht mit `transform`: Safari zeichnet einen
// Rahmen sonst in seiner Grundgroesse und zieht das fertige Bild unscharf auf.
// `transform` traegt nur die Fahrt und ist am Ende wieder fort.
var gross = { an: false, g: 1, uhr: 0, ort: "", l: 0, o: 0, m: 1 };
var grund = document.body.insertBefore(neu("div", { id: "grund" }), buehne);
var kasten0 = null, folie = null;
try { kasten0 = frameElement.parentElement; folie = parent.document.getElementById("ts-stage"); } catch (x) {}
if (!folie) kGross.hidden = true;
function stilblatt() {
  var d = parent.document;
  if (d.getElementById("blockstage-gross")) return;
  var s = d.createElement("style");
  s.id = "blockstage-gross";
  s.textContent = "@media screen{.blockstage-kasten{overflow:visible!important;z-index:60!important}"
    + ".blockstage-gross{position:absolute!important;left:var(--bs-x)!important;top:var(--bs-y)!important;"
    + "width:var(--bs-b)!important;height:var(--bs-h)!important;max-width:none!important;max-height:none!important;transform:none!important}}";
  d.head.appendChild(s);
}
// Die Farbe der Folie ist ihre erste Flaeche. Ist das ein Verlauf oder ein Bild,
// entscheidet die Schrift ueber hell oder dunkel.
function papier() {
  var p = kasten0.closest(".ts-slide"), f = p && p.querySelector(".ts-bg svg path");
  if (f && f.getBoundingClientRect().width > folie.getBoundingClientRect().width * .95) {
    var c = f.getAttribute("fill") || "";
    if (/^#[0-9a-f]{6}$/i.test(c)) return c;
  }
  var t = (getComputedStyle(document.body).color.match(/[\d.]+/g) || [0, 0, 0]).map(Number);
  return t[0] + t[1] + t[2] > 480 ? "#14171c" : "#fff";
}
// Von wo die Buehne herfaehrt: Ort und Groesse im Rahmen vor der Aenderung.
function fahre(l, o, g, nl, no, ng) {
  var b = document.body;
  b.classList.remove("fahrt");
  buehne.style.transform = "translate(" + (l - nl) / ng + "px," + (o - no) / ng + "px) scale(" + g / ng + ")";
  buehne.offsetWidth;
  b.classList.add("fahrt");
  buehne.style.transform = "";
}
function platziere(fahrt) {
  var f = frameElement, a = folie.getBoundingClientRect(), k = kasten0.getBoundingClientRect();
  if (!a.width || !k.width) return;
  // `aussen`: wie stark die Folie den Kasten vergroessert, `m`: dasselbe fuer den Rahmen.
  var aussen = k.width / kasten0.offsetWidth, m = aussen * (gross.m = parseFloat(f.dataset.skala) || 1);
  var b = a.width / m, h = a.height / m, x = (k.left - a.left) / m, y = (k.top - a.top) / m;
  var ort = [b, h, x, y, aussen, f.style.width].join();
  if (ort === gross.ort) return;
  gross.ort = ort;
  f.style.setProperty("--bs-x", (a.left - k.left) / aussen + "px"); f.style.setProperty("--bs-y", (a.top - k.top) / aussen + "px");
  f.style.setProperty("--bs-b", b * gross.m + "px"); f.style.setProperty("--bs-h", h * gross.m + "px");
  f.classList.add("blockstage-gross"); kasten0.classList.add("blockstage-kasten");
  document.body.style.cssText = "overflow:visible;zoom:" + gross.m + ";left:" + x + "px;top:" + y + "px;right:auto;bottom:auto;width:" + f.style.width + ";height:" + f.style.height;
  var rand = h * .03, bu = DATEN.buehne, g = Math.min((h - 2 * rand - 38) / bu.h, (b - 2 * rand) / bu.b);
  var l = (b - bu.b * g) / 2 - x, o = (h - bu.h * g - 38) / 2 - y;
  gross.g = g; gross.l = l; gross.o = o;
  gross.sicht = [(b - bu.b * g) / 2 * gross.m, (h - bu.h * g - 38) / 2 * gross.m, bu.b * g * gross.m, bu.h * g * gross.m];
  buehne.style.zoom = g; buehne.style.left = l / g + "px"; buehne.style.top = o / g + "px";
  if (fahrt) fahre(bu.x, bu.y, 1, l, o, g);
  leiste.style.left = l + "px"; leiste.style.top = o + bu.h * g + 8 + "px"; leiste.style.width = bu.b * g + "px";
  feinheit();
}
function vergroessere(an, sofort) {
  if (!folie || an === gross.an) return;
  gross.an = an;
  clearTimeout(gross.uhr);
  malGross(an);
  if (an) {
    stilblatt();
    grund.style.background = papier();
    gross.ort = "";
    platziere(!sofort);
    document.body.classList.add("gross");
    return;
  }
  document.body.classList.remove("gross");
  var bu = DATEN.buehne;
  buehne.style.zoom = ""; buehne.style.left = bu.x + "px"; buehne.style.top = bu.y + "px";
  if (!sofort) fahre(gross.l, gross.o, gross.g, bu.x, bu.y, 1);
  leiste.style.left = bu.x + "px"; leiste.style.top = bu.y + bu.h + 8 + "px"; leiste.style.width = bu.b + "px";
  // Erst wenn alles wieder an seinem Platz ist, schrumpft der Rahmen.
  if (sofort) raeume(); else gross.uhr = setTimeout(raeume, 480);
}
function raeume() {
  frameElement.classList.remove("blockstage-gross"); kasten0.classList.remove("blockstage-kasten");
  document.body.style.cssText = ""; document.body.classList.remove("fahrt");
  gross.g = 1; feinheit();
}
function vonHand(b) { blick = b; blickNr++; schau(); }
if (NAH) {
  var zug = null;
  sicht.addEventListener("pointerdown", function (e) {
    if (e.button) return;
    zug = { x: e.clientX, y: e.clientY, l: lage, weit: false };
    try { sicht.setPointerCapture(e.pointerId); } catch (x) {}
  });
  sicht.addEventListener("pointermove", function (e) {
    if (!zug) return;
    var dx = e.clientX - zug.x, dy = e.clientY - zug.y;
    if (!zug.weit && Math.abs(dx) + Math.abs(dy) < 6) return;
    zug.weit = true;
    if (lage.k === 1) return;
    sicht.classList.add("zieht");
    vonHand({ k: zug.l.k, x: zug.l.x + dx, y: zug.l.y + dy });
  });
  sicht.addEventListener("pointercancel", function () { zug = null; sicht.classList.remove("zieht"); });
  sicht.addEventListener("pointerup", function (e) {
    var z = zug; zug = null; sicht.classList.remove("zieht");
    if (!z || z.weit) return;
    if (lage.k > 1) return vonHand(null);
    if (NAH.k < 1.1) return;
    var r = sicht.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top;
    vonHand({ k: NAH.k, x: (NAH.b + 10) / 2 - x * NAH.k, y: (NAH.h + 10) / 2 - y * NAH.k });
  });
  if (NAH.k < 1.1) sicht.classList.add("gross");
}

// ── Blaettern mit dem Finger ──────────────────────────────────────────────
// Was im Rahmen beruehrt wird, sieht typstage nicht. Wischen und Tippen gelten
// darum hier wie auf der Folie, ausser wo die Beruehrung schon etwas bedeutet.
// Am Pult gehoert der Finger dem Stift, dort blaettert er auch sonst nicht.
function blaettere(vor) {
  var t = vor ? "PageDown" : "PageUp";
  parent.document.dispatchEvent(new KeyboardEvent("keydown", { key: t, code: t, bubbles: true, cancelable: true }));
}
// Wie viele Bildpunkte der Folie einer im Rahmen ist, und wo er dort liegt.
function aufFolie(x) {
  var f = frameElement.getBoundingClientRect(), a = folie.getBoundingClientRect(), s = f.width / innerWidth;
  return { s: s, b: a.width, x: f.left + x * s - a.left };
}
// 0: gehoert der Buehne, 1: nur Wischen blaettert, 2: Tippen auch.
function fingerDarf(z) {
  if (!z || !z.closest || z.closest("button,input,.frei")) return 0;
  if (z.closest("#buehne")) return DATEN.maus && Z.z === "lauf" ? 0 : 1;
  if (NAH && z.closest("#sicht")) return lage.k > 1 ? 0 : NAH.k < 1.1 ? 2 : 1;
  return z.closest("#leiste") ? 1 : 2;
}
if (folie && !PULT) {
  var finger = null;
  addEventListener("touchstart", function (e) {
    var t = e.touches[0], d = e.touches.length === 1 ? fingerDarf(e.target) : 0;
    finger = d ? { x: t.clientX, y: t.clientY, um: Date.now(), darf: d } : null;
  }, { passive: true });
  addEventListener("touchmove", function (e) { if (e.touches.length !== 1) finger = null; }, { passive: true });
  addEventListener("touchcancel", function () { finger = null; }, { passive: true });
  addEventListener("touchend", function (e) {
    var a = finger, t = e.changedTouches[0];
    finger = null;
    if (!a || !t) return;
    // Dieselben Schwellen wie in typstage.
    var o = aufFolie(t.clientX), dx = (t.clientX - a.x) * o.s, dy = (t.clientY - a.y) * o.s, dauer = Date.now() - a.um;
    if (dauer <= 900 && Math.abs(dx) >= Math.max(48, o.b * .07) && Math.abs(dx) >= Math.abs(dy) * 1.3) { e.preventDefault(); blaettere(dx < 0); }
    else if (a.darf === 2 && dauer <= 500 && Math.abs(dx) < 12 && Math.abs(dy) < 12) { e.preventDefault(); blaettere(o.x >= o.b * .25); }
  }, { passive: false });
  // Neben der grossen Buehne blaettert auch die Maus wie auf der Folie.
  grund.addEventListener("click", function (e) { var o = aufFolie(e.clientX); blaettere(o.x >= o.b * .25); });
}

// Im Fuss einer Schleife steht, der wievielte Durchlauf es ist.
function durchlauf(s, u, m) {
  var g = document.createElementNS(NS, "g"), r = document.createElementNS(NS, "rect"), t = document.createElementNS(NS, "text");
  g.setAttribute("transform", "translate(" + u[0] + " " + u[1] + ") scale(" + u[2] + ")");
  g.appendChild(r); g.appendChild(t); marken.appendChild(g);
  var kurz = s[1] + (s[2] ? wort(" von ", " of ") + s[2] : "");
  // Bei Blockly ist der Fuss schmal; der Zaehler sitzt mittig darauf.
  var fuss = m[2] ? 13.5 : 23.5;
  t.setAttribute("x", 14); t.setAttribute("y", m[1] - fuss + 14.5);
  t.textContent = wort("Durchlauf ", "Round ") + kurz;
  if (t.getComputedTextLength() > m[0] - 52) t.textContent = kurz;
  r.setAttribute("x", 6); r.setAttribute("y", m[1] - fuss); r.setAttribute("rx", 4);
  r.setAttribute("width", t.getComputedTextLength() + 16); r.setAttribute("height", 19.5);
}
function rund(z) { return String(Math.round(z * 10) / 10).replace(".", DE ? "," : ".").replace("-", "\u2212"); }
function maleStand() {
  var spielt = Z.z === "lauf" && DATEN.tasten.length > 0 && !folgt, da = document.hasFocus();
  var t = S.meldung ? wort("Ein Block ruft sich endlos selbst auf.", "A block calls itself forever.")
    : zu && (Z.z === "bereit" || spielt && !da || DATEN.maus && Z.z === "lauf" && !folgt) ? wort("Zum Bedienen Taste M (Zeiger)", "Press M (pointer) to operate")
    : spielt && !da && !G ? wort("Zum Steuern hier klicken", "Click here to take control") : "";
  var marke = [t, Z.z, Z.t, spielt && da, pfad.length > 0].join("|");
  if (marke === altStand) return;
  altStand = marke;
  hinweis.textContent = t; hinweis.hidden = !t;
  buehne.className = spielt && da ? "steuert" : "";
  var a = Z.z === "lauf" ? ["pause", wort("Pause", "Pause")] : Z.z === "pause" ? ["weiter", wort("Weiter", "Resume")] : ["start", "Start"];
  kHaupt.innerHTML = bildchen(a[0]);
  kHaupt.title = a[1]; kHaupt.setAttribute("aria-label", a[1]);
  kZurueck.disabled = !pfad.length;
  kNeu.disabled = Z.z === "bereit";
  tKnoepfe.forEach(function (k, i) { k.setAttribute("aria-pressed", String(TEMPI[i][0] === Z.t)); });
}

// ── Takt ──────────────────────────────────────────────────────────────────
var altMarke = "", zu = false, geschaut = 0;
function takt(jetzt) {
  requestAnimationFrame(takt);
  // Nach einer Pause des Fensters wird nichts nachgeholt.
  var dt = Math.min(100, jetzt - vorher);
  vorher = jetzt;
  if (folgt) {
    // Schweigt das Pult mitten im Lauf, ist es zu oder verdeckt: allein weiter.
    if (Z.z === "lauf" && performance.now() - letzte > 1000) { folgt = false; rest = 0; } else nachrechnen();
  } else if (nachlauf && (Z.z === "pause" || Z.z === "lauf" && DAUER[Z.t])) {
    for (rest += dt; rest >= TAKT && nachlauf; rest -= TAKT) gleite();
  } else if (Z.z === "lauf") {
    nachlauf = false;
    rest += dt;
    var t = DAUER[Z.t] || TAKT;
    while (rest >= t && Z.z === "lauf") { rest -= t; if (DAUER[Z.t]) einBlock(); else einBild(); }
  }
  if (jetzt - geschaut > 400) { geschaut = jetzt; zu = verdeckt(); if (gross.an) platziere(); }
  var marke = [zu, W.b_n(), Z.z, Z.t, Z.r, folgt, buch.length, document.hasFocus()].join();
  if (marke !== altMarke || malen) { altMarke = marke; malen = false; hole(); male(); }
  mausNach();
  if (G) zeigeTon(performance.now());
  // Ein Stand kann verlorengehen, wenn der Saal neu laedt. Darum immer wieder.
  if (PULT && jetzt - herz > 800) { herz = jetzt; gemeldet = ""; }
  sage(); melden();
}

// ── Die Mediensteuerung von typstage ──────────────────────────────────────
// Die Buehne meldet sich als Medium an, ein Schritt ist ein Block. typstage
// schickt jeden Befehl an genau ein Fenster: ans Pult, sobald sich dort etwas
// tut, sonst in den Saal. Der Stand geht vor dem Spiegel hinaus (`sage` vor
// `melden`), damit typstage weiss, wer fuehrt, ehe der Saal folgt.
var gesagt = "", stehtBei = 0, herz = 0, schluss = { r: "", n: 0 };
// Bei vollem Tempo rasen die Bloecke; dann steht die Anzeige, bis jemand anhaelt.
function bei() { if (Z.z !== "lauf" || DAUER[Z.t]) stehtBei = S ? S.bloecke : 0; return stehtBei; }
function sage() {
  var n = bei();
  // Wie lang ein Programm ist, weiss man erst, wenn es einmal zu Ende war.
  if (Z.z === "ende") schluss = { r: Z.r, n: n };
  var ende = Z.r && Z.r === schluss.r && n <= schluss.n ? schluss.n : null;
  var marke = [Z.z === "lauf", n, ende].join();
  if (marke === gesagt) return;
  gesagt = marke;
  parent.postMessage({ typstage: 1, medium: { titel: wort("Programm", "Program"), laeuft: Z.z === "lauf",
    stelle: n, ende: ende, schritt: wort("ein Block", "one block") } }, "*");
}
function befiehl(was, wert) {
  hole(); nimm(); Z.b++;
  if (was === "play") { if (Z.z !== "lauf") weiter(); }
  else if (was === "pause") { if (Z.z === "lauf") Z.z = "pause"; }
  else if (was === "zurueck") zurueck();
  else if (was === "vor") { if (Z.z !== "ende") einzeln(); }
  else if (was === "stelle") {
    var um = wert - bei();
    if (um < 0) { while (++um < 0 && pfad.length > 1) pfad.pop(); zurueck(); }
    for (; um > 0 && Z.z !== "ende"; um--) einzeln();
  }
  hole(); sage(); melden();
}

// ── typstage ──────────────────────────────────────────────────────────────
var gehoert = false, frisch = true;
function auftrag(a) {
  if (a.tu === "start") { starte(false); if (DATEN.tasten.length) window.focus(); }
  else if (a.tu === "stop") stoppe();
  else if (a.tu === "pause") { if (Z.z === "lauf") Z.z = "pause"; }
  else if (a.tu === "resume") weiter();
  else if (a.tu === "step") einzeln();
  else if (a.tu === "blick") { blick = DATEN.blicke[a.nr]; if (blick !== "stage") zuvor = blick; }
}
addEventListener("message", function (e) {
  var d = e.data;
  if (!d || d.typstage !== 1 || e.source !== parent) return;
  if (d.mass) { feinheit(d.px); if (gross.an) platziere(); return; }
  if (d.spiegel) { folge(d.stand); return; }
  if (d.medium) { befiehl(d.medium, d.wert); return; }
  // Die Folie ist fort: stehen bleiben und die Tasten zurueckgeben.
  if (d.stop) { if (Z.z === "lauf") Z.z = "pause"; folgt = false; frisch = true; abgeben(); return; }
  if (d.jobs) {
    var erst = !gehoert;
    gehoert = true;
    var alt = d.reset ? NaN : blick;
    if (d.reset) { bereit(); gesehen = ""; blick = zuvor = null; }
    d.jobs.forEach(auftrag);
    // Beim Betreten der Folie steht alles gleich da, danach faehrt es.
    if (blick !== alt) schau(frisch);
    frisch = false;
    if (erst) Z.e = 1;
  }
});
function melde(n) {
  if (gehoert || n > 60) return;
  parent.postMessage({ typstage: 1, ready: 1, spiegel: 1 }, "*");
  gesagt = ""; sage();
  setTimeout(melde, 150, n + 1);
}
lade().then(function () {
  var skala = 1;
  try { skala = parseFloat(frameElement.dataset.skala) || 1; } catch (x) {}
  feinheit(skala);
  requestAnimationFrame(takt);
  // Fuer Pruefungen von aussen.
  window.buehne = { get stand() { return S; }, get klang() { return K && K.bei == null ? note(performance.now() - K.ab) : null; }, get lauf() { return { gross: gross.an, lage: lage, r: Z.r, s: Z.s, z: Z.z, t: Z.t, n: W.b_n(), folgt: folgt, buch: buch }; } };
  melde(0);
}, function (e) { hinweis.hidden = false; hinweis.textContent = wort("Die Bühne konnte nicht starten: ", "The stage could not start: ") + e.message; });
})();
