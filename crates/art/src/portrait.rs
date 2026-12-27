//! Dialogue portraits: illustrated busts in smooth ink and flat colour, turned a little towards
//! the text. Unlike the world they are not pixel art; they are painted at the screen's own density.
use crate::canvas::{mix, rgb, Img};
use crate::paint::*;
use sim::data::Look;

/// Design size, in game pixels.
pub const SIZE: i32 = 96;
const LW: f32 = 0.52;

fn skin_sh(c: u32) -> u32 { let l = ((c >> 16 & 255) + (c >> 8 & 255)) as f32 / 510.0; mix(mix(rgb(0), rgb(c), 0.68 + 0.2 * l), rgb(0xb0485e), 0.18 + 0.12 * l) }

fn bez(a: P, b: P, z: P) -> Vec<P> { (0..=10).map(|i| { let t = i as f32 / 10.0; lerp(lerp(a, b, t), lerp(b, z, t), t) }).collect() }

/// A lock of hair from root to tip, inked on both sides.
struct Hair { base: u32, sh: u32, hi: u32, ln: u32, /** strand lines: dark on light hair, light on black */ gr: u32 }
impl Hair {
    fn of(c: u32) -> Hair {
        let dark = (c >> 16 & 255) + (c >> 8 & 255) + (c & 255) < 0xc0;
        // near-black hair is lifted a little and lined with light, or it closes up into a hole
        let c = if dark { mix(rgb(c), rgb(0x6a5a78), 0.16) } else { rgb(c) };
        Hair { base: c, sh: sh(c), hi: if dark { mix(c, rgb(0xb8a8c8), 0.34) } else { hi(c) }, ln: ln(c), gr: if dark { mix(c, rgb(0xb8a8c8), 0.24) } else { ln(c) } }
    }
    /// A body of hair: one edge down, cut ends, the other edge back up.
    fn mass(&self, l: &mut Layer, down: &[P], tips: &[P], up: &[P], depth: f32) {
        let mut p = curve(down, false); let n = tips.len(); let mut from = *down.last().unwrap(); let mut notches = vec![];
        for i in 0..n {
            let t = tips[i]; let to = if i + 1 < n { ((t.0 + tips[i + 1].0) * 0.5, t.1.min(tips[i + 1].1) - depth * if i % 2 == 0 { 1.0 } else { 0.7 }) } else { up[0] };
            p.extend(bez(from, (from.0 + (t.0 - from.0) * 0.2, from.1 + (t.1 - from.1) * 0.7), t)); p.extend(bez(t, (to.0 + (t.0 - to.0) * 0.2, to.1 + (t.1 - to.1) * 0.7), to));
            if i + 1 < n { notches.push((to, t)) }
            from = to;
        }
        p.extend(curve(up, false));
        l.poly(&p, self.base, 1.0, false);
        // strands follow the shape: a blend of its two edges
        let (d, mut u) = (curve(down, false), curve(up, false)); u.reverse();
        let along = |k: f32, t: f32| { let g = |v: &Vec<P>| v[((v.len() - 1) as f32 * t).round() as usize]; lerp(g(&d), g(&u), k) };
        let band = |k0: f32, k1: f32, t0: f32, t1: f32| -> Vec<P> { let mut v: Vec<P> = (0..=12).map(|i| along(k0, t0 + (t1 - t0) * i as f32 / 12.0)).collect(); let mut w: Vec<P> = (0..=12).map(|i| { let q = i as f32 / 12.0; along(k0 + (k1 - k0) * (q * (1.0 - q) * 4.0).sqrt(), t0 + (t1 - t0) * q) }).collect(); w.reverse(); v.extend(w); v };
        let mut v: Vec<P> = (0..=12).map(|i| along(0.70, i as f32 / 12.0)).collect(); v.push(tips[n - 1]); v.extend((0..=12).rev().map(|i| along(1.05, i as f32 / 12.0))); l.poly(&v, self.sh, 0.8, true);
        l.poly(&band(0.16, 0.34, 0.16, 0.62), self.hi, 0.42, true);
        for (i, (q, _)) in notches.iter().enumerate() { let k = (i as f32 + 1.0) / n as f32; l.ink_on(&[*q, along(k, 0.78), along(k * 0.94 + 0.03, 0.45), along(k * 0.8 + 0.1, 0.08)], 0.85, 0.12, self.gr, 0.75) }
        for k in [0.12f32, 0.46, 0.84] { l.ink_on(&[along(k, 0.95), along(k, 0.6), along(k, 0.25)], 0.5, 0.4, self.gr, 0.55) }
    }
    /// `w` is half the width at its fullest.
    fn lock(&self, l: &mut Layer, p: &[P], w: f32) {
        let c = curve(p, false);
        let prof = |t: f32| w * ((1.0 - t).powf(0.75) * (0.62 + 1.1 * t).min(1.0) * (t / 0.07).min(1.0).sqrt()).max(0.0); // a rounded root
        let b = brush(&c, prof);
        l.poly(&b, self.base, 1.0, false);
        let n = c.len();
        // shade the side away from the light, glint on the near one
        let side = |k0: f32, k1: f32, from: f32, to: f32| -> Vec<P> { let b2 = |k: f32| -> Vec<P> { (0..n).filter(|i| { let t = *i as f32 / (n - 1) as f32; t >= from && t <= to }).map(|i| { let (a, z) = (c[i.saturating_sub(1)], c[(i + 1).min(n - 1)]); let (dx, dy) = (z.0 - a.0, z.1 - a.1); let t = i as f32 / (n - 1) as f32; let k = if to < 1.0 || from > 0.2 || k > 0.99 && k1 - k0 > 0.1 { let u = ((t - from) / (to - from)).clamp(0.0, 1.0); let full = if to < 1.0 { (u * (1.0 - u) * 4.0).sqrt() } else { (u * 3.0).min(1.0) }; k0 + (k - k0) * full } else { k }; let q = k * prof(t) / (dx * dx + dy * dy).sqrt().max(1e-4); let s = if dy >= 0.0 { 1.0 } else { -1.0 }; (c[i].0 + dy * q * s, c[i].1 - dx * q * s) }).collect() }; let mut v = b2(k0); let mut r = b2(k1); r.reverse(); v.extend(r); v };
        l.poly(&side(0.30, 1.0, 0.10, 1.0), self.sh, 0.85, true);
        l.poly(&side(-0.62, -0.18, 0.24, 0.50), self.hi, 0.75, true);
        for s in [1.0f32, -1.0] { let e: Vec<P> = side(s, s, 0.24, 1.0); let h = e.len() / 2; if h > 2 { l.poly(&brush(&e[..h], |t| 0.21 * (t * 6.0).min(1.0)), self.ln, 0.9, false) } }
    }
}

