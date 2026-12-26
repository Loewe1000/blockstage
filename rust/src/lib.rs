//! Eine Datei, zwei Wirte. Typst laedt sie als Plugin und fragt `pruefen` und
//! `standbild`; der Browser laedt dieselbe Datei und fuehrt das Programm mit
//! den Funktionen `b_…` aus.

mod bilder;
mod feld;
mod json;
mod maschine;
mod programm;
mod punkte;

use json::{lies, schreib_liste, schreib_text, J};
use maschine::{Maschine, Nach};
use std::cell::RefCell;

fn pruefe(q: &J) -> String {
    let p = programm::baue(q);
    let mut o = String::from("{\"fehler\":");
    schreib_liste(&mut o, &p.fehler, |o, f| {
        o.push_str(&format!("{{\"figur\":{},\"zeile\":{},\"art\":\"{}\",\"text\":", f.figur, f.zeile, f.art));
        schreib_text(o, &f.text);
        o.push('}');
    });
    o.push_str(",\"tasten\":");
    schreib_liste(&mut o, &p.tasten, |o, t| schreib_text(o, t));
    for (n, l) in [("knoepfe", &p.knoepfe), ("gesten", &p.gesten), ("fuehler", &p.fuehler)] {
        o.push_str(&format!(",\"{n}\":"));
        schreib_liste(&mut o, l, |o, t| schreib_text(o, t));
    }
    o.push_str(&format!(",\"maus\":{},\"fragt\":{},\"lose\":{},\"abfrage\":{},\"farbe\":{},\"beruehrt\":{}}}", p.maus, p.fragt, p.lose, p.abfrage, p.farbe, p.beruehrt));
    o
}

/// Das Bild fuers Papier. `bis`: `{"sekunden": z}`, `{"bloecke": n}` oder
/// nichts, dann der Endzustand. Wer nie endet, wird nach vier Sekunden gezeigt.
fn standbild(q: &J) -> String {
    let saat = q.get("saat").zahl(1.0) as u64;
    let bis = q.get("bis");
    let mut antworten = q.get("antworten").liste().iter();
    let mut m = Maschine::neu(programm::baue(q));
    m.datum = q.get("datum").zahl(0.0);
    let mut lauf = |m: &mut Maschine, bilder: u32, bloecke: u64| {
        let mut b = 0;
        m.flagge(saat);
        let mut druecke = q.get("druecke").liste().iter().peekable();
        let mut oben: Vec<(u32, String)> = vec![];
        loop {
            while let Some(i) = oben.iter().position(|o| o.0 <= m.bild) { let o = oben.remove(i); m.taste(&o.1, false); }
            while let Some(d) = druecke.next_if(|d| d.liste()[0].zahl(0.0) as u32 <= m.bild) {
                let d = d.liste();
                match d[1].str() {
                    // Wer Knoepfe abfragt, braucht sie eine Weile unten.
                    "t" if m.p.abfrage => { m.taste(d[2].str(), true); oben.push((m.bild + 6, d[2].str().to_string())); }
                    "t" => { m.taste(d[2].str(), true); m.taste(d[2].str(), false); }
                    "g" => m.geste(d[2].str()),
                    _ => m.fuehle(d[2].zahl(0.0) as usize, d[3].zahl(0.0)),
                }
            }
            if m.frage.is_some() {
                match antworten.next() { Some(a) => m.antworte(&programm::wert(a).text()), None => return false }
            }
            if b >= bloecke { return true; }
            match m.mikro() {
                Nach::Block => b += 1,
                // Auf eine spaetere Eingabe wartet auch, wer gerade ruht.
                Nach::Ruhe if (druecke.peek().is_some() || !oben.is_empty()) && m.bild < bilder => {}
                Nach::Ruhe => return true,
                Nach::Bild if m.bild >= bilder => return false,
                _ => {}
            }
        }
    };
    if !bis.get("bloecke").ist_null() {
        let b = bis.get("bloecke").zahl(0.0) as u64;
        if b == 0 { m.zurueck(saat) } else { lauf(&mut m, 9000, b); }
    } else if !bis.get("sekunden").ist_null() {
        let b = (bis.get("sekunden").zahl(0.0) * maschine::BILDER).round() as u32;
        if b == 0 { m.zurueck(saat) } else { lauf(&mut m, b, u64::MAX); }
    } else if !{ let b = if m.p.jwinf { 20000 } else { 1800 }; lauf(&mut m, b, u64::MAX) } && m.frage.is_none() {
        lauf(&mut m, 120, u64::MAX);
    }
    m.zustand(0, 0, true)
}

fn base64(b: &[u8]) -> Vec<u8> {
    const Z: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = Vec::with_capacity(b.len() / 3 * 4 + 4);
    for t in b.chunks(3) {
        let u = (t[0] as u32) << 16 | (*t.get(1).unwrap_or(&0) as u32) << 8 | *t.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            o.push(if k > t.len() { b'=' } else { Z[(u >> (18 - 6 * k)) as usize & 63] });
        }
    }
    o
}

