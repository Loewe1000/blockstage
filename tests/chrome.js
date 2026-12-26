// Die Buehne im echten Chrome: Tasten, Stopp, Einzelschritt, Endlosschleife,
// verlassene Folien, zwei Buehnen, Saal und Pult.
//
//   node tests/chrome.js build/chrome.html
//
// Braucht `cdp.js` aus typstage; sein Ort steht in CDP oder im Checkout daneben.
const path = require("path"), os = require("os"), fs = require("fs"), { pathToFileURL } = require("url");
const { starte, schlaf, chromePfad } = require([process.env.CDP,
  path.join(os.homedir(), ".claude/skills/typstage/scripts/cdp.js")].find(p => p && fs.existsSync(p)));
const datei = pathToFileURL(path.resolve(process.argv[2])).href;
let gut = 0, schlecht = 0;
function pruefe(was, ja, sonst) { if (ja) gut++; else { schlecht++; console.log("FEHLER " + was + ": " + JSON.stringify(sonst)); } }

// Die n-te Buehne der sichtbaren Folie, von aussen.
const RAHMEN = `(() => { const l = [...document.querySelectorAll("iframe")].filter(f => { const r = f.getBoundingClientRect(), s = getComputedStyle(f);
  return f.contentWindow && f.contentWindow.buehne && r.width > 50 && f.checkVisibility({ visibilityProperty: true, opacityProperty: true }); }); return l; })()`;
const FEHLER = "window.__f=[];addEventListener('error',e=>window.__f.push(e.message));addEventListener('unhandledrejection',e=>window.__f.push(String(e.reason)));";
async function mit(tu) {
  const c = await starte(chromePfad());
  try {
    await c.ruf("Page.addScriptToEvaluateOnNewDocument", { source: FEHLER });
    const h = {
      c,
      auf: async (f, s) => { await c.navigiere("about:blank"); await c.navigiere(datei + "#slide-" + f + "-" + s); await h.bis(`${RAHMEN}.length > 0`); await schlaf(500); },
      bis: async (a, ms, k) => { const ende = Date.now() + (ms || 15000); let w; do { try { w = await (k || c).ev(a); } catch (e) { w = false; } if (w) return w; await schlaf(60); } while (Date.now() < ende); return false; },
      lies: (n, k) => (k || c).ev(`(() => { const f = ${RAHMEN}[${n || 0}]; if (!f) return null; const b = f.contentWindow.buehne; return { ...b.lauf, x: b.stand.figuren[0].x, y: b.stand.figuren[0].y, bild: b.stand.bild, bloecke: b.stand.bloecke, meldung: b.stand.meldung, frage: b.stand.frage, blase: b.stand.figuren[0].blase, geraet: b.stand.geraet, schritt: b.stand.schritt, variablen: b.stand.variablen, figuren: b.stand.figuren, spur: null, welt: b.stand.welt, zeilen: b.stand.zeilen }; })()`),
      // Ein echter Mausklick, denn nachgebaute nimmt der Saal nicht an.
      knopf: (tu, k) => h.maus(`[data-tu=${tu}]`, k),
      maus: async (wo, k, anteil, arten) => {
        const [x, y] = await (k || c).ev(`(() => { const f = ${RAHMEN}[0], a = f.getBoundingClientRect(), s = a.width / f.contentWindow.innerWidth,
          b = f.contentDocument.querySelector('${wo}').getBoundingClientRect(); return [a.left + (b.left + b.width * ${anteil || .5}) * s, a.top + (b.top + b.height / 2) * s]; })()`);
        for (const type of arten || ["mouseMoved", "mousePressed", "mouseReleased"])
          await (k || c).ruf("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", clickCount: type === "mouseMoved" ? 0 : 1 });
      },
      auftrag: tu => c.ev(`${RAHMEN}[0].contentWindow.postMessage({ typstage: 1, jobs: [{ tu: "${tu}" }] }, "*")`),
      ort: () => c.ev("location.hash"),
      runter: k => c.ruf("Input.dispatchKeyEvent", { type: "keyDown", key: k, code: k, windowsVirtualKeyCode: { ArrowRight: 39, ArrowUp: 38 }[k] || 0 }),
      hoch: k => c.ruf("Input.dispatchKeyEvent", { type: "keyUp", key: k, code: k, windowsVirtualKeyCode: { ArrowRight: 39, ArrowUp: 38 }[k] || 0 }),
      fehler: k => (k || c).ev(`(window.__f || []).concat(...[...document.querySelectorAll("iframe")].map(f => { try { return f.contentWindow.__f || []; } catch (e) { return []; } }))`),
    };
    await tu(h);
    const f = await h.fehler();
    pruefe("keine Skriptfehler", f.length === 0, f);
  } finally { await c.ende(); }
}

