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
/// Wie eine Funktion heisst: an der Definition ein Feld, am Aufruf ein Wort.
fn np_name(b: &J) -> &str {
    b.get("rows").liste().first().map(|z| z.get("fields").liste()).unwrap_or(&[]).iter()
        .find(|f| matches!(f.get("kind").str(), "text" | "input")).map_or("", |f| f.get("value").str().trim())
}
fn ist_funktion(b: &J) -> bool { matches!(b.get("id").str(), "robProcedures_defnoreturn" | "robProcedures_defreturn") }
/// Parameter: Variable oder Liste, und welche.
pub(super) struct Funktion { name: String, nr: usize, params: Vec<(usize, bool)>, gibt: bool }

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

/// "C4" oder "A#4" als ganze Hertz; das deutsche H ist das englische B.
fn note(n: &str) -> Option<f64> {
    let halb = match n.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "C" => 0, "C#" => 1, "D" => 2, "D#" => 3, "E" => 4, "F" => 5, "F#" => 6, "G" => 7, "G#" => 8, "A" => 9, "A#" => 10, "H" | "B" => 11,
        _ => return None,
    };
    let oktave: i32 = n.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().ok()?;
    Some((440.0 * 2f64.powf((halb - 9) as f64 / 12.0 + (oktave - 4) as f64)).round())
}