// ── Wirt 1: Typst ────────────────────────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "typst_env")]
extern "C" {
    fn wasm_minimal_protocol_write_args_to_buffer(ptr: *mut u8);
    fn wasm_minimal_protocol_send_result_to_host(ptr: *const u8, len: usize);
}
#[cfg(not(target_arch = "wasm32"))]
unsafe fn wasm_minimal_protocol_write_args_to_buffer(_: *mut u8) {}
#[cfg(not(target_arch = "wasm32"))]
unsafe fn wasm_minimal_protocol_send_result_to_host(_: *const u8, _: usize) {}

fn args(n: usize) -> Vec<u8> {
    let mut b = vec![0; n];
    unsafe { wasm_minimal_protocol_write_args_to_buffer(b.as_mut_ptr()) };
    b
}
fn gib(r: Result<Vec<u8>, String>) -> i32 {
    let (b, z) = match r { Ok(b) => (b, 0), Err(e) => (e.into_bytes(), 1) };
    unsafe { wasm_minimal_protocol_send_result_to_host(b.as_ptr(), b.len()) };
    z
}
fn mit_json(n: usize, f: impl Fn(&J) -> String) -> i32 {
    let b = args(n);
    gib(std::str::from_utf8(&b).map_err(|e| e.to_string()).and_then(lies).map(|q| f(&q).into_bytes()))
}
#[no_mangle]
pub extern "C" fn pruefen(n: usize) -> i32 { mit_json(n, pruefe) }
#[no_mangle]
pub extern "C" fn standbild_json(n: usize) -> i32 { mit_json(n, standbild) }
#[no_mangle]
pub extern "C" fn als_base64(n: usize) -> i32 { gib(Ok(base64(&args(n)))) }

// ── Wirt 2: der Browser ──────────────────────────────────────────────────────

thread_local! {
    static M: RefCell<Option<Maschine>> = const { RefCell::new(None) };
    static PUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}
fn mit<T: Default>(f: impl FnOnce(&mut Maschine) -> T) -> T {
    M.with(|m| m.borrow_mut().as_mut().map(f).unwrap_or_default())
}
fn puffer(n: usize) -> String {
    PUFFER.with(|p| String::from_utf8_lossy(&p.borrow()[..n]).into_owned())
}
/// Platz fuer `n` Bytes, in den der Browser schreibt.
#[no_mangle]
pub extern "C" fn b_platz(n: usize) -> *mut u8 {
    PUFFER.with(|p| { let mut p = p.borrow_mut(); p.resize(n, 0); p.as_mut_ptr() })
}
#[no_mangle]
pub extern "C" fn b_lade(n: usize) -> i32 {
    match lies(&puffer(n)) {
        Ok(q) => { M.with(|m| *m.borrow_mut() = Some(Maschine::neu(programm::baue(&q)))); 1 }
        Err(_) => 0,
    }
}
#[no_mangle]
pub extern "C" fn b_zurueck() { mit(|m| m.zurueck(1)) }
#[no_mangle]
pub extern "C" fn b_flagge(saat: u32) { mit(|m| m.flagge(saat as u64)) }
#[no_mangle]
pub extern "C" fn b_halt() { mit(|m| m.halt()) }
/// 0 Ruhe, 1 Block, 2 fremder Block, 3 wartet, 4 Bild fertig.
#[no_mangle]
pub extern "C" fn b_mikro() -> i32 {
    mit(|m| match m.mikro() { Nach::Ruhe => 0, Nach::Block => 1, Nach::Fremd => 2, Nach::Wartet => 3, Nach::Bild => 4 })
}
#[no_mangle]
pub extern "C" fn b_gleitet() -> i32 { mit(|m| m.gleitet() as i32) }
#[no_mangle]
pub extern "C" fn b_n() -> f64 { mit(|m| m.n as f64) }
#[no_mangle]
pub extern "C" fn b_lebt() -> i32 { mit(|m| m.lebt() as i32 + 2 * m.horcht() as i32) }
#[no_mangle]
pub extern "C" fn b_taste(n: usize, unten: i32) { let t = puffer(n); mit(|m| m.taste(&t, unten != 0)) }
#[no_mangle]
pub extern "C" fn b_geste(n: usize) { let t = puffer(n); mit(|m| m.geste(&t)) }
#[no_mangle]
pub extern "C" fn b_fuehler(i: usize, z: f64) { mit(|m| m.fuehle(i, z)) }
#[no_mangle]
pub extern "C" fn b_maus(x: f64, y: f64) { mit(|m| m.maus_bei(x, y)) }
#[no_mangle]
pub extern "C" fn b_maustaste(unten: i32) { mit(|m| m.maus_taste(unten != 0)) }
/// Millisekunden seit 1970 nach der Uhr an der Wand.
#[no_mangle]
pub extern "C" fn b_datum(z: f64) { mit(|m| m.datum = z) }
#[no_mangle]
pub extern "C" fn b_antwort(n: usize) { let t = puffer(n); mit(|m| m.antworte(&t)) }
/// Schreibt den Zustand in den Puffer und gibt seine Laenge zurueck.
#[no_mangle]
pub extern "C" fn b_zustand(epoche: u32, ab: usize) -> usize {
    let s = mit(|m| m.zustand(epoche, ab, false)).into_bytes();
    let n = s.len();
    PUFFER.with(|p| *p.borrow_mut() = s);
    n
}
#[no_mangle]
pub extern "C" fn b_puffer() -> *const u8 { PUFFER.with(|p| p.borrow().as_ptr()) }
