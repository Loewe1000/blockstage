// Die Buehne im Rahmen. Vor diesem Text stehen DATEN (Programm, Bilder,
// Umrisse, Masse) und WASM, die Maschine als Base64.
//
// Der Lauf ist eine Funktion von Startwert, Eingaben und der Zahl der
// Teilschritte. Darauf beruht alles, was hier ueber zwei Fenster steht: Das
// Pult schickt diese drei Dinge, der Saal rechnet sie nach.
(function () {
"use strict";
var B = 480, H = 360, TAKT = 1000 / 30, GNADE = 1500;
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

// ── Aufbau ────────────────────────────────────────────────────────────────
var NS = "http://www.w3.org/2000/svg";
var marken = document.body.appendChild(document.createElementNS(NS, "svg"));
marken.id = "marken";
var buehne = neu("div", { id: "buehne" }, document.body);
buehne.style.cssText = "left:" + DATEN.buehne.x + "px;width:" + DATEN.buehne.b + "px;height:" + DATEN.buehne.h
  + "px;font-size:" + 16 * E + "px";
function leinwand() { var c = neu("canvas", {}, buehne); return { el: c, x: c.getContext("2d") }; }
var spurbild = leinwand(), figurbild = leinwand();
var blasen = neu("div", {}, buehne), werte = neu("div", { id: "werte" }, buehne);
werte.style.cssText = "left:" + 6 * E + "px;top:" + 6 * E + "px;font-size:" + 15 * E + "px";
var frage = neu("div", { id: "frage", hidden: "" }, buehne);
var feld = neu("input", { type: "text", autocomplete: "off", "aria-label": wort("Antwort", "Answer") }, frage);
neu("button", { type: "button", text: "OK" }, frage).addEventListener("click", antworte);

var leiste = neu("div", { id: "leiste" }, document.body);
leiste.style.cssText = "left:" + DATEN.buehne.x + "px;width:" + DATEN.buehne.b + "px;top:" + (DATEN.buehne.h + 7) + "px";
var ZEICHEN = {
  start: "<path d='M3 1.5V15' stroke='#2b3440' stroke-width='1.6' stroke-linecap='round'/><path d='M3.8 2.2h9.7l-2.6 3.4 2.6 3.4H3.8z' fill='#3a9a4b'/>",
  pause: "<path d='M4 3h3v10H4zM9 3h3v10H9z' fill='currentColor'/>",
  weiter: "<path d='M4 2.5 13 8l-9 5.5z' fill='currentColor'/>",
  schritt: "<path d='M2.5 3 9.5 8l-7 5zM11 3h2.4v10H11z' fill='currentColor'/>",
  stopp: "<path d='M3.5 3.5h9v9h-9z' fill='#c23b32'/>"
};
function knopf(name, titel, tu) {
  var k = neu("button", { type: "button", title: titel, "aria-label": titel, "data-tu": name }, leiste);
  k.innerHTML = "<svg viewBox='0 0 16 16'>" + ZEICHEN[name] + "</svg>";
  k.addEventListener("click", tu);
  return k;
}
var kStart = knopf("start", wort("Von vorn starten", "Start from the beginning"), function () { nimm(); starte(false); });
var kPause = knopf("pause", wort("Anhalten", "Pause"), function () { nimm(); if (Z.z === "lauf") Z.z = "pause"; else weiter(); });
var kSchritt = knopf("schritt", wort("Einen Block weiter", "One block"), function () { nimm(); einzeln(); });
var kStopp = knopf("stopp", wort("Stopp", "Stop"), function () { nimm(); stoppe(); });
var tempo = neu("div", { id: "tempo", role: "group", "aria-label": wort("Tempo", "Speed") }, leiste);
var TEMPI = [["block", wort("Block", "Block"), wort("Block für Block", "Block by block")],
             [0.5, "½×", wort("Halbes Tempo", "Half speed")], [1, "1×", wort("Volles Tempo", "Full speed")]];
var tKnoepfe = TEMPI.map(function (t) {
  var k = neu("button", { type: "button", text: t[1], title: t[2] }, tempo);
  k.addEventListener("click", function () { nimm(); Z.t = t[0]; });
  return k;
});
var stand = neu("div", { id: "stand" }, leiste);
// Ein Druck auf einen Knopf nimmt der Buehne die Tasten nicht weg.
leiste.addEventListener("pointerdown", function (e) { e.preventDefault(); window.focus(); });
leiste.addEventListener("mousedown", function (e) { e.preventDefault(); });

var paare = DATEN.umrisse.map(function (u) {
  return ["unten", "oben"].map(function (k) {
    var p = document.createElementNS(NS, "path");
    p.setAttribute("d", u[3]);
    p.setAttribute("class", k);
    p.setAttribute("transform", "translate(" + u[0] + " " + u[1] + ") scale(" + u[2] + ")");
    return p;
  });
});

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
// Startwert, Protokoll, dazu Zustand und Tempo.
var Z = { r: "", s: 1, z: "bereit", t: DATEN.tempo }, buch = [], gelesen = 0;
var folgt = false, zielN = 0, letzte = 0, abgelehnt = "", endeUm = -1e9, vorher = 0, rest = 0;

function lebt() { return W.b_lebt() !== 0; }
function zufall() { return Math.floor(Math.random() * 4294967295); }

function bereit() {
  W.b_zurueck();
  Z.r = ""; Z.z = "bereit"; Z.t = DATEN.tempo; buch = []; gelesen = 0; folgt = false; loslassen();
}
function starte(pause) {
  Z.r = zufall().toString(36); Z.s = DATEN.saat == null ? zufall() : DATEN.saat;
  Z.z = pause ? "pause" : "lauf"; buch = []; gelesen = 0; rest = 0; folgt = false;
  W.b_flagge(Z.s);
  haelt = {};
}
function stoppe() {
  if (Z.z !== "lauf" && Z.z !== "pause") return;
  notiere(["h"]); Z.z = "ende"; endeUm = performance.now();
}
function weiter() { if (Z.z === "pause") Z.z = "lauf"; else if (Z.z !== "lauf") starte(false); }
// Ein Block. Wartezeiten vergehen dabei sofort, denn an ihnen gibt es nichts
// zu sehen; nach fuenf Minuten Programmzeit ohne Block ist Schluss.
function einBlock() {
  for (var bilder = 0; bilder < 9000;) {
    var e = W.b_mikro();
    if (e === 1) return;
    if (e === 0) { if (!lebt()) Z.z = "ende"; return; }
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
    var e = W.b_mikro();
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
  else if (e[1] === "h") W.b_halt();
}
function notiere(e) { e.unshift(W.b_n()); buch.push(e); gelesen = buch.length; wende(e); }

// Hier greift jemand selbst ein. Was das Pult zu diesem Lauf noch schickt,
// gilt in diesem Fenster nicht mehr; ein neuer Lauf dort holt es zurueck.
function nimm() { if (folgt) { folgt = false; abgelehnt = Z.r; buch = buch.slice(0, gelesen); } }

// ── Zwei Fenster ──────────────────────────────────────────────────────────
// typstage traegt den Stand vom Pult in den Saal und nicht zurueck; im Saal
// verhallt diese Nachricht. Das Protokoll reist als Ende und alle Sekunde ganz.
var gemeldet = "", zaehler = 0;
function melden() {
  if (folgt || !Z.r) return;
  var n = W.b_n(), marke = [Z.r, Z.z, Z.t, n, buch.length].join();
  if (marke === gemeldet) return;
  gemeldet = marke;
  var ab = zaehler++ % 30 && Z.z === "lauf" ? Math.max(0, buch.length - 40) : 0;
  parent.postMessage({ typstage: 1, spiegel: DATEN.name,
    stand: { r: Z.r, s: Z.s, z: Z.z, t: Z.t, n: n, ab: ab, buch: buch.slice(ab) } }, "*");
}
function folge(m) {
  if (!m || !m.r || m.r === abgelehnt) return;
  letzte = performance.now();
  if (m.r !== Z.r) { Z.r = m.r; Z.s = m.s; buch = []; gelesen = 0; W.b_flagge(m.s); loslassen(); }
  else if (m.n < W.b_n()) { W.b_flagge(Z.s); gelesen = 0; }
  if (m.ab > buch.length) return;   // eine Luecke; das ganze Protokoll kommt gleich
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
  var r = buehne.getBoundingClientRect();
  return [Math.round((e.clientX - r.left) / r.width * B - B / 2), Math.round(H / 2 - (e.clientY - r.top) / r.height * H)];
}
var mausBild = -1;
function maus(e, immer) {
  if (!DATEN.maus || Z.z !== "lauf") return;
  if (!immer && (S && S.bild === mausBild || folgt)) return;
  if (S) mausBild = S.bild;
  var p = ort(e);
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
var fein = 0;
function feinheit(px) {
  var f = Math.min(4, Math.max(1, (px || 1) * (devicePixelRatio || 1)));
  if (f === fein) return;
  fein = f;
  [spurbild, figurbild].forEach(function (c) {
    c.el.width = Math.round(DATEN.buehne.b * f); c.el.height = Math.round(DATEN.buehne.h * f);
  });
  gemalt = -1; malen = true;
}
function flaeche(x) { var k = E * fein; x.setTransform(k, 0, 0, -k, B / 2 * k, H / 2 * k); }
function kostuem(x, f, k, px, py, dreh, groesse, spiegel) {
  var b = bilder[f][k], m = DATEN.programm.figuren[f].kostueme[k];
  if (!b || !b.complete || !b.naturalWidth) return;
  x.save();
  x.translate(px, py); x.rotate(-dreh * Math.PI / 180);
  x.scale((spiegel ? -1 : 1) * groesse / 100, -groesse / 100);
  x.drawImage(b, -m.b / 2, -m.h / 2, m.b, m.h);
  x.restore();
}
function maleSpur() {
  var x = spurbild.x;
  if (gemalt < 0) { x.setTransform(1, 0, 0, 1, 0, 0); x.clearRect(0, 0, spurbild.el.width, spurbild.el.height); gemalt = 0; }
  flaeche(x); x.lineCap = "round";
  for (; gemalt < spur.length; gemalt++) {
    var s = spur[gemalt];
    if (s[0] === 1) { kostuem(x, s[1], s[2], s[3], s[4], s[5], s[6], s[7]); continue; }
    var p = s[4];
    x.globalAlpha = s[2]; x.strokeStyle = x.fillStyle = s[1]; x.lineWidth = s[3];
    x.beginPath();
    if (p[0] === p[2] && p[1] === p[3]) { x.arc(p[0], p[1], s[3] / 2, 0, 7); x.fill(); }
    else { x.moveTo(p[0], p[1]); x.lineTo(p[2], p[3]); x.stroke(); }
    x.globalAlpha = 1;
  }
}
var altBlasen = "", altWerte = "", altMarken = "", altStand = "", altFrage = null;
function male() {
  maleSpur();
  var x = figurbild.x;
  x.setTransform(1, 0, 0, 1, 0, 0); x.clearRect(0, 0, figurbild.el.width, figurbild.el.height);
  flaeche(x);
  for (var i = S.figuren.length - 1; i >= 0; i--) {
    var f = S.figuren[i];
    if (f.sichtbar) kostuem(x, i, f.kostuem, f.x, f.y, f.dreh, f.groesse, f.spiegel);
  }
  maleBlasen();
  var w = S.variablen.filter(function (v) { return v.da; });
  var marke = JSON.stringify(w);
  if (marke !== altWerte) {
    altWerte = marke; werte.textContent = "";
    w.forEach(function (v) { var d = neu("div", { text: v.name + " " }, werte); neu("b", { text: v.anzeige }, d); });
  }
  if ((S.frage || null) !== altFrage) {
    altFrage = S.frage || null; frage.hidden = altFrage === null;
    if (altFrage !== null && document.hasFocus()) feld.focus();
  }
  maleMarken(); maleStand();
}
function maleBlasen() {
  var l = [];
  S.figuren.forEach(function (f, i) {
    var t = f.blase || (i === 0 && S.frage) || null;
    if (t && f.sichtbar) l.push([i, t, !!f.denkt, f.x, f.y, f.groesse, f.kostuem]);
  });
  var marke = JSON.stringify(l);
  if (marke === altBlasen) return;
  altBlasen = marke; blasen.textContent = "";
  l.forEach(function (b) {
    var m = DATEN.programm.figuren[b[0]].kostueme[b[6]], hb = m.b * b[5] / 200 * .7, hh = m.h * b[5] / 200 * .7;
    var d = neu("div", { class: "blase" + (b[2] ? " denkt" : ""), text: b[1] }, blasen);
    d.style.fontSize = 17 * E + "px";
    var br = d.offsetWidth, ho = d.offsetHeight, links = (B / 2 + b[3] + hb) * E;
    if (links + br > DATEN.buehne.b) links = (B / 2 + b[3] - hb) * E - br;
    d.style.left = Math.max(2, links) + "px";
    d.style.top = Math.max(2, (H / 2 - b[4] - hh) * E - ho) + "px";
  });
}
function maleMarken() {
  var z = [];
  if (Z.z === "lauf" && Z.t !== "block") z = S.zeilen;
  else if (Z.z === "lauf" || Z.z === "pause") z = S.schritt ? [S.schritt] : [];
  var marke = z.join();
  if (marke === altMarken) return;
  altMarken = marke; marken.textContent = "";
  z.forEach(function (n) { var p = paare[n - 1]; if (p) { marken.appendChild(p[0]); marken.appendChild(p[1]); } });
}
function rund(z) { return String(Math.round(z * 10) / 10).replace(".", DE ? "," : "."); }
function maleStand() {
  var f = S.figuren[0], t, lang, warnt = false;
  if (S.meldung) { t = lang = wort("Ein Block ruft sich endlos selbst auf.", "A block calls itself forever."); warnt = true; }
  else if (Z.z === "lauf" && DATEN.tasten.length && !folgt) {
    if (document.hasFocus()) { t = wort("Tasten: Bühne", "Keys: stage"); lang = wort("Esc gibt die Tasten der Folie zurück", "Esc gives the keys back to the slides"); }
    else { t = wort("Tasten: Folie", "Keys: slides"); lang = wort("Ein Klick auf die Bühne gibt ihr die Tasten", "Click the stage to give it the keys"); }
  }
  else {
    t = "x " + rund(f.x) + "  y " + rund(f.y) + "  " + rund(f.richtung) + "°";
    lang = wort("Ort und Richtung der Figur", "Position and direction of the figure");
  }
  var marke = [t, warnt, Z.z, Z.t].join("|");
  if (marke === altStand) return;
  altStand = marke;
  stand.textContent = t; stand.title = DATEN.uebersprungen.join("\n") || lang; stand.className = warnt ? "warnt" : "";
  var l = Z.z === "lauf";
  kPause.innerHTML = "<svg viewBox='0 0 16 16'>" + (l ? ZEICHEN.pause : ZEICHEN.weiter) + "</svg>";
  kPause.title = l ? wort("Anhalten", "Pause") : wort("Weiterlaufen", "Resume");
  kPause.setAttribute("aria-label", kPause.title);
  kPause.disabled = !l && Z.z !== "pause";
  kStopp.disabled = !l && Z.z !== "pause";
  tKnoepfe.forEach(function (k, i) { k.setAttribute("aria-pressed", String(TEMPI[i][0] === Z.t)); });
}

// ── Takt ──────────────────────────────────────────────────────────────────
var altMarke = "";
function takt(jetzt) {
  requestAnimationFrame(takt);
  // Nach einer Pause des Fensters wird nichts nachgeholt.
  var dt = Math.min(100, jetzt - vorher);
  vorher = jetzt;
  if (folgt) {
    // Schweigt das Pult mitten im Lauf, ist es zu oder verdeckt: allein weiter.
    if (Z.z === "lauf" && performance.now() - letzte > 1000) { folgt = false; rest = 0; } else nachrechnen();
  } else if (Z.z === "lauf") {
    rest += dt;
    var t = Z.t === "block" ? 350 : TAKT / Z.t;
    while (rest >= t && Z.z === "lauf") { rest -= t; if (Z.t === "block") einBlock(); else einBild(); }
  }
  var marke = [W.b_n(), Z.z, Z.t, Z.r, folgt, buch.length, document.hasFocus()].join();
  if (marke !== altMarke || malen) { altMarke = marke; malen = false; hole(); male(); }
  melden();
}

// ── typstage ──────────────────────────────────────────────────────────────
var gehoert = false;
function auftrag(a) {
  if (a.tu === "start") { starte(false); if (DATEN.tasten.length) window.focus(); }
  else if (a.tu === "stop") stoppe();
  else if (a.tu === "pause") { if (Z.z === "lauf") Z.z = "pause"; }
  else if (a.tu === "resume") weiter();
  else if (a.tu === "step") einzeln();
}
addEventListener("message", function (e) {
  var d = e.data;
  if (!d || d.typstage !== 1 || e.source !== parent) return;
  if (d.mass) { feinheit(d.px); return; }
  if (d.spiegel) { folge(d.stand); return; }
  // Die Folie ist fort: stehen bleiben und die Tasten zurueckgeben.
  if (d.stop) { if (Z.z === "lauf") Z.z = "pause"; folgt = false; abgeben(); return; }
  if (d.jobs) {
    gehoert = true;
    if (d.reset) bereit();
    d.jobs.forEach(auftrag);
  }
});
function melde(n) {
  if (gehoert || n > 60) return;
  parent.postMessage({ typstage: 1, ready: 1, spiegel: 1 }, "*");
  setTimeout(melde, 150, n + 1);
}
lade().then(function () {
  var skala = 1;
  try { skala = parseFloat(frameElement.dataset.skala) || 1; } catch (x) {}
  feinheit(skala);
  requestAnimationFrame(takt);
  // Fuer Pruefungen von aussen.
  window.buehne = { get stand() { return S; }, get lauf() { return { r: Z.r, s: Z.s, z: Z.z, t: Z.t, n: W.b_n(), folgt: folgt, buch: buch }; } };
  melde(0);
}, function (e) { stand.textContent = wort("Die Bühne konnte nicht starten: ", "The stage could not start: ") + e.message; });
})();
