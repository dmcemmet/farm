//! A small vector painter for illustrated pictures: smooth curves, tapered ink, layers.
//! Works in design units and renders at whatever density the screen has.
use crate::canvas::{mix, rgb, Img};

pub type P = (f32, f32);
pub fn lerp(a: P, b: P, t: f32) -> P { (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) }

/// Smooth curve through points.
pub fn curve(p: &[P], closed: bool) -> Vec<P> {
    let n = p.len();
    if n < 3 { return p.to_vec() }
    let at = |i: isize| if closed { p[i.rem_euclid(n as isize) as usize] } else { p[i.clamp(0, n as isize - 1) as usize] };
    let mut v = vec![];
    for i in 0..if closed { n } else { n - 1 } as isize {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..10 {
            let t = k as f32 / 10.0;
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            v.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    if !closed { v.push(p[n - 1]) }
    v
}
/// Outline of a brush stroke whose half-width follows `w(0..1)`.
pub fn brush(line: &[P], w: impl Fn(f32) -> f32) -> Vec<P> {
    let n = line.len();
    let (mut l, mut r) = (vec![], vec![]);
    for i in 0..n {
        let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(n - 1)]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let k = w(i as f32 / (n - 1).max(1) as f32) / (dx * dx + dy * dy).sqrt().max(1e-4);
        l.push((line[i].0 - dy * k, line[i].1 + dx * k)); r.push((line[i].0 + dy * k, line[i].1 - dx * k));
    }
    r.reverse(); l.extend(r); l
}

/// One transparent layer, premultiplied.
#[derive(Clone)]
pub struct Layer { pub s: f32, pub w: usize, pub h: usize, px: Vec<[f32; 4]>, cov: Vec<f32>, turn: Turn }
/// A turn of everything painted, about a point: cosine, sine, and the point.
pub type Turn = (f32, f32, P);
pub const STILL: Turn = (1.0, 0.0, (0.0, 0.0));
impl Layer {
    pub fn new(w: f32, h: f32, s: f32) -> Layer { let (w, h) = ((w * s).round() as usize, (h * s).round() as usize); Layer { s, w, h, px: vec![[0.0; 4]; w * h], cov: vec![0.0; w], turn: STILL } }
    pub fn turned(mut self, t: Turn) -> Layer { self.turn = t; self }
    fn there(&self, p: P) -> P { let (c, s, o) = self.turn; let (x, y) = (p.0 - o.0, p.1 - o.1); (o.0 + x * c - y * s, o.1 + x * s + y * c) }
    fn back(&self, p: P) -> P { let (c, s, o) = self.turn; let (x, y) = (p.0 - o.0, p.1 - o.1); (o.0 + x * c + y * s, o.1 - x * s + y * c) }
    fn dot(&mut self, i: usize, c: u32, a: f32, atop: bool) {
        let p = &mut self.px[i];
        let a = if atop { a * p[3] } else { a };
        if a <= 0.0 { return }
        let k = 1.0 - if atop { a / p[3] } else { a };
        for (j, s) in [16, 8, 0].iter().enumerate() { p[j] = p[j] * k + (c >> s & 255) as f32 / 255.0 * a }
        if !atop { p[3] = p[3] * k + a }
    }
    /// Filled polygon, non-zero winding, with accurate edges. `atop` keeps to what is already painted.
    pub fn poly(&mut self, p: &[P], c: u32, a: f32, atop: bool) { self.poly_with(p, atop, |_, _| (c, a)) }
    pub fn poly_with(&mut self, p: &[P], atop: bool, f: impl Fn(f32, f32) -> (u32, f32)) {
        const SUB: usize = 4;
        let s = self.s;
        let moved: Vec<P> = if self.turn.1 != 0.0 { p.iter().map(|q| self.there(*q)).collect() } else { vec![] };
        let p = if moved.is_empty() { p } else { &moved[..] };
        let (y0, y1) = p.iter().fold((f32::MAX, f32::MIN), |b, q| (b.0.min(q.1 * s), b.1.max(q.1 * s)));
        let mut xs: Vec<(f32, i32)> = vec![];
        for y in y0.floor().max(0.0) as usize..(y1.ceil().max(0.0) as usize).min(self.h) {
            let (mut lo, mut hi) = (self.w, 0);
            for k in 0..SUB {
                let fy = y as f32 + (k as f32 + 0.5) / SUB as f32;
                xs.clear();
                for i in 0..p.len() {
                    let (a, b) = (p[i], p[(i + 1) % p.len()]); let (ay, by) = (a.1 * s, b.1 * s);
                    if (ay <= fy) != (by <= fy) { xs.push(((a.0 + (fy / s - a.1) / (b.1 - a.1) * (b.0 - a.0)) * s, if by > ay { 1 } else { -1 })) }
                }
                xs.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut wind = 0; let mut from = 0.0;
                for &(x, d) in &xs {
                    if wind == 0 { from = x }
                    wind += d;
                    if wind == 0 {
                        let (a, b) = (from.clamp(0.0, self.w as f32), x.clamp(0.0, self.w as f32));
                        if b <= a { continue }
                        let (i0, i1) = (a as usize, (b as usize).min(self.w - 1));
                        lo = lo.min(i0); hi = hi.max(i1 + 1);
                        for i in i0..=i1 { self.cov[i] += (b.min(i as f32 + 1.0) - a.max(i as f32)).max(0.0) / SUB as f32 }
                    }
                }
            }
            for x in lo..hi { let v = self.cov[x].min(1.0); self.cov[x] = 0.0; if v > 0.003 { let q = self.back(((x as f32 + 0.5) / s, (y as f32 + 0.5) / s)); let (c, a) = f(q.0, q.1); self.dot(y * self.w + x, c, a * v, atop) } }
        }
    }
    pub fn blob(&mut self, p: &[P], c: u32) { self.poly(&curve(p, true), c, 1.0, false) }
    /// Shape painted only on what is there, for shadows and lights.
    pub fn on(&mut self, p: &[P], c: u32, a: f32) { self.poly(&curve(p, true), c, a, true) }
    /// Ink: a line through points, thickest `w` at `at` (0..1), tapering to nothing at open ends.
    pub fn ink(&mut self, p: &[P], w: f32, at: f32, c: u32, a: f32) { self.poly(&brush(&curve(p, false), |t| w * 0.5 * taper(t, at)), c, a, false) }
    pub fn ink_on(&mut self, p: &[P], w: f32, at: f32, c: u32, a: f32) { self.poly(&brush(&curve(p, false), |t| w * 0.5 * taper(t, at)), c, a, true) }
    /// Even-width line.
    pub fn line(&mut self, p: &[P], w: f32, c: u32) { self.poly(&brush(&curve(p, false), |_| w * 0.5), c, 1.0, false) }
    pub fn line_on(&mut self, p: &[P], w: f32, c: u32, a: f32) { self.poly(&brush(&curve(p, false), |_| w * 0.5), c, a, true) }
    pub fn ell(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) { self.poly(&round(x, y, rx, ry), c, 1.0, false) }
    pub fn ell_on(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32, a: f32) { self.poly(&round(x, y, rx, ry), c, a, true) }
    pub fn ring(&mut self, x: f32, y: f32, rx: f32, ry: f32, w: f32, c: u32) { let mut p = round(x, y, rx, ry); p.push(p[0]); self.poly(&brush(&p, |_| w * 0.5), c, 1.0, false) }
    /// Soft-edged patch of colour on what is there.
    pub fn glow(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32, a: f32) { self.poly_with(&round(x, y, rx, ry), true, |px, py| { let d = 1.0 - (((px - x) / rx).powi(2) + ((py - y) / ry).powi(2)).min(1.0); (c, a * d * d * (3.0 - 2.0 * d)) }) }
    /// Colour everything already painted.
    pub fn wash(&mut self, f: impl Fn(f32, f32) -> (u32, f32)) { for y in 0..self.h { for x in 0..self.w { let i = y * self.w + x; if self.px[i][3] > 0.0 { let q = self.back(((x as f32 + 0.5) / self.s, (y as f32 + 0.5) / self.s)); let (c, a) = f(q.0, q.1); self.dot(i, c, a.clamp(0.0, 1.0), true) } } } }
    /// Ink line of the given width around the whole layer.
    pub fn contour(&mut self, w: f32, c: u32) {
        let r = w * self.s; let n = r.ceil() as i32;
        let a: Vec<f32> = self.px.iter().map(|p| p[3]).collect();
        let kern: Vec<(i32, i32, f32)> = (-n..=n).flat_map(|y| (-n..=n).map(move |x| (x, y))).filter_map(|(x, y)| { let k = (r + 0.5 - ((x * x + y * y) as f32).sqrt()).clamp(0.0, 1.0); (k > 0.0).then_some((x, y, k)) }).collect();
        let (cw, chh) = (self.w as i32, self.h as i32);
        for y in 0..chh { for x in 0..cw {
            let i = (y * cw + x) as usize;
            if a[i] >= 0.999 { continue }
            let mut m = 0f32;
            for &(dx, dy, k) in &kern { let (u, v) = (x + dx, y + dy); if u >= 0 && v >= 0 && u < cw && v < chh { m = m.max(a[(v * cw + u) as usize] * k) } }
            if m <= 0.0 { continue }
            // slide it underneath
            let p = &mut self.px[i]; let add = m * (1.0 - p[3]);
            for (j, s) in [16, 8, 0].iter().enumerate() { p[j] += (c >> s & 255) as f32 / 255.0 * add }
            p[3] += add;
        } }
    }
    pub fn over(&mut self, o: &Layer) { for (d, s) in self.px.iter_mut().zip(&o.px) { let k = 1.0 - s[3]; for j in 0..4 { d[j] = d[j] * k + s[j] } } }
    /// Rub out inside a shape.
    pub fn erase(&mut self, p: &[P]) { let mut m = Layer::new(self.w as f32 / self.s, self.h as f32 / self.s, self.s).turned(self.turn); m.poly(p, 0, 1.0, false); for (d, s) in self.px.iter_mut().zip(&m.px) { for v in d.iter_mut() { *v *= 1.0 - s[3] } } }
    /// This layer's silhouette shifted and laid as shade onto another.
    pub fn cast(&self, to: &mut Layer, dx: f32, dy: f32, c: u32, a: f32) { let (ox, oy) = ((dx * self.s) as i32, (dy * self.s) as i32); for y in 0..self.h as i32 { for x in 0..self.w as i32 { let (u, v) = (x - ox, y - oy); if u < 0 || v < 0 || u >= self.w as i32 || v >= self.h as i32 { continue } let k = self.px[(v * self.w as i32 + u) as usize][3]; if k > 0.0 { to.dot((y * self.w as i32 + x) as usize, c, a * k, true) } } } }
    pub fn image(&self) -> Img { let mut im = Img::new(self.w as i32, self.h as i32); for (o, p) in im.px.iter_mut().zip(&self.px) { if p[3] > 0.004 { let q = |v: f32| (v / p[3] * 255.0).round().clamp(0.0, 255.0) as u32; *o = ((p[3] * 255.0).round() as u32) << 24 | q(p[0]) << 16 | q(p[1]) << 8 | q(p[2]) } } im }
}
fn taper(t: f32, at: f32) -> f32 { let k = if t < at { t / at.max(0.001) } else { (1.0 - t) / (1.0 - at).max(0.001) }; k.clamp(0.0, 1.0).powf(0.7) }
pub fn round(x: f32, y: f32, rx: f32, ry: f32) -> Vec<P> { (0..40).map(|i| { let a = i as f32 * std::f32::consts::TAU / 40.0; (x + a.cos() * rx, y + a.sin() * ry) }).collect() }

/// Shadow, light and ink partners of a colour: shadows cool and deepen, lights warm.
pub fn sh(c: u32) -> u32 { mix(mix(rgb(0), rgb(c), 0.74), rgb(0x4a3a86), 0.20) }
pub fn hi(c: u32) -> u32 { mix(rgb(c), rgb(0xfff2d0), 0.38) }
pub fn ln(c: u32) -> u32 { mix(mix(rgb(0), rgb(c), 0.34), rgb(0x3b2335), 0.55) }
