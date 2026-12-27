//! Dialogue portraits: a three-quarter bust with an actual neck, face shape and costume.
use crate::canvas::*;
use crate::chars::{heart, PH, PW};
use sim::data::Look;

type P = (f32, f32);

const PLUM: u32 = 0x3b2335;
const SLATE: u32 = 0x232a45;

/// Cel colours for one material: line, shadow (cooler, towards violet), base, highlight (warmer, towards cream), glint.
/// Hides the five-step ramp the rest of the artwork uses; portraits are flat shapes with hard edges.
fn ramp(c: u32) -> [u32; 5] {
    let c = rgb(c);
    let dim = |k: f32| mix(rgb(0), c, k);
    [mix(dim(0.42), rgb(PLUM), 0.45), mix(dim(0.80), rgb(0x5a3a86), 0.20), c, mix(c, rgb(0xfff0c8), 0.30), mix(c, rgb(0xfffbe8), 0.58)]
}
/// Skin goes to rose in shadow rather than violet.
fn skin_ramp(c: u32) -> [u32; 5] {
    let c = rgb(c);
    let lum = ((c >> 16 & 255) + (c >> 8 & 255)) as f32 / 510.0;
    [mix(mix(rgb(0), c, 0.5), rgb(0x7a2c40), 0.35), mix(mix(rgb(0), c, 0.70 + 0.22 * lum), rgb(0xb04858), 0.16 + 0.16 * lum), c, mix(c, rgb(0xfff0d8), 0.34), mix(c, rgb(0xfff8ec), 0.6)]
}
/// Hue-shifted line art round a finished layer; never black, faintly tinted by what it encloses.
fn edge(im: &mut Img, line: u32) {
    let s = im.clone();
    for y in 0..s.h { for x in 0..s.w { if !s.on(x, y) {
        let n = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|d| s.get(x + d.0, y + d.1)).find(|c| c >> 24 != 0);
        if let Some(c) = n { im.set(x, y, mix(rgb(line), c, 0.14)) }
    } } }
}
/// Hair as a handful of broad ribbons fanning out from the parting: each has one shadowed side, and a
/// broken "angel halo" crosses them where the head turns towards the light.
fn hair_tex(h: &mut Img, col: u32, crown: P, size: f32, dark: bool) {
    let r = ramp(col);
    let s = h.clone();
    let base = rgb(col);
    for y in 0..h.h { for x in 0..h.w {
        if s.get(x, y) != base { continue }
        let (dx, dy) = (x as f32 - crown.0, y as f32 - crown.1);
        let d = (dx * dx + dy * dy).sqrt() / size;
        // strands sweep as they fall
        let a = dx.atan2(dy + size * 0.75) + (d - 0.5) * 0.16 * dx.signum();
        let u = a * 3.1 + 20.0 + hf(size as i32, 3, col) * 0.4;
        let (rib, f) = (u.floor() as i32, u.fract());
        let v = hf(rib, 1, col);
        let far = dx / size;
        let shadow = f > 0.80 - v * 0.14 - (far - 0.15).max(0.0) * 0.75 - (d - 1.15).max(0.0) * 0.35;
        let halo = (d - 0.66 - (f - 0.5).abs() * 0.10 - (v - 0.5) * 0.10).abs() < 0.085 && f > 0.12 && f < 0.72 && far < 0.62 && dy < size * 0.7;
        let c = if dark { if f < 0.30 + v * 0.15 && far < 0.7 { mix(r[1], r[2], 0.35) } else if shadow { mix(r[0], r[1], 0.45) } else { r[1] } }
            else if f > 0.96 { mix(r[0], r[1], 0.5) }
            else if halo { if f < 0.42 { r[4] } else { r[3] } }
            else if shadow { r[1] }
            else { r[2] };
        h.set(x, y, c);
    } }
}
fn shade(im: &mut Img, col: u32, f: impl Fn(f32, f32) -> f32) {
    let r = ramp(col);
    for y in 0..im.h { for x in 0..im.w { if im.get(x, y) == rgb(col) { let l = f(x as f32, y as f32); im.set(x, y, r[if l > 0.72 { 3 } else if l < -0.62 { 1 } else { 2 }]) } } }
}

