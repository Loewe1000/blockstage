//! Die Bloecke des Jugendwettbewerbs Informatik: Roboter im Gitter und
//! Schildkroete. Schleifen, Bedingungen und Rechnen sind Standardbloecke von
//! Blockly und heissen wie bei MakeCode; dorthin geht, was hier nicht steht.

use super::*;
use crate::feld::{Sinn, Zug};

/// So lange dauert eine Bewegung bei vollem Tempo.
const SCHRITT: f64 = 0.33;
const STRICH: f64 = 0.07;

fn glatt(s: &str) -> String { klein(s).split_whitespace().collect::<Vec<_>>().join(" ") }

fn zug(id: &str) -> Option<Zug> {
    Some(match id {
        "east" => Zug::Ost, "south" => Zug::Sued, "west" => Zug::West, "north" => Zug::Nord,
        "forward" => Zug::Vor, "backwards" => Zug::Zurueck, "left" => Zug::Links, "right" => Zug::Rechts,
        "turnAround" => Zug::Um, "withdrawObject" => Zug::Nimm, "dropObject" => Zug::Lege, "pushObject" => Zug::Schiebe,
        _ => return None,
    })
}
fn sinn(id: &str) -> Option<Sinn> {
    Some(match id {
        "obstacleInFront" => Sinn::HindernisVorn, "pushableInFront" => Sinn::KisteVorn,
        "obstacleEast" => Sinn::Hindernis(0), "obstacleSouth" => Sinn::Hindernis(1),
        "obstacleWest" => Sinn::Hindernis(2), "obstacleNorth" => Sinn::Hindernis(3),
        "gridEdgeEast" => Sinn::RandOst, "gridEdgeWest" => Sinn::RandWest,
        "onContainer" => Sinn::AufKiste, "onObject" => Sinn::AufObjekt, "onNumber" => Sinn::AufZahl,
        "onWritable" => Sinn::AufTafel, "onGoal" => Sinn::AufZiel, "readNumber" => Sinn::Zahl,
        _ => return None,
    })
}
/// Beim Wettbewerb heisst derselbe Befehl von Aufgabe zu Aufgabe anders. Diese
/// Muster sind eindeutig; alles andere sagt `commands`.
fn deute(t: &str) -> Option<&'static str> {
    let w = |a: &str, e: &str| t.starts_with(a) && t.ends_with(e) && t.len() > a.len() + e.len();
    if w("hebe ", " auf") || w("sammle ", " ein") || w("nimm ", "") || t.ends_with(" einsammeln") || t.ends_with(" aufheben") { return Some("withdrawObject"); }
    if w("lege ", " ab") || t.ends_with(" ablegen") { return Some("dropObject"); }
    if w("schiebe ", "") { return Some("pushObject"); }
    if matches!(t, "auf ziel" | "auf dem ziel" | "am ziel") { return Some("onGoal"); }
    None
}

