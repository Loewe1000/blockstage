//! Die Maschine: fuehrt ein Programm Block fuer Block aus.
//!
//! Zeit ist hier keine Uhrzeit, sondern gezaehlte Bilder zu 1/30 Sekunde. Der
//! Lauf haengt darum allein an Startwert, Eingaben und der Zahl der
//! Teilschritte `n`. Zwei Fenster, die dieselben drei Dinge kennen, zeigen
//! dasselbe Bild, und Typst rechnet fuers Papier dasselbe aus wie der Browser.
//!
//! Die Regeln, wann ein Bild fertig ist, folgen dem beobachtbaren Verhalten
//! von Scratch 3: Jede Schleife gibt am Ende eines Durchlaufs ab. Hat sich
//! dabei etwas Sichtbares geaendert, ist das Bild fertig; wenn nicht, laufen
//! die Skripte im selben Bild weiter.

use crate::bilder::SCHRIFT;
use crate::feld::{Feld, KISTE, ROBO};
use crate::json::{schreib_liste, schreib_text, schreib_zahl};
use crate::programm::*;

pub const BILDER: f64 = 30.0;
/// Runden je Bild, wenn sich nichts Sichtbares tut. In Scratch begrenzt das
/// die Rechenzeit des Geraets, hier eine feste Zahl.
const RUNDEN: u32 = 500;
/// Bloecke je Bild. Danach ist das Bild fertig, komme, was wolle.
const DECKEL: u32 = 100_000;
const TIEFE: usize = 2_000;

#[derive(Clone, Debug, PartialEq)]
pub enum Nach {
    /// Ein Block der gezeigten Figur lief.
    Block,
    /// Ein Block einer anderen Figur lief.
    Fremd,
    /// Ein Skript wartet noch.
    Wartet,
    /// Das Bild ist fertig.
    Bild,
    /// Alle Skripte sind zu Ende.
    Ruhe,
}

#[derive(Clone)]
enum Warten {
    Nein,
    Bis(u32),
    Blase(u32, u32),
    Gleiten { x0: f64, y0: f64, x1: f64, y1: f64, ab: u32, dauer: u32 },
    Frage(u32),
    Skripte(Vec<u32>),
    /// Die Matrix gehoert bis dahin diesem Faden.
    Matrix(u32),
    Laufschrift { spalten: Vec<u8>, ab: u32, je: f64 },
    /// Zeichen nacheinander im Stand; das letzte bleibt.
    Zeichen { spalten: Vec<u8>, ab: u32 },
    Klang(u32),
}

/// Was der Calliope gerade zeigt, spielt und fuehlt.
#[derive(Default)]
struct Geraet {
    led: [u8; 25],
    hell: u8,
    rgb: [[u8; 3]; 3],
    rgb_hell: f64,
    /// Toene mit Dauer in Bildern, Beginn, von vorn?
    ton: Option<(Vec<(f64, u32)>, u32, bool)>,
    /// Der wievielte Klang das ist: Daran merkt die Buehne einen neuen.
    ton_nr: u32,
    /// So oft wurde das Geraet bewegt.
    bewegt: u32,
    fuehler: [f64; 7],
    /// Die letzte Bewegung und bis wann sie gilt.
    lage: Option<(String, u32)>,
    /// A und B zugleich gehalten; danach zaehlt keiner mehr einzeln.
    beide: bool,
    beide_los: bool,
    /// Ereignisse, die auf ihr noch laufendes Skript warten.
    schlange: Vec<u32>,
}
/// So viele Ereignisse merkt sich das Geraet, wie das echte.
const SCHLANGE: u32 = 10;

/// Zeichen zu Spalten: fuenf breit, eine frei. Was die Schrift nicht kennt,
/// also auch Umlaute, ist auf dem Geraet ein Fragezeichen.
fn spalten(t: &str) -> Vec<u8> {
    let mut o = vec![];
    for c in t.chars() {
        let c = if (' '..='~').contains(&c) { c } else { '?' };
        let z = &SCHRIFT[(c as usize - 32) * 5..][..5];
        for s in 0..5 { o.push((0..5).fold(0, |m, y| m | (z[y] >> (4 - s) & 1) << y)); }
        o.push(0);
    }
    o
}

const FUGE: usize = usize::MAX;

struct Rahmen { zurueck: usize, werte: Vec<Wert>, proz: usize }

struct Faden {
    nr: u32,
    skript: usize,
    figur: usize,
    pc: usize,
    zaehler: Vec<f64>,
    /// Laufende Schleifen: Kopf, Zeile, Durchlauf, Zahl aller oder 0.
    /// `FUGE` trennt wie bei `zaehler` die Ebenen eigener Bloecke.
    schleifen: Vec<(usize, u32, u32, u32)>,
    rahmen: Vec<Rahmen>,
    warten: Warten,
    zeile: u32,
    fertig: bool,
}

pub struct Figur {
    pub x: f64,
    pub y: f64,
    pub richtung: f64,
    pub groesse: f64,
    pub sichtbar: bool,
    pub kostuem: usize,
    pub dreh: Dreh,
    pub stift: bool,
    pub hsv: [f64; 3],
    pub durchsicht: f64,
    pub dicke: f64,
    pub blase: Option<(bool, String)>,
    blase_nr: u32,
    /// Farbe, Helligkeit, Durchsicht.
    effekt: [f64; 3],
    /// Welche Figur des Programms das ist; ein Klon hat die seines Originals.
    pub von: usize,
    pub klon: bool,
    /// Geloeschter Klon, der bis zum naechsten Bild noch seinen Platz hat.
    weg: bool,
    /// Eigene Werte der Variablen, die nicht fuer alle gelten.
    eigen: Vec<Wert>,
}
/// So viele Klone gibt es hoechstens, wie in Scratch.
const KLONE: usize = 300;
/// Und so lang wird eine Liste.
const LAENGE: usize = 200_000;
/// So viele Zeilen einer Liste zeigt die Buehne.
const ZEILEN: usize = 6;

/// Farbe und Helligkeit als Farbmatrix, wie sie SVG in `feColorMatrix` nimmt:
/// drei Zeilen aus vier Faktoren und einem Zuschlag. 200 dreht die Farbe einmal
/// herum, 100 macht weiss.
fn farbmatrix(e: &[f64; 3]) -> Option<[f64; 15]> {
    if e[0].rem_euclid(200.0) == 0.0 && e[1] == 0.0 { return None; }
    let (s, c) = (e[0] / 200.0 * std::f64::consts::TAU).sin_cos();
    let h = e[1] / 100.0;
    const L: [f64; 3] = [0.213, 0.715, 0.072];
    const S: [[f64; 3]; 3] = [[-0.213, -0.715, 0.928], [0.143, 0.140, -0.283], [-0.787, 0.715, 0.072]];
    let mut m = [0.0; 15];
    for z in 0..3 {
        for k in 0..3 { m[z * 5 + k] = ((L[k] + c * ((z == k) as u8 as f64 - L[k]) + s * S[z][k]) * 1e4).round() / 1e4; }
        m[z * 5 + 4] = h;
    }
    Some(m)
}

pub enum Spur {
    Linie { x1: f64, y1: f64, x2: f64, y2: f64, farbe: [u8; 3], deckt: f64, dicke: f64 },
    Abdruck { figur: usize, kostuem: usize, x: f64, y: f64, dreh: f64, spiegel: bool, groesse: f64, effekt: [f64; 3] },
}

pub struct Maschine {
    pub p: Programm,
    /// Erst die Figuren des Programms, dahinter ihre Klone.
    pub figuren: Vec<Figur>,
    /// Ihre Ebenen, die vorderste zuerst.
    reihe: Vec<usize>,
    pub werte: Vec<Wert>,
    listen: Vec<Vec<Wert>>,
    liste_da: Vec<bool>,
    /// Wo sich eine Liste zuletzt geaendert hat: Das Stueck zeigt die Buehne.
    liste_bei: Vec<usize>,
    hintergrund: usize,
    pub sichtbar: Vec<bool>,
    pub spur: Vec<Spur>,
    /// Zaehlt, wie oft geloescht wurde: Die Buehne malt dann von vorn.
    pub epoche: u32,
    faeden: Vec<Faden>,
    naechster: u32,
    pub n: u64,
    pub bild: u32,
    im_bild: bool,
    dran: usize,
    runde: u32,
    tat: bool,
    neu_malen: bool,
    im_bild_bloecke: u32,
    uhr_ab: u32,
    pub frage: Option<(u32, String)>,
    pub antwort: String,
    unten: Vec<(String, u32)>,
    pub maus: (f64, f64, bool),
    wuerfel: u64,
    pub meldung: Option<&'static str>,
    pub schritt: u32,
    /// Gelaufene Bloecke der gezeigten Figur.
    pub bloecke: u32,
    blasen: u32,
    g: Geraet,
    pub f: Option<Feld>,
    /// Von Hand angehalten: Dann gibt es kein Ergebnis.
    gehalten: bool,
}

fn sauber(z: f64) -> f64 {
    let r = z.round();
    if (z - r).abs() < 1e-9 { r } else { z }
}

/// Winkelfunktionen auf zehn Stellen: sin 30 ist 0,5 und nicht knapp daneben.
fn zehn(z: f64) -> f64 { (z * 1e10).round() / 1e10 }

pub fn zahl_text(z: f64) -> String {
    if z.is_nan() { "NaN".into() }
    else if z.is_infinite() { if z > 0.0 { "Infinity".into() } else { "-Infinity".into() } }
    else if z == 0.0 { "0".into() }
    else { format!("{z}") }
}

impl Wert {
    pub fn zahl(&self) -> f64 {
        let z = match self {
            Wert::Zahl(z) => *z,
            Wert::Wahr(b) => *b as u8 as f64,
            Wert::Text(t) => lies_zahl(t).unwrap_or(0.0),
        };
        if z.is_nan() { 0.0 } else { z }
    }
    pub fn text(&self) -> String {
        match self {
            Wert::Zahl(z) => zahl_text(*z),
            Wert::Wahr(b) => if *b { "true".into() } else { "false".into() },
            Wert::Text(t) => t.clone(),
        }
    }
    pub fn wahr(&self) -> bool {
        match self {
            Wert::Wahr(b) => *b,
            Wert::Zahl(z) => *z != 0.0 && !z.is_nan(),
            Wert::Text(t) => !(t.is_empty() || t == "0" || t.eq_ignore_ascii_case("false")),
        }
    }
    /// Fuer die Anzeige: hoechstens zwei Stellen hinter dem Komma.
    pub fn anzeige(&self) -> String {
        match self {
            Wert::Zahl(z) if z.is_finite() && z.fract() != 0.0 && z.abs() >= 0.01 =>
                zahl_text((z * 100.0).round() / 100.0),
            w => w.text(),
        }
    }
}

