//! Was nur Typst braucht und der Browser nie laedt: Kostueme in Bildpunkte
//! aufloesen und Dateien aus einem Scratch-Projekt holen.
//!
//! Die Bildpunkte entstehen beim Setzen und reisen mit. So rechnet jede Buehne
//! mit denselben, auf Papier, am Pult und im Saal; kein Browser liest je seine
//! Leinwand aus, um eine Beruehrung zu entscheiden.

use resvg::{tiny_skia, usvg};

/// Ab hier gilt ein Bildpunkt als bemalt (von 255).
const DECKT: u8 = 26;

fn varint(o: &mut Vec<u8>, mut n: usize) {
    while n > 127 { o.push(n as u8 | 128); n >>= 7; }
    o.push(n as u8);
}
/// Farbe auf 5, 5 und 4 Bit: Genauer vergleicht Scratch sie nicht.
fn wert(p: tiny_skia::PremultipliedColorU8) -> u16 {
    if p.alpha() < DECKT { return 0; }
    let c = p.demultiply();
    0x8000 | (c.red() as u16 >> 3) << 9 | (c.green() as u16 >> 3) << 4 | c.blue() as u16 >> 4
}

/// Breite, Hoehe (natuerlich, als f32), Spalten, Zeilen (u16), dann Laeufe: mit
/// Farbe je Laenge und Wert, ohne abwechselnd leer und bemalt.
pub fn raster(daten: &[u8], farbe: bool) -> Result<Vec<u8>, String> {
    let ist_bild = daten.starts_with(&[0x89, b'P']) || daten.starts_with(&[0xff, 0xd8]) || daten.starts_with(b"GIF") || daten.starts_with(b"RIFF");
    let huelle;
    let quelle = if ist_bild {
        // Ein Pixelbild kommt als Bild in ein SVG; seine Masse stehen in ihm.
        let (b, h) = groesse(daten).ok_or("no size in the picture")?;
        let art = match daten[0] { 0x89 => "png", 0xff => "jpeg", b'G' => "gif", _ => "webp" };
        huelle = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{b}\" height=\"{h}\"><image width=\"{b}\" height=\"{h}\" xlink:href=\"data:image/{art};base64,{}\"/></svg>", base64(daten));
        huelle.as_bytes()
    } else { daten };
    let baum = match usvg::Tree::from_data(quelle, &usvg::Options::default(), &usvg::Resolvers::default()) {
        Ok(b) => b,
        // Ein leer gelassenes Kostuem hat keine Groesse.
        Err(usvg::Error::InvalidSize) => return Ok(vec![0; 12]),
        Err(e) => return Err(e.to_string()),
    };
    let (b, h) = (baum.size().width(), baum.size().height());
    let m = b.max(h);
    // Kleines doppelt so fein, Grosses hoechstens so fein wie die Buehne.
    let s = if m <= 160.0 { 2.0 } else { (480.0 / m).min(1.0) };
    let (sp, ze) = (((b * s).ceil() as u32).max(1), ((h * s).ceil() as u32).max(1));
    let mut p = tiny_skia::Pixmap::new(sp, ze).ok_or("too large")?;
    resvg::render(&baum, tiny_skia::Transform::from_scale(sp as f32 / b, ze as f32 / h), &mut p.as_mut());
    let mut o = vec![];
    o.extend(b.to_le_bytes()); o.extend(h.to_le_bytes());
    o.extend((sp as u16).to_le_bytes()); o.extend((ze as u16).to_le_bytes());
    let mut lauf = |n: usize, w: u16| { varint(&mut o, n); if farbe { o.extend(w.to_le_bytes()); } };
    let (mut alt, mut n) = (0u16, 0usize);
    for q in p.pixels() {
        let w = if farbe { wert(*q) } else { (q.alpha() >= DECKT) as u16 };
        if w != alt { if n > 0 || !farbe { lauf(n, alt); } (alt, n) = (w, 0); }
        n += 1;
    }
    lauf(n, alt);
    Ok(o)
}

