// Uebersetzt jedes Beispiel der README, wie es dasteht, und macht daraus die
// Bilder in docs/. Braucht poppler, ImageMagick, pngquant und Chrome.
//
//   node scripts/readme.js            nur pruefen: node scripts/readme.js pruefen
const path = require("path"), os = require("os"), fs = require("fs"), { execFileSync: tu, execFile } = require("child_process");
const { pathToFileURL } = require("url");
process.chdir(path.join(__dirname, ".."));
const paket = tu("bash", ["scripts/paketpfad.sh"], { encoding: "utf8" }).trim(), ort = "build/readme";
fs.mkdirSync(ort, { recursive: true });
const beispiele = [...fs.readFileSync("README.md", "utf8").matchAll(/^````typ\n([\s\S]*?)^````$/gm)].map(m => m[1]);
const baue = (i, art) => new Promise((ja, nein) => execFile("typst", ["compile", `${ort}/${i}.typ`, `${ort}/${i}.${art}`, "--root", ".", "--package-path", paket,
  ...(art === "html" ? ["--format", "html", "--features", "html"] : ["--input", "typstage-overflow=error"])], (f, _, e) => f ? nein(new Error(`Beispiel ${i}: ` + e)) : ja()));
// Beispiel, Seite, Bild. Seite und Fuss der Folie fallen weg.
const BILDER = [[2, 1, "catch"], [3, 1, "calliope"], [4, 1, "roberta"], [5, 1, "robot"], [5, 2, "turtle"]];
(async () => {
  beispiele.forEach((b, i) => fs.writeFileSync(`${ort}/${i + 1}.typ`, b));
  await Promise.all(beispiele.flatMap((_, i) => [baue(i + 1, "pdf"), baue(i + 1, "html")]));
  console.log(beispiele.length + " Beispiele der README übersetzt");
  if (process.argv[2] === "pruefen") return;
  for (const [i, s, n] of BILDER) {
    tu("pdftoppm", ["-r", "120", "-f", s, "-l", s, "-singlefile", "-png", `${ort}/${i}.pdf`, `${ort}/${n}`]);
    tu("magick", [`${ort}/${n}.png`, "-gravity", "north", "-crop", "100%x73%+0+114", "+repage", "-fuzz", "1%", "-trim", "-bordercolor", "#fafafa", "-border", "24", `${ort}/${n}.png`]);
    tu("pngquant", ["--force", "--quality", "70-95", "--output", `docs/${n}.png`, `${ort}/${n}.png`]);
  }
  const { starte, schlaf, chromePfad } = require([process.env.CDP, path.join(os.homedir(), ".claude/skills/typstage/scripts/cdp.js")].find(p => p && fs.existsSync(p)));
  const c = await starte(chromePfad());
  try {
    const gross = (k, w, h, f) => k.ruf("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: f, mobile: false });
    const bild = async (k, n) => fs.writeFileSync(`${ort}/${n}.png`, Buffer.from(await k.bild(), "base64"));
    const adresse = s => pathToFileURL(path.resolve(`${ort}/1.html`)).href + "#slide-2-" + s;
    await gross(c, 960, 540, 1);
    await c.navigiere(adresse(1)); await schlaf(2500);
    const f = `[...document.querySelectorAll("iframe")].find(f => f.contentWindow.buehne).contentWindow.buehne`;
    const kiste = await c.ev(`(() => { const r = [...document.querySelectorAll("iframe")].find(f => f.contentWindow.buehne).getBoundingClientRect(); return [r.width, r.height, r.left, r.top].map(Math.round); })()`);
    await c.taste("ArrowRight");
    // Ein Bild je Block, und das letzte etwas laenger.
    let vor = -1, nr = 0;
    const ende = Date.now() + 25000, namen = [];
    while (Date.now() < ende) {
      const l = await c.ev(`(() => { const b = ${f}; return [b.lauf.z, b.stand.bloecke]; })()`);
      if (l[1] !== vor || l[0] === "ende") { vor = l[1]; await schlaf(120); await bild(c, "g" + nr); namen.push(`${ort}/g${nr++}.png`); }
      if (l[0] === "ende") break;
      await schlaf(40);
    }
    const [w, h, x, y] = kiste;
    tu("magick", ["-delay", "80", ...namen.slice(0, -1), "-delay", "250", namen.at(-1), "-crop", `${w}x${h}+${x}+${y}`, "+repage", "-layers", "optimize", "-colors", "64", "-loop", "0", "docs/square.gif"]);
    // Die Sprecheransicht mit den Medienknoepfen.
    await c.navigiere("about:blank"); await c.navigiere(adresse(1)); await schlaf(1500);
    await c.taste("n");
    const p = await c.zweites(); await gross(p, 1180, 760, 1.5); await schlaf(2500);
    for (let i = 0; i < 6; i++) { await p.taste("l"); await schlaf(500); }
    await bild(p, "speaker");
    tu("pngquant", ["--force", "--quality", "70-95", "--output", "docs/speaker.png", `${ort}/speaker.png`]);
  } finally { await c.ende(); }
  for (const b of fs.readdirSync("docs").filter(b => /png|gif/.test(b))) console.log("docs/" + b, Math.round(fs.statSync("docs/" + b).size / 1024) + " KB");
})().catch(e => { console.error(e.message); process.exit(1); });