/// Eine Zahl, wie ein Mensch sie in ein Feld schreibt. Rusts Leser naehme auch
/// `inf` und `nan`; die sind hier Text.
fn lies_zahl(t: &str) -> Option<f64> {
    let t = t.trim();
    if t.is_empty() || t.chars().any(|c| c.is_alphabetic() && c != 'e' && c != 'E') { return None; }
    t.parse().ok()
}

fn vergleiche(a: &Wert, b: &Wert) -> std::cmp::Ordering {
    let z = |w: &Wert| match w {
        Wert::Zahl(z) => Some(*z),
        Wert::Wahr(b) => Some(*b as u8 as f64),
        Wert::Text(t) => lies_zahl(t),
    };
    if let (Some(x), Some(y)) = (z(a), z(b)) {
        return x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Greater);
    }
    a.text().to_lowercase().cmp(&b.text().to_lowercase())
}

fn richtung(r: f64) -> f64 {
    if !r.is_finite() { return 90.0; }
    let r = sauber(r.rem_euclid(360.0));
    if r > 180.0 { r - 360.0 } else { r }
}

fn hsv_rgb(h: [f64; 3]) -> [u8; 3] {
    let (h, s, v) = (h[0].rem_euclid(100.0) / 100.0 * 6.0, h[1] / 100.0, h[2] / 100.0);
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x),
    };
    [r, g, b].map(|k| ((k + v - c) * 255.0).round() as u8)
}
fn rgb_hsv(c: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = c.map(|k| k as f64 / 255.0);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    let h = if d == 0.0 { 0.0 }
        else if hi == r { ((g - b) / d).rem_euclid(6.0) }
        else if hi == g { (b - r) / d + 2.0 }
        else { (r - g) / d + 4.0 };
    [h / 6.0 * 100.0, if hi == 0.0 { 0.0 } else { d / hi * 100.0 }, hi * 100.0]
}
fn farbe(w: &Wert) -> [u8; 3] {
    let t = w.text();
    let t = t.trim();
    if let Some(h) = t.strip_prefix('#') {
        let h: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.into() };
        let u = u32::from_str_radix(&h, 16).unwrap_or(0);
        return [(u >> 16) as u8, (u >> 8) as u8, u as u8];
    }
    let u = w.zahl() as u32;
    [(u >> 16) as u8, (u >> 8) as u8, u as u8]
}

/// Umriss zum Beruehren: Mitte, halbe Seiten, Winkel, rund.
struct Umriss { x: f64, y: f64, b: f64, h: f64, w: f64, rund: bool }

impl Umriss {
    fn ecken(&self) -> [(f64, f64); 4] {
        let (s, c) = self.w.to_radians().sin_cos();
        [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)].map(|(i, j)| {
            let (u, v) = (i * self.b, j * self.h);
            // Uhrzeigersinn, y nach oben.
            (self.x + u * c + v * s, self.y - u * s + v * c)
        })
    }
    /// Halbe Ausdehnung laengs der Achsen.
    fn weite(&self) -> (f64, f64) {
        if self.rund { let r = self.b.max(self.h); return (r, r); }
        let (s, c) = self.w.to_radians().sin_cos();
        ((self.b * c).abs() + (self.h * s).abs(), (self.b * s).abs() + (self.h * c).abs())
    }
    /// Abstand eines Punkts, 0 im Inneren.
    fn abstand(&self, px: f64, py: f64) -> f64 {
        let (dx, dy) = (px - self.x, py - self.y);
        if self.rund { return (dx.hypot(dy) - self.b.max(self.h)).max(0.0); }
        let (s, c) = self.w.to_radians().sin_cos();
        let (u, v) = (dx * c - dy * s, dx * s + dy * c);
        (u.abs() - self.b).max(0.0).hypot((v.abs() - self.h).max(0.0))
    }
    fn trifft(&self, o: &Umriss) -> bool {
        if self.rund { return o.abstand(self.x, self.y) < self.b.max(self.h); }
        if o.rund { return o.trifft(self); }
        // Zwei Rechtecke: Trennt sie keine ihrer vier Achsen, treffen sie sich.
        let (a, b) = (self.ecken(), o.ecken());
        for w in [self.w, o.w] {
            let (s, c) = w.to_radians().sin_cos();
            for (ax, ay) in [(c, -s), (s, c)] {
                let spanne = |e: &[(f64, f64); 4]| e.iter().map(|p| p.0 * ax + p.1 * ay)
                    .fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                let ((a0, a1), (b0, b1)) = (spanne(&a), spanne(&b));
                if a1 <= b0 || b1 <= a0 { return false; }
            }
        }
        true
    }
}

impl Maschine {
    pub fn neu(p: Programm) -> Self {
        let mut m = Maschine {
            p, figuren: vec![], reihe: vec![], listen: vec![], liste_da: vec![], liste_bei: vec![], hintergrund: 0, werte: vec![], sichtbar: vec![], spur: vec![], epoche: 0, faeden: vec![],
            naechster: 1, n: 0, bild: 0, im_bild: false, dran: 0, runde: 0, tat: false, neu_malen: false,
            im_bild_bloecke: 0, uhr_ab: 0, frage: None, antwort: String::new(), unten: vec![],
            maus: (0.0, 0.0, false), wuerfel: 1, meldung: None, schritt: 0, bloecke: 0, blasen: 0,
            g: Geraet::default(), f: None, gehalten: false,
        };
        m.zurueck(1);
        m
    }

    /// Alles auf Anfang, ohne dass etwas laeuft.
    pub fn zurueck(&mut self, saat: u64) {
        let eigen: Vec<Wert> = if self.p.eigen.contains(&true) { self.p.variablen.iter().map(|v| v.1.clone()).collect() } else { vec![] };
        self.figuren = self.p.figuren.iter().enumerate().map(|(von, f)| Figur {
            x: f.x, y: f.y, richtung: richtung(f.richtung), groesse: f.groesse, sichtbar: f.sichtbar, kostuem: 0,
            dreh: f.dreh, stift: false, hsv: [66.67, 80.0, 85.0], durchsicht: 0.0, dicke: 1.0, blase: None, blase_nr: 0,
            effekt: [0.0; 3], von, klon: false, weg: false, eigen: eigen.clone(),
        }).collect();
        self.reihe = (0..self.figuren.len()).collect();
        self.listen = self.p.listen.iter().map(|l| l.1.clone()).collect();
        self.liste_da = self.p.listen.iter().map(|l| l.2).collect();
        self.liste_bei = vec![0; self.listen.len()];
        self.hintergrund = 0;
        self.werte = self.p.variablen.iter().map(|v| v.1.clone()).collect();
        self.sichtbar = self.p.variablen.iter().map(|v| v.2).collect();
        self.spur.clear();
        self.epoche += 1;
        self.faeden.clear();
        self.unten.clear();
        self.frage = None;
        self.antwort.clear();
        self.meldung = None;
        (self.n, self.bild, self.im_bild, self.dran, self.uhr_ab, self.schritt) = (0, 0, false, 0, 0, 0);
        self.bloecke = 0;
        self.maus = (0.0, 0.0, false);
        self.wuerfel = saat;
        self.g = Geraet { hell: 255, rgb_hell: 100.0, fuehler: self.p.fuehlerwerte, schlange: vec![0; self.p.skripte.len()], ..Default::default() };
        self.f = self.p.feld.clone();
        self.gehalten = false;
        if self.p.jwinf {
            for f in &mut self.figuren { (f.stift, f.hsv, f.dicke) = (true, [0.0, 0.0, 0.0], 3.0); }
        }
    }
    /// Was aus der Aufgabe geworden ist, sobald das Programm aus ist.
    fn ergebnis(&self) -> Option<(&'static str, u32)> {
        let f = self.f.as_ref()?;
        if let Some(a) = f.aus { return Some((a, 0)); }
        if self.n == 0 || self.gehalten || self.meldung.is_some() || self.lebt() { None } else { f.ergebnis() }
    }

    pub fn flagge(&mut self, saat: u64) {
        self.zurueck(saat);
        self.uhr_ab = 1; // Das erste Bild ist der Zeitpunkt null.
        let start = self.wecke(|s| s.kopf == Kopf::Flagge, true, None);
        for nr in self.wecke(|s| s.kopf == Kopf::Dauer, true, None) {
            if let Some(f) = self.faeden.iter_mut().find(|f| f.nr == nr) { f.warten = Warten::Skripte(start.clone()); }
        }
    }

    /// Passende Skripte beginnen, bei der Figur und bei jedem ihrer Klone.
    /// `nur`: bei dieser einen.
    fn wecke(&mut self, passt: impl Fn(&Skript) -> bool, neustart: bool, nur: Option<usize>) -> Vec<u32> {
        let mut nrn = vec![];
        for i in 0..self.p.skripte.len() {
            let s = &self.p.skripte[i];
            if !passt(s) { continue; }
            let (von, pc) = (s.figur, s.start);
            for figur in 0..self.figuren.len() {
                let g = &self.figuren[figur];
                if g.von != von || g.weg || nur.is_some_and(|n| n != figur) { continue; }
                let alt = self.faeden.iter().position(|f| f.skript == i && f.figur == figur && !f.fertig);
                if alt.is_some() && !neustart { continue; }
                let nr = self.naechster;
                self.naechster += 1;
                let f = Faden { nr, skript: i, figur, pc, zaehler: vec![], schleifen: vec![], rahmen: vec![], warten: Warten::Nein, zeile: 0, fertig: false };
                match alt { Some(a) => self.faeden[a] = f, None => self.faeden.push(f) }
                nrn.push(nr);
            }
        }
        nrn
    }

    // ── Klone, Ebenen, Listen ────────────────────────────────────────────────

