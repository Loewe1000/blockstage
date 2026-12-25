//! Die Gitterwelt des Roboters: ihr Plan, was darin geschieht und ihr Bild.
//!
//! Der Plan ist Text, ein Zeichen je Feld:
//!   .  frei          #  Hindernis     > < ^ v  der Roboter und wohin er schaut
//!   Z  Ziel          o  Objekt        B  offener Behaelter ("auf Kiste")
//!   K  Kiste zum Schieben             x  Platz fuer eine Kiste, * mit Kiste
//!   0 bis 9  Zahl    T  leere Tafel

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zug { Ost, Sued, West, Nord, Vor, Zurueck, Links, Rechts, Um, Nimm, Lege, Schiebe }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sinn {
    HindernisVorn, Hindernis(usize), KisteVorn, RandOst, RandWest,
    AufKiste, AufObjekt, AufZahl, AufTafel, AufZiel, Zahl,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Zelle {
    pub wand: bool,
    pub ziel: bool,
    pub behaelter: bool,
    pub platz: bool,
    pub tafel: bool,
    pub zahl: Option<f64>,
    pub objekte: u32,
}

#[derive(Clone, Default)]
pub struct Feld {
    pub b: i32,
    pub h: i32,
    pub zellen: Vec<Zelle>,
    pub kisten: Vec<(i32, i32)>,
    pub x: i32,
    pub y: i32,
    /// 0 Osten, 1 Sueden, 2 Westen, 3 Norden
    pub blick: usize,
    pub tasche: u32,
    /// Woran das Programm gescheitert ist.
    pub aus: Option<&'static str>,
    /// Beim Anstossen steht der Roboter ein Viertel weiter.
    pub stoss: Option<usize>,
    /// Frei bleibender Streifen oben fuer Tasche und Variablen.
    pub kopf: bool,
}

const DX: [i32; 4] = [1, 0, -1, 0];
const DY: [i32; 4] = [0, 1, 0, -1];

impl Feld {
    pub fn lies(zeilen: &[String]) -> Result<Feld, (&'static str, String)> {
        let z: Vec<Vec<char>> = zeilen.iter().map(|z| z.trim().chars().collect()).collect();
        let b = z.iter().map(|z| z.len()).max().unwrap_or(0);
        if b == 0 || b > 30 || z.len() > 30 { return Err(("feldmass", format!("{b} × {}", z.len()))); }
        let mut f = Feld { b: b as i32, h: z.len() as i32, ..Default::default() };
        let mut robo = 0;
        for (y, zeile) in z.iter().enumerate() {
            if zeile.len() != b { return Err(("feldzeile", zeile.iter().collect())); }
            for (x, c) in zeile.iter().enumerate() {
                let mut e = Zelle::default();
                let ort = (x as i32, y as i32);
                match c {
                    '.' => {}
                    '#' => e.wand = true,
                    '>' | 'v' | '<' | '^' => {
                        robo += 1;
                        (f.x, f.y) = ort;
                        f.blick = ">v<^".find(*c).unwrap();
                    }
                    'Z' => e.ziel = true,
                    'o' => e.objekte = 1,
                    'B' => e.behaelter = true,
                    'K' => f.kisten.push(ort),
                    'x' => e.platz = true,
                    '*' => { e.platz = true; f.kisten.push(ort); }
                    'T' => e.tafel = true,
                    '0'..='9' => e.zahl = Some(*c as u32 as f64 - 48.0),
                    _ => return Err(("feldzeichen", c.to_string())),
                }
                f.zellen.push(e);
            }
        }
        if robo != 1 { return Err(("feldrobo", robo.to_string())); }
        Ok(f)
    }

    fn drin(&self, x: i32, y: i32) -> bool { x >= 0 && y >= 0 && x < self.b && y < self.h }
    fn zelle(&self, x: i32, y: i32) -> Option<&Zelle> { self.drin(x, y).then(|| &self.zellen[(y * self.b + x) as usize]) }
    fn hier(&mut self) -> &mut Zelle { let i = (self.y * self.b + self.x) as usize; &mut self.zellen[i] }
    fn kiste(&self, x: i32, y: i32) -> Option<usize> { self.kisten.iter().position(|k| *k == (x, y)) }
    fn hindernis(&self, x: i32, y: i32) -> bool { self.zelle(x, y).is_some_and(|z| z.wand) || self.kiste(x, y).is_some() }

    fn geh(&mut self, r: usize) {
        let (x, y) = (self.x + DX[r], self.y + DY[r]);
        self.aus = if !self.drin(x, y) { Some("gitter") } else if self.hindernis(x, y) { Some("wand") } else { None };
        if self.aus.is_some() { self.stoss = Some(r); } else { (self.x, self.y) = (x, y); }
    }

    pub fn tue(&mut self, z: Zug) {
        match z {
            Zug::Ost | Zug::Sued | Zug::West | Zug::Nord => { self.blick = z as usize; self.geh(z as usize); }
            Zug::Vor => self.geh(self.blick),
            Zug::Zurueck => self.geh((self.blick + 2) % 4),
            Zug::Rechts => self.blick = (self.blick + 1) % 4,
            Zug::Links => self.blick = (self.blick + 3) % 4,
            Zug::Um => self.blick = (self.blick + 2) % 4,
            Zug::Nimm => if self.hier().objekte > 0 { self.hier().objekte -= 1; self.tasche += 1; } else { self.aus = Some("nichts"); },
            Zug::Lege => if self.tasche > 0 { self.tasche -= 1; self.hier().objekte += 1; } else { self.aus = Some("leer"); },
            Zug::Schiebe => {
                let r = self.blick;
                let (x, y) = (self.x + DX[r], self.y + DY[r]);
                let (nx, ny) = (x + DX[r], y + DY[r]);
                match self.kiste(x, y) {
                    None => self.aus = Some("keinekiste"),
                    Some(_) if !self.drin(nx, ny) || self.hindernis(nx, ny) => { self.aus = Some("klemmt"); self.stoss = Some(r); }
                    Some(k) => { self.kisten[k] = (nx, ny); self.geh(r); }
                }
            }
        }
    }
    pub fn schreibe(&mut self, z: f64) {
        if self.hier().tafel { self.hier().zahl = Some(z); } else { self.aus = Some("keinetafel"); }
    }
    pub fn sinn(&mut self, s: Sinn) -> Result<f64, bool> {
        let r = self.blick;
        let (x, y) = (self.x, self.y);
        Err(match s {
            Sinn::HindernisVorn => self.hindernis(x + DX[r], y + DY[r]),
            Sinn::Hindernis(r) => self.hindernis(x + DX[r], y + DY[r]),
            Sinn::KisteVorn => self.kiste(x + DX[r], y + DY[r]).is_some(),
            Sinn::RandOst => x + 1 == self.b,
            Sinn::RandWest => x == 0,
            Sinn::AufKiste => self.hier().behaelter,
            Sinn::AufObjekt => self.hier().objekte > 0,
            Sinn::AufZahl => self.hier().zahl.is_some(),
            Sinn::AufTafel => self.hier().tafel,
            Sinn::AufZiel => self.hier().ziel,
            Sinn::Zahl => match self.hier().zahl {
                Some(z) => return Ok(z),
                None => { self.aus = Some("keinezahl"); return Ok(0.0); }
            },
        })
    }

    /// Was am Ende noch fehlt. Aufgaben stellt der Plan selbst: ein Ziel
    /// erreichen, Objekte einsammeln oder in Behaelter legen, Kisten schieben.
    pub fn ergebnis(&self) -> Option<(&'static str, u32)> {
        let alle = |f: &dyn Fn(&Zelle) -> bool| self.zellen.iter().any(f);
        let (ziel, behaelter, platz) = (alle(&|z| z.ziel), alle(&|z| z.behaelter), alle(&|z| z.platz));
        let liegt: u32 = self.zellen.iter().filter(|z| !z.behaelter).map(|z| z.objekte).sum();
        let gab = self.tasche + self.zellen.iter().map(|z| z.objekte).sum::<u32>();
        if gab > 0 && liegt > 0 { return Some((if behaelter { "daneben" } else { "liegt" }, liegt)); }
        if gab > 0 && behaelter && self.tasche > 0 { return Some(("tasche", self.tasche)); }
        let fehlt = (0..self.h).flat_map(|y| (0..self.b).map(move |x| (x, y)))
            .filter(|&(x, y)| self.zelle(x, y).unwrap().platz && self.kiste(x, y).is_none()).count() as u32;
        if fehlt > 0 { return Some(("platz", fehlt)); }
        if ziel && !self.zelle(self.x, self.y).unwrap().ziel { return Some(("ziel", 0)); }
        (ziel || platz || gab > 0).then_some(("geschafft", 0))
    }

    // ── Das Bild ─────────────────────────────────────────────────────────────

    /// Ecke oben links und Groesse eines Felds auf der Buehne, 480 mal 360.
    pub fn lage(&self) -> (f64, f64, f64) {
        let oben = if self.kopf { 40.0 } else { 9.0 };
        let hoch = 360.0 - 36.0 - oben;
        let c = (462.0 / self.b as f64).min(hoch / self.h as f64).min(66.0);
        ((480.0 - c * self.b as f64) / 2.0, oben + (hoch - c * self.h as f64) / 2.0, c)
    }
    pub fn robo(&self) -> (f64, f64) {
        let s = self.stoss.map(|r| (DX[r] as f64 / 4.0, DY[r] as f64 / 4.0)).unwrap_or_default();
        (self.x as f64 + s.0, self.y as f64 + s.1)
    }

    /// Alles ausser Kisten und Roboter; ein Feld ist 40 mal 40.
    pub fn boden(&self) -> String {
        let mut o = format!("<rect width=\"{}\" height=\"{}\" fill=\"#f4f6f8\"/>", self.b * 40, self.h * 40);
        for (i, z) in self.zellen.iter().enumerate() {
            let (x, y) = (i as i32 % self.b * 40, i as i32 / self.b * 40);
            if z.wand {
                o.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"40\" height=\"40\" fill=\"#56616d\"/>"));
                continue;
            }
            o.push_str(&format!("<g transform=\"translate({x} {y})\">"));
            if z.ziel {
                o.push_str("<rect width=\"40\" height=\"40\" fill=\"#d5ecd8\"/><path d=\"M13 34V7\" stroke=\"#2b3440\" stroke-width=\"2.4\" stroke-linecap=\"round\"/><path d=\"M14.200 7.500H30L25.500 13.500 30 19.500H14.200Z\" fill=\"#2c7a3a\"/>");
            }
            if z.platz { o.push_str("<rect x=\"6\" y=\"6\" width=\"28\" height=\"28\" rx=\"2\" fill=\"#f7e6cf\" stroke=\"#a8703a\" stroke-width=\"2\" stroke-dasharray=\"4 3\"/>"); }
            if z.behaelter {
                o.push_str("<rect x=\"4\" y=\"4\" width=\"32\" height=\"32\" rx=\"2.500\" fill=\"#a8703a\"/><rect x=\"8\" y=\"8\" width=\"24\" height=\"24\" rx=\"1\" fill=\"#ecd3b2\"/>");
            }
            if z.tafel { o.push_str("<rect x=\"4\" y=\"6\" width=\"32\" height=\"28\" rx=\"2\" fill=\"#2f5d50\" stroke=\"#a8703a\" stroke-width=\"2\"/>"); }
            if let Some(n) = z.zahl {
                let t = crate::maschine::zahl_text((n * 100.0).round() / 100.0);
                let g = match t.len() { 1 | 2 => 20.0, 3 => 16.0, l => 48.0 / l as f64 };
                o.push_str(&format!("<text x=\"20\" y=\"{}\" font-family=\"Helvetica Neue, Helvetica, Arial, sans-serif\" font-size=\"{g}\" font-weight=\"600\" text-anchor=\"middle\" fill=\"{}\">{t}</text>",
                    20.0 + g * 0.36, if z.tafel { "#fff" } else { "#2b3440" }));
            }
            // Mehr als drei nebeneinander erkennt niemand mehr: Dann steht die Zahl dabei.
            for k in 0..z.objekte.min(3) {
                let m = 20.0 + (k as f64 - (z.objekte.min(3) - 1) as f64 / 2.0) * 9.0;
                o.push_str(&format!("<circle cx=\"{m}\" cy=\"20\" r=\"7.500\" fill=\"#2f7de0\" stroke=\"#174a8c\" stroke-width=\"1.600\"/>"));
            }
            if z.objekte > 3 {
                o.push_str(&format!("<text x=\"20\" y=\"38\" font-family=\"Helvetica Neue, Helvetica, Arial, sans-serif\" font-size=\"11\" font-weight=\"600\" text-anchor=\"middle\" fill=\"#174a8c\">{}</text>", z.objekte));
            }
            o.push_str("</g>");
        }
        let mut d = String::new();
        for x in 0..=self.b { d.push_str(&format!("M{} 0V{}", x * 40, self.h * 40)); }
        for y in 0..=self.h { d.push_str(&format!("M0 {}H{}", y * 40, self.b * 40)); }
        o.push_str(&format!("<path d=\"{d}\" fill=\"none\" stroke=\"#c3cad1\" stroke-width=\"1.200\" stroke-linecap=\"square\"/>"));
        o
    }
    pub fn svg(&self) -> String {
        let (x, y, c) = self.lage();
        let mut o = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 480 360\" width=\"480\" height=\"360\"><g transform=\"translate({x} {y}) scale({})\">{}", c / 40.0, self.boden());
        for k in &self.kisten { o.push_str(&format!("<g transform=\"translate({} {})\">{KISTE}</g>", k.0 * 40 + 20, k.1 * 40 + 20)); }
        let (rx, ry) = self.robo();
        o.push_str(&format!("<g transform=\"translate({} {}) rotate({})\">{ROBO}</g></g></svg>", rx * 40.0 + 20.0, ry * 40.0 + 20.0, self.blick * 90));
        o
    }
}