async function tasten(h) {
  await h.auf(2, 1);
  pruefe("wartet vor dem Schritt", (await h.lies()).z === "bereit", await h.lies());
  await h.c.taste("ArrowRight");
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "lauf"`);
  let ort = await h.ort();
  pruefe("Schritt 2 startet", /2-2$/.test(ort) && (await h.lies()).z === "lauf", ort);
  await h.runter("ArrowRight"); await schlaf(400); await h.hoch("ArrowRight"); await schlaf(150);
  let a = await h.lies();
  pruefe("Pfeil bewegt die Figur", a.x > 20, a.x);
  pruefe("Pfeil blaettert dabei nicht", await h.ort() === ort, await h.ort());
  await schlaf(200);
  pruefe("losgelassen steht sie", (await h.lies()).x === a.x, a.x);
  await h.auftrag("stop"); await schlaf(100);
  await h.c.taste("ArrowRight"); await schlaf(200);
  pruefe("kurz nach dem Ende blaettert die Taste nicht", await h.ort() === ort, await h.ort());
  await h.knopf("haupt"); await schlaf(200);
  await h.c.taste("Escape"); await schlaf(200);
  const x = (await h.lies()).x;
  await h.c.taste("ArrowRight"); await schlaf(1200);
  pruefe("nach Esc blaettert sie wieder", await h.ort() !== ort, await h.ort());
  pruefe("und bewegt nichts", x === 0, x);
  pruefe("verlassene Folie haelt an", await h.c.ev(`[...document.querySelectorAll("iframe")].every(f => !f.contentWindow.buehne || f.contentWindow.buehne.lauf.z !== "lauf")`), "laeuft noch");
}
async function endlos(h) {
  await h.auf(3, 2);
  await h.bis(`(${RAHMEN}[0]||{contentWindow:{}}).contentWindow.buehne.lauf.z === "lauf"`);
  const bilder = await h.c.ev(`new Promise(r => { let n = 0, t0 = performance.now(), m = 0, v = t0; (function f(t) { n++; const j = performance.now(); m = Math.max(m, j - v); v = j; j - t0 < 2000 ? requestAnimationFrame(f) : r({ n, m }); })(); })`);
  const s = await h.lies();
  pruefe("Seite bleibt fluessig", bilder.n > 60 && bilder.m < 300, bilder);
  console.log("   Endlosschleife: " + bilder.n + " Bilder in 2 s, laengste Luecke " + Math.round(bilder.m) + " ms, Programmbild " + s.bild);
  await h.knopf("haupt"); await schlaf(150);
  const b = (await h.lies()).bild; await schlaf(200);
  pruefe("Pause haelt an", (await h.lies()).z === "pause" && (await h.lies()).bild === b, await h.lies());
}
async function frage(h) {
  await h.auf(4, 2);
  await h.bis(`!!${RAHMEN}[0].contentWindow.buehne.stand.frage`);
  await h.c.ev(`${RAHMEN}[0].contentWindow.focus(), ${RAHMEN}[0].contentDocument.querySelector("#frage input").focus()`);
  const ort = await h.ort();
  for (const k of ["A", "d", "a", " "]) await h.c.taste(k);
  pruefe("Tippen blaettert nicht", await h.ort() === ort, await h.ort());
  await h.c.taste("Enter"); await h.bis(`!!${RAHMEN}[0].contentWindow.buehne.stand.figuren[0].blase`, 3000);
  pruefe("Antwort kommt an", /^Hallo Ada/.test((await h.lies()).blase || ""), (await h.lies()).blase);
  // Zwei Buehnen auf einer Folie.
  await h.auf(5, 2); await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "ende"`);
  pruefe("nur die erste laeuft", (await h.lies(0)).x === 50 && (await h.lies(1)).x === 0, [(await h.lies(0)).x, (await h.lies(1)).x]);
  await h.c.taste("ArrowRight"); await h.bis(`${RAHMEN}[1].contentWindow.buehne.lauf.z === "ende"`, 3000);
  pruefe("dann die zweite", (await h.lies(1)).x === 70, (await h.lies(1)).x);
}
async function einzeln(h) {
  await h.auf(6, 1);
  const x = [];
  for (let i = 0; i < 4; i++) { await h.c.taste("ArrowRight"); await schlaf(900); x.push((await h.lies()).x); }
  pruefe("ein Block je Klick", x.join() === "0,10,10,20", x);
  await h.c.taste("ArrowLeft"); await schlaf(900); await h.c.taste("ArrowLeft"); await schlaf(900);
  pruefe("Zurueckblaettern stellt den Stand her", (await h.lies()).x === 10, (await h.lies()).x);
  await h.knopf("vor"); await h.knopf("vor"); await schlaf(200);
  pruefe("Knopf fuer den Einzelschritt", (await h.lies()).x === 20, (await h.lies()).x);
  await h.knopf("zurueck"); await schlaf(100);
  pruefe("ein Block zurueck", (await h.lies()).x === 10, (await h.lies()).x);
  await h.knopf("neu"); await schlaf(100);
  pruefe("zurueck zum Anfang", (await h.lies()).z === "bereit" && (await h.lies()).x === 0, await h.lies());
  await h.knopf("haupt"); await schlaf(1200);
  pruefe("mittleres Tempo: nach 1,2 s zwei Bloecke", (await h.lies()).bloecke === 2, (await h.lies()).bloecke);
}
async function gleiten(h) {
  await h.auf(8, 1);
  await h.knopf("vor"); await h.knopf("vor"); await schlaf(80);
  pruefe("gehe springt wie in Scratch", (await h.lies()).x === 50, (await h.lies()).x);
  await h.knopf("vor"); await schlaf(450);
  const x = (await h.lies()).x;
  pruefe("gleite ist unterwegs", x > 60 && x < 140, x);
  await schlaf(900);
  pruefe("und kommt an", (await h.lies()).x === 150 && (await h.lies()).z === "pause", (await h.lies()).x);
  await h.knopf("vor"); await schlaf(100);
  pruefe("danach der naechste Block", (await h.lies()).x === 160, (await h.lies()).x);
}
const n = l => l.variablen.find(v => v.name === "n").wert;
const HERZ = "0101011111111110111000100", leds = l => l.geraet.led.map(x => x ? 1 : 0).join("");
async function calliope(h) {
  await h.auf(9, 1);
  await h.maus("[data-knopf=a]"); await schlaf(300);
  pruefe("ein Druck schaltet den Calliope ein und zählt", (await h.lies()).z === "lauf" && n(await h.lies()) === "1", await h.lies());
  await h.maus("[data-knopf=a]", null, .5, ["mouseMoved", "mousePressed"]); await schlaf(150);
  pruefe("gehalten: gedrückt gezeichnet, noch kein Ereignis", (await h.lies()).geraet.unten.join() === "a" && n(await h.lies()) === "1", (await h.lies()).geraet.unten);
  await h.maus("[data-knopf=a]", null, .5, ["mouseReleased"]); await schlaf(150);
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.stand.variablen[0].wert === "2"`, 2000);
  pruefe("losgelassen: Ereignis", n(await h.lies()) === "2", n(await h.lies()));
  await h.maus("[data-knopf=ab]"); await schlaf(150);
  pruefe("A+B", n(await h.lies()) === "102", n(await h.lies()));
  const ort = await h.ort();
  await h.c.taste("a"); await schlaf(900);
  pruefe("Taste a drückt Knopf A", n(await h.lies()) === "103", n(await h.lies()));
  pruefe("und bleibt auf der Folie", await h.ort() === ort, await h.ort());
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.stand.bild > 0 && !${RAHMEN}[0].contentWindow.buehne.stand.zeilen.includes(6)`, 8000);
  await h.maus("[data-geste=shake]");
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.stand.geraet.ton === 440`, 9000);
  pruefe("schütteln zeigt das Herz und spielt", leds(await h.lies()) === HERZ && (await h.lies()).geraet.ton === 440, (await h.lies()).geraet);
  const licht = async k => (await h.lies(0, k)).variablen.find(v => v.name === "Licht").wert;
  pruefe("Fühler beginnt wie angegeben", await licht() === "40", await licht());
  await h.maus("[data-fuehler=light]", null, .9); await schlaf(200);
  pruefe("Regler verstellt den Fühler", +await licht() > 200, await licht());
  if (process.env.BILDC) fs.writeFileSync(process.env.BILDC, Buffer.from(await h.c.bild(), "base64"));
  // Block fuer Block: Laufschrift laeuft trotzdem durch.
  await h.auf(10, 1);
  await h.c.taste("ArrowRight"); await schlaf(300); await h.c.taste("ArrowRight"); await schlaf(300);
  pruefe("zwei Schritte: Herz", leds(await h.lies()) === HERZ && (await h.lies()).schritt === 2, await h.lies());
  await h.c.taste("ArrowRight"); await schlaf(300); await h.c.taste("ArrowRight"); await schlaf(900);
  const m = leds(await h.lies()); await schlaf(400);
  pruefe("Laufschrift bewegt sich im Einzelschritt", m !== leds(await h.lies()) && (await h.lies()).z === "pause", [m, leds(await h.lies())]);
}
async function calliopepult(h) {
  await h.auf(9, 1); await h.c.taste("n");
  const p = await h.c.zweites(); await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1500); await p.taste("m"); await schlaf(600);
  await h.knopf("haupt", p); await schlaf(400);
  for (let i = 0; i < 2; i++) { await h.maus("[data-knopf=a]", p); await schlaf(900); }
  await h.maus("[data-fuehler=light]", p, .8); await schlaf(300);
  await h.maus("[data-geste=shake]", p); await schlaf(500);
  await h.knopf("haupt", p); await schlaf(600);
  const a = await h.lies(0, p), b = await h.lies();
  pruefe("Knopf A am Pult: zwei Drücke", n(a) === "2", n(a));
  pruefe("Saal zeigt denselben Calliope", a.n === b.n && JSON.stringify(a.geraet) === JSON.stringify(b.geraet) && n(b) === "2" && a.geraet.fuehler[1] > 150, [a.n, b.n, a.geraet, b.geraet]);
  const f = await h.fehler(p); pruefe("keine Skriptfehler am Pult", f.length === 0, f);
}
async function welten(h) {
  await h.auf(11, 1);
  await h.knopf("vor"); await h.knopf("vor"); await h.knopf("vor"); await schlaf(400);
  let w = (await h.lies()).welt;
  pruefe("Roboter trägt nach drei Blöcken eins", w.robo[0] === 2 && w.tasche === 1, w);
  pruefe("und steht auch dort", await h.c.ev(`(() => { const d = ${RAHMEN}[0].contentDocument, g = d.querySelector("#buehne>svg>g>g:nth-child(3)"); return /translate\\(100px/.test(g.style.transform); })()`), "Ort der Figur");
  await h.knopf("vor"); await h.knopf("vor"); await schlaf(400);
  const t = await h.c.ev(`${RAHMEN}[0].contentDocument.querySelector("#ergebnis").textContent + "/" + ${RAHMEN}[0].contentDocument.querySelector("#ergebnis").className`);
  pruefe("Wand: Satz unter dem Gitter", t === "Halt: Da steht ein Hindernis./schlecht", t);
  if (process.env.BILDW) fs.writeFileSync(process.env.BILDW + "1.png", Buffer.from(await h.c.bild(), "base64"));
  await h.knopf("zurueck"); await schlaf(200);
  pruefe("ein Block zurück: geschafft", (await h.lies()).welt.ergebnis === undefined || (await h.lies()).welt.robo[0] === 3, (await h.lies()).welt);
  await h.knopf("neu"); await schlaf(200);
  pruefe("Anfang: die Murmel liegt wieder da", (await h.lies()).welt.tasche === 0 && (await h.lies()).welt.robo[0] === 0, (await h.lies()).welt);
  await h.auf(12, 1);
  for (let i = 0; i < 3; i++) { await h.c.taste("ArrowRight"); await schlaf(500); }
  let l = await h.lies();
  pruefe("Schildkröte: drei Schritte", l.schritt === 3 && Math.round(l.y) === 50 && Math.round(l.figuren[0].richtung) === 90, l);
  if (process.env.BILDW) fs.writeFileSync(process.env.BILDW + "2.png", Buffer.from(await h.c.bild(), "base64"));
  await h.auf(13, 1);
  await h.maus("[data-knopf=logo]"); await schlaf(400);
  pruefe("Logo zählt", n(await h.lies()) === "1", (await h.lies()).variablen);
  await h.maus("[data-fuehler=compass]", null, .9); await schlaf(300);
  pruefe("Kompassregler", +(await h.lies()).variablen.find(v => v.name === "w").wert > 250, (await h.lies()).variablen);
  if (process.env.BILDW) fs.writeFileSync(process.env.BILDW + "3.png", Buffer.from(await h.c.bild(), "base64"));
  // Open Roberta fragt ab: Ein kurzer Klick muss beim langsamen Zusehen ankommen.
  await h.auf(14, 1);
  await h.knopf("haupt"); await schlaf(1500);
  await h.maus("[data-knopf=a]");
  await h.bis(`+${RAHMEN}[0].contentWindow.buehne.stand.variablen[0].wert > 0`, 6000);
  pruefe("kurzer Klick beim Zusehen kommt an", +n(await h.lies()) >= 1, (await h.lies()).variablen);
  await schlaf(3000);
  pruefe("und lässt wieder los", !(await h.lies()).geraet.unten.length, (await h.lies()).geraet.unten);
  await h.knopf("haupt"); await schlaf(200);
  await h.maus("[data-knopf=a]"); await schlaf(200);
  pruefe("angehalten bleibt die Taste unten", (await h.lies()).geraet.unten.join() === "a", (await h.lies()).geraet.unten);
  const v = +n(await h.lies());
  for (let i = 0; i < 5; i++) { await h.knopf("vor"); await schlaf(150); }
  pruefe("und wirkt im Einzelschritt", +n(await h.lies()) > v, [v, n(await h.lies())]);
  if (process.env.BILDW) fs.writeFileSync(process.env.BILDW + "4.png", Buffer.from(await h.c.bild(), "base64"));
  await h.maus("[data-knopf=a]"); await schlaf(200);
  pruefe("noch ein Klick lässt sie los", !(await h.lies()).geraet.unten.length, (await h.lies()).geraet.unten);
}
async function pult(h) {
  await h.auf(7, 1);
  await h.c.taste("n");
  const p = await h.c.zweites();
  await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1500);
  pruefe("Pult nennt den Zeiger, solange der Stift davor liegt", /Taste M/.test(await p.ev(`${RAHMEN}[0].contentDocument.querySelector("#hinweis").textContent`)), "kein Hinweis");
  await p.taste("m"); await schlaf(600);
  pruefe("im Zeigermodus kein Hinweis", await p.ev(`${RAHMEN}[0].contentDocument.querySelector("#hinweis").hidden`), "noch da");
  await p.taste("ArrowRight");
  const z = `${RAHMEN}[0].contentWindow.buehne.lauf.z === "lauf"`;
  pruefe("Pult laeuft", await h.bis(z, 6000, p), await h.lies(0, p).catch(String));
  pruefe("Saal laeuft mit", await h.bis(z, 6000), await h.lies());
  pruefe("Bloecke am Pult nicht verdeckt", await p.ev(`getComputedStyle(${RAHMEN}[0]).colorScheme`) === "light", "Farbschema");
  await schlaf(500); await p.ev(`${RAHMEN}[0].contentWindow.focus()`);
  await p.ruf("Input.dispatchKeyEvent", { type: "keyDown", key: "ArrowUp", code: "ArrowUp", windowsVirtualKeyCode: 38 }); await schlaf(500);
  await p.ruf("Input.dispatchKeyEvent", { type: "keyUp", key: "ArrowUp", code: "ArrowUp", windowsVirtualKeyCode: 38 }); await schlaf(1500);
  await h.knopf("haupt", p); await schlaf(800);
  const a = await h.lies(0, p), b = await h.lies();
  pruefe("gleicher Startwert", a.s === b.s, [a.s, b.s]);
  pruefe("Tastendruck am Pult wirkt", a.y > 0, a.y);
  pruefe("Saal zeigt dasselbe wie das Pult", a.n === b.n && JSON.stringify(a.figuren) === JSON.stringify(b.figuren), [a.n, b.n, a.figuren, b.figuren]);
  if (process.env.BILD) fs.writeFileSync(process.env.BILD, Buffer.from(await p.bild(), "base64"));
  await h.knopf("zurueck", p); await schlaf(500);
  pruefe("Schritt zurueck kommt im Saal an", (await h.lies(0, p)).n < a.n && (await h.lies(0, p)).n === (await h.lies()).n, [a.n, (await h.lies()).n]);
  await h.knopf("neu", p);
  const t0 = Date.now(), an = await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "bereit"`, 4000);
  pruefe("Anfang kommt im Saal an", an, [(await h.lies()).z, (await h.lies(0, p)).z]);
  if (Date.now() - t0 > 500) console.log("   Anfang im Saal nach " + (Date.now() - t0) + " ms");
  await h.knopf("haupt", p); await schlaf(900);
  await h.knopf("haupt", p); await schlaf(500);
  const d = await h.lies(0, p), e = await h.lies();
  pruefe("Start und Pause mit der Maus am Pult", d.z === "pause" && d.n > 0 && e.folgt && d.r === e.r && d.n === e.n && JSON.stringify(d.figuren) === JSON.stringify(e.figuren), [d.z, d.r, e.r, d.n, e.n, e.folgt]);
  const f = await h.fehler(p); pruefe("keine Skriptfehler am Pult", f.length === 0, f);
}
const marken = `${RAHMEN}[0].contentDocument.querySelector("#marken").childElementCount`;
async function geraete(h) {
  // Block fuer Block haengt keine Note der Melodie im Hintergrund.
  await h.auf(15, 1);
  await h.c.ev(`(() => { const b = ${RAHMEN}[0].contentWindow.buehne, o = window.__noten = {}; let v = []; (function f() { const j = performance.now(), n = b.klang; if (n) o[n[0]] = (o[n[0]] || 0) + (n[0] === v[0] ? j - v[1] : 0); v = [n && n[0], j]; requestAnimationFrame(f); })(); })()`);
  await h.knopf("haupt");
  await h.bis("(window.__noten[523] || 0) > 150", 8000); await schlaf(300);
  const l = await h.c.ev("window.__noten");
  const d = Object.values(l);
  pruefe("vier Noten, alle gleich lang", d.length === 4 && d.every(x => x > 150 && x < 330), l);
  await schlaf(2500);
  pruefe("horcht nur noch: kein Block markiert", (await h.lies()).z === "lauf" && await h.c.ev(marken) === 0, await h.lies());
  const dreh = `getComputedStyle(${RAHMEN}[0].contentDocument.querySelector("#platte>svg")).transform`;
  await h.maus("[data-geste=shake]"); await schlaf(150);
  pruefe("geschüttelt wackelt der Calliope", await h.c.ev(dreh) !== "none", await h.c.ev(dreh));
  await schlaf(1000);
  pruefe("und steht wieder still", await h.c.ev(dreh) === "none", await h.c.ev(dreh));
  // Angesteckte Werte gehoeren zur Umrandung.
  await h.auf(16, 1);
  await h.knopf("vor"); await h.knopf("vor"); await schlaf(200);
  pruefe("Bedingung mit umrandet", await h.c.ev(`${RAHMEN}[0].contentDocument.querySelectorAll("#marken g .oben").length`) === 2, "ein Umriss");
}
async function medien(h, pult) {
  await h.auf(6, 1);
  let p = h.c;
  if (pult) {
    await h.c.taste("n"); p = await h.c.zweites(); await p.ev(FEHLER);
    await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1800);
  }
  const wo = pult ? "Pult: " : "Saal: ", x = async () => [(await h.lies()).x, (await h.lies()).bloecke, (await h.lies()).z].join();
  const beide = async (was, soll) => { await schlaf(700); const a = await x(), b = await h.lies(0, p);
    pruefe(wo + was, a === soll && [b.x, b.bloecke, b.z].join() === soll, [a, b.x, b.bloecke, b.z]); };
  await p.taste("l"); await p.taste("l"); await beide("l geht zwei Blöcke vor", "10,2,pause");
  await p.taste("j"); await beide("j geht einen zurück", "0,1,pause");
  await p.taste("k"); await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "lauf"`, 2000);
  pruefe(wo + "k lässt laufen", (await h.lies()).z === "lauf", await h.lies());
  await p.taste("k"); await schlaf(600);
  pruefe(wo + "k hält an", (await h.lies()).z === "pause" && (await h.lies(0, p)).z === "pause", [(await h.lies()).z, (await h.lies(0, p)).z]);
  for (let i = 0; i < 6; i++) { await p.taste("l"); await schlaf(400); }
  await beide("am Ende ist Schluss", "30,5,ende".replace("30,5", (await h.lies()).x + "," + (await h.lies()).bloecke));
  pruefe(wo + "am Ende kein Block markiert", await h.c.ev(marken) === 0, "noch eine Marke");
  if (pult) {
    if (process.env.BILDM) fs.writeFileSync(process.env.BILDM, Buffer.from(await p.bild(), "base64"));
    // Die drei Knöpfe neben der Folie, auch mitten im Lauf und mit einem Stand, der schon alt ist.
    const taste = async k => { const [x, y] = await p.ev(`(() => { const b = [...document.querySelectorAll("button")].find(b => b.offsetWidth && (b.title + b.getAttribute("aria-label")).includes("(${k})")).getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2]; })()`);
      for (const type of ["mousePressed", "mouseReleased"]) await p.ruf("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 }); };
    await taste("j"); await schlaf(700);
    const e = (await h.lies()).bloecke;
    await taste("j"); await schlaf(700);
    pruefe("Knopf zurück", (await h.lies()).bloecke === e - 1 && (await h.lies(0, p)).bloecke === e - 1, [e, (await h.lies()).bloecke]);
    await taste("k"); await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "lauf"`, 2000); await h.bis(`${RAHMEN}[0].contentWindow.buehne.stand.bloecke === ${e}`, 3000);
    const v = (await h.lies()).bloecke;
    await taste("j"); await schlaf(700);
    pruefe("Knopf zurück mitten im Lauf", (await h.lies()).z === "pause" && (await h.lies()).bloecke === v - 1 && (await h.lies(0, p)).bloecke === v - 1, [v, await h.lies()]);
    await taste("l"); await schlaf(700);
    pruefe("Knopf vor", (await h.lies()).bloecke === v && (await h.lies(0, p)).bloecke === v, [v, (await h.lies()).bloecke]);
    await p.taste("m"); await schlaf(300); let zurueck = 0;
    // Der Saal meldet nach dem Zurücksetzen noch kurz den alten Stand; das Pult darf ihm nicht folgen.
    for (let i = 0; i < 8; i++) {
      await h.knopf("vor", p); await h.knopf("vor", p); await h.knopf("vor", p); await schlaf(330 + 37 * i);
      await h.knopf("neu", p); await schlaf(450);
      if ((await h.lies(0, p)).z === "bereit" && (await h.lies()).z === "bereit") zurueck++;
    }
    pruefe("Anfang bleibt Anfang", zurueck === 8, zurueck); 
    // Von Hand am Pult bedient, darf der alte Stand des Saals nichts zuruecknehmen.
    await h.knopf("haupt", p); await schlaf(1300);
    pruefe("Maus am Pult: läuft weiter", (await h.lies(0, p)).z === "lauf" && (await h.lies()).z === "lauf", [(await h.lies(0, p)).z, (await h.lies()).z]);
    const f = await h.fehler(p); pruefe("keine Skriptfehler am Pult", f.length === 0, f);
  }
}
// Wer führt den Lauf? Folie 7 läuft endlos und mit Zufall, da fällt ein zweiter Lauf auf.
const LAUF = `${RAHMEN}[0].contentWindow.buehne.lauf`;
async function pultAuf(h) {
  await h.c.taste("n"); const p = await h.c.zweites(); await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); return p;
}
const klick = async (p, k) => { const [x, y] = await p.ev(`(() => { const b = [...document.querySelectorAll("button")].find(b => b.offsetWidth && b.title.endsWith("(${k})")).getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2]; })()`);
  for (const type of ["mousePressed", "mouseReleased"]) await p.ruf("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 }); await schlaf(700); };
async function fuehrung(h) {
  await h.auf(7, 1);
  await h.c.taste("k"); await h.bis(LAUF + `.z === "lauf"`, 3000);
  const r = (await h.lies()).r, p = await pultAuf(h); await schlaf(2000);
  const beide = async () => [await h.lies(), await h.lies(0, p)];
  const gleich = (a, b) => a.r === b.r && a.z === b.z && (a.z === "lauf" || a.n === b.n);
  let [a, b] = await beide();
  pruefe("Pult kommt dazu: der Saal läuft weiter", a.r === r && a.z === "lauf" && b.z === "bereit", [r, a.r, a.z, b.z]);
  await klick(p, "k"); [a, b] = await beide();
  pruefe("Knopf am Pult hält den Saal an", a.r === r && a.z === "pause" && b.z === "bereit", [a.z, b.z]);
  await klick(p, "l"); const v = a.bloecke; [a, b] = await beide();
  pruefe("und führt ihn einen Block weiter", a.r === r && a.bloecke === v + 1 && b.z === "bereit", [v, a.bloecke, b.z]);
  // Eine Hand an der Bühne des Pults übernimmt.
  await p.taste("m"); await schlaf(300); await h.knopf("haupt", p); await schlaf(900); [a, b] = await beide();
  pruefe("Hand am Pult übernimmt", a.r !== r && gleich(a, b) && a.folgt && a.z === "lauf", [r, a.r, b.r, a.z, b.z]);
  await h.c.taste("k"); await schlaf(700); [a, b] = await beide();
  pruefe("k im Saal hält dann das Pult an", b.z === "pause" && gleich(a, b), [a.z, b.z, a.n, b.n]);
  await h.c.taste("k"); await schlaf(700); await h.c.taste("b"); await schlaf(700); b = await h.lies(0, p);
  // Im Schwarz ist der Rahmen des Saals nicht sichtbar, darum über alle.
  const laufend = await h.c.ev(`[...document.querySelectorAll("iframe")].filter(f => f.contentWindow.buehne && f.contentWindow.buehne.lauf.z === "lauf").length`);
  pruefe("Schwarz hält beide an", laufend === 0 && b && b.z === "pause", [laufend, b && b.z]);
  await h.c.taste("b"); await schlaf(700); [a, b] = await beide();
  pruefe("hell laufen beide weiter", a.z === "lauf" && gleich(a, b), [a.z, b.z]);
  // Klickt jemand im Saal, rechnet der allein; das ruhende Pult holt ihn nicht zurück, der nächste Befehl schon.
  await h.knopf("neu", p); await schlaf(500);
  await h.knopf("haupt"); const eigen = (await h.lies()).r; await schlaf(2000); [a, b] = await beide();
  pruefe("Wiederholter Stand des Pults nimmt dem Saal nichts weg", a.r === eigen && a.z === "lauf" && b.z === "bereit", [eigen, a.r, a.z, b.z]);
  await h.knopf("haupt"); await klick(p, "l"); [a, b] = await beide();
  pruefe("der nächste Befehl bringt beide zusammen", gleich(a, b) && b.bloecke === 1, [a.r, b.r, a.z, b.z]);
  await p.taste("k"); await schlaf(500);
  await p.ev("setTimeout(() => window.close(), 50), 1"); await schlaf(1800);
  const vorher = await h.lies(); await h.c.taste("k"); await schlaf(500);
  pruefe("Pult zu: k hält den Saal an", vorher.z === "lauf" && (await h.lies()).z === "pause" && (await h.lies()).r === vorher.r, [vorher.z, (await h.lies()).z]);
}
// Kommt das Pult dazu, während ein Auftrag der Folie läuft, startet es ihn nicht neu.
async function dazu(h) {
  await h.auf(7, 1); await h.c.taste("ArrowRight");
  await h.bis(LAUF + `.z === "lauf"`, 3000); await schlaf(2200);
  const r = (await h.lies()).r, p = await pultAuf(h); await schlaf(2500);
  const a = await h.lies(), b = await h.lies(0, p);
  pruefe("Pult kommt in einen Folienstart: der Saal läuft weiter", a.r === r && a.z === "lauf", [r, a.r, b.r, a.z, b.z, a.bild, b.bild]);
  await klick(p, "k");
  pruefe("und lässt sich vom Pult anhalten", (await h.lies()).z === "pause", (await h.lies()).z);
}
async function leiste(h) {
  await h.auf(6, 1); const p = await pultAuf(h); await schlaf(1500);
  const titel = await p.ev(`[...document.querySelectorAll("button")].filter(b => /\\([jl]\\)$/.test(b.title)).map(b => b.title).join("|")`);
  pruefe("am Knopf steht ein Block", (titel.match(/ein Block/g) || []).length === 2, titel);
  await p.ev("typstage.pult.blatt('medien')"); await schlaf(400);
  const REGLER = `document.querySelector(".ts-sp-medium input")`;
  pruefe("eine Zeile, vor dem ersten Ende ohne Leiste", await p.ev(`document.querySelectorAll(".ts-sp-medium").length === 1 && ${REGLER}.hidden`), "Leiste da");
  for (let i = 0; i < 6; i++) { await p.taste("l"); await schlaf(300); }
  await schlaf(600);
  const n = (await h.lies()).bloecke;
  pruefe("danach mit Leiste", await p.ev(`!${REGLER}.hidden && +${REGLER}.max === ${n}`), n);
  for (const z of [1, 3]) {
    await p.ev(`(s => { s.value = ${z}; s.dispatchEvent(new Event("input", { bubbles: true })); s.dispatchEvent(new Event("change", { bubbles: true })); })(${REGLER})`); await schlaf(900);
    const a = await h.lies(), b = await h.lies(0, p);
    pruefe("Leiste setzt Block " + z, a.bloecke === z && b.bloecke === z && a.n === b.n, [a.bloecke, b.bloecke]);
  }
}
const klonstand = k => k.ev(`(() => { const b = ${RAHMEN}[0].contentWindow.buehne.stand; return { klone: b.figuren.filter(f => f.klon).map(f => [f.x, f.y, f.effekt]), n: b.bild, listen: b.listen, hg: b.hintergrund }; })()`);
async function klone(h) {
  await h.auf(17, 1); await h.knopf("haupt"); await schlaf(1500);
  const s = await klonstand(h.c);
  pruefe("Klone fallen", s.klone.length >= 4 && s.klone.length < 12 && new Set(s.klone.map(k => k[1])).size > 3, s);
  pruefe("Klone behalten ihre Farbe", new Set(s.klone.map(k => JSON.stringify(k[2]))).size > 3, s.klone.map(k => k[2]));
  // Im Bild muessen verschiedene Farben zu sehen sein, dahinter das Buehnenbild.
  const f = await h.c.ev(`(() => { const d = ${RAHMEN}[0].contentDocument, t = new Set();
    for (const c of d.querySelectorAll("canvas")) { const p = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
      for (let i = 0; i < p.length; i += 4) if (p[i + 3] > 250) t.add((p[i] >> 5) + "," + (p[i + 1] >> 5) + "," + (p[i + 2] >> 5)); }
    return { farben: t.size, grund: [...d.querySelectorAll("*")].some(e => /url/.test(getComputedStyle(e).backgroundImage)) }; })()`);
  pruefe("gezeichnet in mehreren Farben vor dem Bühnenbild", f.farben > 4 && f.grund, f);
  await schlaf(3000);
  pruefe("und verschwinden wieder", (await klonstand(h.c)).klone.length < 12, (await klonstand(h.c)).klone.length);
  if (process.env.BILDK) fs.writeFileSync(process.env.BILDK, Buffer.from(await h.c.bild(), "base64"));
  await h.auf(18, 1); await h.knopf("haupt");
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "ende"`, 15000);
  const l = await klonstand(h.c), text = await h.c.ev(`${RAHMEN}[0].contentDocument.querySelector("#listen").innerText`);
  pruefe("Liste gefüllt", l.listen[0].laenge === 10, l.listen);
  pruefe("Anzeige der Liste mit Namen und Länge", /Zahlen/.test(text) && /10/.test(text), text);
  if (process.env.BILDL) fs.writeFileSync(process.env.BILDL, Buffer.from(await h.c.bild(), "base64"));
}
async function klonepult(h) {
  await h.auf(17, 1); await h.c.taste("n");
  const p = await h.c.zweites(); await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1500); await p.taste("m"); await schlaf(600);
  await h.knopf("haupt", p); await schlaf(1800); await h.knopf("haupt", p); await schlaf(700);
  const a = await klonstand(p), b = await klonstand(h.c);
  pruefe("Saal zeigt dieselben Klone", a.klone.length > 3 && JSON.stringify(a) === JSON.stringify(b), [a, b]);
}
// Eine Figur, die dem Mauszeiger folgt, erst im Saal, dann am Pult.
async function mauszeiger(h) {
  await h.auf(19, 1); await h.c.taste("ArrowRight");
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "lauf"`);
  const auf = (x, k, arten) => h.maus("#buehne", k, x, arten);
  await auf(.75, null, ["mouseMoved"]);
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.stand.figuren[0].x > 100`, 3000); let a = await h.lies();
  pruefe("Figur folgt der Maus ohne Klick", Math.abs(a.x - 120) < 3 && Math.abs(a.y) < 3, [a.x, a.y]);
  // Zwei Bewegungen im selben Programmbild: Es gilt die letzte.
  await Promise.all([.3, .4, .25].map(x => auf(x, null, ["mouseMoved"]))); await schlaf(300); a = await h.lies();
  pruefe("Die letzte Bewegung zählt", Math.abs(a.x + 120) < 3, a.x);
  await auf(.25, null, ["mousePressed"]); await schlaf(300); await auf(.25, null, ["mouseReleased"]); await schlaf(100); a = await h.lies();
  pruefe("Maustaste wirkt", Math.abs(a.x + 120) < 3 && a.figuren[0].groesse > 102, [a.x, a.figuren[0].groesse]);
  await h.c.taste("n"); const p = await h.c.zweites(); await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1500); await p.taste("m"); await schlaf(600);
  if ((await h.lies(0, p)).z !== "lauf") { await h.knopf("haupt", p); await schlaf(300); }
  await auf(.6, p, ["mouseMoved"]); await schlaf(100); await auf(.7, p, ["mouseMoved"]); await schlaf(800);
  a = await h.lies(0, p); const b = await h.lies();
  pruefe("Maus am Pult führt die Figur im Saal", Math.abs(a.x - 96) < 3 && b.x === a.x, [a.x, b.x]);
  const f = await h.fehler(p); pruefe("keine Skriptfehler am Pult", f.length === 0, f);
}
// examples/projekt.typ: ein Scratch-Projekt mit Pfeiltasten und Taste y.
async function halte(k, t, ms) {
  const windowsVirtualKeyCode = { ArrowRight: 39, ArrowUp: 38, ArrowDown: 40, y: 89 }[t], text = t.length === 1 ? { text: t } : {};
  await k.ruf("Input.dispatchKeyEvent", { type: "keyDown", key: t, code: t, windowsVirtualKeyCode, ...text }); await schlaf(ms);
  await k.ruf("Input.dispatchKeyEvent", { type: "keyUp", key: t, code: t, windowsVirtualKeyCode }); await schlaf(200);
}
async function projekt(h) {
  await h.auf(2, 1); await h.c.taste("ArrowRight");
  await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "lauf"`); await schlaf(300);
  const ort = await h.ort(), vor = await h.lies();
  pruefe("Projekt: sechs Münzen als Klone", vor.figuren.filter(f => f.klon && f.sichtbar).length === 6, vor.figuren.length);
  await halte(h.c, "ArrowRight", 500); const a = await h.lies();
  pruefe("Projekt: Pfeil bewegt den Käfer", a.x > vor.x + 20 && await h.ort() === ort, [vor.x, a.x, await h.ort()]);
  await halte(h.c, "ArrowDown", 2500); const b = await h.lies();
  pruefe("Projekt: die Wand hält ihn auf", b.y < a.y && b.y > -172, [a.y, b.y]);
  await halte(h.c, "y", 60); const c = await h.lies();
  pruefe("Projekt: Taste y", c.x === -190 && c.y === -120 && /Neues/.test(c.blase || "") && await h.ort() === ort, [c.x, c.y, c.blase]);
}
async function projektpult(h) {
  await h.auf(2, 1); await h.c.taste("n");
  const p = await h.c.zweites(); await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1500);
  // Ein Schritt der Folie startet das Spiel; ohne Maus und ohne Taste M gleich steuern.
  await p.taste("ArrowRight"); await h.bis(`${RAHMEN}[0].contentWindow.buehne.lauf.z === "lauf"`, 6000, p); await schlaf(600);
  const ort = await h.ort(), vor = await h.lies(0, p);
  await halte(p, "ArrowRight", 500); await schlaf(500);
  let a = await h.lies(0, p), b = await h.lies();
  pruefe("Pult: Pfeil steuert gleich nach dem Start", a.x > vor.x + 20 && b.x === a.x && await h.ort() === ort, [vor.x, a.x, b.x, await h.ort(), await p.ev("document.activeElement.tagName")]);
  await halte(p, "y", 60); await schlaf(300); a = await h.lies(0, p); b = await h.lies();
  pruefe("Pult: Taste y", a.x === -190 && b.x === -190 && await h.ort() === ort, [a.x, b.x]);
  const hin = await p.ev(`(e => e.hidden ? "" : e.textContent)(${RAHMEN}[0].contentDocument.querySelector("#hinweis"))`);
  pruefe("Pult: kein Hinweis auf M, solange die Tasten schon gelten", hin === "", hin);
  await p.taste("Escape"); await schlaf(200); await p.taste("ArrowRight"); await schlaf(1200);
  pruefe("Pult: nach Esc blättert der Pfeil", await h.ort() !== ort, await h.ort());
  const f = await h.fehler(p); pruefe("keine Skriptfehler am Pult", f.length === 0, f);
}
// Die Lage der Bloecke und ob Block n ganz zu sehen ist.
const sicht = (n, k, h) => (k || h.c).ev(`(() => { const f = ${RAHMEN}[0], d = f.contentDocument, s = d.getElementById("sicht").getBoundingClientRect(),
  m = d.querySelector("#marken path"), r = m && m.getBoundingClientRect();
  return { k: +(f.contentWindow.buehne.lauf.lage.k).toFixed(3), x: Math.round(f.contentWindow.buehne.lauf.lage.x), y: Math.round(f.contentWindow.buehne.lauf.lage.y),
    marke: !r || r.top >= s.top - 6 && r.bottom <= s.bottom + 6, bilder: d.querySelectorAll("#tafel img").length }; })()`);