    fn klone(&mut self, i: usize) {
        if self.figuren.iter().filter(|f| f.klon && !f.weg).count() >= KLONE { return; }
        let f = &self.figuren[i];
        let k = Figur { klon: true, weg: false, blase: None, blase_nr: 0, eigen: f.eigen.clone(), ..*f };
        let nr = self.figuren.len();
        self.figuren.push(k);
        // Er steht unmittelbar hinter dem, von dem er stammt.
        let p = self.reihe.iter().position(|r| *r == i).map_or(0, |p| p + 1);
        self.reihe.insert(p, nr);
        self.neu_malen = true;
        self.wecke(|s| s.kopf == Kopf::Klon, true, Some(nr));
    }
    fn loesche_klon(&mut self, i: usize) {
        if !self.figuren[i].klon { return; }
        self.figuren[i].weg = true;
        for f in &mut self.faeden { if f.figur == i { f.fertig = true; } }
        self.neu_malen = true;
    }
    /// Geloeschte Klone geben ihren Platz frei. Nur zwischen zwei Bildern, denn
    /// die Nummern dahinter ruecken nach.
    fn aufraeumen(&mut self) {
        if !self.figuren.iter().any(|f| f.weg) { return; }
        let mut neu = vec![0; self.figuren.len()];
        let mut n = 0;
        for (i, f) in self.figuren.iter().enumerate() { neu[i] = n; if !f.weg { n += 1; } }
        self.faeden.retain(|f| !f.fertig);
        for f in &mut self.faeden { f.figur = neu[f.figur]; }
        let figuren = &self.figuren;
        self.reihe.retain(|r| !figuren[*r].weg);
        for r in &mut self.reihe { *r = neu[*r]; }
        self.figuren.retain(|f| !f.weg);
    }
    /// Alles steht still: Die Klone verschwinden, die Effekte auch.
    fn feierabend(&mut self) {
        for f in &mut self.faeden { f.fertig = true; }
        for f in &mut self.figuren { (f.blase, f.effekt, f.weg) = (None, [0.0; 3], f.klon); }
        self.frage = None;
    }
    fn ebenen(&mut self, i: usize, n: f64) {
        let Some(p) = self.reihe.iter().position(|r| *r == i) else { return };
        self.reihe.remove(p);
        let z = (p as f64 - n.trunc()).clamp(0.0, self.reihe.len() as f64) as usize;
        self.reihe.insert(z, i);
        self.neu_malen = true;
    }
    fn wechsle(&mut self, w: Option<Wert>, warten: bool, r: usize) -> bool {
        let n = self.p.hintergruende.len() as f64;
        if n == 0.0 { return false; }
        let jetzt = self.hintergrund as f64;
        let ziel = match w {
            None => jetzt + 1.0,
            Some(w) => {
                let t = w.text().trim().to_lowercase();
                match (self.p.hintergruende.iter().position(|h| h.trim().to_lowercase() == t), rueckt(&t)) {
                    (Some(p), _) => p as f64,
                    (_, Some(0)) => self.wuerfle(0.0, n - 1.0),
                    (_, Some(d)) => jetzt + d as f64,
                    _ => match lies_zahl(&t) { Some(z) => z.round() - 1.0, None => return false },
                }
            }
        };
        let z = ziel.rem_euclid(n) as usize;
        self.hintergrund = z;
        self.neu_malen = true;
        let ich = self.faeden[r].nr;
        let nrn = self.wecke(|s| s.kopf == Kopf::Hintergrund(z), true, None);
        if self.faeden[r].nr != ich { return true; }
        if warten && !nrn.is_empty() { self.faeden[r].warten = Warten::Skripte(nrn); return true; }
        false
    }
    /// Welches Element ist gemeint? `mehr`: Auch die Stelle dahinter zaehlt.
    fn stelle_in(&mut self, l: usize, w: &Wert, mehr: usize) -> Option<usize> {
        let n = self.listen[l].len();
        if let Wert::Text(t) = w {
            match t.trim().to_lowercase().as_str() {
                "letztes" | "letzte" | "letzter" | "last" => return (n + mehr).checked_sub(1),
                "zufälliges" | "zufällig" | "zufall" | "random" | "any" => return if n + mehr == 0 { None } else { Some(self.wuerfle(1.0, (n + mehr) as f64) as usize - 1) },
                _ => {}
            }
        }
        let z = w.zahl().floor();
        (z >= 1.0 && z <= (n + mehr) as f64).then(|| z as usize - 1)
    }
    fn merke_liste(&mut self, l: usize, bei: usize) {
        self.liste_bei[l] = bei;
        self.neu_malen |= self.liste_da[l];
    }
    fn lies_var(&self, v: usize, i: usize) -> &Wert {
        if self.p.eigen[v] { &self.figuren[i].eigen[v] } else { &self.werte[v] }
    }

    pub fn lebt(&self) -> bool { self.faeden.iter().any(|f| !f.fertig) || self.klingt() || self.g.schlange.iter().any(|n| *n > 0) }

    /// Spielt eine Melodie, die irgendwann aufhoert?
    fn klingt(&self) -> bool {
        self.g.ton.as_ref().is_some_and(|(t, ab, immer)| !immer && self.bild < ab + t.iter().map(|t| t.1).sum::<u32>())
    }
    fn hertz(&self) -> f64 {
        let Some((t, ab, immer)) = &self.g.ton else { return 0.0 };
        let alle: u32 = t.iter().map(|t| t.1).sum();
        let mut b = self.bild.saturating_sub(*ab);
        if *immer { b %= alle.max(1); }
        for (h, d) in t { if b < *d { return *h; } b -= d; }
        0.0
    }

    /// Auch wenn gerade nichts laeuft, kann ein Kopfblock noch auf etwas warten.
    pub fn horcht(&self) -> bool {
        self.p.skripte.iter().any(|s| matches!(s.kopf, Kopf::Taste(_) | Kopf::Klick | Kopf::Druck(_) | Kopf::Geste(_)))
    }

    pub fn halt(&mut self) {
        self.feierabend();
        self.g.ton = None;
        self.gehalten = true;
        self.g.schlange.fill(0);
    }

    // ── Eingaben ─────────────────────────────────────────────────────────────

    /// Ein Ereignis des Geraets. Laeuft sein Skript noch, stellt es sich an.
    fn ereignis(&mut self, kopf: Kopf) {
        for i in 0..self.p.skripte.len() {
            if self.p.skripte[i].kopf == kopf { self.g.schlange[i] = (self.g.schlange[i] + 1).min(SCHLANGE); }
        }
        self.schlange_abbauen();
    }
    fn schlange_abbauen(&mut self) {
        for i in 0..self.g.schlange.len() {
            if self.g.schlange[i] == 0 || self.faeden.iter().any(|f| f.skript == i && !f.fertig) { continue; }
            self.g.schlange[i] -= 1;
            let start = self.p.skripte[i].start;
            self.wecke(|s| s.start == start, false, None);
        }
    }
    pub fn geste(&mut self, t: &str) { self.g.bewegt += 1; self.g.lage = Some((t.into(), self.bild + 30)); self.ereignis(Kopf::Geste(t.into())); }
    pub fn fuehle(&mut self, i: usize, z: f64) { if let Some(f) = self.g.fuehler.get_mut(i) { *f = z; } }

    /// Ein Knopf loest wie am Geraet beim Loslassen aus.
    fn knopf(&mut self, t: &str, unten: bool) {
        let teile: &[&str] = if t == "ab" { &["a", "b"] } else { &[t] };
        if unten {
            for k in teile { if !self.gedrueckt(k) { self.unten.push((k.to_string(), self.bild)); } }
            if self.gedrueckt("a") && self.gedrueckt("b") { self.g.beide = true; }
            return;
        }
        if !teile.iter().any(|k| self.gedrueckt(k)) { return; }
        self.unten.retain(|u| !teile.contains(&u.0.as_str()));
        if self.g.beide && matches!(t, "a" | "b" | "ab") {
            if !self.g.beide_los { self.g.beide_los = true; self.ereignis(Kopf::Druck("ab".into())); }
            if !self.gedrueckt("a") && !self.gedrueckt("b") { (self.g.beide, self.g.beide_los) = (false, false); }
        } else {
            self.ereignis(Kopf::Druck(t.into()));
        }
    }

    pub fn taste(&mut self, t: &str, unten: bool) {
        if self.p.geraet { return self.knopf(t, unten); }
        if !unten { self.unten.retain(|u| u.0 != t); return; }
        if self.unten.iter().any(|u| u.0 == t) { return; }
        self.unten.push((t.into(), self.bild));
        self.taste_wecken(t);
    }
    fn taste_wecken(&mut self, t: &str) {
        self.wecke(|s| matches!(&s.kopf, Kopf::Taste(x) if x == t || x == "any"), false, None);
    }
    pub fn maus_bei(&mut self, x: f64, y: f64) {
        self.maus.0 = x.clamp(-240.0, 240.0).round();
        self.maus.1 = y.clamp(-180.0, 180.0).round();
    }
    pub fn maus_taste(&mut self, unten: bool) {
        self.maus.2 = unten;
        if !unten { return; }
        let (x, y, _) = self.maus;
        let oben = self.reihe.iter().copied().find(|&i| self.figuren[i].sichtbar && !self.figuren[i].weg && self.umriss(i).abstand(x, y) == 0.0);
        if let Some(o) = oben { self.wecke(|s| s.kopf == Kopf::Klick, true, Some(o)); }
    }
    pub fn antworte(&mut self, t: &str) {
        if self.frage.take().is_some() { self.antwort = t.into(); }
    }

    // ── Geometrie ────────────────────────────────────────────────────────────