/// Moods: "", happy, sad, angry, surprised, love. `s` is screen pixels per game pixel.
pub fn portrait(l: &Look, mood: &str, s: i32) -> Img {
    let s = s.clamp(1, 5) as f32;
    // the line keeps its presence when the picture is small
    let lw = LW * if s < 1.5 { 1.5 } else if s < 2.5 { 1.25 } else { 1.0 };
    let turn = std::cell::Cell::new(STILL);
    let new = || Layer::new(SIZE as f32, SIZE as f32, s).turned(turn.get());
    let mut out = new();
    let has = |k: &str| l.has(k);
    let hs = l.hair.as_str();
    let (child, elder) = (l.build == "child", l.build == "elder");
    let fem = matches!(hs, "ponytail" | "long" | "bob" | "bun" | "braid" | "pigtails" | "updo" | "messybun" | "crownbraid" | "wild" | "locs" | "flow") || l.top == "dress" || has("eyepatch") || has("tattoo");
    let big = matches!(l.build.as_str(), "broad" | "stout" | "stocky");
    let hat = l.acc.iter().any(|a| a.starts_with("hat_")) || has("turban") || has("kerchief");
    let (skin, ssh, shi, sln) = (rgb(l.skin), skin_sh(l.skin), mix(rgb(l.skin), rgb(0xfff4e4), 0.45), mix(skin_sh(l.skin), rgb(0x4a1c30), 0.62));
    let ink = rgb(0x35202f);
    let gold = 0xe8b84c;
    let red = 0xc84a48;

    // ---- the head
    let cx = 46.0f32;
    let (mut crown, mut chin, mut fw, mut jw, mut cw) = if child { (25.0f32, 63.0f32, 17.0f32, 13.4f32, 4.0f32) } else if fem { (19.0, 62.0, 15.6, 11.9, 3.2) } else { (17.0, 64.0, 15.4, 13.0, 5.6) };
    if has("round") { fw += 1.3; jw += 1.9; cw += 1.0; chin -= 1.4 }
    if has("square") { jw += if fem { 0.8 } else { 1.5 }; cw += 1.8 }
    if has("sharp") { jw -= 0.8; cw -= 0.9 }
    if has("long") { chin += 1.8; jw -= 0.3 }
    if big { fw += 1.0; jw += if has("square") { 0.2 } else { 0.8 }; cw += 0.8 }
    if elder { crown += 2.0; jw -= 0.5 }
    if hat && !has("kerchief") { crown += 3.0; chin += 2.0 }
    let len = chin - crown;
    let ey = crown + len * if child { 0.625 } else { 0.575 };
    let fx = cx + 2.4; // the face looks to our right
    let my = chin - len * if child { 0.165 } else { 0.185 };
    let ny = ey + len * if child { 0.125 } else { 0.165 };
    let hc = Hair::of(l.haircol);
    let back = Hair { base: mix(hc.base, hc.sh, 0.72), sh: mix(hc.sh, hc.ln, 0.35), hi: mix(hc.base, hc.sh, 0.2), ln: hc.ln, gr: mix(hc.gr, hc.sh, 0.35) };
    let at = |x: f32, y: f32| (cx + x, crown + y);

    // how the head is carried: each villager has a habit, and moods lean on it
    let lean = l.acc.iter().find_map(|a| a.strip_prefix("tilt")?.parse::<f32>().ok()).unwrap_or(1.5) + match mood { "sad" => 3.0, "love" => 2.0, "angry" => -1.0, "happy" => -1.5, _ => 0.0 };
    let head = { let a = lean.to_radians(); (a.cos(), a.sin(), (cx + 1.0, chin + 5.0)) };
    let rest = |k: &str| mood.is_empty() && has(k);

    // ---------------------------------------------------------------- behind the shoulders
    if has("wings") { let mut w = new(); for k in [-0.88f32, 0.88] { w.blob(&[(cx + k * 9.0, 78.0), (cx + k * 22.0, 40.0), (cx + k * 42.0, 20.0), (cx + k * 50.0, 34.0), (cx + k * 44.0, 60.0), (cx + k * 28.0, 78.0)], 0xf2eaff); w.blob(&[(cx + k * 10.0, 80.0), (cx + k * 34.0, 74.0), (cx + k * 46.0, 84.0), (cx + k * 34.0, 99.0)], 0xd6c4f4); for (x, y, r) in [(38.0, 40.0, 6.0), (36.0, 86.0, 4.0)] { w.ell(cx + k * x, y, r, r, 0xa98cda); w.ell(cx + k * x, y, r * 0.68, r * 0.68, 0xffd878); w.ell(cx + k * x - 1.0, y - 1.0, r * 0.25, r * 0.25, 0xffffff) } for e in 0..5 { w.ink_on(&[(cx + k * 12.0, 74.0), (cx + k * (26.0 + e as f32 * 3.0), 50.0 + e as f32 * 3.0), (cx + k * (36.0 + e as f32 * 3.0), 26.0 + e as f32 * 11.0)], 0.6, 0.2, 0xb8a4e0, 0.8) } } w.contour(lw, 0x7a68a8); out.over(&w) }
    if has("lute") { let mut w = new(); w.line(&[(68.0, 99.0), (85.0, 48.0)], 5.0, 0x9a6038); w.line(&[(67.6, 99.0), (84.6, 48.0)], 1.6, 0xc89058); w.line(&[(84.5, 49.0), (91.0, 36.0)], 6.0, 0x5e3a28); for k in 0..3 { let (x, y) = (85.0 + k as f32 * 2.4, 46.0 - k as f32 * 4.0); w.ell(x - 4.0, y - 1.5, 1.3, 1.0, gold); w.ell(x + 4.4, y + 1.0, 1.3, 1.0, gold) } for k in 0..3 { w.line(&[(68.0 + k as f32, 99.0), (86.0 + k as f32 * 0.8, 44.0)], 0.22, 0xf4ecd8) } w.contour(lw, ln(0x7a4a30)); out.over(&w) }
    turn.set(head);
    if has("feather") { let mut w = new(); let c = [at(-13.0, 10.0), at(-20.0, -4.0), at(-22.0, -17.0)]; w.poly(&brush(&curve(&c, false), |t| 3.6 * (t * 3.0).min(1.0) * (1.0 - t * t)), 0x3fae98, 1.0, false); w.poly(&brush(&curve(&c, false), |t| 1.4 * (1.0 - t)), 0x8ae0c8, 1.0, true); w.line(&c, 0.4, 0xf0fff8); w.contour(lw, ln(0x2a7a6a)); out.over(&w) }

    if has("needle") { let mut w = new(); let c = 0xc88a4c; w.line(&[at(-17.6, -5.0), at(21.0, 9.6)], 1.6, c); w.line(&[at(-17.6, -5.5), at(21.0, 9.1)], 0.5, hi(c)); w.ell(cx - 18.4, crown - 5.4, 2.3, 2.3, red); w.ell(cx - 19.0, crown - 6.2, 0.7, 0.7, 0xffc0b8); w.contour(lw, 0x5a3a2c); out.over(&w) }
    // ---------------------------------------------------------------- hair behind
    let mut h = new();
    let (sx0, sx1) = (fw + 2.6, fw + 1.4); // skull half widths either side
    let skull = |h: &mut Layer, v: f32| h.blob(&[at(-sx0 - v, 17.0), at(-sx0 * 0.8 - v * 0.7, 2.0), at(0.0, -4.0 - v), at(sx1 * 0.82 + v * 0.7, 1.0), at(sx1 + v, 16.0), at(sx1 - 2.0, 30.0), at(-sx0 + 2.0, 30.0)], back.base);
    // the same edge on both sides, the far one drawn in a little
    let both = |h: &mut Layer, down: &[(f32, f32)], tips: &[(f32, f32)], depth: f32| { let d: Vec<P> = down.iter().map(|q| at(q.0, q.1)).collect(); let u: Vec<P> = down.iter().rev().map(|q| at(-q.0 * 0.95, q.1)).collect(); let t: Vec<P> = tips.iter().map(|q| at(q.0, q.1)).collect(); back.mass(h, &d, &t, &u, depth) };
    // overlapping curls, each a turn of line, lit from the upper left
    let curls = |h: &mut Layer, g: &Hair, x0: f32, y0: f32, rx: f32, ry: f32, r: f32, n: usize| {
        h.ell(x0, y0, rx, ry, g.base);
        let put: Vec<P> = (0..n).map(|i| { let a = i as f32 * 2.4; let d = ((i as f32 + 0.5) / n as f32).sqrt(); (x0 + a.cos() * rx * d, y0 + a.sin() * ry * d) }).rev().collect();
        for &(x, y) in &put { h.ell(x, y, r, r * 0.94, g.base) }
        for &(x, y) in &put {
            let lit = (x - x0) / rx + (y - y0) / ry;
            if lit > 0.35 { h.ell_on(x + r * 0.2, y + r * 0.2, r * 0.9, r * 0.85, g.sh, 0.55) }
            let arc = |a0: f32, a1: f32, k: f32| -> Vec<P> { (0..=6).map(|i| { let a = a0 + (a1 - a0) * i as f32 / 6.0; (x + a.cos() * r * k, y + a.sin() * r * k * 0.94) }).collect() };
            h.ink_on(&arc(-0.5, 2.5, 0.82), 0.75, 0.5, g.gr, 0.8); h.ink_on(&arc(3.0, 5.6, 0.42), 0.55, 0.5, g.gr, 0.6);
            if lit < -0.45 { h.ink_on(&arc(3.3, 4.9, 0.72), 1.1, 0.5, g.hi, 0.6) }
        }
    };
    let c = chin - crown; // locks measured against the chin
    match hs {
        "bald" | "balding" | "crew" | "mohawk" => {}
        "long" => { skull(&mut h, 1.0); both(&mut h, &[(-15.0, 5.0), (-19.6, c * 0.5), (-20.6, c + 6.0), (-22.0, c + 34.0)], &[(-20.0, c + 44.0), (0.0, c + 44.0), (20.0, c + 44.0)], 5.0) }
        "flow" => { skull(&mut h, 1.6); both(&mut h, &[(-14.0, 3.0), (-21.0, c * 0.36), (-22.0, c * 0.72), (-27.6, c + 6.0), (-26.0, c + 34.0)], &[(-27.0, c + 44.0), (0.0, c + 44.0), (27.0, c + 44.0)], 5.0) }
        "wild" => {
            skull(&mut h, 3.0);
            both(&mut h, &[(-13.0, -1.0), (-22.6, c * 0.22), (-26.6, c * 0.50), (-24.0, c * 0.76), (-28.6, c + 4.0), (-25.0, c + 15.0)], &[(-24.0, c + 22.0), (-22.0, c + 27.0), (-17.0, c + 32.0), (0.0, c + 26.0), (17.0, c + 32.0), (22.0, c + 27.0), (24.0, c + 22.0)], 8.0)
        }
        "wavy" => { skull(&mut h, 1.8); both(&mut h, &[(-14.0, 5.0), (-21.4, c * 0.34), (-18.6, c * 0.62), (-23.6, c * 0.94), (-20.6, c + 8.0)], &[(-24.0, c + 16.0), (-15.0, c + 18.0), (-7.0, c + 20.0), (7.0, c + 20.0), (15.0, c + 18.0), (23.0, c + 15.0)], 5.0) }
        "curly" | "afro" => { let (rx, ry) = if hs == "afro" { (fw + 10.0, 24.0) } else { (fw + 5.4, 21.0) }; curls(&mut h, &back, cx, crown + 14.0, rx, ry, if hs == "afro" { 5.4 } else { 4.6 }, 46) }
        "bob" => { skull(&mut h, 1.8); both(&mut h, &[(-15.0, 6.0), (-21.0, c * 0.5), (-19.4, c)], &[(-15.0, c + 6.0), (-6.0, c + 5.0), (6.0, c + 5.0), (15.0, c + 6.0)], 2.6) }
        "locs" => {
            skull(&mut h, 0.6);
            for i in [0, 8, 1, 7, 2, 6, 3, 5, 4] {
                let u = i as f32 / 4.0 - 1.0; let end = c + 15.0 + (i * 5 % 4) as f32 * 2.6;
                let p = [at(u * 13.0, 3.0 + u * u * 6.0), at(u * 19.4, c * 0.5), at(u * 21.0, c * 0.9), at(u * 22.4, end)];
                h.line(&p, 5.2, back.ln); h.line_on(&p, 4.3, back.base, 1.0);
                h.line_on(&p.map(|q| (q.0 + 1.3, q.1)), 1.5, back.sh, 0.8);
                let q = curve(&p, false); for k in (2..q.len()).step_by(3) { h.ink_on(&[(q[k].0 - 1.9, q[k].1 - 0.7), (q[k].0, q[k].1 + 0.5), (q[k].0 + 1.9, q[k].1 + 0.1)], 0.6, 0.4, back.gr, 0.8) }
                if i % 8 == 0 || i == 6 { let g = q[q.len() * 3 / 4]; h.line(&[(g.0 - 2.4, g.1), (g.0 + 2.4, g.1 + 0.2)], 2.4, ln(gold)); h.line(&[(g.0 - 2.2, g.1), (g.0 + 2.2, g.1 + 0.2)], 1.7, gold); h.line(&[(g.0 - 1.8, g.1 - 0.3), (g.0 - 0.2, g.1 - 0.2)], 0.6, 0xfff0b8) }
            }
        }
        _ => { skull(&mut h, 0.6); both(&mut h, &[(-13.0, 12.0), (-16.8, c * 0.5), (-15.4, c * 0.70)], &[(-13.0, c - 5.0), (-4.0, c - 3.0), (5.0, c - 3.0), (12.0, c - 6.0)], 2.6) }
    }
    match hs {
        "ponytail" => {
            hc.mass(&mut h, &[at(14.0, 6.0), at(21.0, 7.0), at(23.4, c * 0.44), at(20.6, c * 0.86), at(19.0, c + 4.0)], &[at(16.0, c + 15.0), at(22.4, c + 12.0), at(29.0, c + 17.0), at(32.0, c + 7.0)], &[at(34.4, c * 0.84), at(35.6, c * 0.46), at(33.0, 6.0), at(25.0, -2.6), at(14.0, 1.0)], 6.0);
            h.ell(cx + 15.6, crown + 4.0, 2.7, 3.6, ln(gold)); h.ell(cx + 15.6, crown + 4.0, 2.2, 3.1, gold); h.ell(cx + 15.0, crown + 3.0, 0.8, 1.2, 0xffeab0)
        }
        "pigtails" => for k in [-1.0f32, 1.0] {
            let m = |v: [(f32, f32); 4]| v.map(|q| at(k * q.0, q.1));
            let (mut inn, mut tip, mut o) = (m([(14.0, 13.0), (19.4, 17.0), (20.0, c * 0.62), (17.6, c * 0.96)]), m([(16.0, c + 8.0), (22.0, c + 5.0), (28.0, c + 9.0), (31.0, c + 1.0)]), m([(33.0, c * 0.74), (33.0, c * 0.36), (26.0, 5.0), (14.0, 8.0)]));
            if k < 0.0 { std::mem::swap(&mut inn, &mut o); inn.reverse(); o.reverse(); tip.reverse() }
            hc.mass(&mut h, &inn, &tip, &o, 4.0);
            h.ell(cx + k * 17.4, crown + 10.4, 2.9, 3.6, ln(red)); h.ell(cx + k * 17.4, crown + 10.4, 2.4, 3.1, red); h.ell(cx + k * 17.4 - 0.7, crown + 9.2, 0.9, 1.1, hi(red))
        },
        "bun" | "messybun" | "updo" => { let mut b = new(); let (x, y, r) = match hs { "bun" => (4.0, -5.0, 8.6), "messybun" => (6.0, -5.0, 9.4), _ => (3.0, -3.0, 13.0) }; b.blob(&[at(x - r * 1.1, y + 2.0), at(x - r * 0.7, y - r * 0.75), at(x + r * 0.2, y - r * 0.95), at(x + r, y - r * 0.35), at(x + r * 0.95, y + r * 0.6), at(x, y + r)], hc.base); b.on(&[at(x + r * 0.2, y - r), at(x + r * 0.55, y), at(x + 0.5, y + r), at(x + r * 1.5, y + r), at(x + r * 1.5, y - r)], hc.sh, 0.85); for k in 0..4 { let e = k as f32 * r * 0.36 - r * 0.6; b.ink_on(&[at(x + e - 1.5, y + r * 0.8), at(x + e + 0.8, y - 1.0), at(x + e + r * 0.5, y - r * 0.8)], 0.6, 0.5, hc.ln, 0.65) } b.ink_on(&[at(x - r * 0.75, y - 1.0), at(x - r * 0.45, y - r * 0.55), at(x, y - r * 0.72)], 1.8, 0.5, hc.hi, 0.8); if hs == "messybun" { for p in [[(-2.0, -7.0), (-5.0, -10.0), (-9.0, -9.6)], [(8.0, -12.0), (11.0, -15.0), (15.0, -14.6)], [(14.0, -4.0), (17.0, -3.0), (19.0, 0.6)]] { hc.lock(&mut b, &p.map(|q| at(q.0, q.1)), 1.5) } } b.contour(lw, hc.ln); if hs == "messybun" { b.line(&[at(-8.0, -11.0), at(21.0, 3.0)], 1.5, gold); b.line(&[at(-8.0, -11.3), at(21.0, 2.7)], 0.5, 0xfff0b8) } h.over(&b) }
        "locs" => { let mut b = new(); for i in 0..5 { let u = i as f32 / 2.0 - 1.0; b.line(&[at(u * 11.0 - 1.0, 2.0), at(u * 9.0, -7.0 + u * u * 3.0), at(u * 7.0 + 5.0, -8.0 + u * u * 5.0), at(u * 9.0 + 3.0, 2.0)], 4.6, hc.base); b.ink_on(&[at(u * 11.0, 0.0), at(u * 9.0 + 0.6, -6.0 + u * u * 3.0)], 1.0, 0.5, hc.hi, 0.6) } b.contour(lw, hc.ln); b.line(&[at(-11.0, 1.0), at(0.0, -1.5), at(12.0, 1.0)], 1.8, gold); h.over(&b) }
        _ => {}
    }
    h.contour(lw, hc.ln);
    out.over(&h);

    turn.set(STILL);
    // ---------------------------------------------------------------- neck and shoulders
    let nw = match l.build.as_str() { "broad" => 9.6, "stout" | "stocky" => 8.6, "child" => 4.9, "elder" => 5.8, _ => if fem { 5.5 } else { 7.2 } };
    let sw = match l.build.as_str() { "broad" => 41.0, "stout" => 40.0, "stocky" => 37.0, "child" => 24.0, "petite" => 27.0, "elder" => 29.0, "lanky" => 32.0, _ => if fem { 29.0 } else { 35.0 } };
    let sy = chin + if child { 6.0 } else if big { 7.5 } else { 9.5 };
    let nx = cx + 0.6;
    let mut b = new();
    b.blob(&[(nx - nw, chin - 14.0), (nx + nw, chin - 14.0), (nx + nw - 0.4, sy - 5.0), (nx + nw + 1.8, sy - 0.6), (nx + nw + 9.0, sy + 6.0), (nx + 9.0, sy + 24.0), (nx - 9.0, sy + 24.0), (nx - nw - 9.0, sy + 6.0), (nx - nw - 1.8, sy - 0.6), (nx - nw + 0.4, sy - 5.0)], skin);
    // cast shadow of the jaw, crisp
    b.on(&[(nx - nw - 2.0, chin - 16.0), (nx + nw + 2.0, chin - 16.0), (nx + nw + 3.0, sy + 1.0), (nx + nw * 0.55, sy - 1.0), (fx + 1.5, chin + 5.2), (nx - nw * 0.6, chin + 1.8), (nx - nw - 1.0, chin - 3.5)], ssh, 1.0);
    b.ink_on(&[(nx + nw * 0.5, sy - 5.0), (nx + 2.2, sy + 1.0), (nx + 1.4, sy + 3.6)], 0.7, 0.6, ssh, 1.0);
    b.ink_on(&[(nx - 2.0, sy + 3.4), (nx - 7.0, sy + 2.0), (nx - 14.0, sy + 3.0)], 0.7, 0.2, ssh, 1.0); b.ink_on(&[(nx + 3.0, sy + 3.4), (nx + 8.0, sy + 2.0), (nx + 14.0, sy + 3.0)], 0.7, 0.2, ssh, 1.0);
    if has("tattoo") { for k in 0..3 { let y = sy - 6.0 + k as f32 * 2.6; b.ink_on(&[(nx - nw + 0.2, y), (nx - nw + 3.0, y - 1.4), (nx - 1.0, y + 1.2)], 0.8, 0.4, 0x35607a, 0.9) } }
    b.contour(lw, sln);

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
            g.on(&[(nx - sw * 0.92, sy + 12.0), (nx - sw * 0.70, sy + 5.0), (nx - sw * 0.46, sy + 2.5), (nx - sw * 0.70, sy + 6.6), (nx - sw * 0.88, sy + 15.0)], h1, 0.34);
        }
        if folds {
            // sleeve seams, and cloth pulling away from the arms and collar
            let deep = mix(s1, ln(c), 0.45);
            for k in [-1.0f32, 1.0] {
                let o = |x: f32, y: f32| (nx + k * x, sy + y);
                g.ink_on(&[o(sw * 0.56, 1.6), o(sw * 0.66, 8.0), o(sw * 0.62, 17.0), o(sw * 0.60, 26.0)], 0.7, 0.5, deep, 0.75);
                g.ink_on(&[o(sw * 0.61, 20.0), o(sw * 0.46, 17.5), o(sw * 0.34, 18.5)], 1.5, 0.1, s1, 0.9);
                g.ink_on(&[o(sw * 0.61, 23.0), o(sw * 0.50, 23.0), o(sw * 0.42, 26.0)], 1.2, 0.1, s1, 0.8);
                g.ink_on(&[o(sw * 0.66, 16.0), o(sw * 0.78, 13.0), o(sw * 0.86, 13.6)], 1.3, 0.1, if k > 0.0 { deep } else { s1 }, 0.7);
                g.ink_on(&[o(sw * 0.66, 21.0), o(sw * 0.80, 19.4), o(sw * 0.92, 21.0)], 1.2, 0.1, if k > 0.0 { deep } else { s1 }, 0.6);
            }
            g.ink_on(&[(nx - sw * 0.50, sy + 5.0), (nx - sw * 0.44, sy + 10.0), (nx - sw * 0.42, sy + 16.0)], 2.2, 0.4, h1, 0.28);
        }
        g.wash(|_, y| (s1, ((y - 78.0) / 60.0).clamp(0.0, 0.3)));
        g
    };
    let torso = |nk: f32, dip: f32| -> Vec<P> { vec![(nx - nk, sy - 1.5), (nx - sw * 0.62, sy + 2.6), (nx - sw * 0.92, sy + 7.0), (nx - sw - 0.5, sy + 17.0), (nx - sw - 2.0, 106.0), (nx, 110.0), (nx + sw + 1.0, 106.0), (nx + sw - 0.5, sy + 17.0), (nx + sw * 0.90, sy + 7.0), (nx + sw * 0.60, sy + 2.6), (nx + nk, sy - 1.5), (nx + nk * 0.55, sy + dip * 0.6), (nx, sy + dip), (nx - nk * 0.55, sy + dip * 0.6)] };
    let main = match l.top.as_str() { "overalls" | "apron" | "vest" => und, _ => top };
    let (nk, dip) = match l.top.as_str() { "dress" => (nw + 3.4, 8.0), "coat" => (nw + 3.0, 26.0), "robe" => (nw + 3.0, 19.0), "vest" => (nw + 2.0, 10.0), "sweater" => (nw + 2.0, 3.0), "overalls" => (nw + 3.0, 5.0), _ => (nw + 2.0, 9.0) };
    if matches!(l.top.as_str(), "coat" | "robe") { let mut u = cloth(&torso(nw + 1.0, 9.0), und, false); u.line_on(&[(nx + 0.6, sy + 8.0), (nx + 0.6, 98.0)], 0.5, ln(und), 0.8); for k in 0..3 { u.ell(nx + 2.4, sy + 14.0 + k as f32 * 6.4, 0.9, 0.9, ln(und)) } u.contour(lw, ln(und)); b.over(&u) }
    let mut g = cloth(&torso(nk, dip), main, true);
    if has("plaid") { let (d, e) = (sh(main), hi(main)); for k in -8..9 { let x = nx + k as f32 * 7.0; g.line_on(&[(x - 1.0, sy - 4.0), (x + k as f32 * 0.5, 100.0)], 2.4, d, 0.6); g.line_on(&[(x + 3.4, sy - 4.0), (x + 3.4 + k as f32 * 0.5, 100.0)], 0.5, e, 0.6) } for k in 0..6 { let y = sy + k as f32 * 7.0; g.line_on(&[(2.0, y + 6.0), (nx, y), (96.0, y + 6.0)], 2.4, d, 0.6); g.line_on(&[(2.0, y + 9.4), (nx, y + 3.4), (96.0, y + 9.4)], 0.5, e, 0.6) } }
    if has("pattern") { for i in 0..40 { let (x, y) = (nx - 34.0 + (i % 9) as f32 * 8.6 + (i / 9 % 2) as f32 * 4.3, sy + 6.0 + (i / 9) as f32 * 7.0); g.on(&[(x, y - 1.8), (x + 1.3, y), (x, y + 1.8), (x - 1.3, y)], gold, 1.0) } }
    // sleeves
    for k in [-1.0f32, 1.0] { g.ink_on(&[(nx + k * sw * 0.70, sy + 15.0), (nx + k * sw * 0.66, sy + 24.0), (nx + k * sw * 0.68, 100.0)], 0.7, 0.9, ln(main), 0.9) }
    match l.top.as_str() {
        "sweater" => { let r = [(nx - nw - 1.6, chin - 0.5), (nx + nw + 1.6, chin - 0.5), (nx + nw + 3.6, sy + 2.5), (nx, sy + 5.5), (nx - nw - 3.6, sy + 2.5)]; let mut u = new(); u.blob(&r, main); u.on(&[(nx + 2.0, chin - 3.0), (nx + 4.0, sy + 7.0), (nx + 20.0, sy + 6.0), (nx + 20.0, chin - 3.0)], sh(main), 0.85); u.on(&[(nx - 12.0, chin - 2.0), (nx + 12.0, chin - 2.0), (nx + 10.0, chin + 2.6), (nx - 8.0, chin + 1.6)], sh(main), 0.6); for i in -6..7 { u.ink_on(&[(nx + i as f32 * 1.7, chin - 1.0), (nx + i as f32 * 2.0, sy + 5.0)], 0.4, 0.5, ln(main), 0.55) } u.contour(lw, ln(main)); let c2 = if child { 0xc84838 } else { und }; for row in 0..2 { let y = sy + 14.0 + row as f32 * 9.0; let p: Vec<P> = (0..22).map(|i| (nx - 42.0 + i as f32 * 4.0, y + (i % 2) as f32 * 3.4)).collect(); g.poly(&brush(&p, |_| 0.8), if row == 0 { c2 } else { hi(main) }, 0.9, true) } g.contour(lw, ln(main)); b.over(&g); b.over(&u); g = new() }
        "shirt" | "vest" | "apron" | "coat" | "robe" | "dress" | "overalls" => {}
        _ => {}
    }
    g.contour(lw, ln(main));
    b.over(&g);
    let collar = |b: &mut Layer, c: u32| { let mut u = new(); u.blob(&[(nx - nw - 0.6, sy - 7.0), (nx - nw - 5.0, sy - 0.5), (nx - nw - 1.0, sy + 6.5), (nx - 0.4, sy + 9.0), (nx - 2.6, sy + 2.0)], c); u.blob(&[(nx + nw + 0.6, sy - 7.0), (nx + nw + 5.0, sy - 0.5), (nx + nw + 1.0, sy + 6.5), (nx + 1.2, sy + 9.0), (nx + 3.0, sy + 2.0)], mix(rgb(c), sh(c), 0.55)); u.contour(lw, ln(c)); b.over(&u) };
    match l.top.as_str() {
        "shirt" => { collar(&mut b, und); b.line(&[(nx + 0.4, sy + 9.0), (nx + 0.4, 98.0)], 0.45, ln(main)); for k in 0..3 { b.ell(nx + 2.2, sy + 14.0 + k as f32 * 6.4, 0.9, 0.9, hi(und)) } }
        "coat" => { collar(&mut b, und); for (k, dark) in [(-1.0f32, 0.0f32), (1.0, 0.55)] { let mut u = new(); u.poly(&[(nx + k * (nw + 1.5), sy - 5.0), (nx + k * (nw + 12.0), sy + 2.0), (nx + k * (nw + 13.5), sy + 13.0), (nx + k * (nw + 7.5), sy + 13.4), (nx + k * (nw + 8.0), sy + 17.0), (nx + k * 3.6, 100.0), (nx + k * 2.4, 100.0), (nx + k * (nw + 0.6), sy + 12.0)], mix(mix(rgb(top), hi(top), 0.35), sh(top), dark), 1.0, false); u.contour(lw, ln(top)); b.over(&u) } }
        "robe" => {
            // a broad band folded round the neck, meeting in a point, the near side on top
            for (k, d) in [(1.0f32, 0.55f32), (-1.0, 0.0)] {
                let o = |x: f32, y: f32| (nx + k * x, sy + y);
                let mut p = curve(&[o(nw - 0.2, -6.4), o(nw + 1.0, -1.0), o(nw * 0.55, 8.0), o(-1.0, 18.0)], false);
                p.extend(curve(&[o(0.4, 23.6), o(nw * 0.7, 14.0), o(nw + 5.4, 3.0), o(nw + 4.0, -3.4), o(nw - 0.2, -6.4)], false));
                let mut u = new(); u.poly(&p, mix(rgb(und), sh(und), d), 1.0, false);
                u.line_on(&[o(nw + 3.4, -2.6), o(nw + 4.0, 2.6), o(nw * 0.6, 12.6), o(0.0, 21.4)], 0.5, ln(und), 0.45);
                u.contour(lw, ln(und)); b.over(&u)
            }
        }
        "vest" => { collar(&mut b, und); for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.6)] { let mut u = new(); u.blob(&[(nx + k * (nw + 4.0), sy - 1.5), (nx + k * sw * 0.60, sy + 3.0), (nx + k * sw * 0.62, sy + 14.0), (nx + k * sw * 0.66, 106.0), (nx + k * 1.4, 106.0), (nx + k * 1.6, sy + 18.0), (nx + k * 6.0, sy + 9.0)], mix(rgb(top), sh(top), d)); if k < 0.0 { u.on(&[(nx - sw * 0.58, sy + 6.0), (nx - sw * 0.40, sy + 3.0), (nx - sw * 0.44, sy + 18.0), (nx - sw * 0.56, sy + 26.0)], hi(top), 0.22) } u.contour(lw, ln(top)); b.over(&u); for j in 0..3 { b.ell(nx + k * 4.2, sy + 20.0 + j as f32 * 5.6, 1.0, 1.0, gold) } } }
        "overalls" | "apron" => {
            if l.top == "apron" { collar(&mut b, und) }
            let y = sy + if l.top == "apron" { 11.0 } else { 13.0 };
            for k in [-1.0f32, 1.0] { let mut u = new(); u.poly(&brush(&curve(&[(nx + k * (nw + 7.0), sy - 0.6), (nx + k * (nw + 6.6), sy + 6.0), (nx + k * 11.5, y + 3.0)], false), |_| 2.2), if k < 0.0 { rgb(top) } else { sh(top) }, 1.0, false); u.contour(lw, ln(top)); b.over(&u) }
            if has("toolbelt") { let mut u = new(); u.poly(&[(nx + 3.0, y - 6.0), (nx + 5.4, y - 6.0), (nx + 5.4, y + 3.0), (nx + 3.0, y + 3.0)], 0xf0d070, 1.0, false); for k in 0..3 { u.line(&[(nx + 3.0, y - 4.8 + k as f32 * 1.8), (nx + 4.2, y - 4.8 + k as f32 * 1.8)], 0.35, 0x6a4a24) } u.poly(&[(nx + 7.2, y - 3.4), (nx + 9.0, y - 3.4), (nx + 9.0, y + 3.0), (nx + 7.2, y + 3.0)], 0x9a5c3a, 1.0, false); u.poly(&[(nx + 7.4, y - 8.0), (nx + 8.8, y - 7.0), (nx + 8.8, y - 3.4), (nx + 7.4, y - 3.4)], 0xc8d0dc, 1.0, false); u.contour(0.42, 0x4a3024); b.over(&u) }
            let mut u = new(); u.blob(&[(nx - 14.0, y), (nx, y + 0.8), (nx + 14.0, y), (nx + 15.0, y + 12.0), (nx + 19.0, 108.0), (nx - 19.0, 108.0), (nx - 15.0, y + 12.0)], top);
            u.on(&[(nx + 6.0, y - 3.0), (nx + 9.0, y + 10.0), (nx + 6.0, 108.0), (nx + 26.0, 108.0), (nx + 22.0, y - 3.0)], sh(top), 0.8); u.line_on(&[(nx - 15.0, y + 1.8), (nx, y + 2.6), (nx + 15.0, y + 1.8)], 0.4, ln(top), 0.6);
            u.line_on(&[(nx - 7.0, y + 9.0), (nx + 7.0, y + 9.0)], 1.4, hi(top), 0.8); u.line_on(&[(nx - 7.0, y + 9.4), (nx - 6.0, y + 20.0), (nx + 6.0, y + 20.0), (nx + 7.0, y + 9.4)], 0.45, ln(top), 0.7); u.contour(lw, ln(top)); b.over(&u);
            if l.top == "overalls" { for k in [-1.0f32, 1.0] { b.ell(nx + k * 11.6, y + 3.0, 2.0, 2.0, ln(gold)); b.ell(nx + k * 11.6, y + 3.0, 1.5, 1.5, gold); b.ell(nx + k * 11.6 - 0.5, y + 2.4, 0.5, 0.5, 0xfff4c8) } }
        }
        "dress" => {
            let mut u = new();
            if child {
                // two round flaps and a bow
                for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.45)] { u.blob(&[(nx + k * (nw + 0.6), sy - 4.0), (nx + k * (nw + 6.4), sy + 0.6), (nx + k * (nw + 6.0), sy + 6.6), (nx + k * (nw - 0.4), sy + 8.6), (nx + k * 0.6, sy + 5.4), (nx + k * 1.0, sy + 3.0)], mix(rgb(und), sh(und), d)); }
                u.contour(lw, ln(und)); b.over(&u);
                let bow = 0xf2c25a; let mut u = new(); for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.5)] { u.blob(&[(nx, sy + 5.6), (nx + k * 5.6, sy + 2.8), (nx + k * 6.2, sy + 6.0), (nx + k * 5.2, sy + 8.8)], mix(rgb(bow), sh(bow), d)); u.poly(&[(nx, sy + 6.0), (nx + k * 4.4, sy + 13.0), (nx + k * 1.4, sy + 13.6)], mix(rgb(bow), sh(bow), d + 0.2), 1.0, false) } u.ell(nx, sy + 5.8, 1.5, 1.7, bow); u.contour(lw, ln(bow)); b.over(&u)
            } else {
                // a lace collar lying on the shoulders, its edge in scallops
                let arc = |x: f32, y: f32, n: usize| -> Vec<P> { (0..=n).map(|i| { let t = i as f32 / n as f32 * 2.0 - 1.0; (nx + t * x, sy - 2.6 + y * (1.0 - t * t)) }).collect() };
                let mut p = curve(&arc(nw + 2.6, 9.6, 8), false); let mut e = arc(nw + 9.0, 16.4, 11); e.reverse(); p.push(e[0]);
                for w in e.windows(2) { let m = lerp(w[0], w[1], 0.5); p.extend(bez(w[0], (m.0 + (m.0 - nx) * 0.16, m.1 + 2.6), w[1])) }
                u.poly(&p, rgb(und), 1.0, false); u.on(&[(nx + 3.0, sy - 4.0), (nx + 5.0, sy + 16.0), (nx + 30.0, sy + 16.0), (nx + 30.0, sy - 6.0)], sh(und), 0.6);
                for w in e.windows(2) { let m = lerp(w[0], w[1], 0.5); u.ell_on(m.0, m.1 - 0.4, 0.6, 0.6, ln(und), 0.6) }
                u.contour(lw, ln(und)); b.over(&u); for k in 0..2 { b.ell(nx + 0.4, sy + 19.0 + k as f32 * 6.0, 1.3, 1.3, ln(und)); b.ell(nx + 0.4, sy + 19.0 + k as f32 * 6.0, 0.9, 0.9, und) }
            }
        }
        _ => {}
    }
    // things worn over it all
    let mut w = new();
    if has("suspenders") { for k in [-1.0f32, 1.0] { w.poly(&brush(&curve(&[(nx + k * (nw + 7.0), sy), (nx + k * (nw + 7.4), sy + 14.0), (nx + k * (nw + 5.0), 100.0)], false), |_| 1.9), if k < 0.0 { 0x7a4e36 } else { 0x5c3a30 }, 1.0, false) } }
    let drape = |w: &mut Layer, c: u32, low: f32| for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.7)] { w.blob(&[(nx + k * (nw + 2.0), sy - 6.0), (nx + k * (sw * 0.66), sy + 1.0), (nx + k * (sw + 2.0), sy + 10.0), (nx + k * (sw + 6.0), low), (nx + k * (sw * 0.42), low), (nx + k * (nw + 4.0), sy + 9.0)], mix(rgb(c), sh(c), d)); for j in 0..3 { w.ink_on(&[(nx + k * (nw + 5.0 + j as f32 * 3.0), sy), (nx + k * (sw * 0.5 + j as f32 * 5.0), sy + 14.0), (nx + k * (sw * 0.55 + j as f32 * 6.0), low)], 0.9, 0.7, ln(c), 0.55) } };
    if has("cape") { drape(&mut w, if child { red } else if hs == "wild" { 0x5c566c } else { 0x3c4660 }, 106.0) }
    if has("capelet") { let c = if l.top == "robe" { 0x453a78 } else { 0x5a3080 }; w.blob(&[(nx - nw - 1.5, sy - 5.0), (nx - sw * 0.75, sy + 2.0), (nx - sw - 2.5, sy + 12.0), (nx - sw - 1.0, sy + 21.0), (nx - sw * 0.4, sy + 19.0), (nx, sy + 9.0), (nx + sw * 0.4, sy + 19.0), (nx + sw + 0.5, sy + 21.0), (nx + sw + 1.5, sy + 12.0), (nx + sw * 0.7, sy + 2.0), (nx + nw + 1.5, sy - 5.0), (nx, sy + 3.0)], c); w.on(&[(nx + 6.0, sy - 6.0), (nx + 16.0, sy + 6.0), (nx + 12.0, sy + 26.0), (nx + 50.0, sy + 26.0), (nx + 50.0, sy - 6.0)], sh(c), 0.85); for k in [-1.0f32, 1.0] { for j in 0..3 { let j = j as f32; w.ink_on(&[(nx + k * (nw + 4.0 + j * 3.4), sy + 0.6 + j), (nx + k * (sw * 0.52 + j * 4.6), sy + 10.0), (nx + k * (sw * 0.56 + j * 6.6), sy + 19.0)], 0.9, 0.6, ln(c), 0.6) } } w.line_on(&[(nx - sw - 1.0, sy + 19.4), (nx - sw * 0.4, sy + 17.4), (nx, sy + 7.4), (nx + sw * 0.4, sy + 17.4), (nx + sw, sy + 19.4)], 1.1, gold, 1.0) }
    if has("shawl") {
        // one side wrapped over the other
        let c = 0xcdbce0; let edge = 0x8a6cb4;
        for (k, d) in [(1.0f32, 0.55f32), (-1.0, 0.0)] {
            let o = |x: f32, y: f32| (nx + k * x, sy + y); let mut u = new();
            u.blob(&[o(nw + 1.6, -5.0), o(sw * 0.62, 1.4), o(sw * 0.96, 7.6), o(sw + 3.0, 18.0), o(sw + 4.0, 38.0), o(4.0, 40.0), o(-9.0, 25.0), o(-4.0, 13.0), o(3.0, 5.4)], mix(rgb(c), sh(c), d));
            for j in 0..4 { let j = j as f32; u.ink_on(&[o(nw + 3.0 + j * 2.6, -1.0 + j), o(9.0 + j * 5.0, 12.0 + j), o(4.0 + j * 8.0, 32.0)], 0.9, 0.45, ln(c), 0.42) }
            let hem = [o(nw + 0.8, -5.4), o(2.6, 5.6), o(-4.4, 13.4), o(-9.6, 25.4)]; u.line_on(&hem.map(|q| (q.0 + k * 1.8, q.1 + 0.6)), 0.7, edge, 0.9); u.line_on(&hem.map(|q| (q.0 + k * 3.4, q.1 + 1.0)), 0.5, edge, 0.7);
            u.contour(lw, ln(0x6a5a80)); w.over(&u)
        }
    }
    if has("rope") { for d in [5.6f32, 2.8, 0.0] { let p = curve(&[(nx + 34.0, sy - 5.0 + d), (nx + 14.0, sy + 6.0 + d), (nx - 6.0, sy + 17.0 + d), (nx - 30.0, sy + 31.0 + d)], false); b.poly(&brush(&p, |_| 1.75), ln(0xa07c48), 1.0, true); b.poly(&brush(&p, |_| 1.35), rgb(0xdcc08a), 1.0, true); for q in p.windows(3).step_by(2) { b.line_on(&[(q[0].0 - 0.7, q[0].1 - 1.2), (q[2].0 + 0.9, q[2].1 + 1.2)], 0.55, 0x9a7440, 0.9) } } }
    if has("satchel") { w.line(&[(nx - 17.0, sy + 0.5), (nx + 2.0, sy + 16.0), (nx + 22.0, 99.0)], 3.2, 0x7a4a2e); w.line(&[(nx - 17.0, sy - 0.5), (nx + 2.0, sy + 15.0), (nx + 22.0, 98.0)], 0.7, 0xb8865a); w.poly(&[(nx + 1.0, sy + 11.5), (nx + 6.0, sy + 13.5), (nx + 4.0, sy + 19.0), (nx - 1.0, sy + 17.0)], gold, 1.0, false); w.poly(&[(nx + 2.0, sy + 13.2), (nx + 4.4, sy + 14.2), (nx + 3.2, sy + 17.2), (nx + 0.8, sy + 16.2)], 0x7a4a2e, 1.0, false) }
    if has("scarf") { let c = red; let mut tail = new(); let mut under = new(); std::mem::swap(&mut w, &mut under); under.contour(lw, ln(0x5a4a70)); w.blob(&[(nx - 11.0, sy + 3.0), (nx - 2.0, sy + 4.0), (nx - 3.0, sy + 16.0), (nx - 6.0, 104.0), (nx - 16.0, 104.0), (nx - 12.0, sy + 16.0)], c); w.ink_on(&[(nx - 5.0, sy + 6.0), (nx - 7.0, 100.0)], 1.4, 0.8, sh(c), 1.0); w.line_on(&[(nx - 14.0, sy + 20.0), (nx - 4.0, sy + 20.6)], 1.2, hi(c), 0.9); w.contour(lw, ln(c)); std::mem::swap(&mut w, &mut tail); w = under; w.over(&tail); let mut u = new(); u.blob(&[(nx - nw - 7.0, sy - 3.0), (nx - nw, sy - 8.0), (nx, sy - 4.6), (nx + nw, sy - 8.0), (nx + nw + 7.0, sy - 3.0), (nx + nw + 5.0, sy + 5.0), (nx, sy + 8.4), (nx - nw - 5.0, sy + 5.0)], c); u.on(&[(nx + 3.0, sy - 8.0), (nx + 6.0, sy + 9.0), (nx + 30.0, sy + 8.0), (nx + 30.0, sy - 10.0)], sh(c), 0.8); for k in 0..3 { u.ink_on(&[(nx - nw - 5.0, sy - 3.0 + k as f32 * 3.0), (nx, sy - 0.6 + k as f32 * 3.0), (nx + nw + 5.0, sy - 3.0 + k as f32 * 3.0)], 0.7, 0.5, ln(c), 0.6) } u.contour(lw, ln(c)); w.over(&u) }
    if has("neckerchief") { let c = match top { 0x2f6f8f => 0xe0a848, 0x4a6aa0 => 0xc24a3c, _ => 0x4a8ea6 }; w.blob(&[(nx - 1.0, sy + 5.0), (nx - 8.0, sy + 17.0), (nx - 1.5, sy + 13.0)], c); w.blob(&[(nx + 1.0, sy + 5.0), (nx + 8.0, sy + 16.0), (nx + 2.0, sy + 13.0)], sh(c)); w.blob(&[(nx - nw - 3.0, sy - 5.6), (nx, sy - 0.6), (nx + nw + 3.0, sy - 5.6), (nx + nw + 3.6, sy + 0.6), (nx + 1.0, sy + 6.6), (nx - nw - 3.6, sy + 0.6)], c); w.on(&[(nx + 3.0, sy - 6.0), (nx + 4.0, sy + 8.0), (nx + 20.0, sy + 4.0), (nx + 20.0, sy - 8.0)], sh(c), 0.8); w.ink_on(&[(nx - nw - 2.0, sy - 3.6), (nx - 3.0, sy + 0.8), (nx, sy + 1.4)], 0.9, 0.5, hi(c), 0.8); w.blob(&[(nx - 2.4, sy + 3.0), (nx + 2.4, sy + 3.0), (nx + 2.0, sy + 7.0), (nx - 2.0, sy + 7.0)], c) }
    if has("bowtie") { let c = 0x3a7a78; for (k, d) in [(-1.0f32, 0.0f32), (1.0, 0.7)] { w.blob(&[(nx, sy + 1.6), (nx + k * 8.4, sy - 3.0), (nx + k * 9.2, sy + 2.0), (nx + k * 8.4, sy + 7.0)], mix(rgb(c), sh(c), d)) } w.ell(nx, sy + 2.0, 2.0, 2.6, c); w.ell(nx - 0.5, sy + 1.2, 0.8, 1.0, hi(c)) }
    let c0 = if has("cape") || has("capelet") || has("shawl") { ln(0x5a4a70) } else { ln(0x6a4a34) };
    if !has("shawl") && !has("scarf") { w.contour(lw, c0) }
    if has("beads") { for i in 0..13 { let t = i as f32 / 6.0 - 1.0; let (x, y) = (nx + t * (nw + 7.0), sy + 15.0 - t * t * 15.0); let c = [red, 0x4aa89c, gold][i % 3]; w.ell(x, y, 2.1, 2.1, ln(c)); w.ell(x, y, 1.6, 1.6, c); w.ell(x - 0.5, y - 0.6, 0.6, 0.6, hi(hi(c))) } }
    if has("pearls") { for i in 0..11 { let t = i as f32 / 5.0 - 1.0; let (x, y) = (nx + t * (nw + 1.5), sy + 4.6 - t * t * 6.0); w.ell(x, y, 1.45, 1.45, 0x9a8a98); w.ell(x, y, 1.1, 1.1, 0xf6eef0) } }
    if has("moon") { for k in [-1.0f32, 1.0] { w.line(&[(nx + k * (nw + 1.0), sy - 1.0), (nx + k * 3.0, sy + 11.0), (nx, sy + 15.0)], 0.5, gold) } let arc = |x: f32, r: f32, a0: f32, a1: f32| -> Vec<P> { (0..=10).map(|i| { let a = a0 + (a1 - a0) * i as f32 / 10.0; (nx + x + a.cos() * r, sy + 18.5 + a.sin() * r) }).collect() }; let mut p = arc(0.0, 4.2, -1.15, -5.13); p.extend(arc(1.9, 3.75, -4.75, -1.53)); w.poly(&brush(&{ let mut q = p.clone(); q.push(p[0]); q }, |_| 0.4), ln(gold), 1.0, false); w.poly(&p, rgb(0xf4cc68), 1.0, false) }
    if has("lanternpin") { let (x, y) = (nx - 17.0, sy + 17.0); w.ink_on(&[(x - 2.6, y - 11.0), (x + 0.2, y - 10.0), (x + 2.8, y - 11.2)], 1.6, 0.5, gold, 1.0); w.ink_on(&[(x + 0.2, y - 10.4), (x, y - 7.0)], 0.8, 0.5, gold, 1.0); w.poly(&[(x - 3.4, y - 4.0), (x + 3.4, y - 4.0), (x + 2.8, y + 5.0), (x - 2.8, y + 5.0)], ln(gold), 1.0, false); w.poly(&[(x - 2.4, y - 3.0), (x + 2.4, y - 3.0), (x + 2.0, y + 4.0), (x - 2.0, y + 4.0)], 0xffe49a, 1.0, false); w.ell(x, y + 1.0, 1.0, 1.8, 0xffffff); w.ring(x, y - 5.6, 1.4, 1.4, 0.6, gold) }
    if has("stethoscope") { for k in [-1.0f32, 1.0] { w.line(&[(nx + k * (nw + 2.6), sy - 5.0), (nx + k * (nw + 4.6), sy + 5.0), (nx + k * (nw + 2.0), sy + 14.0)], 1.5, 0x3c485c) } w.ell(nx - nw - 2.0, sy + 17.0, 3.8, 3.8, 0x3c485c); w.ell(nx - nw - 2.0, sy + 17.0, 3.0, 3.0, 0xb8c4d2); w.ell(nx - nw - 2.8, sy + 16.0, 1.2, 1.2, 0xffffff) }
    if has("badge") { w.poly(&[(nx + 15.0, sy + 13.0), (nx + 23.0, sy + 13.6), (nx + 22.6, sy + 21.4), (nx + 14.6, sy + 21.0)], 0xf8f6f2, 1.0, false); w.line(&[(nx + 18.9, sy + 14.6), (nx + 18.7, sy + 20.0)], 1.6, red); w.line(&[(nx + 16.0, sy + 17.2), (nx + 21.6, sy + 17.5)], 1.6, red) }
    if has("medal") { let (x, y) = (nx - 19.0, sy + 13.0); w.poly(&[(x - 2.6, y - 4.0), (x + 2.6, y - 4.0), (x + 2.0, y + 2.0), (x - 2.0, y + 2.0)], red, 1.0, false); w.line(&[(x, y - 4.0), (x, y + 2.0)], 1.2, 0xf4ecdc); w.ell(x, y + 5.0, 3.6, 3.6, ln(gold)); w.ell(x, y + 5.0, 3.0, 3.0, gold); w.ell(x - 0.9, y + 4.0, 1.0, 1.0, 0xfff4c8) }
    if has("brooch") { w.ell(nx, sy + 11.0, 4.2, 4.9, ln(gold)); w.ell(nx, sy + 11.0, 3.7, 4.4, gold); w.ell(nx, sy + 11.0, 2.7, 3.4, 0x7a4cb0); w.ell(nx - 0.8, sy + 9.8, 0.9, 1.2, 0xdcc4ff) }
    if has("epaulettes") { for k in [-1.0f32, 1.0] { let (x, y) = (nx + k * sw * 0.80, sy + 6.5); for j in 0..9 { let u = j as f32 / 4.0 - 1.0; w.line(&[(x + u * 7.4, y + 1.0), (x + u * 7.8, y + 8.5 - u * u * 1.5)], 1.2, if j % 2 == 0 { gold } else { 0xb8883a }) } w.ell(x, y, 8.8, 3.6, ln(gold)); w.ell(x, y - 0.2, 8.2, 3.0, gold); w.ell(x - 1.6, y - 1.2, 4.6, 1.0, 0xfff0b8) } for k in 0..3 { for d in [-1.0f32, 1.0] { w.ell(nx + d * 11.0, sy + 15.0 + k as f32 * 6.0, 1.4, 1.4, gold) } } }
    if has("patches") { let p = [(nx + 13.0, sy + 14.0), (nx + 23.0, sy + 13.0), (nx + 24.0, sy + 23.0), (nx + 14.0, sy + 24.0)]; w.poly(&p, 0xa88a5c, 1.0, false); for i in 0..4 { for k in 0..4 { let q = lerp(p[i], p[(i + 1) % 4], k as f32 / 4.0 + 0.1); w.ell(q.0, q.1, 0.45, 0.45, 0xf0e4c4) } } }

    if has("yarn") { let (x, y) = (nx + 22.0, 90.0); w.ell(x, y, 8.0, 8.0, ln(0x60a8c0)); w.ell(x, y, 7.4, 7.4, 0x60a8c0); w.on(&[(x + 1.0, y - 8.0), (x + 3.0, y), (x, y + 8.0), (x + 9.0, y + 8.0), (x + 9.0, y - 8.0)], sh(0x60a8c0), 0.7); for k in 0..4 { let e = k as f32 * 3.0 - 5.0; w.ink_on(&[(x - 6.0, y + e), (x, y + e - 2.6), (x + 6.0, y + e + 2.0)], 0.7, 0.5, 0xc4e8f0, 0.9) } }
    if has("flour") { for (x, y, d) in [(-11.0, 19.0, 6.0), (3.0, 24.0, 5.0), (-26.0, 13.0, 5.0)] { for k in 0..3 { let k = k as f32; b.ink_on(&[(nx + x + k, sy + y + k * 1.6), (nx + x + d * 0.5, sy + y - 0.8 + k * 1.6), (nx + x + d, sy + y - 1.2 + k * 1.7)], 1.3, 0.4, 0xffffff, 0.75) } } for i in 0..12 { let (x, y) = (nx - 24.0 + (i * 37 % 41) as f32, sy + 9.0 + (i * 23 % 17) as f32); w.ell(x, y, 0.5 + (i % 3) as f32 * 0.25, 0.5 + (i % 3) as f32 * 0.2, 0xfffaf0) } }
    b.over(&w);
    if has("soot") { for (x, y, d) in [(-26.0, 15.0, 9.0), (-9.0, 21.0, 8.0), (19.0, 11.0, 7.0)] { for k in 0..3 { let k = k as f32; b.ink_on(&[(nx + x + k, sy + y + k * 1.7), (nx + x + d * 0.5, sy + y - 1.0 + k * 1.7), (nx + x + d - k, sy + y - 1.6 + k * 1.8)], 1.6, 0.4, 0x2a2228, 0.22) } } }
    out.over(&b);
    // hair that falls in front of the shoulder
    if hs == "braid" { let mut q = new(); for k in 0..8 { let t = k as f32 / 7.0; let (x, y) = (cx + 15.0 + (t * 2.4).sin() * 5.0, chin - 6.0 + k as f32 * 5.4); for e in [-1.0f32, 1.0] { q.blob(&[(x, y - 2.4), (x + e * 4.6, y - 3.4), (x + e * 5.0, y + 0.6), (x, y + 4.4)], if e < 0.0 { hc.base } else { hc.sh }); q.ink_on(&[(x + e * 4.4, y - 2.0), (x + e * 2.0, y + 0.4), (x, y + 3.6)], 0.5, 0.6, hc.ln, 0.9) } } q.contour(lw, hc.ln); out.over(&q) }
    if has("magnifier") { let mut q = new(); q.line(&[(77.0, 100.0), (81.0, 86.0)], 3.4, 0x7a4e32); q.ring(83.0, 76.0, 9.0, 9.0, 2.4, gold); q.contour(lw, ln(gold)); q.ell(83.0, 76.0, 7.8, 7.8, 0xbfe2ea); q.ink_on(&[(78.0, 76.0), (80.0, 71.6), (84.0, 70.0)], 1.6, 0.5, 0xffffff, 0.9); 
        // her fist round the handle, cuff below
        let cuff = l.topcol; q = { let mut u = new(); u.over(&q);
            let mut g = new(); g.blob(&[(71.0, 100.0), (72.6, 93.4), (79.0, 92.6), (84.0, 95.4), (84.6, 101.0)], cuff); g.on(&[(79.0, 91.0), (86.0, 93.0), (86.0, 102.0), (80.0, 102.0)], sh(cuff), 0.8); g.contour(lw, ln(cuff)); u.over(&g);
            let mut g = new(); g.blob(&[(74.4, 93.6), (74.6, 89.0), (77.6, 86.6), (82.6, 87.2), (84.6, 90.4), (83.4, 94.4), (79.0, 95.6)], skin); g.on(&[(81.0, 86.0), (86.0, 89.0), (84.6, 96.0), (79.0, 96.6)], ssh, 0.7); for k in 0..3 { let k = k as f32; g.ink_on(&[(77.4, 88.4 + k * 2.2), (80.4, 88.0 + k * 2.2), (83.6, 89.0 + k * 2.2)], 0.55, 0.5, sln, 0.8) } g.contour(lw, sln); u.over(&g); u };
        out.over(&q) }
    if has("book") { let mut q = new(); q.poly(&[(66.0, 82.0), (86.0, 77.0), (93.0, 99.0), (71.0, 103.0)], 0x4a759c, 1.0, false); q.poly(&[(66.0, 82.0), (69.0, 81.2), (74.0, 102.4), (71.0, 103.0)], 0x31526f, 1.0, false); q.poly(&[(74.0, 86.0), (83.0, 83.8), (84.4, 88.6), (75.4, 90.8)], 0xe4c884, 1.0, false); q.contour(lw, ln(0x3a5a78)); out.over(&q) }

    // ---------------------------------------------------------------- the face
    turn.set(head);
    let mut f = new();
    if !matches!(hs, "bob" | "long" | "flow" | "curly" | "wild" | "afro" | "wavy" | "locs") { let (x, y) = (cx - fw + 0.4, ey + 2.6); f.blob(&[(x + 2.0, y - 5.0), (x - 2.6, y - 5.4), (x - 4.4, y - 1.6), (x - 2.8, y + 3.4), (x + 0.4, y + 6.2), (x + 3.0, y + 4.0)], skin); f.ink_on(&[(x - 0.4, y - 3.2), (x - 2.6, y - 2.4), (x - 1.8, y + 1.0), (x - 0.4, y + 3.0)], 1.5, 0.4, ssh, 1.0) }
    let m = fx - 0.4;
    f.blob(&[(cx - fw, ey - 7.0), (cx - fw + 0.3, ey + 2.6), (cx - jw - 0.5, my + 0.2), (m - cw - 4.0, chin - 2.2), (m - cw * 0.5, chin - 0.1), (m + cw * 0.6, chin - 0.2), (m + cw + 3.0, chin - 2.8), (cx + jw + 0.7, my - 1.4), (cx + fw - 0.8, ey + 4.0), (cx + fw - 1.2, ey - 1.0), (cx + fw - 0.4, ey - 7.0), (cx + fw - 3.0, crown + 6.0), (cx, crown - 0.5), (cx - fw + 3.0, crown + 6.0)], skin);
    // plane of shade along the far cheek and under the jaw
    f.on(&[(cx + fw + 3.0, ey - 12.0), (cx + fw - 2.4, ey - 6.0), (cx + fw - 2.8, ey + 4.0), (cx + jw - 2.0, my), (m + cw, chin - 2.2), (m - cw - 2.0, chin - 1.0), (m - 6.0, chin + 4.0), (cx + fw + 4.0, chin + 4.0)], ssh, 0.7);
    let rosy = has("rosy") || has("sunburn");
    // blush is the skin's own shadow warmed up, so it suits every complexion
    let lum = ((l.skin >> 16 & 255) + (l.skin >> 8 & 255)) as f32 / 510.0;
    let flush = mix(rgb(l.skin), rgb(0xf0585e), 0.62);
    let ba = if mood == "love" { 0.85 } else if rosy { 0.70 } else { 0.42 };
    for k in [1.0f32, 0.62] { f.glow(fx - 10.0, ey + 7.6, 8.2 * k, 4.4 * k, flush, ba * 0.62); f.glow(fx + 9.4, ey + 7.4, 5.8 * k, 4.0 * k, flush, ba * 0.62) }
    if has("sunburn") { f.glow(fx + 1.4, ny - 2.0, 4.6, 2.4, flush, 0.6) }
    f.glow(cx - 6.0, crown + 12.0, 10.0, 8.0, shi, 0.16 + 0.26 * lum);
    f.contour(lw, sln);

    // eyes
    let (sleepy, keen, droop, wide) = (has("sleepy"), has("keen"), has("droop"), has("roundeyes") || child);
    let shut = mood == "happy" && (elder || l.build == "stout" || sleepy) || mood == "love" && (sleepy || elder);
    // half width, half height: women and children wider open, men plainer, elders smaller
    let (ew, eh) = if child { (5.0, 5.3) } else if fem { (5.1, 4.7) } else { (4.5, 3.7) };
    let (ew, eh) = if elder { (ew * 0.90, eh * 0.84) } else { (ew, eh) };
    let eh = eh * if wide && !child { 1.12 } else if keen { 0.86 } else if sleepy { 0.88 } else if droop { 0.92 } else { 1.0 };
    let eh = eh * match mood { "surprised" => 1.20, "angry" => 0.84, "sad" => 0.94, "happy" => 0.92, _ => 1.0 };
    let bc = if matches!(hs, "bald" | "mohawk") { 0x8c8488 } else if l.haircol >> 16 & 255 > 0xc4 && l.haircol & 255 > 0x90 { mix(sh(l.haircol), rgb(0x6a5c70), 0.35) } else { mix(hc.base, hc.ln, 0.45) };
    // lash ink takes a little of the skin, so it never looks like paint
    let lash = mix(ink, ssh, if fem { 0.06 } else { 0.18 });
    let mut brows = vec![];
    for (i, (x, k)) in [(fx - 8.0, 1.0f32), (fx + 7.2, 0.86)].into_iter().enumerate() {
        let o = if i == 0 { -1.0f32 } else { 1.0 }; // towards the outer corner
        let (w, t) = (ew * k, if keen { -0.7 } else if droop { 0.7 } else { -0.15 }); // outer-corner lift
        let e = |u: f32, v: f32| (x + u * o * w, ey + v * eh + t * u);
        if has("eyepatch") && i == 1 { f.line_on(&[(cx - fw, crown + 9.0), (x, ey - 5.0)], 1.1, 0x2c2430, 1.0); f.blob(&[(x - 5.6, ey - 4.6), (x + 4.8, ey - 4.2), (x + 4.4, ey + 1.8), (x, ey + 5.4), (x - 4.8, ey + 2.4)], 0x2c2430); f.ink_on(&[(x - 4.0, ey - 3.0), (x, ey - 3.6), (x + 3.4, ey - 3.0)], 0.7, 0.5, 0x6a5e74, 0.9); continue }
        if shut { f.ink(&[e(-0.95, 0.42), e(-0.4, -0.18), e(0.3, -0.22), e(1.0, 0.42)], 1.25, 0.6, lash, 1.0); if fem { f.ink(&[e(0.86, 0.22), e(1.28, 0.14)], 0.8, 0.1, lash, 1.0) } }
        else {
            // how far the upper lid hangs
            let ld = if sleepy { 0.26 } else if mood == "sad" || keen { 0.12 } else { 0.0 };
            let (an, sa) = (if mood == "angry" { 0.34 } else { 0.0 }, if mood == "sad" { 0.26 } else { 0.0 });
            let up = [e(-0.96, 0.26), e(-0.70, -0.42 + ld + an), e(-0.12, -0.92 + ld + an * 0.8), e(0.52, -0.78 + ld * 0.8 + sa), e(0.98, -0.02 + sa * 0.6)];
            let mut open = up.to_vec(); open.extend([e(0.74, 0.58), e(0.10, 0.88), e(-0.58, 0.74)]);
            let mut q = new();
            q.poly(&curve(&open, true), rgb(0xfdf8f4), 1.0, false);
            let (ix, iy) = (x + if rest("shy") { -0.75 } else if rest("smirk") { 0.7 } else { 0.35 }, ey + eh * if mood == "sad" || rest("shy") || rest("wistful") { 0.12 } else { -0.02 });
            let ir = w * if mood == "surprised" { 0.50 } else if fem || child { 0.66 } else { 0.60 };
            let iv = if mood == "surprised" { eh * 0.72 } else { (eh * 0.98).max(ir) };
            let col = rgb(l.eye);
            let (dark, glow) = (mix(mix(rgb(0), col, 0.40), rgb(0x2a1838), 0.35), mix(col, rgb(0xfff2c0), 0.42));
            q.ell_on(ix, iy, ir + 0.25, iv + 0.25, dark, 1.0);
            // two flat tones and a crescent of light, rather than a gradient
            q.ell_on(ix, iy + iv * 0.10, ir * 0.86, iv * 0.86, col, 1.0);
            q.on(&[(ix - ir * 0.74, iy + iv * 0.30), (ix, iy + iv * 0.52), (ix + ir * 0.74, iy + iv * 0.30), (ix + ir * 0.46, iy + iv * 0.80), (ix, iy + iv * 0.94), (ix - ir * 0.46, iy + iv * 0.80)], glow, 0.95);
            q.ell_on(ix, iy + iv * 0.02, ir * 0.42, iv * 0.44, 0x20131f, 1.0);
            // shade the lid throws on the eyeball, then glints
            q.poly(&brush(&curve(&up, false), |_| eh * 0.30), mix(dark, rgb(0x54406c), 0.4), 0.42, true);
            q.ell_on(ix - ir * 0.36, iy - iv * 0.34, ir * 0.31, iv * 0.25, 0xffffff, 1.0); q.ell_on(ix + ir * 0.40, iy + iv * 0.42, ir * 0.16, iv * 0.12, 0xffffff, 0.9);
            if mood == "sad" { q.poly(&brush(&curve(&[e(0.80, 0.50), e(0.10, 0.80), e(-0.60, 0.66)], false), |_| eh * 0.10), 0xffffff, 0.75, true) }
            if mood == "love" { q.ell_on(ix - ir * 0.28, iy + iv * 0.48, ir * 0.20, iv * 0.15, 0xffffff, 0.95) }
            f.over(&q);
            // upper lash: a hair at the inner corner, fullest past the middle
            let full = if fem { 1.0 } else if child { 0.85 } else { 0.66 };
            f.poly(&brush(&curve(&up, false), |t| full * 0.62 * ((t * 1.25).powf(1.3).min(1.0) * (1.0 - ((t - 0.80) / 0.20).max(0.0) * 0.55) + 0.12)), lash, 1.0, false);
            if fem { f.ink(&[e(0.66, -0.62 + ld), e(1.04, -0.40 + ld * 0.5), e(1.34, -0.62)], 1.05, 0.35, lash, 1.0); if !elder { f.ink(&[e(0.92, -0.12), e(1.16, -0.10), e(1.32, -0.24)], 0.7, 0.2, lash, 1.0) } }
            f.ink(&[e(0.96, 0.02), e(0.70, 0.60), e(0.14, 0.88)], 0.5, 0.15, mix(lash, sln, 0.5), 0.85);
            f.ink(&[e(-0.56, -1.02 + ld * 1.2), e(0.06, -1.36 + ld * 1.2), e(0.78, -1.04 + ld * 1.2)], 0.45, 0.5, sln, 0.55);
            if elder || droop { f.ink(&[e(-0.6, 1.20), e(0.05, 1.42), e(0.7, 1.16)], 0.45, 0.5, sln, if elder { 0.55 } else { 0.3 }) }
        }
        // brow: full at the inner end, thinning outwards
        let bold = if has("thickbrow") { 2.1 } else if fem { 1.0 } else { 1.45 };
        let by = ey - eh - if fem || child { 3.7 } else { 3.1 } - if mood == "surprised" { 1.9 } else { 0.0 };
        let (inn, mid, end) = match mood { "sad" => (-2.6, -1.0, 1.5), "angry" => (2.7, 0.4, -1.6), "happy" | "love" => (-0.3, -1.5, 0.2), _ => if rest("stern") { (1.7, 0.2, -0.2) } else if rest("smirk") && i == 1 { (-0.8, -2.0, -0.4) } else if rest("shy") || rest("wistful") { (-1.5, -0.9, 0.9) } else if keen { (0.8, -0.5, -0.2) } else if droop { (-0.5, -0.5, 1.1) } else { (0.2, -0.8, 0.6) } };
        let line = curve(&[(x - o * w * 0.92, by + inn), (x - o * w * 0.1, by + (inn + mid) * 0.5 - 0.35), (x + o * w * 0.55, by + mid), (x + o * w * 1.24, by + end + 0.5)], false);
        let b = brush(&line, |t| bold * 0.5 * ((t * 9.0).min(1.0) * 0.4 + 0.6) * (1.0 - t.powf(1.8) * 0.88)); f.poly(&b, bc, 1.0, false); brows.push(b);
    }
    // nose: a turn of line and the shade it throws
    let nb = if has("bignose") { 1.5 } else { 1.0 };
    if child { f.ink(&[(fx + 1.6, ny - 0.6), (fx + 3.0, ny + 0.4), (fx + 1.6, ny + 1.0)], 0.7, 0.5, sln, 0.9) } else {
        f.on(&[(fx + 2.6, ey + 1.0), (fx + 3.6 + nb, ny - 1.0), (fx + 3.0, ny + 1.2), (fx + 0.8, ny + 1.6 * nb), (fx + 2.2, ny - 0.4)], ssh, 0.8);
        f.ink(&[(fx + 2.5, ey + 1.6), (fx + 3.0 + nb * 0.6, ny - 2.6), (fx + 3.7 + nb * 0.9, ny - 0.4), (fx + 2.2, ny + 1.0)], 0.62, 0.8, sln, 0.9);
        f.ink(&[(fx - 1.2 * nb, ny + 0.2), (fx - 0.4, ny + 1.0), (fx + 0.7, ny + 0.8)], 0.55, 0.5, sln, 0.8);
        f.ell_on(fx + 1.5, ny - 1.5, 0.55 * nb, 0.8, shi, 0.3 + 0.3 * lum);
    }
    // mouth
    let mx = fx + 1.3; let mw = if child { 3.3 } else if fem { 3.9 } else { 4.6 }; let eh0 = 4.0f32;
    let lip = mix(ssh, rgb(0xc0405a), if fem { 0.55 } else { 0.18 });
    let mc = mix(rgb(0x6a2438), sln, 0.4);
    let beard = has("beard") || has("longbeard");
    let mouth = |f: &mut Layer| match mood {
        "happy" | "love" => {
            // an open grin: flat top lip, deep curve below, teeth as one band
            let w = mw * if mood == "love" { 1.05 } else { 1.28 };
            let top = [(mx - w, my - 1.7), (mx - w * 0.5, my - 0.7), (mx, my - 0.4), (mx + w * 0.5, my - 0.8), (mx + w * 0.94, my - 1.9)];
            let mut p = curve(&top, false); p.extend(curve(&[(mx + w * 0.94, my - 1.9), (mx + w * 0.66, my + 1.7), (mx, my + 3.3), (mx - w * 0.68, my + 1.8), (mx - w, my - 1.7)], false));
            let mut q = new(); q.poly(&p, rgb(0x6e2036), 1.0, false);
            q.ell_on(mx, my + 3.6, w * 0.62, 1.9, 0xe0707a, 1.0);
            q.on(&[(mx - w * 1.1, my - 3.0), (mx + w * 1.1, my - 3.0), (mx + w * 0.86, my - 0.2), (mx + w * 0.4, my + 0.7), (mx, my + 1.0), (mx - w * 0.4, my + 0.8), (mx - w * 0.9, my - 0.1)], 0xfffaf2, 1.0);
            if has("gaptooth") { q.line_on(&[(mx, my - 1.0), (mx, my + 1.1)], 0.9, 0x6e2036, 1.0) }
            f.over(&q); f.ink(&top, 0.95, 0.5, mc, 1.0);
            f.ink(&[(mx + w * 0.94, my - 1.9), (mx + w * 0.66, my + 1.7), (mx, my + 3.3), (mx - w * 0.68, my + 1.8), (mx - w, my - 1.7)], 0.7, 0.5, mc, 1.0);
            for (d, y) in [(-1.0f32, -1.7), (0.95, -1.9)] { f.ink(&[(mx + d * w * 1.08, my + y - 0.9), (mx + d * w * 1.10, my + y + 0.1), (mx + d * w * 0.98, my + y + 0.7)], 0.55, 0.5, mix(mc, sln, 0.5), 0.9) }
        }
        "surprised" => { f.ell(mx, my + 0.8, 2.2, 2.7, mc); f.ell(mx, my + 0.9, 1.7, 2.1, 0x6e2036); f.ell_on(mx, my + 2.3, 1.3, 0.9, 0xe0707a, 1.0) }
        "sad" => {
            if fem { f.on(&[(mx - mw * 0.6, my + 1.0), (mx, my + 0.3), (mx + mw * 0.6, my + 1.0), (mx, my + 2.4)], lip, 0.6) }
            f.ink(&[(mx - mw * 0.95, my + 1.9), (mx - mw * 0.4, my + 0.5), (mx + mw * 0.2, my + 0.3), (mx + mw * 0.9, my + 1.7)], 0.95, 0.5, mc, 1.0); f.ink(&[(mx - 1.7, my + 3.3), (mx, my + 2.9), (mx + 1.5, my + 3.3)], 0.6, 0.5, sln, 0.5)
        }
        "angry" => {
            f.ink(&[(mx - mw * 1.0, my + 1.6), (mx - mw * 0.5, my + 0.3), (mx + mw * 0.3, my + 0.2), (mx + mw * 1.0, my + 1.2)], 1.15, 0.5, mc, 1.0); f.ink(&[(mx - 1.8, my + 2.9), (mx + 1.6, my + 2.8)], 0.7, 0.5, sln, 0.6);
            for d in [-1.0f32, 1.0] { f.ink(&[(fx - 0.2 + d * 1.1, ey - eh0 - 2.6), (fx - 0.2 + d * 0.8, ey - eh0 + 0.2)], 0.55, 0.5, sln, 0.7) }
        }
        _ if rest("grin") => {
            // a closed-jaw grin: a sliver of teeth between two smiling lips
            let w = mw * 1.18; let top = [(mx - w, my - 1.5), (mx - w * 0.4, my + 0.1), (mx + w * 0.3, my + 0.1), (mx + w, my - 1.7)];
            let mut p = curve(&top, false); p.extend(curve(&[(mx + w, my - 1.7), (mx + w * 0.5, my + 1.6), (mx - w * 0.45, my + 1.7), (mx - w, my - 1.5)], false));
            f.poly(&p, rgb(0xfffaf2), 1.0, false); if has("gaptooth") { f.line(&[(mx, my), (mx, my + 1.7)], 0.9, 0x6e2036) }
            f.ink(&top, 0.8, 0.5, mc, 1.0); f.ink(&[(mx + w, my - 1.7), (mx + w * 0.5, my + 1.6), (mx - w * 0.45, my + 1.7), (mx - w, my - 1.5)], 0.75, 0.5, mc, 1.0); f.ink(&[(mx - 1.5, my + 3.2), (mx, my + 3.6), (mx + 1.5, my + 3.2)], 0.6, 0.5, ssh, 1.0);
        }
        _ => {
            // how high each corner sits, and how wide the mouth rests
            let (ul, ur, k) = if rest("smirk") { (0.1, 1.9, 1.0) } else if rest("stern") { (-0.5, -0.3, 1.0) } else if rest("shy") { (0.5, 0.5, 0.62) } else if rest("soft") { (1.4, 1.4, 0.95) } else if rest("calm") { (0.35, 0.35, 0.9) } else if rest("wistful") { (-0.1, 0.2, 0.8) } else if droop { (0.3, 0.3, 1.0) } else { (0.95, 0.95, 1.0) };
            let mw = mw * k;
            if fem { f.on(&[(mx - mw * 0.8, my), (mx - 0.9, my - 1.25), (mx, my - 0.9), (mx + 0.9, my - 1.25), (mx + mw * 0.75, my), (mx, my + 0.4)], lip, 0.75); f.on(&[(mx - mw * 0.66, my + 0.2), (mx + mw * 0.62, my + 0.2), (mx, my + 2.1)], mix(lip, rgb(0xffb0b0), 0.25), 0.8); f.ell_on(mx - 0.4, my + 1.1, 0.9, 0.32, 0xffe8e0, 0.7) } else { f.ink(&[(mx - 1.9, my + 2.2), (mx, my + 2.7), (mx + 1.8, my + 2.2)], 0.7, 0.5, ssh, 1.0) }
            f.ink(&[(mx - mw, my - ul), (mx - mw * 0.4, my + 0.15), (mx + 0.2, my - 0.05), (mx + mw * 0.5, my + 0.15 - ur * 0.15), (mx + mw, my - ur)], 0.85, 0.5, mc, 1.0);
            if rest("smirk") { f.ink(&[(mx + mw * 1.02, my - ur - 1.0), (mx + mw * 1.2, my - ur), (mx + mw * 1.02, my - ur + 0.9)], 0.6, 0.5, sln, 0.8) }
        }
    };
    if !beard { mouth(&mut f) }
    if elder { let a = 0.55; f.ink(&[(fx - 5.0, ny + 0.4), (fx - 6.6, my - 2.0), (fx - 6.2, my + 0.6)], 0.6, 0.4, sln, a); f.ink(&[(fx + 7.0, ny + 0.4), (fx + 8.0, my - 2.0), (fx + 7.4, my + 0.4)], 0.6, 0.4, sln, a); for k in 0..2 { f.ink_on(&[(fx - 15.0, ey + 1.4 + k as f32 * 2.0), (fx - 18.2, ey + 2.4 + k as f32 * 2.6)], 0.5, 0.3, sln, a) } if !hat { for k in 0..2 { f.ink(&[(fx - 8.0, crown + 12.0 + k as f32 * 2.6), (fx, crown + 11.4 + k as f32 * 2.6), (fx + 8.0, crown + 12.2 + k as f32 * 2.6)], 0.5, 0.5, sln, 0.4) } } }
    if has("freckles") { for (x, y) in [(-14.0, 5.4), (-11.8, 7.0), (-9.4, 5.6), (-12.6, 8.8), (-8.0, 7.6), (6.0, 6.0), (8.4, 7.2), (10.2, 5.4), (8.6, 9.0), (-1.0, 4.0), (1.0, 5.0)] { f.ell_on(fx + x, ey + y, 0.52, 0.46, mix(ssh, sln, 0.3), 0.85) } }
    if has("mole") { let x = if has("smirk") { -6.4 } else { 5.4 }; f.ell(mx + x, my - 2.2, 0.6, 0.6, ink) } // clear of the smile
    if has("scar") { for (w, c, a) in [(1.3, ssh, 0.8), (0.6, shi, 1.0)] { f.ink_on(&[(fx + 10.4, ey - 9.5), (fx + 8.8, ey - 3.6)], w, 0.5, c, a); f.ink_on(&[(fx + 7.0, ey + 4.6), (fx + 5.6, ey + 11.0)], w, 0.5, c, a) } }
    if has("soot") { for (x, y, d, w, a) in [(-13.4, 6.4, 6.0, 1.9, 0.34), (-12.0, 8.0, 4.4, 1.3, 0.28), (3.4, -9.6, 4.6, 1.5, 0.24)] { f.ink_on(&[(fx + x, ey + y), (fx + x + d * 0.5, ey + y - 0.9), (fx + x + d, ey + y - 1.0)], w, 0.4, 0x3a2a2c, a) } }
    if has("flour") { for (x, y, d, w, a) in [(-13.6, 6.8, 6.4, 2.0, 0.62), (-12.0, 8.8, 4.6, 1.4, 0.5)] { f.ink_on(&[(fx + x, ey + y), (fx + x + d * 0.5, ey + y - 1.0), (fx + x + d, ey + y - 1.2)], w, 0.4, 0xffffff, a) } }
    if has("bandaid") { let c = [(fx - 4.4, ey + 4.6), (fx + 1.0, ey + 3.4), (fx + 5.6, ey + 4.8)]; let p = curve(&c, false); f.poly(&brush(&p, |_| 1.75), 0xa87850, 1.0, false); f.poly(&brush(&p, |_| 1.4), 0xf4d8b0, 1.0, false); f.poly(&brush(&p[7..14], |_| 1.4), 0xe0b484, 1.0, false); for k in [-0.8f32, 0.8] { f.ell(fx + 0.9 + k, ey + 3.7, 0.25, 0.25, 0xa87850) } }
    if has("stubble") {
        // a five o'clock shadow: fades in down the cheek, thins round the mouth, with a few hairs drawn
        let c = mix(hc.base, ssh, 0.45);
        f.poly_with(&curve(&[(cx - fw + 0.5, ey + 3.0), (cx - jw + 2.0, my - 7.0), (mx, my - 5.0), (cx + jw, my - 7.0), (cx + fw, ey + 3.0), (cx + jw + 3.0, chin), (m, chin + 3.0), (cx - jw - 2.0, chin)], true), true, |x, y| {
            let edge = ((x - m).abs() / fw).powi(2) * 5.0;
            let q = (((x - mx) / (mw + 1.8)).powi(2) + ((y - my - 0.6) / 2.6).powi(2)).min(1.0);
            (c, 0.40 * ((y - (my - 4.6) + edge) / 5.0).clamp(0.0, 1.0) * (0.35 + 0.65 * q))
        });
        for i in 0..26 { let (x, y) = (cx - jw + 2.0 + (i * 17 % 25) as f32 * jw * 0.085, my + 0.6 + (i * 7 % 9) as f32 * (chin - my) / 10.0); if ((x - mx) / (mw + 1.0)).powi(2) + ((y - my) / 2.4).powi(2) > 1.0 { f.ink_on(&[(x, y), (x + 0.3, y + 1.0)], 0.32, 0.4, hc.ln, 0.55) } }
    }
    // moustache: one shape either side of the lip's dip, tips where `end` says
    let tache = |f: &mut Layer, g: &Hair, w: f32, end: (f32, f32), fat: f32| {
        let mut q = new(); let mut p = vec![];
        let side = |k: f32| -> (Vec<P>, Vec<P>) { let o = |x: f32, y: f32| (mx + k * x, my + y); (curve(&[o(0.0, -3.0), o(w * 0.34, -3.5 - fat), o(w * 0.78, -1.9 + end.1.max(-1.0) * 0.3), o(end.0, end.1)], false), curve(&[o(end.0, end.1), o(w * 0.88, 0.5 + end.1.max(0.0) * 0.5), o(w * 0.46, 0.7 + fat), o(0.0, -0.9)], false)) };
        let (a, b) = side(1.0); p.extend(a); p.extend(b); let (a, b) = side(-1.0); p.extend(b.into_iter().rev()); p.extend(a.into_iter().rev());
        q.poly(&p, g.base, 1.0, false);
        q.on(&[(mx + 0.4, my - 5.0), (mx + w + 4.0, my - 6.0), (mx + w + 4.0, my + 3.0), (mx + 1.0, my + 1.0), (mx + w * 0.5, my - 1.4)], g.sh, 0.8);
        for k in [-1.0f32, 1.0] { for e in [0.0f32, 1.0] { q.ink_on(&[(mx + k * 0.8, my - 2.3 + e), (mx + k * w * 0.5, my - 2.3 + e * 1.3), (mx + k * end.0 * 0.86, my + end.1 * 0.7 + e * 0.5)], 0.5, 0.4, g.gr, 0.7) } }
        q.ink_on(&[(mx - 1.4, my - 2.9), (mx - w * 0.45, my - 3.3), (mx - w * 0.8, my - 2.6)], 0.8, 0.5, g.hi, 0.7);
        q.contour(lw, g.ln); q.cast(f, 0.2, 1.1, ssh, 0.7); f.over(&q)
    };
    if beard {
        let mut q = new(); let lb = has("longbeard"); let d = if lb { 21.0 } else { 6.0 };
        // sideburns run up into the hair, or fade out by the ear where there is none
        let up: f32 = if hs == "bald" { 3.0 } else { -11.0 };
        let mut p = curve(&[(mx - 3.2, my - 3.4), (mx - 6.0, my - 2.6), (cx - jw + 3.0, my - 3.4), (cx - fw + 2.6, ey + up.max(0.0) + 4.0), (cx - fw + 0.5, ey + up - 1.0)], false);
        p.extend(curve(&[(cx - fw + 0.3, ey + up - 1.0), (cx - fw - 0.4, ey + 6.0), (cx - jw - 1.8, my + 1.0), (m - cw - 6.0, chin + 0.5)], false));
        let tips: &[(f32, f32)] = if lb { &[(-6.6, 0.42), (-4.4, 0.72), (-0.6, 1.0), (3.4, 0.76), (6.0, 0.44)] } else { &[(-6.4, 0.62), (-2.6, 0.96), (1.6, 1.0), (5.6, 0.6)] };
        let mut from = (m - cw - 6.0, chin + 0.5);
        for (i, t) in tips.iter().enumerate() { let t = (m + t.0 * if lb { 1.0 } else { cw / 5.6 }, chin + d * t.1); let to = tips.get(i + 1).map_or((m + cw + 4.8, chin + 0.2), |n| { let n = (m + n.0 * if lb { 1.0 } else { cw / 5.6 }, chin + d * n.1); ((t.0 + n.0) * 0.5, t.1.min(n.1) - if lb { 2.6 } else { 1.3 }) }); p.extend(bez(from, (from.0 + (t.0 - from.0) * 0.2, from.1 + (t.1 - from.1) * 0.7), t)); p.extend(bez(t, (to.0 + (t.0 - to.0) * 0.2, to.1 + (t.1 - to.1) * 0.7), to)); from = to }
        p.extend(curve(&[(cx + jw + 1.8, my + 0.4), (cx + fw - 0.4, ey + 5.0), (cx + fw - 0.8, ey + up - 1.0)], false));
        p.extend(curve(&[(cx + fw - 1.0, ey + up - 1.0), (cx + fw - 2.4, ey + up.max(0.0) + 4.0), (cx + jw - 2.4, my - 3.4), (mx + 5.6, my - 2.6), (mx + 3.2, my - 3.4)], false));
        q.poly(&p, hc.base, 1.0, false);
        q.on(&[(cx + fw + 4.0, ey - 8.0), (cx + fw - 1.4, ey + 4.0), (cx + jw - 3.0, my + 1.0), (m + 3.0, chin), (m + 1.0, chin + d + 3.0), (cx + fw + 10.0, chin + d)], hc.sh, 0.85);
        for i in 0..9 { let u = i as f32 / 4.0 - 1.0; let (x0, y0) = (m + u * (jw + 0.4), my + 2.0 - u * u * 6.0); let end = (m + u * cw * if lb { 0.9 } else { 1.5 }, chin + d * (0.9 - u * u * 0.6)); let bow = if lb { (i as f32 * 1.7).sin() * 1.4 } else { 0.0 }; q.ink_on(&[(x0, y0), ((x0 + end.0) * 0.5 + u * 1.6 + bow, (y0 + end.1) * 0.5), end], 0.6, 0.5, if i == 2 || i == 3 { hc.hi } else { hc.gr }, 0.7) }
        q.on(&[(mx - 2.4, my + 1.8), (mx + 2.4, my + 1.8), (mx + 1.2, my + 3.8), (mx - 1.2, my + 3.8)], hc.sh, 0.7);
        q.contour(lw, hc.ln); q.cast(&mut f, 0.0, -0.9, ssh, 0.5); f.over(&q);
        mouth(&mut f);
        if mood.is_empty() || matches!(mood, "sad" | "angry") { tache(&mut f, &hc, 7.0, (7.6, 1.6), 0.5) } else { tache(&mut f, &hc, 7.0, (8.0, -0.4), 0.2) }
    }
    if has("mustache") { let g = if hs == "balding" { Hair::of(0xe8e4e8) } else { Hair::of(l.haircol) }; if hs == "balding" { tache(&mut f, &g, 8.0, (10.6, -4.4), 0.4) } else { tache(&mut f, &g, 7.6, (8.8, 2.6), 0.9) } }
    if has("wheat") { f.line(&[(mx + 2.0, my), (mx + 15.0, my - 4.0)], 0.6, 0xc8a048); for k in 0..5 { f.ell(mx + 13.0 + k as f32 * 1.7, my - 3.8 - k as f32 * 0.7 + (k % 2) as f32, 1.4, 0.9, 0xecc868) } }

    // ---------------------------------------------------------------- hair in front
    let mut q = new();
    // the head of hair down to a cut line given right to left; its corners stay sharp
    let cap = |q: &mut Layer, v: f32, cut: &[P]| {
        let mut p = curve(&[at(-sx0 + 0.6, c * 0.5), at(-sx0 - v * 0.6, 14.0), at(-sx0 * 0.84 - v * 0.5, 3.0), at(-6.0, -3.2 - v), at(5.0, -3.6 - v), at(sx1 * 0.84 + v * 0.5, 2.6), at(sx1 + v * 0.6, 13.0), at(sx1 - 0.6, c * 0.46)], false);
        p.extend_from_slice(cut);
        q.poly(&p, hc.base, 1.0, false);
        q.on(&[at(9.0, -14.0), at(12.0, 0.0), at(sx1 - 2.5, 12.0), at(sx1 - 2.0, 30.0), at(40.0, 30.0), at(40.0, -14.0)], hc.sh, 0.85);
    };
    // strands run from the parting to where the hair divides
    let strand = |q: &mut Layer, part: P, to: P, bend: f32, w: f32| { let m = lerp(to, part, 0.45); let d = (to.0 - part.0).signum() * bend; q.ink_on(&[to, (m.0 + d, m.1 - bend.abs() * 0.5), lerp(to, part, 0.84)], w, 0.12, hc.gr, 0.62) };
    // a fringe: one shape with parted, pointed tips, given left to right
    let fringe = |q: &mut Layer, v: f32, part: (f32, f32), tips: &[(f32, f32)], depth: f32, yl: f32, yr: f32| {
        let pt = at(part.0, part.1); let n = tips.len();
        let mut notch = vec![at(-sx0 + 3.2, yl)];
        for i in 1..n { let (a, b) = (tips[i - 1], tips[i]); notch.push(at((a.0 + b.0) * 0.5 + (part.0 - (a.0 + b.0) * 0.5) * 0.10, a.1.min(b.1) - depth * if i % 2 == 0 { 1.0 } else { 0.72 })) }
        notch.push(at(sx1 - 2.6, yr));
        let mut cut = vec![];
        for i in (0..n).rev() {
            let t = at(tips[i].0, tips[i].1); let (l, r) = (notch[i], notch[i + 1]);
            let ctl = |a: P| (a.0 + (t.0 - a.0) * 0.22, a.1 + (t.1 - a.1) * 0.70);
            cut.extend(bez(r, ctl(r), t)); cut.extend(bez(t, ctl(l), l));
        }
        cap(q, v, &cut);
        for i in 0..n {
            let t = at(tips[i].0, tips[i].1); let (l, r) = (notch[i], notch[i + 1]);
            let mid = lerp(l, r, 0.52);
            // each tuft turns away from the light on its right side
            let mut p = bez((r.0 + 0.6, r.1 - 1.0), (r.0 + (t.0 - r.0) * 0.15 + 0.6, r.1 + (t.1 - r.1) * 0.75), (t.0, t.1 + 0.4)); p.extend(bez((t.0, t.1 + 0.4), (mid.0 + 0.4, lerp(mid, t, 0.45).1), (lerp(r, pt, 0.34).0, lerp(r, pt, 0.34).1)));
            q.poly(&p, hc.sh, 0.72, true);
            if i > 0 { strand(q, pt, l, 1.2, 0.95) }
            strand(q, pt, (mid.0 - 0.8, mid.1 - 1.6), 1.0, 0.5);
        }
    };
    // hair drawn back from a parting to the temples, forehead showing
    let curtain = |q: &mut Layer, v: f32, part: (f32, f32), yl: f32, yr: f32| {
        let (p, l, r) = (at(part.0, part.1), at(-sx0 + 3.6, yl), at(sx1 - 2.8, yr));
        let mut cut = bez(r, (r.0 - 1.6, p.1 + 0.6), p); cut.extend(bez(p, (l.0 + 1.0, p.1 + 0.4), l));
        cap(q, v, &cut);
        let top = (p.0 - 0.6, crown - 2.6 - v);
        for (d, x, y) in [(0.0f32, -sx0 + 1.6, yl - 2.0), (1.0, -sx0 + 0.6, yl - 7.0), (2.0, -sx0 * 0.86, yl - 12.0)] { q.ink_on(&[at(x, y), at(x * 0.72 + part.0 * 0.28, part.1 - 1.6 - d * 2.2), (top.0 - 0.6, top.1 + 4.2 - d)], 0.75 - d * 0.12, 0.35, hc.gr, 0.6) }
        for (d, x, y) in [(0.0f32, sx1 - 1.0, yr - 2.0), (1.0, sx1 - 0.6, yr - 6.5), (2.0, sx1 * 0.8, yr - 11.0)] { q.ink_on(&[at(x, y), at(x * 0.7 + part.0 * 0.3, part.1 - 1.6 - d * 2.2), (top.0 + 1.0, top.1 + 4.2 - d)], 0.7 - d * 0.12, 0.35, hc.gr, 0.6) }
        q.ink_on(&[(p.0, p.1 + 0.2), (p.0 - 0.3, (p.1 + top.1) * 0.5), top], 0.7, 0.15, hc.gr, 0.8);
    };
    let locks = |q: &mut Layer, v: &[(f32, f32, f32, f32, f32, f32, f32)]| for &(x0, y0, x1, y1, x2, y2, w) in v { hc.lock(q, &[at(x0, y0), at(x1, y1), at(x2, y2)], w) };
    let e0 = ey - crown; // eye line
    let b0 = e0 - if fem || child { 8.6 } else { 7.0 }; // where the brows are; most fringes stop about here
    match hs {
        "bald" | "balding" => {}
        "crew" => { cap(&mut q, -0.6, &curve(&[at(sx1 - 2.4, 15.0), at(sx1 - 2.8, 11.0), at(sx1 - 5.0, 9.6), at(sx1 - 8.6, 6.4), at(1.0, 4.8), at(-sx0 + 9.4, 6.4), at(-sx0 + 5.8, 9.8), at(-sx0 + 3.6, 11.2), at(-sx0 + 3.0, 16.0)], false)); for i in 0..40 { let a = i as f32 * 2.4; let d = (i as f32 / 40.0).sqrt(); let (x, y) = (a.cos() * 15.0 * d - 1.0, 1.5 + a.sin() * 4.6 * d); q.ink_on(&[at(x - 0.5, y + 0.8), at(x + 0.5, y - 0.8)], 0.5, 0.5, if x < 2.0 && y < 1.0 { hc.hi } else { hc.ln }, 0.42) } }
        "short" => fringe(&mut q, 0.8, (5.0, -2.0), &[(-12.0, b0 - 1.0), (-6.4, b0 - 0.4), (-0.6, b0 - 2.0), (5.4, b0 - 3.0), (10.6, b0 - 1.4)], 5.6, 15.0, 13.0),
        "swept" => {
            let mut p = curve(&[at(-15.0, 8.0), at(-16.4, -1.0), at(-8.0, -8.6), at(3.0, -10.4), at(12.0, -11.6)], false);
            for (a, b, z) in [((12.0, -11.6), (11.0, -8.0), (8.6, -6.6)), ((8.6, -6.6), (14.0, -7.0), (20.0, -8.4)), ((20.0, -8.4), (17.6, -3.0), (13.6, -1.6)), ((13.6, -1.6), (18.0, -1.0), (22.4, 1.0)), ((22.4, 1.0), (20.0, 6.0), (13.0, 9.0))] { p.extend(bez(at(a.0, a.1), at(b.0, b.1), at(z.0, z.1))) }
            q.poly(&p, hc.base, 1.0, false); q.on(&[at(-4.0, -1.0), at(8.0, -4.0), at(24.0, -3.0), at(20.0, 12.0), at(-6.0, 10.0)], hc.sh, 0.6);
            for (x, y, x1, y1) in [(8.6, -6.6, -1.0, -6.4), (13.6, -1.6, 2.0, -2.6)] { q.ink_on(&[at(x, y), at(x1, y1), at(-12.0, 1.0)], 0.9, 0.15, hc.gr, 0.7) } q.ink_on(&[at(-13.0, -1.0), at(-6.0, -6.6), at(4.0, -8.0)], 1.7, 0.5, hc.hi, 0.7);
            fringe(&mut q, 1.4, (-10.0, 0.0), &[(-13.0, b0 + 0.6), (-6.0, b0 - 3.4), (1.6, b0 - 3.6), (8.8, b0 - 2.6), (13.4, b0 + 1.0)], 4.6, 15.0, 15.0) }
        "spiky" => { locks(&mut q, &[(-9.0, 4.0, -16.0, -1.0, -20.0, -6.0, 4.8), (-4.0, 2.0, -9.0, -5.0, -10.0, -12.0, 5.2), (2.0, 2.0, 1.0, -7.0, 3.0, -14.0, 5.4), (8.0, 3.0, 11.0, -4.0, 15.0, -10.0, 5.0), (12.0, 6.0, 18.0, 2.0, 23.0, -1.0, 4.4), (-13.0, 9.0, -20.0, 7.0, -24.0, 5.0, 4.0)]); fringe(&mut q, 1.0, (0.0, -1.0), &[(-13.0, b0 + 1.6), (-7.0, b0 - 0.6), (-0.6, b0 + 0.6), (5.6, b0 - 1.4), (11.4, b0 + 0.8)], 5.0, 14.0, 12.0) }
        "curly" | "afro" => {
            let v = if hs == "afro" { 5.0 } else { 2.4 };
            if hat { for k in [-1.0f32, 1.0] { for (x, y) in [(15.0, 9.0), (19.6, 13.0), (17.6, 19.0), (22.0, 21.0)] { curls(&mut q, &hc, cx + k * x, crown + y, 3.6, 3.6, 3.6, 2) } } for i in 0..7 { curls(&mut q, &hc, cx - 12.0 + i as f32 * 4.0, crown + 9.4 + (i as f32 - 3.0).abs() * 0.5, 3.0, 3.0, 2.6, 2) } }
            else {
                curls(&mut q, &hc, cx, crown + 0.6, fw + v - 1.0, 8.4 + v * 0.8, 4.6, 34);
                for k in [-1.0f32, 1.0] { for (x, y) in [(15.4, 7.0), (17.0, 12.0), (17.4, 17.0)] { curls(&mut q, &hc, cx + k * x, crown + y, 3.4, 3.4, 3.4, 2) } }
                for i in 0..7 { curls(&mut q, &hc, cx - 12.6 + i as f32 * 4.1, crown + 7.4 + (i % 2) as f32 * 1.4 + (i as f32 - 3.0).abs() * 0.7, 3.4, 3.2, 3.0, 2) }
            }
        }
        "ponytail" => { fringe(&mut q, 0.8, (6.0, -2.4), &[(-9.6, b0 + 0.4), (-3.6, b0 + 1.0), (3.0, b0 - 0.6), (9.6, b0 - 2.4)], 6.4, 13.0, 13.0); locks(&mut q, &[(-9.0, 1.0, -17.4, 8.0, -16.4, c * 0.80, 3.6)]) }
        "bun" => curtain(&mut q, 0.4, (3.0, 6.4), 18.0, 16.0),
        "locs" => { curtain(&mut q, 0.6, (2.0, 9.6), 20.0, 18.0); locks(&mut q, &[(-13.4, 8.0, -18.0, e0, -16.4, c * 0.86, 2.6)]) }
        "crownbraid" => { fringe(&mut q, 0.2, (4.0, -1.0), &[(-13.4, b0 + 2.0), (-7.6, b0 - 2.6), (-0.6, b0 - 4.0), (6.4, b0 - 4.4), (12.4, b0 - 0.4)], 3.4, 16.0, 14.0); if hs == "crownbraid" { for i in 0..13 { let a = std::f32::consts::PI * (1.02 + i as f32 / 12.0 * 0.96); let (x, y) = (cx + a.cos() * (fw + 0.6), crown + 11.0 + a.sin() * 13.0); let t = a + 1.57; let (dx, dy) = (t.cos() * 2.6, t.sin() * 2.6); for (e, cc) in [(-1.0f32, hc.base), (1.0, hc.sh)] { let (u, v) = (a.cos() * 1.7 * e, a.sin() * 1.7 * e); q.blob(&[(x - dx + u * 0.2, y - dy + v * 0.2), (x + u * 1.6, y + v * 1.6), (x + dx + u, y + dy + v), (x - u * 0.3, y - v * 0.3)], if e < 0.0 { cc } else { hc.hi }) } q.ink(&[(x - dx, y - dy), (x, y), (x + dx * 0.6 + a.cos() * 2.4, y + dy * 0.6 + a.sin() * 2.4)], 0.5, 0.5, hc.ln, 0.85) } } }
        "messybun" | "updo" => {
            fringe(&mut q, 1.0, (2.0, -2.6), &[(-10.4, b0 + 0.6), (-4.4, b0 + 1.2), (1.8, b0 + 0.4), (7.6, b0 + 0.2), (12.0, b0 - 1.6)], 5.4, 14.0, 12.0);
            if hs == "updo" { for k in [-1.0f32, 1.0] { hc.lock(&mut q, &[at(k * 14.6, 11.0), at(k * 18.0, e0 + 1.0), at(k * 15.4, e0 + 8.0), at(k * 17.6, c - 1.0)], 2.6) } } else { locks(&mut q, &[(-14.0, 9.0, -18.4, e0 + 3.0, -15.8, c - 2.0, 2.7), (14.0, 8.0, 17.0, e0 + 1.0, 15.4, c - 6.0, 2.3)]) }
        }
        "bob" => { fringe(&mut q, 1.6, (1.0, -3.0), &[(-11.6, b0 + 1.2), (-6.4, b0 + 1.6), (-1.0, b0 + 1.4), (4.6, b0 + 1.4), (10.0, b0 + 0.8)], 3.4, 14.0, 13.0); locks(&mut q, &[(-13.0, 6.0, -20.0, e0 + 4.0, -14.5, c + 3.0, 4.4), (13.0, 6.0, 18.4, e0 + 4.0, 14.5, c + 1.0, 3.8)]) }
        "wavy" => { curtain(&mut q, 2.4, (1.0, 6.4), 20.0, 18.0); if !fem { locks(&mut q, &[(1.6, 5.0, 6.4, 10.0, 4.6, 17.0, 1.5), (0.6, 5.0, -4.6, 9.0, -5.4, 14.0, 1.2)]) } for (k, a) in [(-1.0f32, 4.6f32), (1.0, 4.0)] { hc.lock(&mut q, &[at(k * 13.6, 7.0), at(k * 17.0, e0 - 1.0), at(k * 16.6, c * 0.74), at(k * 19.6, c + 1.0), at(k * 15.0, c + 9.0)], a) } }
        "wild" => {  fringe(&mut q, 2.6, (1.0, -4.0), &[(-11.0, b0 + 2.6), (-5.0, b0 - 0.2), (1.2, b0 + 1.8), (7.0, b0 - 0.8), (12.4, b0 + 2.4)], 6.0, 14.0, 13.0); locks(&mut q, &[(-13.0, 6.0, -19.0, e0, -17.0, c * 0.88, 4.0), (13.4, 6.0, 18.0, e0 - 2.0, 16.0, c * 0.74, 3.4)]) }
        "long" | "flow" => { let v = if hs == "flow" { 2.0 } else { 0.8 }; curtain(&mut q, v, (-1.0, 6.0), 21.0, 19.0); for (k, w) in [(-1.0f32, 4.2f32), (1.0, 3.5)] { hc.lock(&mut q, &[at(k * 14.0, 9.0), at(k * 17.4, c * 0.62), at(k * (16.6 + v * 1.4), c + 10.0), at(k * (15.8 + v * 2.0), c + 54.0)], w * 1.12) } }
        "braid" => { curtain(&mut q, 0.8, (-5.0, 6.4), 19.0, 18.0); locks(&mut q, &[(-13.6, 8.0, -17.6, e0 - 2.0, -15.6, c * 0.72, 3.2)]) }
        "pigtails" => fringe(&mut q, 0.6, (0.0, -3.0), &[(-13.0, b0 + 1.6), (-7.6, b0 + 1.0), (-1.6, b0 + 0.6), (4.6, b0 + 0.6), (10.6, b0 + 1.0)], 3.8, 14.0, 12.0),
        "sidecut" => {
            q.poly_with(&curve(&[at(sx1 - 0.6, 17.0), at(sx1 * 0.84, 3.0), at(4.0, 0.0), at(8.0, 8.0), at(sx1 - 3.0, 19.0)], true), false, |_, _| (mix(hc.base, ssh, 0.42), 1.0));
            let mut p = curve(&[at(11.4, 7.0), at(12.0, 0.0), at(5.0, -7.0), at(-6.0, -8.0), at(-15.0, -3.0), at(-sx0 - 0.8, 7.0), at(-sx0 + 0.4, 18.0), at(-14.6, b0 + 5.0)], false);
            p.extend(bez(at(-14.6, b0 + 5.0), at(-14.0, 14.0), at(-11.0, 12.0))); p.extend(bez(at(-11.0, 12.0), at(-10.0, b0), at(-7.0, b0 + 0.6))); p.extend(bez(at(-7.0, b0 + 0.6), at(-5.0, 12.0), at(-3.0, 11.0))); p.extend(bez(at(-3.0, 11.0), at(-1.0, 14.0), at(2.0, 14.4))); p.extend(bez(at(2.0, 14.4), at(8.0, 12.0), at(11.4, 7.0)));
            q.poly(&p, hc.base, 1.0, false);
            q.on(&[at(12.0, 3.0), at(2.0, 6.0), at(-6.0, 11.0), at(-9.0, 21.0), at(4.0, 18.0), at(16.0, 8.0)], hc.sh, 0.7);
            for (x, y, x1, y1) in [(-3.0, 11.0, 2.0, 3.0), (-11.0, 12.0, -5.0, 2.0), (-16.0, 10.0, -9.0, -2.0), (4.0, 8.0, 5.0, 1.0)] { q.ink_on(&[at(x, y), at(x1, y1), at(10.0, 1.0 + (y1 - 3.0) * 0.4)], 0.8, 0.2, hc.gr, 0.6) }
        }
        "mohawk" => { q.poly_with(&curve(&[at(-sx0 + 1.4, 15.0), at(-sx0 * 0.8, 3.0), at(0.0, -1.4), at(sx1 * 0.8, 3.0), at(sx1 - 1.0, 15.0), at(9.0, 7.0), at(-9.0, 8.0)], true), false, |_, _| (mix(rgb(0xc8c4cc), ssh, 0.45), 1.0)); locks(&mut q, &[(6.0, 2.0, 10.0, -8.0, 15.0, -11.0, 4.6), (2.0, 2.0, 3.0, -10.0, 6.0, -15.0, 5.0), (-2.0, 3.0, -4.0, -8.0, -4.0, -14.0, 5.0), (-3.0, 0.0, -8.0, 3.0, -5.0, 13.0, 4.2)]) }
        _ => fringe(&mut q, 0.6, (2.0, -2.0), &[(-10.0, b0), (-3.0, b0), (4.0, b0 - 1.0), (10.0, b0)], 5.0, 14.0, 13.0),
    }
    if hs == "balding" {
        // what is left grows round the back, from the temple to behind the ear
        for (k, w) in [(-1.0f32, 1.0f32), (1.0, 0.7)] {
            let o = |x: f32, y: f32| at(k * (fw + x * w), e0 + y);
            let mut p = curve(&[o(-3.0, -16.0), o(1.4, -14.0), o(4.6, -8.0), o(4.8, -2.0)], false);
            for (a, z) in [((5.0, 1.6), (3.0, 0.0)), ((2.6, 3.6), (0.8, 0.0))] { let f0 = *p.last().unwrap(); let (t, z) = (o(a.0, a.1), o(z.0, z.1)); p.extend(bez(f0, lerp(f0, (f0.0, t.1), 0.6), t)); p.extend(bez(t, lerp(z, (z.0, t.1), 0.6), z)) }
            p.extend(curve(&[o(-0.6, -3.0), o(-1.2, -7.0), o(-2.8, -11.0), o(-4.4, -14.0)], false));
            q.poly(&p, hc.base, 1.0, false);
            if k > 0.0 { q.on(&[o(-6.0, -18.0), o(8.0, -18.0), o(8.0, 6.0), o(-2.0, 6.0)], hc.sh, 0.7) }
            for d in [0.0f32, 1.6] { q.ink_on(&[o(-2.0 + d, -13.5), o(1.4 + d, -8.0), o(2.0 + d, -1.0)], 0.6, 0.6, hc.gr, 0.7) }
        }
    }
    if !matches!(hs, "bald" | "balding" | "crew" | "curly" | "afro" | "mohawk") && !hat {
        // shine lies across the crown: a long gleam and a short one after it
        let arc = |x: f32, d: f32| at(x, 5.2 + d - (1.0 - (x / 18.0).powi(2)).max(0.0).sqrt() * 6.0);
        for (x0, x1, w, a) in [(-13.4f32, 0.6f32, 1.0f32, 0.62), (2.4, 7.6, 0.62, 0.5)] { let v: Vec<P> = (0..=14).map(|i| arc(x0 + (x1 - x0) * i as f32 / 14.0, 0.6)).collect(); q.poly(&brush(&v, |t| w * (t * (1.0 - t) * 4.0).powf(0.6)), hc.hi, a, true) }
    }
    if has("streak") { let pale = if l.haircol == 0x3a2a5e { 0xb8a4ec } else { 0xf0ecec }; let v = if hs == "wild" { 2.6 } else { 0.8 }; let path = curve(&[at(-1.0, -4.6 - v), at(-9.0, 0.0), at(-15.4, 9.0), at(-17.0, e0), at(-16.0, c * 0.8)], false); q.poly(&brush(&path, |t: f32| 1.7 * (t * 6.0).min(1.0) * (1.0 - t * 0.7)), rgb(pale), 1.0, true); q.poly(&brush(&path.iter().map(|p| (p.0 + 0.7, p.1 + 0.5)).collect::<Vec<_>>(), |t| 0.5 * (1.0 - t)), sh(pale), 0.8, true) }
    if hat && hs != "afro" { q.erase(&[(0.0, -5.0), (96.0, -5.0), (96.0, crown + 3.0), (0.0, crown + 3.0)]) }
    q.contour(lw, hc.ln);
    q.cast(&mut f, 0.9, 2.2, ssh, 0.9);
    // brows read through the fringe, or feelings would be hidden by it
    if !hat || has("kerchief") { for b in &brows { q.poly(b, hc.ln, 0.42, true) } }
    if hat { f.on(&[at(-fw - 3.0, 0.0), at(fw + 3.0, 0.0), at(fw + 2.0, 11.0), at(0.0, 14.5), at(-fw - 2.0, 12.0)], ssh, 0.8) }
    out.over(&f);
    if hs == "bald" { out.ell_on(cx - 5.0, crown + 5.4, 5.0, 2.4, shi, 0.8) }
    // brows and lashes stay readable through fine hair
    out.over(&q);

    // ---------------------------------------------------------------- finishing touches
    let mut t = new();
    if has("earrings") { let (x, y) = (cx - fw - 0.6, ey + 9.4); if has("turban") { t.ring(x, y + 4.4, 3.6, 4.2, 1.1, gold) } else { t.ell(x, y, 1.0, 1.0, gold); t.blob(&[(x, y + 1.0), (x + 1.7, y + 4.4), (x, y + 6.4), (x - 1.7, y + 4.4)], gold); t.ell(x - 0.5, y + 4.0, 0.5, 0.9, 0xfff4c8) } t.contour(0.4, ln(gold)) }
    if has("pipe") { t.line(&[(mx + 2.4, my + 0.4), (mx + 9.0, my + 2.0)], 1.2, 0x4a3028); t.blob(&[(mx + 8.0, my - 2.4), (mx + 12.4, my - 2.4), (mx + 12.0, my + 3.6), (mx + 8.4, my + 3.6)], 0x7a4c34); t.ell(mx + 10.2, my - 2.4, 2.1, 0.7, 0x2c1c1c); t.contour(0.42, 0x4a3430) }
    if has("glasses") { for (x, k) in [(fx - 8.0, 1.0f32), (fx + 7.2, 0.86)] { t.ring(x, ey + 0.4, 7.0 * k, 6.5, 1.0, 0x5e3a2c); t.ink(&[(x - 4.0 * k, ey - 1.0), (x - 1.6 * k, ey - 4.0)], 0.9, 0.5, 0xffffff, 0.65) } t.line(&[(fx - 1.6, ey - 0.4), (fx + 0.2, ey - 1.2), (fx + 1.6, ey - 0.4)], 0.9, 0x5e3a2c); t.line(&[(fx - 15.2, ey - 0.6), (cx - fw - 0.6, ey - 1.4)], 0.9, 0x5e3a2c) }
    if has("monocle") { t.ring(fx + 7.2, ey + 0.3, 5.6, 5.8, 1.3, ln(gold)); t.ring(fx + 7.2, ey + 0.3, 5.6, 5.8, 0.8, gold); t.ink(&[(fx + 4.4, ey - 1.0), (fx + 6.2, ey - 3.6)], 0.8, 0.5, 0xffffff, 0.7); t.line(&[(fx + 12.2, ey + 3.0), (fx + 14.8, ey + 14.0), (fx + 12.0, ey + 27.0)], 0.75, ln(gold)); t.line(&[(fx + 12.2, ey + 3.0), (fx + 14.8, ey + 14.0), (fx + 12.0, ey + 27.0)], 0.4, gold) }
    if has("headband") { t.poly(&brush(&curve(&[at(-sx0 + 0.6, 14.4), at(-12.0, 7.4), at(0.0, 5.0), at(11.0, 6.8), at(sx1 - 0.6, 12.0)], false), |t| 2.5 - (t - 0.7).max(0.0) * 4.0), rgb(red), 1.0, false); t.line_on(&[at(-14.0, 9.0), at(-6.0, 5.2), at(3.0, 4.2)], 0.9, hi(red), 0.55); t.on(&[at(6.0, 0.0), at(8.0, 16.0), at(30.0, 20.0), at(30.0, 0.0)], sh(red), 0.8); for p in [[(-18.0, 14.0), (-24.0, 19.0), (-29.0, 20.0)], [(-18.0, 15.0), (-22.0, 22.0), (-25.0, 28.0)]] { let c = p.map(|q| at(q.0, q.1)); t.poly(&brush(&curve(&c, false), |t| 1.2 + t * 1.8), sh(red), 1.0, false) } t.ell(cx - 18.4, crown + 14.4, 2.0, 2.0, red); t.contour(lw, ln(red)) }
    if has("goggles") { t.poly(&brush(&curve(&[at(-sx0, 11.0), at(-10.0, 4.0), at(0.0, 2.4), at(11.0, 3.6), at(sx1, 10.0)], false), |_| 1.5), 0x4c3630, 1.0, false); for x in [-7.0f32, 7.4] { t.ell(cx + x, crown + 2.6, 6.8, 5.8, 0x7e5430); t.ell(cx + x, crown + 2.4, 5.9, 4.9, gold); t.ell(cx + x, crown + 2.6, 4.7, 3.8, 0x3c6680); t.ink_on(&[(cx + x - 3.0, crown + 3.4), (cx + x - 1.4, crown + 0.4), (cx + x + 1.4, crown - 0.4)], 1.4, 0.5, 0xcdeef4, 0.95) } t.contour(lw, 0x3a2620) }
    if has("pencil") { let (a, b) = ((cx - fw - 7.6, ey - 0.6), (cx - fw + 2.6, ey - 7.6)); t.line(&[a, b], 1.9, 0xe8b440); t.line(&[(a.0 + 0.3, a.1 + 0.5), (b.0 + 0.3, b.1 + 0.5)], 0.6, 0xb8842c); let d = (0.82f32, -0.56f32); t.poly(&[(b.0 - d.1 * 0.95, b.1 + d.0 * 0.95), (b.0 + d.1 * 0.95, b.1 - d.0 * 0.95), (b.0 + d.0 * 3.0, b.1 + d.1 * 3.0)], 0xf0dcb8, 1.0, false); t.ell(b.0 + d.0 * 2.6, b.1 + d.1 * 2.6, 0.45, 0.45, 0x4a3a38); t.ell(a.0, a.1, 1.2, 1.2, 0xe0909c); t.contour(0.4, 0x5a3a24) }
    if has("flower") { let (x, y) = (cx - fw + 0.4, crown + 9.0); t.blob(&[(x - 3.0, y + 3.0), (x - 11.0, y + 5.0), (x - 6.0, y + 8.4)], 0x5a9a54); for i in 0..5 { let a = i as f32 * 1.2566 - 0.6; t.ell(x + a.cos() * 3.9, y + a.sin() * 3.9, 3.3, 3.3, 0xf07c9c); t.ell(x + a.cos() * 4.6 - 0.5, y + a.sin() * 4.6 - 0.5, 1.5, 1.5, 0xffb4c6) } t.ell(x, y, 2.2, 2.2, 0xf8d468); t.contour(0.45, 0x7a2c48) }
    if has("antennae") { for k in [-1.0f32, 1.0] { t.ink(&[at(k * 4.0, 0.0), at(k * 8.0, -11.0), at(k * 21.0, -14.0)], 1.4, 0.2, 0xfff0c4, 1.0); for j in 0..7 { let u = j as f32 / 6.0; let (x, y) = (k * (6.0 + u * 14.0), -6.0 - (u * 1.6).sin() * 8.0); t.ink(&[at(x, y), at(x + k * 1.6, y - 3.4)], 0.6, 0.2, 0xffe0a0, 1.0) } t.ell(cx + k * 21.0, crown - 14.0, 2.6, 2.6, 0xffc850); t.ell(cx + k * 21.0 - 0.8, crown - 14.8, 0.9, 0.9, 0xffffff) } t.contour(0.4, 0xa87c3c); t.on(&[], 0, 0.0); t.poly(&[(fx, crown + 7.0), (fx + 2.6, crown + 11.0), (fx, crown + 15.6), (fx - 2.6, crown + 11.0)], 0xffd468, 1.0, false); t.poly(&[(fx, crown + 7.0), (fx, crown + 15.6), (fx - 2.6, crown + 11.0)], 0xfff0bc, 1.0, false) }
    // hats sit on the hairline, seen a little from above
    let hy = crown + 6.0;
    let brim = |t: &mut Layer, c: u32, w: f32, tw: f32, hh: f32, band: u32, flat: bool| {
        let mut u = new(); u.blob(&[(cx - w, hy + 0.5), (cx - w * 0.55, hy - 4.6), (cx, hy - 5.6), (cx + w * 0.6, hy - 4.6), (cx + w + 1.0, hy + 0.5), (cx + w * 0.6, hy + 4.6), (cx, hy + 5.6), (cx - w * 0.6, hy + 4.6)], c);
        u.on(&[(cx - w - 2.0, hy + 1.6), (cx - w * 0.5, hy + 3.4), (cx, hy + 4.2), (cx + w * 0.5, hy + 3.2), (cx + w + 3.0, hy + 1.0), (cx + w, hy + 9.0), (cx - w, hy + 9.0)], sh(c), 0.8); u.on(&[(cx + 2.0, hy - 6.0), (cx + tw + 7.0, hy - 5.0), (cx + tw + 9.0, hy + 1.0), (cx + 3.0, hy + 3.0)], sh(c), 0.6); u.contour(lw, ln(c)); t.over(&u);
        let mut u = new(); if flat { let mut p = vec![(cx - tw + 1.0, hy)]; p.push((cx - tw - 0.6, hy - hh)); p.extend(bez((cx - tw - 0.6, hy - hh), (cx, hy - hh - 3.4), (cx + tw + 0.8, hy - hh))); p.push((cx + tw - 0.8, hy)); p.extend(bez((cx + tw - 0.8, hy), (cx, hy + 5.0), (cx - tw + 1.0, hy))); u.poly(&p, rgb(c), 1.0, false) } else { u.blob(&[(cx - tw, hy - 0.5), (cx - tw + 0.6, hy - hh * 0.62), (cx - tw * 0.62, hy - hh), (cx, hy - hh * 0.93), (cx + tw * 0.66, hy - hh), (cx + tw - 0.4, hy - hh * 0.62), (cx + tw + 0.6, hy - 0.5), (cx, hy + 3.0)], c) }
        u.on(&[(cx + tw * 0.25, hy - hh - 3.0), (cx + tw * 0.42, hy - hh * 0.5), (cx + tw * 0.30, hy + 4.0), (cx + tw + 4.0, hy + 4.0), (cx + tw + 4.0, hy - hh - 3.0)], sh(c), 0.85); u.ink_on(&[(cx - tw * 0.7, hy - hh * 0.35), (cx - tw * 0.62, hy - hh * 0.75)], 2.6, 0.5, hi(c), 0.6);
        u.poly(&brush(&curve(&[(cx - tw - 1.0, hy - 3.6), (cx, hy - 0.4), (cx + tw + 1.0, hy - 3.6)], false), |_| 2.1), rgb(band), 1.0, true); let half: Vec<P> = curve(&[(cx - tw - 1.0, hy - 3.6), (cx, hy - 0.4), (cx + tw + 1.0, hy - 3.6)], false).split_off(13); u.poly(&brush(&half, |_| 2.1), sh(band), 0.85, true); if flat { u.on(&[(cx - tw, hy - hh + 0.4), (cx, hy - hh + 1.8), (cx + tw, hy - hh + 0.4), (cx, hy - hh - 3.0)], hi(c), 0.35) } u.contour(lw, ln(c)); t.over(&u)
    };
    if has("hat_straw") { brim(&mut t, 0xe2bd68, 33.0, 15.5, 16.0, 0xb84c40, false); for i in 0..34 { let a = i as f32 * 0.42 - 7.0; t.ink_on(&[(cx + a * 4.6, hy - 1.0), (cx + a * 5.0, hy + 2.6)], 0.5, 0.5, 0xa8803c, 0.6) } for k in 0..3 { let y = hy - 7.0 - k as f32 * 2.9; t.ink_on(&[(cx - 14.0, y), (cx, y + 1.6), (cx + 14.0, y)], 0.5, 0.5, 0xa8803c, 0.55) } }
    if has("hat_top") { brim(&mut t, 0x40384e, 24.0, 14.0, 20.0, 0xb04450, true) }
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
    if has("hat_chef") { let mut u = new(); for (x, y, r) in [(-12.0, -13.0, 9.6), (0.0, -16.0, 11.6), (12.6, -12.0, 9.6), (0.0, -8.0, 12.0)] { u.ell(cx + x, (hy + y).max(10.0), r, r * 0.86, 0xfaf8f4) } u.on(&[at(8.0, -26.0), at(12.0, -10.0), at(6.0, 4.0), at(34.0, 4.0), at(34.0, -26.0)], 0xc9c4d8, 0.85); u.ink_on(&[at(-6.0, 0.0), at(-8.0, -8.0), at(-4.0, -14.0)], 1.0, 0.4, 0xc9c4d8, 0.9); u.ink_on(&[at(3.0, 0.0), at(3.0, -9.0), at(7.0, -14.0)], 1.0, 0.4, 0xb4aec8, 0.9); u.contour(lw, 0x6a6480); t.over(&u); let mut u = new(); u.blob(&[(cx - 17.0, hy - 6.0), (cx, hy - 3.8), (cx + 16.6, hy - 6.0), (cx + 16.4, hy + 1.6), (cx, hy + 4.2), (cx - 17.0, hy + 1.6)], 0xfaf8f4); u.on(&[(cx + 6.0, hy - 8.0), (cx + 8.0, hy + 6.0), (cx + 24.0, hy + 6.0), (cx + 24.0, hy - 8.0)], 0xc9c4d8, 0.8); u.contour(lw, 0x6a6480); t.over(&u) }
    if has("hat_captain") { let mut u = new(); u.blob(&[(cx - 17.0, hy - 3.0), (cx - 24.0, hy - 11.0), (cx - 12.0, hy - 17.0), (cx + 6.0, hy - 17.4), (cx + 23.0, hy - 11.0), (cx + 17.0, hy - 3.0)], 0xf6f4ee); u.on(&[(cx + 6.0, hy - 20.0), (cx + 12.0, hy - 9.0), (cx + 8.0, hy), (cx + 30.0, hy), (cx + 30.0, hy - 20.0)], 0xbcb8cc, 0.85); u.contour(lw, 0x54506a); t.over(&u); let mut u = new(); u.blob(&[(cx - 18.0, hy - 5.0), (cx, hy - 3.0), (cx + 17.6, hy - 5.0), (cx + 17.4, hy + 1.0), (cx, hy + 3.6), (cx - 17.8, hy + 1.0)], 0x2f4664); u.line_on(&[(cx - 18.0, hy - 3.8), (cx, hy - 1.6), (cx + 18.0, hy - 3.8)], 0.8, gold, 1.0); u.contour(lw, 0x1c2438); t.over(&u); let mut u = new(); u.blob(&[(cx - 15.0, hy + 1.6), (cx, hy + 3.6), (cx + 15.0, hy + 1.6), (cx + 10.0, hy + 6.6), (cx, hy + 7.8), (cx - 10.0, hy + 6.6)], 0x262c40); u.ink_on(&[(cx - 10.0, hy + 4.0), (cx, hy + 5.6), (cx + 5.0, hy + 5.2)], 1.0, 0.4, 0x7a86a4, 0.9); u.contour(lw, 0x181a28); t.over(&u); t.ell(cx + 1.0, hy - 7.6, 4.4, 4.4, ln(gold)); t.ell(cx + 1.0, hy - 7.6, 3.8, 3.8, gold); t.line(&[(cx + 1.0, hy - 10.4), (cx + 1.0, hy - 5.0)], 0.8, 0x6a4a1c); t.line(&[(cx - 1.4, hy - 6.8), (cx + 1.0, hy - 5.0), (cx + 3.4, hy - 6.8)], 0.8, 0x6a4a1c) }
    if has("hat_wizard") { let c = 0x443a78; let mut u = new(); u.blob(&[(cx - 36.0, hy + 1.0), (cx - 20.0, hy - 4.6), (cx, hy - 6.0), (cx + 20.0, hy - 4.6), (cx + 37.0, hy + 1.0), (cx + 20.0, hy + 5.0), (cx, hy + 6.0), (cx - 20.0, hy + 5.0)], c); u.on(&[(cx - 38.0, hy + 2.0), (cx, hy + 4.4), (cx + 38.0, hy + 2.0), (cx + 30.0, hy + 10.0), (cx - 30.0, hy + 10.0)], sh(c), 0.85); u.contour(lw, ln(c)); t.over(&u); let mut u = new(); u.poly(&curve(&[(cx - 16.0, hy - 0.5), (cx - 11.0, hy - 13.0), (cx - 3.0, 6.0), (cx + 8.0, 2.4), (cx + 22.0, 5.0), (cx + 28.0, 12.0), (cx + 18.0, 10.0), (cx + 11.0, 13.0), (cx + 13.0, hy - 8.0), (cx + 17.0, hy - 0.5), (cx, hy + 3.0)], true), rgb(c), 1.0, false); u.on(&[(cx + 3.0, 0.0), (cx + 4.0, 14.0), (cx + 7.0, hy + 4.0), (cx + 34.0, hy + 4.0), (cx + 34.0, 8.0), (cx + 20.0, 7.0)], sh(c), 0.85); u.ink_on(&[(cx - 10.0, hy - 6.0), (cx - 5.0, 14.0), (cx + 1.0, 6.0)], 2.2, 0.4, hi(c), 0.5); u.poly(&brush(&curve(&[(cx - 17.0, hy - 3.6), (cx, hy - 0.2), (cx + 18.0, hy - 3.6)], false), |_| 2.0), rgb(gold), 1.0, true); u.contour(lw, ln(c)); t.over(&u); t.ell(cx + 1.0, hy - 2.0, 3.4, 3.4, 0xf6eed8); t.ell(cx + 2.4, hy - 2.8, 2.7, 2.7, gold); for (x, y) in [(-6.0, -10.0), (3.0, -14.0), (8.0, -8.0)] { t.poly(&[(cx + x, hy + y - 1.8), (cx + x + 0.5, hy + y), (cx + x, hy + y + 1.8), (cx + x - 0.5, hy + y)], 0xffe8a0, 1.0, false); t.poly(&[(cx + x - 1.8, hy + y), (cx + x, hy + y - 0.5), (cx + x + 1.8, hy + y), (cx + x, hy + y + 0.5)], 0xffe8a0, 1.0, false) } t.ell(cx + 28.0, 12.6, 2.2, 2.2, gold) }
    if has("hat_detective") { let c = 0xa87c50; let mut u = new(); for k in [-1.0f32, 1.0] { u.blob(&[(cx + k * 14.0, hy - 5.0), (cx + k * 20.0, hy - 3.0), (cx + k * 20.6, hy + 9.0), (cx + k * 17.0, hy + 11.0), (cx + k * 15.0, hy + 6.0)], if k < 0.0 { rgb(c) } else { sh(c) }) } u.blob(&[(cx - 19.0, hy + 0.5), (cx - 18.0, hy - 10.0), (cx - 8.0, hy - 17.0), (cx + 6.0, hy - 17.4), (cx + 17.6, hy - 10.0), (cx + 19.0, hy + 0.5), (cx, hy + 3.4)], c); u.on(&[(cx + 5.0, hy - 20.0), (cx + 10.0, hy - 8.0), (cx + 8.0, hy + 5.0), (cx + 28.0, hy + 5.0), (cx + 28.0, hy - 20.0)], sh(c), 0.85); for k in -4..5 { let x = k as f32 * 4.8; u.line_on(&[(cx + x * 0.4, hy - 18.0), (cx + x * 0.9, hy - 8.0), (cx + x, hy + 12.0)], 0.9, 0x6a4a30, 0.6) } for k in 0..5 { let y = hy - 14.0 + k as f32 * 4.6; u.line_on(&[(cx - 24.0, y + 3.0), (cx, y), (cx + 24.0, y + 3.0)], 0.9, 0x6a4a30, 0.6) } u.contour(lw, ln(c)); t.over(&u); let mut u = new(); u.blob(&[(cx - 14.0, hy + 0.6), (cx + 2.0, hy - 1.4), (cx + 19.0, hy + 0.6), (cx + 14.0, hy + 6.0), (cx + 2.0, hy + 7.6), (cx - 10.0, hy + 6.0)], hi(c)); u.on(&[(cx - 14.0, hy + 4.0), (cx + 2.0, hy + 5.6), (cx + 20.0, hy + 3.0), (cx + 14.0, hy + 10.0), (cx - 12.0, hy + 10.0)], sh(c), 0.8); u.contour(lw, ln(c)); t.over(&u); t.ell(cx, hy - 17.4, 2.0, 1.5, 0x7e5838) }
    if has("turban") { let c = 0xa83c6c; let mut u = new(); u.blob(&[(cx - 18.0, hy + 3.0), (cx - 22.0, hy - 9.0), (cx - 11.0, hy - 20.0), (cx + 7.0, hy - 21.0), (cx + 21.0, hy - 10.0), (cx + 17.6, hy + 3.0), (cx + 1.0, hy - 2.0)], c); u.on(&[(cx + 8.0, hy - 24.0), (cx + 13.0, hy - 10.0), (cx + 9.0, hy + 5.0), (cx + 30.0, hy + 5.0), (cx + 30.0, hy - 24.0)], sh(c), 0.8); for k in 0..5 { let e = k as f32 * 4.2; u.ink_on(&[(cx - 20.0 + e * 0.5, hy - e), (cx - 4.0 + e, hy - 6.0 - e * 0.7), (cx + 6.0 + e * 1.6, hy - 18.0 + e * 1.8)], 1.1, 0.5, ln(c), 0.65); u.ink_on(&[(cx - 19.0 + e * 0.5, hy - 1.8 - e), (cx - 5.0 + e, hy - 7.6 - e * 0.7)], 1.2, 0.5, hi(c), 0.6) } u.contour(lw, ln(c)); t.over(&u); let mut u = new(); u.poly(&brush(&curve(&[(cx + 1.0, hy - 9.0), (cx + 3.0, hy - 20.0), (cx + 9.0, hy - 27.0)], false), |t| 2.8 * (1.0 - t * t)), 0x3fa890, 1.0, false); u.contour(0.45, 0x1c4a44); t.over(&u); t.ell(cx + 1.0, hy - 6.0, 3.8, 4.8, ln(gold)); t.ell(cx + 1.0, hy - 6.0, 3.2, 4.2, gold); t.ell(cx + 1.0, hy - 6.0, 2.1, 3.0, 0x3fb4a4); t.ell(cx + 0.3, hy - 7.2, 0.7, 1.0, 0xe4fff8) }
    if has("kerchief") { let c = 0xdca04a; let mut u = new(); for p in [[(-17.0, 5.0), (-24.0, 1.0), (-28.0, 3.0)], [(-17.0, 6.0), (-23.0, 10.0), (-26.0, 15.0)]] { u.poly(&brush(&curve(&p.map(|q| (cx + q.0, hy + q.1)), false), |t| 1.4 + t * 2.0), sh(c), 1.0, false) } u.blob(&[(cx - 18.6, hy + 7.0), (cx - 18.6, hy - 5.0), (cx - 8.0, hy - 13.0), (cx + 7.0, hy - 13.4), (cx + 17.6, hy - 5.0), (cx + 17.8, hy + 5.6), (cx + 9.0, hy + 0.4), (cx, hy - 1.4), (cx - 10.0, hy + 1.0)], c); u.on(&[(cx + 6.0, hy - 16.0), (cx + 10.0, hy - 5.0), (cx + 8.0, hy + 8.0), (cx + 28.0, hy + 8.0), (cx + 28.0, hy - 16.0)], sh(c), 0.8); for i in 0..24 { let (x, y) = (cx - 17.0 + (i % 6) as f32 * 6.4 + (i / 6 % 2) as f32 * 3.2, hy - 11.0 + (i / 6) as f32 * 4.6); u.ell_on(x, y, 0.95, 0.85, 0xfff4dc, 0.95) } u.ell(cx - 17.6, hy + 5.4, 2.2, 2.2, c); u.contour(lw, ln(c)); t.over(&u) }
    match mood {
        "love" => for (x, y, z, a) in [(fw + 13.0, ey - 15.0, 3.3f32, 1.0f32), (fw + 19.0, ey - 24.0, 2.2, 1.0), (-fw - 14.0, ey - 21.0, 2.6, 1.0)] { let (x, y) = (cx + x, y); let mut u = new(); u.poly(&{ let mut p = bez((x, y + z), (x - z * 2.1, y - z * 0.5), (x - z * 0.55, y - z * 0.95)); p.extend(bez((x - z * 0.55, y - z * 0.95), (x - z * 0.1, y - z), (x, y - z * 0.35))); p.extend(bez((x, y - z * 0.35), (x + z * 0.1, y - z), (x + z * 0.55, y - z * 0.95))); p.extend(bez((x + z * 0.55, y - z * 0.95), (x + z * 2.1, y - z * 0.5), (x, y + z))); p }, rgb(0xe4607c), a, false); u.ell_on(x - z * 0.45, y - z * 0.4, z * 0.2, z * 0.26, 0xffd8dc, 1.0); u.contour(0.55, 0x6a2438); t.over(&u) },
        "sad" if child => { let (x, y) = (fx - 11.0, ey + eh + 4.0); let mut u = new(); u.blob(&[(x, y - 3.4), (x + 1.5, y), (x, y + 1.8), (x - 1.5, y)], 0xa8dcf0); u.ell_on(x - 0.4, y - 0.2, 0.4, 0.7, 0xffffff, 1.0); u.contour(0.4, 0x4a7088); t.over(&u) }
        "angry" => { let mut t2 = new(); let k = if matches!(hs, "ponytail" | "bun") { -1.0f32 } else { 1.0 }; let (x, y) = (cx + k * (fw + if big { 9.0 } else { 7.5 }), crown + 2.0); for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { t2.ink(&[(x + a * 4.0, y + b * 1.0), (x + a * 1.2, y + b * 1.2), (x + a * 1.0, y + b * 4.0)], 1.7, 0.5, 0xc8303c, 1.0) } t2.contour(0.8, 0xfff0dc); t.over(&t2) }
        "surprised" => { let mut t2 = new(); let k = if matches!(hs, "ponytail" | "bun") { -1.0f32 } else { 1.0 }; for (dx, dy) in [(7.0f32, -9.0f32), (10.5, -4.0), (11.5, 2.0)] { let (x, y) = (cx + k * (fw + 1.0), crown + 8.0); let dx = dx * k; t2.ink(&[(x + dx * 0.6, y + dy * 0.6), (x + dx * 0.95, y + dy * 0.95), (x + dx * 1.3, y + dy * 1.3)], 1.5, 0.6, 0x4a3038, 1.0) } t2.contour(0.8, 0xfff0dc); t.over(&t2) }
        _ => {}
    }
    out.over(&t);
    out.image()
}