async function zoom(h) {
  await h.auf(20, 1); let a = await sicht(0, null, h);
  pruefe("Am Anfang alles", a.k === 1 && a.bilder === 1, a);
  await h.c.taste("PageDown"); let immer = true;
  for (let i = 0; i < 12; i++) { await schlaf(1000); a = await sicht(0, null, h); immer = immer && a.marke; }
  pruefe("Folgt dem laufenden Block", a.k > 1.5 && a.y < -20 && immer, [a, immer]);
  await h.c.taste("PageDown"); await schlaf(900); const b = await sicht(0, null, h);
  pruefe("Zeigt die Blöcke 20 bis 22", b.k > 1.5 && b.y < a.y, [a, b]);
  await h.c.taste("PageDown"); await schlaf(900); a = await sicht(0, null, h);
  pruefe("Und wieder alles", a.k === 1 && a.x === 0 && a.y === 0, a);
  await h.maus("#tafel img"); await schlaf(900); a = await sicht(0, null, h);
  pruefe("Ein Klick holt heran", a.k > 1.5, a);
  await h.maus("#sicht"); await schlaf(900); a = await sicht(0, null, h);
  pruefe("Ein zweiter geht zurück", a.k === 1, a);
  await h.auf(20, 3); await schlaf(900); a = await sicht(0, null, h);
  pruefe("Beim Sprung auf den Schritt gleich dort", a.k === b.k && a.y === b.y, [a, b]);
}
async function zoompult(h) {
  await h.auf(20, 1); await h.c.taste("n");
  const p = await h.c.zweites(); await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1500);
  await p.taste("m"); await schlaf(300);
  await h.maus("#tafel img", p); await schlaf(1200);
  let a = await sicht(0, p, h), b = await sicht(0, null, h);
  pruefe("Pult: Klick holt auch im Saal heran", a.k > 1.5 && b.k === a.k && b.y === a.y, [a, b]);
  await h.maus("#sicht", p); await schlaf(1200); a = await sicht(0, p, h); b = await sicht(0, null, h);
  pruefe("Pult: und wieder zurück", a.k === 1 && b.k === 1, [a, b]);
  const f = await h.fehler(p); pruefe("keine Skriptfehler am Pult", f.length === 0, f);
}
const wieGross = (h, k) => (k || h.c).ev(`(() => { const f = ${RAHMEN}[0], d = f.contentDocument, w = f.contentWindow, a = f.getBoundingClientRect(), s = a.width / w.innerWidth, t = document.getElementById("ts-stage").getBoundingClientRect(),
  q = e => { const r = d.querySelector(e).getBoundingClientRect(); return [a.left + r.left * s - t.left, a.top + r.top * s - t.top, r.width * s, r.height * s].map(Math.round); };
  return { an: w.buehne.lauf.gross, z: w.buehne.lauf.z, folie: [t.width, t.height].map(Math.round), buehne: q("#buehne"), leiste: q("#leiste"), rahmen: [a.width, a.height].map(Math.round), punkte: d.querySelector("canvas").width }; })()`);