    /// Drehwinkel und Spiegelung, wie die Figur gezeichnet wird.
    pub fn lage(&self, i: usize) -> (f64, bool) {
        let f = &self.figuren[i];
        match f.dreh {
            Dreh::Rundum => (f.richtung - 90.0, false),
            Dreh::LinksRechts => (0.0, f.richtung < 0.0),
            Dreh::Fest => (0.0, false),
        }
    }
    fn umriss(&self, i: usize) -> Umriss {
        let f = &self.figuren[i];
        let (b, h, rund) = self.p.figuren[f.von].kostueme.get(f.kostuem).map(|k| (k.b, k.h, k.rund)).unwrap_or((1.0, 1.0, false));
        let g = f.groesse / 200.0;
        Umriss { x: f.x, y: f.y, b: b * g, h: h * g, w: self.lage(i).0, rund }
    }
    fn am_rand(&self, i: usize) -> bool {
        let u = self.umriss(i);
        let (b, h) = u.weite();
        u.x - b < -240.0 || u.x + b > 240.0 || u.y - h < -180.0 || u.y + h > 180.0
    }
    /// Versetzen. Ein Zipfel bleibt immer auf der Buehne, und der Stift zieht mit.
    fn setze(&mut self, i: usize, x: f64, y: f64) {
        let (b, h) = self.umriss(i).weite();
        let (rx, ry) = (240.0 + b - b.min(15.0), 180.0 + h - h.min(15.0));
        let nx = sauber(if x.is_finite() { x.clamp(-rx, rx) } else { self.figuren[i].x });
        let ny = sauber(if y.is_finite() { y.clamp(-ry, ry) } else { self.figuren[i].y });
        let f = &mut self.figuren[i];
        let (ax, ay) = (f.x, f.y);
        f.x = nx;
        f.y = ny;
        if f.stift && (ax != nx || ay != ny) { self.male(i, ax, ay); }
        self.neu_malen |= self.figuren[i].sichtbar || self.figuren[i].stift;
    }
    fn male(&mut self, i: usize, ax: f64, ay: f64) {
        let f = &self.figuren[i];
        self.spur.push(Spur::Linie { x1: ax, y1: ay, x2: f.x, y2: f.y, farbe: hsv_rgb(f.hsv),
            deckt: 1.0 - f.durchsicht / 100.0, dicke: f.dicke });
        self.neu_malen = true;
    }
    fn drehe_auf(&mut self, i: usize, r: f64) {
        self.figuren[i].richtung = richtung(r);
        self.neu_malen |= self.figuren[i].sichtbar;
    }
    /// Am Rand umkehren: Einfall gleich Ausfall, danach ganz auf die Buehne.
    fn pralle(&mut self, i: usize) {
        if !self.am_rand(i) { return; }
        let u = self.umriss(i);
        let (b, h) = u.weite();
        // Wie weit steht sie ueber? Die am weitesten ueberstehende Seite zaehlt.
        let ueber = [(-240.0 - (u.x - b), 0), (u.x + b - 240.0, 1), (-180.0 - (u.y - h), 2), (u.y + h - 180.0, 3)];
        let seite = ueber.iter().fold(ueber[0], |m, x| if x.0 > m.0 { *x } else { m }).1;
        let (s, c) = self.figuren[i].richtung.to_radians().sin_cos();
        let (dx, dy) = match seite { 0 => (s.abs(), c), 1 => (-s.abs(), c), 2 => (s, c.abs()), _ => (s, -c.abs()) };
        self.drehe_auf(i, sauber(dx.atan2(dy).to_degrees()));
        let (b, h) = self.umriss(i).weite();
        let (gx, gy) = ((240.0 - b).max(0.0), (180.0 - h).max(0.0));
        let f = &self.figuren[i];
        let (x, y) = (f.x.clamp(-gx, gx), f.y.clamp(-gy, gy));
        self.setze(i, x, y);
    }

    // ── Ausdruecke ───────────────────────────────────────────────────────────

