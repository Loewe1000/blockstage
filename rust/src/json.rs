//! Ein kleiner JSON-Leser und -Schreiber. Er haelt die WASM-Datei klein: Sie
//! steht im HTML je Buehne einmal als Base64.

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Zahl(f64),
    Text(String),
    Liste(Vec<J>),
    Objekt(Vec<(String, J)>),
}

static NICHTS: J = J::Null;

impl J {
    pub fn get(&self, k: &str) -> &J {
        if let J::Objekt(o) = self {
            for (n, v) in o {
                if n == k {
                    return v;
                }
            }
        }
        &NICHTS
    }
    pub fn str(&self) -> &str {
        if let J::Text(s) = self { s } else { "" }
    }
    pub fn zahl(&self, sonst: f64) -> f64 {
        if let J::Zahl(z) = self { *z } else { sonst }
    }
    pub fn bool(&self, sonst: bool) -> bool {
        if let J::Bool(b) = self { *b } else { sonst }
    }
    pub fn liste(&self) -> &[J] {
        if let J::Liste(l) = self { l } else { &[] }
    }
    pub fn objekt(&self) -> &[(String, J)] {
        if let J::Objekt(o) = self { o } else { &[] }
    }
    pub fn ist_null(&self) -> bool {
        matches!(self, J::Null)
    }
}

pub fn lies(s: &str) -> Result<J, String> {
    let mut l = Leser { b: s.as_bytes(), i: 0, tiefe: 0 };
    let j = l.wert()?;
    l.leer();
    if l.i < l.b.len() {
        return Err("JSON: Rest hinter dem Ende".into());
    }
    Ok(j)
}

struct Leser<'a> {
    b: &'a [u8],
    i: usize,
    tiefe: u32,
}

impl Leser<'_> {
    fn leer(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn blick(&self) -> u8 {
        *self.b.get(self.i).unwrap_or(&0)
    }
    fn wert(&mut self) -> Result<J, String> {
        self.tiefe += 1;
        if self.tiefe > 400 {
            return Err("JSON: zu tief verschachtelt".into());
        }
        self.leer();
        let j = match self.blick() {
            b'{' => {
                self.i += 1;
                let mut o = vec![];
                loop {
                    self.leer();
                    if self.blick() == b'}' {
                        self.i += 1;
                        break;
                    }
                    if self.blick() == b',' {
                        self.i += 1;
                        continue;
                    }
                    let k = self.text()?;
                    self.leer();
                    if self.blick() != b':' {
                        return Err("JSON: Doppelpunkt fehlt".into());
                    }
                    self.i += 1;
                    o.push((k, self.wert()?));
                }
                J::Objekt(o)
            }
            b'[' => {
                self.i += 1;
                let mut l = vec![];
                loop {
                    self.leer();
                    if self.blick() == b']' {
                        self.i += 1;
                        break;
                    }
                    if self.blick() == b',' {
                        self.i += 1;
                        continue;
                    }
                    l.push(self.wert()?);
                }
                J::Liste(l)
            }
            b'"' => J::Text(self.text()?),
            b't' => self.wort("true", J::Bool(true))?,
            b'f' => self.wort("false", J::Bool(false))?,
            b'n' => self.wort("null", J::Null)?,
            _ => {
                let a = self.i;
                while matches!(self.blick(), b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
                    self.i += 1;
                }
                let t = std::str::from_utf8(&self.b[a..self.i]).unwrap_or("");
                J::Zahl(t.parse().map_err(|_| format!("JSON: keine Zahl an Stelle {a}"))?)
            }
        };
        self.tiefe -= 1;
        Ok(j)
    }
    fn wort(&mut self, w: &str, j: J) -> Result<J, String> {
        if self.b[self.i..].starts_with(w.as_bytes()) {
            self.i += w.len();
            Ok(j)
        } else {
            Err(format!("JSON: unbekanntes Wort an Stelle {}", self.i))
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let t = self.b.get(self.i..self.i + 4).and_then(|b| std::str::from_utf8(b).ok());
        self.i += 4;
        t.and_then(|t| u32::from_str_radix(t, 16).ok()).ok_or("JSON: \\u kaputt".to_string())
    }
    fn text(&mut self) -> Result<String, String> {
        if self.blick() != b'"' {
            return Err(format!("JSON: Text erwartet an Stelle {}", self.i));
        }
        self.i += 1;
        let mut out: Vec<u8> = vec![];
        loop {
            let c = *self.b.get(self.i).ok_or("JSON: Text ohne Ende")?;
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = self.blick();
                    self.i += 1;
                    let z = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u) && self.b[self.i..].starts_with(b"\\u") {
                                self.i += 2;
                                let v = self.hex4()?;
                                u = 0x10000 + ((u - 0xD800) << 10) + (v.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            char::from_u32(u).unwrap_or('\u{FFFD}')
                        }
                        x => x as char,
                    };
                    let mut p = [0; 4];
                    out.extend_from_slice(z.encode_utf8(&mut p).as_bytes());
                }
                _ => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|_| "JSON: kein UTF-8".into())
    }
}

/// Text als JSON-Zeichenkette anhaengen.
pub fn schreib_text(o: &mut String, s: &str) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
}

/// Zahl anhaengen, auf vier Stellen: genug fuer jedes Bild.
pub fn schreib_zahl(o: &mut String, z: f64) {
    let r = (z * 1e4).round() / 1e4;
    let r = if r.is_finite() { r + 0.0 } else { 0.0 };
    o.push_str(&format!("{}", if r == 0.0 { 0.0 } else { r }));
}

pub fn schreib_liste<T>(o: &mut String, l: &[T], mut f: impl FnMut(&mut String, &T)) {
    o.push('[');
    for (i, x) in l.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        f(o, x);
    }
    o.push(']');
}
