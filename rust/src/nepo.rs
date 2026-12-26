//! Die Bloecke von Open Roberta (NEPO) fuer den Calliope mini.
//!
//! Der Baum ist anders gebaut als bei den uebrigen: Ein Block hat Zeilen mit
//! Feldern, und Bloecke tragen keine Nummer. Gezaehlt wird darum hier, von oben
//! nach unten, wie die Umrisse im Bild. Es gibt ein Programm ab "Start" und
//! keine Ereignisse; Tasten und Bewegungen fragt es ab.

use super::*;

fn zahl(z: f64) -> Box<Aus> { Box::new(Aus::Fest(Wert::Zahl(z))) }

/// Eingesteckte Bloecke der Reihe nach; ein leerer Platz ist `J::Null`.
fn steckt(b: &J) -> Vec<&J> {
    let mut o = vec![];
    for z in b.get("rows").liste() {
        o.extend(z.get("fields").liste().iter().filter(|f| f.get("kind").str() == "inline_value").map(|f| f.get("value")));
        if z.get("kind").str() == "value" { o.push(z.get("value")); }
    }
    o
}
/// Ausgewaehltes und Eingetipptes der Reihe nach.
fn felder(b: &J) -> Vec<&str> {
    b.get("rows").liste().iter().flat_map(|z| z.get("fields").liste())
        .filter(|f| matches!(f.get("kind").str(), "dropdown" | "input" | "image" | "colour")).map(|f| f.get("value").str()).collect()
}
fn ruempfe(b: &J) -> Vec<&[J]> {
    b.get("rows").liste().iter().filter(|z| z.get("kind").str() == "statement").map(|z| z.get("body").liste()).collect()
}
fn np_text(b: &J) -> String {
    let mut w = vec![];
    for z in b.get("rows").liste() {
        if z.get("kind").str() == "statement" { break; }
        for f in z.get("fields").liste() {
            match f.get("kind").str() {
                "inline_value" => w.push(np_text(f.get("value"))),
                "text" | "dropdown" | "input" | "image" | "colour" => w.push(f.get("value").str().trim().into()),
                _ => {}
            }
        }
        if z.get("kind").str() == "value" { w.push(np_text(z.get("value"))); }
    }
    w.retain(|x| !x.is_empty());
    w.join(" ")
}
fn lage(s: &str) -> Option<&'static str> {
    Some(match klein(s).as_str() {
        "geschüttelt" => "shake", "aufrecht" => "up", "kopfüber" => "down",
        "auf der vorderseite" => "facedown", "auf der rückseite" => "faceup", "frei fallend" => "fall",
        _ => return None,
    })
}
/// Ein Bild ist als Wert ein Text aus 25 Zeichen, zeilenweise.
fn bildtext(m: u32) -> Aus { fest_text(&(0..25).map(|x| if m >> (24 - x) & 1 == 1 { '#' } else { '.' }).collect::<String>()) }