    fn zufall(&mut self) -> f64 {
        self.wuerfel = self.wuerfel.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.wuerfel;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn wuerfle(&mut self, a: f64, b: f64) -> f64 {
        let (a, b) = (a.min(b), a.max(b));
        if a.fract() == 0.0 && b.fract() == 0.0 { a + (self.zufall() * (b - a + 1.0)).floor() }
        else { a + self.zufall() * (b - a) }
    }
    fn eigen(&self, e: Eigen, i: usize) -> Wert {
        let f = &self.figuren[i];
        Wert::Zahl(match e {
            Eigen::X => f.x,
            Eigen::Y => f.y,
            Eigen::Richtung => f.richtung,
            Eigen::Groesse => f.groesse.round(),
            Eigen::KostuemNr => f.kostuem as f64 + 1.0,
            Eigen::KostuemName => return Wert::Text(self.p.figuren[f.von].kostueme[f.kostuem].name.clone()),
        })
    }
    fn gedrueckt(&self, t: &str) -> bool {
        if t == "any" { !self.unten.is_empty() } else { self.unten.iter().any(|u| u.0 == t) }
    }

    fn rechne(&mut self, a: &Aus, i: usize, r: usize) -> Wert {
        use Wert::*;
        macro_rules! z { ($x:expr) => { self.rechne($x, i, r).zahl() } }
        match a {
            Aus::Fest(w) => w.clone(),
            Aus::Var(v) => self.lies_var(*v, i).clone(),
            Aus::Param(p) => self.faeden[r].rahmen.last().and_then(|x| x.werte.get(*p)).cloned().unwrap_or(Zahl(0.0)),
            Aus::Bin(o, x, y) => {
                if *o == Rechne::Verbinde { return Text(self.rechne(x, i, r).text() + &self.rechne(y, i, r).text()); }
                if *o == Rechne::Zeichen {
                    let n = z!(x);
                    let t = self.rechne(y, i, r).text();
                    return Text(if n >= 1.0 { t.chars().nth(n as usize - 1).map(String::from).unwrap_or_default() } else { String::new() });
                }
                let (x, y) = (z!(x), z!(y));
                Zahl(match o {
                    Rechne::Plus => x + y,
                    Rechne::Minus => x - y,
                    Rechne::Mal => x * y,
                    Rechne::Durch => x / y,
                    Rechne::Hoch => x.powf(y),
                    Rechne::Rest => x % y,
                    Rechne::Min => x.min(y),
                    Rechne::Max => x.max(y),
                    Rechne::Mod => { let m = x % y; if m != 0.0 && (m < 0.0) != (y < 0.0) { m + y } else { m } }
                    _ => self.wuerfle(x, y),
                })
            }
            Aus::Vgl(o, x, y) => {
                let (x, y) = (self.rechne(x, i, r), self.rechne(y, i, r));
                Wahr(match o {
                    Vergleich::Kleiner => vergleiche(&x, &y).is_lt(),
                    Vergleich::Gleich => vergleiche(&x, &y).is_eq(),
                    Vergleich::Groesser => vergleiche(&x, &y).is_gt(),
                    Vergleich::Enthaelt => x.text().to_lowercase().contains(&y.text().to_lowercase()),
                })
            }
            Aus::Und(x, y) => Wahr(self.rechne(x, i, r).wahr() && self.rechne(y, i, r).wahr()),
            Aus::Oder(x, y) => Wahr(self.rechne(x, i, r).wahr() || self.rechne(y, i, r).wahr()),
            Aus::Nicht(x) => Wahr(!self.rechne(x, i, r).wahr()),
            Aus::Fkt(f, x) => {
                let x = z!(x);
                Zahl(match f {
                    Fkt::Betrag => x.abs(),
                    Fkt::Ab => x.floor(),
                    Fkt::Auf => x.ceil(),
                    Fkt::Runde => (x + 0.5).floor(),
                    Fkt::Wurzel => x.sqrt(),
                    Fkt::Sin => zehn(x.to_radians().sin()),
                    Fkt::Cos => zehn(x.to_radians().cos()),
                    Fkt::Tan => match x.rem_euclid(360.0) {
                        w if w == 90.0 => f64::INFINITY,
                        w if w == 270.0 => f64::NEG_INFINITY,
                        _ => zehn(x.to_radians().tan()),
                    },
                    Fkt::Asin => zehn(x.asin().to_degrees()),
                    Fkt::Acos => zehn(x.acos().to_degrees()),
                    Fkt::Atan => zehn(x.atan().to_degrees()),
                    Fkt::Ln => x.ln(),
                    Fkt::Log => x.log10(),
                    Fkt::ExpE => x.exp(),
                    Fkt::Exp10 => 10f64.powf(x),
                })
            }
            Aus::Laenge(x) => Zahl(self.rechne(x, i, r).text().chars().count() as f64),
            Aus::Eigen(e) => self.eigen(*e, i),
            Aus::Fremd(e, f) => self.eigen(*e, *f),
            Aus::Stoppuhr => Zahl((self.bild.saturating_sub(self.uhr_ab) as f64 / BILDER * 1000.0).round() / 1000.0),
            Aus::Antwort => Text(self.antwort.clone()),
            Aus::MausX => Zahl(self.maus.0),
            Aus::MausY => Zahl(self.maus.1),
            Aus::MausUnten => Wahr(self.maus.2),
            Aus::Taste(t) => {
                let t = self.rechne(t, i, r).text();
                Wahr(self.gedrueckt(&taste(&t).unwrap_or(t)))
            }
            Aus::BeruehrtRand => Wahr(self.am_rand(i)),
            Aus::BeruehrtMaus => Wahr(self.umriss(i).abstand(self.maus.0, self.maus.1) == 0.0),
            // Auch ihre Klone zaehlen, und bei der eigenen Figur alle ausser mir.
            Aus::BeruehrtFigur(f) => Wahr(self.figuren[i].sichtbar && self.figuren.iter().enumerate().any(|(k, g)| k != i && g.von == *f
                && g.sichtbar && !g.weg && self.umriss(i).trifft(&self.umriss(k)))),
            Aus::Element(l, n) => { let n = self.rechne(n, i, r); self.stelle_in(*l, &n, 0).map_or(Text(String::new()), |p| self.listen[*l][p].clone()) }
            Aus::Nimm(l, n) => {
                let n = self.rechne(n, i, r);
                match self.stelle_in(*l, &n, 0) { Some(p) => { self.merke_liste(*l, p); self.listen[*l].remove(p) } None => Text(String::new()) }
            }
            Aus::Position(l, w) => { let w = self.rechne(w, i, r); Zahl(self.listen[*l].iter().position(|x| vergleiche(x, &w).is_eq()).map_or(0.0, |p| p as f64 + 1.0)) }
            Aus::Lang(l) => Zahl(self.listen[*l].len() as f64),
            Aus::Hat(l, w) => { let w = self.rechne(w, i, r); Wahr(self.listen[*l].iter().any(|x| vergleiche(x, &w).is_eq())) }
            // Lauter einzelne Zeichen ergeben ein Wort, sonst stehen Leerzeichen dazwischen.
            Aus::Ganz(l) => {
                let t: Vec<String> = self.listen[*l].iter().map(|w| w.text()).collect();
                Text(t.join(if t.iter().all(|t| t.chars().count() == 1) { "" } else { " " }))
            }
            Aus::HintergrundNr => Zahl(self.hintergrund as f64 + 1.0),
            Aus::HintergrundName => Text(self.p.hintergruende.get(self.hintergrund).cloned().unwrap_or_default()),
            Aus::AbstandMaus => { let f = &self.figuren[i]; Zahl((f.x - self.maus.0).hypot(f.y - self.maus.1)) }
            Aus::Fuehler(f) => Zahl(self.g.fuehler[*f]),
            Aus::Gedrueckt(t) => Wahr(if t == "ab" { self.gedrueckt("a") && self.gedrueckt("b") } else { self.gedrueckt(t) }),
            Aus::Led(x, y) => { let p = (z!(x), z!(y)); Wahr(Self::stelle(p).is_some_and(|s| self.g.led[s] > 0)) }
            Aus::Rgb(x, y, w) => {
                let k = [z!(x), z!(y), z!(w)].map(|k| k.clamp(0.0, 255.0).floor());
                Zahl(k[0] * 65536.0 + k[1] * 256.0 + k[2])
            }
            Aus::Lage(t) => Wahr(self.g.lage.as_ref().is_some_and(|l| l.0 == *t && self.bild < l.1)),
            Aus::Welt(s) => match self.f.as_mut().map(|f| f.sinn(*s)) { Some(Ok(z)) => Zahl(z), Some(Err(b)) => Wahr(b), None => Zahl(0.0) },
            Aus::AbstandFigur(o) => { let (f, o) = (&self.figuren[i], &self.figuren[*o]); Zahl((f.x - o.x).hypot(f.y - o.y)) }
        }
    }

    fn ort(&mut self, z: Ziel) -> (f64, f64) {
        match z {
            Ziel::Maus => (self.maus.0, self.maus.1),
            Ziel::Zufall => { let x = self.wuerfle(-240.0, 240.0); (x, self.wuerfle(-180.0, 180.0)) }
            Ziel::Figur(f) => (self.figuren[f].x, self.figuren[f].y),
        }
    }

    // ── Ablauf ───────────────────────────────────────────────────────────────

    fn neues_bild(&mut self) {
        self.aufraeumen();
        self.bild += 1;
        self.im_bild = true;
        (self.dran, self.runde, self.tat, self.neu_malen, self.im_bild_bloecke) = (0, 0, false, false, 0);
        // Eine gehaltene Taste loest ihren Kopfblock nach einer halben Sekunde
        // weiter aus, wie es die Tastatur auch taete.
        let gehalten: Vec<String> = self.unten.iter().filter(|u| self.bild - u.1 > 15).map(|u| u.0.clone()).collect();
        for t in gehalten { self.taste_wecken(&t); }
        self.schlange_abbauen();
    }

    /// Ein Teilschritt. Hoechstens ein Block laeuft.
    pub fn mikro(&mut self) -> Nach {
        self.n += 1;
        if !self.im_bild { self.neues_bild(); }
        loop {
            if self.dran >= self.faeden.len() {
                self.faeden.retain(|f| !f.fertig);
                self.dran = 0;
                let weiter = self.tat && !self.neu_malen && self.runde < RUNDEN && !self.faeden.is_empty();
                if !weiter {
                    self.im_bild = false;
                    return if self.lebt() { Nach::Bild } else { Nach::Ruhe };
                }
                self.runde += 1;
                self.tat = false;
            }
            if self.im_bild_bloecke >= DECKEL {
                self.faeden.retain(|f| !f.fertig);
                self.im_bild = false;
                return Nach::Bild;
            }
            if self.faeden[self.dran].fertig { self.dran += 1; continue; }
            if let Some(e) = self.lauf(self.dran) { return e; }
        }
    }

    /// Den Faden `r` bis hinter seinen naechsten Block bringen. `None`: Er kam
    /// dabei an kein Ende, das jemand sehen will.
    fn lauf(&mut self, r: usize) -> Option<Nach> {
        let i = self.faeden[r].figur;
        // Worauf wartet er?
        let bild = self.bild;
        let warten = std::mem::replace(&mut self.faeden[r].warten, Warten::Nein);
        let noch = match &warten {
            Warten::Nein => false,
            Warten::Bis(t) => bild < *t,
            Warten::Blase(t, nr) => {
                if bild >= *t && self.figuren[i].blase_nr == *nr { self.figuren[i].blase = None; self.neu_malen = true; }
                bild < *t
            }
            Warten::Gleiten { x0, y0, x1, y1, ab, dauer } => {
                let p = ((bild - ab) as f64 / *dauer as f64).min(1.0);
                self.setze(i, x0 + (x1 - x0) * p, y0 + (y1 - y0) * p);
                // Am Ziel, aber der naechste Block kommt erst im naechsten
                // Teilschritt, damit man das Ziel fuer sich sehen kann.
                if p >= 1.0 { return Some(Nach::Wartet); }
                true
            }
            Warten::Matrix(t) | Warten::Klang(t) => bild < *t,
            Warten::Laufschrift { spalten, ab, je } => {
                // Der Text kommt von rechts herein und laeuft ganz hinaus.
                let o = ((bild - ab) as f64 / je + 1e-6) as usize;
                for x in 0..5 {
                    let s = (o + x).checked_sub(4).and_then(|s| spalten.get(s)).copied().unwrap_or(0);
                    for y in 0..5 { self.g.led[y * 5 + x] = if s >> y & 1 == 1 { 255 } else { 0 }; }
                }
                if o >= spalten.len() + 4 { return Some(Nach::Wartet); }
                true
            }
            Warten::Zeichen { spalten, ab } => {
                let o = (bild - ab) as usize / 12 * 6;
                if o >= spalten.len() { return Some(Nach::Wartet); }
                for x in 0..25 { self.g.led[x] = if spalten[o + x % 5] >> (x / 5) & 1 == 1 { 255 } else { 0 }; }
                true
            }
            Warten::Frage(nr) => self.frage.as_ref().is_some_and(|f| f.0 == *nr),
            Warten::Skripte(l) => self.faeden.iter().any(|f| !f.fertig && l.contains(&f.nr)),
        };
        if noch {
            self.faeden[r].warten = warten;
            self.dran += 1;
            return Some(Nach::Wartet);
        }
        loop {
            let pc = self.faeden[r].pc;
            let op = self.p.ops[pc].clone();
            self.faeden[r].pc = pc + 1;
            self.im_bild_bloecke += 1;
            if op.zeile > 0 { self.faeden[r].zeile = op.zeile; }
            let mut ab = self.tue(&op, i, r, pc);
            // Der Roboter ist gescheitert: Hier endet alles.
            if self.f.as_ref().is_some_and(|f| f.aus.is_some()) {
                for f in &mut self.faeden { f.fertig = true; }
                ab = true;
            }
            if self.faeden.get(r).is_none_or(|f| f.fertig) || ab { self.dran += 1; }
            if op.zeile > 0 {
                // Eine Bedingung, die noch nicht gilt, ist Warten und keine Tat.
                if ab && self.faeden.get(r).is_some_and(|f| f.pc == pc) { return Some(Nach::Wartet); }
                self.tat = true;
                if self.figuren[i].von == 0 { self.schritt = op.zeile; self.bloecke += 1; return Some(Nach::Block); }
                return Some(Nach::Fremd);
            }
            if ab || self.faeden[r].fertig { return None; }
        }
    }

    fn bilder(s: f64) -> u32 { (s.max(0.0) * BILDER - 1e-9).ceil().clamp(1.0, 1e9) as u32 }

    fn stelle((x, y): (f64, f64)) -> Option<usize> {
        let (x, y) = (x.trunc(), y.trunc());
        ((0.0..5.0).contains(&x) && (0.0..5.0).contains(&y)).then(|| y as usize * 5 + x as usize)
    }
    /// Zeigt gerade ein anderes Skript etwas auf der Matrix?
    fn matrix_belegt(&self, r: usize) -> bool {
        self.faeden.iter().enumerate().any(|(k, f)| k != r && !f.fertig
            && matches!(f.warten, Warten::Matrix(_) | Warten::Laufschrift { .. } | Warten::Zeichen { .. }))
    }

    /// Einen Befehl ausfuehren. Wahr: Der Faden gibt fuer dieses Bild ab.
    fn tue(&mut self, op: &Op, i: usize, r: usize, pc: usize) -> bool {
        macro_rules! z { ($x:expr) => { self.rechne($x, i, r).zahl() } }
        match &op.tu {
            Tu::Gehe(a) => {
                let d = z!(a);
                let (s, c) = self.figuren[i].richtung.to_radians().sin_cos();
                let (x, y) = (self.figuren[i].x + d * s, self.figuren[i].y + d * c);
                self.setze(i, x, y);
            }
            Tu::Drehe(a, v) => { let d = z!(a) * v; self.drehe_auf(i, self.figuren[i].richtung + d); }
            Tu::Richtung(a) => { let d = z!(a); self.drehe_auf(i, d); }
            Tu::Zu(zi) => {
                let (x, y) = self.ort(*zi);
                let f = &self.figuren[i];
                let (dx, dy) = (x - f.x, y - f.y);
                if dx != 0.0 || dy != 0.0 { self.drehe_auf(i, dx.atan2(dy).to_degrees()); }
            }
            Tu::GeheXY(a, b) => { let (x, y) = (z!(a), z!(b)); self.setze(i, x, y); }
            Tu::GeheZu(zi) => { let (x, y) = self.ort(*zi); self.setze(i, x, y); }
            Tu::GleiteXY(..) | Tu::GleiteZu(..) => {
                let (s, x1, y1) = match &op.tu {
                    Tu::GleiteXY(s, x, y) => (z!(s), z!(x), z!(y)),
                    Tu::GleiteZu(s, zi) => { let s = z!(s); let (x, y) = self.ort(*zi); (s, x, y) }
                    _ => unreachable!(),
                };
                if s <= 0.0 { self.setze(i, x1, y1); return false; }
                let f = &self.figuren[i];
                self.faeden[r].warten = Warten::Gleiten { x0: f.x, y0: f.y, x1, y1, ab: self.bild, dauer: Self::bilder(s) };
                self.neu_malen = true;
                return true;
            }
            Tu::SetzeX(a) => { let x = z!(a); self.setze(i, x, self.figuren[i].y); }
            Tu::SetzeY(a) => { let y = z!(a); self.setze(i, self.figuren[i].x, y); }
            Tu::AendereX(a) => { let x = self.figuren[i].x + z!(a); self.setze(i, x, self.figuren[i].y); }
            Tu::AendereY(a) => { let y = self.figuren[i].y + z!(a); self.setze(i, self.figuren[i].x, y); }
            Tu::Pralle => self.pralle(i),
            Tu::Drehtyp(d) => { self.figuren[i].dreh = *d; self.neu_malen = true; }
            Tu::Sage(denkt, t, s) => {
                let t = self.rechne(t, i, r).anzeige();
                self.blasen += 1;
                let nr = self.blasen;
                self.figuren[i].blase = if t.is_empty() { None } else { Some((*denkt, t)) };
                self.figuren[i].blase_nr = nr;
                self.neu_malen = true;
                if let Some(s) = s {
                    let d = z!(s);
                    self.faeden[r].warten = Warten::Blase(self.bild + Self::bilder(d), nr);
                    return true;
                }
            }
            Tu::Zeige(an) => { self.figuren[i].sichtbar = *an; self.neu_malen = true; }
            Tu::Kostuem(a) => {
                let w = self.rechne(a, i, r);
                let k = &self.p.figuren[self.figuren[i].von].kostueme;
                let t = w.text().trim().to_lowercase();
                let ziel = match (&w, k.iter().position(|k| k.name.trim().to_lowercase() == t)) {
                    (Wert::Text(_), Some(p)) => Some(p),
                    _ => lies_zahl(&t).map(|z| (z.round() - 1.0).rem_euclid(k.len().max(1) as f64) as usize),
                };
                if let Some(z) = ziel { self.figuren[i].kostuem = z; self.neu_malen = true; }
            }
            Tu::NaechstesKostuem => {
                self.figuren[i].kostuem = (self.figuren[i].kostuem + 1) % self.p.figuren[self.figuren[i].von].kostueme.len().max(1);
                self.neu_malen = true;
            }
            Tu::GroesseUm(a) => { let g = self.figuren[i].groesse + z!(a); self.figuren[i].groesse = g.clamp(1.0, 1000.0); self.neu_malen = true; }
            Tu::GroesseAuf(a) => { let g = z!(a); self.figuren[i].groesse = g.clamp(1.0, 1000.0); self.neu_malen = true; }
            Tu::Warte(a) => {
                let s = z!(a);
                self.faeden[r].warten = Warten::Bis(self.bild + Self::bilder(s));
                self.neu_malen = true;
                return true;
            }
            Tu::WarteBis(a) => if !self.rechne(a, i, r).wahr() { self.faeden[r].pc = pc; return true; }
            Tu::Frage(a) => {
                // Eine Frage zur Zeit: Solange eine offen ist, wartet die naechste.
                if self.frage.is_some() { self.faeden[r].pc = pc; return true; }
                let t = self.rechne(a, i, r).text();
                self.blasen += 1;
                self.frage = Some((self.blasen, t));
                self.faeden[r].warten = Warten::Frage(self.blasen);
                self.neu_malen = true;
                return true;
            }
            Tu::Schrift(..) | Tu::Bild(..) if self.matrix_belegt(r) => { self.faeden[r].pc = pc; return true; }
            Tu::Schrift(a, je, zahl) => {
                let w = self.rechne(a, i, r);
                let t = match w { Wert::Zahl(z) if *zahl || z.fract() != 0.0 => zahl_text((z * 100.0).round() / 100.0), w => w.text() };
                let je = z!(je).max(1.0) / 1000.0;
                let ab = self.bild;
                let n = t.chars().count();
                if n < 2 {
                    let s = spalten(&t);
                    for x in 0..25 { self.g.led[x] = if s.get(x % 5).is_some_and(|s| s >> (x / 5) & 1 == 1) { 255 } else { 0 }; }
                    self.faeden[r].warten = Warten::Matrix(ab + Self::bilder(je * 5.0));
                } else {
                    self.g.led = [0; 25];
                    self.faeden[r].warten = Warten::Laufschrift { spalten: spalten(&t), ab, je: je * BILDER };
                }
                return true;
            }
            Tu::Lauftext(a) => {
                let t = self.rechne(a, i, r).anzeige();
                self.g.led = [0; 25];
                self.faeden[r].warten = Warten::Laufschrift { spalten: spalten(&t), ab: self.bild, je: 0.12 * BILDER };
                return true;
            }
            Tu::Zeichen(a) => {
                let t = self.rechne(a, i, r).anzeige();
                self.faeden[r].warten = Warten::Zeichen { spalten: spalten(&t), ab: self.bild };
                return true;
            }
            Tu::BildText(a, d) => {
                let t = self.rechne(a, i, r).text();
                self.g.led = [0; 25];
                for (l, c) in self.g.led.iter_mut().zip(t.chars()) {
                    *l = match c { '#' => 255, '1'..='9' => ((c as u32 - 48) * 255 / 9) as u8, _ => 0 };
                }
                if *d > 0.0 { self.faeden[r].warten = Warten::Matrix(self.bild + Self::bilder(d / 1000.0)); return true; }
            }
            Tu::Bild(m, d) => {
                for x in 0..25 { self.g.led[x] = if m >> (24 - x) & 1 == 1 { 255 } else { 0 }; }
                let d = z!(d) / 1000.0;
                self.faeden[r].warten = Warten::Matrix(self.bild + Self::bilder(d));
                return true;
            }
            Tu::LedLeer => self.g.led = [0; 25],
            Tu::LedSetze(x, y, wie) => {
                let p = (z!(x), z!(y));
                let h = match wie { Schalte::Hell(h) => z!(h).clamp(0.0, 255.0) as u8, _ => 255 };
                if let Some(s) = Self::stelle(p) {
                    let l = &mut self.g.led[s];
                    *l = match wie { Schalte::Aus => 0, Schalte::Um if *l > 0 => 0, _ => h };
                }
            }
            Tu::LedHell(a) => self.g.hell = z!(a).clamp(0.0, 255.0) as u8,
            Tu::Balken(a, b) => {
                let (w, hoch) = (z!(a).abs(), z!(b));
                let v = if hoch > 0.0 { (w * 15.0 / hoch).floor() } else { 0.0 };
                // Von unten nach oben, in jeder Zeile von der Mitte nach aussen.
                for k in 0..15 {
                    let (y, x) = (4 - k / 3, k % 3);
                    let an = if k as f64 <= v { 255 } else { 0 };
                    self.g.led[y * 5 + 2 - x] = an;
                    self.g.led[y * 5 + 2 + x] = an;
                }
            }
            Tu::Leuchte(f, h) => {
                let c: Vec<[u8; 3]> = f.iter().map(|a| farbe(&self.rechne(a, i, r))).collect();
                for k in 0..3 { self.g.rgb[k] = c[k.min(c.len() - 1)]; }
                self.g.rgb_hell = z!(h).clamp(0.0, 100.0);
            }
            Tu::Ton(a) => { let h = z!(a); self.g.ton = (h > 0.0).then(|| (vec![(h, 1)], self.bild, true)); self.g.ton_nr += 1; }
            Tu::TonAus => self.g.ton = None,
            Tu::Melodie(t, bpm, wie) => {
                let d = Self::bilder(60.0 / z!(bpm).clamp(4.0, 1000.0));
                self.g.ton = (!t.is_empty()).then(|| (t.iter().map(|h| (*h, d)).collect(), self.bild, *wie == Spiele::Immer));
                self.g.ton_nr += 1;
                if *wie == Spiele::BisZumEnde { self.faeden[r].warten = Warten::Klang(self.bild + d * t.len() as u32); return true; }
            }
            Tu::Taktbeginn => { let b = self.bild as f64; self.faeden[r].zaehler.push(b); }
            Tu::Taktende(a) => {
                let ab = self.faeden[r].zaehler.pop().unwrap_or(0.0) as u32;
                let d = z!(a);
                // Ein Bild kostet der Ruecksprung.
                self.faeden[r].warten = Warten::Bis(ab + Self::bilder(d) - 1);
                return true;
            }
            Tu::Fuer(v, g, ende) => {
                let (z, g) = (self.werte[*v].zahl(), z!(g).floor());
                if z > g { self.faeden[r].pc = *ende; }
                self.runde_zaehlen(r, pc, op.zeile, z <= g, (g + 1.0).clamp(0.0, 1e9) as u32);
            }
            Tu::ZurueckBild(kopf) => { self.faeden[r].pc = *kopf; self.neu_malen = true; return true; }
            Tu::Robo(z) => { if let Some(f) = &mut self.f { f.tue(*z); } self.neu_malen = true; }
            Tu::Schreibe(a) => { let z = z!(a); if let Some(f) = self.f.as_mut().filter(|f| f.aus.is_none()) { f.schreibe(z); } }
            Tu::Zaehlt { v, bis, um, davor, ende } => {
                let (z, bis, um) = (self.werte[*v].zahl(), z!(bis), z!(um));
                let f = &mut self.faeden[r];
                if f.schleifen.last().is_none_or(|s| s.0 != pc) { f.zaehler.push(if *davor { um } else if z <= bis { um.abs() } else { -um.abs() }); }
                let um = *f.zaehler.last().unwrap();
                // Ohne Schrittweite kaeme sie nie an.
                let weiter = if *davor { z < bis } else { um != 0.0 && if um > 0.0 { z <= bis } else { z >= bis } };
                if !weiter { f.zaehler.pop(); f.pc = *ende; }
                let rest = (bis - z) / um;
                let rest = if *davor { (rest - 1e-9).ceil() } else { (rest + 1e-9).floor() + 1.0 };
                self.runde_zaehlen(r, pc, op.zeile, weiter, if weiter && rest.is_finite() { rest.clamp(0.0, 1e9) as u32 } else { 0 });
            }
            Tu::Weiter(v) => {
                let um = self.faeden[r].zaehler.last().copied().unwrap_or(1.0);
                self.werte[*v] = Wert::Zahl(sauber(self.werte[*v].zahl() + um));
            }
            Tu::UhrNull => self.uhr_ab = self.bild,
            Tu::StiftLoeschen => { self.spur.clear(); self.epoche += 1; self.neu_malen = true; }
            Tu::Abdruck => {
                let (dreh, spiegel) = self.lage(i);
                let f = &self.figuren[i];
                self.spur.push(Spur::Abdruck { figur: f.von, kostuem: f.kostuem, x: f.x, y: f.y, dreh, spiegel, groesse: f.groesse, effekt: f.effekt });
                self.neu_malen = true;
            }
            Tu::Stift(an) => {
                if *an && !self.figuren[i].stift { let f = &self.figuren[i]; self.male(i, f.x, f.y); }
                self.figuren[i].stift = *an;
            }
            Tu::StiftFarbe(a) => { let w = self.rechne(a, i, r); self.figuren[i].hsv = rgb_hsv(farbe(&w)); self.figuren[i].durchsicht = 0.0; }
            Tu::StiftTeil(t, a, um) => {
                let v = z!(a);
                let f = &mut self.figuren[i];
                let k = match t { StiftTeil::Farbe => &mut f.hsv[0], StiftTeil::Saettigung => &mut f.hsv[1],
                    StiftTeil::Helligkeit => &mut f.hsv[2], StiftTeil::Durchsicht => &mut f.durchsicht };
                let v = if *um { *k + v } else { v };
                *k = if *t == StiftTeil::Farbe { v.rem_euclid(100.0) } else { v.clamp(0.0, 100.0) };
            }
            Tu::StiftDicke(a, um) => {
                let v = z!(a);
                let f = &mut self.figuren[i];
                f.dicke = (if *um { f.dicke + v } else { v }).clamp(1.0, 1200.0);
            }
            Tu::Var(v, a, um) => {
                let w = self.rechne(a, i, r);
                let w = if *um { Wert::Zahl(self.lies_var(*v, i).zahl() + w.zahl()) } else { w };
                if self.p.eigen[*v] { self.figuren[i].eigen[*v] = w; } else { self.werte[*v] = w; }
            }
            Tu::Klone(wer) => self.klone(wer.unwrap_or(i)),
            Tu::KlonWeg => self.loesche_klon(i),
            Tu::Effekt(t, a, um) => {
                let v = z!(a);
                let k = &mut self.figuren[i].effekt[*t as usize];
                let v = if *um { *k + v } else { v };
                *k = match t { Effekt::Farbe => v, Effekt::Helligkeit => v.clamp(-100.0, 100.0), Effekt::Durchsicht => v.clamp(0.0, 100.0) };
                self.neu_malen |= self.figuren[i].sichtbar;
            }
            Tu::EffekteAus => { self.figuren[i].effekt = [0.0; 3]; self.neu_malen = true; }
            Tu::Ebenen(a) => { let n = z!(a); self.ebenen(i, n); }
            Tu::Hintergrund(a, warten) => { let w = a.as_ref().map(|a| self.rechne(a, i, r)); return self.wechsle(w, *warten, r); }
            Tu::Dazu(l, a) => {
                let w = self.rechne(a, i, r);
                let n = self.listen[*l].len();
                if n < LAENGE { self.listen[*l].push(w); self.merke_liste(*l, n); }
            }
            Tu::Streiche(l, a) => {
                let n = self.rechne(a, i, r);
                if matches!(n.text().trim().to_lowercase().as_str(), "alles" | "all") { self.listen[*l].clear(); self.merke_liste(*l, 0); }
                else if let Some(p) = self.stelle_in(*l, &n, 0) { self.listen[*l].remove(p); self.merke_liste(*l, p); }
            }
            Tu::Leere(l) => { self.listen[*l].clear(); self.merke_liste(*l, 0); }
            Tu::Fuege(l, n, a) => {
                let w = self.rechne(a, i, r);
                let n = self.rechne(n, i, r);
                if let Some(p) = self.stelle_in(*l, &n, 1).filter(|_| self.listen[*l].len() < LAENGE) { self.listen[*l].insert(p, w); self.merke_liste(*l, p); }
            }
            Tu::Ersetze(l, n, a) => {
                let n = self.rechne(n, i, r);
                let w = self.rechne(a, i, r);
                if let Some(p) = self.stelle_in(*l, &n, 0) { self.listen[*l][p] = w; self.merke_liste(*l, p); }
            }
            Tu::Kehre(l) => { self.listen[*l].reverse(); self.merke_liste(*l, 0); }
            Tu::ListeZeigen(l, an) => { self.liste_da[*l] = *an; self.neu_malen = true; }
            Tu::Raus(zaehler, ende) => {
                let f = &mut self.faeden[r];
                f.schleifen.pop();
                if *zaehler { f.zaehler.pop(); }
                f.pc = *ende;
            }
            Tu::VarZeigen(v, an) => self.sichtbar[*v] = *an,
            Tu::Sende(m, warten) => {
                // Sendet ein Skript sich selbst an, beginnt es hier von vorn.
                let ich = self.faeden[r].nr;
                let nrn = self.wecke(|s| s.kopf == Kopf::Nachricht(*m), true, None);
                if self.faeden[r].nr != ich { return true; }
                if *warten && !nrn.is_empty() { self.faeden[r].warten = Warten::Skripte(nrn); return true; }
            }
            Tu::StoppAlles => self.feierabend(),
            Tu::StoppDieses => match self.faeden[r].rahmen.pop() {
                Some(x) => { self.faeden[r].pc = x.zurueck; self.kuerze(r); }
                None => self.faeden[r].fertig = true,
            },
            Tu::StoppAndere => for (k, f) in self.faeden.iter_mut().enumerate() {
                if k != r && f.figur == i { f.fertig = true; }
            },
            Tu::Rufe(p, args) => {
                let werte = args.iter().map(|a| self.rechne(a, i, r)).collect();
                let f = &mut self.faeden[r];
                if f.rahmen.len() >= TIEFE { f.fertig = true; self.meldung = Some("tiefe"); return true; }
                // Ruft sich ein Block selbst auf, gibt er wie eine Schleife ab.
                let wieder = f.rahmen.iter().any(|x| x.proz == *p);
                f.rahmen.push(Rahmen { zurueck: pc + 1, werte, proz: *p });
                f.zaehler.push(f64::NAN); // Trennt die Zaehler des Blocks ab.
                f.schleifen.push((FUGE, 0, 0, 0));
                f.pc = self.p.prozeduren[*p];
                return wieder;
            }
            Tu::Wiederhole(a) => { let n = (z!(a) + 0.5).floor(); self.faeden[r].zaehler.push(n.max(0.0)); }
            Tu::Zaehle(ende) => {
                let f = &mut self.faeden[r];
                let k = f.zaehler.last_mut().unwrap();
                let rest = *k;
                if rest < 1.0 { f.zaehler.pop(); f.pc = *ende; } else { *k -= 1.0; }
                self.runde_zaehlen(r, pc, op.zeile, rest >= 1.0, rest.min(1e9) as u32);
            }
            Tu::Bis(a, ende) => {
                let fertig = self.rechne(a, i, r).wahr();
                if fertig { self.faeden[r].pc = *ende; }
                self.runde_zaehlen(r, pc, op.zeile, !fertig, 0);
            }
            Tu::Immer => self.runde_zaehlen(r, pc, op.zeile, true, 0),
            Tu::Falls(a, sonst) => if !self.rechne(a, i, r).wahr() { self.faeden[r].pc = *sonst; }
            Tu::Zurueck(kopf) => { self.faeden[r].pc = *kopf; return true; }
            Tu::Sprung(zi) => self.faeden[r].pc = *zi,
            Tu::Ende => match self.faeden[r].rahmen.pop() {
                Some(x) => { self.faeden[r].pc = x.zurueck; self.kuerze(r); }
                None => self.faeden[r].fertig = true,
            },
        }
        false
    }
    /// Die Zaehler eines verlassenen Blocks wegwerfen.
    fn kuerze(&mut self, r: usize) {
        while let Some(k) = self.faeden[r].zaehler.pop() { if k.is_nan() { break; } }
        while let Some(s) = self.faeden[r].schleifen.pop() { if s.0 == FUGE { break; } }
    }
    /// Im Kopf einer Schleife: der naechste Durchlauf beginnt, oder sie ist aus.
    fn runde_zaehlen(&mut self, r: usize, kopf: usize, zeile: u32, weiter: bool, alle: u32) {
        let l = &mut self.faeden[r].schleifen;
        let drin = l.last().is_some_and(|s| s.0 == kopf);
        match (drin, weiter) {
            (true, true) => if let Some(s) = l.last_mut() { s.2 = s.2.saturating_add(1); },
            (true, false) => { l.pop(); }
            (false, true) => l.push((kopf, zeile, 1, alle)),
            (false, false) => {}
        }
    }
    /// Gleitet die gezeigte Figur gerade?
    pub fn gleitet(&self) -> bool {
        self.faeden.iter().any(|f| self.figuren[f.figur].von == 0 && !f.fertig && matches!(f.warten, Warten::Gleiten { .. } | Warten::Laufschrift { .. } | Warten::Zeichen { .. } | Warten::Klang(_)))
    }

    // ── Zustand fuer die Buehne ──────────────────────────────────────────────

    pub fn zustand(&self, epoche: u32, ab: usize, ganz: bool) -> String {
        let mut o = String::with_capacity(512);
        o.push_str(&format!("{{\"n\":{},\"bild\":{},\"lebt\":{},\"schritt\":{},\"zeilen\":", self.n, self.bild, self.lebt(),
            // Ist jedes Skript am Ende, lief kein Block zuletzt: Dann horcht das Programm nur noch.
            if self.faeden.iter().all(|f| self.figuren[f.figur].von != 0 || f.fertig) { 0 } else { self.schritt }));
        let mut z: Vec<u32> = vec![];
        for f in self.faeden.iter().filter(|f| self.figuren[f.figur].von == 0 && !f.fertig && f.zeile > 0) { if !z.contains(&f.zeile) { z.push(f.zeile); } }
        schreib_liste(&mut o, &z, |o, z| o.push_str(&z.to_string()));
        let mut l: Vec<_> = self.faeden.iter().filter(|f| f.figur == 0 && !f.fertig)
            .flat_map(|f| f.schleifen.iter().filter(|s| s.0 != FUGE)).collect();
        // Klone laufen in denselben Schleifen: Je Schleife zaehlt der erste.
        for s in self.faeden.iter().filter(|f| f.figur != 0 && self.figuren[f.figur].von == 0 && !f.fertig).flat_map(|f| f.schleifen.iter().filter(|s| s.0 != FUGE)) {
            if !l.iter().any(|x| x.1 == s.1) { l.push(s); }
        }
        o.push_str(&format!(",\"bloecke\":{},\"schleifen\":", self.bloecke));
        // Bei tiefer Selbstaufrufung genuegen die innersten.
        schreib_liste(&mut o, &l[l.len().saturating_sub(50)..], |o, s| o.push_str(&format!("[{},{},{}]", s.1, s.2, s.3)));
        o.push_str(",\"figuren\":");
        let mut ebene = vec![0; self.figuren.len()];
        for (e, i) in self.reihe.iter().enumerate() { ebene[*i] = e; }
        let nr: Vec<usize> = (0..self.figuren.len()).filter(|i| !self.figuren[*i].weg).collect();
        schreib_liste(&mut o, &nr, |o, &i| {
            let f = &self.figuren[i];
            let (dreh, spiegel) = self.lage(i);
            o.push_str("{\"x\":"); schreib_zahl(o, f.x);
            o.push_str(",\"y\":"); schreib_zahl(o, f.y);
            o.push_str(",\"richtung\":"); schreib_zahl(o, f.richtung);
            o.push_str(",\"dreh\":"); schreib_zahl(o, dreh);
            o.push_str(",\"groesse\":"); schreib_zahl(o, f.groesse);
            o.push_str(&format!(",\"spiegel\":{},\"sichtbar\":{},\"kostuem\":{},\"stift\":{}", spiegel, f.sichtbar, f.kostuem, f.stift));
            o.push_str(&format!(",\"von\":{},\"klon\":{},\"ebene\":{},\"effekt\":", f.von, f.klon, ebene[i]));
            effekt(o, &f.effekt);
            if let Some((d, t)) = &f.blase {
                o.push_str(&format!(",\"denkt\":{d},\"blase\":"));
                schreib_text(o, t);
            }
            o.push('}');
        });
        if self.p.geraet {
            let g = &self.g;
            o.push_str(",\"geraet\":{\"led\":");
            schreib_liste(&mut o, &g.led, |o, l| o.push_str(&l.to_string()));
            o.push_str(&format!(",\"hell\":{},\"rgb\":", g.hell));
            schreib_liste(&mut o, &g.rgb, |o, f| o.push_str(&format!("\"#{:02x}{:02x}{:02x}\"", f[0], f[1], f[2])));
            o.push_str(",\"rgbhell\":"); schreib_zahl(&mut o, g.rgb_hell);
            o.push_str(",\"ton\":"); schreib_zahl(&mut o, self.hertz());
            o.push_str(&format!(",\"klangnr\":{}", g.ton_nr));
            // Der ganze Klang: Die Buehne spielt ihn nach ihrer eigenen Uhr, denn
            // Block fuer Block steht die Programmzeit zwischendurch still.
            if let Some((t, ab, immer)) = &g.ton {
                o.push_str(&format!(",\"klang\":{{\"seit\":{},\"immer\":{immer},\"noten\":", self.bild.saturating_sub(*ab)));
                schreib_liste(&mut o, t, |o, (h, d)| { o.push('['); schreib_zahl(o, *h); o.push_str(&format!(",{d}]")); });
                o.push('}');
            }
            if let Some((l, _)) = &g.lage { o.push_str(&format!(",\"bewegt\":{},\"wie\":\"{l}\"", g.bewegt)); }
            o.push_str(",\"fuehler\":"); schreib_liste(&mut o, &g.fuehler, |o, z| schreib_zahl(o, *z));
            o.push_str(",\"unten\":"); schreib_liste(&mut o, &self.unten, |o, u| schreib_text(o, &u.0));
            o.push('}');
        }
        if let Some(f) = &self.f {
            let (x, y, c) = f.lage();
            o.push_str(",\"welt\":{\"lage\":"); schreib_liste(&mut o, &[x, y, c], |o, z| schreib_zahl(o, *z));
            let r = f.robo();
            o.push_str(",\"robo\":"); schreib_liste(&mut o, &[r.0, r.1, f.blick as f64], |o, z| schreib_zahl(o, *z));
            o.push_str(&format!(",\"tasche\":{},\"da\":{},\"kisten\":", f.tasche, self.p.tasche));
            schreib_liste(&mut o, &f.kisten, |o, k| o.push_str(&format!("[{},{}]", k.0, k.1)));
            if let Some((a, n)) = self.ergebnis() { o.push_str(&format!(",\"ergebnis\":\"{a}\",\"rest\":{n},\"gescheitert\":{}", f.aus.is_some())); }
            if ganz { o.push_str(",\"svg\":"); schreib_text(&mut o, &f.svg()); } else {
                o.push_str(",\"boden\":"); schreib_text(&mut o, &f.boden());
                o.push_str(",\"kiste\":"); schreib_text(&mut o, KISTE);
                o.push_str(",\"figur\":"); schreib_text(&mut o, ROBO);
            }
            o.push('}');
        }
        o.push_str(",\"variablen\":");
        // Was mit einem Nullzeichen beginnt, braucht nur die Maschine.
        let nr: Vec<usize> = (0..self.werte.len()).filter(|i| !self.p.variablen[*i].0.starts_with('\0')).collect();
        schreib_liste(&mut o, &nr, |o, &i| {
            o.push_str("{\"name\":"); schreib_text(o, &self.p.variablen[i].0);
            o.push_str(",\"wert\":"); schreib_text(o, &self.lies_var(i, 0).text());
            o.push_str(",\"anzeige\":"); schreib_text(o, &self.lies_var(i, 0).anzeige());
            o.push_str(&format!(",\"da\":{}}}", self.sichtbar[i]));
        });
        if !self.listen.is_empty() {
            o.push_str(",\"listen\":");
            let nr: Vec<usize> = (0..self.listen.len()).collect();
            schreib_liste(&mut o, &nr, |o, &i| {
                let l = &self.listen[i];
                // Das Stueck um die letzte Aenderung; fuer das Ergebnis alles.
                let ab = self.liste_bei[i].saturating_sub(ZEILEN - 2).min(l.len().saturating_sub(ZEILEN));
                o.push_str("{\"name\":"); schreib_text(o, &self.p.listen[i].0);
                o.push_str(&format!(",\"da\":{},\"laenge\":{},\"ab\":{ab},\"zeilen\":", self.liste_da[i], l.len()));
                schreib_liste(o, &l[ab..(ab + ZEILEN).min(l.len())], |o, w| schreib_text(o, &w.anzeige()));
                if ganz { o.push_str(",\"werte\":"); schreib_liste(o, l, |o, w| schreib_text(o, &w.text())); }
                o.push('}');
            });
        }
        o.push_str(&format!(",\"hintergrund\":{}", self.hintergrund));
        if let Some((_, f)) = &self.frage { o.push_str(",\"frage\":"); schreib_text(&mut o, f); }
        if let Some(m) = self.meldung { o.push_str(&format!(",\"meldung\":\"{m}\"")); }
        let ab = if epoche == self.epoche { ab.min(self.spur.len()) } else { 0 };
        o.push_str(&format!(",\"epoche\":{},\"ab\":{},\"spur\":", self.epoche, ab));
        if ganz { self.zuege(&mut o) } else {
            schreib_liste(&mut o, &self.spur[ab..], |o, s| match s {
                Spur::Linie { x1, y1, x2, y2, farbe, deckt, dicke } => {
                    kopf(o, farbe, *deckt, *dicke);
                    schreib_liste(o, &[*x1, *y1, *x2, *y2], |o, z| schreib_zahl(o, *z));
                    o.push(']');
                }
                a => abdruck(o, a),
            });
        }
        o.push('}');
        o
    }

    /// Die Spur fuers Papier: zusammenhaengende Strecken als ein Zug.
    fn zuege(&self, o: &mut String) {
        o.push('[');
        let mut i = 0;
        while i < self.spur.len() {
            if i > 0 { o.push(','); }
            let Spur::Linie { x1, y1, farbe, deckt, dicke, .. } = &self.spur[i] else { abdruck(o, &self.spur[i]); i += 1; continue };
            let mut p = vec![*x1, *y1];
            while let Some(Spur::Linie { x1: a, y1: b, x2, y2, farbe: f, deckt: d, dicke: w }) = self.spur.get(i) {
                let l = p.len();
                if f != farbe || d != deckt || w != dicke || p[l - 2] != *a || p[l - 1] != *b { break; }
                if (*x2, *y2) != (*a, *b) { p.extend([*x2, *y2]); }
                i += 1;
            }
            kopf(o, farbe, *deckt, *dicke);
            schreib_liste(o, &p, |o, z| schreib_zahl(o, *z));
            o.push(']');
        }
        o.push(']');
    }
}

fn kopf(o: &mut String, f: &[u8; 3], deckt: f64, dicke: f64) {
    o.push_str(&format!("[0,\"#{:02x}{:02x}{:02x}\",", f[0], f[1], f[2]));
    schreib_zahl(o, deckt);
    o.push(',');
    schreib_zahl(o, dicke);
    o.push(',');
}
fn abdruck(o: &mut String, s: &Spur) {
    if let Spur::Abdruck { figur, kostuem, x, y, dreh, spiegel, groesse, effekt: e } = s {
        o.push_str(&format!("[1,{figur},{kostuem},"));
        for z in [x, y, dreh, groesse] { schreib_zahl(o, *z); o.push(','); }
        o.push_str(&format!("{spiegel},"));
        effekt(o, e);
        o.push(']');
    }
}
/// `null` oder Deckkraft und Farbmatrix.
fn effekt(o: &mut String, e: &[f64; 3]) {
    let m = farbmatrix(e);
    if m.is_none() && e[2] == 0.0 { return o.push_str("null"); }
    o.push('['); schreib_zahl(o, 1.0 - e[2] / 100.0); o.push(',');
    match m { Some(m) => schreib_liste(o, &m, |o, z| schreib_zahl(o, *z)), None => o.push_str("null") }
    o.push(']');
}
