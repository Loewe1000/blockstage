//! Vom Baum, den Blocksts Parser liefert, zu einem Programm fuer die
//! Maschine. Was die Maschine nicht kann, landet in `fehler` und nicht im
//! Nichts: Das ist die halbe Aufgabe dieser Datei.

use crate::json::J;
use crate::punkte::Maske;

#[path = "makecode.rs"]
mod makecode;
pub use makecode::FUEHLER;
#[path = "jwinf.rs"]
mod jwinf;
#[path = "nepo.rs"]
mod nepo;
use crate::feld::{Feld, Sinn, Zug};

#[derive(Clone, Debug)]
pub enum Wert {
    Zahl(f64),
    Text(String),
    Wahr(bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rechne { Plus, Minus, Mal, Durch, Mod, Zufall, Verbinde, Zeichen, Hoch, Rest, Min, Max }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Vergleich { Kleiner, Gleich, Groesser, Enthaelt }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fkt { Betrag, Ab, Auf, Wurzel, Sin, Cos, Tan, Asin, Acos, Atan, Ln, Log, ExpE, Exp10, Runde }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kalender { Jahr, Monat, Tag, Wochentag, Stunde, Minute, Sekunde, Seit2000 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Eigen { X, Y, Richtung, Groesse, KostuemNr, KostuemName }

#[derive(Clone, Debug)]
pub enum Aus {
    Fest(Wert),
    Var(usize),
    Param(usize),
    Bin(Rechne, Box<Aus>, Box<Aus>),
    Vgl(Vergleich, Box<Aus>, Box<Aus>),
    Und(Box<Aus>, Box<Aus>),
    Oder(Box<Aus>, Box<Aus>),
    Nicht(Box<Aus>),
    Fkt(Fkt, Box<Aus>),
    Laenge(Box<Aus>),
    Eigen(Eigen),
    Fremd(Eigen, usize),
    Stoppuhr,
    Antwort,
    MausX,
    MausY,
    MausUnten,
    Taste(Box<Aus>),
    BeruehrtRand,
    BeruehrtMaus,
    BeruehrtFigur(usize),
    BeruehrtFarbe(Box<Aus>),
    /// Beruehrt diese Farbe an mir jene?
    FarbeBeruehrt(Box<Aus>, Box<Aus>),
    /// Variable einer anderen Figur.
    FremdVar(usize, usize),
    Kalender(Kalender),
    AbstandMaus,
    AbstandFigur(usize),
    // Calliope
    Fuehler(usize),
    Gedrueckt(String),
    Led(Box<Aus>, Box<Aus>),
    Rgb(Box<Aus>, Box<Aus>, Box<Aus>),
    // Gitterwelt
    Welt(Sinn),
    /// Haelt jemand das Geraet gerade so?
    Lage(String),
    // Listen. Gezaehlt wird ab 1; statt der Zahl geht auch ein Wort wie "letztes".
    Element(usize, Box<Aus>),
    /// Dasselbe, und das Element ist danach weg.
    Nimm(usize, Box<Aus>),
    Position(usize, Box<Aus>),
    /// Dasselbe von hinten gesucht.
    Letzte(usize, Box<Aus>),
    Lang(usize),
    Hat(usize, Box<Aus>),
    Ganz(usize),
    HintergrundNr,
    HintergrundName,
}

#[derive(Clone, Debug)]
pub enum Schalte { An, Aus, Um, Hell(Aus) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spiele { BisZumEnde, Nebenher, Immer }

#[derive(Clone, Copy, Debug)]
pub enum Ziel { Maus, Zufall, Figur(usize) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effekt { Farbe, Helligkeit, Durchsicht }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StiftTeil { Farbe, Saettigung, Helligkeit, Durchsicht }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dreh { Rundum, LinksRechts, Fest }

#[derive(Clone, Debug)]
pub enum Tu {
    Gehe(Aus),
    Drehe(Aus, f64),
    Richtung(Aus),
    Zu(Ziel),
    GeheXY(Aus, Aus),
    GeheZu(Ziel),
    GleiteXY(Aus, Aus, Aus),
    GleiteZu(Aus, Ziel),
    SetzeX(Aus),
    SetzeY(Aus),
    AendereX(Aus),
    AendereY(Aus),
    Pralle,
    Drehtyp(Dreh),
    /// denken?, Text, Sekunden
    Sage(bool, Aus, Option<Aus>),
    Zeige(bool),
    Kostuem(Aus),
    NaechstesKostuem,
    GroesseUm(Aus),
    GroesseAuf(Aus),
    Warte(Aus),
    WarteBis(Aus),
    Frage(Aus),
    UhrNull,
    StiftLoeschen,
    Abdruck,
    Stift(bool),
    StiftFarbe(Aus),
    StiftTeil(StiftTeil, Aus, bool),
    StiftDicke(Aus, bool),
    Var(usize, Aus, bool),
    VarZeigen(usize, bool),
    Sende(usize, bool),
    StoppAlles,
    StoppDieses,
    StoppAndere,
    /// Klon von einer Figur, oder von dem, der es sagt.
    Klone(Option<usize>),
    KlonWeg,
    Effekt(Effekt, Aus, bool),
    EffekteAus,
    /// Um so viele Ebenen nach vorn.
    Ebenen(Aus),
    /// `None`: das naechste. Dazu: auf die Skripte warten?
    Hintergrund(Option<Aus>, bool),
    Dazu(usize, Aus),
    Streiche(usize, Aus),
    Leere(usize),
    Fuege(usize, Aus, Aus),
    Ersetze(usize, Aus, Aus),
    Kehre(usize),
    /// Element, wie oft.
    Fuelle(usize, Aus, Aus),
    /// Wohin, woher.
    Kopiere(usize, usize),
    ListeZeigen(usize, bool),
    /// Aus der innersten Schleife hinaus. Hat sie einen Zaehler?
    Raus(bool, usize),
    Rufe(usize, Vec<Aus>),
    /// Eine Funktion von Open Roberta: Ihre Parameter sind Variablen und
    /// Listen (Parameter, womit), das Ergebnis landet in einer Variablen.
    Funktion { proz: usize, werte: Vec<(usize, Aus)>, listen: Vec<(usize, usize)>, platz: Option<usize> },
    /// Beendet die Funktion mit diesem Ergebnis.
    Gib(Aus),
    // Calliope
    /// Wert, Millisekunden je Spalte, Zahl?
    Schrift(Aus, Aus, bool),
    /// 25 Bit, Millisekunden
    Bild(u32, Aus),
    LedLeer,
    LedSetze(Aus, Aus, Schalte),
    LedHell(Aus),
    Balken(Aus, Aus),
    /// Eine Farbe fuer alle oder drei, Helligkeit in Prozent
    Leuchte(Vec<Aus>, Aus),
    Ton(Aus),
    TonAus,
    Melodie(Vec<f64>, Aus, Spiele),
    Taktbeginn,
    Taktende(Aus),
    /// Text immer als Laufschrift, Zeichen immer im Stand.
    Lauftext(Aus),
    Zeichen(Aus),
    /// 25 Zeichen aus `#`, `.` und Ziffern, und wie lange, in Millisekunden.
    BildText(Aus, f64),
    // Gitterwelt
    Robo(Zug),
    Schreibe(Aus),
    // Steuerung
    /// Zaehlt eine Variable bis zu einer Grenze. `Weiter` zaehlt sie hoch.
    /// `davor`: hoert vor der Grenze auf statt mit ihr.
    Zaehlt { v: usize, bis: Aus, um: Aus, davor: bool, ende: usize },
    Weiter(usize),
    Fuer(usize, Aus, usize),
    /// Wie `Zurueck`, aber das Bild ist in jedem Fall fertig.
    ZurueckBild(usize),
    Wiederhole(Aus),
    /// Kopf der Schleife: Zaehler pruefen, sonst hinter das Ende springen.
    Zaehle(usize),
    Bis(Aus, usize),
    Immer,
    Falls(Aus, usize),
    /// Ende eines Durchlaufs: Hier ist das Bild fertig.
    Zurueck(usize),
    Sprung(usize),
    Ende,
}

#[derive(Clone, Debug)]
pub struct Op {
    /// Nummer des Blocks, wie Blockst ihn zaehlt; 0 heisst: kein eigener Block.
    pub zeile: u32,
    pub tu: Tu,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kopf {
    Flagge,
    Taste(String),
    Klick,
    Nachricht(usize),
    /// Laeuft, sobald das Programm vom Start fertig ist.
    Dauer,
    Druck(String),
    Geste(String),
    /// Ein Klon entsteht.
    Klon,
    Hintergrund(usize),
    /// Klick auf eine Stelle ohne Figur.
    Grund,
    /// Die Stoppuhr steigt ueber so viele Sekunden.
    Uhr(f64),
}

pub struct Skript { pub figur: usize, pub kopf: Kopf, pub start: usize }

pub struct Kostuem {
    pub name: String,
    pub b: f64,
    pub h: f64,
    pub rund: bool,
    /// Bildmitte vom Drehpunkt aus.
    pub mx: f64,
    pub my: f64,
    pub maske: Option<Maske>,
    /// Am Rand zaehlt das Bemalte und nicht das ganze Bild.
    pub genau: bool,
}

/// Ab dieser Nummer gehoeren Bloecke zu Skripten, die laufen, aber nicht dastehen.
pub const VERDECKT: u32 = 1 << 20;

pub struct FigurDef {
    pub x: f64,
    pub y: f64,
    pub richtung: f64,
    pub groesse: f64,
    pub sichtbar: bool,
    pub dreh: Dreh,
    pub kostuem: usize,
    /// Groesser ist weiter vorn.
    pub ebene: f64,
    /// Womit ihre eigenen Variablen beginnen, wenn anders als die der uebrigen.
    pub werte: Vec<(usize, Wert)>,
    pub kostueme: Vec<Kostuem>,
}

pub struct Fehler { pub figur: usize, pub zeile: u32, pub art: &'static str, pub text: String }

#[derive(Default)]
pub struct Programm {
    pub ops: Vec<Op>,
    pub skripte: Vec<Skript>,
    pub prozeduren: Vec<usize>,
    /// Je Prozedur die Variablen und Listen, die nur ihr gehoeren.
    pub lokal: Vec<(Vec<usize>, Vec<usize>)>,
    pub figuren: Vec<FigurDef>,
    pub variablen: Vec<(String, Wert, bool)>,
    /// Variablen, die jede Figur und jeder Klon fuer sich hat.
    pub eigen: Vec<bool>,
    pub listen: Vec<(String, Vec<Wert>, bool)>,
    pub hintergruende: Vec<String>,
    pub gruende: Vec<Option<Maske>>,
    pub hintergrund: usize,
    /// Fragt nach Farben, nach Beruehrungen mit Figuren.
    pub farbe: bool,
    pub beruehrt: bool,
    /// Wessen eigenen Wert die Anzeige einer Variablen meint.
    pub anzeige_von: Vec<usize>,
    pub nachrichten: Vec<String>,
    pub fehler: Vec<Fehler>,
    pub tasten: Vec<String>,
    pub maus: bool,
    pub fragt: bool,
    pub lose: u32,
    /// Ein Calliope statt einer Buehne, mit dem, was das Programm davon braucht.
    pub geraet: bool,
    pub knoepfe: Vec<String>,
    pub gesten: Vec<String>,
    pub fuehler: Vec<String>,
    pub fuehlerwerte: [f64; 7],
    /// Knoepfe werden abgefragt und nicht nur gemeldet: Dann zaehlt, wie lange
    /// sie unten sind.
    pub abfrage: bool,
    pub nepo: bool,
    pub microbit: bool,
    /// Bloecke vom Jugendwettbewerb: mit Feld ein Roboter, sonst die Schildkroete.
    pub jwinf: bool,
    pub feld: Option<Feld>,
    pub tasche: bool,
    /// Buehneneinheiten je Schritt der Schildkroete.
    pub schritt: f64,
}

fn klein(s: &str) -> String { s.trim().to_lowercase() }

/// Tastennamen beider Sprachen auf einen gemeinsamen Namen.
pub fn taste(s: &str) -> Option<String> {
    let k = klein(s);
    Some(match k.as_str() {
        "leertaste" | "space" => "space",
        "" if s == " " => "space",
        "pfeil nach oben" | "pfeil hoch" | "up arrow" => "up",
        "pfeil nach unten" | "pfeil runter" | "down arrow" => "down",
        "pfeil nach rechts" | "pfeil rechts" | "right arrow" => "right",
        "pfeil nach links" | "pfeil links" | "left arrow" => "left",
        "eingabe" | "eingabetaste" | "enter" => "enter",
        "beliebige" | "irgendeine" | "beliebig" | "any" => "any",
        x if x.chars().count() == 1 => x,
        _ => return None,
    }.to_string())
}

struct Proz { sig: String, params: Vec<String>, nr: usize }

struct Bauer<'a> {
    p: Programm,
    figur: usize,
    namen: Vec<String>,
    /// Die Buehne, wenn sie eigene Skripte hat.
    buehne: Option<usize>,
    procs: Vec<Proz>,
    params: Vec<String>,
    /// Die Funktion, in der gerade gelesen wird: Name, Nummer, gibt sie etwas zurueck?
    funktion: Option<(String, usize, bool)>,
    funktionen: Vec<nepo::Funktion>,
    gesetzt: Vec<bool>,
    gelesen: Vec<(usize, usize, u32)>,
    zeile: u32,
    quelle: &'a J,
    /// Bezeichnungen einer Aufgabe und welcher Block damit gemeint ist.
    befehle: Vec<(String, String)>,
    /// Bis hierher gezaehlte Bloecke, wo der Baum keine Nummern hat.
    gezaehlt: u32,
    /// Variablen, die von selbst nicht angezeigt werden.
    stumm: Vec<usize>,
    stumme_listen: Vec<usize>,
    /// Offene Schleifen: Zaehler?, Abbrueche, Fortsetzungen.
    offen: Vec<(bool, Vec<usize>, Vec<usize>)>,
}

/// Wo im Block einer Liste ihr Name steht.
fn listenplatz(id: &str) -> Option<usize> {
    Some(match id {
        "DATA_INSERTATLIST" => 2,
        "DATA_ADDTOLIST" | "DATA_DELETEOFLIST" | "DATA_REPLACEITEMOFLIST" | "DATA_ITEMOFLIST" | "DATA_ITEMNUMOFLIST" => 1,
        "DATA_DELETEALLOFLIST" | "DATA_LENGTHOFLIST" | "DATA_LISTCONTAINSITEM" | "DATA_SHOWLIST" | "DATA_HIDELIST"
            | "lists_index_get" | "lists_index_set" | "lists_length" => 0,
        "pxt_controls_for_of" => 1,
        i if i.starts_with("array_") => 0,
        _ => return None,
    })
}


/// Einen Block so aufschreiben, wie er im Quelltext stehen koennte.
pub fn als_text(b: &J) -> String {
    let mut w: Vec<String> = vec![];
    for t in b.get("parts").liste() {
        match t.get("kind").str() {
            "label" => w.push(t.get("value").str().into()),
            "icon" => w.push(match t.get("name").str() {
                "greenFlag" => "⚑", "turnRight" => "↻", "turnLeft" => "↺", x => x }.into()),
            "input" => {
                let n = t.get("nested");
                let v = t.get("value").str();
                w.push(if !n.ist_null() {
                    let i = als_text(n);
                    if n.get("shape").str() == "boolean" { format!("<{i}>") } else { format!("({i})") }
                } else {
                    match t.get("shape").str() {
                        "dropdown" => format!("[{v} v]"),
                        "string" | "color" => format!("[{v}]"),
                        "boolean" => format!("<{v}>"),
                        _ => format!("({v})"),
                    }
                });
            }
            _ => {}
        }
    }
    w.join(" ")
}

/// Was nur zu hoeren waere, darf ein Projekt weglassen, ohne dass sich sonst etwas aendert.
fn fehlt(id: &str) -> &'static str { if id.starts_with("SOUND_") || id == "SENSING_SETDRAGMODE" { "klang" } else { "fehlt" } }
fn eingaben(b: &J) -> Vec<&J> {
    b.get("parts").liste().iter().filter(|t| t.get("kind").str() == "input").collect()
}
fn worte(b: &J) -> String {
    b.get("parts").liste().iter().filter(|t| t.get("kind").str() == "label")
        .map(|t| t.get("value").str()).collect::<Vec<_>>().join(" ")
}
/// Die Gestalt eines eigenen Blocks: Woerter in Reihenfolge, `%` je Platz.
fn signatur(b: &J, ohne_erstes: bool) -> String {
    let mut w: Vec<&str> = vec![];
    let mut weg = ohne_erstes;
    for t in b.get("parts").liste() {
        match t.get("kind").str() {
            "label" if weg => weg = false,
            "label" => w.push(t.get("value").str()),
            "input" => w.push("%"),
            _ => {}
        }
    }
    w.join(" ")
}

/// `(Liste :: list)` ohne den Zusatz, der nur die Farbe sagt.
fn ohne_art(s: &str) -> &str { s.split(" ::").next().unwrap_or(s).trim() }
fn listenname(e: &J) -> String {
    let n = e.get("nested");
    if n.ist_null() { e.get("value").str().trim().into() } else { worte(n) }
}
fn fest_text(s: &str) -> Aus { Aus::Fest(Wert::Text(s.into())) }

impl Bauer<'_> {
    fn klage(&mut self, art: &'static str, text: String) {
        let f = Fehler { figur: self.figur, zeile: self.zeile, art, text };
        self.p.fehler.push(f);
    }
    fn var(&mut self, name: &str) -> usize {
        if let Some(i) = self.p.variablen.iter().position(|v| v.0 == name) { return i; }
        self.p.variablen.push((name.into(), Wert::Zahl(0.0), false));
        self.gesetzt.push(false);
        self.p.variablen.len() - 1
    }
    fn liste(&self, name: &str) -> Option<usize> { self.p.listen.iter().position(|l| l.0 == name) }
    /// Die Liste, von der dieser Block handelt. Es gibt sie, denn `finde_listen` war schon da.
    fn block_liste(&mut self, id: &str, e: &[&J]) -> usize {
        let n = listenplatz(id).and_then(|i| e.get(i)).map(|e| listenname(e)).unwrap_or_default();
        self.liste(&n).unwrap_or(0)
    }
    /// Jede Liste, von der ein Block handelt. Ein blosses `(Liste)` ist erst
    /// danach von einer Variablen zu unterscheiden.
    fn finde_listen(&mut self, b: &J) {
        let id = b.get("id").str();
        let e = eingaben(b);
        let mut namen = vec![];
        if let Some(x) = listenplatz(id).and_then(|i| e.get(i)) { namen.push(listenname(x)); }
        if id == "variables_set" && e.get(1).is_some_and(|x| matches!(x.get("nested").get("id").str(), "lists_create_empty" | "lists_create_with")) { namen.push(listenname(e[0])); }
        for n in namen { if self.liste(&n).is_none() { self.p.listen.push((n, vec![], false)); } }
        for x in e { if !x.get("nested").ist_null() { self.finde_listen(x.get("nested")); } }
        for k in ["body", "else-ifs", "else-body"] { for x in b.get(k).liste() { self.finde_listen(x); } }
    }
    fn nachricht(&mut self, name: &str) -> usize {
        let n = klein(name);
        if let Some(i) = self.p.nachrichten.iter().position(|v| *v == n) { return i; }
        self.p.nachrichten.push(n);
        self.p.nachrichten.len() - 1
    }
    fn merke_taste(&mut self, t: String) {
        if !self.p.tasten.contains(&t) { self.p.tasten.push(t); }
    }

    /// Die Auswahl in einem Feld. Steckt ein Block darin, gibt es keine feste.
    fn wahl(&mut self, e: Option<&&J>) -> String {
        match e {
            Some(e) if e.get("nested").ist_null() => e.get("value").str().trim().to_string(),
            Some(e) => {
                let t = als_text(e.get("nested"));
                self.klage("auswahl-block", t);
                String::new()
            }
            None => String::new(),
        }
    }
    fn figur_namens(&mut self, name: &str) -> Option<usize> {
        let k = klein(name);
        let i = self.namen.iter().position(|n| klein(n) == k).or_else(|| if k == "bühne" || k == "stage" { self.buehne } else { None });
        if i.is_none() && !name.is_empty() { self.klage("figur", name.into()); }
        i
    }
    fn ziel(&mut self, e: Option<&&J>) -> Ziel {
        let w = self.wahl(e);
        match klein(&w).as_str() {
            "mauszeiger" | "mouse-pointer" => { self.p.maus = true; Ziel::Maus }
            "zufallsposition" | "zufällige position" | "random position" => Ziel::Zufall,
            _ => Ziel::Figur(self.figur_namens(&w).unwrap_or(0)),
        }
    }

    fn eingabe(&mut self, e: Option<&&J>) -> Aus {
        let Some(e) = e else { return fest_text("") };
        let n = e.get("nested");
        if !n.ist_null() { return self.ausdruck(n); }
        let v = e.get("value").str();
        match e.get("shape").str() {
            "boolean" => Aus::Fest(Wert::Wahr(false)),
            "number" => match v.trim().replace(',', ".").parse::<f64>() {
                Ok(z) => Aus::Fest(Wert::Zahl(z)),
                Err(_) => fest_text(v),
            },
            _ => fest_text(v),
        }
    }

    fn ausdruck(&mut self, b: &J) -> Aus {
        let id = b.get("id").str();
        let e = eingaben(b);
        if self.p.jwinf {
            if let Some(a) = self.jw_ausdruck(b, &e) { return a; }
        }
        if self.p.geraet {
            if let Some(a) = self.mc_ausdruck(b, id, &e) { return a; }
        }
        macro_rules! a { ($i:expr) => { Box::new(self.eingabe(e.get($i))) } }
        match id {
            "OPERATORS_ADD" => Aus::Bin(Rechne::Plus, a!(0), a!(1)),
            "OPERATORS_SUBTRACT" => Aus::Bin(Rechne::Minus, a!(0), a!(1)),
            "OPERATORS_MULTIPLY" => Aus::Bin(Rechne::Mal, a!(0), a!(1)),
            "OPERATORS_DIVIDE" => Aus::Bin(Rechne::Durch, a!(0), a!(1)),
            "OPERATORS_MOD" => Aus::Bin(Rechne::Mod, a!(0), a!(1)),
            "OPERATORS_RANDOM" => Aus::Bin(Rechne::Zufall, a!(0), a!(1)),
            "OPERATORS_JOIN" => Aus::Bin(Rechne::Verbinde, a!(0), a!(1)),
            "OPERATORS_LETTEROF" => Aus::Bin(Rechne::Zeichen, a!(0), a!(1)),
            "OPERATORS_LT" => Aus::Vgl(Vergleich::Kleiner, a!(0), a!(1)),
            "OPERATORS_EQUALS" => Aus::Vgl(Vergleich::Gleich, a!(0), a!(1)),
            "OPERATORS_GT" => Aus::Vgl(Vergleich::Groesser, a!(0), a!(1)),
            "OPERATORS_CONTAINS" => Aus::Vgl(Vergleich::Enthaelt, a!(0), a!(1)),
            "OPERATORS_AND" => Aus::Und(a!(0), a!(1)),
            "OPERATORS_OR" => Aus::Oder(a!(0), a!(1)),
            "OPERATORS_NOT" => Aus::Nicht(a!(0)),
            "OPERATORS_ROUND" => Aus::Fkt(Fkt::Runde, a!(0)),
            "OPERATORS_LENGTH" => Aus::Laenge(a!(0)),
            "OPERATORS_MATHOP" => {
                let w = self.wahl(e.first());
                let f = match klein(&w).as_str() {
                    "betrag" | "abs" => Fkt::Betrag,
                    "abrunden" | "floor" => Fkt::Ab,
                    "aufrunden" | "ceiling" => Fkt::Auf,
                    "wurzel" | "sqrt" => Fkt::Wurzel,
                    "sin" => Fkt::Sin, "cos" => Fkt::Cos, "tan" => Fkt::Tan,
                    "asin" | "arcsin" => Fkt::Asin, "acos" | "arccos" => Fkt::Acos,
                    "atan" | "arctan" => Fkt::Atan,
                    "ln" => Fkt::Ln, "log" => Fkt::Log, "e ^" | "e^" => Fkt::ExpE, "10 ^" | "10^" => Fkt::Exp10,
                    _ => { self.klage("auswahl", w); Fkt::Betrag }
                };
                Aus::Fkt(f, a!(1))
            }
            "SENSING_OF_XPOSITION" => Aus::Eigen(Eigen::X),
            "SENSING_OF_YPOSITION" => Aus::Eigen(Eigen::Y),
            "SENSING_OF_DIRECTION" => Aus::Eigen(Eigen::Richtung),
            "SENSING_OF_SIZE" => Aus::Eigen(Eigen::Groesse),
            "SENSING_OF_COSTUMENUMBER" => Aus::Eigen(Eigen::KostuemNr),
            "LOOKS_COSTUMENUMBERNAME" => {
                let w = self.wahl(e.first());
                Aus::Eigen(if klein(&w) == "name" { Eigen::KostuemName } else { Eigen::KostuemNr })
            }
            "SENSING_OF" => {
                let w = self.wahl(e.first());
                let f = self.wahl(e.get(1));
                let was = match klein(&w).as_str() {
                    "x-position" | "x position" => Eigen::X,
                    "y-position" | "y position" => Eigen::Y,
                    "richtung" | "direction" => Eigen::Richtung,
                    "größe" | "size" => Eigen::Groesse,
                    "kostüm nr." | "costume #" => Eigen::KostuemNr,
                    "kostümname" | "costume name" => Eigen::KostuemName,
                    x if matches!(klein(&f).as_str(), "bühne" | "stage") && (x.starts_with("bühnenbild") || x.starts_with("backdrop")) =>
                        return if x.ends_with("name") { Aus::HintergrundName } else { Aus::HintergrundNr },
                    // Sonst ist es eine Variable jener Figur.
                    _ if self.p.variablen.iter().any(|v| v.0 == w) => { let v = self.var(&w); return Aus::FremdVar(v, self.figur_namens(&f).unwrap_or(0)) }
                    _ => { self.klage("auswahl", w); Eigen::X }
                };
                Aus::Fremd(was, self.figur_namens(&f).unwrap_or(0))
            }
            "SENSING_TIMER" => Aus::Stoppuhr,
            "SENSING_ANSWER" => Aus::Antwort,
            "SENSING_MOUSEX" => { self.p.maus = true; Aus::MausX }
            "SENSING_MOUSEY" => { self.p.maus = true; Aus::MausY }
            "SENSING_MOUSEDOWN" => { self.p.maus = true; Aus::MausUnten }
            "SENSING_KEYPRESSED" => {
                let aus = self.eingabe(e.first());
                if let Aus::Fest(Wert::Text(t)) = &aus {
                    match taste(t) {
                        Some(t) => { self.merke_taste(t.clone()); return Aus::Taste(Box::new(fest_text(&t))) }
                        None => self.klage("taste", t.clone()),
                    }
                } else {
                    self.merke_taste("any".into());
                }
                Aus::Taste(Box::new(aus))
            }
            "SENSING_TOUCHINGOBJECT" => {
                let w = self.wahl(e.first());
                match klein(&w).as_str() {
                    "rand" | "edge" => Aus::BeruehrtRand,
                    "mauszeiger" | "mouse-pointer" => { self.p.maus = true; Aus::BeruehrtMaus }
                    _ => { self.p.beruehrt = true; Aus::BeruehrtFigur(self.figur_namens(&w).unwrap_or(0)) }
                }
            }
            "SENSING_TOUCHINGCOLOR" => { self.p.farbe = true; Aus::BeruehrtFarbe(a!(0)) }
            "SENSING_COLORISTOUCHINGCOLOR" => { self.p.farbe = true; Aus::FarbeBeruehrt(a!(0), a!(1)) }
            "SENSING_DAYSSINCE2000" => Aus::Kalender(Kalender::Seit2000),
            "SENSING_CURRENT" => {
                let w = self.wahl(e.first());
                Aus::Kalender(match klein(&w).as_str() {
                    "jahr" | "year" => Kalender::Jahr,
                    "monat" | "month" => Kalender::Monat,
                    "datum" | "tag" | "date" => Kalender::Tag,
                    "wochentag" | "day of week" => Kalender::Wochentag,
                    "stunde" | "hour" => Kalender::Stunde,
                    "minute" => Kalender::Minute,
                    "sekunde" | "second" => Kalender::Sekunde,
                    _ => { self.klage("auswahl", w); Kalender::Jahr }
                })
            }
            // Wer nicht angemeldet ist, hat auch in Scratch keinen Namen.
            "SENSING_USERNAME" => fest_text(""),
            "SENSING_DISTANCETO" => {
                let w = self.wahl(e.first());
                match klein(&w).as_str() {
                    "mauszeiger" | "mouse-pointer" => { self.p.maus = true; Aus::AbstandMaus }
                    _ => Aus::AbstandFigur(self.figur_namens(&w).unwrap_or(0)),
                }
            }
            "DATA_VARIABLE" | "argument_reporter_string_number" | "argument_reporter_boolean" => self.name(&worte(b)),
            "DATA_ITEMOFLIST" => { let l = self.block_liste(id, &e); Aus::Element(l, a!(0)) }
            "DATA_ITEMNUMOFLIST" => { let l = self.block_liste(id, &e); Aus::Position(l, a!(0)) }
            "DATA_LENGTHOFLIST" => Aus::Lang(self.block_liste(id, &e)),
            "DATA_LISTCONTAINSITEM" => { let l = self.block_liste(id, &e); Aus::Hat(l, a!(1)) }
            "LOOKS_BACKDROPNUMBERNAME" => if klein(&self.wahl(e.first())) == "name" { Aus::HintergrundName } else { Aus::HintergrundNr },
            "SENSING_OF_BACKDROPNUMBER" => Aus::HintergrundNr,
            "SENSING_OF_BACKDROPNAME" => Aus::HintergrundName,
            "unrecognized" if e.is_empty() && self.liste(ohne_art(&worte(b))).is_some() => self.name(ohne_art(&worte(b))),
            // Ein Name ohne Platzhalter: Variable oder Parameter.
            "unrecognized" if e.is_empty() && !worte(b).is_empty()
                && (b.get("category").str() == "variables" || self.params.contains(&worte(b))) => self.name(&worte(b)),
            "unrecognized" => { self.klage("unbekannt", als_text(b)); fest_text("") }
            _ => { self.klage(fehlt(id), als_text(b)); fest_text("") }
        }
    }

    fn name(&mut self, n: &str) -> Aus {
        if let Some(i) = self.params.iter().rposition(|p| p == n) { return Aus::Param(i); }
        if let Some(l) = self.liste(n) { return Aus::Ganz(l); }
        let v = self.var(n);
        self.gelesen.push((v, self.figur, self.zeile));
        Aus::Var(v)
    }

    fn op(&mut self, tu: Tu) -> usize {
        self.p.ops.push(Op { zeile: self.zeile, tu });
        self.p.ops.len() - 1
    }
    fn still(&mut self, tu: Tu) -> usize {
        self.p.ops.push(Op { zeile: 0, tu });
        self.p.ops.len() - 1
    }
    fn hier(&self) -> usize { self.p.ops.len() }

    fn folge(&mut self, l: &[J]) { for b in l { self.anweisung(b); } }

    /// Bedingung `c` mit den Zweigen von `b`. `else-ifs` sind die weiteren
    /// Bedingungen von MakeCode und jwinf; sie sind keine eigenen Bloecke und
    /// darum ohne Zeile.
    fn falls(&mut self, b: &J, c: Aus) {
        let zeile = self.zeile;
        let kopf = self.op(Tu::Falls(c.clone(), 0));
        let mut offen = (kopf, c);
        let mut spruenge = vec![];
        self.folge(b.get("body").liste());
        for z in b.get("else-ifs").liste() {
            spruenge.push(self.still(Tu::Sprung(0)));
            let hier = self.hier();
            self.p.ops[offen.0].tu = Tu::Falls(offen.1, hier);
            self.zeile = zeile;
            let c = self.eingabe(eingaben(z).first());
            offen = (self.still(Tu::Falls(c.clone(), 0)), c);
            self.folge(z.get("body").liste());
        }
        let sonst = b.get("else-body").liste();
        if !sonst.is_empty() { spruenge.push(self.still(Tu::Sprung(0))); }
        let hier = self.hier();
        self.p.ops[offen.0].tu = Tu::Falls(offen.1, hier);
        self.folge(sonst);
        let ende = self.hier();
        for s in spruenge { self.p.ops[s].tu = Tu::Sprung(ende); }
    }

    fn anweisung(&mut self, b: &J) {
        if self.p.jwinf { return self.jw_anweisung(b); }
        if self.p.geraet { return self.mc_anweisung(b); }
        self.zeile = b.get("line").zahl(0.0) as u32;
        let mut e = eingaben(b);
        let id = b.get("id").str();
        // Manche Sprachen nennen erst den Wert und dann, wovon.
        if matches!(id, "DATA_SETVARIABLETO" | "DATA_CHANGEVARIABLEBY" | "LOOKS_CHANGEEFFECTBY" | "LOOKS_SETEFFECTTO" | "pen.changeColorParam" | "pen.setColorParam")
            && e.len() == 2 && e[0].get("shape").str() != "dropdown" && e[1].get("shape").str() == "dropdown" { e.swap(0, 1); }
        macro_rules! a { ($i:expr) => { self.eingabe(e.get($i)) } }
        let tu = match id {
            "MOTION_MOVESTEPS" => Tu::Gehe(a!(0)),
            "MOTION_TURNRIGHT" => Tu::Drehe(a!(0), 1.0),
            "MOTION_TURNLEFT" => Tu::Drehe(a!(0), -1.0),
            "MOTION_POINTINDIRECTION" => Tu::Richtung(a!(0)),
            "MOTION_POINTTOWARDS" => Tu::Zu(self.ziel(e.first())),
            "MOTION_GOTOXY" => Tu::GeheXY(a!(0), a!(1)),
            "MOTION_GOTO" => Tu::GeheZu(self.ziel(e.first())),
            "MOTION_GLIDESECSTOXY" => Tu::GleiteXY(a!(0), a!(1), a!(2)),
            "MOTION_GLIDETO" => { let s = a!(0); Tu::GleiteZu(s, self.ziel(e.get(1))) }
            "MOTION_SETX" => Tu::SetzeX(a!(0)),
            "MOTION_SETY" => Tu::SetzeY(a!(0)),
            "MOTION_CHANGEXBY" => Tu::AendereX(a!(0)),
            "MOTION_CHANGEYBY" => Tu::AendereY(a!(0)),
            "MOTION_IFONEDGEBOUNCE" => Tu::Pralle,
            "MOTION_SETROTATIONSTYLE" => {
                let w = self.wahl(e.first());
                Tu::Drehtyp(match klein(&w).as_str() {
                    "links-rechts" | "left-right" => Dreh::LinksRechts,
                    "nicht drehen" | "don't rotate" | "don’t rotate" => Dreh::Fest,
                    "rundherum" | "rundum" | "all around" => Dreh::Rundum,
                    _ => { self.klage("auswahl", w); Dreh::Rundum }
                })
            }
            "LOOKS_SAY" => Tu::Sage(false, a!(0), None),
            "LOOKS_THINK" => Tu::Sage(true, a!(0), None),
            "LOOKS_SAYFORSECS" => { let t = a!(0); Tu::Sage(false, t, Some(a!(1))) }
            "LOOKS_THINKFORSECS" => { let t = a!(0); Tu::Sage(true, t, Some(a!(1))) }
            "LOOKS_SHOW" => Tu::Zeige(true),
            "LOOKS_HIDE" => Tu::Zeige(false),
            "LOOKS_SWITCHCOSTUMETO" => {
                let k = a!(0);
                if let Aus::Fest(Wert::Text(t)) = &k {
                    let da = self.p.figuren[self.figur].kostueme.iter().any(|x| klein(&x.name) == klein(t));
                    if !da && t.trim().parse::<f64>().is_err() { self.klage("kostuem", t.clone()); }
                }
                Tu::Kostuem(k)
            }
            "LOOKS_NEXTCOSTUME" => Tu::NaechstesKostuem,
            "LOOKS_CHANGESIZEBY" => Tu::GroesseUm(a!(0)),
            "LOOKS_SETSIZETO" => Tu::GroesseAuf(a!(0)),
            "CONTROL_WAIT" => Tu::Warte(a!(0)),
            "CONTROL_WAITUNTIL" => Tu::WarteBis(a!(0)),
            "SENSING_ASKANDWAIT" => { self.p.fragt = true; Tu::Frage(a!(0)) }
            "SENSING_RESETTIMER" => Tu::UhrNull,
            "pen.clear" => Tu::StiftLoeschen,
            "pen.stamp" => Tu::Abdruck,
            "pen.penDown" => Tu::Stift(true),
            "pen.penUp" => Tu::Stift(false),
            "pen.setColor" => Tu::StiftFarbe(a!(0)),
            "pen.changeHue" => Tu::StiftTeil(StiftTeil::Farbe, a!(0), true),
            "pen.setHue" => Tu::StiftTeil(StiftTeil::Farbe, a!(0), false),
            "pen.changeColorParam" | "pen.setColorParam" => {
                let w = self.wahl(e.first());
                let t = match klein(&w).as_str() {
                    "farbe" | "color" => StiftTeil::Farbe,
                    "sättigung" | "saturation" => StiftTeil::Saettigung,
                    "helligkeit" | "brightness" => StiftTeil::Helligkeit,
                    "durchsichtigkeit" | "transparenz" | "transparency" => StiftTeil::Durchsicht,
                    _ => { self.klage("auswahl", w); StiftTeil::Farbe }
                };
                Tu::StiftTeil(t, a!(1), id == "pen.changeColorParam")
            }
            "pen.changeSize" => Tu::StiftDicke(a!(0), true),
            "pen.setSize" => Tu::StiftDicke(a!(0), false),
            "DATA_SETVARIABLETO" | "DATA_CHANGEVARIABLEBY" => {
                let n = self.wahl(e.first());
                let v = self.var(&n);
                self.gesetzt[v] = true;
                Tu::Var(v, a!(1), id == "DATA_CHANGEVARIABLEBY")
            }
            "DATA_SHOWVARIABLE" | "DATA_HIDEVARIABLE" => {
                let n = self.wahl(e.first());
                let v = self.var(&n);
                self.gelesen.push((v, self.figur, self.zeile));
                Tu::VarZeigen(v, id == "DATA_SHOWVARIABLE")
            }
            "EVENT_BROADCAST" | "EVENT_BROADCASTANDWAIT" => {
                let n = self.wahl(e.first());
                Tu::Sende(self.nachricht(&n), id == "EVENT_BROADCASTANDWAIT")
            }
            "CONTROL_STOP" => {
                let w = self.wahl(e.first());
                match klein(&w).as_str() {
                    "alles" | "all" => Tu::StoppAlles,
                    "dieses skript" | "this script" => Tu::StoppDieses,
                    "andere skripte der figur" | "other scripts in sprite" => Tu::StoppAndere,
                    _ => { self.klage("auswahl", w); Tu::StoppDieses }
                }
            }
            "CONTROL_CREATECLONEOF" => {
                let w = self.wahl(e.first());
                match klein(&w).as_str() {
                    "mir selbst" | "myself" => Tu::Klone(None),
                    _ => Tu::Klone(self.figur_namens(&w)),
                }
            }
            "CONTROL_DELETETHISCLONE" => Tu::KlonWeg,
            "LOOKS_CHANGEEFFECTBY" | "LOOKS_SETEFFECTTO" => {
                let w = self.wahl(e.first());
                let t = match klein(&w).as_str() {
                    "farbe" | "color" => Effekt::Farbe,
                    "helligkeit" | "brightness" => Effekt::Helligkeit,
                    "durchsichtigkeit" | "ghost" => Effekt::Durchsicht,
                    _ => { self.klage("effekt", w); Effekt::Farbe }
                };
                Tu::Effekt(t, a!(1), id == "LOOKS_CHANGEEFFECTBY")
            }
            "LOOKS_CLEARGRAPHICEFFECTS" => Tu::EffekteAus,
            "LOOKS_GOTOFRONTBACK" => {
                let w = klein(&self.wahl(e.first()));
                let vorn = w.starts_with("vorder") || w.starts_with("front");
                if !vorn && !w.starts_with("hinter") && !w.starts_with("back") { self.klage("auswahl", w); }
                Tu::Ebenen(Aus::Fest(Wert::Zahl(if vorn { 1e9 } else { -1e9 })))
            }
            "LOOKS_GOFORWARDBACKWARDLAYERS" => {
                let zahl = e.iter().position(|x| x.get("shape").str() != "dropdown").unwrap_or(0);
                let w = klein(&self.wahl(e.get(1 - zahl.min(1))));
                let v = if w.contains("vorn") || w == "forward" { 1.0 } else if w.contains("hinten") || w == "backward" { -1.0 } else { self.klage("auswahl", w); 1.0 };
                Tu::Ebenen(Aus::Bin(Rechne::Mal, Box::new(a!(zahl)), Box::new(Aus::Fest(Wert::Zahl(v)))))
            }
            "LOOKS_NEXTBACKDROP_BLOCK" => { self.hintergrund(""); Tu::Hintergrund(None, false) }
            "LOOKS_SWITCHBACKDROPTO" | "LOOKS_SWITCHBACKDROPTOANDWAIT" => {
                let k = a!(0);
                self.hintergrund(if let Aus::Fest(Wert::Text(t)) = &k { t } else { "" });
                Tu::Hintergrund(Some(k), id == "LOOKS_SWITCHBACKDROPTOANDWAIT")
            }
            "DATA_ADDTOLIST" => { let l = self.block_liste(id, &e); Tu::Dazu(l, a!(0)) }
            "DATA_DELETEOFLIST" => { let l = self.block_liste(id, &e); Tu::Streiche(l, a!(0)) }
            "DATA_DELETEALLOFLIST" => Tu::Leere(self.block_liste(id, &e)),
            "DATA_INSERTATLIST" => { let l = self.block_liste(id, &e); let w = a!(0); Tu::Fuege(l, a!(1), w) }
            "DATA_REPLACEITEMOFLIST" => { let l = self.block_liste(id, &e); let n = a!(0); Tu::Ersetze(l, n, a!(2)) }
            "DATA_SHOWLIST" | "DATA_HIDELIST" => Tu::ListeZeigen(self.block_liste(id, &e), id == "DATA_SHOWLIST"),
            "CONTROL_REPEAT" => {
                let n = a!(0);
                self.still(Tu::Wiederhole(n));
                let kopf = self.op(Tu::Zaehle(0));
                self.folge(b.get("body").liste());
                self.still(Tu::Zurueck(kopf));
                let ende = self.hier();
                self.p.ops[kopf].tu = Tu::Zaehle(ende);
                return;
            }
            "CONTROL_REPEATUNTIL" => {
                let c = a!(0);
                let kopf = self.op(Tu::Bis(c.clone(), 0));
                self.folge(b.get("body").liste());
                self.still(Tu::Zurueck(kopf));
                let ende = self.hier();
                self.p.ops[kopf].tu = Tu::Bis(c, ende);
                return;
            }
            "CONTROL_FOREVER" => {
                let kopf = self.op(Tu::Immer);
                self.folge(b.get("body").liste());
                self.still(Tu::Zurueck(kopf));
                return;
            }
            "CONTROL_IF" | "CONTROL_IF_ELSE" => {
                let c = a!(0);
                self.falls(b, c);
                return;
            }
            "scratchblocks:end" => { self.klage("ende", als_text(b)); return; }
            "procedures_call" | "unrecognized" => {
                let sig = signatur(b, id == "procedures_call");
                match self.procs.iter().find(|p| p.sig == sig).map(|p| p.nr) {
                    Some(nr) => Tu::Rufe(nr, e.iter().map(|x| self.eingabe(Some(x))).collect()),
                    None => { self.klage("unbekannt", als_text(b)); return; }
                }
            }
            _ => { self.klage(fehlt(id), als_text(b)); return; }
        };
        self.op(tu);
    }

    /// Gibt es dieses Buehnenbild? Nummern und Woerter wie "naechstes" pruefen sich beim Laufen.
    fn hintergrund(&mut self, name: &str) -> Option<usize> {
        let k = klein(name);
        let i = self.p.hintergruende.iter().position(|h| klein(h) == k);
        let frei = k.is_empty() || k.parse::<f64>().is_ok() || rueckt(&k).is_some();
        if self.p.hintergruende.is_empty() || i.is_none() && !frei { self.klage("hintergrund", name.into()); }
        i
    }

    fn ist_kopf(b: &J) -> bool { b.get("shape").str().contains("hat") }

    /// Skripte einer Figur: Ein Kopfblock beginnt ein neues, wie im Bild.
    fn figur(&mut self, baum: &[J]) {
        let mut skripte: Vec<&[J]> = vec![];
        let mut a = 0;
        for i in 1..=baum.len() {
            if i == baum.len() || Self::ist_kopf(&baum[i]) {
                if i > a { skripte.push(&baum[a..i]); }
                a = i;
            }
        }
        let hat_kopf = baum.iter().any(|b| Self::ist_kopf(b) && b.get("id").str() != "procedures_definition");
        self.procs.clear();
        for s in &skripte {
            if s[0].get("id").str() == "procedures_definition" {
                self.zeile = s[0].get("line").zahl(0.0) as u32;
                let sig = signatur(&s[0], true);
                if self.procs.iter().any(|p| p.sig == sig) { self.klage("doppelt", als_text(&s[0])); }
                let params = eingaben(&s[0]).iter().map(|e| {
                    let n = e.get("nested");
                    if n.ist_null() { e.get("value").str().to_string() } else { worte(n) }
                }).collect();
                let nr = self.p.prozeduren.len();
                self.p.prozeduren.push(0);
                self.procs.push(Proz { sig, params, nr });
            }
        }
        let mut nr_proc = 0;
        for s in &skripte {
            self.zeile = s[0].get("line").zahl(0.0) as u32;
            let start = self.hier();
            let kopf = &s[0];
            let mut rest = &s[1..];
            let e = eingaben(kopf);
            let k = match kopf.get("id").str() {
                "procedures_definition" => {
                    let p = &self.procs[nr_proc];
                    nr_proc += 1;
                    let nr = p.nr;
                    self.params = p.params.clone();
                    // Ein `end` hinter der Definition schreiben manche mit.
                    if let Some(i) = rest.iter().position(|b| b.get("id").str() == "scratchblocks:end") {
                        if i + 1 == rest.len() { rest = &rest[..i]; }
                    }
                    self.folge(rest);
                    self.params.clear();
                    self.still(Tu::Ende);
                    self.p.prozeduren[nr] = start;
                    continue;
                }
                "EVENT_WHENFLAGCLICKED" => Some(Kopf::Flagge),
                "EVENT_WHENKEYPRESSED" => {
                    let w = self.wahl(e.first());
                    match taste(&w) {
                        Some(t) => { self.merke_taste(t.clone()); Some(Kopf::Taste(t)) }
                        None => { self.klage("taste", w); None }
                    }
                }
                "EVENT_WHENTHISSPRITECLICKED" => { self.p.maus = true; Some(Kopf::Klick) }
                "EVENT_WHENSTAGECLICKED" => { self.p.maus = true; Some(Kopf::Grund) }
                "EVENT_WHENGREATERTHAN" if matches!(klein(&e.first().map(|e| e.get("value").str()).unwrap_or_default().to_string()).as_str(), "stoppuhr" | "timer") => {
                    match self.eingabe(e.get(1)) {
                        Aus::Fest(w) => Some(Kopf::Uhr(w.zahl())),
                        _ => { self.klage("fehlt", als_text(kopf)); None }
                    }
                }
                "EVENT_WHENBROADCASTRECEIVED" => {
                    let w = self.wahl(e.first());
                    Some(Kopf::Nachricht(self.nachricht(&w)))
                }
                "CONTROL_STARTASCLONE" => Some(Kopf::Klon),
                "EVENT_WHENBACKDROPSWITCHESTO" => {
                    let w = self.wahl(e.first());
                    self.hintergrund(&w).map(Kopf::Hintergrund)
                }
                _ if Self::ist_kopf(kopf) => { self.klage("fehlt", als_text(kopf)); None }
                // Kein Kopfblock im ganzen Text: Dann ist das Stueck das
                // Programm. Neben Skripten mit Kopf liegt es lose herum wie
                // in Scratch und laeuft nicht.
                _ => { rest = s; if hat_kopf { self.p.lose += 1; None } else { Some(Kopf::Flagge) } }
            };
            if Self::ist_kopf(kopf) {
                let z = self.zeile;
                self.p.ops.push(Op { zeile: z, tu: Tu::Sprung(start + 1) });
            }
            self.folge(rest);
            self.still(Tu::Ende);
            if let Some(kopf) = k { self.p.skripte.push(Skript { figur: self.figur, kopf, start }); }
        }
    }
}

/// Woerter im Auswahlfeld fuer Buehnenbilder; 0 heisst zufaellig.
pub fn rueckt(k: &str) -> Option<i32> {
    Some(match k {
        "nächstes bühnenbild" | "next backdrop" => 1,
        "vorheriges bühnenbild" | "previous backdrop" => -1,
        "zufälliges bühnenbild" | "random backdrop" => 0,
        _ => return None,
    })
}

pub fn wert(j: &J) -> Wert {
    match j {
        J::Zahl(z) => Wert::Zahl(*z),
        J::Bool(b) => Wert::Wahr(*b),
        j => Wert::Text(j.str().into()),
    }
}

/// Die Bloecke eines Skripts, das nicht zu sehen ist, anders zaehlen.
fn verdecke(b: &mut J) {
    match b {
        J::Objekt(o) => for (n, w) in o { match w { J::Zahl(z) if n == "line" => *z += VERDECKT as f64, w => verdecke(w) } },
        J::Liste(l) => l.iter_mut().for_each(verdecke),
        _ => {}
    }
}

pub fn baue(q: &J) -> Programm {
    let figuren = q.get("figuren").liste();
    let mut b = Bauer {
        p: Programm::default(), figur: 0,
        buehne: figuren.iter().position(|f| f.get("buehne").bool(false)),
        namen: figuren.iter().map(|f| f.get("name").str().to_string()).collect(),
        procs: vec![], params: vec![], funktion: None, funktionen: vec![], gesetzt: vec![], gelesen: vec![], zeile: 0, quelle: q, gezaehlt: 0, stumm: vec![], stumme_listen: vec![], offen: vec![],
        befehle: q.get("befehle").objekt().iter().map(|(k, v)| (klein(k).split_whitespace().collect::<Vec<_>>().join(" "), v.str().into())).collect(),
    };
    b.p.jwinf = q.get("jwinf").bool(false);
    b.p.schritt = q.get("schritt").zahl(1.0);
    if !q.get("feld").ist_null() {
        let z: Vec<String> = q.get("feld").liste().iter().map(|z| z.str().into()).collect();
        b.p.feld = Some(Feld::lies(&z).unwrap_or_else(|(art, t)| { b.klage(art, t); Feld { b: 1, h: 1, zellen: vec![Default::default()], ..Default::default() } }));
    }
    b.p.geraet = q.get("geraet").bool(false);
    b.p.nepo = q.get("nepo").bool(false);
    b.p.microbit = q.get("microbit").bool(false);
    for (i, n) in FUEHLER.iter().enumerate() { b.p.fuehlerwerte[i] = q.get("fuehler").get(n).zahl(0.0); }
    for f in figuren {
        b.p.figuren.push(FigurDef {
            x: f.get("x").zahl(0.0),
            y: f.get("y").zahl(0.0),
            richtung: f.get("richtung").zahl(90.0),
            groesse: f.get("groesse").zahl(100.0),
            sichtbar: f.get("sichtbar").bool(true),
            dreh: match f.get("dreh").str() { "links-rechts" => Dreh::LinksRechts, "fest" => Dreh::Fest, _ => Dreh::Rundum },
            kostuem: f.get("kostuem").zahl(0.0) as usize,
            ebene: f.get("ebene").zahl(0.0),
            werte: vec![],
            kostueme: f.get("kostueme").liste().iter().map(|k| Kostuem {
                name: k.get("name").str().into(), b: k.get("b").zahl(40.0), h: k.get("h").zahl(40.0),
                rund: k.get("rund").bool(false), genau: k.get("genau").bool(false),
                mx: k.get("mx").zahl(0.0), my: k.get("my").zahl(0.0),
                maske: Maske::lies(k.get("maske").str(), q.get("farbig").bool(false)),
            }).collect(),
        });
    }
    b.p.hintergruende = q.get("hintergruende").liste().iter().map(|h| h.str().into()).collect();
    b.p.gruende = q.get("gruende").liste().iter().map(|h| Maske::lies(h.str(), true)).collect();
    b.p.hintergrund = (q.get("hintergrund").zahl(0.0) as usize).min(b.p.hintergruende.len().saturating_sub(1));
    for (n, w) in b.quelle.get("variablen").objekt() {
        if let J::Liste(l) = w { b.p.listen.push((n.clone(), l.iter().map(wert).collect(), false)); continue; }
        let i = b.var(n);
        b.gesetzt[i] = true;
        b.p.variablen[i].1 = wert(w);
    }
    if !b.p.nepo { for f in figuren { for x in f.get("baum").liste().iter().chain(f.get("rest").liste()) { b.finde_listen(x); } } }
    for (i, f) in figuren.iter().enumerate() {
        b.figur = i;
        if b.p.jwinf { b.jw_programm(f.get("baum").liste()) } else if b.p.nepo { b.np_programm(f.get("baum").liste()) } else if b.p.geraet { b.mc_programm(f.get("baum").liste()) } else {
            let mut baum = f.get("baum").liste().to_vec();
            for x in f.get("rest").liste() { let mut x = x.clone(); verdecke(&mut x); baum.push(x); }
            b.figur(&baum)
        }
        for (n, w) in f.get("werte").objekt() { let v = b.var(n); b.gesetzt[v] = true; b.p.figuren[i].werte.push((v, wert(w))); }
    }
    // Eine Variable, die niemand setzt, ist meist ein vertippter Block: Blockst
    // liest jeden unbekannten runden Block als Variablennamen.
    let mut schon = vec![];
    for (v, figur, zeile) in std::mem::take(&mut b.gelesen) {
        if !b.gesetzt[v] && !schon.contains(&v) {
            schon.push(v);
            b.figur = figur;
            b.zeile = zeile;
            let n = b.p.variablen[v].0.clone();
            b.klage("variable", n);
        }
    }
    let anzeige = b.quelle.get("anzeige");
    for (i, v) in b.p.variablen.iter_mut().enumerate() {
        v.2 = if anzeige.ist_null() { b.gesetzt[i] && !b.stumm.contains(&i) } else { anzeige.liste().iter().any(|a| a.str() == v.0) };
    }
    for (i, l) in b.p.listen.iter_mut().enumerate() { l.2 = anzeige.ist_null() && !b.stumme_listen.contains(&i) || anzeige.liste().iter().any(|a| a.str() == l.0); }
    b.p.eigen = b.p.variablen.iter().map(|v| q.get("eigen").liste().iter().any(|e| e.str() == v.0)).collect();
    b.p.anzeige_von = b.p.variablen.iter().map(|v| q.get("anzeigevon").get(&v.0).zahl(0.0) as usize).collect();
    for e in q.get("eigen").liste() {
        if !b.p.variablen.iter().any(|v| v.0 == e.str()) { (b.figur, b.zeile) = (0, 0); b.klage("eigen", e.str().into()); }
    }
    for a in anzeige.liste() {
        if !b.p.variablen.iter().any(|v| v.0 == a.str()) && b.liste(a.str()).is_none() {
            b.figur = 0;
            b.zeile = 0;
            b.klage("anzeige", a.str().into());
        }
    }
    let kopf = b.p.tasche || b.p.variablen.iter().any(|v| v.2);
    if let Some(f) = &mut b.p.feld { f.kopf = kopf; }
    b.p.fehler.sort_by_key(|f| (f.figur, f.zeile));
    b.p
}
