//! Dialogue portraits: illustrated busts in smooth ink and flat colour, turned a little towards
//! the text. Unlike the world they are not pixel art; they are painted at the screen's own density.
use crate::canvas::{mix, rgb, Img};
use crate::paint::*;
use sim::data::Look;

/// Design size, in game pixels.
pub const SIZE: i32 = 96;
const LW: f32 = 0.52;

fn skin_sh(c: u32) -> u32 { let l = ((c >> 16 & 255) + (c >> 8 & 255)) as f32 / 510.0; mix(mix(rgb(0), rgb(c), 0.68 + 0.2 * l), rgb(0xb0485e), 0.18 + 0.12 * l) }

/// A lock of hair from root to tip, inked on both sides.
struct Hair { base: u32, sh: u32, hi: u32, ln: u32 }
impl Hair {
    fn of(c: u32) -> Hair { Hair { base: rgb(c), sh: sh(c), hi: hi(c), ln: ln(c) } }
    /// `w` is half the width at its fullest.
    fn lock(&self, l: &mut Layer, p: &[P], w: f32) {
        let c = curve(p, false);
        let prof = |t: f32| w * ((1.0 - t).powf(0.75) * (0.62 + 1.1 * t).min(1.0)).max(0.0);
        let b = brush(&c, prof);
        l.poly(&b, self.base, 1.0, false);
        let n = c.len();
        // shade the side away from the light, glint on the near one
        let side = |k0: f32, k1: f32, from: f32, to: f32| -> Vec<P> { let b2 = |k: f32| -> Vec<P> { (0..n).filter(|i| { let t = *i as f32 / (n - 1) as f32; t >= from && t <= to }).map(|i| { let (a, z) = (c[i.saturating_sub(1)], c[(i + 1).min(n - 1)]); let (dx, dy) = (z.0 - a.0, z.1 - a.1); let q = k * prof(i as f32 / (n - 1) as f32) / (dx * dx + dy * dy).sqrt().max(1e-4); let s = if dy >= 0.0 { 1.0 } else { -1.0 }; (c[i].0 + dy * q * s, c[i].1 - dx * q * s) }).collect() }; let mut v = b2(k0); let mut r = b2(k1); r.reverse(); v.extend(r); v };
        l.poly(&side(0.30, 1.0, 0.0, 1.0), self.sh, 0.9, true);
        l.poly(&side(-0.62, -0.18, 0.24, 0.50), self.hi, 0.75, true);
        for s in [1.0f32, -1.0] { let e: Vec<P> = side(s * 0.96, s, 0.10, 1.0); let h = e.len() / 2; if h > 2 { l.poly(&brush(&e[..h], |t| 0.21 * (t * 6.0).min(1.0)), self.ln, 0.9, false) } }
    }
}