pub const KISTE: &str = "<rect x=\"-15\" y=\"-15\" width=\"30\" height=\"30\" rx=\"2\" fill=\"#c98d4e\" stroke=\"#7a4c20\" stroke-width=\"2.200\"/><path d=\"M-14-14 14 14M14-14-14 14\" stroke=\"#7a4c20\" stroke-width=\"2.200\"/>";
/// Von oben gesehen, blickt nach rechts: Raeder, Rumpf, Kopf mit zwei Augen.
pub const ROBO: &str = "<g stroke=\"#26323f\" stroke-width=\"1.600\" stroke-linejoin=\"round\"><rect x=\"-11\" y=\"-15.500\" width=\"18\" height=\"6\" rx=\"2\" fill=\"#26323f\"/><rect x=\"-11\" y=\"9.500\" width=\"18\" height=\"6\" rx=\"2\" fill=\"#26323f\"/><path d=\"M-11-10.500H4L15-4.500V4.500L4 10.500H-11A3 3 0 0 1-14 7.500V-7.500A3 3 0 0 1-11-10.500Z\" fill=\"#e08a1e\"/></g><circle cx=\"7\" cy=\"-4\" r=\"2.800\" fill=\"#fff\"/><circle cx=\"7\" cy=\"4\" r=\"2.800\" fill=\"#fff\"/><circle cx=\"8\" cy=\"-4\" r=\"1.400\" fill=\"#26323f\"/><circle cx=\"8\" cy=\"4\" r=\"1.400\" fill=\"#26323f\"/>";