impl Bauer<'_> {
    fn np_eingabe(&mut self, b: Option<&&J>) -> Aus {
        match b {
            Some(b) if !b.ist_null() => self.np_ausdruck(b),
            _ => { self.klage("leer", String::new()); fest_text("") }
        }
    }
    fn np_lies(&mut self, n: &str) -> Aus {
        let v = self.np_var(n);
        self.gelesen.push((v, self.figur, self.zeile));
        Aus::Var(v)
    }
    /// In einer Funktion gehoert der Name eines Parameters ihr.
    fn np_ort(&self, n: &str) -> String {
        match &self.funktion { Some((f, ..)) if self.params.iter().any(|p| p == n) => format!("\0{f}.{n}"), _ => n.into() }
    }
    fn np_var(&mut self, n: &str) -> usize { let n = self.np_ort(n); self.var(&n) }
    fn np_l(&self, n: &str) -> Option<usize> { self.liste(&self.np_ort(n)) }
    /// Eine Variable, die niemand sieht. In einer Funktion gehoert sie ihr.
    fn np_versteckt(&mut self) -> usize {
        let v = self.var(&format!("\0{}", self.p.variablen.len()));
        self.stumm.push(v);
        self.gesetzt[v] = true;
        self.np_gehoert(v);
        v
    }
    fn np_gehoert(&mut self, v: usize) {
        if let Some((_, nr, _)) = self.funktion { self.p.lokal[nr].0.push(v); }
    }
    /// Der Aufruf einer Funktion. Er steht vor dem Block, der das Ergebnis braucht.
    fn np_ruf(&mut self, b: &J, mit_wert: bool) -> Aus {
        let n = np_name(b).to_string();
        let Some(f) = self.funktionen.iter().position(|f| f.name == n) else { self.klage("funktion", n); return fest_text("") };
        if mit_wert && !self.funktionen[f].gibt { self.klage("ohnewert", n); return fest_text(""); }
        let (nr, params) = (self.funktionen[f].nr, self.funktionen[f].params.clone());
        let (mut werte, mut listen) = (vec![], vec![]);
        for (x, (p, ist_liste)) in steckt(b).iter().zip(params) {
            if ist_liste { if let Some(von) = self.np_liste(b, Some(x)) { listen.push((p, von)); } } else { let a = self.np_eingabe(Some(x)); werte.push((p, a)); }
        }
        let platz = mit_wert.then(|| self.np_versteckt());
        self.op(Tu::Funktion { proz: nr, werte, listen, platz });
        platz.map_or_else(|| fest_text(""), Aus::Var)
    }
    /// Ein Ausdruck, der nur zaehlt, wenn `davor` so ausgeht. Ruft er eine
    /// Funktion, darf sie sonst nicht laufen.
    fn np_nur(&mut self, davor: Aus, wenn: bool, b: Option<&&J>) -> (Aus, Aus) {
        let hier = self.hier();
        self.still(Tu::Ende);
        self.still(Tu::Ende);
        let dann = self.np_eingabe(b);
        if self.hier() == hier + 2 { self.p.ops.truncate(hier); return (davor, dann); }
        let v = self.np_versteckt();
        self.p.ops[hier].tu = Tu::Var(v, davor, false);
        let c = if wenn { Aus::Var(v) } else { Aus::Nicht(Box::new(Aus::Var(v))) };
        self.p.ops[hier + 1].tu = Tu::Falls(c, self.hier());
        (Aus::Var(v), dann)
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
            "variables_get" => match self.np_l(w0) { Some(l) => Aus::Ganz(l), None => self.np_lies(w0) },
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
            "math_modulo" => Aus::Bin(Rechne::Rest, a!(0), a!(1)),
            "math_single" => {
                let x = a!(0);
                match klein(w0).as_str() {
                    "quadratwurzel" | "square root" => Aus::Fkt(Fkt::Wurzel, x),
                    "quadrat" | "square" => Aus::Bin(Rechne::Hoch, x, zahl(2.0)),
                    "absolutwert" | "absolute" => Aus::Fkt(Fkt::Betrag, x),
                    "-" | "−" => Aus::Bin(Rechne::Minus, zahl(0.0), x),
                    "ln" => Aus::Fkt(Fkt::Ln, x),
                    "log10" => Aus::Fkt(Fkt::Log, x),
                    "e^" => Aus::Fkt(Fkt::ExpE, x),
                    "10^" => Aus::Fkt(Fkt::Exp10, x),
                    _ => { self.klage("auswahl", w0.into()); fest_text("") }
                }
            }
            "math_trig" => {
                let x = a!(0);
                Aus::Fkt(match klein(w0).as_str() {
                    "sin" => Fkt::Sin, "cos" => Fkt::Cos, "tan" => Fkt::Tan, "asin" => Fkt::Asin, "acos" => Fkt::Acos, "atan" => Fkt::Atan,
                    _ => { self.klage("auswahl", w0.into()); Fkt::Sin }
                }, x)
            }
            "math_round" => {
                let k = klein(w0);
                let f = if k.contains("aufrunden") || k.contains("auf") && !k.contains("ab") || k.contains("up") { Fkt::Auf }
                    else if k.contains("abrunden") || k.contains("ab") || k.contains("down") { Fkt::Ab } else { Fkt::Runde };
                Aus::Fkt(f, a!(0))
            }
            "math_constrain" => Aus::Bin(Rechne::Min, Box::new(Aus::Bin(Rechne::Max, a!(0), a!(1))), a!(2)),
            "math_random_float" => Aus::Bin(Rechne::Durch, Box::new(Aus::Bin(Rechne::Zufall, zahl(0.0), zahl(999999.0))), zahl(1e6)),
            "math_constant" => match w0 {
                "π" => *zahl(std::f64::consts::PI),
                "φ" => *zahl((1.0 + 5f64.sqrt()) / 2.0),
                "sqrt(2)" => *zahl(2f64.sqrt()),
                "sqrt(½)" => *zahl(0.5f64.sqrt()),
                _ => { self.klage("auswahl", w0.into()); fest_text("") }
            },
            "math_number_property" => {
                let k = klein(w0);
                let rest = |x, n| Aus::Vgl(Vergleich::Gleich, Box::new(Aus::Bin(Rechne::Mod, x, n)), zahl(0.0));
                match () {
                    _ if k.contains("ungerade") || k.contains("odd") => Aus::Nicht(Box::new(rest(a!(0), zahl(2.0)))),
                    _ if k.contains("gerade") || k.contains("even") => rest(a!(0), zahl(2.0)),
                    _ if k.contains("ganz") || k.contains("whole") => rest(a!(0), zahl(1.0)),
                    _ if k.contains("positiv") => Aus::Vgl(Vergleich::Groesser, a!(0), zahl(0.0)),
                    _ if k.contains("negativ") => Aus::Vgl(Vergleich::Kleiner, a!(0), zahl(0.0)),
                    _ if k.contains("teilbar") || k.contains("divisible") => rest(a!(0), a!(1)),
                    _ => { self.klage("auswahl", w0.into()); fest_text("") }
                }
            }
            "robText_join" => {
                let mut t = Aus::Bin(Rechne::Verbinde, a!(0), Box::new(fest_text("")));
                for x in e.iter().skip(1).filter(|x| !x.ist_null()) { t = Aus::Bin(Rechne::Verbinde, Box::new(t), Box::new(self.np_ausdruck(x))); }
                t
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
            "logic_operation" => {
                let oder = matches!(w0, "oder" | "or");
                let x = *a!(0);
                let (x, y) = self.np_nur(x, !oder, e.get(1));
                if oder { Aus::Oder(Box::new(x), Box::new(y)) } else { Aus::Und(Box::new(x), Box::new(y)) }
            }
            "robProcedures_callreturn" => self.np_ruf(b, true),
            // Nur der eine Zweig zaehlt; er wird vor dem Block ausgerechnet.
            "logic_ternary" => {
                let v = self.np_versteckt();
                let c = *a!(0);
                let kopf = self.still(Tu::Falls(c.clone(), 0));
                let x = *a!(1);
                self.still(Tu::Var(v, x, false));
                let raus = self.still(Tu::Sprung(0));
                self.p.ops[kopf].tu = Tu::Falls(c, self.hier());
                let y = *a!(2);
                self.still(Tu::Var(v, y, false));
                self.p.ops[raus].tu = Tu::Sprung(self.hier());
                Aus::Var(v)
            }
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
        let l = e.filter(|x| x.get("id").str() == "variables_get").and_then(|x| self.np_l(felder(x).first().unwrap_or(&"").trim()));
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
            if neu && self.np_l(n).is_none() {
                if ["Bild", "Farbe", "Image", "Colour"].iter().any(|t| art.ends_with(t)) { self.stumme_listen.push(self.p.listen.len()); }
                self.p.listen.push((n.into(), vec![], false));
            }
            for r in ruempfe(b) { self.np_finde_listen(r); }
        }
    }

    /// Der Rumpf einer Schleife. Gibt zurueck, wo sie abgebrochen wird.
    fn np_rumpf(&mut self, l: &[J], zaehlt: bool) -> Vec<usize> {
        self.offen.push((zaehlt, vec![], vec![]));
        self.np_folge(l);
        let (_, raus, fort) = self.offen.pop().unwrap();
        let hier = self.hier();
        for i in fort { self.p.ops[i].tu = Tu::Sprung(hier); }
        raus
    }
    fn np_raus(&mut self, raus: Vec<usize>, zaehlt: bool) -> usize {
        let ende = self.hier();
        for i in raus { self.p.ops[i].tu = Tu::Raus(zaehlt, ende); }
        ende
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
            // Definiert ist sie schon, siehe `np_funktion`.
            "robProcedures_defnoreturn" | "robProcedures_defreturn" => { self.klage("fehlt", np_name(b).into()); return; }
            "robProcedures_callnoreturn" => { self.np_ruf(b, false); return; }
            "robProcedures_ifreturn" => {
                let Some((_, _, gibt)) = self.funktion else { self.klage("funktionslos", np_text(b)); return };
                let c = a!(0);
                let kopf = self.op(Tu::Falls(c.clone(), 0));
                if gibt { let w = a!(1); self.still(Tu::Gib(w)); } else { self.still(Tu::StoppDieses); }
                self.p.ops[kopf].tu = Tu::Falls(c, self.hier());
                return;
            }
            "robGlobalVariables_declare" | "variables_set" => {
                if let Some(l) = self.np_l(w0) { self.np_belege(l, b, e.first()); return; }
                let v = self.np_var(w0);
                self.gesetzt[v] = true;
                // Bilder und Farben sind als Text nichts, was man lesen wollte.
                if id != "variables_set" && w.get(1).is_some_and(|t| matches!(t.trim(), "Bild" | "Farbe" | "Image" | "Colour")) { self.stumm.push(v); }
                Tu::Var(v, a!(0), false)
            }
            "robMath_change" => {
                let ziel = e.first().filter(|x| x.get("id").str() == "variables_get").map(|x| felder(x)[0].trim().to_string());
                let Some(n) = ziel else { self.klage("auswahl-block", np_text(b)); return };
                self.np_lies(&n);
                let v = self.np_var(&n);
                Tu::Var(v, a!(1), true)
            }
            "mbedActions_display_text" => if matches!(w0, "Zeichen" | "character") { Tu::Zeichen(a!(0)) } else { Tu::Lauftext(a!(0)) },
            "mbedActions_display_image" => {
                if matches!(w0, "Animation" | "animation") {
                    let l = e.first().filter(|x| x.get("id").str() == "robLists_create_with");
                    let Some(l) = l else {
                        let Some(l) = self.np_liste(b, e.first()) else { return };
                        let k = self.np_versteckt();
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
                    else if k.starts_with("viertel") || k.starts_with("quarter") { 120.0 }
                    else if k.starts_with("sech") || k.starts_with("sixt") { 480.0 } else { 240.0 };
                let n = w.get(1).copied().unwrap_or("").trim();
                let Some(hz) = note(n) else { self.klage("klang", n.into()); return };
                Tu::Melodie(vec![hz], *zahl(tempo), Spiele::BisZumEnde)
            }
            "mbedActions_display_setPixel" => { let x = a!(0); let y = a!(1); Tu::LedSetze(x, y, Schalte::Hell(Aus::Bin(Rechne::Mal, Box::new(a!(2)), zahl(255.0 / 9.0)))) }
            "actions_rgbLed_hidden_on_calliope" => Tu::Leuchte(vec![a!(0)], *zahl(100.0)),
            "actions_rgbLed_hidden_off_calliope" => Tu::Leuchte(vec![fest_text("#000000")], *zahl(100.0)),
            "mbedSensors_timer_reset" => Tu::UhrNull,
            "text_comment" => { let h = self.hier(); Tu::Sprung(h + 1) }
            "robControls_wait_time" => Tu::Warte(Aus::Bin(Rechne::Durch, Box::new(a!(0)), zahl(1000.0))),
            "robControls_wait_for" => {
                let kopf = self.hier();
                let c = a!(0);
                if self.hier() > kopf {
                    // Die Funktion laeuft bei jedem Nachsehen neu.
                    let k = self.op(Tu::Falls(Aus::Nicht(Box::new(c.clone())), 0));
                    self.still(Tu::Zurueck(kopf));
                    self.p.ops[k].tu = Tu::Falls(Aus::Nicht(Box::new(c)), self.hier());
                    return;
                }
                Tu::WarteBis(c)
            }
            "robControls_loopForever" => {
                let kopf = self.op(Tu::Immer);
                let raus = self.np_rumpf(rumpf, false);
                self.still(Tu::ZurueckBild(kopf));
                self.np_raus(raus, false);
                return;
            }
            "controls_repeat_ext" => {
                let n = a!(0);
                self.still(Tu::Wiederhole(n));
                let kopf = self.op(Tu::Zaehle(0));
                let raus = self.np_rumpf(rumpf, true);
                self.still(Tu::Zurueck(kopf));
                let ende = self.np_raus(raus, true);
                self.p.ops[kopf].tu = Tu::Zaehle(ende);
                return;
            }
            "controls_whileUntil" => {
                let anfang = self.hier();
                let c = a!(0);
                let c = if matches!(w0, "bis" | "until") { c } else { Aus::Nicht(Box::new(c)) };
                let kopf = self.op(Tu::Bis(c.clone(), 0));
                let raus = self.np_rumpf(rumpf, false);
                self.still(Tu::Zurueck(anfang));
                let ende = self.np_raus(raus, false);
                self.p.ops[kopf].tu = Tu::Bis(c, ende);
                return;
            }
            "robControls_for" => {
                let v = self.np_var(w0);
                self.gesetzt[v] = true;
                self.np_gehoert(v);
                let (von, bis, um) = (a!(0), a!(1), a!(2));
                self.still(Tu::Var(v, von, false));
                let kopf = self.op(Tu::Zaehlt { v, bis: bis.clone(), um: um.clone(), davor: true, ende: 0 });
                let raus = self.np_rumpf(rumpf, false);
                self.still(Tu::Weiter(v));
                self.still(Tu::Zurueck(kopf));
                let ende = self.np_raus(raus, false);
                self.p.ops[kopf].tu = Tu::Zaehlt { v, bis, um, davor: true, ende };
                return;
            }
            "robControls_if" | "robControls_ifElse" => {
                let ich = self.zeile;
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
                        self.zeile = ich;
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
            "robControls_forEach" => {
                let v = self.np_var(w.get(1).copied().unwrap_or("").trim());
                self.gesetzt[v] = true;
                self.np_gehoert(v);
                let Some(l) = self.np_liste(b, e.first()) else { return };
                let k = self.np_versteckt();
                self.still(Tu::Var(k, *zahl(1.0), false));
                let g = Aus::Lang(l);
                let kopf = self.op(Tu::Zaehlt { v: k, bis: g.clone(), um: *zahl(1.0), davor: false, ende: 0 });
                self.still(Tu::Var(v, Aus::Element(l, Box::new(Aus::Var(k))), false));
                let raus = self.np_rumpf(rumpf, false);
                self.still(Tu::Weiter(k));
                self.still(Tu::Zurueck(kopf));
                let ende = self.np_raus(raus, false);
                self.p.ops[kopf].tu = Tu::Zaehlt { v: k, bis: g, um: *zahl(1.0), davor: false, ende };
                return;
            }
            "controls_flow_statements" => {
                let i = self.op(Tu::Ende);
                let ab = matches!(w0, "Die Schleife abbrechen" | "break out of loop") || klein(w0).contains("abbrechen") || klein(w0).contains("break");
                match self.offen.last_mut() {
                    Some(o) => if ab { o.1.push(i) } else { o.2.push(i) },
                    None => self.klage("schleifelos", np_text(b)),
                }
                return;
            }
            "robText_append" => {
                let ziel = e.first().filter(|x| x.get("id").str() == "variables_get").map(|x| felder(x)[0].trim().to_string());
                let Some(n) = ziel else { self.klage("auswahl-block", np_text(b)); return };
                self.np_lies(&n);
                let v = self.np_var(&n);
                Tu::Var(v, Aus::Bin(Rechne::Verbinde, Box::new(Aus::Var(v)), Box::new(a!(1))), false)
            }
            "mbedActions_play_tone" => {
                // Eine Note dauert einen Schlag.
                let Aus::Fest(hz) = a!(0) else { self.klage("fehlt", np_text(b)); return };
                Tu::Melodie(vec![hz.zahl()], Aus::Bin(Rechne::Durch, zahl(60000.0), Box::new(a!(1))), Spiele::BisZumEnde)
            }
            // Auf der Buehne gibt es keinen Computer am Kabel.
            "robActions_serial_print" => { let h = self.hier(); Tu::Sprung(h + 1) }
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

    /// Die Funktionen heissen etwas, bevor sie jemand aufruft.
    fn np_finde_funktionen(&mut self, skripte: &[J]) {
        for b in skripte.iter().flat_map(|s| s.liste()).filter(|b| ist_funktion(b)) {
            let name = np_name(b).to_string();
            let nr = self.p.prozeduren.len();
            self.p.prozeduren.push(0);
            self.p.lokal.push((vec![], vec![]));
            let mut params = vec![];
            for p in ruempfe(b).iter().flat_map(|r| r.iter()).filter(|p| p.get("id").str() == "robLocalVariables_declare") {
                let w = felder(p);
                let (n, art) = (format!("\0{name}.{}", w[0].trim()), w.get(1).copied().unwrap_or("").trim());
                if art.starts_with("Liste ") || art.starts_with("List ") {
                    let l = self.p.listen.len();
                    self.p.listen.push((n, vec![], false));
                    self.stumme_listen.push(l);
                    self.p.lokal[nr].1.push(l);
                    params.push((l, true));
                } else {
                    let v = self.var(&n);
                    self.gesetzt[v] = true;
                    self.stumm.push(v);
                    self.p.lokal[nr].0.push(v);
                    params.push((v, false));
                }
            }
            self.funktionen.push(Funktion { name, nr, params, gibt: b.get("id").str() == "robProcedures_defreturn" });
        }
    }
    fn np_betritt(&mut self, b: &J) {
        let n = np_name(b);
        self.params = ruempfe(b).iter().flat_map(|r| r.iter()).filter(|p| p.get("id").str() == "robLocalVariables_declare").map(|p| felder(p)[0].trim().to_string()).collect();
        self.funktion = self.funktionen.iter().find(|f| f.name == n).map(|f| (f.name.clone(), f.nr, f.gibt));
    }
    fn np_verlasse(&mut self) { self.params.clear(); self.funktion = None; }

    fn np_funktion(&mut self, b: &J) {
        self.np_betritt(b);
        let Some((_, nr, gibt)) = self.funktion else { return };
        self.p.prozeduren[nr] = self.hier();
        self.gezaehlt += 1;
        let zeile = self.gezaehlt;
        for r in ruempfe(b) {
            if r.first().is_some_and(|p| p.get("id").str() == "robLocalVariables_declare") { self.gezaehlt += r.len() as u32; } else { self.np_folge(r); }
        }
        // Die Zeile "gib zurueck" ist im Bild ein Teil der Definition.
        self.zeile = zeile;
        if gibt { let e = steckt(b); let w = self.np_eingabe(e.last()); self.op(Tu::Gib(w)); } else { self.still(Tu::Ende); }
        self.np_verlasse();
    }

    /// Jedes Skript ist hier eine eigene Liste. Es laeuft, was unter "Start"
    /// haengt; ohne Start ist das erste Stueck das Programm, das keine
    /// Funktion ist.
    pub(super) fn np_programm(&mut self, skripte: &[J]) {
        let ist_start = |s: &J| s.liste().first().is_some_and(|b| b.get("id").str() == "robControls_start");
        let hat = skripte.iter().any(ist_start);
        let mut da = false;
        self.np_finde_funktionen(skripte);
        for s in skripte {
            let f = s.liste().first().filter(|b| ist_funktion(b));
            if let Some(b) = f { self.np_betritt(b); }
            self.np_finde_listen(s.liste());
            self.np_verlasse();
        }
        for s in skripte {
            if let Some(b) = s.liste().first().filter(|b| ist_funktion(b)) { self.np_funktion(b); continue; }
            let start = self.hier();
            let laeuft = !da && (!hat || ist_start(s));
            if hat && da && ist_start(s) { self.zeile = self.gezaehlt + 1; self.klage("doppelt", "Start".into()); }
            self.np_folge(s.liste());
            self.still(Tu::Ende);
            if laeuft { da = true; self.p.skripte.push(Skript { figur: 0, kopf: Kopf::Flagge, start }); } else { self.p.lose += 1; }
        }
    }
}