/// Moods: "", happy, sad, angry, surprised, love. `s` is screen pixels per game pixel.
pub fn portrait(l: &Look, mood: &str, s: i32) -> Img {
    let s = s.clamp(1, 5) as f32;
    let new = || Layer::new(SIZE as f32, SIZE as f32, s);
    let mut out = new();
    let has = |k: &str| l.has(k);
    let hs = l.hair.as_str();
    let (child, elder) = (l.build == "child", l.build == "elder");
    let fem = matches!(hs, "ponytail" | "long" | "bob" | "bun" | "braid" | "pigtails" | "updo" | "messybun" | "crownbraid" | "wild" | "locs" | "flow") || l.top == "dress" || has("eyepatch");
    let big = matches!(l.build.as_str(), "broad" | "stout" | "stocky");
    let hat = l.acc.iter().any(|a| a.starts_with("hat_")) || has("turban") || has("kerchief");
    let (skin, ssh, shi, sln) = (rgb(l.skin), skin_sh(l.skin), mix(rgb(l.skin), rgb(0xfff4e4), 0.45), mix(skin_sh(l.skin), rgb(0x4a1c30), 0.62));
    let ink = rgb(0x35202f);
    let gold = 0xe8b84c;
    let red = 0xc84a48;

    // ---- the head
    let cx = 46.0f32;
    let (mut crown, mut chin, mut fw, mut jw, mut cw) = if child { (25.0f32, 64.0f32, 17.4f32, 13.6f32, 4.2f32) } else if fem { (19.0, 62.0, 15.8, 11.4, 3.0) } else { (17.0, 63.0, 15.8, 12.8, 5.0) };
    if has("round") { fw += 1.3; jw += 1.9; cw += 1.0; chin -= 1.4 }
    if has("square") { jw += if fem { 1.0 } else { 1.7 }; cw += 1.6 }
    if has("sharp") { jw -= 0.8; cw -= 0.9 }
    if has("long") { chin += 1.8; jw -= 0.3 }
    if big { fw += 0.6; jw += 1.0; cw += 0.8 }
    if elder { crown += 2.0; jw -= 0.5 }
    if hat && !has("kerchief") { crown += 3.0; chin += 2.0 }
    let len = chin - crown;
    let ey = crown + len * if child { 0.625 } else { 0.575 };
    let fx = cx + 2.8; // the face looks to our right
    let my = chin - len * if child { 0.165 } else { 0.185 };
    let ny = ey + len * if child { 0.125 } else { 0.165 };
    let hc = Hair::of(l.haircol);
    let back = Hair { base: mix(hc.base, hc.sh, 0.72), sh: mix(hc.sh, hc.ln, 0.35), hi: mix(hc.base, hc.sh, 0.2), ln: hc.ln };
    let at = |x: f32, y: f32| (cx + x, crown + y);

    // ---------------------------------------------------------------- behind the shoulders
    if has("wings") { let mut w = new(); for k in [-1.0f32, 1.0] { w.blob(&[(cx + k * 9.0, 78.0), (cx + k * 22.0, 40.0), (cx + k * 42.0, 20.0), (cx + k * 50.0, 34.0), (cx + k * 44.0, 60.0), (cx + k * 28.0, 78.0)], 0xf2eaff); w.blob(&[(cx + k * 10.0, 80.0), (cx + k * 34.0, 74.0), (cx + k * 46.0, 84.0), (cx + k * 34.0, 99.0)], 0xd6c4f4); for (x, y, r) in [(38.0, 40.0, 6.0), (36.0, 86.0, 4.0)] { w.ell(cx + k * x, y, r, r, 0xa98cda); w.ell(cx + k * x, y, r * 0.68, r * 0.68, 0xffd878); w.ell(cx + k * x - 1.0, y - 1.0, r * 0.25, r * 0.25, 0xffffff) } for e in 0..5 { w.ink_on(&[(cx + k * 12.0, 74.0), (cx + k * (26.0 + e as f32 * 3.0), 50.0 + e as f32 * 3.0), (cx + k * (36.0 + e as f32 * 3.0), 26.0 + e as f32 * 11.0)], 0.6, 0.2, 0xb8a4e0, 0.8) } } w.contour(LW, 0x7a68a8); out.over(&w) }
    if has("lute") { let mut w = new(); w.line(&[(68.0, 99.0), (85.0, 48.0)], 5.0, 0x9a6038); w.line(&[(67.6, 99.0), (84.6, 48.0)], 1.6, 0xc89058); w.line(&[(84.5, 49.0), (91.0, 36.0)], 6.0, 0x5e3a28); for k in 0..3 { let (x, y) = (85.0 + k as f32 * 2.4, 46.0 - k as f32 * 4.0); w.ell(x - 4.0, y - 1.5, 1.3, 1.0, gold); w.ell(x + 4.4, y + 1.0, 1.3, 1.0, gold) } for k in 0..3 { w.line(&[(68.0 + k as f32, 99.0), (86.0 + k as f32 * 0.8, 44.0)], 0.22, 0xf4ecd8) } w.contour(LW, ln(0x7a4a30)); out.over(&w) }
    if has("feather") { let mut w = new(); let c = [at(-13.0, 10.0), at(-20.0, -4.0), at(-22.0, -17.0)]; w.poly(&brush(&curve(&c, false), |t| 3.6 * (t * 3.0).min(1.0) * (1.0 - t * t)), 0x3fae98, 1.0, false); w.poly(&brush(&curve(&c, false), |t| 1.4 * (1.0 - t)), 0x8ae0c8, 1.0, true); w.line(&c, 0.4, 0xf0fff8); w.contour(LW, ln(0x2a7a6a)); out.over(&w) }

    // ---------------------------------------------------------------- hair behind
    let mut h = new();
    let (sx0, sx1) = (fw + 2.6, fw + 1.4); // skull half widths either side
    let skull = |h: &mut Layer, v: f32| h.blob(&[at(-sx0 - v, 17.0), at(-sx0 * 0.8 - v * 0.7, 2.0), at(0.0, -4.0 - v), at(sx1 * 0.82 + v * 0.7, 1.0), at(sx1 + v, 16.0), at(sx1 - 2.0, 30.0), at(-sx0 + 2.0, 30.0)], back.base);
    let fall = |h: &mut Layer, p: &[(f32, f32, f32, f32, f32, f32, f32)]| for &(x0, y0, x1, y1, x2, y2, w) in p { back.lock(h, &[at(x0, y0), at(x1, y1), at(x2, y2)], w) };
    let c = chin - crown; // locks measured against the chin
    match hs {
        "bald" | "balding" | "crew" | "mohawk" => {}
        "long" | "flow" => { let e = if hs == "flow" { 9.0 } else { 2.0 }; skull(&mut h, 1.0); fall(&mut h, &[(-15.0, 8.0, -22.0 - e * 0.6, c * 0.8, -21.0 - e, c + 40.0, 7.5), (15.0, 8.0, 20.0 + e * 0.6, c * 0.8, 20.0 + e, c + 40.0, 7.0), (-10.0, 10.0, -14.0 - e * 0.3, c * 0.8, -13.0 - e * 0.4, c + 42.0, 7.0), (10.0, 10.0, 14.0 + e * 0.2, c * 0.8, 13.0 + e * 0.3, c + 42.0, 7.0), (0.0, 20.0, 0.0, c, 0.0, c + 40.0, 9.0)]) }
        "wild" => { skull(&mut h, 3.5); fall(&mut h, &[(-14.0, 6.0, -31.0, c * 0.55, -25.0, c + 6.0, 6.5), (-15.0, 12.0, -27.0, c * 0.9, -34.0, c + 24.0, 7.0), (-12.0, 16.0, -20.0, c, -19.0, c + 34.0, 8.0), (14.0, 6.0, 30.0, c * 0.5, 25.0, c + 2.0, 6.0), (14.0, 12.0, 26.0, c * 0.9, 34.0, c + 22.0, 7.0), (12.0, 16.0, 19.0, c, 19.0, c + 34.0, 8.0), (0.0, 20.0, 0.0, c, 0.0, c + 30.0, 10.0), (-10.0, 0.0, -24.0, 2.0, -29.0, 12.0, 4.0), (10.0, 0.0, 22.0, 0.0, 28.0, 9.0, 4.0)]) }
        "wavy" => { skull(&mut h, 2.2); for (x, w) in [(-1.0f32, 6.6f32), (1.0, 6.2)] { back.lock(&mut h, &[at(x * 14.0, 8.0), at(x * 22.0, c * 0.45), at(x * 17.5, c * 0.72), at(x * 24.0, c + 3.0), at(x * 16.0, c + 14.0)], w); back.lock(&mut h, &[at(x * 9.0, 12.0), at(x * 17.0, c * 0.6), at(x * 11.0, c * 0.9), at(x * 17.0, c + 10.0), at(x * 9.0, c + 17.0)], w) } }
        "curly" | "afro" => { let (r, n, q) = if hs == "afro" { (11.0, 22, 6.6) } else { (5.0, 20, 5.0) }; h.ell(cx, crown + 15.0, fw + r, 19.0 + r * 0.7, back.base); for i in 0..n { let a = i as f32 * std::f32::consts::TAU / n as f32; let (x, y) = (cx + a.cos() * (fw + r), crown + 15.0 + a.sin() * (19.0 + r * 0.7)); h.ell(x, y, q, q, back.base) } for i in 0..n * 2 { let a = i as f32 * 2.4; let d = ((i as f32 + 3.0) / (n as f32 * 2.0)).sqrt(); let (x, y) = (cx + a.cos() * (fw + r) * d, crown + 15.0 + a.sin() * (20.0 + r * 0.7) * d); h.ink_on(&[(x - 2.6, y + 0.6), (x, y - 1.8), (x + 2.4, y + 0.8)], 0.7, 0.5, if x < cx - 2.0 && y < crown + 14.0 { back.hi } else { back.sh }, 0.9) } }
        "bob" => { skull(&mut h, 1.8); fall(&mut h, &[(-15.0, 8.0, -23.0, c * 0.6, -16.0, c + 7.0, 6.5), (14.0, 8.0, 21.0, c * 0.6, 15.0, c + 6.0, 6.0), (-6.0, 16.0, -11.0, c * 0.8, -7.0, c + 5.0, 8.0), (6.0, 16.0, 11.0, c * 0.8, 8.0, c + 5.0, 8.0)]) }
        "locs" => { skull(&mut h, 0.6); for i in 0..11 { let u = i as f32 / 5.0 - 1.0; let p = [at(u * 13.0, 4.0 + u * u * 6.0), at(u * 21.0, c * 0.6), at(u * 23.0, c + 14.0 + (i % 3) as f32 * 3.0)]; h.line(&p, 4.6, back.base); h.line_on(&[(p[0].0 - 0.9, p[0].1), (p[1].0 - 0.9, p[1].1), (p[2].0 - 0.9, p[2].1)], 1.1, back.hi, 0.7); let q = curve(&p, false); for k in (3..q.len()).step_by(2) { h.line_on(&[(q[k].0 - 2.3, q[k].1 - 0.6), (q[k].0 + 2.3, q[k].1 + 0.5)], 0.35, back.ln, 0.55) } h.line_on(&[(p[0].0 + 2.3, p[0].1), (p[1].0 + 2.3, p[1].1), (p[2].0 + 2.3, p[2].1)], 0.6, back.ln, 1.0); if i % 4 == 1 { h.ell(p[2].0, p[2].1 - 6.0, 2.6, 1.4, gold) } } }
        _ => { skull(&mut h, 0.6); fall(&mut h, &[(-12.0, 14.0, -17.0, c * 0.6, -11.0, c - 5.0, 5.5), (12.0, 14.0, 15.5, c * 0.6, 11.0, c - 6.0, 5.0), (0.0, 20.0, 0.0, c * 0.7, 0.0, c - 2.0, 12.0)]) }
    }
    match hs {
        "ponytail" => { for (a, b, d, w) in [(28.0, 30.0, 24.0, 6.6), (32.0, 28.0, 33.0, 5.6), (25.0, 22.0, 20.0, 4.6)] { hc.lock(&mut h, &[at(14.0, 4.0), at(a, 2.0), at(b + 4.0, c * 0.55), at(d, c + 14.0)], w) } h.ell(cx + 15.5, crown + 5.0, 2.6, 3.4, gold); h.ell(cx + 15.0, crown + 4.0, 1.0, 1.4, 0xffeab0) }
        "pigtails" => for k in [-1.0f32, 1.0] { for (a, b, w) in [(30.0, 25.0, 6.4), (24.0, 20.0, 5.0)] { hc.lock(&mut h, &[at(k * 15.0, 9.0), at(k * a, 10.0), at(k * (a + 2.0), c * 0.72), at(k * b, c + 9.0)], w) } h.ell(cx + k * 17.5, crown + 10.0, 2.6, 3.2, red); h.ell(cx + k * 17.5 - 0.7, crown + 9.0, 1.0, 1.2, hi(red)) },
        "bun" | "messybun" | "updo" => { let mut b = new(); let (x, y, r) = match hs { "bun" => (4.0, -5.0, 8.6), "messybun" => (6.0, -5.0, 9.4), _ => (3.0, -3.0, 13.0) }; b.blob(&[at(x - r * 1.1, y + 2.0), at(x - r * 0.7, y - r * 0.75), at(x + r * 0.2, y - r * 0.95), at(x + r, y - r * 0.35), at(x + r * 0.95, y + r * 0.6), at(x, y + r)], hc.base); b.on(&[at(x + r * 0.2, y - r), at(x + r * 0.55, y), at(x + 0.5, y + r), at(x + r * 1.5, y + r), at(x + r * 1.5, y - r)], hc.sh, 0.85); for k in 0..4 { let e = k as f32 * r * 0.36 - r * 0.6; b.ink_on(&[at(x + e - 1.5, y + r * 0.8), at(x + e + 0.8, y - 1.0), at(x + e + r * 0.5, y - r * 0.8)], 0.6, 0.5, hc.ln, 0.65) } b.ink_on(&[at(x - r * 0.75, y - 1.0), at(x - r * 0.45, y - r * 0.55), at(x, y - r * 0.72)], 1.8, 0.5, hc.hi, 0.8); if hs == "messybun" { for p in [[(-3.0, -6.0), (-7.0, -10.0), (-9.0, -9.0)], [(6.0, -12.0), (8.0, -17.0), (12.0, -17.0)], [(14.0, -8.0), (18.0, -10.0), (20.0, -6.0)]] { hc.lock(&mut b, &p.map(|q| at(q.0, q.1)), 1.5) } } b.contour(LW, hc.ln); if hs == "messybun" { b.line(&[at(-8.0, -11.0), at(21.0, 3.0)], 1.5, gold); b.line(&[at(-8.0, -11.3), at(21.0, 2.7)], 0.5, 0xfff0b8) } h.over(&b) }
        "locs" => { let mut b = new(); for i in 0..5 { let u = i as f32 / 2.0 - 1.0; b.line(&[at(u * 11.0 - 1.0, 2.0), at(u * 9.0, -7.0 + u * u * 3.0), at(u * 7.0 + 5.0, -8.0 + u * u * 5.0), at(u * 9.0 + 3.0, 2.0)], 4.6, hc.base); b.ink_on(&[at(u * 11.0, 0.0), at(u * 9.0 + 0.6, -6.0 + u * u * 3.0)], 1.0, 0.5, hc.hi, 0.6) } b.contour(LW, hc.ln); b.line(&[at(-11.0, 1.0), at(0.0, -1.5), at(12.0, 1.0)], 1.8, gold); h.over(&b) }
        _ => {}
    }
    h.contour(LW, hc.ln);
    out.over(&h);

    // ---------------------------------------------------------------- neck and shoulders
    let nw = match l.build.as_str() { "broad" => 9.6, "stout" | "stocky" => 8.6, "child" => 4.9, "elder" => 5.8, _ => if fem { 5.5 } else { 7.2 } };
    let sw = match l.build.as_str() { "broad" => 41.0, "stout" => 40.0, "stocky" => 37.0, "child" => 24.0, "petite" => 27.0, "elder" => 29.0, "lanky" => 32.0, _ => if fem { 29.0 } else { 35.0 } };
    let sy = chin + if child { 6.0 } else if big { 7.5 } else { 9.5 };
    let nx = cx + 0.6;
    let mut b = new();
    b.blob(&[(nx - nw, chin - 14.0), (nx + nw, chin - 14.0), (nx + nw - 0.4, sy - 5.0), (nx + nw + 3.0, sy - 1.0), (nx + nw + 13.0, sy + 4.0), (nx + 10.0, sy + 24.0), (nx - 10.0, sy + 24.0), (nx - nw - 13.0, sy + 4.0), (nx - nw - 3.0, sy - 1.0), (nx - nw + 0.4, sy - 5.0)], skin);
    // cast shadow of the jaw, crisp
    b.on(&[(nx - nw - 2.0, chin - 16.0), (nx + nw + 2.0, chin - 16.0), (nx + nw + 3.0, sy + 1.0), (nx + nw * 0.55, sy - 1.0), (fx + 1.5, chin + 5.2), (nx - nw * 0.6, chin + 1.8), (nx - nw - 1.0, chin - 3.5)], ssh, 1.0);
    b.ink_on(&[(nx + nw * 0.5, sy - 5.0), (nx + 2.2, sy + 1.0), (nx + 1.4, sy + 3.6)], 0.7, 0.6, ssh, 1.0);
    b.ink_on(&[(nx - 2.0, sy + 3.4), (nx - 7.0, sy + 2.0), (nx - 14.0, sy + 3.0)], 0.7, 0.2, ssh, 1.0); b.ink_on(&[(nx + 3.0, sy + 3.4), (nx + 8.0, sy + 2.0), (nx + 14.0, sy + 3.0)], 0.7, 0.2, ssh, 1.0);
    if has("tattoo") { for k in 0..3 { let y = sy - 6.0 + k as f32 * 2.6; b.ink_on(&[(nx - nw + 0.2, y), (nx - nw + 3.0, y - 1.4), (nx - 1.0, y + 1.2)], 0.8, 0.4, 0x35607a, 0.9) } }
    b.contour(LW, sln);

    let top = l.topcol; let und = l.under;
    let vest = |c: u32| Hair::of(c);
    let _ = vest;
    // a garment: silhouette, folds, light from upper left
    let cloth = |p: &[P], c: u32, folds: bool| -> Layer {
        let mut g = new();
        g.poly(&curve(p, true), rgb(c), 1.0, false);
        let (s1, h1) = (sh(c), hi(c));
        if folds {
            g.on(&[(nx + sw * 0.40, sy), (nx + sw * 0.62, sy + 10.0), (nx + sw * 0.50, sy + 24.0), (nx + sw * 0.62, 104.0), (nx + sw + 12.0, 104.0), (nx + sw + 10.0, sy)], s1, 0.9);
            g.on(&[(nx - sw * 0.55, sy + 9.0), (nx - sw * 0.60, sy + 20.0), (nx - sw * 0.52, 104.0), (nx - sw * 0.68, 104.0), (nx - sw * 0.70, sy + 20.0)], s1, 0.75);
            g.on(&[(nx + 4.0, sy + 14.0), (nx + 9.0, sy + 22.0), (nx + 7.0, 104.0), (nx + 13.0, 104.0), (nx + 13.0, sy + 24.0)], s1, 0.6);
            g.on(&[(nx - sw * 0.92, sy + 12.0), (nx - sw * 0.70, sy + 5.0), (nx - sw * 0.46, sy + 2.5), (nx - sw * 0.66, sy + 8.0), (nx - sw * 0.84, sy + 18.0)], h1, 0.7);
        }
        g.wash(|_, y| (s1, ((y - 78.0) / 60.0).clamp(0.0, 0.3)));
        g
    };
    let torso = |nk: f32, dip: f32| -> Vec<P> { vec![(nx - nk, sy - 1.5), (nx - sw * 0.62, sy + 2.6), (nx - sw * 0.92, sy + 7.0), (nx - sw - 0.5, sy + 17.0), (nx - sw - 2.0, 106.0), (nx, 110.0), (nx + sw + 1.0, 106.0), (nx + sw - 0.5, sy + 17.0), (nx + sw * 0.90, sy + 7.0), (nx + sw * 0.60, sy + 2.6), (nx + nk, sy - 1.5), (nx + nk * 0.55, sy + dip * 0.6), (nx, sy + dip), (nx - nk * 0.55, sy + dip * 0.6)] };
    let main = match l.top.as_str() { "overalls" | "apron" | "vest" => und, _ => top };
    let (nk, dip) = match l.top.as_str() { "dress" => (nw + 6.0, 9.0), "coat" => (nw + 3.0, 26.0), "robe" => (nw + 3.0, 19.0), "vest" => (nw + 2.0, 10.0), "sweater" => (nw + 2.0, 3.0), "overalls" => (nw + 3.0, 5.0), _ => (nw + 2.0, 9.0) };
    if matches!(l.top.as_str(), "coat" | "robe") { let mut u = cloth(&torso(nw + 1.0, 9.0), und, false); u.line_on(&[(nx + 0.6, sy + 8.0), (nx + 0.6, 98.0)], 0.5, ln(und), 0.8); for k in 0..3 { u.ell(nx + 2.4, sy + 14.0 + k as f32 * 6.4, 0.9, 0.9, ln(und)) } u.contour(LW, ln(und)); b.over(&u) }
    let mut g = cloth(&torso(nk, dip), main, true);
    if has("plaid") { let (d, e) = (sh(main), hi(main)); for k in -8..9 { let x = nx + k as f32 * 7.0; g.line_on(&[(x - 1.0, sy - 4.0), (x + k as f32 * 0.5, 100.0)], 2.4, d, 0.6); g.line_on(&[(x + 3.4, sy - 4.0), (x + 3.4 + k as f32 * 0.5, 100.0)], 0.5, e, 0.6) } for k in 0..6 { let y = sy + k as f32 * 7.0; g.line_on(&[(2.0, y + 6.0), (nx, y), (96.0, y + 6.0)], 2.4, d, 0.6); g.line_on(&[(2.0, y + 9.4), (nx, y + 3.4), (96.0, y + 9.4)], 0.5, e, 0.6) } }
    if has("pattern") { for i in 0..40 { let (x, y) = (nx - 34.0 + (i % 9) as f32 * 8.6 + (i / 9 % 2) as f32 * 4.3, sy + 6.0 + (i / 9) as f32 * 7.0); g.on(&[(x, y - 1.8), (x + 1.3, y), (x, y + 1.8), (x - 1.3, y)], gold, 1.0) } }
    // sleeves
    for k in [-1.0f32, 1.0] { g.ink_on(&[(nx + k * sw * 0.70, sy + 15.0), (nx + k * sw * 0.66, sy + 24.0), (nx + k * sw * 0.68, 100.0)], 0.7, 0.9, ln(main), 0.9) }
    match l.top.as_str() {
        "sweater" => { let r = [(nx - nw - 1.6, chin - 0.5), (nx + nw + 1.6, chin - 0.5), (nx + nw + 3.6, sy + 2.5), (nx, sy + 5.5), (nx - nw - 3.6, sy + 2.5)]; let mut u = new(); u.blob(&r, main); u.on(&[(nx + 2.0, chin - 3.0), (nx + 4.0, sy + 7.0), (nx + 20.0, sy + 6.0), (nx + 20.0, chin - 3.0)], sh(main), 0.85); u.on(&[(nx - 12.0, chin - 2.0), (nx + 12.0, chin - 2.0), (nx + 10.0, chin + 2.6), (nx - 8.0, chin + 1.6)], sh(main), 0.6); for i in -6..7 { u.ink_on(&[(nx + i as f32 * 1.7, chin - 1.0), (nx + i as f32 * 2.0, sy + 5.0)], 0.4, 0.5, ln(main), 0.55) } u.contour(LW, ln(main)); let c2 = if child { 0xc84838 } else { und }; for row in 0..2 { let y = sy + 14.0 + row as f32 * 9.0; let p: Vec<P> = (0..22).map(|i| (nx - 42.0 + i as f32 * 4.0, y + (i % 2) as f32 * 3.4)).collect(); g.poly(&brush(&p, |_| 0.8), if row == 0 { c2 } else { hi(main) }, 0.9, true) } g.contour(LW, ln(main)); b.over(&g); b.over(&u); g = new() }
        "shirt" | "vest" | "apron" | "coat" | "robe" | "dress" | "overalls" => {}
        _ => {}
    }
    g.contour(LW, ln(main));
    b.over(&g);
    let collar = |b: &mut Layer, c: u32| { let mut u = new(); u.blob(&[(nx - nw - 0.6, sy - 7.0), (nx - nw - 5.0, sy - 0.5), (nx - nw - 1.0, sy + 6.5), (nx - 0.4, sy + 9.0), (nx - 2.6, sy + 2.0)], c); u.blob(&[(nx + nw + 0.6, sy - 7.0), (nx + nw + 5.0, sy - 0.5), (nx + nw + 1.0, sy + 6.5), (nx + 1.2, sy + 9.0), (nx + 3.0, sy + 2.0)], mix(rgb(c), sh(c), 0.55)); u.contour(LW, ln(c)); b.over(&u) };
    match l.top.as_str() {
        "shirt" => { collar(&mut b, und); b.line(&[(nx + 0.4, sy + 9.0), (nx + 0.4, 98.0)], 0.45, ln(main)); for k in 0..3 { b.ell(nx + 2.2, sy + 14.0 + k as f32 * 6.4, 0.9, 0.9, hi(und)) } }
        "coat" => { collar(&mut b, und); for (k, dark) in [(-1.0f32, 0.0f32), (1.0, 0.55)] { let mut u = new(); u.poly(&[(nx + k * (nw + 1.5), sy - 5.0), (nx + k * (nw + 12.0), sy + 2.0), (nx + k * (nw + 13.5), sy + 13.0), (nx + k * (nw + 7.5), sy + 13.4), (nx + k * (nw + 8.0), sy + 17.0), (nx + k * 3.6, 100.0), (nx + k * 2.4, 100.0), (nx + k * (nw + 0.6), sy + 12.0)], mix(mix(rgb(top), hi(top), 0.35), sh(top), dark), 1.0, false); u.contour(LW, ln(top)); b.over(&u) } }
        "robe" => for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.6)] { let mut u = new(); u.poly(&brush(&curve(&[(nx + k * (nw + 2.0), sy - 6.0), (nx + k * (nw - 0.5), sy + 6.0), (nx + k * 0.5, sy + 19.0)], false), |_| 2.4), mix(rgb(und), sh(und), d), 1.0, false); u.contour(LW, ln(und)); b.over(&u) },
        "vest" => { collar(&mut b, und); for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.6)] { let mut u = new(); u.blob(&[(nx + k * (nw + 4.0), sy - 1.5), (nx + k * sw * 0.60, sy + 3.0), (nx + k * sw * 0.62, sy + 14.0), (nx + k * sw * 0.66, 106.0), (nx + k * 1.4, 106.0), (nx + k * 1.6, sy + 18.0), (nx + k * 6.0, sy + 9.0)], mix(rgb(top), sh(top), d)); if k < 0.0 { u.on(&[(nx - sw * 0.58, sy + 6.0), (nx - sw * 0.40, sy + 3.0), (nx - sw * 0.44, sy + 18.0), (nx - sw * 0.56, sy + 26.0)], hi(top), 0.55) } u.contour(LW, ln(top)); b.over(&u); for j in 0..3 { b.ell(nx + k * 4.2, sy + 20.0 + j as f32 * 5.6, 1.0, 1.0, gold) } } }
        "overalls" | "apron" => {
            if l.top == "apron" { collar(&mut b, und) }
            let y = sy + if l.top == "apron" { 11.0 } else { 13.0 };
            for k in [-1.0f32, 1.0] { let mut u = new(); u.poly(&brush(&curve(&[(nx + k * (nw + 7.0), sy - 0.6), (nx + k * (nw + 6.6), sy + 6.0), (nx + k * 11.5, y + 3.0)], false), |_| 2.2), if k < 0.0 { rgb(top) } else { sh(top) }, 1.0, false); u.contour(LW, ln(top)); b.over(&u) }
            let mut u = new(); u.blob(&[(nx - 14.0, y), (nx, y + 0.8), (nx + 14.0, y), (nx + 15.0, y + 12.0), (nx + 19.0, 108.0), (nx - 19.0, 108.0), (nx - 15.0, y + 12.0)], top);
            u.on(&[(nx + 6.0, y - 3.0), (nx + 9.0, y + 10.0), (nx + 6.0, 108.0), (nx + 26.0, 108.0), (nx + 22.0, y - 3.0)], sh(top), 0.8); u.line_on(&[(nx - 15.0, y + 1.8), (nx, y + 2.6), (nx + 15.0, y + 1.8)], 0.4, ln(top), 0.6);
            u.line_on(&[(nx - 7.0, y + 9.0), (nx + 7.0, y + 9.0)], 1.4, hi(top), 0.8); u.line_on(&[(nx - 7.0, y + 9.4), (nx - 6.0, y + 20.0), (nx + 6.0, y + 20.0), (nx + 7.0, y + 9.4)], 0.45, ln(top), 0.7); u.contour(LW, ln(top)); b.over(&u);
            if l.top == "overalls" { for k in [-1.0f32, 1.0] { b.ell(nx + k * 11.6, y + 3.0, 2.0, 2.0, ln(gold)); b.ell(nx + k * 11.6, y + 3.0, 1.5, 1.5, gold); b.ell(nx + k * 11.6 - 0.5, y + 2.4, 0.5, 0.5, 0xfff4c8) } }
        }
        "dress" => { let mut u = new(); for i in 0..9 { let t = i as f32 / 4.0 - 1.0; u.ell(nx + t * (nw + 9.0), sy + 7.6 - t * t * 8.0, 3.4, 3.0, if i % 2 == 0 { rgb(und) } else { mix(rgb(und), sh(und), 0.4) }) } u.contour(LW, ln(und)); b.over(&u); for k in 0..3 { b.ell(nx + 0.4, sy + 15.0 + k as f32 * 6.0, 1.2, 1.2, ln(und)); b.ell(nx + 0.4, sy + 15.0 + k as f32 * 6.0, 0.8, 0.8, und) } }
        _ => {}
    }
    // things worn over it all
    let mut w = new();
    if has("suspenders") { for k in [-1.0f32, 1.0] { w.poly(&brush(&curve(&[(nx + k * (nw + 7.0), sy), (nx + k * (nw + 7.4), sy + 14.0), (nx + k * (nw + 5.0), 100.0)], false), |_| 1.9), if k < 0.0 { 0x7a4e36 } else { 0x5c3a30 }, 1.0, false) } }
    let drape = |w: &mut Layer, c: u32, low: f32| for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.7)] { w.blob(&[(nx + k * (nw + 2.0), sy - 6.0), (nx + k * (sw * 0.66), sy + 1.0), (nx + k * (sw + 2.0), sy + 10.0), (nx + k * (sw + 6.0), low), (nx + k * (sw * 0.42), low), (nx + k * (nw + 4.0), sy + 9.0)], mix(rgb(c), sh(c), d)); for j in 0..3 { w.ink_on(&[(nx + k * (nw + 5.0 + j as f32 * 3.0), sy), (nx + k * (sw * 0.5 + j as f32 * 5.0), sy + 14.0), (nx + k * (sw * 0.55 + j as f32 * 6.0), low)], 0.9, 0.7, ln(c), 0.55) } };
    if has("cape") { drape(&mut w, if child { red } else if hs == "wild" { 0x5c566c } else { 0x3c4660 }, 106.0) }
    if has("capelet") { let c = if l.top == "robe" { 0x3a2f68 } else { 0x5a3080 }; w.blob(&[(nx - nw - 1.5, sy - 5.0), (nx - sw * 0.75, sy + 2.0), (nx - sw - 2.5, sy + 12.0), (nx - sw - 1.0, sy + 21.0), (nx - sw * 0.4, sy + 19.0), (nx, sy + 9.0), (nx + sw * 0.4, sy + 19.0), (nx + sw + 0.5, sy + 21.0), (nx + sw + 1.5, sy + 12.0), (nx + sw * 0.7, sy + 2.0), (nx + nw + 1.5, sy - 5.0), (nx, sy + 3.0)], c); w.on(&[(nx + 6.0, sy - 6.0), (nx + 16.0, sy + 6.0), (nx + 12.0, sy + 26.0), (nx + 50.0, sy + 26.0), (nx + 50.0, sy - 6.0)], sh(c), 0.85); w.line_on(&[(nx - sw - 1.0, sy + 19.4), (nx - sw * 0.4, sy + 17.4), (nx, sy + 7.4), (nx + sw * 0.4, sy + 17.4), (nx + sw, sy + 19.4)], 1.1, gold, 1.0) }
    if has("shawl") { let c = 0xcdbce0; w.blob(&[(nx - nw - 2.0, sy - 4.0), (nx - sw * 0.8, sy + 3.0), (nx - sw - 2.0, sy + 12.0), (nx - sw + 1.0, sy + 21.0), (nx - sw * 0.4, sy + 25.0), (nx, sy + 29.0), (nx + sw * 0.4, sy + 25.0), (nx + sw - 1.0, sy + 21.0), (nx + sw + 1.0, sy + 12.0), (nx + sw * 0.75, sy + 3.0), (nx + nw + 2.0, sy - 4.0), (nx, sy + 7.0)], c); w.on(&[(nx + 4.0, sy), (nx + 12.0, sy + 12.0), (nx + 6.0, sy + 32.0), (nx + 50.0, sy + 32.0), (nx + 50.0, sy - 6.0)], sh(c), 0.7); for d in [0.0, 2.4] { w.line_on(&[(nx - sw, sy + 17.0 - d), (nx - sw * 0.4, sy + 21.0 - d), (nx, sy + 25.0 - d), (nx + sw * 0.4, sy + 21.0 - d), (nx + sw, sy + 17.0 - d)], 0.7, 0x8a6cb4, 0.9) } for i in 0..15 { let t = i as f32 / 7.0 - 1.0; let y = sy + 27.5 - t.abs() * 8.0; w.ink(&[(nx + t * sw, y), (nx + t * sw + 0.5, y + 4.0)], 0.7, 0.2, c, 1.0) } }
    if has("rope") { for k in 0..30 { let t = k as f32 / 29.0; for d in 0..3 { let (x, y) = (nx + 20.0 - t * 44.0, sy + 1.0 + t * 26.0 + d as f32 * 3.4); w.ell(x, y, 1.9, 1.5, if k % 2 == 0 { 0xe2cb9a } else { 0xb8965e }) } } }
    if has("satchel") { w.line(&[(nx - 17.0, sy + 0.5), (nx + 2.0, sy + 16.0), (nx + 22.0, 99.0)], 3.2, 0x7a4a2e); w.line(&[(nx - 17.0, sy - 0.5), (nx + 2.0, sy + 15.0), (nx + 22.0, 98.0)], 0.7, 0xb8865a); w.poly(&[(nx + 1.0, sy + 11.5), (nx + 6.0, sy + 13.5), (nx + 4.0, sy + 19.0), (nx - 1.0, sy + 17.0)], gold, 1.0, false); w.poly(&[(nx + 2.0, sy + 13.2), (nx + 4.4, sy + 14.2), (nx + 3.2, sy + 17.2), (nx + 0.8, sy + 16.2)], 0x7a4a2e, 1.0, false) }
    if has("scarf") { let c = red; w.blob(&[(nx - 11.0, sy + 3.0), (nx - 2.0, sy + 4.0), (nx - 3.0, sy + 16.0), (nx - 6.0, 104.0), (nx - 16.0, 104.0), (nx - 12.0, sy + 16.0)], c); w.ink_on(&[(nx - 5.0, sy + 6.0), (nx - 7.0, 100.0)], 1.4, 0.8, sh(c), 1.0); w.line_on(&[(nx - 14.0, sy + 20.0), (nx - 4.0, sy + 20.6)], 1.2, hi(c), 0.9); w.contour(LW, ln(c)); let mut u = new(); u.blob(&[(nx - nw - 7.0, sy - 3.0), (nx - nw, sy - 8.0), (nx, sy - 4.6), (nx + nw, sy - 8.0), (nx + nw + 7.0, sy - 3.0), (nx + nw + 5.0, sy + 5.0), (nx, sy + 8.4), (nx - nw - 5.0, sy + 5.0)], c); u.on(&[(nx + 3.0, sy - 8.0), (nx + 6.0, sy + 9.0), (nx + 30.0, sy + 8.0), (nx + 30.0, sy - 10.0)], sh(c), 0.8); for k in 0..3 { u.ink_on(&[(nx - nw - 5.0, sy - 3.0 + k as f32 * 3.0), (nx, sy - 0.6 + k as f32 * 3.0), (nx + nw + 5.0, sy - 3.0 + k as f32 * 3.0)], 0.7, 0.5, ln(c), 0.6) } u.contour(LW, ln(c)); w.over(&u) }
    if has("neckerchief") { let c = match top { 0x2f6f8f => 0xe0a848, 0x4a6aa0 => 0xc24a3c, _ => 0x4a8ea6 }; w.blob(&[(nx - 1.0, sy + 5.0), (nx - 8.0, sy + 17.0), (nx - 1.5, sy + 13.0)], c); w.blob(&[(nx + 1.0, sy + 5.0), (nx + 8.0, sy + 16.0), (nx + 2.0, sy + 13.0)], sh(c)); w.blob(&[(nx - nw - 3.0, sy - 5.6), (nx, sy - 0.6), (nx + nw + 3.0, sy - 5.6), (nx + nw + 3.6, sy + 0.6), (nx + 1.0, sy + 6.6), (nx - nw - 3.6, sy + 0.6)], c); w.on(&[(nx + 3.0, sy - 6.0), (nx + 4.0, sy + 8.0), (nx + 20.0, sy + 4.0), (nx + 20.0, sy - 8.0)], sh(c), 0.8); w.ink_on(&[(nx - nw - 2.0, sy - 3.6), (nx - 3.0, sy + 0.8), (nx, sy + 1.4)], 0.9, 0.5, hi(c), 0.8); w.blob(&[(nx - 2.4, sy + 3.0), (nx + 2.4, sy + 3.0), (nx + 2.0, sy + 7.0), (nx - 2.0, sy + 7.0)], c) }
    if has("bowtie") { let c = 0x3a7a78; for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.7)] { w.blob(&[(nx, sy + 1.6), (nx + k * 8.4, sy - 3.0), (nx + k * 9.2, sy + 2.0), (nx + k * 8.4, sy + 7.0)], mix(rgb(c), sh(c), d)) } w.ell(nx, sy + 2.0, 2.0, 2.6, c); w.ell(nx - 0.5, sy + 1.2, 0.8, 1.0, hi(c)) }
    let c0 = if has("cape") || has("capelet") || has("shawl") { ln(0x5a4a70) } else { ln(0x6a4a34) };
    w.contour(LW, c0);
    if has("beads") { for i in 0..13 { let t = i as f32 / 6.0 - 1.0; let (x, y) = (nx + t * (nw + 7.0), sy + 15.0 - t * t * 15.0); let c = [red, 0x4aa89c, gold][i % 3]; w.ell(x, y, 2.1, 2.1, ln(c)); w.ell(x, y, 1.6, 1.6, c); w.ell(x - 0.5, y - 0.6, 0.6, 0.6, hi(hi(c))) } }
    if has("pearls") { for i in 0..11 { let t = i as f32 / 5.0 - 1.0; let (x, y) = (nx + t * (nw + 1.5), sy + 4.6 - t * t * 6.0); w.ell(x, y, 1.45, 1.45, 0x9a8a98); w.ell(x, y, 1.1, 1.1, 0xf6eef0) } }
    if has("moon") { for k in [-1.0f32, 1.0] { w.line(&[(nx + k * (nw + 1.0), sy - 1.0), (nx + k * 3.0, sy + 11.0), (nx, sy + 15.0)], 0.5, gold) } w.ell(nx, sy + 18.5, 4.0, 4.0, ln(gold)); w.ell(nx, sy + 18.5, 3.5, 3.5, 0xf4cc68); w.ell(nx + 1.6, sy + 17.6, 2.8, 2.8, sh(top)) }
    if has("lanternpin") { let (x, y) = (nx - 17.0, sy + 15.0); w.poly(&[(x - 3.4, y - 4.0), (x + 3.4, y - 4.0), (x + 2.8, y + 5.0), (x - 2.8, y + 5.0)], ln(gold), 1.0, false); w.poly(&[(x - 2.4, y - 3.0), (x + 2.4, y - 3.0), (x + 2.0, y + 4.0), (x - 2.0, y + 4.0)], 0xffe49a, 1.0, false); w.ell(x, y + 1.0, 1.0, 1.8, 0xffffff); w.ring(x, y - 5.6, 1.4, 1.4, 0.6, gold) }
    if has("stethoscope") { for k in [-1.0f32, 1.0] { w.line(&[(nx + k * (nw + 2.6), sy - 5.0), (nx + k * (nw + 4.6), sy + 5.0), (nx + k * (nw + 2.0), sy + 14.0)], 1.5, 0x3c485c) } w.ell(nx - nw - 2.0, sy + 17.0, 3.8, 3.8, 0x3c485c); w.ell(nx - nw - 2.0, sy + 17.0, 3.0, 3.0, 0xb8c4d2); w.ell(nx - nw - 2.8, sy + 16.0, 1.2, 1.2, 0xffffff) }
    if has("badge") { w.poly(&[(nx + 15.0, sy + 13.0), (nx + 23.0, sy + 13.6), (nx + 22.6, sy + 21.4), (nx + 14.6, sy + 21.0)], 0xf8f6f2, 1.0, false); w.line(&[(nx + 18.9, sy + 14.6), (nx + 18.7, sy + 20.0)], 1.6, red); w.line(&[(nx + 16.0, sy + 17.2), (nx + 21.6, sy + 17.5)], 1.6, red) }
    if has("medal") { let (x, y) = (nx - 19.0, sy + 13.0); w.poly(&[(x - 2.6, y - 4.0), (x + 2.6, y - 4.0), (x + 2.0, y + 2.0), (x - 2.0, y + 2.0)], red, 1.0, false); w.line(&[(x, y - 4.0), (x, y + 2.0)], 1.2, 0xf4ecdc); w.ell(x, y + 5.0, 3.6, 3.6, ln(gold)); w.ell(x, y + 5.0, 3.0, 3.0, gold); w.ell(x - 0.9, y + 4.0, 1.0, 1.0, 0xfff4c8) }
    if has("brooch") { w.ell(nx, sy + 11.0, 4.2, 4.9, ln(gold)); w.ell(nx, sy + 11.0, 3.7, 4.4, gold); w.ell(nx, sy + 11.0, 2.7, 3.4, 0x7a4cb0); w.ell(nx - 0.8, sy + 9.8, 0.9, 1.2, 0xdcc4ff) }
    if has("epaulettes") { for k in [-1.0f32, 1.0] { let (x, y) = (nx + k * sw * 0.80, sy + 6.5); for j in 0..9 { let u = j as f32 / 4.0 - 1.0; w.line(&[(x + u * 7.4, y + 1.0), (x + u * 7.8, y + 8.5 - u * u * 1.5)], 1.2, if j % 2 == 0 { gold } else { 0xb8883a }) } w.ell(x, y, 8.8, 3.6, ln(gold)); w.ell(x, y - 0.2, 8.2, 3.0, gold); w.ell(x - 1.6, y - 1.2, 4.6, 1.0, 0xfff0b8) } for k in 0..3 { for d in [-1.0f32, 1.0] { w.ell(nx + d * 11.0, sy + 15.0 + k as f32 * 6.0, 1.4, 1.4, gold) } } }
    if has("patches") { let p = [(nx + 13.0, sy + 14.0), (nx + 23.0, sy + 13.0), (nx + 24.0, sy + 23.0), (nx + 14.0, sy + 24.0)]; w.poly(&p, 0xa88a5c, 1.0, false); for i in 0..4 { for k in 0..4 { let q = lerp(p[i], p[(i + 1) % 4], k as f32 / 4.0 + 0.1); w.ell(q.0, q.1, 0.45, 0.45, 0xf0e4c4) } } }
    if has("toolbelt") { w.line(&[(nx + 6.0, 86.0), (nx + 7.4, sy + 15.0)], 1.8, 0xe8b838); w.poly(&[(nx + 6.4, sy + 15.2), (nx + 8.4, sy + 15.2), (nx + 7.6, sy + 12.2)], 0xf0d8b0, 1.0, false); w.line(&[(nx + 2.0, 86.0), (nx + 2.6, sy + 13.0)], 1.8, 0xb8c0cc) }
    if has("yarn") { let (x, y) = (nx + 22.0, 90.0); w.ell(x, y, 8.0, 8.0, ln(0x60a8c0)); w.ell(x, y, 7.4, 7.4, 0x60a8c0); w.on(&[(x + 1.0, y - 8.0), (x + 3.0, y), (x, y + 8.0), (x + 9.0, y + 8.0), (x + 9.0, y - 8.0)], sh(0x60a8c0), 0.7); for k in 0..4 { let e = k as f32 * 3.0 - 5.0; w.ink_on(&[(x - 6.0, y + e), (x, y + e - 2.6), (x + 6.0, y + e + 2.0)], 0.7, 0.5, 0xc4e8f0, 0.9) } }
    if has("flour") { for i in 0..22 { let (x, y) = (nx - 26.0 + (i * 37 % 53) as f32, sy + 8.0 + (i * 23 % 25) as f32); w.ell(x, y, 0.5 + (i % 3) as f32 * 0.25, 0.5 + (i % 3) as f32 * 0.2, 0xfffaf0) } }
    b.over(&w);
    if has("soot") { for i in 0..7 { let (x, y) = (nx - 26.0 + (i * 31 % 53) as f32, sy + 10.0 + (i * 17 % 22) as f32); b.glow(x, y, 4.0, 2.6, 0x2a2228, 0.5) } }
    out.over(&b);
    // hair that falls in front of the shoulder
    if hs == "braid" { let mut q = new(); for k in 0..8 { let t = k as f32 / 7.0; let (x, y) = (cx + 15.0 + (t * 2.4).sin() * 5.0, chin - 6.0 + k as f32 * 5.4); for e in [-1.0f32, 1.0] { q.blob(&[(x, y - 2.4), (x + e * 4.6, y - 3.4), (x + e * 5.0, y + 0.6), (x, y + 4.4)], if e < 0.0 { hc.base } else { hc.sh }); q.ink_on(&[(x + e * 4.4, y - 2.0), (x + e * 2.0, y + 0.4), (x, y + 3.6)], 0.5, 0.6, hc.ln, 0.9) } } q.contour(LW, hc.ln); out.over(&q) }
    if has("magnifier") { let mut q = new(); q.line(&[(77.0, 100.0), (81.0, 86.0)], 3.4, 0x7a4e32); q.ring(83.0, 76.0, 9.0, 9.0, 2.4, gold); q.contour(LW, ln(gold)); q.ell(83.0, 76.0, 7.8, 7.8, 0xbfe2ea); q.ink_on(&[(78.0, 76.0), (80.0, 71.6), (84.0, 70.0)], 1.6, 0.5, 0xffffff, 0.9); out.over(&q) }
    if has("book") { let mut q = new(); q.poly(&[(66.0, 82.0), (86.0, 77.0), (93.0, 99.0), (71.0, 103.0)], 0x4a759c, 1.0, false); q.poly(&[(66.0, 82.0), (69.0, 81.2), (74.0, 102.4), (71.0, 103.0)], 0x31526f, 1.0, false); q.poly(&[(74.0, 86.0), (83.0, 83.8), (84.4, 88.6), (75.4, 90.8)], 0xe4c884, 1.0, false); q.contour(LW, ln(0x3a5a78)); out.over(&q) }

    // ---------------------------------------------------------------- the face
    let mut f = new();
    if !matches!(hs, "bob" | "long" | "flow" | "curly" | "wild" | "afro" | "wavy" | "locs") { let (x, y) = (cx - fw + 0.4, ey + 2.6); f.blob(&[(x + 2.0, y - 5.0), (x - 2.6, y - 5.4), (x - 4.4, y - 1.6), (x - 2.8, y + 3.4), (x + 0.4, y + 6.2), (x + 3.0, y + 4.0)], skin); f.ink_on(&[(x - 0.4, y - 3.2), (x - 2.6, y - 2.4), (x - 1.8, y + 1.0), (x - 0.4, y + 3.0)], 1.5, 0.4, ssh, 1.0) }
    let m = fx + 0.6;
    f.blob(&[(cx - fw, ey - 7.0), (cx - fw + 0.2, ey + 3.0), (cx - jw - 0.6, my - 1.5), (m - cw - 4.2, chin - 3.0), (m - cw * 0.4, chin - 0.1), (m + cw * 0.7, chin - 0.3), (m + cw + 2.6, chin - 3.4), (cx + jw + 0.9, my - 3.0), (cx + fw - 0.5, ey + 4.6), (cx + fw - 1.7, ey - 0.8), (cx + fw - 0.4, ey - 7.0), (cx + fw - 3.0, crown + 6.0), (cx, crown - 0.5), (cx - fw + 3.0, crown + 6.0)], skin);
    // plane of shade along the far cheek and under the jaw
    f.on(&[(cx + fw + 3.0, ey - 12.0), (cx + fw - 3.6, ey - 6.0), (cx + fw - 4.2, ey + 4.0), (cx + jw - 2.8, my - 1.0), (m + cw - 1.0, chin - 2.6), (m - cw - 3.0, chin - 1.2), (m - 6.0, chin + 4.0), (cx + fw + 4.0, chin + 4.0)], ssh, 0.85);
    f.on(&[(cx - fw - 2.0, ey + 4.0), (cx - fw + 1.6, ey + 6.0), (cx - jw + 2.2, my + 1.0), (m - cw - 5.0, chin - 2.8), (cx - jw - 5.0, chin)], ssh, 0.45);
    let rosy = has("rosy") || has("sunburn");
    let ba = if mood == "love" { 0.62 } else if rosy { 0.55 } else { 0.32 };
    f.glow(fx - 10.5, ey + 7.2, 6.4, 4.0, 0xf0686c, ba); f.glow(fx + 9.4, ey + 7.0, 4.6, 3.8, 0xf0686c, ba);
    if has("sunburn") { f.glow(fx + 2.0, ny - 2.0, 5.0, 2.6, 0xe85858, 0.5) }
    f.glow(cx - 6.0, crown + 12.0, 9.0, 8.0, shi, 0.5);
    f.contour(LW, sln);

    // eyes
    let (sleepy, keen, droop, wide) = (has("sleepy"), has("keen"), has("droop"), has("roundeyes") || child);
    let shut = mood == "happy" && (elder || l.build == "stout" || sleepy) || mood == "love" && (sleepy || elder);
    let (ew, eh) = if wide { (5.5, 5.5) } else if keen { (5.6, 3.7) } else if sleepy { (5.5, 3.5) } else if droop { (5.2, 3.8) } else { (5.4, 4.5) };
    let (ew, eh) = if fem { (ew + 0.3, eh + 0.5) } else if !child { (ew - 0.3, eh - 0.35) } else { (ew, eh) };
    let eh = eh * match mood { "surprised" => 1.22, "angry" => 0.86, "happy" => 0.9, _ => 1.0 };
    let bc = if matches!(hs, "bald" | "mohawk") { 0x9a9298 } else if l.haircol >> 16 & 255 > 0xc4 && l.haircol & 255 > 0x90 { sh(l.haircol) } else { mix(hc.base, hc.ln, 0.55) };
    for (i, (x, k)) in [(fx - 8.4, 1.0f32), (fx + 7.4, 0.84)].into_iter().enumerate() {
        let o = if i == 0 { -1.0f32 } else { 1.0 }; // towards the outer corner
        let (w, t) = (ew * k, if keen { -0.9 } else if droop { 0.9 } else { -0.25 }); // outer-corner lift
        let e = |u: f32, v: f32| (x + u * o * w, ey + v * eh + t * u);
        if has("eyepatch") && i == 1 { f.line_on(&[(cx - fw, crown + 9.0), (x, ey - 5.0)], 1.3, 0x2c2430, 1.0); f.blob(&[(x - 6.6, ey - 5.6), (x + 5.4, ey - 5.0), (x + 5.0, ey + 2.4), (x, ey + 6.4), (x - 5.6, ey + 3.0)], 0x2c2430); f.ink_on(&[(x - 5.0, ey - 3.6), (x, ey - 4.4), (x + 4.0, ey - 3.6)], 0.8, 0.5, 0x6a5e74, 0.9); continue }
        if shut { f.ink(&[e(-1.0, 0.55), e(-0.4, -0.25), e(0.3, -0.3), e(1.05, 0.55)], 1.5, 0.6, ink, 1.0); if fem { f.ink(&[e(0.9, 0.3), e(1.4, 0.3)], 0.8, 0.1, ink, 1.0) } }
        else {
            let ld = if sleepy { 0.30 } else { 0.0 };
            let lid = [e(-1.0, 0.30), e(-0.62, -0.56 + ld), e(-0.05, -0.98 + ld), e(0.58, -0.74 + ld), e(1.02, 0.06)];
            let shape = curve(&[e(-1.0, 0.30), e(-0.62, -0.56 + ld), e(-0.05, -0.98 + ld), e(0.58, -0.74 + ld), e(1.0, 0.02), e(0.70, 0.62), e(0.05, 0.86), e(-0.60, 0.70)], true);
            let mut q = new();
            q.poly(&shape, rgb(0xfffaf4), 1.0, false);
            let (ix, iy) = (x + 0.45, ey - 0.10 * eh); let ir = w * if mood == "surprised" { 0.46 } else if wide { 0.62 } else { 0.58 }; let iv = (eh * 0.94).max(ir * 0.95);
            let col = rgb(l.eye);
            let (dark, glow) = (mix(mix(rgb(0), col, 0.42), rgb(0x2a1838), 0.35), mix(col, rgb(0xfff2c0), 0.45));
            q.ell_on(ix, iy, ir + 0.35, iv + 0.35, dark, 1.0);
            q.poly_with(&round(ix, iy, ir - 0.15, iv - 0.15), true, |_, y| { let t = ((y - iy) / iv * 0.5 + 0.5).clamp(0.0, 1.0); (if t < 0.45 { mix(dark, col, t / 0.45 * 0.8) } else { mix(col, glow, (t - 0.45) / 0.55) }, 1.0) });
            for r in 0..7 { let a = 0.25 + r as f32 * 0.44; q.ink_on(&[(ix + a.cos() * ir * 0.42, iy + a.sin() * iv * 0.42), (ix + a.cos() * ir * 0.9, iy + a.sin() * iv * 0.9)], 0.45, 0.5, mix(glow, rgb(0xffffff), 0.35), 0.5) }
            q.ell_on(ix, iy - 0.1, ir * 0.42, iv * 0.46, 0x20131f, 1.0);
            // the lid's own shade, then glints over everything
            q.poly(&brush(&curve(&lid, false), |_| 1.2), rgb(0x54406c), 0.42, true);
            q.ell_on(ix - ir * 0.42, iy - iv * 0.40, ir * 0.36, iv * 0.28, 0xffffff, 1.0); q.ell_on(ix + ir * 0.42, iy + iv * 0.46, ir * 0.17, iv * 0.13, 0xffffff, 0.95);
            if mood == "love" { q.ell_on(ix - ir * 0.3, iy + iv * 0.42, ir * 0.2, iv * 0.15, 0xffffff, 0.9) }
            f.over(&q);
            f.poly(&brush(&curve(&lid, false), |t| if fem { 0.42 + 0.62 * (t * 1.35).min(1.0) - (t - 0.86).max(0.0) * 3.0 } else { 0.40 + 0.38 * (t * 1.3).min(1.0) - (t - 0.88).max(0.0) * 2.5 }), ink, 1.0, false);
            if fem { f.ink(&[e(0.72, -0.52 + ld), e(1.08, -0.72 + ld), e(1.36, -1.02 + ld)], 1.1, 0.15, ink, 1.0); f.ink(&[e(0.90, -0.20), e(1.22, -0.30), e(1.44, -0.52)], 0.9, 0.15, ink, 1.0) }
            f.ink(&[e(0.95, 0.10), e(0.66, 0.68), e(0.1, 0.90)], 0.55, 0.1, mix(ink, sln, 0.5), 0.9);
            f.ink(&[e(-0.66, -1.06 + ld * 1.3), e(0.0, -1.42 + ld * 1.3), e(0.72, -1.12 + ld * 1.3)], 0.5, 0.5, sln, 0.75);
            if elder || droop { f.ink(&[e(-0.7, 1.18), e(0.0, 1.42), e(0.7, 1.16)], 0.5, 0.5, sln, if elder { 0.6 } else { 0.35 }) }
        }
        // brow
        let bold = if has("thickbrow") { 2.7 } else if fem { 1.15 } else { 1.7 };
        let by = ey - eh - if fem { 4.6 } else { 3.7 } - if mood == "surprised" { 1.8 } else { 0.0 };
        let (inn, mid, end) = match mood { "sad" => (-1.7, -0.3, 1.2), "angry" => (2.1, 0.0, -0.9), "happy" | "love" => (0.0, -1.5, 0.3), _ => if keen { (0.9, -0.7, -0.1) } else if droop { (-0.6, -0.5, 1.3) } else { (0.3, -0.9, 0.7) } };
        f.ink(&[(x - o * w * 0.98, by + inn), (x + o * w * 0.25, by + mid), (x + o * w * 1.22, by + end + 0.6)], bold, 0.28, bc, 1.0);
    }
    // nose: a turn of line and the shade it throws
    let nb = if has("bignose") { 1.5 } else { 1.0 };
    if child { f.ink(&[(fx + 1.6, ny - 0.6), (fx + 3.0, ny + 0.4), (fx + 1.6, ny + 1.0)], 0.7, 0.5, sln, 0.9) } else {
        f.on(&[(fx + 2.6, ey + 1.0), (fx + 3.6 + nb, ny - 1.0), (fx + 3.0, ny + 1.2), (fx + 0.8, ny + 1.6 * nb), (fx + 2.2, ny - 0.4)], ssh, 0.8);
        f.ink(&[(fx + 2.5, ey + 1.6), (fx + 3.0 + nb * 0.6, ny - 2.6), (fx + 3.7 + nb * 0.9, ny - 0.4), (fx + 2.2, ny + 1.0)], 0.62, 0.8, sln, 0.9);
        f.ink(&[(fx - 1.2 * nb, ny + 0.2), (fx - 0.4, ny + 1.0), (fx + 0.7, ny + 0.8)], 0.55, 0.5, sln, 0.8);
        f.ell(fx + 1.5, ny - 1.6, 0.8 * nb, 0.75, shi);
    }
    // mouth
    let mx = fx + 1.3; let mw = if child { 3.2 } else if fem { 3.8 } else { 4.4 };
    let lip = mix(ssh, rgb(0xc0405a), if fem { 0.55 } else { 0.18 });
    let mc = mix(rgb(0x6a2438), sln, 0.4);
    let beard = has("beard") || has("longbeard");
    let mouth = |f: &mut Layer| match mood {
        "happy" | "love" => { let p = [(mx - mw * 1.25, my - 1.2), (mx, my - 0.3), (mx + mw * 1.15, my - 1.4), (mx + mw * 0.72, my + 2.4), (mx, my + 3.6), (mx - mw * 0.8, my + 2.3)]; let mut q = new(); q.poly(&curve(&p, true), rgb(0x6e2036), 1.0, false); q.on(&[(mx - mw, my + 2.0), (mx, my + 1.5), (mx + mw, my + 2.0), (mx, my + 6.0)], 0xe0707a, 1.0); q.on(&[(mx - mw * 1.3, my - 2.0), (mx, my - 1.6), (mx + mw * 1.3, my - 2.0), (mx + mw, my + 0.5), (mx, my + 1.0), (mx - mw, my + 0.6)], 0xfffaf2, 1.0); if has("gaptooth") { q.line_on(&[(mx, my - 1.0), (mx, my + 1.0)], 0.9, 0x6e2036, 1.0) } q.contour(0.42, mc); f.over(&q); f.ink(&[(mx - mw * 1.5, my - 1.9), (mx - mw * 1.2, my - 1.1)], 0.7, 0.8, mc, 1.0); f.ink(&[(mx + mw * 1.4, my - 2.1), (mx + mw * 1.1, my - 1.3)], 0.7, 0.8, mc, 1.0) }
        "surprised" => { f.ell(mx, my + 0.6, 2.3, 2.9, mc); f.ell(mx, my + 0.8, 1.7, 2.2, 0x6e2036); f.ell_on(mx, my + 2.2, 1.3, 0.9, 0xe0707a, 1.0) }
        "sad" => { f.ink(&[(mx - mw * 0.9, my + 1.1), (mx, my - 0.1), (mx + mw * 0.9, my + 1.0)], 0.95, 0.5, mc, 1.0); f.ink(&[(mx - 1.6, my + 2.8), (mx + 1.4, my + 2.8)], 0.6, 0.5, sln, 0.5) }
        "angry" => { f.ink(&[(mx - mw * 0.95, my + 0.7), (mx, my - 0.3), (mx + mw * 0.95, my + 0.1)], 1.05, 0.5, mc, 1.0); f.ink(&[(mx - 1.6, my + 2.6), (mx + 1.4, my + 2.6)], 0.6, 0.5, sln, 0.6) }
        _ => { let up = if droop { -0.2 } else { 0.9 };
            if fem { f.on(&[(mx - mw * 0.8, my), (mx - 0.9, my - 1.25), (mx, my - 0.9), (mx + 0.9, my - 1.25), (mx + mw * 0.75, my), (mx, my + 0.4)], lip, 0.75); f.on(&[(mx - mw * 0.66, my + 0.2), (mx + mw * 0.62, my + 0.2), (mx, my + 2.1)], mix(lip, rgb(0xffb0b0), 0.25), 0.8); f.ell_on(mx - 0.4, my + 1.1, 0.9, 0.32, 0xffe8e0, 0.7) } else { f.ink(&[(mx - 1.9, my + 2.2), (mx, my + 2.7), (mx + 1.8, my + 2.2)], 0.7, 0.5, ssh, 1.0) }
            f.ink(&[(mx - mw, my - up), (mx - mw * 0.4, my + 0.15), (mx + 0.2, my - 0.05), (mx + mw * 0.5, my + 0.15), (mx + mw, my - up)], 0.85, 0.5, mc, 1.0) }
    };
    if !beard { mouth(&mut f) }
    if elder { let a = 0.55; f.ink(&[(fx - 5.0, ny + 0.4), (fx - 6.6, my - 2.0), (fx - 6.2, my + 0.6)], 0.6, 0.4, sln, a); f.ink(&[(fx + 7.0, ny + 0.4), (fx + 8.0, my - 2.0), (fx + 7.4, my + 0.4)], 0.6, 0.4, sln, a); for k in 0..2 { f.ink_on(&[(fx - 15.0, ey + 1.4 + k as f32 * 2.0), (fx - 18.2, ey + 2.4 + k as f32 * 2.6)], 0.5, 0.3, sln, a) } if !hat { for k in 0..2 { f.ink(&[(fx - 8.0, crown + 12.0 + k as f32 * 2.6), (fx, crown + 11.4 + k as f32 * 2.6), (fx + 8.0, crown + 12.2 + k as f32 * 2.6)], 0.5, 0.5, sln, 0.4) } } }
    if has("freckles") { for (x, y) in [(-14.0, 5.4), (-11.8, 7.0), (-9.4, 5.6), (-12.6, 8.8), (-8.0, 7.6), (6.0, 6.0), (8.4, 7.2), (10.2, 5.4), (8.6, 9.0), (-1.0, 4.0), (1.0, 5.0)] { f.ell_on(fx + x, ey + y, 0.52, 0.46, mix(ssh, sln, 0.3), 0.85) } }
    if has("mole") { f.ell(mx + 5.4, my - 2.2, 0.6, 0.6, ink) }
    if has("scar") { for (w, c, a) in [(1.3, ssh, 0.8), (0.6, shi, 1.0)] { f.ink_on(&[(fx + 10.4, ey - 9.5), (fx + 8.8, ey - 3.6)], w, 0.5, c, a); f.ink_on(&[(fx + 7.0, ey + 4.6), (fx + 5.6, ey + 11.0)], w, 0.5, c, a) } }
    if has("soot") { f.glow(fx - 11.0, ey + 6.0, 4.6, 2.4, 0x3a2a2c, 0.75); f.glow(fx + 7.0, my + 1.0, 3.0, 1.8, 0x3a2a2c, 0.7) }
    if has("flour") { f.glow(fx - 12.0, ey + 7.0, 4.0, 2.6, 0xffffff, 0.95); f.glow(fx + 3.0, ny - 0.6, 1.6, 1.2, 0xffffff, 0.8) }
    if has("bandaid") { let c = curve(&[(fx + 3.6, ey + 9.6), (fx + 11.0, ey + 6.8)], false); f.poly(&brush(&c, |_| 1.6), 0xa87850, 1.0, false); f.poly(&brush(&c, |_| 1.25), 0xf0cfa4, 1.0, false); f.ell(fx + 7.3, ey + 8.2, 1.2, 1.1, 0xd8a878) }
    if has("stubble") { let c = mix(hc.base, ssh, 0.4); f.poly_with(&curve(&[(cx - fw + 1.0, ey + 6.0), (cx - jw + 3.0, my - 2.6), (mx - 5.4, my - 3.6), (mx, my - 3.0), (mx + 5.0, my - 3.6), (cx + jw - 1.0, my - 4.0), (cx + fw - 1.0, ey + 5.0), (cx + jw + 3.0, chin), (m, chin + 3.0), (cx - jw - 2.0, chin)], true), true, |x, y| { let q = ((x - mx) / (mw + 1.6)).powi(2) + ((y - my - 0.4) / 2.2).powi(2); (c, 0.34 * (q - 0.7).clamp(0.0, 1.0)) }) }
    if beard {
        let mut q = new(); let lb = has("longbeard"); let d = if lb { 22.0 } else { 5.0 };
        q.blob(&[(cx - fw - 0.2, ey + 1.0), (cx - fw + 1.8, ey + 5.0), (cx - jw + 3.6, my - 0.8), (mx - 5.4, my - 1.8), (mx - 3.4, my - 3.2), (mx, my - 3.6), (mx + 3.4, my - 3.2), (mx + 5.2, my - 1.8), (cx + jw - 1.6, my - 2.0), (cx + fw - 2.2, ey + 4.0), (cx + fw - 0.4, ey + 1.0), (cx + jw + 2.6, my + 2.0), (m + cw + 4.6, chin + d * 0.30), (m + 1.5, chin + d), (m - 1.5, chin + d), (m - cw - 6.0, chin + d * 0.30), (cx - jw - 1.8, my + 1.4)], hc.base);
        q.on(&[(cx + fw + 4.0, ey), (cx + jw - 3.0, my + 1.0), (m + 3.0, chin), (m + 1.0, chin + d + 3.0), (cx + fw + 10.0, chin + d)], hc.sh, 0.85);
        q.on(&[(mx - 3.4, my + 1.6), (mx + 3.4, my + 1.6), (mx + 1.6, my + 4.4), (mx - 1.6, my + 4.4)], hc.sh, 0.7);
        for i in 0..11 { let u = i as f32 / 5.0 - 1.0; q.ink_on(&[(m + u * (jw + 1.0), my + 1.0 + u * u * -6.0), (m + u * jw * 0.8, chin - 2.0), (m + u * cw * if lb { 0.9 } else { 1.6 }, chin + d * (1.0 - u * u * 0.6))], 0.75, 0.45, if i % 3 == 0 && u < 0.3 { hc.hi } else { hc.ln }, 0.55) }
        q.contour(LW, hc.ln); f.over(&q);
        // moustache wings, lip showing between
        mouth(&mut f);
        let mut q = new(); for k in [-1.0f32, 1.0] { hc.lock(&mut q, &[(mx + k * 0.2, my - 2.9), (mx + k * 3.6, my - 2.4), (mx + k * 6.6, my + 1.6)], 1.5) } f.over(&q);
    }
    if has("mustache") { let g = if hs == "balding" { Hair::of(0xe8e4e8) } else { Hair::of(l.haircol) }; let mut q = new(); for k in [-1.0f32, 1.0] { g.lock(&mut q, &[(mx, my - 3.0), (mx + k * 4.4, my - 1.2), (mx + k * 8.4, my - 0.6), (mx + k * 11.0, my - 4.6)], 2.2); g.lock(&mut q, &[(mx + k * 0.3, my - 3.4), (mx + k * 4.0, my - 2.6), (mx + k * 7.6, my - 1.8)], 1.5) } f.over(&q) }
    if has("wheat") { f.line(&[(mx + 2.0, my), (mx + 15.0, my - 4.0)], 0.6, 0xc8a048); for k in 0..5 { f.ell(mx + 13.0 + k as f32 * 1.7, my - 3.8 - k as f32 * 0.7 + (k % 2) as f32, 1.4, 0.9, 0xecc868) } }
    if has("pipe") { f.line(&[(mx + 2.4, my + 0.4), (mx + 9.0, my + 2.0)], 1.2, 0x4a3028); f.blob(&[(mx + 8.0, my - 2.4), (mx + 12.4, my - 2.4), (mx + 12.0, my + 3.6), (mx + 8.4, my + 3.6)], 0x7a4c34); f.ell(mx + 10.2, my - 2.4, 2.1, 0.7, 0x2c1c1c) }

    // ---------------------------------------------------------------- hair in front
    let mut q = new();
    let cap = |q: &mut Layer, v: f32, line: &[P]| {
        let mut p = vec![at(-sx0 + 0.6, c * 0.5), at(-sx0 - v * 0.6, 14.0), at(-sx0 * 0.84 - v * 0.5, 3.0), at(-6.0, -3.2 - v), at(5.0, -3.6 - v), at(sx1 * 0.84 + v * 0.5, 2.6), at(sx1 + v * 0.6, 13.0), at(sx1 - 0.6, c * 0.46)];
        p.extend(line.iter().map(|q| at(q.0, q.1)));
        q.blob(&p, hc.base);
        q.on(&[at(8.0, -12.0), at(11.0, 0.0), at(sx1 - 3.5, 12.0), at(sx1 - 3.0, 30.0), at(40.0, 30.0), at(40.0, -12.0)], hc.sh, 0.85);
    };
    let locks = |q: &mut Layer, v: &[(f32, f32, f32, f32, f32, f32, f32)]| for &(x0, y0, x1, y1, x2, y2, w) in v { hc.lock(q, &[at(x0, y0), at(x1, y1), at(x2, y2)], w) };
    let e0 = ey - crown; // eye line, for bangs that must stay above it
    let hl = [(sx1 - 3.0, 14.0), (9.0, 7.0), (0.0, 5.0), (-9.0, 8.0), (-sx0 + 4.0, 15.0)];
    match hs {
        "bald" | "balding" => {}
        "crew" => { cap(&mut q, -0.6, &[(sx1 - 2.4, 13.0), (sx1 - 4.6, 7.0), (4.0, 5.2), (-7.0, 5.6), (-sx0 + 5.6, 8.0), (-sx0 + 3.0, 14.0)]); for i in 0..26 { let (x, y) = (-15.0 + (i * 7 % 31) as f32, -1.0 + (i * 5 % 9) as f32); q.ink_on(&[at(x, y + 1.4), at(x + 0.6, y - 1.4)], 0.6, 0.5, if x < 0.0 { hc.hi } else { hc.ln }, 0.5) } }
        "short" => { cap(&mut q, 0.6, &hl); locks(&mut q, &[(3.0, -2.0, 12.0, 3.0, 13.5, 15.0, 4.2), (0.0, -2.0, 6.0, 5.0, 8.0, 13.0, 4.4), (-1.0, -2.0, 0.0, 6.0, 2.0, 12.5, 4.4), (-2.0, -2.0, -7.0, 5.0, -6.0, 14.0, 4.6), (-4.0, -2.0, -13.0, 4.0, -12.5, 17.0, 4.6)]) }
        "swept" => { cap(&mut q, 1.4, &hl); locks(&mut q, &[(-10.0, 0.0, -2.0, 7.0, 14.0, 12.0, 5.0), (-11.0, 1.0, -8.0, 9.0, 4.0, 14.0, 4.6), (-12.0, 2.0, -14.0, 10.0, -9.0, 17.0, 4.0), (-9.0, -1.0, 4.0, -9.0, 17.0, -3.0, 4.6), (-6.0, -2.0, 0.0, -10.0, 9.0, -9.0, 3.8), (6.0, -2.0, 15.0, 1.0, 16.0, 17.0, 3.8), (-10.0, -1.0, -14.0, -5.0, -9.0, -9.0, 3.0)]) }
        "spiky" => { cap(&mut q, 1.0, &hl); locks(&mut q, &[(-9.0, 3.0, -15.0, -3.0, -19.0, -8.0, 4.4), (-4.0, 1.0, -8.0, -7.0, -8.0, -14.0, 4.6), (2.0, 1.0, 1.0, -8.0, 4.0, -15.0, 4.8), (8.0, 2.0, 11.0, -6.0, 16.0, -11.0, 4.6), (12.0, 5.0, 19.0, 1.0, 24.0, -1.0, 4.0), (-13.0, 8.0, -20.0, 6.0, -25.0, 5.0, 3.6), (3.0, 0.0, 11.0, 5.0, 12.0, 14.0, 4.0), (0.0, 0.0, 3.0, 7.0, 3.0, 14.0, 4.2), (-3.0, 0.0, -6.0, 7.0, -5.0, 15.0, 4.2), (-6.0, 1.0, -13.0, 7.0, -13.0, 18.0, 4.0)]) }
        "curly" | "afro" => { let v = if hs == "afro" { 6.0 } else { 2.4 }; let n = if hs == "afro" { 17 } else { 13 }; let r = if hs == "afro" { 6.4 } else { 5.0 }; for i in 0..n { let a = std::f32::consts::PI * (0.96 + i as f32 / (n - 1) as f32 * 1.08); q.ell(cx + a.cos() * (fw + v), crown + 14.0 + a.sin() * (13.0 + v), r, r, hc.base) } for i in 0..8 { q.ell(cx - 13.0 + i as f32 * 3.7, crown + 5.6 + (i % 2) as f32 * 1.8 + (i as f32 - 3.5).abs() * 0.5, 4.2, 3.8, hc.base) } q.on(&[at(8.0, -20.0), at(14.0, 0.0), at(12.0, 24.0), at(40.0, 24.0), at(40.0, -20.0)], hc.sh, 0.8); for i in 0..46 { let a = i as f32 * 2.4; let d = (i as f32 / 46.0).sqrt(); let (x, y) = (cx + a.cos() * (fw + v + 3.0) * d, crown + 4.0 + a.sin() * (12.0 + v) * d); q.ink_on(&[(x - 2.2, y + 1.4), (x - 1.2, y - 1.5), (x + 1.6, y - 1.2), (x + 1.8, y + 1.2)], 0.7, 0.5, if a.cos() < 0.2 && y < crown + 4.0 && i % 2 == 0 { hc.hi } else { hc.ln }, 0.6) } }
        "ponytail" => { cap(&mut q, 0.8, &hl); locks(&mut q, &[(-3.0, -2.0, 8.0, 0.0, 15.0, 14.0, 4.8), (-3.0, -2.0, 5.0, 4.0, 9.0, 13.0, 4.2), (-4.0, -2.0, -2.0, 7.0, 1.0, e0 - 6.0, 4.4), (-4.0, -2.0, -9.0, 6.0, -7.0, e0 - 5.0, 4.8), (-5.0, -2.0, -17.0, 4.0, -16.5, c * 0.80, 4.2)]) }
        "bun" | "locs" | "crownbraid" => { cap(&mut q, 0.4, &[(sx1 - 3.0, 14.0), (8.0, 5.0), (-3.0, 3.0), (-10.0, 7.0), (-sx0 + 4.0, 16.0)]); locks(&mut q, &[(-3.0, -2.6, 9.0, 0.0, 16.0, 16.0, 4.6), (-3.0, -2.6, 3.0, 1.0, 12.0, 8.5, 3.4), (-4.0, -2.6, -12.0, 1.0, -17.0, 18.0, 5.2), (-4.0, -2.6, -7.0, 2.0, -13.0, 10.0, 3.6)]); if hs == "crownbraid" { for i in 0..13 { let a = std::f32::consts::PI * (1.02 + i as f32 / 12.0 * 0.96); let (x, y) = (cx + a.cos() * (fw + 0.6), crown + 11.0 + a.sin() * 13.0); let t = a + 1.57; let (dx, dy) = (t.cos() * 2.6, t.sin() * 2.6); for (e, cc) in [(-1.0f32, hc.base), (1.0, hc.sh)] { let (u, v) = (a.cos() * 1.7 * e, a.sin() * 1.7 * e); q.blob(&[(x - dx + u * 0.2, y - dy + v * 0.2), (x + u * 1.6, y + v * 1.6), (x + dx + u, y + dy + v), (x - u * 0.3, y - v * 0.3)], if e < 0.0 { cc } else { hc.hi }) } q.ink(&[(x - dx, y - dy), (x, y), (x + dx * 0.6 + a.cos() * 2.4, y + dy * 0.6 + a.sin() * 2.4)], 0.5, 0.5, hc.ln, 0.85) } } }
        "messybun" | "updo" => { cap(&mut q, 1.2, &hl); locks(&mut q, &[(0.0, -3.0, 10.0, 1.0, 14.0, 15.0, 4.6), (-1.0, -3.0, 6.0, 5.0, 7.0, e0 - 6.0, 4.0), (-2.0, -3.0, 0.0, 6.0, 0.0, e0 - 5.6, 4.2), (-3.0, -3.0, -7.0, 5.0, -7.0, e0 - 5.4, 4.4), (-4.0, -3.0, -14.0, 4.0, -14.0, 20.0, 4.4), (-14.0, 10.0, -19.0, e0 + 4.0, -16.0, c - 1.0, 2.6), (14.0, 9.0, 17.5, e0 + 2.0, 15.5, c - 5.0, 2.3)]); if hs == "updo" { for k in [-1.0f32, 1.0] { hc.lock(&mut q, &[at(k * 15.0, 12.0), at(k * 20.0, e0 + 3.0), at(k * 15.5, e0 + 9.0), at(k * 19.0, c + 1.0)], 2.8) } } }
        "bob" => { cap(&mut q, 1.6, &hl); locks(&mut q, &[(2.0, -3.0, 13.0, 2.0, 14.0, e0 - 3.0, 4.4), (0.0, -3.0, 6.0, 5.0, 8.0, e0 - 4.4, 4.6), (-1.0, -3.0, 0.0, 6.0, 1.0, e0 - 4.6, 4.6), (-2.0, -3.0, -6.0, 5.0, -6.0, e0 - 4.4, 4.6), (-3.0, -3.0, -13.0, 4.0, -12.5, e0 - 3.0, 4.6), (-14.0, 6.0, -21.0, e0 + 4.0, -14.5, c + 3.0, 4.2), (13.5, 6.0, 19.0, e0 + 4.0, 14.5, c + 1.0, 3.6)]) }
        "wavy" => { cap(&mut q, 1.8, &hl); for (k, a) in [(-1.0f32, 5.0f32), (1.0, 4.4)] { hc.lock(&mut q, &[at(k * 2.0 - 3.0, -4.0), at(k * 15.0, 2.0), at(k * 15.5, e0 - 2.0), at(k * 19.5, c * 0.78), at(k * 14.0, c + 5.0)], a) } locks(&mut q, &[(-3.0, -4.0, 6.0, 1.0, 13.0, 12.0, 4.0), (-4.0, -4.0, -9.0, 4.0, -13.0, 15.0, 4.4)]) }
        "wild" => { cap(&mut q, 3.0, &hl); locks(&mut q, &[(2.0, -4.0, 14.0, 2.0, 16.0, 24.0, 4.8), (1.0, -4.0, 8.0, 5.0, 9.0, e0 - 3.0, 4.6), (-1.0, -4.0, 2.0, 6.0, 1.0, e0 - 4.0, 4.6), (-2.0, -4.0, -6.0, 6.0, -8.0, e0 - 1.0, 5.0), (-3.0, -4.0, -17.0, 4.0, -17.0, c * 0.86, 5.2), (-8.0, 0.0, -13.0, -8.0, -21.0, -9.0, 3.8), (0.0, -3.0, 0.0, -11.0, -6.0, -15.0, 3.8), (7.0, -2.0, 14.0, -8.0, 17.0, -13.0, 3.8), (12.0, 2.0, 21.0, -2.0, 27.0, 1.0, 3.4)]) }
        "long" | "flow" => { let v = if hs == "flow" { 2.0 } else { 0.8 }; cap(&mut q, v, &[(sx1 - 3.0, 15.0), (7.0, 6.0), (-2.0, 3.0), (-9.0, 8.0), (-sx0 + 4.0, 18.0)]); locks(&mut q, &[(-2.0, -3.4, 13.0, 0.0, 16.0, e0, 5.0), (-2.0, -3.4, 6.0, 3.0, 13.0, 13.0, 4.0), (-3.0, -3.4, -15.0, 1.0, -16.5, e0, 5.4), (-3.0, -3.4, -8.0, 4.0, -13.5, 15.0, 4.2)]); for (k, w) in [(-1.0f32, 4.4f32), (1.0, 3.6)] { hc.lock(&mut q, &[at(k * 14.5, 8.0), at(k * 17.5, c * 0.62), at(k * (16.0 + v * 2.0), c + 12.0), at(k * (13.0 + v * 3.0), c + 32.0)], w) } }
        "braid" => { cap(&mut q, 0.8, &[(sx1 - 3.0, 14.0), (8.0, 6.0), (-2.0, 3.0), (-10.0, 8.0), (-sx0 + 4.0, 17.0)]); locks(&mut q, &[(-4.0, -3.0, 11.0, 0.0, 16.0, 19.0, 5.0), (-4.0, -3.0, 4.0, 3.0, 13.0, 11.0, 4.0), (-5.0, -3.0, -15.0, 2.0, -16.0, c * 0.72, 4.8), (-5.0, -3.0, -9.0, 4.0, -13.0, 15.0, 4.0)]) }
        "pigtails" => { cap(&mut q, 0.6, &hl); locks(&mut q, &[(1.0, -3.0, 11.0, 3.0, 12.0, e0 - 6.0, 4.0), (0.0, -3.0, 5.0, 5.0, 6.0, e0 - 6.6, 4.4), (-1.0, -3.0, 0.0, 6.0, 0.0, e0 - 6.4, 4.4), (-2.0, -3.0, -6.0, 5.0, -6.0, e0 - 6.4, 4.4), (-3.0, -3.0, -12.0, 3.0, -12.0, e0 - 5.6, 4.4)]) }
        "sidecut" => { q.poly_with(&curve(&[at(sx1 - 0.6, 16.0), at(sx1 * 0.8, 3.0), at(4.0, 0.0), at(9.0, 8.0), at(sx1 - 3.0, 18.0)], true), false, |_, _| (mix(hc.base, ssh, 0.42), 1.0)); locks(&mut q, &[(8.0, -1.0, 2.0, -9.0, -12.0, -4.0, 5.0), (9.0, 0.0, -4.0, -6.0, -17.0, 8.0, 6.4), (9.0, 1.0, -2.0, 0.0, -16.0, e0 - 3.0, 6.0), (10.0, 2.0, 3.0, 5.0, -7.0, 15.0, 4.6)]) }
        "mohawk" => { q.poly_with(&curve(&[at(-sx0 + 1.4, 15.0), at(-sx0 * 0.8, 3.0), at(0.0, -1.4), at(sx1 * 0.8, 3.0), at(sx1 - 1.0, 15.0), at(9.0, 7.0), at(-9.0, 8.0)], true), false, |_, _| (mix(rgb(0xc8c4cc), ssh, 0.45), 1.0)); locks(&mut q, &[(6.0, 2.0, 10.0, -8.0, 15.0, -11.0, 4.6), (2.0, 2.0, 3.0, -10.0, 6.0, -15.0, 5.0), (-2.0, 3.0, -4.0, -8.0, -4.0, -14.0, 5.0), (-3.0, 0.0, -8.0, 3.0, -5.0, 13.0, 4.2)]) }
        _ => cap(&mut q, 0.6, &hl),
    }
    if hs == "balding" { for (k, w) in [(-1.0f32, 4.0f32), (1.0, 3.2)] { hc.lock(&mut q, &[at(k * (fw - 1.0), e0 - 13.0), at(k * (fw + 4.0), e0 - 6.0), at(k * (fw + 1.6), e0 + 5.0)], w); hc.lock(&mut q, &[at(k * (fw - 1.6), e0 - 10.0), at(k * (fw + 1.6), e0 - 4.0), at(k * (fw - 0.4), e0 + 4.0)], w * 0.7) } }
    if !matches!(hs, "bald" | "balding" | "crew" | "curly" | "afro" | "mohawk" | "sidecut") && !hat {
        // light across the crown in broken strokes
        for i in 0..7 { let u = i as f32 / 6.0; let x = -13.5 + u * 19.0; let y = 6.4 - (1.0 - (x / 17.0).powi(2)).max(0.0).sqrt() * 5.6; let n = 1.6 + ((i * 5) % 3) as f32 * 0.7; q.ink_on(&[at(x + (x + 3.0) * 0.06, y + n), at(x, y), at(x - (x + 3.0) * 0.06, y - n)], 1.7, 0.5, hc.hi, 0.75) }
    }
    if has("streak") { let g = Hair::of(if l.haircol == 0x3a2a5e { 0xb8a4ec } else { 0xf0ecec }); g.lock(&mut q, &[at(-4.0, -3.0), at(-13.0, 4.0), at(-14.5, e0 + 2.0)], 2.2) }
    if hat { q.erase(&[(0.0, -5.0), (96.0, -5.0), (96.0, crown + 3.0), (0.0, crown + 3.0)]) }
    q.contour(LW, hc.ln);
    q.cast(&mut f, 0.9, 2.2, ssh, 0.9);
    if hat { f.on(&[at(-fw - 3.0, 0.0), at(fw + 3.0, 0.0), at(fw + 2.0, 11.0), at(0.0, 14.5), at(-fw - 2.0, 12.0)], ssh, 0.8) }
    out.over(&f);
    if hs == "bald" { out.ell_on(cx - 5.0, crown + 5.4, 5.0, 2.4, shi, 0.8) }
    // brows and lashes stay readable through fine hair
    out.over(&q);

    // ---------------------------------------------------------------- finishing touches
    let mut t = new();
    if has("earrings") { let (x, y) = (cx - fw - 0.6, ey + 9.4); if has("turban") { t.ring(x, y + 4.4, 3.6, 4.2, 1.1, gold) } else { t.ell(x, y, 1.0, 1.0, gold); t.blob(&[(x, y + 1.0), (x + 1.7, y + 4.4), (x, y + 6.4), (x - 1.7, y + 4.4)], gold); t.ell(x - 0.5, y + 4.0, 0.5, 0.9, 0xfff4c8) } t.contour(0.4, ln(gold)) }
    if has("glasses") { for (x, k) in [(fx - 8.4, 1.0f32), (fx + 7.4, 0.86)] { t.ring(x, ey + 0.4, 7.0 * k, 6.5, 1.0, 0x5e3a2c); t.ink(&[(x - 4.0 * k, ey - 1.0), (x - 1.6 * k, ey - 4.0)], 0.9, 0.5, 0xffffff, 0.65) } t.line(&[(fx - 1.6, ey - 0.4), (fx + 0.2, ey - 1.2), (fx + 1.6, ey - 0.4)], 0.9, 0x5e3a2c); t.line(&[(fx - 15.2, ey - 0.6), (cx - fw - 0.6, ey - 1.4)], 0.9, 0x5e3a2c) }
    if has("monocle") { t.ring(fx + 7.4, ey + 0.4, 6.4, 6.6, 1.1, gold); t.ink(&[(fx + 4.4, ey - 1.0), (fx + 6.4, ey - 4.0)], 0.9, 0.5, 0xffffff, 0.7); t.line(&[(fx + 13.0, ey + 3.0), (fx + 14.6, ey + 14.0), (fx + 11.0, ey + 26.0)], 0.5, gold) }
    if has("headband") { t.poly(&brush(&curve(&[at(-sx0 - 0.6, 15.0), at(-12.0, 7.4), at(0.0, 5.0), at(11.0, 6.8), at(sx1 + 0.4, 13.5)], false), |_| 2.6), rgb(red), 1.0, false); t.on(&[at(6.0, 0.0), at(8.0, 16.0), at(30.0, 20.0), at(30.0, 0.0)], sh(red), 0.8); for p in [[(-18.0, 14.0), (-24.0, 19.0), (-29.0, 20.0)], [(-18.0, 15.0), (-22.0, 22.0), (-25.0, 28.0)]] { let c = p.map(|q| at(q.0, q.1)); t.poly(&brush(&curve(&c, false), |t| 1.2 + t * 1.8), sh(red), 1.0, false) } t.ell(cx - 18.4, crown + 14.4, 2.0, 2.0, red); t.contour(LW, ln(red)) }
    if has("goggles") { t.poly(&brush(&curve(&[at(-sx0, 11.0), at(-10.0, 4.0), at(0.0, 2.4), at(11.0, 3.6), at(sx1, 10.0)], false), |_| 1.5), 0x4c3630, 1.0, false); for x in [-7.0f32, 7.4] { t.ell(cx + x, crown + 2.6, 6.8, 5.8, 0x7e5430); t.ell(cx + x, crown + 2.4, 5.9, 4.9, gold); t.ell(cx + x, crown + 2.6, 4.7, 3.8, 0x3c6680); t.ink_on(&[(cx + x - 3.0, crown + 3.4), (cx + x - 1.4, crown + 0.4), (cx + x + 1.4, crown - 0.4)], 1.4, 0.5, 0xcdeef4, 0.95) } t.contour(LW, 0x3a2620) }
    if has("pencil") { t.line(&[(cx - fw - 5.0, ey + 5.4), (cx - fw + 9.0, ey - 5.0)], 1.9, 0xe8b440); t.poly(&[(cx - fw + 8.3, ey - 5.9), (cx - fw + 9.7, ey - 4.1), (cx - fw + 12.0, ey - 7.2)], 0xf0dcb8, 1.0, false); t.ell(cx - fw - 5.0, ey + 5.4, 1.3, 1.3, 0xe0909c); t.contour(0.4, 0x5a3a24) }
    if has("needle") { t.line(&[at(-22.0, -7.0), at(14.0, 4.0)], 1.1, 0xe8e0ec); t.ell(cx - 22.5, crown - 7.2, 2.4, 2.4, red); t.ell(cx - 23.2, crown - 8.0, 0.8, 0.8, 0xffc0b8); t.contour(0.4, 0x6a5a70) }
    if has("flower") { let (x, y) = (cx - fw + 0.4, crown + 9.0); t.blob(&[(x - 3.0, y + 3.0), (x - 11.0, y + 5.0), (x - 6.0, y + 8.4)], 0x5a9a54); for i in 0..5 { let a = i as f32 * 1.2566 - 0.6; t.ell(x + a.cos() * 3.9, y + a.sin() * 3.9, 3.3, 3.3, 0xf07c9c); t.ell(x + a.cos() * 4.6 - 0.5, y + a.sin() * 4.6 - 0.5, 1.5, 1.5, 0xffb4c6) } t.ell(x, y, 2.2, 2.2, 0xf8d468); t.contour(0.45, 0x7a2c48) }
    if has("antennae") { for k in [-1.0f32, 1.0] { t.ink(&[at(k * 4.0, 0.0), at(k * 8.0, -11.0), at(k * 21.0, -14.0)], 1.4, 0.2, 0xfff0c4, 1.0); for j in 0..7 { let u = j as f32 / 6.0; let (x, y) = (k * (6.0 + u * 14.0), -6.0 - (u * 1.6).sin() * 8.0); t.ink(&[at(x, y), at(x + k * 1.6, y - 3.4)], 0.6, 0.2, 0xffe0a0, 1.0) } t.ell(cx + k * 21.0, crown - 14.0, 2.6, 2.6, 0xffc850); t.ell(cx + k * 21.0 - 0.8, crown - 14.8, 0.9, 0.9, 0xffffff) } t.contour(0.4, 0xa87c3c); t.on(&[], 0, 0.0); t.poly(&[(fx, crown + 7.0), (fx + 2.6, crown + 11.0), (fx, crown + 15.6), (fx - 2.6, crown + 11.0)], 0xffd468, 1.0, false); t.poly(&[(fx, crown + 7.0), (fx, crown + 15.6), (fx - 2.6, crown + 11.0)], 0xfff0bc, 1.0, false) }
    // hats sit on the hairline, seen a little from above
    let hy = crown + 6.0;
    let brim = |t: &mut Layer, c: u32, w: f32, tw: f32, hh: f32, band: u32| {
        let mut u = new(); u.blob(&[(cx - w, hy + 0.5), (cx - w * 0.55, hy - 4.6), (cx, hy - 5.6), (cx + w * 0.6, hy - 4.6), (cx + w + 1.0, hy + 0.5), (cx + w * 0.6, hy + 4.6), (cx, hy + 5.6), (cx - w * 0.6, hy + 4.6)], c);
        u.on(&[(cx - w - 2.0, hy + 1.6), (cx - w * 0.5, hy + 3.4), (cx, hy + 4.2), (cx + w * 0.5, hy + 3.2), (cx + w + 3.0, hy + 1.0), (cx + w, hy + 9.0), (cx - w, hy + 9.0)], sh(c), 0.8); u.on(&[(cx + 2.0, hy - 6.0), (cx + tw + 7.0, hy - 5.0), (cx + tw + 9.0, hy + 1.0), (cx + 3.0, hy + 3.0)], sh(c), 0.6); u.contour(LW, ln(c)); t.over(&u);
        let mut u = new(); u.blob(&[(cx - tw, hy - 0.5), (cx - tw + 0.6, hy - hh * 0.62), (cx - tw * 0.62, hy - hh), (cx, hy - hh * 0.93), (cx + tw * 0.66, hy - hh), (cx + tw - 0.4, hy - hh * 0.62), (cx + tw + 0.6, hy - 0.5), (cx, hy + 3.0)], c);
        u.on(&[(cx + tw * 0.25, hy - hh - 3.0), (cx + tw * 0.42, hy - hh * 0.5), (cx + tw * 0.30, hy + 4.0), (cx + tw + 4.0, hy + 4.0), (cx + tw + 4.0, hy - hh - 3.0)], sh(c), 0.85); u.ink_on(&[(cx - tw * 0.7, hy - hh * 0.35), (cx - tw * 0.62, hy - hh * 0.75)], 2.6, 0.5, hi(c), 0.6);
        u.poly(&brush(&curve(&[(cx - tw - 1.0, hy - 3.6), (cx, hy - 0.4), (cx + tw + 1.0, hy - 3.6)], false), |_| 2.1), rgb(band), 1.0, true); u.on(&[(cx + tw * 0.35, hy - 8.0), (cx + tw * 0.35, hy + 4.0), (cx + tw + 3.0, hy + 2.0), (cx + tw + 3.0, hy - 8.0)], sh(band), 0.55); u.contour(LW, ln(c)); t.over(&u)
    };
    if has("hat_straw") { brim(&mut t, 0xe2bd68, 33.0, 15.5, 16.0, 0xb84c40); for i in 0..34 { let a = i as f32 * 0.42 - 7.0; t.ink_on(&[(cx + a * 4.6, hy - 1.0), (cx + a * 5.0, hy + 2.6)], 0.5, 0.5, 0xa8803c, 0.6) } for k in 0..3 { let y = hy - 7.0 - k as f32 * 2.9; t.ink_on(&[(cx - 14.0, y), (cx, y + 1.6), (cx + 14.0, y)], 0.5, 0.5, 0xa8803c, 0.55) } }
    if has("hat_top") { brim(&mut t, 0x40384e, 26.0, 14.5, 19.0, 0xb04450) }
    if has("veil") {
        // fine net from brim to shoulders, mostly seen through
        let mut u = new();
        let edge = [(cx - 25.0, hy + 2.6), (cx, hy + 5.0), (cx + 25.6, hy + 2.6), (cx + 28.0, 46.0), (cx + 26.0, 68.0), (cx + 20.0, sy + 7.0), (cx, sy + 12.0), (cx - 19.0, sy + 7.0), (cx - 25.4, 68.0), (cx - 27.4, 46.0)];
        u.poly_with(&curve(&edge, true), false, |x, _| (rgb(0xf6efdc), 0.10 + 0.34 * (((x - fx) / 26.0).powi(2)).min(1.0)));
        for i in -14..34 { let o = i as f32 * 4.4; u.line_on(&[(o, 20.0), (o + 40.0, 90.0)], 0.3, 0x8a7c64, 0.55); u.line_on(&[(o + 40.0, 20.0), (o, 90.0)], 0.3, 0x8a7c64, 0.55) }
        u.ink(&[(cx - 25.0, hy + 2.6), (cx - 27.4, 46.0), (cx - 25.4, 68.0), (cx - 19.0, sy + 7.0)], 0.9, 0.5, 0x6e604c, 0.9); u.ink(&[(cx + 25.6, hy + 2.6), (cx + 28.0, 46.0), (cx + 26.0, 68.0), (cx + 20.0, sy + 7.0)], 0.9, 0.5, 0x6e604c, 0.9);
        u.line(&[(cx - 19.0, sy + 7.0), (cx, sy + 12.0), (cx + 20.0, sy + 7.0)], 1.6, 0xb89a62);
        let mut v = new(); v.over(&u); v.over(&t); t = v;
    }
    if has("hat_chef") { let mut u = new(); for (x, y, r) in [(-12.0, -13.0, 9.6), (0.0, -16.0, 11.6), (12.6, -12.0, 9.6), (0.0, -8.0, 12.0)] { u.ell(cx + x, (hy + y).max(10.0), r, r * 0.86, 0xfaf8f4) } u.on(&[at(8.0, -26.0), at(12.0, -10.0), at(6.0, 4.0), at(34.0, 4.0), at(34.0, -26.0)], 0xc9c4d8, 0.85); u.ink_on(&[at(-6.0, 0.0), at(-8.0, -8.0), at(-4.0, -14.0)], 1.0, 0.4, 0xc9c4d8, 0.9); u.ink_on(&[at(3.0, 0.0), at(3.0, -9.0), at(7.0, -14.0)], 1.0, 0.4, 0xb4aec8, 0.9); u.contour(LW, 0x6a6480); t.over(&u); let mut u = new(); u.blob(&[(cx - 17.0, hy - 6.0), (cx, hy - 3.8), (cx + 16.6, hy - 6.0), (cx + 16.4, hy + 1.6), (cx, hy + 4.2), (cx - 17.0, hy + 1.6)], 0xfaf8f4); u.on(&[(cx + 6.0, hy - 8.0), (cx + 8.0, hy + 6.0), (cx + 24.0, hy + 6.0), (cx + 24.0, hy - 8.0)], 0xc9c4d8, 0.8); u.contour(LW, 0x6a6480); t.over(&u) }
    if has("hat_captain") { let mut u = new(); u.blob(&[(cx - 17.0, hy - 3.0), (cx - 24.0, hy - 11.0), (cx - 12.0, hy - 17.0), (cx + 6.0, hy - 17.4), (cx + 23.0, hy - 11.0), (cx + 17.0, hy - 3.0)], 0xf6f4ee); u.on(&[(cx + 6.0, hy - 20.0), (cx + 12.0, hy - 9.0), (cx + 8.0, hy), (cx + 30.0, hy), (cx + 30.0, hy - 20.0)], 0xbcb8cc, 0.85); u.contour(LW, 0x54506a); t.over(&u); let mut u = new(); u.blob(&[(cx - 18.0, hy - 5.0), (cx, hy - 3.0), (cx + 17.6, hy - 5.0), (cx + 17.4, hy + 1.0), (cx, hy + 3.6), (cx - 17.8, hy + 1.0)], 0x2f4664); u.line_on(&[(cx - 18.0, hy - 3.8), (cx, hy - 1.6), (cx + 18.0, hy - 3.8)], 0.8, gold, 1.0); u.contour(LW, 0x1c2438); t.over(&u); let mut u = new(); u.blob(&[(cx - 15.0, hy + 1.6), (cx, hy + 3.6), (cx + 15.0, hy + 1.6), (cx + 10.0, hy + 6.6), (cx, hy + 7.8), (cx - 10.0, hy + 6.6)], 0x262c40); u.ink_on(&[(cx - 10.0, hy + 4.0), (cx, hy + 5.6), (cx + 5.0, hy + 5.2)], 1.0, 0.4, 0x7a86a4, 0.9); u.contour(LW, 0x181a28); t.over(&u); t.ell(cx + 1.0, hy - 7.6, 4.4, 4.4, ln(gold)); t.ell(cx + 1.0, hy - 7.6, 3.8, 3.8, gold); t.line(&[(cx + 1.0, hy - 10.4), (cx + 1.0, hy - 5.0)], 0.8, 0x6a4a1c); t.line(&[(cx - 1.4, hy - 6.8), (cx + 1.0, hy - 5.0), (cx + 3.4, hy - 6.8)], 0.8, 0x6a4a1c) }
    if has("hat_wizard") { let c = 0x443a78; let mut u = new(); u.blob(&[(cx - 36.0, hy + 1.0), (cx - 20.0, hy - 4.6), (cx, hy - 6.0), (cx + 20.0, hy - 4.6), (cx + 37.0, hy + 1.0), (cx + 20.0, hy + 5.0), (cx, hy + 6.0), (cx - 20.0, hy + 5.0)], c); u.on(&[(cx - 38.0, hy + 2.0), (cx, hy + 4.4), (cx + 38.0, hy + 2.0), (cx + 30.0, hy + 10.0), (cx - 30.0, hy + 10.0)], sh(c), 0.85); u.contour(LW, ln(c)); t.over(&u); let mut u = new(); u.poly(&curve(&[(cx - 16.0, hy - 0.5), (cx - 11.0, hy - 13.0), (cx - 3.0, 6.0), (cx + 8.0, 2.4), (cx + 22.0, 5.0), (cx + 28.0, 12.0), (cx + 18.0, 10.0), (cx + 11.0, 13.0), (cx + 13.0, hy - 8.0), (cx + 17.0, hy - 0.5), (cx, hy + 3.0)], true), rgb(c), 1.0, false); u.on(&[(cx + 3.0, 0.0), (cx + 4.0, 14.0), (cx + 7.0, hy + 4.0), (cx + 34.0, hy + 4.0), (cx + 34.0, 8.0), (cx + 20.0, 7.0)], sh(c), 0.85); u.ink_on(&[(cx - 10.0, hy - 6.0), (cx - 5.0, 14.0), (cx + 1.0, 6.0)], 2.2, 0.4, hi(c), 0.5); u.poly(&brush(&curve(&[(cx - 17.0, hy - 3.6), (cx, hy - 0.2), (cx + 18.0, hy - 3.6)], false), |_| 2.0), rgb(gold), 1.0, true); u.contour(LW, ln(c)); t.over(&u); t.ell(cx + 1.0, hy - 2.0, 3.4, 3.4, 0xf6eed8); t.ell(cx + 2.4, hy - 2.8, 2.7, 2.7, gold); for (x, y) in [(-6.0, -10.0), (3.0, -14.0), (8.0, -8.0)] { t.poly(&[(cx + x, hy + y - 1.8), (cx + x + 0.5, hy + y), (cx + x, hy + y + 1.8), (cx + x - 0.5, hy + y)], 0xffe8a0, 1.0, false); t.poly(&[(cx + x - 1.8, hy + y), (cx + x, hy + y - 0.5), (cx + x + 1.8, hy + y), (cx + x, hy + y + 0.5)], 0xffe8a0, 1.0, false) } t.ell(cx + 28.0, 12.6, 2.2, 2.2, gold) }
    if has("hat_detective") { let c = 0xa87c50; let mut u = new(); for k in [-1.0f32, 1.0] { u.blob(&[(cx + k * 14.0, hy - 5.0), (cx + k * 20.0, hy - 3.0), (cx + k * 20.6, hy + 9.0), (cx + k * 17.0, hy + 11.0), (cx + k * 15.0, hy + 6.0)], if k < 0.0 { rgb(c) } else { sh(c) }) } u.blob(&[(cx - 19.0, hy + 0.5), (cx - 18.0, hy - 10.0), (cx - 8.0, hy - 17.0), (cx + 6.0, hy - 17.4), (cx + 17.6, hy - 10.0), (cx + 19.0, hy + 0.5), (cx, hy + 3.4)], c); u.on(&[(cx + 5.0, hy - 20.0), (cx + 10.0, hy - 8.0), (cx + 8.0, hy + 5.0), (cx + 28.0, hy + 5.0), (cx + 28.0, hy - 20.0)], sh(c), 0.85); for k in -4..5 { let x = k as f32 * 4.8; u.line_on(&[(cx + x * 0.4, hy - 18.0), (cx + x * 0.9, hy - 8.0), (cx + x, hy + 12.0)], 0.9, 0x6a4a30, 0.6) } for k in 0..5 { let y = hy - 14.0 + k as f32 * 4.6; u.line_on(&[(cx - 24.0, y + 3.0), (cx, y), (cx + 24.0, y + 3.0)], 0.9, 0x6a4a30, 0.6) } u.contour(LW, ln(c)); t.over(&u); let mut u = new(); u.blob(&[(cx - 14.0, hy + 0.6), (cx + 2.0, hy - 1.4), (cx + 19.0, hy + 0.6), (cx + 14.0, hy + 6.0), (cx + 2.0, hy + 7.6), (cx - 10.0, hy + 6.0)], hi(c)); u.on(&[(cx - 14.0, hy + 4.0), (cx + 2.0, hy + 5.6), (cx + 20.0, hy + 3.0), (cx + 14.0, hy + 10.0), (cx - 12.0, hy + 10.0)], sh(c), 0.8); u.contour(LW, ln(c)); t.over(&u); t.ell(cx, hy - 17.4, 2.0, 1.5, 0x7e5838) }
    if has("turban") { let c = 0xa83c6c; let mut u = new(); u.blob(&[(cx - 18.0, hy + 3.0), (cx - 22.0, hy - 9.0), (cx - 11.0, hy - 20.0), (cx + 7.0, hy - 21.0), (cx + 21.0, hy - 10.0), (cx + 17.6, hy + 3.0), (cx + 1.0, hy - 2.0)], c); u.on(&[(cx + 8.0, hy - 24.0), (cx + 13.0, hy - 10.0), (cx + 9.0, hy + 5.0), (cx + 30.0, hy + 5.0), (cx + 30.0, hy - 24.0)], sh(c), 0.8); for k in 0..5 { let e = k as f32 * 4.2; u.ink_on(&[(cx - 20.0 + e * 0.5, hy - e), (cx - 4.0 + e, hy - 6.0 - e * 0.7), (cx + 6.0 + e * 1.6, hy - 18.0 + e * 1.8)], 1.1, 0.5, ln(c), 0.65); u.ink_on(&[(cx - 19.0 + e * 0.5, hy - 1.8 - e), (cx - 5.0 + e, hy - 7.6 - e * 0.7)], 1.2, 0.5, hi(c), 0.6) } u.contour(LW, ln(c)); t.over(&u); let mut u = new(); u.poly(&brush(&curve(&[(cx + 1.0, hy - 9.0), (cx + 3.0, hy - 20.0), (cx + 9.0, hy - 27.0)], false), |t| 2.8 * (1.0 - t * t)), 0x3fa890, 1.0, false); u.contour(0.45, 0x1c4a44); t.over(&u); t.ell(cx + 1.0, hy - 6.0, 3.8, 4.8, ln(gold)); t.ell(cx + 1.0, hy - 6.0, 3.2, 4.2, gold); t.ell(cx + 1.0, hy - 6.0, 2.1, 3.0, 0x3fb4a4); t.ell(cx + 0.3, hy - 7.2, 0.7, 1.0, 0xe4fff8) }
    if has("kerchief") { let c = 0xdca04a; let mut u = new(); for p in [[(-17.0, 5.0), (-24.0, 1.0), (-28.0, 3.0)], [(-17.0, 6.0), (-23.0, 10.0), (-26.0, 15.0)]] { u.poly(&brush(&curve(&p.map(|q| (cx + q.0, hy + q.1)), false), |t| 1.4 + t * 2.0), sh(c), 1.0, false) } u.blob(&[(cx - 18.6, hy + 7.0), (cx - 18.6, hy - 5.0), (cx - 8.0, hy - 13.0), (cx + 7.0, hy - 13.4), (cx + 17.6, hy - 5.0), (cx + 17.8, hy + 5.6), (cx + 9.0, hy + 0.4), (cx, hy - 1.4), (cx - 10.0, hy + 1.0)], c); u.on(&[(cx + 6.0, hy - 16.0), (cx + 10.0, hy - 5.0), (cx + 8.0, hy + 8.0), (cx + 28.0, hy + 8.0), (cx + 28.0, hy - 16.0)], sh(c), 0.8); for i in 0..24 { let (x, y) = (cx - 17.0 + (i % 6) as f32 * 6.4 + (i / 6 % 2) as f32 * 3.2, hy - 11.0 + (i / 6) as f32 * 4.6); u.ell_on(x, y, 0.95, 0.85, 0xfff4dc, 0.95) } u.ell(cx - 17.6, hy + 5.4, 2.2, 2.2, c); u.contour(LW, ln(c)); t.over(&u) }
    out.over(&t);
    out.image()
}