/// Bildpunkte eines PNG, JPEG, GIF oder WebP, wie sie im Kopf der Datei stehen.
fn groesse(d: &[u8]) -> Option<(u32, u32)> {
    let be = |i: usize, n: usize| d.get(i..i + n).map(|b| b.iter().fold(0u32, |a, x| a << 8 | *x as u32));
    let le = |i: usize, n: usize| d.get(i..i + n).map(|b| b.iter().rev().fold(0u32, |a, x| a << 8 | *x as u32));
    match d.first()? {
        0x89 => Some((be(16, 4)?, be(20, 4)?)),
        b'G' => Some((le(6, 2)?, le(8, 2)?)),
        0xff => {
            let mut i = 2;
            loop {
                let m = be(i, 2)?;
                if (0xffc0..=0xffcf).contains(&m) && !matches!(m, 0xffc4 | 0xffc8 | 0xffcc) { return Some((be(i + 7, 2)?, be(i + 5, 2)?)); }
                i += 2 + be(i + 2, 2)? as usize;
            }
        }
        _ => match d.get(12..16)? {
            b"VP8X" => Some((le(24, 3)? + 1, le(27, 3)? + 1)),
            b"VP8L" => { let v = le(21, 4)?; Some(((v & 0x3fff) + 1, (v >> 14 & 0x3fff) + 1)) }
            _ => Some((le(26, 2)? & 0x3fff, le(28, 2)? & 0x3fff)),
        },
    }
}

fn base64(b: &[u8]) -> String {
    const Z: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(b.len() / 3 * 4 + 4);
    for t in b.chunks(3) {
        let u = (t[0] as u32) << 16 | (*t.get(1).unwrap_or(&0) as u32) << 8 | *t.get(2).unwrap_or(&0) as u32;
        for k in 0..4 { o.push(if k > t.len() { '=' } else { Z[(u >> (18 - 6 * k)) as usize & 63] as char }); }
    }
    o
}

/// Eine Datei aus einem ZIP. Ein leerer Name meint die Beschreibung, die in
/// einem Projekt `project.json` heisst und in einer Figur `sprite.json`.
pub fn datei(zip: &[u8], name: &str) -> Result<Vec<u8>, String> {
    let z = |i: usize, n: usize| zip.get(i..i + n).map(|b| b.iter().rev().fold(0usize, |a, x| a << 8 | *x as usize)).ok_or("broken file");
    let ende = zip.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or("no Scratch file")?;
    let mut i = z(ende + 16, 4)?;
    for _ in 0..z(ende + 10, 2)? {
        let (art, gepackt, offen, ln) = (z(i + 10, 2)?, z(i + 20, 4)?, z(i + 24, 4)?, z(i + 28, 2)?);
        let n = zip.get(i + 46..i + 46 + ln).ok_or("broken file")?;
        if n == name.as_bytes() || name.is_empty() && (n == b"project.json" || n == b"sprite.json") {
            let k = z(i + 42, 4)?;
            let ab = k + 30 + z(k + 26, 2)? + z(k + 28, 2)?;
            let d = zip.get(ab..ab + gepackt).ok_or("broken file")?;
            return match art {
                0 => Ok(d.to_vec()),
                8 => miniz_oxide::inflate::decompress_to_vec_with_limit(d, offen.min(64 << 20)).map_err(|e| format!("{e:?}")),
                _ => Err("unknown compression".into()),
            };
        }
        i += 46 + ln + z(i + 30, 2)? + z(i + 32, 2)?;
    }
    Err(if name.is_empty() { "no project.json or sprite.json inside".into() } else { format!("{name} is missing") })
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "typst_env")]
extern "C" {
    fn wasm_minimal_protocol_write_args_to_buffer(ptr: *mut u8);
    fn wasm_minimal_protocol_send_result_to_host(ptr: *const u8, len: usize);
}
#[cfg(target_arch = "wasm32")]
mod wirt {
    use super::*;
    fn mit(a: usize, b: usize, f: impl Fn(&[u8], &str) -> Result<Vec<u8>, String>) -> i32 {
        let mut p = vec![0; a + b];
        unsafe { wasm_minimal_protocol_write_args_to_buffer(p.as_mut_ptr()) };
        let (o, z) = match f(&p[..a], std::str::from_utf8(&p[a..]).unwrap_or("")) { Ok(b) => (b, 0), Err(e) => (e.into_bytes(), 1) };
        unsafe { wasm_minimal_protocol_send_result_to_host(o.as_ptr(), o.len()) };
        z
    }
    #[no_mangle]
    pub extern "C" fn maske(a: usize, b: usize) -> i32 { mit(a, b, |d, t| raster(d, t == "farbe")) }
    #[no_mangle]
    pub extern "C" fn aus_zip(a: usize, b: usize) -> i32 { mit(a, b, datei) }
}
