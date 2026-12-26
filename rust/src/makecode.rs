//! Die MakeCode-Bloecke des Calliope mini. Schleifen, Bedingungen und
//! Variablen werden zu denselben Befehlen wie bei Scratch; neu ist, was das
//! Geraet zeigt und fuehlt.

use super::*;
use crate::bilder::SYMBOLE;

/// Die Fuehler, in der Reihenfolge, in der die Maschine sie zaehlt.
pub const FUEHLER: [&str; 7] = ["temperature", "light", "sound", "x", "y", "z", "compass"];

fn enthaelt(s: &str, l: &[&str]) -> bool { l.iter().any(|x| s.contains(x)) }

/// Was der Editor als Symbol anbietet, auf den Namen in `SYMBOLE`.
pub(super) fn symbol(s: &str) -> Option<u32> {
    let k = klein(s);
    let n = match k.as_str() {
        "herz" | "heart" => "heart",
        "kleines herz" | "small heart" => "smallheart",
        "ja" | "häkchen" | "yes" => "yes",
        "nein" | "no" => "no",
        "glücklich" | "fröhlich" | "lächeln" | "happy" => "happy",
        "traurig" | "sad" => "sad",
        "verwirrt" | "durcheinander" | "confused" => "confused",
        "wütend" | "böse" | "angry" => "angry",
        "schlafend" | "schlafen" | "eingeschlafen" | "asleep" => "asleep",
        "überrascht" | "surprised" => "surprised",
        "albern" | "silly" => "silly",
        "fabelhaft" | "großartig" | "fabulous" => "fabulous",
        "meh" | "naja" => "meh",
        "t-shirt" => "tshirt",
        "rollschuh" | "roller skate" => "rollerskate",
        "ente" | "duck" => "duck",
        "haus" | "house" => "house",
        "schildkröte" | "tortoise" => "tortoise",
        "schmetterling" | "butterfly" => "butterfly",
        "strichmännchen" | "stick figure" => "stickfigure",
        "geist" | "ghost" => "ghost",
        "schwert" | "sword" => "sword",
        "giraffe" => "giraffe",
        "schädel" | "totenkopf" | "skull" => "skull",
        "regenschirm" | "umbrella" => "umbrella",
        "schlange" | "snake" => "snake",
        "hase" | "kaninchen" | "rabbit" => "rabbit",
        "kuh" | "cow" => "cow",
        "viertelnote" | "quarter note" => "quarternote",
        "achtelnote" | "eighth note" | "eigth note" => "eighthnote",
        "heugabel" | "mistgabel" | "pitchfork" => "pitchfork",
        "ziel" | "zielscheibe" | "target" => "target",
        "dreieck" | "triangle" => "triangle",
        "dreieck links" | "linkes dreieck" | "left triangle" => "lefttriangle",
        "schachbrett" | "chess board" => "chessboard",
        "raute" | "diamant" | "diamond" => "diamond",
        "kleine raute" | "kleiner diamant" | "small diamond" => "smalldiamond",
        "quadrat" | "square" => "square",
        "kleines quadrat" | "small square" => "smallsquare",
        "schere" | "scissors" => "scissors",
        _ => return None,
    };
    SYMBOLE.iter().find(|x| x.0 == n).map(|x| x.1)
}
fn pfeil(s: &str) -> Option<u32> {
    let n = match klein(s).as_str() {
        "norden" | "north" => "north",
        "nordost" | "nordosten" | "north east" => "northeast",
        "osten" | "east" => "east",
        "südost" | "südosten" | "south east" => "southeast",
        "süden" | "south" => "south",
        "südwest" | "südwesten" | "south west" => "southwest",
        "westen" | "west" => "west",
        "nordwest" | "nordwesten" | "north west" => "northwest",
        _ => return None,
    };
    SYMBOLE.iter().find(|x| x.0.strip_prefix("pfeil") == Some(n)).map(|x| x.1)
}
fn farbname(s: &str) -> Option<&'static str> {
    Some(match klein(s).as_str() {
        "rot" | "red" => "#ff0000", "orange" => "#ffa500", "gelb" | "yellow" => "#ffff00",
        "grün" | "green" => "#00ff00", "blau" | "blue" => "#0000ff", "indigo" => "#4b0082",
        "veilchenblau" | "violet" => "#8a2be2", "violett" | "lila" | "purple" => "#a033e5",
        "weiß" | "white" => "#ffffff", "aus" | "off" | "schwarz" | "black" => "#000000",
        _ => return None,
    })
}
fn geste(s: &str) -> Option<&'static str> {
    Some(match klein(s).as_str() {
        "geschüttelt" | "schütteln" | "shake" => "shake",
        "nach links neigen" | "tilt left" => "left",
        "nach rechts neigen" | "tilt right" => "right",
        "nach hinten neigen" | "logo nach oben" | "logo up" => "back",
        "nach vorne neigen" | "logo nach unten" | "logo down" => "front",
        _ => return None,
    })
}
/// Noten der Melodie auf Hertz; eine Pause ist 0.
fn ton(s: &str) -> Option<f64> {
    Some(match s {
        "C" => 262.0, "D" => 294.0, "E" => 330.0, "F" => 349.0, "G" => 392.0, "A" => 440.0, "B" | "H" => 494.0,
        "C5" => 523.0, "-" => 0.0,
        _ => return None,
    })
}