/// Moods: "", happy, sad, angry, surprised, love.
pub fn portrait(l: &Look, mood: &str) -> Img {
    let mut im = Img::new(PW, PH);
    let has = |s: &str| l.has(s);
    let hs = l.hair.as_str();
    let child = l.build == "child";
    let elder = l.build == "elder";
    let line = { let (r, b) = (l.topcol >> 16 & 255, l.topcol & 255); if b > r + 12 { SLATE } else { PLUM } };
    let (skin, hc, top, und) = (skin_ramp(l.skin), ramp(l.haircol), ramp(l.topcol), ramp(l.under));
    let fem = matches!(hs, "ponytail" | "long" | "bob" | "bun" | "braid" | "pigtails" | "afro" | "updo" | "messybun" | "crownbraid" | "wild" | "locs" | "flow") || l.top == "dress";
    let accent = ramp(0xd84c48);
    let gold = ramp(0xf0c048);
    let cx = 46.0f32;
    // face shape: cheek, jaw, chin half widths and face length
    let (ck, jw, cn, len) = if child { (19.0, 16.2, 4.4, 37.5) } else if has("round") { (18.8, 17.2, 5.4, 42.0) } else if has("square") { (17.8, 16.8, 7.0, 44.5) } else if has("sharp") { (16.6, 13.0, 2.6, 45.0) } else if has("long") { (16.2, 14.2, 4.4, 47.0) } else { (17.4, 15.0, 4.0, 43.5) };
    let (jw, cn) = if fem && !has("square") { (jw - 0.8, cn - 1.0) } else { (jw, cn) };
    let crown = if child { 28.0 } else if elder { 23.0 } else if matches!(l.build.as_str(), "tall" | "lanky" | "broad") { 18.0 } else { 21.0 };
    let chin = crown + len;
    let ey = crown + len * if child { 0.60 } else { 0.555 };
    let hatted = l.acc.iter().any(|a| a.starts_with("hat_")) || has("turban") || has("kerchief");

    // ---------------------------------------------------------- behind
    if has("wings") { for s in [-1.0f32, 1.0] { im.blob(&[(cx + s * 10.0, 76.0), (cx + s * 26.0, 34.0), (cx + s * 45.0, 24.0), (cx + s * 47.0, 48.0), (cx + s * 34.0, 72.0)], rgb(0xf4ecff)); im.blob(&[(cx + s * 10.0, 78.0), (cx + s * 36.0, 72.0), (cx + s * 43.0, 84.0), (cx + s * 30.0, 97.0)], rgb(0xd4c0f4)); for (x, y, r) in [(36.0, 42.0, 5.5), (33.0, 84.0, 4.0)] { im.ell(cx + s * x, y, r, r, rgb(0xa888d8)); im.ell(cx + s * x, y, r - 1.6, r - 1.6, rgb(0xffd870)); im.ell(cx + s * x - 1.0, y - 1.0, r * 0.3, r * 0.3, rgb(0xffffff)) } for k in 0..4 { im.line((cx + s * 14.0) as i32, 70, (cx + s * (28.0 + k as f32 * 5.0)) as i32, 34 + k * 9, rgb(0xd8c8f0)) } } }
    if has("lute") { im.thick(70.0, 96.0, 86.0, 44.0, 2.6, ramp(0x8a5434)[2]); im.line(69, 94, 85, 44, ramp(0xc89058)[3]); im.thick(85.0, 46.0, 91.0, 36.0, 3.2, ramp(0x5a3424)[2]); for k in 0..3 { im.rect(82 + k * 3, 42 - k * 4, 2, 2, gold[3]); im.rect(90 + k, 46 - k * 4, 2, 2, gold[2]) } }
    let mut hb = Img::new(PW, PH);
    let hair = rgb(l.haircol);
    let c0 = crown - 1.0;
    let hw = ck + 3.0;
    match hs {
        "long" | "flow" => { let w = if hs == "flow" { 11.0 } else { 4.0 }; hb.blob(&[(cx - hw, crown + 14.0), (cx, c0 - 2.0), (cx + hw, crown + 14.0), (cx + hw + w * 0.6, 60.0), (cx + hw + w, 99.0), (cx, 99.0), (cx - hw - w, 99.0), (cx - hw - w * 0.6, 60.0)], hair) }
        "wild" => hb.blob(&[(cx - hw - 2.0, crown + 12.0), (cx, c0 - 4.0), (cx + hw + 2.0, crown + 12.0), (cx + hw + 9.0, 48.0), (cx + hw + 4.0, 58.0), (cx + hw + 13.0, 72.0), (cx + hw + 6.0, 92.0), (cx, 90.0), (cx - hw - 6.0, 92.0), (cx - hw - 13.0, 74.0), (cx - hw - 4.0, 60.0), (cx - hw - 9.0, 50.0)], hair),
        "wavy" => hb.blob(&[(cx - hw - 1.0, crown + 12.0), (cx, c0 - 3.0), (cx + hw + 1.0, crown + 12.0), (cx + hw + 5.0, 48.0), (cx + hw + 2.0, 58.0), (cx + hw + 7.0, 70.0), (cx + hw - 4.0, 77.0), (cx, 70.0), (cx - hw + 4.0, 77.0), (cx - hw - 7.0, 70.0), (cx - hw - 2.0, 58.0), (cx - hw - 5.0, 48.0)], hair),
        "curly" => for i in 0..22 { let a = i as f32 / 22.0 * 6.283; hb.ell(cx + a.cos() * (hw + 3.0), crown + 22.0 + a.sin() * 24.0, 7.5, 7.5, hair) },
        "afro" => for i in 0..26 { let a = i as f32 / 26.0 * 6.283; hb.ell(cx + a.cos() * (hw + 5.0), crown + 14.0 + a.sin() * 23.0, 9.0, 9.0, hair) },
        "bob" => hb.blob(&[(cx - hw, crown + 12.0), (cx, c0 - 2.0), (cx + hw, crown + 12.0), (cx + hw + 3.0, chin - 8.0), (cx + hw - 2.0, chin + 6.0), (cx, chin + 2.0), (cx - hw + 2.0, chin + 6.0), (cx - hw - 3.0, chin - 8.0)], hair),
        "locs" => for i in 0..9 { let x = cx - hw - 3.0 + i as f32 * (hw * 2.0 + 6.0) / 8.0; let k = (i as f32 - 4.0).abs(); hb.thick(cx + (x - cx) * 0.8, crown + 3.0 + k * k * 0.9, x + (i as f32 - 4.0) * 0.9, 68.0 + k * 3.5, 2.7, hair) },
        "bald" | "balding" | "mohawk" | "crew" => {}
        _ => hb.blob(&[(cx - hw + 0.5, crown + 12.0), (cx, c0 - 1.0), (cx + hw - 0.5, crown + 12.0), (cx + hw - 1.0, chin - 12.0), (cx + 8.0, chin - 7.0), (cx - 8.0, chin - 7.0), (cx - hw + 1.5, chin - 14.0)], hair),
    }
    match hs {
        "ponytail" => { hb.blob(&[(cx + 13.0, crown + 6.0), (cx + 27.0, crown + 1.0), (cx + 36.0, crown + 16.0), (cx + 33.0, crown + 38.0), (cx + 37.0, crown + 58.0), (cx + 26.0, crown + 48.0), (cx + 24.0, crown + 24.0)], hair) }
        "braid" => for k in 0..7 { let y = chin - 6.0 + k as f32 * 6.0; hb.ell(cx + 19.0 + (k % 2) as f32 * 1.4 + k as f32 * 0.6, y, 5.0, 4.0, hair) },
        "pigtails" => for s in [-1.0f32, 1.0] { hb.blob(&[(cx + s * 17.0, crown + 12.0), (cx + s * 31.0, crown + 9.0), (cx + s * 37.0, crown + 24.0), (cx + s * 30.0, crown + 44.0), (cx + s * 23.0, crown + 30.0)], hair) },
        _ => {}
    }
    hair_tex(&mut hb, l.haircol, (cx - 3.0, crown), 22.0, true);
    if hs == "braid" { for k in 0..7 { let y = (chin - 3.5 + k as f32 * 6.0) as i32; hb.line((cx + 15.0) as i32, y, (cx + 23.0) as i32, y - 1, hc[0]) } }
    if matches!(hs, "bun" | "messybun" | "updo" | "locs") && !has("hat_wizard") {
        let mut b = Img::new(PW, PH);
        match hs { "bun" => b.ell(cx + 3.0, crown - 5.0, 10.0, 8.0, hair), "messybun" => { b.ell(cx + 5.0, crown - 5.0, 11.0, 8.0, hair); for (x, y) in [(-8.0, -9.0), (0.0, -14.0), (12.0, -12.0), (17.0, -5.0)] { b.poly(&[(cx + 5.0 - 4.0, crown - 4.0), (cx + x, crown + y), (cx + 5.0 + 4.0, crown - 5.0)], hair) } } "updo" => { for (x, y, r) in [(-7.0, -2.0, 8.0), (6.0, -4.0, 9.0), (0.0, -7.0, 8.0), (12.0, 2.0, 7.0)] { b.ell(cx + x, crown + y, r, r * 0.9, hair) } } _ => { b.ell(cx + 1.0, crown - 3.0, 13.0, 8.0, hair) } }
        hair_tex(&mut b, l.haircol, (cx + 2.0, crown - 12.0), 11.0, false);
        if hs == "locs" { for k in 0..5 { b.line((cx - 10.0) as i32 + k * 5, (crown - 9.0) as i32, (cx - 7.0) as i32 + k * 5, (crown + 3.0) as i32, hc[0]) } }
        edge(&mut b, line); hb.blit(&b, 0, 0);
        if hs == "messybun" { hb.line((cx - 7.0) as i32, (crown - 12.0) as i32, (cx + 19.0) as i32, (crown + 2.0) as i32, gold[2]); hb.line((cx - 7.0) as i32, (crown - 13.0) as i32, (cx + 19.0) as i32, (crown + 1.0) as i32, gold[4]) }
    }
    edge(&mut hb, line);
    im.blit(&hb, 0, 0);
    if hs == "ponytail" { im.ell(cx + 17.0, crown + 6.0, 3.2, 3.6, gold[2]); im.ell(cx + 16.5, crown + 5.0, 1.6, 1.8, gold[4]) }
    if hs == "pigtails" { for s in [-1.0f32, 1.0] { im.ell(cx + s * 19.0, crown + 13.0, 3.0, 3.0, accent[3]) } }
    if hs == "braid" { im.rect((cx + 19.0) as i32, 93, 9, 3, accent[2]) }

    // ---------------------------------------------------------- body
    let mut b = Img::new(PW, PH);
    let sw = match l.build.as_str() { "child" => 20.0, "petite" => 23.0, "lanky" => 25.0, "broad" => 36.0, "stout" => 34.0, "stocky" => 31.0, "elder" => 25.0, "tall" => 27.0, _ => 26.0 } - if fem { 1.0 } else { 0.0 };
    let bx = cx + 0.5;
    let sy = (chin + if child { 6.0 } else if l.build == "broad" || l.build == "stout" { 7.5 } else { 9.0 }).min(80.0); // shoulder line
    let nw = match l.build.as_str() { "broad" => 11.0, "stout" | "stocky" => 9.5, "child" => 5.5, _ => if fem { 6.0 } else { 7.6 } };
    // neck: a column that widens into the trapezius, lit from the left, throat shadow under the jaw
    let nk = [(bx - nw - 0.5, chin - 12.0), (bx + nw + 0.5, chin - 12.0), (bx + nw - 1.0, chin + 2.0), (bx + nw - 1.0, sy - 6.0), (bx + nw + 1.5, sy - 3.0), (bx + nw + 5.0, sy - 0.5), (bx + nw + 12.0, sy + 3.0), (bx + 6.0, sy + 13.0), (bx - 6.0, sy + 13.0), (bx - nw - 11.0, sy + 3.0), (bx - nw - 4.0, sy - 0.5), (bx - nw - 0.5, sy - 3.0), (bx - nw + 1.0, sy - 6.0), (bx - nw + 1.0, chin + 2.0)];
    b.poly(&nk, skin[2]);
    let throat = mix(skin[1], skin[0], 0.12);
    for y in 0..PH { for x in 0..PW { if b.get(x, y) == skin[2] {
        let u = (x as f32 - bx) / nw;
        // the jaw throws a curved shadow, deepest at the far side
        let edge = chin + 2.5 + (1.0 - ((u - 0.25) * 0.8).powi(2)) * 4.0;
        let yy = y as f32;
        let c = if yy < edge - 2.0 { throat } else if yy < edge { skin[1] } else if u > 0.42 && yy < sy + 1.0 { skin[1] } else if u < -0.55 && yy > edge + 2.0 && yy < sy { skin[3] } else { skin[2] };
        b.set(x, y, c);
    } } }
    let (nx, sy_i) = (bx as i32, sy as i32);
    // sterno-mastoid lines and collar bones
    b.line(nx - nw as i32 + 3, sy_i - 6, nx - 2, sy_i + 3, skin[1]); b.line(nx + nw as i32 - 3, sy_i - 5, nx + 2, sy_i + 3, throat);
    b.line(nx - 3, sy_i + 4, nx - 13, sy_i + 3, skin[1]); b.line(nx + 3, sy_i + 4, nx + 13, sy_i + 3, skin[1]); b.line(nx - 4, sy_i + 3, nx - 12, sy_i + 2, skin[3]);
    // garment
    let neckline = match l.top.as_str() { "dress" => (12.0, 5.0), "robe" => (8.0, 13.0), "coat" => (8.0, 14.0), "vest" => (7.5, 9.0), "overalls" => (9.0, 3.5), "apron" => (8.0, 5.0), "sweater" => (0.0, 0.0), _ => (7.5, 8.0) };
    let mc = match l.top.as_str() { "overalls" | "apron" | "vest" => l.under, _ => l.topcol };
    let garment: Vec<P> = vec![(bx - neckline.0, sy - 1.0), (bx - nw - 6.0, sy - 1.0), (bx - sw + 6.0, sy + 4.0), (bx - sw, sy + 11.0), (bx - sw - 2.0, 98.0), (bx + sw + 1.0, 98.0), (bx + sw - 1.0, sy + 12.0), (bx + sw - 8.0, sy + 4.5), (bx + nw + 6.0, sy - 1.0), (bx + neckline.0, sy - 1.0), (bx + 1.0, sy + neckline.1)];
    b.poly(&garment, rgb(mc));
    let fold = |x: f32, y: f32| { let u = (x - bx) / sw; -u * 1.15 + (noise((x + y * 0.4) / 7.0, y / 26.0, 6) - 0.5) * 2.2 - ((y - sy) / 60.0) + if u.abs() > 0.72 { -0.5 } else { 0.0 } };
    shade(&mut b, mc, fold);
    // arm seams
    for s in [-1.0f32, 1.0] { b.line((bx + s * (sw - 9.0)) as i32, sy_i + 13, (bx + s * (sw - 7.0)) as i32, 97, ramp(mc)[0]) }
    let poly = |b: &mut Img, p: &[P], c: u32| { b.poly(p, rgb(c)); shade(b, c, fold) };
    let bi = bx as i32;
    match l.top.as_str() {
        "coat" => {
            poly(&mut b, &[(bx - 8.0, sy), (bx + 8.0, sy), (bx + 7.0, 98.0), (bx - 7.0, 98.0)], l.under);
            b.poly(&[(bx - 4.0, sy - 1.0), (bx + 4.0, sy - 1.0), (bx, sy + 6.0)], skin[1]);
            b.poly(&[(bx - 9.0, sy - 3.0), (bx - 4.0, sy - 1.0), (bx, sy + 6.0), (bx - 5.0, sy + 9.0)], und[3]); b.poly(&[(bx + 9.0, sy - 3.0), (bx + 4.0, sy - 1.0), (bx, sy + 6.0), (bx + 5.0, sy + 9.0)], und[1]);
            for k in 0..3 { b.rect(bi, sy_i + 11 + k * 7, 2, 2, und[0]) }
            b.poly(&[(bx - 9.0, sy - 3.0), (bx - 18.0, sy + 2.0), (bx - 19.0, sy + 11.0), (bx - 14.0, sy + 12.0), (bx - 7.0, 97.0), (bx - 6.0, sy + 14.0)], top[3]); b.line(bi - 19, sy_i + 11, bi - 14, sy_i + 12, top[0]); b.line(bi - 14, sy_i + 12, bi - 7, 96, top[0]);
            b.poly(&[(bx + 9.0, sy - 3.0), (bx + 17.0, sy + 2.0), (bx + 18.0, sy + 11.0), (bx + 13.0, sy + 12.0), (bx + 7.0, 97.0), (bx + 6.0, sy + 14.0)], top[2]); b.line(bi + 18, sy_i + 11, bi + 13, sy_i + 12, top[0]); b.line(bi + 13, sy_i + 12, bi + 7, 96, top[0]);
        }
        "vest" => {
            for s in [-1.0f32, 1.0] { poly(&mut b, &[(bx + s * 7.5, sy - 1.0), (bx + s * (nw + 9.0), sy), (bx + s * (sw - 7.0), sy + 12.0), (bx + s * (sw - 6.0), 98.0), (bx + s * 5.0, 98.0), (bx + s * 6.0, sy + 12.0)], l.topcol); b.line((bx + s * 7.5) as i32, sy_i, (bx + s * 5.0) as i32, 96, top[0]); for k in 0..4 { b.rect((bx + s * 9.0) as i32, sy_i + 10 + k * 6, 2, 2, gold[2]) } }
            b.line(bi, sy_i + 9, bi, 96, und[0]); for k in 0..3 { b.set(bi + 2, sy_i + 12 + k * 5, und[0]) }
        }
        "overalls" => {
            poly(&mut b, &[(bx - 13.0, sy + 13.0), (bx + 13.0, sy + 13.0), (bx + 15.0, 98.0), (bx - 15.0, 98.0)], l.topcol);
            for s in [-1.0f32, 1.0] { poly(&mut b, &[(bx + s * 10.0, sy + 14.0), (bx + s * 14.0, sy - 1.0), (bx + s * 19.0, sy + 1.0), (bx + s * 14.5, sy + 14.0)], l.topcol); b.rect((bx + s * 12.0) as i32 - 2, sy_i + 12, 5, 5, gold[2]); b.rect((bx + s * 12.0) as i32 - 1, sy_i + 13, 3, 3, gold[0]) }
            b.rect(bi - 13, sy_i + 13, 26, 1, top[4]); b.rect(bi - 6, sy_i + 18, 12, 8, top[1]); b.rect(bi - 6, sy_i + 18, 12, 1, top[4]);
        }
        "apron" => {
            poly(&mut b, &[(bx - 14.0, sy + 11.0), (bx + 14.0, sy + 11.0), (bx + 17.0, 98.0), (bx - 17.0, 98.0)], l.topcol);
            for s in [-1.0f32, 1.0] { poly(&mut b, &[(bx + s * 11.0, sy + 12.0), (bx + s * 11.0, sy - 1.0), (bx + s * 15.0, sy), (bx + s * 14.0, sy + 12.0)], l.topcol) }
            b.rect(bi - 14, sy_i + 11, 28, 2, top[4]); b.rect(bi - 7, sy_i + 20, 15, 1, top[0]); for x in 0..7 { b.rect(bi - 13 + x * 4, sy_i + 14, 2, 1, top[1]) }
            b.poly(&[(bx - 8.0, sy - 3.0), (bx - 2.0, sy + 5.0), (bx - 9.0, sy + 6.0)], und[4]); b.poly(&[(bx + 8.0, sy - 3.0), (bx + 3.0, sy + 5.0), (bx + 9.0, sy + 6.0)], und[2]);
        }
        "robe" => {
            for (s, k) in [(-1.0f32, 3), (1.0, 2)] { b.poly(&[(bx + s * 9.0, sy - 3.0), (bx + s * 15.0, sy), (bx + s * 3.0, sy + 17.0), (bx, sy + 13.0)], und[k]) }
            b.rect(bi - 1, sy_i + 15, 3, 30, und[2]); b.rect(bi + 1, sy_i + 15, 1, 30, und[1]); for k in 0..4 { b.set(bi, sy_i + 19 + k * 4, und[0]) }
        }
        "dress" => {
            for i in 0..9 { let t = i as f32 / 8.0 * 2.0 - 1.0; let y = sy + 5.0 - t * t * 6.0; b.ell(bx + t * 13.0, y, 2.6, 2.6, if i % 2 == 0 { und[3] } else { und[2] }) }
            b.line(bi, sy_i + 8, bi, 96, top[1]); for k in 0..3 { b.ell(bx + 0.5, sy + 12.0 + k as f32 * 6.0, 1.4, 1.4, und[3]) }
        }
        "sweater" => {
            b.poly(&[(bx - nw - 2.0, sy - 7.0), (bx + nw + 2.0, sy - 7.0), (bx + nw + 6.0, sy + 2.0), (bx, sy + 5.0), (bx - nw - 6.0, sy + 2.0)], top[2]);
            for x in 0..PW { if x % 3 == 0 { for y in sy_i - 7..sy_i + 5 { let q = b.get(x, y); if q == top[2] { b.set(x, y, top[1]) } } } }
            for x in 0..PW { for k in 0..2 { let y = sy_i + 13 + k * 9; let z = (x % 6 - 3).abs(); for d in 0..2 { if b.on(x, y + z + d) { b.set(x, y + z + d, if k == 0 { top[4] } else { rgb(if child { 0xc84838 } else { 0xf4ecf4 }) }) } } } }
        }
        _ => { b.poly(&[(bx - 9.0, sy - 3.0), (bx, sy + 8.0), (bx - 10.0, sy + 9.0), (bx - 13.0, sy)], und[3]); b.poly(&[(bx + 9.0, sy - 3.0), (bx, sy + 8.0), (bx + 10.0, sy + 9.0), (bx + 13.0, sy)], und[1]); b.line(bi, sy_i + 9, bi, 96, top[0]); for k in 0..3 { b.rect(bi - 3, sy_i + 13 + k * 6, 2, 2, und[2]) } }
    }
    if has("plaid") { for y in 0..PH { for x in 0..PW { let q = b.get(x, y); if top[1..4].contains(&q) { let (v, h) = (x % 9 < 2, y % 9 < 2); if v && h { b.set(x, y, rgb(0x5a1e24)) } else if v || h { b.set(x, y, tone(q, -1.0)) } else if x % 9 == 5 || y % 9 == 5 { b.set(x, y, tone(q, 1.4)) } } } } }
    if has("pattern") { for y in 0..PH { for x in 0..PW { let q = b.get(x, y); if top[1..4].contains(&q) && (x + y) % 10 < 2 && (x - y + 100) % 10 < 2 { b.set(x, y, gold[3]) } } } }
    if has("suspenders") { for s in [-1.0f32, 1.0] { poly(&mut b, &[(bx + s * 11.0, sy - 1.0), (bx + s * 15.0, sy), (bx + s * 14.0, 98.0), (bx + s * 10.0, 98.0)], 0x6a4430) } }
    let shoulder_cape = |b: &mut Img, col: u32| { let r = ramp(col); b.poly(&[(bx - 9.0, sy - 5.0), (bx - sw - 1.0, sy + 6.0), (bx - sw - 5.0, 98.0), (bx - 16.0, 98.0), (bx - 9.0, sy + 8.0)], rgb(col)); b.poly(&[(bx + 9.0, sy - 5.0), (bx + sw + 1.0, sy + 6.0), (bx + sw + 5.0, 98.0), (bx + 16.0, 98.0), (bx + 9.0, sy + 8.0)], rgb(col)); shade(b, col, fold); b.line(bi - 9, sy_i + 6, bi - 16, 96, r[4]); b.line(bi + 9, sy_i + 6, bi + 16, 96, r[3]) };
    if has("cape") { shoulder_cape(&mut b, if child { 0xd84c48 } else if hs == "wild" { 0x5a5468 } else { 0x38405a }) }
    if has("capelet") { let c = if l.top == "robe" { 0x32285c } else { 0x5a3080 }; poly(&mut b, &[(bx - 9.0, sy - 4.0), (bx - sw - 2.0, sy + 6.0), (bx - sw - 3.0, sy + 19.0), (bx - 8.0, sy + 15.0), (bx, sy + 6.0), (bx + 8.0, sy + 15.0), (bx + sw + 2.0, sy + 19.0), (bx + sw + 1.0, sy + 6.0), (bx + 9.0, sy - 4.0)], c); for s in [-1i32, 1] { b.line(bi + s * (sw as i32 + 2), sy_i + 19, bi + s * 8, sy_i + 15, gold[2]); b.line(bi + s * 8, sy_i + 15, bi, sy_i + 6, gold[3]) } }
    if has("shawl") { poly(&mut b, &[(bx - 10.0, sy - 4.0), (bx - sw - 2.0, sy + 6.0), (bx - sw - 1.0, sy + 16.0), (bx, sy + 26.0), (bx + sw, sy + 16.0), (bx + sw + 1.0, sy + 6.0), (bx + 10.0, sy - 4.0), (bx, sy + 5.0)], 0xd8c8e8); let r = ramp(0xd8c8e8); for i in 0..14 { let t = i as f32 / 13.0; for s in [-1.0f32, 1.0] { let (x, y) = (bx + s * sw * t, sy + 24.0 - 9.0 * t); b.line(x as i32, y as i32, x as i32, y as i32 + 3, r[3]); b.ell(x, y - 6.0, 1.3, 1.3, rgb(0x9a78c0)) } } }
    if has("rope") { for k in 0..34 { let t = k as f32 / 33.0; let (x, y) = (bx + 19.0 - t * 40.0, sy + 1.0 + t * 24.0); for d in 0..3 { b.ell(x, y + d as f32 * 4.0, 1.9, 1.9, rgb(if k % 3 == 0 { 0xa07c4c } else { 0xe4cc98 })) } } }
    if has("satchel") { b.thick(bx - 15.0, sy, bx + 20.0, 97.0, 1.8, rgb(0x7a4a2c)); b.line(bi - 16, sy_i - 1, bi + 19, 95, rgb(0xb07c4c)); b.rect(bi + 1, sy_i + 9, 5, 5, gold[2]); b.rect(bi + 2, sy_i + 10, 3, 3, rgb(0x7a4a2c)) }
    if has("neckerchief") { let c = match l.topcol { 0x2f6f8f => 0xe8a838, 0x4a6aa0 => 0xc84838, _ => 0x4a90a8 }; let r = ramp(c); b.blob(&[(bx - nw - 4.0, sy - 5.0), (bx, sy - 1.0), (bx + nw + 4.0, sy - 5.0), (bx + nw + 4.0, sy + 1.0), (bx, sy + 6.0), (bx - nw - 4.0, sy + 1.0)], r[2]); b.line(bi - nw as i32 - 2, sy_i - 4, bi, sy_i, r[4]); b.line(bi - nw as i32 - 1, sy_i, bi - 1, sy_i + 3, r[1]); b.poly(&[(bx - 1.0, sy + 4.0), (bx - 9.0, sy + 15.0), (bx - 1.0, sy + 11.0)], r[3]); b.poly(&[(bx + 1.0, sy + 4.0), (bx + 8.0, sy + 14.0), (bx + 1.0, sy + 11.0)], r[1]); b.ell(bx, sy + 4.0, 3.0, 2.5, r[2]) }
    if has("scarf") { let r = &accent; b.blob(&[(bx - nw - 8.0, sy - 5.0), (bx - nw, sy - 9.0), (bx, sy - 4.0), (bx + nw, sy - 9.0), (bx + nw + 8.0, sy - 5.0), (bx + nw + 7.0, sy + 4.0), (bx, sy + 8.0), (bx - nw - 7.0, sy + 4.0)], r[2]); b.poly(&[(bx - 11.0, sy + 2.0), (bx - 2.0, sy + 5.0), (bx - 4.0, 97.0), (bx - 14.0, 97.0)], r[2]); for k in 0..3 { b.line(bi - nw as i32 - 5, sy_i - 3 + k * 3, bi + nw as i32 + 4, sy_i + k * 3, r[if k == 1 { 3 } else { 1 }]) } b.line(bi - 3, sy_i + 6, bi - 5, 96, r[0]); for y in [88, 92] { b.line(bi - 13, y, bi - 5, y, r[4]) } }
    if has("beads") { for i in 0..11 { let t = i as f32 / 10.0 * 2.0 - 1.0; b.ball(bx + t * 13.0, sy + 13.0 - t * t * 13.0, 2.1, 2.1, [0xe05048, 0x50b8b0, 0xf0c048][i % 3]) } }
    if has("pearls") { for i in 0..9 { let t = i as f32 / 8.0 * 2.0 - 1.0; b.ball(bx + t * (nw + 1.0), sy + 3.0 - t * t * 5.0, 1.6, 1.6, 0xf4ecf0) } }
    if has("moon") { b.line(bi - 8, sy_i - 2, bi, sy_i + 13, gold[2]); b.line(bi + 8, sy_i - 2, bi, sy_i + 13, gold[1]); b.ell(bx, sy + 16.0, 4.2, 4.2, gold[3]); b.ell(bx + 1.8, sy + 15.0, 3.0, 3.0, ramp(l.topcol)[1]) }
    if has("lanternpin") { b.rect(bi - 18, sy_i + 9, 7, 9, gold[2]); b.rect(bi - 17, sy_i + 10, 5, 7, rgb(0xfff4c0)); b.rect(bi - 15, sy_i + 7, 1, 2, gold[3]) }
    if has("stethoscope") { let g = rgb(0x3a4458); b.line(bi - 9, sy_i - 3, bi - 11, sy_i + 12, g); b.line(bi - 10, sy_i - 3, bi - 12, sy_i + 12, g); b.line(bi + 9, sy_i - 3, bi + 8, sy_i + 9, g); b.line(bi + 10, sy_i - 3, bi + 9, sy_i + 9, g); b.ell(bx - 11.0, sy + 15.0, 3.6, 3.6, rgb(0x8a98ac)); b.ell(bx - 11.5, sy + 14.5, 2.2, 2.2, rgb(0xf0f8ff)) }
    if has("badge") { b.rect(bi + 14, sy_i + 14, 7, 7, rgb(0xffffff)); b.rect(bi + 17, sy_i + 15, 1, 5, accent[2]); b.rect(bi + 15, sy_i + 17, 5, 1, accent[2]) }
    if has("medal") { b.rect(bi - 21, sy_i + 9, 5, 5, accent[2]); b.rect(bi - 19, sy_i + 9, 1, 5, rgb(0xffffff)); b.ball(bx - 18.5, sy + 17.0, 3.6, 3.6, 0xf0c048) }
    if has("brooch") { b.ball(bx, sy + 11.0, 4.0, 4.6, 0x8a58c0); for i in 0..10 { let a = i as f32 * 0.628; b.set((bx + a.cos() * 4.8) as i32, (sy + 11.0 + a.sin() * 5.4) as i32, gold[3]) } }
    if has("bowtie") { for (s, k) in [(-1.0f32, 3), (1.0, 1)] { b.poly(&[(bx, sy + 2.0), (bx + s * 9.0, sy - 3.0), (bx + s * 9.0, sy + 7.0)], ramp(0x3a7a78)[k]) } b.rect(bi - 1, sy_i, 4, 5, ramp(0x3a7a78)[2]) }
    if has("epaulettes") { for s in [-1.0f32, 1.0] { b.ell(bx + s * (sw - 4.0), sy + 6.0, 8.0, 3.6, gold[2]); b.ell(bx + s * (sw - 4.0) - 1.0, sy + 5.0, 6.0, 2.0, gold[4]); for k in 0..7 { b.rect((bx + s * (sw - 4.0)) as i32 - 7 + k * 2, sy_i + 8, 1, 6, gold[1 + (k % 2) as usize]) } } for k in 0..3 { for x in [-10, 9] { b.ell(bx + x as f32, sy + 14.0 + k as f32 * 6.0, 1.6, 1.6, gold[3]) } } }
    if has("patches") { b.rect(bi + 13, sy_i + 12, 9, 9, rgb(0xb08a58)); for k in 0..5 { b.set(bi + 13 + k * 2, sy_i + 11, rgb(0xf0e0b8)); b.set(bi + 13 + k * 2, sy_i + 21, rgb(0xf0e0b8)); b.set(bi + 12, sy_i + 12 + k * 2, rgb(0xf0e0b8)) } }
    if has("toolbelt") || has("yarn") { if has("yarn") { b.ball(bx + 20.0, 91.0, 7.0, 7.0, 0x60b0c8); for k in 0..4 { b.line(bi + 15 + k * 2, 86, bi + 19 + k * 2, 95, ramp(0x60b0c8)[4 - (k % 2) as usize * 3]) } } else { b.rect(bi + 7, sy_i + 14, 2, 9, rgb(0xffd040)); b.rect(bi + 7, sy_i + 12, 2, 2, rgb(0xf4d8b0)); b.rect(bi + 3, sy_i + 13, 2, 9, rgb(0xb8c0d0)) } }
    if has("flour") { for i in 0..26 { let (x, y) = (bi - 24 + (hash(i, 1, 3) % 48) as i32, sy_i + 5 + (hash(i, 2, 3) % 24) as i32); b.over(x, y, rgb(0xffffff)); if i % 3 == 0 { b.over(x + 1, y, rgb(0xffffff)) } } }
    if has("soot") { for i in 0..30 { let (x, y) = (bi - 24 + (hash(i, 1, 4) % 48) as i32, sy_i + 5 + (hash(i, 2, 4) % 24) as i32); let q = b.get(x, y); if q != 0 { b.set(x, y, tone(q, -1.6)) } } }
    if has("tattoo") { let t = rgb(0x3a6078); b.line(bi - 5, sy_i - 5, bi - 9, sy_i + 1, t); b.line(bi - 3, sy_i - 3, bi - 7, sy_i + 2, t); b.set(bi - 8, sy_i - 4, t) }
    edge(&mut b, line);
    im.blit(&b, 0, 0);
    if has("magnifier") { im.thick(75.0, 96.0, 79.0, 84.0, 2.2, rgb(0x7a4a2c)); im.ell(81.0, 75.0, 9.5, 9.5, gold[1]); im.ell(81.0, 75.0, 8.0, 8.0, gold[3]); im.ell(81.0, 75.0, 6.6, 6.6, rgb(0xb8e4f4)); im.line(77, 74, 81, 70, rgb(0xffffff)); im.line(78, 76, 84, 70, rgb(0xffffff)) }
    if has("book") { im.poly(&[(66.0, 78.0), (84.0, 74.0), (90.0, 96.0), (70.0, 98.0)], rgb(0x4a78a8)); im.poly(&[(66.0, 78.0), (69.0, 77.0), (73.0, 98.0), (70.0, 98.0)], rgb(0x2e5078)); im.rect(75, 81, 8, 5, gold[2]); im.line(67, 78, 84, 74, rgb(0x90b8e0)) }

    // ---------------------------------------------------------- head
    let mut h = Img::new(PW, PH);
    // near ear (viewer's left)
    if !matches!(hs, "bob" | "long" | "flow" | "curly" | "wild" | "afro") { h.ell(cx - ck + 0.5, ey + 3.0, 3.6, 5.2, skin[2]); h.ell(cx - ck + 0.8, ey + 3.4, 1.8, 3.2, skin[1]); h.set((cx - ck) as i32, ey as i32 + 3, skin[0]) }
    let r = 0.94; // the far side is foreshortened
    let m = cx + 3.4; // the chin sits under the mouth
    let face = [(cx - ck, ey - 6.0), (cx - ck + 2.0, crown + 7.0), (cx - ck * 0.55, crown + 1.0), (cx + 1.0, crown - 0.5), (cx + ck * 0.62, crown + 1.5), (cx + ck * r - 1.0, crown + 8.0), (cx + ck * r - 0.3, ey - 5.0), (cx + ck * r - 1.6, ey + 1.0), (cx + ck * r + 0.2, ey + 6.0), (m + jw * 0.93, chin - 14.0), (m + jw * 0.70, chin - 7.0), (m + cn + 2.2, chin - 2.0), (m + cn * 0.4, chin), (m - cn * 0.6, chin), (m - cn - 2.8, chin - 1.8), (cx - jw * 0.62, chin - 6.5), (cx - jw * 0.94, chin - 13.0), (cx - ck, ey + 4.0)];
    h.blob(&face, skin[2]);
    // one crisp shadow plane down the far side, wrapping under the jaw
    for y in 0..PH { for x in 0..PW { if h.get(x, y) == skin[2] {
        let v = (y as f32 - ey) / (chin - ey);
        let side = cx + ck * (0.80 - 0.10 * (v * 2.2).sin().max(0.0)) - (v - 0.45).max(0.0).powi(2) * 16.0;
        if x as f32 > side || (v > 0.90 && x as f32 > m - cn * 0.2) { h.set(x, y, skin[1]) }
    } } }
    edge(&mut h, line);
    // features sit towards the far side
    let fx = cx + 3.0;
    let (fi, ei) = (fx as i32, ey as i32);
    let ink = mix(rgb(line), rgb(0x2a1428), 0.5);
    let white = rgb(0xfff8f5);
    let rosy = has("rosy") || has("sunburn");
    let blush = mix(skin[2], rgb(0xf0686c), if mood == "love" { 0.55 } else if rosy { 0.45 } else { 0.27 });
    for (x, w) in [(-12.5f32, 4.6f32), (11.5, 3.4)] { for y in -2..=2 { for q in -5..=5 { if (q as f32 / w).powi(2) + (y as f32 / 2.2).powi(2) <= 1.0 { let (a, b) = (fi + x as i32 + q, ei + 9 + y); if h.get(a, b) == skin[2] || h.get(a, b) == skin[1] { h.set(a, b, blush) } } } } }
    if has("sunburn") { h.rect(fi - 1, ei + 6, 6, 1, blush); h.rect(fi, ei + 5, 4, 1, blush) }

    // eyes: the focal point. Heavy sweeping lash, two-band iris, one large glint and one small.
    let (sleepy, keen, droop, round) = (has("sleepy"), has("keen"), has("droop"), has("roundeyes") || child);
    let (ew, eh) = if round { (6.0, 7.2) } else if keen { (6.3, 5.2) } else if sleepy { (6.1, 5.2) } else if droop { (5.8, 5.4) } else { (5.9, 6.2) };
    let (ew, eh) = if fem { (ew + 0.2, eh + 0.5) } else { (ew, eh) };
    let eh = eh + if mood == "surprised" { 1.2 } else { 0.0 };
    let (dusk, glow) = (mix(mix(rgb(0), rgb(l.eye), 0.55), rgb(line), 0.35), mix(rgb(l.eye), rgb(0xfff0c0), 0.22));
    let closed = mood == "happy" && (elder || l.build == "stout" || has("sleepy")) || mood == "love" && sleepy;
    for (i, (x, k)) in [(-9.5f32, 1.0f32), (8.0, 0.86)].iter().enumerate() {
        let (x, w) = (fx + x, ew * k);
        let out = if i == 0 { -1.0f32 } else { 1.0 };
        let xi = x as i32;
        if has("eyepatch") && i == 1 { h.line(xi - 22, ei - 17, xi + 6, ei - 4, ink); h.line(xi - 22, ei - 16, xi + 6, ei - 3, ink); h.blob(&[(x - 7.0, ey - 5.0), (x + 6.0, ey - 5.0), (x + 6.0, ey + 3.0), (x, ey + 7.0), (x - 6.0, ey + 3.0)], ink); h.line(xi - 4, ei - 3, xi + 2, ei - 3, rgb(0x6a5a78)); continue }
        if closed { for q in -(w as i32)..=w as i32 { let y = ei + 1 + (q * q) / 7; h.set(xi + q, y, ink); h.set(xi + q, y - 1, ink) } h.set(xi + (out * (w + 1.0)) as i32, ei + 5, ink) }
        else {
            let tilt = if keen { -0.17 } else if droop { 0.16 } else { -0.03 } * out;
            let lid = |q: f32| ey - eh * (1.0 - (q / (w + 0.3)).powi(2)).max(0.0).powf(0.42) * if sleepy { 0.62 } else { 0.94 } + q * tilt + 0.5;
            let low = |q: f32| ey + eh * 0.86 * (1.0 - (q / (w + 0.3)).powi(2)).max(0.0).powf(0.6) + q * tilt * 0.4 + 0.5;
            let (ir, iry) = (if mood == "surprised" { 3.0 } else { 3.9 } * k.max(0.92), eh * 0.98);
            let ic = 0.3 - out * 0.3;
            for q in -(w.ceil() as i32)..=w.ceil() as i32 {
                let qf = q as f32; if qf.abs() > w { continue }
                let (a, b) = (lid(qf), low(qf));
                for y in a.floor() as i32..=b.floor() as i32 {
                    let (dx, dy) = ((qf - ic) / ir, (y as f32 - ey + 0.2) / iry);
                    let c = if dx * dx + dy * dy < 1.0 {
                        if (dx * ir / 1.5).powi(2) + (dy * iry / 2.6).powi(2) < 1.0 { ink } else if dy < 0.08 { dusk } else if dy > 0.52 { glow } else { rgb(l.eye) }
                    } else if (y as f32) < a + 1.6 { mix(white, rgb(0x9a86b0), 0.42) } else { white };
                    h.set(xi + q, y, c);
                }
                // lash: two pixels, three towards the outer corner
                let t = a.floor() as i32;
                for g in 0..if qf * out > w * 0.15 { 3 } else { 2 } { h.set(xi + q, t - g, ink) }
                if qf * out > w * 0.35 && qf.abs() < w - 0.6 { h.set(xi + q, b.floor() as i32 + 1, mix(skin[0], ink, 0.35)) }
            }
            let ox = xi + (out * (w + 0.9)) as i32; let oy = lid(out * w * 0.9) as i32;
            h.set(ox, oy - 1, ink); h.set(ox, oy, ink); h.set(ox, oy + 1, ink);
            if fem { h.set(ox + out as i32, oy - 2, ink); h.set(ox + out as i32, oy - 1, ink); h.set(ox + out as i32 * 2, oy - 3, ink) }
            // glints
            let gy = (ey - eh * 0.42) as i32; let g = rgb(0xffffff);
            h.rect(xi - 2, gy - 1, 3, 2, g); h.rect(xi - 2, gy + 1, 2, 1, g); h.set(xi + 2, (ey + eh * 0.42) as i32, g);
            if mood == "love" { h.rect(xi - 2, (ey + eh * 0.42) as i32, 2, 1, g) }
            if sleepy || elder { let y = (lid(0.0) - 4.0) as i32; h.line(xi - 3, y, xi + 3, y, skin[1]) }
            if elder || droop { h.line(xi - 3, (ey + eh + 1.0) as i32, xi + 2, (ey + eh + 1.0) as i32, skin[1]) }
        }
        // brow: a light stroke, well clear of the lash
        let bc = if hs == "bald" { ramp(0xc8c4c4) } else if hs == "mohawk" { ramp(0x9a98a4) } else { hc };
        let bold = has("thickbrow");
        let bc = if l.haircol >> 16 & 255 > 0xc0 && l.haircol & 255 > 0x90 { bc[1] } else { mix(bc[1], rgb(line), 0.35) };
        let by = ey - eh - 5.6 - if mood == "surprised" { 1.6 } else { 0.0 };
        for q in -(w as i32)..=w as i32 + 1 {
            let q = if out < 0.0 { q - 1 } else { q };
            let o = q as f32 * out / (w + 1.0); // -1 inner .. 1 outer
            let m = match mood { "sad" => (o + 1.0) * 1.6 - 1.4, "angry" => (1.0 - o) * 1.9 - 0.4, _ => (o - 0.1).powi(2) * if o < 0.1 { 0.7 } else { 2.2 } + if keen { -o * 0.45 } else if droop { o * 0.9 } else { 0.0 } };
            for d in 0..if bold && o < 0.6 { 3 } else if o < 0.25 && !fem { 2 } else { 1 } { h.set(xi + q, (by + m) as i32 + d, bc) }
        }
    }
    // nose
    let ny = ey + len * 0.145;
    let ni = ny as i32;
    // no bridge, no nostrils: one small wedge of shade on the side away from the light
    let ns = mix(skin[1], skin[0], 0.35);
    if has("bignose") { h.set(fi, ni - 2, skin[3]); h.set(fi + 1, ni - 2, skin[3]); h.set(fi, ni - 1, skin[3]); h.line(fi + 4, ni - 3, fi + 5, ni - 1, ns); h.line(fi + 4, ni, fi + 5, ni, ns); h.line(fi, ni + 1, fi + 4, ni + 1, ns); h.set(fi - 1, ni, skin[1]) }
    else if child { h.set(fi + 2, ni, ns); h.set(fi + 1, ni, skin[1]) }
    else { let up = if has("keen") || has("long") || has("square") { 3 } else { 2 }; for k in 0..up { h.set(fi + 3, ni - k, if k + 1 == up { skin[1] } else { ns }) } h.set(fi + 2, ni, ns); h.set(fi + 1, ni, skin[1]); h.set(fi + 1, ni - 2, skin[3]) }
    // mouth
    let my = (chin - len * 0.205).round() as i32;
    let mx = fi + 1;
    let lip = mix(skin[0], rgb(0xd06068), 0.6);
    let inside = rgb(0x6a1a30);
    let open = matches!(mood, "happy" | "love");
    match mood {
        "happy" | "love" => { h.ell_with(mx as f32, my as f32 - 1.5, 6.4, 5.6, |_, dy, _, _| if dy < 0.0 { 0 } else if dy > 0.55 { rgb(0xe86074) } else { inside }); h.rect(mx - 5, my - 1, 10, 1, rgb(0xffffff)); if has("gaptooth") { h.rect(mx - 1, my - 1, 2, 1, inside) } h.line(mx - 6, my - 2, mx + 5, my - 2, ink); h.set(mx - 7, my - 3, ink); h.set(mx + 6, my - 3, ink) }
        "sad" => { h.line(mx - 3, my - 1, mx + 2, my - 1, ink); h.rect(mx - 5, my, 2, 1, ink); h.rect(mx + 3, my, 2, 1, ink); h.line(mx - 2, my + 2, mx + 1, my + 2, skin[1]) }
        "angry" => { h.line(mx - 5, my + 1, mx + 4, my - 1, ink); h.line(mx - 3, my + 3, mx + 1, my + 3, skin[1]) }
        "surprised" => { h.ell(mx as f32, my as f32, 3.2, 4.0, ink); h.ell(mx as f32, my as f32, 2.2, 3.0, inside); h.ell(mx as f32, my as f32 + 1.8, 1.6, 1.2, rgb(0xe86074)) }
        _ => { // small, centred, on its way to a smile
            let c = mix(rgb(0x8a3440), skin[0], 0.35); let up = if has("droop") { 0 } else { -1 };
            h.line(mx - 2, my, mx + 2, my, c); h.set(mx - 3, my + up, c); h.set(mx + 3, my + up, c); if up < 0 && !has("keen") { h.set(mx - 4, my - 1, mix(c, skin[2], 0.5)); h.set(mx + 4, my - 1, mix(c, skin[2], 0.5)) }
            if fem { h.line(mx - 1, my + 1, mx + 1, my + 1, lip) } h.line(mx - 1, my + 3, mx + 1, my + 3, skin[1]) }
    }
    let _ = lip;
    // skin details
    if has("freckles") { for (x, y) in [(-15, 6), (-12, 7), (-9, 6), (-13, 9), (-10, 9), (7, 7), (10, 6), (9, 9), (-2, 5), (4, 5)] { h.over(fi + x, ei + y, skin[1]) } }
    if has("mole") { h.rect(fi + 7, my - 3, 1, 1, ink) }
    if has("scar") { let s = tone(skin[3], 1.0); h.line(fi + 10, ei - 9, fi + 7, ei - 5, s); h.line(fi + 6, ei + 6, fi + 4, ei + 11, s); h.line(fi + 7, ei + 6, fi + 5, ei + 11, skin[1]) }
    if elder { h.line(fi - 6, ni + 1, fi - 8, my - 1, skin[1]); h.line(fi + 8, ni + 1, fi + 9, my - 1, skin[0]); h.line(fi - 17, ei + 3, fi - 19, ei + 5, skin[1]); h.line(fi - 16, ei + 5, fi - 18, ei + 8, skin[1]); if !hatted { h.line(fi - 7, crown as i32 + 9, fi + 6, crown as i32 + 9, skin[1]) } }
    if has("stubble") { for y in my - 4..chin as i32 { for x in 20..72 { let q = h.get(x, y); let a = (x as f32 - m).abs(); if (q == skin[1] || q == skin[2]) && (y > my + 1 || a > 8.0 + (my + 1 - y) as f32 * 1.1 || (y == my - 2 && a < 5.0)) { h.set(x, y, mix(q, hc[1], 0.26)) } } } }
    if has("soot") { for (x, y) in [(-13, 5), (-12, 6), (-11, 5), (-14, 6), (9, 11), (10, 11), (10, 12)] { h.over(fi + x, ei + y, mix(skin[1], ink, 0.45)) } }
    if has("flour") { for (x, y) in [(-14, 8), (-13, 7), (-12, 8), (-13, 9), (-11, 9)] { h.over(fi + x, ei + y, rgb(0xffffff)) } }
    if has("bandaid") { h.poly(&[(fx + 5.0, ey + 9.0), (fx + 13.0, ey + 5.0), (fx + 14.0, ey + 8.0), (fx + 7.0, ey + 12.0)], rgb(0xf8dca8)); h.rect(fi + 9, ei + 7, 3, 3, rgb(0xd8a870)) }
    // facial hair
    if has("beard") || has("longbeard") {
        // Kept to the jaw: cheeks stay bare, locks run down and in towards the chin, lip shows through.
        let lb = has("longbeard");
        let drop = if lb { 21.0 } else { 4.5 };
        let r = ramp(l.haircol);
        let soft = mix(r[1], r[2], 0.5);
        let mut d = Img::new(PW, PH);
        let half = |y: f32| -> f32 { // half width of the beard at a height
            if y < chin - 8.0 { let t = ((y - ey) / (chin - 8.0 - ey)).clamp(0.0, 1.0); ck + 0.6 + (jw * 0.93 + 1.4 - ck) * t * t }
            else { let t = ((y - chin + 8.0) / (8.0 + drop)).clamp(0.0, 1.0); (jw * 0.93 + 1.4) * if lb { (1.0 - t.powf(2.2)).max(0.0).powf(0.62) } else { (1.0 - t.powf(2.6)).max(0.0).sqrt() } }
        };
        let my = my + 1; let myf = my as f32;
        for y in ey as i32 + 2..PH { for x in 0..PW {
            let yf = y as f32; let mid = cx + 2.6 * ((yf - ey) / (chin - ey)).clamp(0.0, 1.0);
            let q = (x as f32 + 0.5 - mid) * if x as f32 > mid { 1.05 } else { 1.0 };
            let hw = half(yf); let a = q.abs();
            let s = q / hw.max(1.0) * 9.0; // strand number, constant along a lock
            if a > hw || yf > chin + drop - (s * 1.05).sin().abs() * 2.4 { continue }
            // cheek line: a slim sideburn, then a sweep down to the corner of the moustache
            let e = a / (ck + 0.6);
            let top = if e > 0.86 { ey + 3.0 + (1.0 - e) * 62.0 } else if a < 5.5 { myf - 2.2 } else { myf + 2.2 - (((e - 0.62) / 0.24).max(0.0)).powi(2) * 2.6 };
            if yf < top { continue }
            let wave = (s * 2.1 + yf * 0.10).sin() * 0.55 + (s * 4.7 + 1.0).sin() * 0.25;
            let mut v = 2.15 + wave - q / ck * 0.75;
            v -= ((a / hw.max(1.0)) - 0.72).max(0.0) * 2.0;
            if yf < top + 1.6 { v += 0.35 }
            if yf > myf + 1.0 && yf < myf + 4.0 && a < 6.5 { v -= 0.9 } // under the lip
            if yf > chin + drop - 4.0 { v -= 0.5 }
            d.set(x, y, match v.round() as i32 { i32::MIN..=1 => soft, 2 => r[2], _ => mix(r[2], r[3], 0.75) });
        } }
        edge(&mut d, line);
        h.blit(&d, 0, 0);
        // moustache parts around the mouth
        for (sx, n) in [(-1.0f32, 9), (1.0, 8)] { for k in 0..n { let t = k as f32 / n as f32; let x = mx as f32 + sx * (0.5 + k as f32); let y0 = myf - 3.2 + t * t * 4.2; let th = 2.4 - t * 0.9; for g in 0..th.ceil() as i32 { h.set(x as i32, y0 as i32 + g, if g == 0 { mix(r[2], r[3], if sx < 0.0 { 1.0 } else { 0.6 }) } else if g + 1 >= th.ceil() as i32 { soft } else { r[2] }) } } }
        if open { h.ell_with(mx as f32, myf + 0.8, 5.0, 3.4, |_, dy, _, _| if dy < -0.35 { rgb(0xffffff) } else if dy > 0.5 { rgb(0xe07078) } else { inside }) }
        else { h.line(mx - 3, my, mx + 3, my, mix(ink, skin[0], 0.3)); h.line(mx - 2, my + 1, mx + 2, my + 1, mix(skin[1], rgb(0xb85a58), 0.45)); h.line(mx - 1, my + 2, mx + 1, my + 2, mix(skin[1], r[1], 0.3)) }
    }
    if has("mustache") {
        let r = ramp(if hs == "balding" { 0xe6e2e4 } else { l.haircol });
        let (cxm, y) = (fx + 1.0, my as f32 - 1.6);
        let mut d = Img::new(PW, PH);
        for x in -13i32..=13 { let t = (x as f32).abs() / 13.0; let th = 3.2 * (1.0 - t * t * 0.75); let y0 = y - 1.6 + (t * 3.0).sin() * 2.2 - t.powi(4) * 6.0; for k in 0..th as i32 + 1 { let v = if k == 0 { 3 } else if k >= th as i32 { 1 } else { 2 + ((x.abs() + k) % 4 == 0) as usize }; d.set((cxm + x as f32) as i32, (y0 + k as f32) as i32, r[v]) } }
        d.set(cxm as i32, (y - 1.6) as i32, r[1]);
        edge(&mut d, line); h.blit(&d, 0, 0);
    }
    if has("wheat") { h.line(mx + 2, my, mx + 17, my - 5, rgb(0xd8b048)); for k in 0..4 { h.ell(mx as f32 + 15.0 + k as f32 * 2.2, my as f32 - 5.5 - k as f32, 1.7, 1.2, rgb(0xffe080)) } }
    if has("pipe") { h.thick(mx as f32 + 2.0, my as f32, mx as f32 + 15.0, my as f32 + 5.0, 1.1, rgb(0x4a2c24)); h.ball(mx as f32 + 17.0, my as f32 + 2.0, 3.8, 5.0, 0x8a5034); h.rect(mx + 14, my - 4, 7, 2, rgb(0x3a2020)); for (x, y) in [(18, -9), (20, -14), (17, -19)] { h.ell((mx + x) as f32, (my + y) as f32, 2.2, 1.8, rgb(0xe8e4f0)) } }
    im.blit(&h, 0, 0);

    // ---------------------------------------------------------- front hair
    let mut f = Img::new(PW, PH);
    let t = crown - 3.0;
    let cap = |f: &mut Img, vol: f32, sides: f32, fringe: &[P]| {
        let mut p = vec![(cx - ck - 1.5, sides), (cx - ck - 2.6 - vol * 0.5, crown + 12.0), (cx - ck * 0.72 - vol * 0.4, t + 2.0 - vol * 0.6), (cx + 1.0, t - 1.5 - vol), (cx + ck * 0.75 + vol * 0.4, t + 2.5 - vol * 0.6), (cx + ck + 2.0 + vol * 0.5, crown + 12.0), (cx + ck + 0.6, sides)];
        // locks swell and come to a point rather than zigzag
        for w in fringe.windows(2) { let (a, b) = (w[0], w[1]); let c = if b.1 > a.1 { (a.0 * 0.15 + b.0 * 0.85, a.1 * 0.45 + b.1 * 0.55) } else { (a.0 * 0.85 + b.0 * 0.15, a.1 * 0.55 + b.1 * 0.45) }; for k in 0..6 { let t = k as f32 / 6.0; let q = |a: f32, c: f32, b: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * c + t * t * b; p.push((cx + q(a.0, c.0, b.0), crown + q(a.1, c.1, b.1))) } }
        if let Some(q) = fringe.last() { p.push((cx + q.0, crown + q.1)) }
        f.poly(&p, hair);
    };
    let s0 = ey - 1.0;
    match hs {
        "bald" | "balding" => {}
        "short" => cap(&mut f, 1.0, s0, &[(ck - 2.0, 13.0), (ck - 6.0, 8.0), (5.0, 10.0), (2.0, 7.5), (-3.0, 12.0), (-5.0, 9.0), (-10.0, 14.0), (-12.0, 11.0), (-ck + 1.5, 17.0)]),
        "crew" => cap(&mut f, 0.0, s0 - 3.0, &[(ck - 1.0, 12.0), (ck - 3.0, 7.0), (6.0, 5.5), (-6.0, 5.5), (-ck + 3.5, 8.0), (-ck + 2.0, 13.0)]),
        "bob" => { cap(&mut f, 2.0, chin - 3.0, &[(ck - 2.0, 24.0), (ck - 3.0, 14.0), (11.0, 13.0), (7.0, 15.0), (5.0, 12.5), (0.0, 15.0), (-2.0, 12.5), (-7.0, 15.5), (-9.0, 13.0), (-ck + 3.0, 15.0), (-ck + 2.5, 27.0)]) }
        "ponytail" => { cap(&mut f, 1.5, s0 + 1.0, &[(ck - 2.0, 15.0), (ck - 5.0, 7.0), (5.0, 5.0), (0.0, 12.0), (-3.0, 9.0), (-9.0, 16.0), (-11.0, 13.0), (-ck + 2.0, 20.0)]); f.poly(&[(cx - ck - 1.0, ey - 6.0), (cx - ck + 2.0, ey - 6.0), (cx - ck + 1.0, chin - 8.0), (cx - ck - 1.0, chin - 3.0)], hair) }
        "bun" | "locs" => cap(&mut f, 0.5, s0, &[(ck - 1.5, 13.0), (ck - 6.0, 6.0), (3.0, 3.0), (-5.0, 5.0), (-ck + 4.0, 10.0), (-ck + 2.0, 18.0)]),
        "messybun" => { cap(&mut f, 2.0, s0, &[(ck - 2.0, 15.0), (ck - 6.0, 8.0), (6.0, 12.0), (3.0, 7.0), (-2.0, 13.0), (-5.0, 8.0), (-ck + 4.0, 14.0), (-ck + 2.0, 19.0)]); for s in [-1.0f32, 1.0] { f.poly(&[(cx + s * (ck - 1.0), ey - 5.0), (cx + s * (ck + 2.0), ey - 3.0), (cx + s * (ck + 1.0), chin - 4.0), (cx + s * (ck + 3.0), chin + 1.0), (cx + s * (ck - 1.0), chin - 7.0)], hair) } }
        "updo" => { cap(&mut f, 1.0, s0, &[(ck - 2.0, 14.0), (9.0, 8.0), (4.0, 13.0), (0.0, 10.0), (-6.0, 14.0), (-ck + 3.0, 12.0), (-ck + 2.0, 19.0)]); for (s, k) in [(-1.0f32, 0.0), (1.0, 2.0)] { for i in 0..4 { f.ell(cx + s * (ck + 1.0 + (i % 2) as f32), ey + i as f32 * 5.0 - k, 3.0, 3.0, hair) } } }
        "curly" => { for i in 0..11 { let a = 3.1416 * (0.98 + i as f32 / 10.0 * 1.04); f.ell(cx + a.cos() * (ck + 1.0), crown + 12.0 + a.sin() * 14.0, 6.0, 6.0, hair) } cap(&mut f, 2.0, s0, &[(ck - 1.0, 13.0), (-ck + 1.0, 14.0)]); for i in 0..6 { f.ell(cx - 12.0 + i as f32 * 5.0, crown + 8.0 + (i % 2) as f32 * 2.0, 4.2, 4.0, hair) } }
        "wavy" => { cap(&mut f, 3.0, ey + 4.0, &[(ck - 2.0, 16.0), (ck - 6.0, 9.0), (4.0, 4.0), (0.0, 7.0), (-5.0, 15.0), (-10.0, 18.0), (-ck + 2.0, 24.0)]); f.blob(&[(cx + ck - 2.0, ey - 4.0), (cx + ck + 3.0, ey - 2.0), (cx + ck + 1.0, ey + 9.0), (cx + ck + 4.0, chin), (cx + ck - 2.0, chin - 4.0)], hair); f.blob(&[(cx - ck - 3.0, ey - 2.0), (cx - ck + 2.0, ey - 2.0), (cx - ck, ey + 9.0), (cx - ck + 1.0, chin + 2.0), (cx - ck - 5.0, chin)], hair) }
        "wild" => { cap(&mut f, 4.0, ey + 6.0, &[(ck - 1.0, 18.0), (ck - 6.0, 8.0), (8.0, 14.0), (4.0, 6.0), (0.0, 16.0), (-4.0, 8.0), (-9.0, 20.0), (-11.0, 12.0), (-ck + 2.0, 26.0)]); for (x, y, dx, dy) in [(-14.0, 2.0, -8.0, -5.0), (-4.0, -4.0, -3.0, -8.0), (8.0, -3.0, 6.0, -7.0), (17.0, 6.0, 8.0, -3.0)] { f.poly(&[(cx + x - 4.0, crown + y + 3.0), (cx + x + dx, crown + y + dy), (cx + x + 4.0, crown + y + 3.0)], hair) } }
        "long" | "flow" => { let v = if hs == "flow" { 3.0 } else { 1.5 }; cap(&mut f, v, ey + 6.0, &[(ck - 1.5, 20.0), (ck - 5.0, 9.0), (3.0, 1.5), (-2.0, 3.0), (-9.0, 11.0), (-ck + 2.0, 24.0)]); for (s, w) in [(-1.0f32, 4.0), (1.0, 3.0)] { f.poly(&[(cx + s * (ck - 2.5), ey), (cx + s * (ck + 2.5), ey), (cx + s * (ck + 2.0), 80.0), (cx + s * (ck - w), 90.0), (cx + s * (ck - 2.0), 62.0)], hair) } }
        "braid" | "crownbraid" => cap(&mut f, 1.0, ey + 2.0, &[(ck - 1.5, 15.0), (ck - 6.0, 7.0), (2.0, 2.0), (-3.0, 5.0), (-10.0, 11.0), (-ck + 2.0, 21.0)]),
        "pigtails" => cap(&mut f, 1.0, s0, &[(ck - 2.0, 13.0), (12.0, 11.0), (8.0, 13.0), (5.0, 10.0), (1.0, 13.0), (-3.0, 10.0), (-7.0, 13.5), (-10.0, 11.0), (-ck + 2.0, 15.0)]),
        "sidecut" => { f.blob(&[(cx - ck - 2.0, crown + 13.0), (cx - ck, crown + 1.0), (cx - 2.0, crown - 8.0), (cx + 12.0, crown - 5.0), (cx + 15.0, crown + 2.0), (cx + 4.0, crown + 5.0), (cx - 3.0, crown + 13.0), (cx - ck + 3.0, crown + 20.0)], hair); for y in (crown + 2.0) as i32..ey as i32 { for x in (cx + 9.0) as i32..(cx + ck + 1.0) as i32 { let q = im.get(x, y); if skin[1..4].contains(&q) && (x as f32) > cx + ck - 5.0 { im.set(x, y, mix(q, hc[0], 0.55)) } } } }
        "mohawk" => { f.blob(&[(cx - 9.0, crown + 5.0), (cx - 11.0, crown - 6.0), (cx - 3.0, crown - 12.0), (cx + 9.0, crown - 10.0), (cx + 12.0, crown - 1.0), (cx + 5.0, crown + 6.0), (cx - 2.0, crown + 11.0)], hair); for y in crown as i32..ey as i32 { for x in 20..72 { let q = im.get(x, y); if skin[1..4].contains(&q) && ((x as f32) < cx - ck + 5.0 || x as f32 > cx + ck - 5.0 || (y as f32) < crown + 7.0) { im.set(x, y, mix(q, rgb(0xb0b0bc), if (x + y) % 2 == 0 { 0.6 } else { 0.4 })) } } } }
        "afro" => { for i in 0..13 { let a = 3.1416 * (0.94 + i as f32 / 12.0 * 1.12); f.ell(cx + a.cos() * (ck + 3.0), crown + 12.0 + a.sin() * 16.0, 7.5, 7.5, hair) } cap(&mut f, 5.0, s0, &[(ck - 1.0, 12.0), (8.0, 8.0), (-8.0, 8.0), (-ck + 1.0, 13.0)]) }
        _ => { // spiky, swept
            let sw = if hs == "swept" { 7.0 } else { 0.0 };
            cap(&mut f, 1.0, s0, &[(ck - 2.0, 12.0), (ck - 5.0, 7.0), (7.0, 12.0), (4.0, 6.0), (-1.0, 13.0), (-4.0, 7.0), (-9.0, 14.0), (-11.0, 9.0), (-ck + 1.5, 17.0)]);
            for (x, up) in [(-15.0, 5.0), (-9.0, 9.0), (-2.0, 11.0), (5.0, 10.0), (12.0, 6.0)] { f.poly(&[(cx + x - 5.0, crown + 5.0), (cx + x + sw, t - up), (cx + x + 6.0, crown + 5.0)], hair) }
            f.poly(&[(cx - ck - 1.0, crown + 8.0), (cx - ck - 7.0, crown + 13.0), (cx - ck, crown + 17.0)], hair);
        }
    }
    if hs == "balding" { for (s, w) in [(-1.0f32, 5.5), (1.0, 4.0)] { f.blob(&[(cx + s * (ck - 2.0), ey - 11.0), (cx + s * (ck + w), ey - 9.0), (cx + s * (ck + w + 1.0), ey), (cx + s * (ck + 1.0), ey + 6.0), (cx + s * (ck - 1.0), ey)], hair) } }
    if hatted { for y in 0..(crown + 3.0) as i32 { for x in 0..PW { f.set(x, y, 0) } } }
    hair_tex(&mut f, l.haircol, (cx - 4.0, crown - 3.0), 21.0, false);
    if hs == "crownbraid" { for i in 0..11 { let a = 3.1416 * (1.03 + i as f32 / 10.0 * 0.94); let (x, y) = (cx + a.cos() * (ck - 0.5), crown + 9.0 + a.sin() * 12.0); f.ball(x, y, 4.2, 3.4, l.haircol); f.line(x as i32 - 2, y as i32 + 2, x as i32 + 2, y as i32 - 2, hc[0]) } }
    if has("streak") { let c = ramp(if l.haircol == 0x3a2a5e { 0xb8a0f0 } else { 0xf0e8e8 }); for y in 0..PH { for x in 0..PW { if f.on(x, y) { let d = x as f32 - (cx - 9.0 - (y as f32 - crown) * 0.28); if d > 0.0 && d < 5.0 && y as f32 > crown - 6.0 { f.set(x, y, c[(3.6 - d * 0.55) as usize]) } } } } }
    // the fringe throws its own shape onto the forehead, down and away from the light
    let skinny = im.clone();
    for y in 0..PH { for x in 0..PW { let q = skinny.get(x, y); if (q == skin[2] || q == skin[3]) && !f.on(x, y) { let under = (1..5).any(|k| f.on(x - (k > 2) as i32, y - k)); let brim = hatted && (y as f32) < crown + 15.0 - ((x as f32 - cx) / ck).powi(2) * 3.0; if under || brim { im.set(x, y, skin[1]) } } } }
    edge(&mut f, line);
    im.blit(&f, 0, 0);
    if hs == "bald" || hs == "balding" { im.ell(cx - 5.0, crown + 5.0, 5.0, 2.2, skin[3]); im.ell(cx - 6.0, crown + 4.5, 2.6, 1.0, skin[4]) }

    // ---------------------------------------------------------- eyewear, jewellery, hats
    if has("glasses") { let g = rgb(0x5a3228); for (x, r) in [(-9.5f32, 8.0f32), (8.0, 7.0)] { for a in 0..90 { let t = a as f32 / 90.0 * 6.283; let (px, py) = (fx + x + 0.5 + t.cos() * r, ey + 1.0 + t.sin() * 7.6); im.set(px.floor() as i32, py.floor() as i32, g); if t.sin() < -0.2 { im.set(px.floor() as i32, py.floor() as i32 - 1, rgb(0x8a5a40)) } } im.line((fx + x - 5.0) as i32, ei - 1, (fx + x - 2.0) as i32, ei - 4, rgb(0xffffff)) } im.line(fi - 2, ei, fi + 1, ei, g); im.line((fx - 18.0) as i32, ei, (cx - ck) as i32, ei - 1, g) }
    if has("monocle") { for a in 0..90 { let t = a as f32 / 90.0 * 6.283; im.set((fx + 8.5 + t.cos() * 7.0).floor() as i32, (ey + 1.0 + t.sin() * 7.2).floor() as i32, gold[if t.sin() < 0.0 { 3 } else { 1 }]) } for k in 0..20 { im.set(fi + 15 + k / 5, ei + 4 + k, gold[2 + (k % 2) as usize]) } im.line(fi + 4, ei - 1, fi + 7, ei - 4, rgb(0xffffff)) }
    if has("earrings") { let big = has("turban"); let (x, y) = ((cx - ck) as i32 - 1, ei + 9); if big { for a in 0..40 { let t = a as f32 / 40.0 * 6.283; im.set((x as f32 + 0.5 + t.cos() * 4.0) as i32, (y as f32 + 5.0 + t.sin() * 4.5) as i32, gold[3]) } } else { im.rect(x, y, 2, 2, gold[3]); im.ball(x as f32 + 1.0, y as f32 + 4.0, 2.0, 2.6, 0xf0c048) } }
    if has("headband") { for x in (cx - ck - 3.0) as i32..(cx + ck + 3.0) as i32 { let u = (x as f32 - cx) / ck; let y = (crown + 5.0 + u * u * 6.0) as i32; for k in 0..5 { if im.on(x, y + k) { im.set(x, y + k, accent[match k { 0 => 3, 1 => 2, 2 => 2, 3 => 1, _ => 0 }]) } } } let (x, y) = (cx - ck - 3.0, crown + 13.0); im.poly(&[(x, y), (x - 10.0, y + 6.0), (x - 6.0, y + 9.0), (x + 1.0, y + 3.0)], accent[2]); im.poly(&[(x, y), (x - 7.0, y + 13.0), (x - 3.0, y + 13.0), (x + 2.0, y + 3.0)], accent[1]) }
    if has("goggles") { for x in (cx - ck - 2.0) as i32..(cx + ck + 2.0) as i32 { let u = (x as f32 - cx) / ck; let y = (crown + 4.0 + u * u * 4.0) as i32; for k in 0..3 { if im.on(x, y + k) { im.set(x, y + k, rgb(0x4a3028)) } } } for x in [-6.0f32, 8.0] { im.ell(cx + x, crown + 4.0, 6.6, 5.4, rgb(0x7a4c28)); im.ell(cx + x, crown + 3.6, 5.8, 4.6, gold[2]); im.ell(cx + x, crown + 4.0, 4.4, 3.4, rgb(0x3a6888)); im.ell(cx + x - 1.0, crown + 3.0, 2.2, 1.4, rgb(0xc8f4ff)) } }
    if has("pencil") { im.thick(cx - ck - 5.0, ey + 4.0, cx - ck + 9.0, ey - 6.0, 1.2, rgb(0xffc830)); im.line((cx - ck - 6.0) as i32, ei + 5, (cx - ck - 4.0) as i32, ei + 3, rgb(0xf0a0a8)); im.set((cx - ck + 10.0) as i32, ei - 7, ink) }
    if has("needle") { im.line((cx - 24.0) as i32, (crown - 6.0) as i32, (cx + 12.0) as i32, (crown + 3.0) as i32, rgb(0xf4ecfa)); im.line((cx - 24.0) as i32, (crown - 5.0) as i32, (cx + 12.0) as i32, (crown + 4.0) as i32, rgb(0xa8a0b8)); im.ball(cx - 25.0, crown - 6.0, 2.6, 2.6, 0xd84c48) }
    if has("flower") { let (x, y) = (cx - ck + 2.0, crown + 8.0); for i in 0..5 { let a = i as f32 * 1.2566 - 0.3; im.ball(x + a.cos() * 4.2, y + a.sin() * 4.2, 3.2, 3.2, 0xff80a8) } im.ball(x, y, 2.6, 2.6, 0xffe070); im.poly(&[(x - 5.0, y + 3.0), (x - 11.0, y + 7.0), (x - 4.0, y + 7.0)], rgb(0x58a850)) }
    if has("feather") { for k in 0..24 { let t = k as f32 / 24.0; let (x, y) = (cx - ck + 1.0 - t * 14.0, crown + 12.0 - t * 22.0); let w = (3.1 * t).sin() * 3.4 + 0.6; im.ell(x, y, w, 1.8, ramp(0x40b8a0)[if k % 4 == 0 { 1 } else { 2 }]); im.set(x as i32, y as i32, rgb(0xd8fff0)) } }
    let brimmed = |im: &mut Img, col: u32, w: f32, hgt: f32, tw: f32, band: u32, tex: bool| {
        let y = crown + 5.0; let r = ramp(col);
        im.ell(cx + 1.0, y + 2.0, w + 1.0, 5.6, ink_of(col)); im.ell(cx + 1.0, y + 2.0, w, 4.8, r[1]); im.ell(cx + 1.0, y + 0.6, w, 4.0, r[2]); im.ell(cx - 4.0, y - 0.6, w * 0.7, 2.0, r[3]);
        let mut h = Img::new(PW, PH);
        h.blob(&[(cx - tw, y), (cx - tw + 1.5, y - hgt * 0.7), (cx - tw * 0.5, y - hgt), (cx + 1.0, y - hgt * 0.94), (cx + tw * 0.6, y - hgt), (cx + tw, y - hgt * 0.7), (cx + tw + 1.0, y), (cx + 1.0, y + 3.0)], rgb(col));
        shade(&mut h, col, |x, _| -(x - cx) / tw * 1.2);
        for x in 0..PW { let u = (x as f32 - cx) / tw; let by = (y - 3.0 - u * u * 2.0) as i32; for k in 0..4 { if h.on(x, by + k) { h.set(x, by + k, tone(rgb(band), if k == 0 { 1.0 } else if k == 3 { -1.2 } else { -u })) } } }
        edge(&mut h, line); im.blit(&h, 0, 0);
        if tex { for yy in 0..(y + 7.0) as i32 { for x in 0..PW { let q = im.get(x, yy); if r.contains(&q) && (x + yy * 2) % 5 == 0 { im.set(x, yy, tone(q, -0.8)) } } } }
    };
    if has("hat_straw") { brimmed(&mut im, 0xe8c468, 34.0, 15.0, 16.0, 0xc05040, true) }
    if has("veil") {
        // beekeeper's gauze, pinned up at the brim and falling behind the shoulders in soft folds
        for y in (crown + 7.0) as i32..90 { for x in 8..88 {
            let e = (x as f32 - cx).abs(); let t = (y as f32 - crown - 7.0) / 60.0;
            let outer = 29.0 + (t * 3.0).sin() * 3.0 - t * 2.0; let inner = ck + 2.0 + t * 3.0;
            if e < inner || e > outer { continue }
            let fold = ((e - inner) * 1.1 + t * 2.0).sin();
            let q = im.get(x, y); let k = 0.42 + fold * 0.2;
            let v = if e > outer - 1.2 { rgb(0xc8b890) } else if fold > 0.6 { rgb(0xfffcf0) } else { rgb(0xf0e6cc) };
            im.set(x, y, if q == 0 { v } else { mix(q, v, k) });
        } }
    }
    if has("hat_top") { brimmed(&mut im, 0x3e3250, 26.0, 18.0, 14.0, 0xc04858, false) }
    if has("hat_captain") { let r = ramp(0xf4f4f8); let y = crown + 4.0; im.blob(&[(cx - 19.0, y), (cx - 24.0, y - 9.0), (cx - 10.0, y - 14.0), (cx + 8.0, y - 14.0), (cx + 24.0, y - 8.0), (cx + 19.0, y)], ink_of(0x8890a0)); im.blob(&[(cx - 18.0, y), (cx - 22.5, y - 8.5), (cx - 10.0, y - 13.0), (cx + 8.0, y - 13.0), (cx + 22.5, y - 7.5), (cx + 18.0, y)], r[2]); im.poly(&[(cx + 8.0, y - 12.0), (cx + 22.0, y - 7.0), (cx + 18.0, y), (cx + 8.0, y)], r[1]); im.rect((cx - 18.0) as i32, y as i32 - 1, 37, 5, rgb(0x2f4a6f)); im.rect((cx - 18.0) as i32, y as i32 - 1, 37, 1, gold[2]); im.ell_with(cx + 1.0, y + 3.0, 20.0, 6.0, |_, dy, _, _| if dy < 0.1 { 0 } else if dy < 0.4 { rgb(0x4a5268) } else { rgb(0x1c2238) }); im.ball(cx + 2.0, y - 3.0, 4.4, 4.4, 0xf0c048); im.rect(cx as i32 + 2, y as i32 - 6, 1, 6, gold[0]); im.rect(cx as i32, y as i32 - 1, 5, 1, gold[0]) }
    if has("hat_chef") { let mut h = Img::new(PW, PH); let y = crown + 5.0; for (x, yy, w) in [(-13.0, -9.0, 10.0), (0.0, -11.0, 12.0), (13.0, -8.0, 10.0)] { h.ell(cx + x, (y + yy).max(5.0), w, 8.5, rgb(0xf4f4fa)) } h.rect((cx - 17.0) as i32, y as i32 - 5, 35, 8, rgb(0xf4f4fa)); shade(&mut h, 0xf4f4fa, |x, yy| -(x - cx) / 22.0 + (noise(x / 4.0, yy / 9.0, 3) - 0.5) * 1.4); for x in 0..7 { h.rect((cx - 15.0) as i32 + x * 5, y as i32 - 5, 1, 7, rgb(0xb8b8d0)) } edge(&mut h, line); im.blit(&h, 0, 0) }
    if has("hat_wizard") { let r = ramp(0x43347a); let y = crown + 5.0; let mut h = Img::new(PW, PH); h.poly(&[(cx - 17.0, y), (cx - 9.0, y - 13.0), (cx + 2.0, 1.0), (cx + 22.0, 3.0), (cx + 28.0, 10.0), (cx + 17.0, 8.0), (cx + 13.0, y - 8.0), (cx + 18.0, y)], rgb(0x43347a)); shade(&mut h, 0x43347a, |x, yy| -(x - cx) / 16.0 + (noise(x / 5.0, yy / 5.0, 5) - 0.5) * 1.6); edge(&mut h, line); im.ell(cx + 1.0, y + 2.0, 37.0, 6.0, ink_of(0x43347a)); im.ell(cx + 1.0, y + 2.0, 36.0, 5.2, r[1]); im.ell(cx, y + 0.6, 36.0, 4.0, r[2]); im.ell(cx - 5.0, y - 0.6, 26.0, 1.8, r[3]); im.blit(&h, 0, 0); for k in 0..35 { let x = (cx - 16.0) as i32 + k; let yy = y as i32 - 3 + ((k - 17) * (k - 17)) / -150 + 1; im.rect(x, yy, 1, 4, gold[if k < 12 { 3 } else if k < 26 { 2 } else { 1 }]) } im.ell(cx + 2.0, y - 1.0, 3.4, 3.4, rgb(0xf4ecff)); im.ell(cx + 3.4, y - 2.0, 2.4, 2.4, gold[2]); for (x, yy) in [(-4, -10), (6, -13), (12, -6)] { im.rect(cx as i32 + x, y as i32 + yy, 2, 2, rgb(0xffe890)) } im.ball(cx + 28.0, 11.0, 2.4, 2.4, 0xf0c048) }
    if has("hat_detective") { let mut h = Img::new(PW, PH); let y = crown + 6.0; h.blob(&[(cx - 20.0, y), (cx - 18.0, y - 10.0), (cx - 6.0, y - 16.0), (cx + 8.0, y - 16.0), (cx + 19.0, y - 9.0), (cx + 20.0, y)], rgb(0xb08050)); shade(&mut h, 0xb08050, |x, _| -(x - cx) / 20.0); for yy in 0..PH { for x in 0..PW { let q = h.get(x, yy); if q != 0 && (x % 7 < 2 || yy % 7 < 2) { h.set(x, yy, tone(q, if x % 7 < 2 && yy % 7 < 2 { -2.0 } else { -0.9 })) } } } h.ell(cx + 5.0, y + 1.0, 20.0, 4.0, ramp(0xb08050)[1]); h.ell(cx + 4.0, y, 19.0, 2.6, ramp(0xb08050)[3]); h.ball(cx + 1.0, y - 16.0, 2.6, 2.2, 0x8a5c38); for s in [-1.0f32, 1.0] { h.poly(&[(cx + s * 15.0, y - 2.0), (cx + s * 21.0, y - 3.0), (cx + s * 22.0, y + 12.0), (cx + s * 18.0, y + 14.0)], ramp(0xb08050)[if s < 0.0 { 2 } else { 1 }]) } edge(&mut h, line); im.blit(&h, 0, 0) }
    if has("turban") { let mut h = Img::new(PW, PH); let y = crown + 7.0; h.blob(&[(cx - 19.0, y + 1.0), (cx - 22.0, y - 10.0), (cx - 10.0, y - 21.0), (cx + 9.0, y - 21.0), (cx + 22.0, y - 10.0), (cx + 18.0, y + 1.0), (cx + 1.0, y - 5.0)], rgb(0xb03a70)); shade(&mut h, 0xb03a70, |x, yy| { let k = ((x - cx) * 0.55 + (yy - y) * 1.0).rem_euclid(7.0) / 7.0; 0.9 - k * 2.0 - (x - cx) / 30.0 }); edge(&mut h, line); im.blit(&h, 0, 0); im.ball(cx + 2.0, y - 7.0, 4.4, 5.2, 0xf0c048); im.ball(cx + 2.0, y - 7.0, 2.6, 3.4, 0x40c8b8); for k in 0..14 { im.ell(cx + 3.0 + k as f32 * 0.5, y - 12.0 - k as f32 * 0.9, 1.8, 1.4, ramp(0x40b8a0)[2 + (k % 2) as usize]) } }
    if has("kerchief") { let mut h = Img::new(PW, PH); let y = crown + 6.0; h.blob(&[(cx - 20.0, y + 6.0), (cx - 19.0, y - 6.0), (cx - 7.0, y - 13.0), (cx + 9.0, y - 13.0), (cx + 19.0, y - 6.0), (cx + 19.0, y + 5.0), (cx + 1.0, y - 2.0)], rgb(0xe8a840)); shade(&mut h, 0xe8a840, |x, yy| -(x - cx) / 20.0 + (noise(x / 6.0, yy / 4.0, 8) - 0.5) * 1.2); for yy in 0..PH { for x in 0..PW { if h.on(x, yy) && (x + (yy / 6) * 4) % 8 < 2 && yy % 6 < 2 { h.set(x, yy, rgb(0xfff8e0)) } } } for (dx, dy) in [(-9.0, -5.0), (-8.0, 5.0)] { h.poly(&[(cx - 19.0, y + 1.0), (cx - 19.0 + dx, y + dy), (cx - 19.0 + dx * 0.6, y + dy + 5.0)], ramp(0xe8a840)[2]) } edge(&mut h, line); im.blit(&h, 0, 0) }
    if has("antennae") { for s in [-1.0f32, 1.0] { for k in 0..16 { let t = k as f32 / 15.0; let (x, y) = (cx + s * (5.0 + t * 15.0), crown + 1.0 - (t * 1.7).sin() * 11.0); im.ell(x, y, 0.9, 0.9, rgb(0xfff0c0)); if k % 2 == 0 { im.line(x as i32, y as i32, (x + s * 1.5) as i32, y as i32 - 3, rgb(0xffe098)) } } im.ball(cx + s * 21.0, crown - 9.0, 3.0, 3.0, 0xffc040) } im.poly(&[(fx, crown + 7.0), (fx + 3.0, crown + 11.0), (fx, crown + 16.0), (fx - 3.0, crown + 11.0)], rgb(0xffd860)) }

    // mood marks
    match mood {
        "love" => for (x, y) in [(74, 18), (82, 30), (6, 26)] { heart(&mut im, x, y, 0xf05078) },
        "surprised" => { im.rect(78, 12, 4, 11, rgb(0xffd84a)); im.rect(78, 26, 4, 4, rgb(0xffd84a)); im.rect(81, 12, 1, 11, gold[1]) }
        "sad" => { im.ell(fx - 13.0, ey + 9.0, 1.8, 2.8, rgb(0x80c8ff)); im.set(fi - 14, ei + 8, rgb(0xffffff)) }
        "angry" => for (a, b) in [((76, 14), (76, 19)), ((71, 19), (76, 19)), ((80, 14), (80, 19)), ((80, 19), (85, 19)), ((71, 23), (76, 23)), ((76, 23), (76, 28)), ((80, 23), (85, 23)), ((80, 23), (80, 28))] { im.line(a.0, a.1, b.0, b.1, rgb(0xe84048)) },
        _ => {}
    }
    im
}
fn ink_of(c: u32) -> u32 { crate::canvas::ink(rgb(c)) }
