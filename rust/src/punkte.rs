//! Bildpunkte: was an einem Kostuem bemalt ist und in welcher Farbe. Typst
//! loest die Bilder beim Setzen auf (`rust-bilder`), hier werden sie gelesen.

pub const B: usize = 480;
pub const H: usize = 360;

/// Farben auf 5, 5 und 4 Bit; genauer vergleicht Scratch sie nicht.
pub fn grob(c: [u8; 3]) -> [u8; 3] { [c[0] >> 3, c[1] >> 3, c[2] >> 4] }

pub struct Maske {
    /// Natuerliche Breite und Hoehe des Bildes.
    pub b: f64,
    pub h: f64,
    sp: usize,
    ze: usize,
    /// 0 ist leer, sonst 0x8000 und die Farbe.
    p: Vec<u16>,
    /// Ecken der Huelle des Bemalten, von der Bildmitte aus, in Bildbreiten und -hoehen.
    pub huelle: Vec<(f64, f64)>,
}

fn base64(t: &str) -> Vec<u8> {
    let (mut o, mut u, mut n) = (Vec::with_capacity(t.len() / 4 * 3), 0u32, 0);
    for c in t.bytes() {
        let w = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => break };
        u = u << 6 | w as u32;
        n += 6;
        if n >= 8 { n -= 8; o.push((u >> n) as u8); }
    }
    o
}

impl Maske {
    pub fn lies(t: &str, farbe: bool) -> Option<Maske> {
        let d = base64(t);
        let f = |i: usize| Some(f32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as f64);
        let k = |i: usize| Some(u16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?));
        let (b, h, sp, ze) = (f(0)?, f(4)?, k(8)? as usize, k(10)? as usize);
        let mut p = Vec::with_capacity(sp * ze);
        let (mut i, mut voll) = (12, false);
        while i < d.len() && p.len() < sp * ze {
            let (mut n, mut s) = (0usize, 0);
            loop { let x = *d.get(i)?; i += 1; n |= ((x & 127) as usize) << s; s += 7; if x < 128 { break; } }
            let w = if farbe { i += 2; k(i - 2)? } else { voll as u16 * 0x8000 };
            voll = !voll;
            p.resize((p.len() + n).min(sp * ze), w);
        }
        p.resize(sp * ze, 0);
        let mut m = Maske { b, h, sp, ze, p, huelle: vec![] };
        m.huelle = m.finde_huelle();
        Some(m)
    }
    fn finde_huelle(&self) -> Vec<(f64, f64)> {
        let mut r = vec![];
        for z in 0..self.ze {
            let zeile = &self.p[z * self.sp..][..self.sp];
            let (Some(l), Some(e)) = (zeile.iter().position(|w| *w > 0), zeile.iter().rposition(|w| *w > 0)) else { continue };
            for y in [z, z + 1] { for x in [l, e + 1] { r.push((x as f64 / self.sp as f64 - 0.5, 0.5 - y as f64 / self.ze as f64)); } }
        }
        r.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut o: Vec<(f64, f64)> = vec![];
        for _ in 0..2 {
            let ab = o.len();
            for q in &r {
                while o.len() >= ab + 2 {
                    let (a, b) = (o[o.len() - 2], o[o.len() - 1]);
                    if (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0) > 0.0 { break; }
                    o.pop();
                }
                o.push(*q);
            }
            r.reverse();
        }
        o
    }
    /// Der Bildpunkt an der Stelle `u`, `v`, von der Mitte aus in Bildbreiten.
    fn bei(&self, u: f64, v: f64) -> Option<[u8; 3]> {
        let (x, y) = (((u + 0.5) * self.sp as f64).floor(), ((0.5 - v) * self.ze as f64).floor());
        if x < 0.0 || y < 0.0 || x >= self.sp as f64 || y >= self.ze as f64 { return None; }
        let w = self.p[y as usize * self.sp + x as usize];
        (w > 0).then(|| [(w >> 9 & 31) as u8 * 8 + 4, (w >> 4 & 31) as u8 * 8 + 4, (w & 15) as u8 * 16 + 8])
    }
    /// Dasselbe fuer ein Buehnenbild, das die Buehne fuellt.
    pub fn als_grund(&self, x: f64, y: f64) -> Option<[u8; 3]> {
        let f = (B as f64 / self.b).max(H as f64 / self.h);
        self.bei(x / f / self.b, y / f / self.h)
    }
}

/// Ein Kostuem an seinem Platz: Mitte, Drehung, Seiten, gespiegelt.
pub struct Lage<'a> { pub m: Option<&'a Maske>, pub x: f64, pub y: f64, s: f64, c: f64, b: f64, h: f64, matrix: Option<[f64; 15]>, pub deckt: f64 }