const fuellt = a => a.buehne[3] > a.folie[1] * .8 && a.buehne[1] >= 0 && a.leiste[1] + a.leiste[3] <= a.folie[1] + 1 && Math.abs(a.buehne[0] * 2 + a.buehne[2] - a.folie[0]) < 4
  && Math.abs(a.buehne[2] / a.buehne[3] - 4 / 3) < .02;
async function gross(h) {
  await h.auf(21, 1); const vor = await wieGross(h);
  pruefe("Bühne erst in ihrer Spalte", !vor.an && !fuellt(vor), vor);
  await h.c.taste("PageDown"); await schlaf(900); let a = await wieGross(h);
  pruefe("Der Schritt macht sie so groß wie die Folie", a.an && a.z === "lauf" && fuellt(a) && a.punkte > vor.punkte, [vor, a]);
  pruefe("Dahinter die Farbe der Folie", await h.c.ev(`getComputedStyle(${RAHMEN}[0].contentDocument.getElementById("grund")).backgroundColor`) === "rgb(255, 255, 255)", a);
  await h.maus("#buehne", null, .75, ["mouseMoved"]); await schlaf(200);
  let p = await h.lies();
  pruefe("Der Mauszeiger trifft auch groß", Math.abs(p.x - 120) < 3 && Math.abs(p.y) < 3, [p.x, p.y]);
  await h.c.ruf("Emulation.setDeviceMetricsOverride", { width: 1000, height: 700, deviceScaleFactor: 1, mobile: false }); await schlaf(900); a = await wieGross(h);
  pruefe("Auch in einem anderen Fenster", fuellt(a), a);
  await h.c.ruf("Emulation.clearDeviceMetricsOverride"); await schlaf(900);
  await h.knopf("gross"); await schlaf(900); a = await wieGross(h);
  pruefe("Der Knopf macht sie wieder klein", !a.an && a.buehne.join() === vor.buehne.join() && a.leiste.join() === vor.leiste.join() && a.rahmen.join() === vor.rahmen.join(), [vor, a]);
  await h.knopf("gross"); await schlaf(900); a = await wieGross(h);
  pruefe("Und groß", fuellt(a), a);
  await h.c.taste("PageUp"); await schlaf(900); a = await wieGross(h);
  pruefe("Zurückblättern macht klein", !a.an && a.rahmen.join() === vor.rahmen.join(), a);
  await h.auf(21, 2); a = await wieGross(h);
  pruefe("Beim Sprung auf den Schritt gleich groß", fuellt(a), a);
  await h.c.ev(`location.hash = "slide-22-1"`); await schlaf(1500);
  pruefe("Verlassen liegt nichts mehr über der Folie", await h.c.ev(`${RAHMEN}.length === 0 && document.elementFromPoint(innerWidth / 2, innerHeight / 2).tagName !== "IFRAME"`), await h.c.ev(`document.elementFromPoint(innerWidth / 2, innerHeight / 2).outerHTML.slice(0, 200)`));
  // Mitten in der Fahrt umgekehrt.
  await h.auf(21, 1); await h.knopf("gross"); await schlaf(120); await h.c.ev(`${RAHMEN}[0].contentDocument.querySelector("[data-tu=gross]").focus()`);
  await h.knopf("gross"); await schlaf(900); a = await wieGross(h);
  pruefe("Umkehren mitten in der Fahrt", !a.an && a.rahmen.join() === vor.rahmen.join(), a);
}
async function grosspult(h) {
  await h.auf(21, 1); await h.c.taste("n");
  const p = await h.c.zweites(); await p.ev(FEHLER);
  await h.bis(`${RAHMEN}.length > 0`, 15000, p); await schlaf(1500);
  await p.taste("m"); await schlaf(300);
  await h.knopf("gross", p); await schlaf(1200);
  let a = await wieGross(h, p), b = await wieGross(h);
  pruefe("Pult: groß in beiden Fenstern", a.an && b.an && fuellt(b) && a.buehne[2] > a.folie[0] * .55, [a, b]);
  await h.knopf("gross", p); await schlaf(1200); a = await wieGross(h, p); b = await wieGross(h);
  pruefe("Pult: und wieder klein", !a.an && !b.an, [a, b]);
  const f = await h.fehler(p); pruefe("keine Skriptfehler am Pult", f.length === 0, f);
}
// Mit dem Finger, von einem Anteil der Folie zu einem anderen.
async function finger(h) {
  await h.c.ruf("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
  const zieh = async (x0, x1, y) => {
    const [l, o, b, t] = await h.c.ev(`(r => [r.left, r.top, r.width, r.height])(document.getElementById("ts-stage").getBoundingClientRect())`);
    const p = x => [{ x: l + b * x, y: o + t * (y || .5) }];
    await h.c.ruf("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: p(x0) });
    if (x1 !== x0) for (let i = 1; i <= 4; i++) await h.c.ruf("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: p(x0 + (x1 - x0) * i / 4) });
    await h.c.ruf("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] }); await schlaf(900);
  };
  const wo = async (was, soll) => pruefe(was, (await h.ort()).endsWith(soll), await h.ort());
  // Folie 21 folgt der Maus: auf der Buehne gehoert der Finger dem Programm.
  await h.auf(21, 2);
  await zieh(.4, .6); await wo("Finger: Wischen gehört dem laufenden Spiel", "21-2");
  pruefe("Finger: und bewegt die Figur", (await h.lies()).x > 40, (await h.lies()).x);
  await zieh(.95, .95); await wo("Finger: Tipp rechts neben die große Bühne", "21-3");
  await h.auf(21, 2); await zieh(.05, .05); await wo("Finger: Tipp links daneben", "slide-21");
  await zieh(.35, .1); await wo("Finger: Wischen über die Blöcke", "21-2");
  await h.knopf("haupt"); await schlaf(200);
  await zieh(.6, .3); await wo("Finger: Wischen über die angehaltene große Bühne", "21-3");
  await h.auf(21, 2); await h.knopf("haupt"); await schlaf(200);
  await zieh(.5, .5); await wo("Finger: Tipp auf die Bühne blättert nicht", "21-2");
  await zieh(.3, .6); await wo("Finger: Wischen zurück", "slide-21");
  // Folie 20: Bloecke zum Heranholen. Ein Tipp holt heran, verschoben wird nicht geblaettert.
  await h.auf(20, 1); await h.maus("#tafel img"); await schlaf(900);
  await zieh(.3, .12); await wo("Finger: herangeholte Blöcke verschieben", "slide-20");
}
// Mit der Maus neben die grosse Buehne.
async function daneben(h) {
  await h.auf(21, 2);
  await h.maus("#grund", null, .96); await schlaf(700); pruefe("Klick neben die große Bühne blättert", /21-3$/.test(await h.ort()), await h.ort());
}
const medienpult = h => medien(h, true), mediensaal = h => medien(h, false);
const alle = { fuehrung, dazu, leiste, geraete, mediensaal, medienpult, tasten, endlos, frage, einzeln, gleiten, pult, calliope, calliopepult, welten, klone, klonepult, mauszeiger, zoom, zoompult, gross, grosspult, finger, daneben };
const eigene = { projekt, projektpult };   // brauchen examples/projekt.typ
const nur = process.argv.slice(3);
Promise.all((nur.length ? nur : Object.keys(alle)).map(k =>
  mit(alle[k] || eigene[k]).catch(e => { schlecht++; console.log("FEHLER " + k + ": " + e.stack.split("\n").slice(0, 3).join(" | ")); })))
  .then(() => { console.log(gut + " bestanden, " + schlecht + " gescheitert"); process.exit(schlecht ? 1 : 0); });