fn zahl(z: f64) -> Box<Aus> { Box::new(Aus::Fest(Wert::Zahl(z))) }
fn sekunden(ms: Aus) -> Aus { Aus::Bin(Rechne::Durch, Box::new(ms), zahl(1000.0)) }

impl Bauer<'_> {
    pub(super) fn merke(l: &mut Vec<String>, t: &str) { if !l.iter().any(|x| x == t) { l.push(t.into()); } }

    fn mc_knopf(&mut self, e: Option<&&J>) -> String {
        let w = self.wahl(e);
        let n = match klein(&w).as_str() { "a" => "a", "b" => "b", "a+b" => "ab", _ => { self.klage("knopf", w); "a" } };
        if n != "b" { self.merke_taste("a".into()); }
        if n != "a" { self.merke_taste("b".into()); }
        Self::merke(&mut self.p.knoepfe, n);
        n.into()
    }
    fn mc_pin(&mut self, e: Option<&&J>) -> String {
        let w = self.wahl(e);
        let k = klein(&w);
        if !matches!(k.as_str(), "p0" | "p1" | "p2" | "p3") || self.p.microbit && k == "p3" { self.klage("knopf", w); }
        Self::merke(&mut self.p.knoepfe, &k);
        k
    }
    pub(super) fn mc_farbe(&mut self, e: Option<&&J>) -> Aus {
        if let Some(e) = e {
            if e.get("nested").ist_null() && e.get("shape").str() != "color" {
                let v = e.get("value").str();
                if let Some(f) = farbname(v) { return fest_text(f); }
                if !v.starts_with('#') { self.klage("auswahl", v.into()); }
                return fest_text(v);
            }
        }
        self.eingabe(e)
    }

    pub(super) fn mc_ausdruck(&mut self, b: &J, id: &str, e: &[&J]) -> Option<Aus> {
        macro_rules! a { ($i:expr) => { Box::new(self.eingabe(e.get($i))) } }
        macro_rules! nicht { ($v:expr) => { Aus::Nicht(Box::new(Aus::Vgl($v, a!(0), a!(1)))) } }
        Some(match id {
            "math_arithmetic_add" => Aus::Bin(Rechne::Plus, a!(0), a!(1)),
            "math_arithmetic_sub" => Aus::Bin(Rechne::Minus, a!(0), a!(1)),
            "math_arithmetic_mul" => Aus::Bin(Rechne::Mal, a!(0), a!(1)),
            "math_arithmetic_div" => Aus::Bin(Rechne::Durch, a!(0), a!(1)),
            "math_arithmetic_pow" => Aus::Bin(Rechne::Hoch, a!(0), a!(1)),
            "math_modulo" => Aus::Bin(Rechne::Rest, a!(0), a!(1)),
            "device_random" => Aus::Bin(Rechne::Zufall, a!(0), a!(1)),
            "math_op2" => {
                let w = self.wahl(e.first());
                let o = match klein(&w).as_str() {
                    "min" | "minimum" => Rechne::Min, "max" | "maximum" => Rechne::Max,
                    _ => { self.klage("auswahl", w); Rechne::Min }
                };
                Aus::Bin(o, a!(1), a!(2))
            }
            "math_op3" => Aus::Fkt(Fkt::Betrag, a!(0)),
            "math_constrain_value" =>
                Aus::Bin(Rechne::Min, Box::new(Aus::Bin(Rechne::Max, a!(0), a!(1))), a!(2)),
            "logic_compare_eq" => Aus::Vgl(Vergleich::Gleich, a!(0), a!(1)),
            "logic_compare_ne" => nicht!(Vergleich::Gleich),
            "logic_compare_lt" => Aus::Vgl(Vergleich::Kleiner, a!(0), a!(1)),
            "logic_compare_gt" => Aus::Vgl(Vergleich::Groesser, a!(0), a!(1)),
            "logic_compare_le" => nicht!(Vergleich::Groesser),
            "logic_compare_ge" => nicht!(Vergleich::Kleiner),
            "logic_operation_and" => Aus::Und(a!(0), a!(1)),
            "logic_operation_or" => Aus::Oder(a!(0), a!(1)),
            "logic_negate" => Aus::Nicht(a!(0)),
            "logic_boolean_true" => Aus::Fest(Wert::Wahr(true)),
            "logic_boolean_false" => Aus::Fest(Wert::Wahr(false)),
            "logic_random" => Aus::Vgl(Vergleich::Gleich, Box::new(Aus::Bin(Rechne::Zufall, zahl(0.0), zahl(1.0))), zahl(1.0)),
            "text_join" => {
                let mut t = self.eingabe(e.first());
                for i in 1..e.len() { t = Aus::Bin(Rechne::Verbinde, Box::new(t), a!(i)); }
                t
            }
            "text_length" => Aus::Laenge(a!(0)),
            "variable_to_text" => Aus::Bin(Rechne::Verbinde, a!(0), Box::new(fest_text(""))),
            "core_rgb" => Aus::Rgb(a!(0), a!(1), a!(2)),
            "device_point" => Aus::Led(a!(0), a!(1)),
            "device_get_button2" => { self.p.abfrage = true; Aus::Gedrueckt(self.mc_knopf(e.first())) }
            "device_pin_is_pressed" => { self.p.abfrage = true; Aus::Gedrueckt(self.mc_pin(e.first())) }
            "input_logo_is_pressed" if self.p.microbit => {
                self.p.abfrage = true;
                Self::merke(&mut self.p.knoepfe, "logo");
                Aus::Gedrueckt("logo".into())
            }
            "lists_length" => Aus::Lang(self.block_liste(id, e)),
            // Gezaehlt wird im Editor ab 0, in der Maschine ab 1.
            "lists_index_get" => { let l = self.block_liste(id, e); Aus::Element(l, Self::ab_eins(self.eingabe(e.get(1)))) }
            "array_removeat" => { let l = self.block_liste(id, e); Aus::Nimm(l, Self::ab_eins(self.eingabe(e.get(1)))) }
            "array_pickRandom" => Aus::Element(self.block_liste(id, e), Box::new(fest_text("random"))),
            "array_pop" => Aus::Nimm(self.block_liste(id, e), Box::new(fest_text("last"))),
            "array_shift" => Aus::Nimm(self.block_liste(id, e), zahl(1.0)),
            "array_indexof" => { let l = self.block_liste(id, e); Aus::Bin(Rechne::Minus, Box::new(Aus::Position(l, a!(1))), zahl(1.0)) }
            "device_heading" => self.mc_fuehler(6),
            "device_get_running_time" | "control_running_time" =>
                Aus::Fkt(Fkt::Runde, Box::new(Aus::Bin(Rechne::Mal, Box::new(Aus::Stoppuhr), zahl(1000.0)))),
            "device_temperature" => self.mc_fuehler(0),
            "device_get_light_level" => self.mc_fuehler(1),
            "device_get_sound_level" | "soundLevel" => self.mc_fuehler(2),
            "device_acceleration" => {
                let w = self.wahl(e.first());
                match klein(&w).as_str() {
                    "x" => self.mc_fuehler(3), "y" => self.mc_fuehler(4), "z" => self.mc_fuehler(5),
                    _ => { self.klage("auswahl", w); fest_text("") }
                }
            }
            // Ein runder Block ohne Eingaben ist eine Variable.
            "unrecognized" if e.is_empty() && b.get("category").str() == "variables" => return None,
            "unrecognized" => { self.klage("unbekannt", als_text(b)); fest_text("") }
            _ => { self.klage("fehlt", als_text(b)); fest_text("") }
        })
    }
    pub(super) fn ab_eins(a: Aus) -> Box<Aus> { Box::new(Aus::Bin(Rechne::Plus, Box::new(a), zahl(1.0))) }
    fn mc_fuehler(&mut self, i: usize) -> Aus {
        Self::merke(&mut self.p.fuehler, FUEHLER[i]);
        Aus::Fuehler(i)
    }

    /// Rumpf einer Schleife, danach zurueck zum Kopf. Gibt das Ende an.
    fn mc_rumpf(&mut self, b: &J, kopf: usize) -> usize {
        self.mc_rumpf_mit(b, kopf, None)
    }
    /// `weiter`: Diese Variable zaehlt nach jedem Durchlauf eins hoch.
    fn mc_rumpf_mit(&mut self, b: &J, kopf: usize, weiter: Option<usize>) -> usize {
        self.offen.push((matches!(self.p.ops[kopf].tu, Tu::Zaehle(_)), vec![], vec![]));
        self.folge(b.get("body").liste());
        let (zaehler, raus, fort) = self.offen.pop().unwrap();
        let hier = self.hier();
        for i in fort { self.p.ops[i].tu = Tu::Sprung(hier); }
        if let Some(v) = weiter { self.still(Tu::Var(v, *zahl(1.0), true)); }
        self.still(Tu::Zurueck(kopf));
        let ende = self.hier();
        for i in raus { self.p.ops[i].tu = Tu::Raus(zaehler, ende); }
        ende
    }

    pub(super) fn mc_anweisung(&mut self, b: &J) {
        self.zeile = b.get("line").zahl(0.0) as u32;
        let e = eingaben(b);
        macro_rules! a { ($i:expr) => { self.eingabe(e.get($i)) } }
        let ms = |s: &mut Self, i: usize, sonst: f64| if e.len() > i { s.eingabe(e.get(i)) } else { *zahl(sonst) };
        let id = b.get("id").str();
        let tu = match id {
            "device_show_number" => { let z = a!(0); Tu::Schrift(z, ms(self, 1, 150.0), true) }
            "device_print_message" => { let z = a!(0); Tu::Schrift(z, ms(self, 1, 150.0), false) }
            "device_show_leds" => {
                let w = self.wahl(e.first());
                let p: Vec<char> = w.chars().filter(|c| "#.".contains(*c)).collect();
                if p.len() != 25 { self.klage("matrix", w); return; }
                Tu::Bild(p.iter().fold(0, |m, c| m << 1 | (*c == '#') as u32), *zahl(400.0))
            }
            "basic_show_icon" | "basic_show_arrow" => {
                let w = self.wahl(e.first());
                let m = if id == "basic_show_icon" { symbol(&w) } else { pfeil(&w) };
                let Some(m) = m else { self.klage("symbol", w); return };
                Tu::Bild(m, ms(self, 1, 600.0))
            }
            "device_clear_display" => Tu::LedLeer,
            "device_plot" => { let x = a!(0); Tu::LedSetze(x, a!(1), Schalte::An) }
            "device_unplot" => { let x = a!(0); Tu::LedSetze(x, a!(1), Schalte::Aus) }
            "device_led_toggle" => { let x = a!(0); Tu::LedSetze(x, a!(1), Schalte::Um) }
            "device_plot_brightness" => { let x = a!(0); let y = a!(1); let h = a!(2); Tu::LedSetze(x, y, Schalte::Hell(h)) }
            "device_plot_bar_graph" => { let w = a!(0); Tu::Balken(w, a!(1)) }
            "device_set_brightness" => Tu::LedHell(a!(0)),
            "device_pause" => { let m = a!(0); Tu::Warte(sekunden(m)) }
            "pxt_pause_until" => Tu::WarteBis(a!(0)),
            "device_set_led_color" => { let f = self.mc_farbe(e.first()); Tu::Leuchte(vec![f], *zahl(100.0)) }
            "device_set_led_colors" => {
                let f = (0..3).map(|i| self.mc_farbe(e.get(i))).collect();
                Tu::Leuchte(f, ms(self, 3, 100.0))
            }
            "device_turn_rgb_led_off" => Tu::Leuchte(vec![fest_text("#000000")], *zahl(100.0)),
            "device_ring" => Tu::Ton(a!(0)),
            "music_stop_all_sounds" => Tu::TonAus,
            "music_playable_play" => {
                let n = e.first().map(|x| x.get("nested")).filter(|n| n.get("id").str() == "music_string_playable");
                let Some(n) = n else {
                    let t = e.first().map(|x| als_text(x.get("nested"))).unwrap_or_default();
                    self.klage("klang", t);
                    return;
                };
                let i = eingaben(n);
                let w = self.wahl(i.first());
                let mut t = vec![];
                for x in w.split_whitespace() {
                    match ton(x) { Some(h) => t.push(h), None => { self.klage("klang", x.into()); return; } }
                }
                let tempo = self.eingabe(i.get(1));
                let wie = klein(&self.wahl(e.get(1)));
                let wie = if enthaelt(&wie, &["schleife", "wiederhol", "loop"]) { Spiele::Immer }
                    else if enthaelt(&wie, &["hintergrund", "background"]) { Spiele::Nebenher } else { Spiele::BisZumEnde };
                Tu::Melodie(t, tempo, wie)
            }
            "variables_set" | "variables_change" => {
                let n = self.wahl(e.first());
                if let Some(l) = self.liste(&n) {
                    let leer = e.get(1).is_some_and(|x| matches!(x.get("nested").get("id").str(), "lists_create_empty" | "lists_create_with"));
                    if !leer { self.klage("fehlt", als_text(b)); }
                    self.op(Tu::Leere(l));
                    let was: Vec<Aus> = e.get(1).map(|x| eingaben(x.get("nested"))).unwrap_or_default().iter().map(|x| self.eingabe(Some(x))).collect();
                    for a in was { self.still(Tu::Dazu(l, a)); }
                    return;
                }
                let v = self.var(&n);
                self.gesetzt[v] = true;
                Tu::Var(v, a!(1), id == "variables_change")
            }
            "controls_repeat_ext" => {
                let n = a!(0);
                self.still(Tu::Wiederhole(n));
                let kopf = self.op(Tu::Zaehle(0));
                let ende = self.mc_rumpf(b, kopf);
                self.p.ops[kopf].tu = Tu::Zaehle(ende);
                return;
            }
            "device_while" => {
                let c = Aus::Nicht(Box::new(a!(0)));
                let kopf = self.op(Tu::Bis(c.clone(), 0));
                let ende = self.mc_rumpf(b, kopf);
                self.p.ops[kopf].tu = Tu::Bis(c, ende);
                return;
            }
            "pxt_controls_for" => {
                let n = self.wahl(e.first());
                let v = self.var(&n);
                self.gesetzt[v] = true;
                let g = a!(1);
                self.still(Tu::Var(v, *zahl(0.0), false));
                let kopf = self.op(Tu::Fuer(v, g.clone(), 0));
                let ende = self.mc_rumpf_mit(b, kopf, Some(v));
                self.p.ops[kopf].tu = Tu::Fuer(v, g, ende);
                return;
            }
            "pxt_controls_for_of" => {
                let n = self.wahl(e.first());
                let v = self.var(&n);
                self.gesetzt[v] = true;
                let l = self.block_liste(id, &e);
                let k = self.var(&format!("\0{}", self.zeile));
                self.stumm.push(k);
                self.still(Tu::Var(k, *zahl(1.0), false));
                let g = Aus::Lang(l);
                let kopf = self.op(Tu::Fuer(k, g.clone(), 0));
                self.still(Tu::Var(v, Aus::Element(l, Box::new(Aus::Var(k))), false));
                let ende = self.mc_rumpf_mit(b, kopf, Some(k));
                self.p.ops[kopf].tu = Tu::Fuer(k, g, ende);
                return;
            }
            "break_keyword" | "continue_keyword" => {
                let i = self.op(Tu::Ende);
                match self.offen.last_mut() {
                    Some(o) => if id == "break_keyword" { o.1.push(i) } else { o.2.push(i) },
                    None => self.klage("schleifelos", als_text(b)),
                }
                return;
            }
            "array_push" => { let l = self.block_liste(id, &e); Tu::Dazu(l, a!(1)) }
            "array_insertAt" => { let l = self.block_liste(id, &e); let n = *Self::ab_eins(a!(1)); Tu::Fuege(l, n, a!(2)) }
            "lists_index_set" => { let l = self.block_liste(id, &e); let n = *Self::ab_eins(a!(1)); Tu::Ersetze(l, n, a!(2)) }
            "array_removeat_statement" => { let l = self.block_liste(id, &e); Tu::Streiche(l, *Self::ab_eins(a!(1))) }
            "array_pop_statement" => Tu::Streiche(self.block_liste(id, &e), fest_text("last")),
            "array_shift_statement" => Tu::Streiche(self.block_liste(id, &e), *zahl(1.0)),
            "array_reverse" => Tu::Kehre(self.block_liste(id, &e)),
            "function_call" => {
                let sig = signatur(b, true).replace(" %", "");
                match self.procs.iter().find(|p| p.sig == sig).map(|p| p.nr) {
                    Some(nr) => Tu::Rufe(nr, e.iter().map(|x| self.eingabe(Some(x))).collect()),
                    None => { self.klage("fehlt", als_text(b)); return; }
                }
            }
            "controls_if" => { let c = a!(0); self.falls(b, c); return; }
            "scratchblocks:end" => { self.klage("ende", als_text(b)); return; }
            "unrecognized" => {
                let t = als_text(b);
                let k = klein(&t);
                let art = if ["ansonsten wenn", "sonst wenn", "sonst falls", "else if"].iter().any(|x| k.starts_with(x)) { "sonstwenn" } else { "unbekannt" };
                self.klage(art, t);
                return;
            }
            _ => { self.klage("fehlt", als_text(b)); return; }
        };
        self.op(tu);
    }

    /// Alle Skripte: Jeder Ereignisblock umschliesst seines.
    pub(super) fn mc_programm(&mut self, baum: &[J]) {
        let hat_kopf = baum.iter().any(Self::ist_kopf);
        if !hat_kopf && !baum.is_empty() {
            let start = self.hier();
            self.folge(baum);
            self.still(Tu::Ende);
            self.p.skripte.push(Skript { figur: 0, kopf: Kopf::Flagge, start });
            return;
        }
        self.procs.clear();
        for b in baum.iter().filter(|b| b.get("id").str() == "function_definition") {
            self.zeile = b.get("line").zahl(0.0) as u32;
            let sig = signatur(b, true).replace(" %", "");
            if self.procs.iter().any(|p| p.sig == sig) { self.klage("doppelt", als_text(b)); }
            let params = eingaben(b).iter().map(|e| if e.get("nested").ist_null() { e.get("value").str().to_string() } else { worte(e.get("nested")) }).collect();
            let nr = self.p.prozeduren.len();
            self.p.prozeduren.push(0);
            self.procs.push(Proz { sig, params, nr });
        }
        let mut proz = 0;
        for b in baum {
            if b.get("id").str() == "function_definition" {
                self.p.prozeduren[self.procs[proz].nr] = self.hier();
                self.params = self.procs[proz].params.clone();
                proz += 1;
                self.folge(b.get("body").liste());
                self.params.clear();
                self.still(Tu::Ende);
                continue;
            }
            self.zeile = b.get("line").zahl(0.0) as u32;
            let start = self.hier();
            let e = eingaben(b);
            let id = b.get("id").str();
            let kopf = match id {
                "pxt-on-start" => Kopf::Flagge,
                "device_forever" | "every_interval" => Kopf::Dauer,
                "device_button_event" => Kopf::Druck(self.mc_knopf(e.first())),
                "device_pin_event" => Kopf::Druck(self.mc_pin(e.first())),
                "input_logo_event" if self.p.microbit => {
                    let w = self.wahl(e.first());
                    if !matches!(klein(&w).as_str(), "gedrückt" | "pressed") { self.klage("logo", w); }
                    Self::merke(&mut self.p.knoepfe, "logo");
                    Kopf::Druck("logo".into())
                }
                "device_gesture_event" => {
                    let w = self.wahl(e.first());
                    let Some(g) = geste(&w) else { self.klage("geste", w); continue };
                    Self::merke(&mut self.p.gesten, g);
                    Kopf::Geste(g.into())
                }
                _ if Self::ist_kopf(b) => { self.klage("fehlt", als_text(b)); continue; }
                // Lose Bloecke liegen neben dem Programm und laufen nicht,
                // geprueft werden sie trotzdem.
                _ => { self.p.lose += 1; self.anweisung(b); self.still(Tu::Ende); continue; }
            };
            if kopf == Kopf::Dauer {
                let alle = if id == "every_interval" { Some(self.eingabe(e.first())) } else { None };
                let kopf = self.op(Tu::Immer);
                if alle.is_some() { self.still(Tu::Taktbeginn); }
                self.folge(b.get("body").liste());
                if let Some(m) = alle { self.still(Tu::Taktende(sekunden(m))); }
                self.still(Tu::ZurueckBild(kopf));
            } else {
                self.op(Tu::Sprung(start + 1));
                self.folge(b.get("body").liste());
                self.still(Tu::Ende);
            }
            self.p.skripte.push(Skript { figur: 0, kopf, start });
        }
    }
}