impl Bauer<'_> {
    /// Die Kennung eines Blocks, auch wenn seine Aufgabe ihn anders nennt.
    fn jw_id(&self, b: &J) -> String {
        let id = b.get("id").str();
        let t = glatt(&als_text(b));
        if let Some((_, i)) = self.befehle.iter().find(|x| x.0 == t) { return i.clone(); }
        if id == "unrecognized" && self.p.feld.is_some() { if let Some(i) = deute(&t) { return i.into(); } }
        id.into()
    }

    pub(super) fn jw_ausdruck(&mut self, b: &J, e: &[&J]) -> Option<Aus> {
        let id = self.jw_id(b);
        if let Some(s) = sinn(&id) {
            if self.p.feld.is_some() { return Some(Aus::Welt(s)); }
            self.klage("nurfeld", als_text(b));
            return Some(fest_text(""));
        }
        if id == "unrecognized" && e.is_empty() {
            match glatt(&worte(b)).as_str() {
                "wahr" => return Some(Aus::Fest(Wert::Wahr(true))),
                "falsch" => return Some(Aus::Fest(Wert::Wahr(false))),
                _ => {}
            }
            // Was keine Variable sein kann, soll wohl ein Fuehler sein.
            if b.get("category").str() != "variables" { self.klage("fuehler", als_text(b)); return Some(fest_text("")); }
            return None;
        }
        if id == "math_number_property" {
            let w = self.wahl(e.get(1));
            let x = Box::new(self.eingabe(e.first()));
            let null = || Box::new(Aus::Fest(Wert::Zahl(0.0)));
            let halb = |x| Box::new(Aus::Bin(Rechne::Mod, x, Box::new(Aus::Fest(Wert::Zahl(2.0)))));
            return Some(match klein(&w).as_str() {
                "gerade" => Aus::Vgl(Vergleich::Gleich, halb(x), null()),
                "ungerade" => Aus::Vgl(Vergleich::Gleich, halb(x), Box::new(Aus::Fest(Wert::Zahl(1.0)))),
                "positiv" => Aus::Vgl(Vergleich::Groesser, x, null()),
                "negativ" => Aus::Vgl(Vergleich::Kleiner, x, null()),
                _ => { self.klage("auswahl", w); fest_text("") }
            });
        }
        self.mc_ausdruck(b, &id, e)
    }

    fn mal(a: Aus, z: f64) -> Aus { if z == 1.0 { a } else { Aus::Bin(Rechne::Mal, Box::new(a), Box::new(Aus::Fest(Wert::Zahl(z)))) } }

    pub(super) fn jw_anweisung(&mut self, b: &J) {
        self.zeile = b.get("line").zahl(0.0) as u32;
        let e = eingaben(b);
        let id = self.jw_id(b);
        macro_rules! a { ($i:expr) => { self.eingabe(e.get($i)) } }
        let kroete = self.p.feld.is_none();
        if let (Some(z), false) = (zug(&id), kroete) {
            if matches!(z, Zug::Nimm | Zug::Lege) { self.p.tasche = true; }
            self.op(Tu::Robo(z));
            self.still(Tu::Warte(Aus::Fest(Wert::Zahl(SCHRITT))));
            return;
        }
        let weit = self.p.schritt;
        let tu = match id.as_str() {
            "writeNumber" if !kroete => Tu::Schreibe(a!(0)),
            "forward" if kroete => Tu::Gehe(Aus::Fest(Wert::Zahl(weit))),
            "moveamountvalue" if kroete => Tu::Gehe(Self::mal(a!(0), weit)),
            "movebackamountvalue" if kroete => Tu::Gehe(Self::mal(a!(0), -weit)),
            "turnright" | "right" if kroete => Tu::Drehe(Aus::Fest(Wert::Zahl(90.0)), 1.0),
            "turnleft" | "left" if kroete => Tu::Drehe(Aus::Fest(Wert::Zahl(90.0)), -1.0),
            "turnrightamount" | "turnrightamountvalue" | "turnrightamountvalue_noround" if kroete => Tu::Drehe(a!(0), 1.0),
            // "drehe (Grad)" zaehlt dort gegen den Uhrzeigersinn.
            "turnleftamount" | "turnleftamountvalue" | "turnleftamountvalue_noround" | "turn" if kroete => Tu::Drehe(a!(0), -1.0),
            "turneitheramount" | "turneitheramountvalue" if kroete => {
                let w = self.wahl(e.get(1));
                let v = if klein(&w).starts_with("rechts") { 1.0 } else if klein(&w).starts_with("links") { -1.0 } else { self.klage("auswahl", w); 1.0 };
                Tu::Drehe(a!(0), v)
            }
            "penup" if kroete => Tu::Stift(false),
            "pendown" if kroete => Tu::Stift(true),
            "colourvalue" if kroete => Tu::StiftFarbe(self.mc_farbe(e.first())),
            "math_change" => {
                let n = self.wahl(e.first());
                let v = self.var(&n);
                self.gesetzt[v] = true;
                Tu::Var(v, a!(1), true)
            }
            "controls_whileUntil" => {
                let w = self.wahl(e.first());
                let c = a!(1);
                let c = match klein(&w).as_str() {
                    "bis" | "until" => c,
                    "solange" | "while" => Aus::Nicht(Box::new(c)),
                    _ => { self.klage("auswahl", w); c }
                };
                let kopf = self.op(Tu::Bis(c.clone(), 0));
                self.folge(b.get("body").liste());
                self.still(Tu::Zurueck(kopf));
                let ende = self.hier();
                self.p.ops[kopf].tu = Tu::Bis(c, ende);
                return;
            }
            "controls_for" => {
                // Von, bis und Schrittweite duerfen fest sein, das genuegt dem
                // Wettbewerb; gerechnet wird trotzdem in jedem Durchlauf neu.
                let n = self.wahl(e.first());
                let v = self.var(&n);
                self.gesetzt[v] = true;
                let (von, bis, um) = (a!(1), a!(2), a!(3));
                self.still(Tu::Var(v, von, false));
                let kopf = self.op(Tu::Zaehlt { v, bis: bis.clone(), um: um.clone(), davor: false, ende: 0 });
                self.folge(b.get("body").liste());
                self.still(Tu::Weiter(v));
                self.still(Tu::Zurueck(kopf));
                let ende = self.hier();
                self.p.ops[kopf].tu = Tu::Zaehlt { v, bis, um, davor: false, ende };
                return;
            }
            "procedures_defnoreturn" => { self.klage("defort", als_text(b)); return; }
            "robot_start" | "turtle_start" | "program_start" => { self.klage("start", als_text(b)); return; }
            "controls_if" | "controls_repeat_ext" | "variables_set" | "scratchblocks:end" => { self.mc_anweisung(b); return; }
            "unrecognized" => {
                let t = als_text(b);
                if let Some(nr) = self.procs.iter().find(|p| p.sig == glatt(&t)).map(|p| p.nr) { Tu::Rufe(nr, vec![]) } else {
                    let k = glatt(&t);
                    let art = if k.starts_with("sonst falls") { "sonstwenn" }
                        else if k.starts_with("setze farbe rgb") { "rgb" }
                        else if k.starts_with("wiederhole solange") || k.starts_with("wiederhole bis") { "solange" }
                        else { "unbekannt" };
                    self.klage(art, t);
                    return;
                }
            }
            i if zug(i).is_some() || i == "writeNumber" => { self.klage("nurfeld", als_text(b)); return; }
            _ => {
                let kr = b.get("category").str() == "schildkroete" && !kroete && !matches!(id.as_str(), "row" | "col");
                self.klage(if kr { "nurkroete" } else { "fehlt" }, als_text(b));
                return;
            }
        };
        let zeigt = matches!(tu, Tu::Gehe(_) | Tu::Drehe(..) | Tu::Schreibe(_));
        self.op(tu);
        if zeigt { self.still(Tu::Warte(Aus::Fest(Wert::Zahl(if kroete { STRICH } else { SCHRITT })))); }
    }

    /// Ein Programm und daneben beliebig viele »um …«.
    pub(super) fn jw_programm(&mut self, baum: &[J]) {
        let ist_def = |b: &J| b.get("id").str() == "procedures_defnoreturn";
        self.procs.clear();
        for b in baum.iter().filter(|b| ist_def(b)) {
            self.zeile = b.get("line").zahl(0.0) as u32;
            let sig = eingaben(b).first().map(|e| {
                let n = e.get("nested");
                glatt(&if n.ist_null() { e.get("value").str().to_string() } else { worte(n) })
            }).unwrap_or_default();
            if self.procs.iter().any(|p| p.sig == sig) { self.klage("doppelt", als_text(b)); }
            let nr = self.p.prozeduren.len();
            self.p.prozeduren.push(0);
            self.procs.push(Proz { sig, params: vec![], nr });
        }
        for (nr, b) in baum.iter().filter(|b| ist_def(b)).enumerate() {
            self.p.prozeduren[nr] = self.hier();
            self.folge(b.get("body").liste());
            self.still(Tu::Ende);
        }
        let start = self.hier();
        let mut erster = true;
        for b in baum.iter().filter(|b| !ist_def(b)) {
            if std::mem::take(&mut erster) && Self::ist_kopf(b) {
                self.zeile = b.get("line").zahl(0.0) as u32;
                self.op(Tu::Sprung(start + 1));
            } else {
                self.anweisung(b);
            }
        }
        self.still(Tu::Ende);
        self.p.skripte.push(Skript { figur: 0, kopf: Kopf::Flagge, start });
    }
}