impl Bauer<'_> {
    fn np_eingabe(&mut self, b: Option<&&J>) -> Aus {
        match b {
            Some(b) if !b.ist_null() => self.np_ausdruck(b),
            _ => { self.klage("leer", String::new()); fest_text("") }
        }
    }
    fn np_lies(&mut self, n: &str) -> Aus {
        let v = self.var(n);
        self.gelesen.push((v, self.figur, self.zeile));
        Aus::Var(v)
    }
    fn np_fuehler(&mut self, i: usize) -> Aus {
        Self::merke(&mut self.p.fuehler, FUEHLER[i]);
        Aus::Fuehler(i)
    }

    fn np_ausdruck(&mut self, b: &J) -> Aus {
        let (e, w) = (steckt(b), felder(b));
        let w0 = w.first().copied().unwrap_or("").trim();
        macro_rules! a { ($i:expr) => { Box::new(self.np_eingabe(e.get($i))) } }
        macro_rules! nicht { ($v:expr) => { Aus::Nicht(Box::new(Aus::Vgl($v, a!(0), a!(1)))) } }
        match b.get("id").str() {
            "math_number" => Aus::Fest(Wert::Zahl(w0.replace(',', ".").parse().unwrap_or(0.0))),
            "text" => fest_text(w.first().unwrap_or(&"")),
            "logic_boolean" => Aus::Fest(Wert::Wahr(matches!(w0, "wahr" | "true"))),
            "mbedColour_picker" => fest_text(w0),
            "variables_get" => match self.liste(w0) { Some(l) => Aus::Ganz(l), None => self.np_lies(w0) },
            "robLists_length" => match self.np_liste(b, e.first()) { Some(l) => Aus::Lang(l), None => fest_text("") },
            "robLists_isEmpty" => match self.np_liste(b, e.first()) {
                Some(l) => Aus::Vgl(Vergleich::Gleich, Box::new(Aus::Lang(l)), zahl(0.0)),
                None => fest_text(""),
            },
            "robLists_indexOf" => {
                let Some(l) = self.np_liste(b, e.first()) else { return fest_text("") };
                let was = a!(1);
                let k = klein(w0);
                let p = if k.contains("letzt") || k.contains("last") { Aus::Letzte(l, was) } else { Aus::Position(l, was) };
                Aus::Bin(Rechne::Minus, Box::new(p), zahl(1.0))
            }
            "robLists_getIndex" => {
                let Some(l) = self.np_liste(b, e.first()) else { return fest_text("") };
                let n = Box::new(self.np_stelle(l, w.get(1), e.get(1)));
                if matches!(w0, "nimm" | "get") { Aus::Element(l, n) } else { Aus::Nimm(l, n) }
            }
            "math_arithmetic" => {
                let (x, y) = (a!(0), a!(1));
                let text = |a: &Aus| matches!(a, Aus::Fest(Wert::Text(_)) | Aus::Bin(Rechne::Verbinde, ..));
                let o = match w0 {
                    "+" if text(&x) || text(&y) => Rechne::Verbinde,
                    "+" => Rechne::Plus, "-" | "−" => Rechne::Minus, "×" | "*" => Rechne::Mal, "÷" | "/" => Rechne::Durch, "^" => Rechne::Hoch,
                    _ => { self.klage("auswahl", w0.into()); Rechne::Plus }
                };
                Aus::Bin(o, x, y)
            }
            "math_random_int" => Aus::Bin(Rechne::Zufall, a!(0), a!(1)),
            "logic_compare" => match w0 {
                "=" => Aus::Vgl(Vergleich::Gleich, a!(0), a!(1)),
                "<" => Aus::Vgl(Vergleich::Kleiner, a!(0), a!(1)),
                ">" => Aus::Vgl(Vergleich::Groesser, a!(0), a!(1)),
                "≠" => nicht!(Vergleich::Gleich),
                "≤" => nicht!(Vergleich::Groesser),
                "≥" => nicht!(Vergleich::Kleiner),
                _ => { self.klage("auswahl", w0.into()); fest_text("") }
            },
            "logic_operation" => if matches!(w0, "oder" | "or") { Aus::Oder(a!(0), a!(1)) } else { Aus::Und(a!(0), a!(1)) },
            "logic_negate" => Aus::Nicht(a!(0)),
            "mbedImage_get_image" => match makecode::symbol(w0) {
                Some(m) => bildtext(m),
                None => { self.klage("symbol", w0.into()); fest_text("") }
            },
            "mbedImage_image" => {
                let t: String = b.get("rows").liste().iter().flat_map(|z| z.get("fields").liste())
                    .flat_map(|f| f.get("rows").liste()).map(|z| z.str()).collect();
                fest_text(&t)
            }
            "robSensors_key_getSample" => {
                let k = klein(w0).replace('+', "");
                if !matches!(k.as_str(), "a" | "b" | "ab") { self.klage("knopf", w0.into()); }
                for t in ["a", "b"] { if k.contains(t) { self.merke_taste(t.into()); } }
                Self::merke(&mut self.p.knoepfe, &k);
                self.p.abfrage = true;
                Aus::Gedrueckt(k)
            }
            "robSensors_pintouch_getSample" => {
                let k = format!("p{w0}");
                if !matches!(w0, "0" | "1" | "2" | "3") { self.klage("knopf", w0.into()); }
                Self::merke(&mut self.p.knoepfe, &k);
                self.p.abfrage = true;
                Aus::Gedrueckt(k)
            }
            "robSensors_gesture_getSample" => {
                let Some(g) = lage(w0) else { self.klage("geste", w0.into()); return fest_text("") };
                Self::merke(&mut self.p.gesten, g);
                self.p.abfrage = true;
                Aus::Lage(g.into())
            }
            "robSensors_timer_getSample" => Aus::Fkt(Fkt::Runde, Box::new(Aus::Bin(Rechne::Mal, Box::new(Aus::Stoppuhr), zahl(1000.0)))),
            "robSensors_temperature_getSample" => self.np_fuehler(0),
            "robSensors_light_getSample" => self.np_fuehler(1),
            "robSensors_sound_getSample" => self.np_fuehler(2),
            "robSensors_compass_getSample" => self.np_fuehler(6),
            "robSensors_accelerometer_getSample" => match klein(w.last().unwrap_or(&"").trim()).as_str() {
                "x" => self.np_fuehler(3), "y" => self.np_fuehler(4), "z" => self.np_fuehler(5),
                _ => {
                    let mut q = |i| { let f = self.np_fuehler(i); Box::new(Aus::Bin(Rechne::Mal, Box::new(f.clone()), Box::new(f))) };
                    let (x, y, z) = (q(3), q(4), q(5));
                    let s = Aus::Bin(Rechne::Plus, Box::new(Aus::Bin(Rechne::Plus, x, y)), z);
                    Aus::Fkt(Fkt::Runde, Box::new(Aus::Fkt(Fkt::Wurzel, Box::new(s))))
                }
            },
            _ => { self.klage("fehlt", np_text(b)); fest_text("") }
        }
    }

    /// Die Liste in einem Steckplatz: Dort muss eine Variable stecken.
    fn np_liste(&mut self, b: &J, e: Option<&&J>) -> Option<usize> {
        let l = e.filter(|x| x.get("id").str() == "variables_get").and_then(|x| self.liste(felder(x).first().unwrap_or(&"").trim()));
        if l.is_none() {
            if e.is_none_or(|x| x.ist_null()) { self.klage("leer", String::new()); } else { self.klage("listenplatz", np_text(b)); }
        }
        l
    }
    /// Die Stelle, von 1 an gezaehlt. Open Roberta zaehlt ab 0, auch von hinten.
    fn np_stelle(&mut self, l: usize, wo: Option<&&str>, n: Option<&&J>) -> Aus {
        match klein(wo.unwrap_or(&"").trim()).as_str() {
            "erstes" | "first" => *zahl(1.0),
            "letztes" | "last" => fest_text("last"),
            "#tes von hinten" | "# from end" => { let n = self.np_eingabe(n); Aus::Bin(Rechne::Minus, Box::new(Aus::Lang(l)), Box::new(n)) }
            _ => { let n = self.np_eingabe(n); *Self::ab_eins(n) }
        }
    }
    /// Einer Liste etwas zuweisen: einzelne Elemente, lauter gleiche oder eine
    /// andere Liste.
    fn np_belege(&mut self, l: usize, b: &J, x: Option<&&J>) {
        let Some(x) = x.filter(|x| !x.ist_null()) else {
            // Eine Liste darf man leer anlegen.
            if b.get("id").str() == "robGlobalVariables_declare" { self.op(Tu::Leere(l)); return; }
            self.klage("leer", String::new()); return;
        };
        let e = steckt(x);
        match x.get("id").str() {
            "robLists_create_with" => {
                self.op(Tu::Leere(l));
                for y in e.iter().filter(|y| !y.ist_null()) { let a = self.np_ausdruck(y); self.still(Tu::Dazu(l, a)); }
            }
            "robLists_repeat" => { let (a, n) = (self.np_eingabe(e.first()), self.np_eingabe(e.get(1))); self.op(Tu::Fuelle(l, a, n)); }
            _ => if let Some(von) = self.np_liste(b, Some(x)) { self.op(Tu::Kopiere(l, von)); }
        }
    }
    /// Jede Variable, die eine Liste ist. Erst danach heisst ein Name etwas.
    fn np_finde_listen(&mut self, l: &[J]) {
        for b in l {
            let w = felder(b);
            let art = w.get(1).copied().unwrap_or("").trim();
            let neu = match b.get("id").str() {
                "robGlobalVariables_declare" => art.starts_with("Liste ") || art.starts_with("List "),
                "variables_set" => steckt(b).first().is_some_and(|x| matches!(x.get("id").str(), "robLists_create_with" | "robLists_repeat")),
                _ => false,
            };
            let n = w.first().copied().unwrap_or("").trim();
            if neu && self.liste(n).is_none() {
                if ["Bild", "Farbe", "Image", "Colour"].iter().any(|t| art.ends_with(t)) { self.stumme_listen.push(self.p.listen.len()); }
                self.p.listen.push((n.into(), vec![], false));
            }
            for r in ruempfe(b) { self.np_finde_listen(r); }
        }
    }

    fn np_folge(&mut self, l: &[J]) { for b in l { self.np_anweisung(b); } }

    fn np_anweisung(&mut self, b: &J) {
        self.gezaehlt += 1;
        self.zeile = self.gezaehlt;
        let (e, w, r) = (steckt(b), felder(b), ruempfe(b));
        let w0 = w.first().copied().unwrap_or("").trim();
        let rumpf = r.first().copied().unwrap_or(&[]);
        macro_rules! a { ($i:expr) => { self.np_eingabe(e.get($i)) } }
        let id = b.get("id").str();
        let tu = match id {
            "robControls_start" => {
                let hier = self.hier();
                self.op(Tu::Sprung(hier + 1));
                self.np_folge(rumpf);
                return;
            }
            "robGlobalVariables_declare" | "variables_set" => {
                if let Some(l) = self.liste(w0) { self.np_belege(l, b, e.first()); return; }
                let v = self.var(w0);
                self.gesetzt[v] = true;
                // Bilder und Farben sind als Text nichts, was man lesen wollte.
                if id != "variables_set" && w.get(1).is_some_and(|t| matches!(t.trim(), "Bild" | "Farbe" | "Image" | "Colour")) { self.stumm.push(v); }
                Tu::Var(v, a!(0), false)
            }
            "robMath_change" => {
                let ziel = e.first().filter(|x| x.get("id").str() == "variables_get").map(|x| felder(x)[0].trim().to_string());
                let Some(n) = ziel else { self.klage("auswahl-block", np_text(b)); return };
                self.np_lies(&n);
                let v = self.var(&n);
                Tu::Var(v, a!(1), true)
            }
            "mbedActions_display_text" => if matches!(w0, "Zeichen" | "character") { Tu::Zeichen(a!(0)) } else { Tu::Lauftext(a!(0)) },
            "mbedActions_display_image" => {
                if matches!(w0, "Animation" | "animation") {
                    let l = e.first().filter(|x| x.get("id").str() == "robLists_create_with");
                    let Some(l) = l else {
                        let Some(l) = self.np_liste(b, e.first()) else { return };
                        let k = self.var(&format!("\u{0}{}", self.zeile));
                        self.stumm.push(k);
                        self.gesetzt[k] = true;
                        self.op(Tu::Var(k, *zahl(1.0), false));
                        let g = Aus::Lang(l);
                        let kopf = self.still(Tu::Zaehlt { v: k, bis: g.clone(), um: *zahl(1.0), davor: false, ende: 0 });
                        self.still(Tu::BildText(Aus::Element(l, Box::new(Aus::Var(k))), 200.0));
                        self.still(Tu::Weiter(k));
                        self.still(Tu::Zurueck(kopf));
                        let ende = self.hier();
                        self.p.ops[kopf].tu = Tu::Zaehlt { v: k, bis: g, um: *zahl(1.0), davor: false, ende };
                        return;
                    };
                    for (i, x) in steckt(l).iter().filter(|x| !x.ist_null()).enumerate() {
                        let t = Tu::BildText(self.np_ausdruck(x), 200.0);
                        if i == 0 { self.op(t); } else { self.still(t); }
                    }
                    return;
                }
                Tu::BildText(a!(0), 0.0)
            }
            "mbedActions_display_clear" => Tu::LedLeer,
            "mbedActions_play_note" => {
                // Eine Viertelnote dauert dort eine halbe Sekunde.
                let k = klein(w0);
                let tempo = if k.starts_with("ganz") || k.starts_with("whole") { 30.0 } else if k.starts_with("halb") || k.starts_with("half") { 60.0 }
                    else if k.starts_with("viertel") || k.starts_with("quarter") { 120.0 } else { 240.0 };
                let n = w.get(1).copied().unwrap_or("").trim();
                let hz = match n { "C4" => 262.0, "D4" => 294.0, "E4" => 330.0, "F4" => 349.0, "G4" => 392.0, "A4" => 440.0, "H4" | "B4" => 494.0,
                    _ => { self.klage("klang", n.into()); 0.0 } };
                Tu::Melodie(vec![hz], *zahl(tempo), Spiele::BisZumEnde)
            }
            "actions_rgbLed_hidden_on_calliope" => Tu::Leuchte(vec![a!(0)], *zahl(100.0)),
            "actions_rgbLed_hidden_off_calliope" => Tu::Leuchte(vec![fest_text("#000000")], *zahl(100.0)),
            "mbedSensors_timer_reset" => Tu::UhrNull,
            "text_comment" => { let h = self.hier(); Tu::Sprung(h + 1) }
            "robControls_wait_time" => Tu::Warte(Aus::Bin(Rechne::Durch, Box::new(a!(0)), zahl(1000.0))),
            "robControls_wait_for" => Tu::WarteBis(a!(0)),
            "robControls_loopForever" => {
                let kopf = self.op(Tu::Immer);
                self.np_folge(rumpf);
                self.still(Tu::ZurueckBild(kopf));
                return;
            }
            "controls_repeat_ext" => {
                let n = a!(0);
                self.still(Tu::Wiederhole(n));
                let kopf = self.op(Tu::Zaehle(0));
                self.np_folge(rumpf);
                self.still(Tu::Zurueck(kopf));
                let ende = self.hier();
                self.p.ops[kopf].tu = Tu::Zaehle(ende);
                return;
            }
            "controls_whileUntil" => {
                let c = a!(0);
                let c = if matches!(w0, "bis" | "until") { c } else { Aus::Nicht(Box::new(c)) };
                let kopf = self.op(Tu::Bis(c.clone(), 0));
                self.np_folge(rumpf);
                self.still(Tu::Zurueck(kopf));
                let ende = self.hier();
                self.p.ops[kopf].tu = Tu::Bis(c, ende);
                return;
            }
            "robControls_for" => {
                let v = self.var(w0);
                self.gesetzt[v] = true;
                let (von, bis, um) = (a!(0), a!(1), a!(2));
                self.still(Tu::Var(v, von, false));
                let kopf = self.op(Tu::Zaehlt { v, bis: bis.clone(), um: um.clone(), davor: true, ende: 0 });
                self.np_folge(rumpf);
                self.still(Tu::Weiter(v));
                self.still(Tu::Zurueck(kopf));
                let ende = self.hier();
                self.p.ops[kopf].tu = Tu::Zaehlt { v, bis, um, davor: true, ende };
                return;
            }
            "robControls_if" | "robControls_ifElse" => {
                let c = a!(0);
                let kopf = self.op(Tu::Falls(c.clone(), 0));
                self.np_folge(rumpf);
                let mut ziel = self.hier();
                // Zu jedem "sonst wenn" gehoeren ein Steckplatz und ein Rumpf;
                // ein Rumpf mehr ist das "sonst".
                let (mut offen, mut spruenge) = ((kopf, c), vec![]);
                for (i, r) in r.iter().enumerate().skip(1) {
                    spruenge.push(self.still(Tu::Sprung(0)));
                    ziel = self.hier();
                    if e.len() > i {
                        let c = a!(i);
                        let k = self.still(Tu::Falls(c.clone(), 0));
                        let davor = std::mem::replace(&mut offen, (k, c));
                        self.p.ops[davor.0].tu = Tu::Falls(davor.1, ziel);
                    }
                    self.np_folge(r);
                    if e.len() > i { ziel = self.hier(); }
                }
                let ende = self.hier();
                for s in spruenge { self.p.ops[s].tu = Tu::Sprung(ende); }
                self.p.ops[offen.0].tu = Tu::Falls(offen.1, ziel);
                return;
            }
            "robLists_setIndex" => {
                let Some(l) = self.np_liste(b, e.first()) else { return };
                let n = self.np_stelle(l, w.get(1), e.get(1));
                // Bei "erstes" und "letztes" gibt es den Platz fuer die Stelle nicht.
                let was = self.np_eingabe(e.last().filter(|_| e.len() > 1));
                if matches!(w0, "setze" | "set") { Tu::Ersetze(l, n, was) } else { Tu::Fuege(l, n, was) }
            }
            "robLists_getIndex" => {
                let Some(l) = self.np_liste(b, e.first()) else { return };
                let n = self.np_stelle(l, w.get(1), e.get(1));
                Tu::Streiche(l, n)
            }
            _ => { self.klage("fehlt", np_text(b)); for r in r { self.np_folge(r); } return; }
        };
        self.op(tu);
    }

    /// Jedes Skript ist hier eine eigene Liste. Es laeuft, was unter "Start"
    /// haengt; ohne Start ist das erste Stueck das Programm.
    pub(super) fn np_programm(&mut self, skripte: &[J]) {
        let ist_start = |s: &J| s.liste().first().is_some_and(|b| b.get("id").str() == "robControls_start");
        let hat = skripte.iter().any(ist_start);
        let mut da = false;
        for s in skripte { self.np_finde_listen(s.liste()); }
        for s in skripte {
            let start = self.hier();
            let laeuft = !da && (!hat || ist_start(s));
            if hat && da && ist_start(s) { self.zeile = self.gezaehlt + 1; self.klage("doppelt", "Start".into()); }
            self.np_folge(s.liste());
            self.still(Tu::Ende);
            if laeuft { da = true; self.p.skripte.push(Skript { figur: 0, kopf: Kopf::Flagge, start }); } else { self.p.lose += 1; }
        }
    }
}