impl<'a> Lage<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn neu(m: Option<&'a Maske>, x: f64, y: f64, dreh: f64, spiegel: bool, b: f64, h: f64, matrix: Option<[f64; 15]>, deckt: f64) -> Self {
        let (s, c) = dreh.to_radians().sin_cos();
        Lage { m, x, y, s, c, b: if spiegel { -b } else { b }, h, matrix, deckt }
    }
    /// Was es auf der Buehne einnimmt: links, rechts, unten, oben.
    pub fn kasten(&self) -> [f64; 4] {
        let leer = [(0.0, 0.0)];
        let ganz = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
        let e: &[(f64, f64)] = match self.m { Some(m) if m.huelle.is_empty() => &leer, Some(m) => &m.huelle, None => &ganz };
        e.iter().fold([f64::MAX, f64::MIN, f64::MAX, f64::MIN], |k, (u, v)| {
            let (u, v) = (u * self.b, v * self.h);
            let (x, y) = (self.x + u * self.c + v * self.s, self.y - u * self.s + v * self.c);
            [k[0].min(x), k[1].max(x), k[2].min(y), k[3].max(y)]
        })
    }
    /// Die Farbe an einem Punkt der Buehne, mit Effekten.
    pub fn bei(&self, x: f64, y: f64) -> Option<[u8; 3]> {
        let (dx, dy) = (x - self.x, y - self.y);
        let c = self.m?.bei((dx * self.c - dy * self.s) / self.b, (dx * self.s + dy * self.c) / self.h)?;
        Some(match &self.matrix {
            None => c,
            Some(m) => [0, 1, 2].map(|z| ((0..3).map(|k| m[z * 5 + k] * c[k] as f64).sum::<f64>() + m[z * 5 + 4] * 255.0).clamp(0.0, 255.0) as u8),
        })
    }
}

/// Die Mitten aller Bildpunkte der Buehne, die in einem Kasten liegen.
pub fn raster(k: [f64; 4]) -> impl Iterator<Item = (f64, f64)> {
    let r = |a: f64, e: f64, g: f64| (a.max(-g).floor() as i32, e.min(g).ceil() as i32);
    let ((x0, x1), (y0, y1)) = (r(k[0], k[1], B as f64 / 2.0), r(k[2], k[3], H as f64 / 2.0));
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x as f64 + 0.5, y as f64 + 0.5)))
}
pub fn schnitt(a: [f64; 4], b: [f64; 4]) -> [f64; 4] { [a[0].max(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].min(b[3])] }

/// Die Zeichenebene des Stifts. Sie entsteht erst, wenn jemand nach Farben fragt.
#[derive(Default)]
pub struct Tinte { p: Vec<([u8; 3], f64)>, pub bis: usize, pub epoche: u32 }

impl Tinte {
    pub fn leere(&mut self, epoche: u32) {
        (self.bis, self.epoche) = (0, epoche);
        self.p.clear();
        self.p.resize(B * H, ([0; 3], 0.0));
    }
    fn stelle(x: f64, y: f64) -> Option<usize> {
        let (x, y) = (x + B as f64 / 2.0, H as f64 / 2.0 - y);
        (x >= 0.0 && y >= 0.0 && x < B as f64 && y < H as f64).then(|| y as usize * B + x as usize)
    }
    pub fn bei(&self, x: f64, y: f64) -> Option<([u8; 3], f64)> { Self::stelle(x, y).and_then(|i| self.p.get(i)).copied().filter(|p| p.1 > 0.0) }
    pub fn tupfe(&mut self, x: f64, y: f64, c: [u8; 3], deckt: f64) {
        let Some(i) = Self::stelle(x, y) else { return };
        let (u, a) = self.p[i];
        let o = deckt + a * (1.0 - deckt);
        if o > 0.0 { self.p[i] = ([0, 1, 2].map(|k| ((c[k] as f64 * deckt + u[k] as f64 * a * (1.0 - deckt)) / o).round() as u8), o); }
    }
    pub fn strich(&mut self, p: [f64; 4], dicke: f64, c: [u8; 3], deckt: f64) {
        let r = dicke.max(1.0) / 2.0;
        let [x1, y1, x2, y2] = p;
        let (dx, dy) = (x2 - x1, y2 - y1);
        let l = dx * dx + dy * dy;
        for (x, y) in raster([x1.min(x2) - r - 1.0, x1.max(x2) + r + 1.0, y1.min(y2) - r - 1.0, y1.max(y2) + r + 1.0]) {
            let t = if l == 0.0 { 0.0 } else { (((x - x1) * dx + (y - y1) * dy) / l).clamp(0.0, 1.0) };
            // Ein duenner Strich zwischen zwei Punkten trifft sonst keinen.
            if (x - x1 - t * dx).hypot(y - y1 - t * dy) <= r.max(0.71) { self.tupfe(x, y, c, deckt); }
        }
    }
}
