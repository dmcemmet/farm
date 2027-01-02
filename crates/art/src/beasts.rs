//! What lives in the mine. Each of them is drawn from a few numbers, so that drawing back, striking, getting its breath
//! and being hit are all movements: eight pictures of each.
use crate::canvas::*;
use sim::mine::MONSTERS;
use std::f32::consts::{PI, TAU};

/// What a monster can be doing, as far as its picture is concerned.
pub const MOODS: [&str; 5] = ["move", "wind", "strike", "rest", "hurt"];
/// Pictures in each of them.
pub const FRAMES: u32 = 8;
/// Every picture but the Gloam's is this big, with the floor at `GY`.
pub const SIZE: i32 = 48;
const GY: f32 = 45.0;
const C: f32 = 24.0;

/// How far it is into each thing it does.
#[derive(Clone, Copy, Default)]
struct P {
    t: f32,
    wind: f32,
    hit: f32,
    rest: f32,
    hurt: f32,
}

fn dark() -> u32 {
    rgb(0x1c1420)
}
fn white() -> u32 {
    rgb(0xffffff)
}

/// A round thing lit from above and to the left, with something added to the light at each point.
fn orb(im: &mut Img, x: f32, y: f32, rx: f32, ry: f32, col: u32, f: impl Fn(f32, f32, i32, i32) -> f32) {
    im.ell_with(x, y, rx, ry, |u, v, px, py| {
        let l = 0.75 - (u * 0.75 + v * 1.05) - (u * u + v * v) * 0.95 + f(u, v, px, py);
        // flat bands, with a little weave where two of them meet
        let l = ((l + (bayer(px, py) - 0.5) * 0.35) * 1.6).round() / 1.6;
        tone(rgb(col), l.clamp(-2.4, 2.0))
    })
}
/// An eye: how wide it is open, and how cross it is.
fn eye(im: &mut Img, x: f32, y: f32, w: i32, h: i32, glow: u32, cross: f32) {
    let (x, y) = (x as i32, y as i32);
    im.rect(x - w / 2 - 1, y - h / 2, w + 2, h, dark());
    im.rect(x - w / 2, y - h / 2 - 1, w, h + 2, dark());
    im.rect(x - w / 2, y - h / 2, w, h, rgb(glow));
    im.rect(x - w / 2, y - h / 2, 1, 1, white());
    if cross != 0.0 {
        // the lid comes down towards the nose
        for i in 0..w {
            let near = if cross > 0.0 { i } else { w - 1 - i };
            im.rect(x - w / 2 + i, y - h / 2, 1, (near as f32 * cross.abs()) as i32 + 1, dark())
        }
    }
}

/// A monster from the mine: which, doing what, and how far through it.
pub fn beast(id: &str, mood: &str, f: u32) -> Img {
    let u = f as f32 / FRAMES as f32;
    let once = f as f32 / (FRAMES - 1) as f32;
    let mut p = P { t: u * TAU, ..Default::default() };
    if id == "eel" {
        return crate::eel::head((mood == "strike") as u32 * 2);
    }
    match mood {
        "wind" => p.wind = once * once * (3.0 - 2.0 * once),
        "strike" => p.hit = 1.0,
        "rest" => p.rest = 1.0,
        "hurt" => p.hurt = 1.0,
        _ => {}
    }
    let (a, b) = MONSTERS.iter().find(|m| m.id == id).unwrap().col;
    if id == "gloam" {
        return gloam(a, b, p);
    }
    let mut im = Img::new(SIZE, SIZE);
    match id {
        "slime" | "tideslime" | "magslime" => slime(&mut im, id, a, b, p),
        "bat" | "cinderbat" | "ghostbat" => bat(&mut im, id, a, b, p),
        "clod" | "deepclod" => clod(&mut im, id, a, b, p),
        "crab" => crab(&mut im, a, b, p),
        "silter" => silter(&mut im, a, b, p, mood == "hid"),
        "snapper" => snapper(&mut im, a, b, p, mood == "wet"),
        "rustball" => rustball(&mut im, a, b, p),
        "jelly" => jelly(&mut im, a, b, p),
        "sporeling" => sporeling(&mut im, a, b, p),
        "rootling" => rootling(&mut im, a, b, p),
        "ember" => ember(&mut im, p),
        "bonelamp" => bonelamp(&mut im, a, b, p),
        _ => shade(&mut im, a, b, p),
    }
    im.outline();
    im
}

/// A heap of what settles at the bottom, with other people's belongings in it.
fn silter(im: &mut Img, a: u32, b: u32, p: P, hid: bool) {
    let ra = ramp(a);
    if hid {
        im.ell_with(C, GY - 2.0, 15.0, 5.0, |_, v, x, y| {
            tone(rgb(a), 0.5 - v * 0.9 + (noise(x as f32 / 4.0, y as f32 / 2.0, 9) - 0.5) * 1.6)
        });
        im.rect(29, 34, 3, 7, rgb(0x6c9478));
        im.rect(29, 32, 3, 2, rgb(0xb0c8a8));
        im.ell(16.0, 41.0, 2.6, 1.6, rgb(0xb0a898));
        return;
    }
    let sway = p.t.sin();
    let tall = 27.0 + p.wind * 6.0 - p.rest * 7.0 - p.hurt * 4.0 + sway * 0.8 - p.hit * 3.0;
    let lean = p.hit * 6.0 - p.wind * 4.0 + sway;
    // arms first: they come up out of it, and drip
    for s in [-1.0f32, 1.0] {
        let up = p.wind * 15.0 - p.hit * 2.0 - p.rest * 5.0 + sway * s * 1.5;
        let sh = (C + s * 9.0 + lean * 0.5, GY - tall * 0.55);
        let el = (C + s * 16.0 + lean * 0.6, GY - 9.0 - up * 0.6);
        let ha = (C + s * (17.0 - p.hit * 3.0) + lean * 0.7, GY - 5.0 - up);
        im.thick(sh.0, sh.1, el.0, el.1, 3.0, ra[1]);
        im.thick(el.0, el.1, ha.0, ha.1, 2.4, ra[2]);
        orb(im, ha.0, ha.1, 3.8, 3.2, a, |_, _, _, _| 0.1);
        for k in 0..3 {
            let d = (p.t / TAU + k as f32 * 0.37).fract();
            im.rect((ha.0 - 2.0) as i32 + k * 2, (ha.1 + 2.0 + d * 5.0) as i32, 1, 2, ra[3])
        }
    }
    for y in (GY - tall) as i32..=GY as i32 {
        let t = (1.0 - (GY - y as f32) / tall).max(0.0);
        let w = 15.0 * (t * 1.25).min(1.0).sqrt() + t * t * 2.0 + (y as f32 * 0.55 + p.t).sin() * 0.7;
        let cx = C + lean * (1.0 - t) * (1.0 - t);
        for x in (cx - w) as i32..=(cx + w) as i32 {
            let u = (x as f32 - cx) / w.max(1.0);
            let run = noise(x as f32 / 3.0, y as f32 / 9.0 - p.t / TAU * 0.0, 12) - 0.5;
            let l = 0.9 - (u + 0.3).abs() * 1.5 - t * 0.7 + run * 1.8;
            im.set(x, y, tone(rgb(a), ((l + (bayer(x, y) - 0.5) * 0.4) * 1.5).round() / 1.5))
        }
    }
    // what it has picked up: a bottle, a spoon, half a plate and a boot
    let at = |x: f32, h: f32| ((C + x + lean * (h * h)) as i32, (GY - tall * h) as i32);
    let (x, y) = at(6.0, 0.86);
    im.line(x, y + 4, x + 5, y - 6, rgb(0x5c8468));
    im.line(x + 1, y + 4, x + 6, y - 6, rgb(0x88b090));
    let (x, y) = at(-8.0, 0.36);
    im.ell(x as f32, y as f32, 3.6, 3.0, rgb(0xd8d4c8));
    im.ell(x as f32, y as f32, 2.0, 1.6, rgb(0x6080a0));
    let (x, y) = at(7.0, 0.3);
    im.line(x, y, x + 4, y + 4, rgb(0xb8b4b0));
    im.ell(x as f32, y as f32, 1.6, 2.2, rgb(0xd0ccc8));
    let (x, y) = at(-1.0, 0.1);
    im.rect(x - 2, y - 3, 3, 4, rgb(0x4c3830));
    im.rect(x - 2, y, 6, 3, rgb(0x5c443a));
    // two holes with something looking out
    let ey = GY - tall * 0.7;
    for s in [-1.0f32, 1.0] {
        let x = C + lean * 0.5 + s * 4.5;
        im.ell(x, ey, 2.8, if p.rest + p.hurt > 0.0 { 1.0 } else { 3.0 }, dark());
        if p.rest + p.hurt == 0.0 {
            im.rect(x as i32 - 1, ey as i32 - 1, 2, 2, rgb(b))
        }
    }
    let m = 1.5 + p.wind * 2.5 + p.hit * 3.0;
    im.ell(C + lean * 0.4, ey + 7.0, 3.0 + p.hit * 1.5, m, dark())
}

/// A pike as long as your leg. In the water there's only its back to see.
fn snapper(im: &mut Img, a: u32, b: u32, p: P, wet: bool) {
    let (ra, rb) = (ramp(a), ramp(b));
    if wet {
        let s = p.t.sin();
        im.poly(&[(16.0, 42.0), (20.0 + s, 34.0), (27.0, 42.0)], ra[2]);
        im.line(20, 35, 20, 41, ra[4]);
        im.line(23, 38, 23, 41, ra[4]);
        im.ell(34.0, 41.0, 5.0, 2.2, ra[1]);
        im.rect(34, 38, 3, 2, rgb(0xe8c850));
        im.set(35, 39, dark());
        for (x, w) in [(10, 5), (40, 4), (22, 9)] {
            im.rect(x + s as i32, 43, w, 1, rgb(0xb8d0cc))
        }
        return;
    }
    let y = 34.0 + p.rest * 4.0;
    let bend = if p.hit > 0.0 { 1.0 } else { p.t.sin() } * 3.0;
    let gape = p.hit * 6.0 + p.wind * 4.0 + p.rest * (1.0 + p.t.sin());
    // tail
    im.poly(&[(10.0, y), (1.0, y - 7.0 - bend), (4.0, y - bend * 0.6), (1.0, y + 7.0 - bend)], ra[1]);
    im.line(8, y as i32, 2, (y - 5.0 - bend) as i32, ra[3]);
    im.poly(&[(14.0, y - 4.0), (12.0, y - 11.0), (20.0, y - 5.0)], ra[1]);
    im.poly(&[(14.0, y + 4.0), (13.0, y + 9.0), (19.0, y + 5.0)], ra[1]);
    for x in 8..35 {
        let t = (x - 8) as f32 / 27.0;
        let r = 2.0 + (t * PI * 0.8).sin() * 5.0;
        let cy = y - bend * (1.0 - t) * 0.5;
        for yy in (cy - r) as i32..=(cy + r) as i32 {
            let v = (yy as f32 - cy) / r;
            let bar = (x + yy / 2) % 6 < 2 && v < 0.2;
            let c =
                if v > 0.35 { tone(rgb(b), 0.2 - v * 0.9) } else { tone(rgb(a), 0.4 - v * 1.3 - if bar { 0.9 } else { 0.0 }) };
            im.set(x, yy, c)
        }
    }
    // a long flat bill, and far too many teeth
    im.poly(&[(31.0, y + 1.0), (45.0, y + 2.0 + gape), (43.0, y + 4.0 + gape), (30.0, y + 6.0)], rb[2]);
    if gape > 1.5 {
        im.poly(&[(31.0, y + 1.0), (44.0, y - 1.0), (43.0, y + 2.0 + gape)], rgb(0x8c3c40))
    }
    im.poly(&[(30.0, y - 6.0), (38.0, y - 4.0), (46.0, y - 1.0), (45.0, y + 1.0), (30.0, y + 2.0)], ra[2]);
    im.line(31, y as i32 - 5, 44, y as i32 - 1, ra[4]);
    for k in 0..4 {
        im.rect(34 + k * 3, y as i32 + 1, 1, 2, white());
        im.rect(35 + k * 3, (y + gape * (k as f32 + 1.0) / 4.0) as i32 + 1, 1, 2, white())
    }
    im.ell(33.0, y - 3.0, 2.2, 2.0, dark());
    im.rect(33, y as i32 - 4, 2, 2, rgb(0xe8c850));
    im.poly(&[(27.0, y + 2.0), (22.0, y + 8.0 + bend * 0.5), (29.0, y + 5.0)], ra[3])
}

/// Nails, hoops and ship's chain that have rolled about together for too long.
fn rustball(im: &mut Img, a: u32, b: u32, p: P) {
    let spin = p.t * if p.hit > 0.0 { 1.0 } else { 0.25 } + p.wind * 1.2;
    let r = 13.0 - p.wind * 1.0;
    let y = GY - r - 1.0 + p.rest * 1.0;
    let (ra, rb) = (ramp(a), ramp(b));
    let iron = ramp(0x6c6460);
    // nails out of it all round
    for i in 0..15 {
        let an = spin + i as f32 * TAU / 15.0;
        let l = r + [6.0, 3.5, 5.0][i % 3] + p.wind * 2.0;
        let c = if i % 2 == 0 { iron } else { ra };
        im.thick(C + an.cos() * r * 0.8, y + an.sin() * r * 0.8, C + an.cos() * l, y + an.sin() * l, 0.7, c[2]);
        if i % 3 == 0 {
            im.ell(C + an.cos() * l, y + an.sin() * l, 1.5, 1.5, c[3])
        }
    }
    orb(im, C, y, r, r, a, |u, v, px, py| {
        let (c, s) = (spin.cos(), spin.sin());
        let (q, w) = (u * c + v * s, v * c - u * s);
        (noise(q * 5.0 + 9.0, w * 5.0 + 9.0, 14) - 0.5) * 2.2 + if hash(px / 2, py / 2, 15) % 11 == 0 { 0.7 } else { 0.0 }
    });
    // two turns of chain round it
    for (tilt, k) in [(0.5f32, 0.75f32), (-0.8, 0.5)] {
        for i in 0..9 {
            let u = -0.9 + i as f32 * 0.225;
            let (q, w) = (u * r, (1.0 - u * u).max(0.0).sqrt() * r * k - r * 0.35);
            let an = spin + tilt;
            let (x, yy) = (C + q * an.cos() - w * an.sin(), y + q * an.sin() + w * an.cos());
            if (x - C).powi(2) + (yy - y).powi(2) < (r - 1.0).powi(2) {
                im.ell(x, yy, 2.0, 1.6, iron[1]);
                im.ell(x, yy, 1.1, 0.8, if i % 2 == 0 { iron[4] } else { iron[3] })
            }
        }
    }
    // somewhere in the middle of it, a light
    let n = if p.rest + p.hurt > 0.0 { 1 } else { 3 };
    for s in [-1.0f32, 1.0] {
        let x = C + s * 4.5;
        im.ell(x, y - 1.0, 3.0, 2.8, dark());
        im.rect(x as i32 - 1, y as i32 - 2, 3, n, rgb(0xffb050))
    }
    im.rect(C as i32 - 3, y as i32 + 5, 7, 1 + (p.wind * 3.0) as i32, dark());
    im.line(C as i32 - 3, y as i32 + 4, C as i32 + 3, y as i32 + 4, rb[3])
}

fn slime(im: &mut Img, id: &str, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    let wob = p.t.sin();
    // it gathers itself flat, and goes up tall
    let sq = wob * 1.2 + p.wind * 5.5 - p.hit * (4.0 - wob) + p.rest * 3.5 + p.hurt * 3.0;
    let (rx, ry) = (12.5 + sq * 0.9, 11.0 - sq * 0.8);
    let y = GY - ry + 1.0;
    let shape = |u: f32, v: f32| (u * 5.0 + p.t).sin() * 0.05 + (v * 4.0 - p.t).cos() * 0.03;
    // a skirt of it along the floor
    im.ell(C, GY - 1.0, rx + 2.0, 2.4, ra[1]);
    for i in 0..5 {
        let x = C - rx + i as f32 * rx * 0.5;
        im.ell(x, GY - 0.6 + (p.t + i as f32 * 2.0).sin() * 0.5, 2.6, 1.5, ra[1 + i % 2])
    }
    im.ell_with(C, y, rx * 1.06, ry * 1.05, |u, v, px, py| {
        let r = u * u + v * v + shape(u, v);
        if r > 0.94 {
            return 0;
        }
        // light goes through it: bright at the rim far from the lamp
        let rim = if r > 0.66 && u > 0.1 && v > 0.0 { 0.8 } else { 0.0 };
        let l = 0.5 - u * 0.5 - v * 0.9 + rim - if r > 0.8 && v < 0.2 { 0.5 } else { 0.0 } + v.max(0.0) * 0.7;
        tone(rgb(a), (((l + (bayer(px, py) - 0.5) * 0.5) * 1.7).round() / 1.7).clamp(-1.6, 1.7))
    });
    // what it swallowed, turning over slowly
    let inside = |k: f32, r: f32| (C + (p.t * 0.5 + k).cos() * rx * r, y + 2.0 + (p.t + k).sin() * ry * r * 0.5);
    match id {
        "slime" => {
            let (x, y) = inside(0.6, 0.5);
            im.line(x as i32 - 3, y as i32 + 1, x as i32 + 2, y as i32 - 1, rgb(0xd8e8c0));
            im.rect(x as i32 - 4, y as i32, 2, 3, rgb(0xd8e8c0));
            im.rect(x as i32 + 2, y as i32 - 2, 2, 3, rgb(0xd8e8c0));
            let (x, y) = inside(3.4, 0.55);
            im.ell(x, y, 2.4, 1.4, rgb(0x3c8038));
            im.line(x as i32 - 2, y as i32, x as i32 + 2, y as i32, rgb(0x90d070))
        }
        "tideslime" => {
            let (x, y) = inside(0.3, 0.5);
            // a fish, or what was one
            im.line(x as i32 - 4, y as i32, x as i32 + 3, y as i32, rgb(0xe8f4f8));
            for q in [-2, 0, 2] {
                im.line(x as i32 + q, y as i32 - 2, x as i32 + q, y as i32 + 2, rgb(0xc0dcec))
            }
            im.ell(x + 4.0, y, 1.8, 1.8, rgb(0xe8f4f8));
            im.set(x as i32 + 4, y as i32, dark());
            let (x, y) = inside(3.5, 0.5);
            im.ell(x, y, 2.4, 2.0, rgb(0xf0c0a8));
            for q in -1..2 {
                im.line(x as i32, y as i32 + 1, x as i32 + q * 2, y as i32 - 1, rgb(0xc88870))
            }
        }
        _ => {
            // plates of crust that have gone cold, and the glow between them
            for i in 0..26i32 {
                let (u, v) = (hf(i, 3, 8) * 2.0 - 1.0, hf(i, 5, 9) * 2.0 - 1.0);
                if u * u + v * v > 0.72 || v > -0.05 && u.abs() < 0.5 && v < 0.45 {
                    continue;
                }
                let (x, yy) = (C + u * rx, y + v * ry);
                let n = 2.0 + hf(i, 7, 2) * 1.6;
                im.ell(x, yy + 0.8, n, n * 0.75, rgb(0x6a2018));
                im.ell(x, yy, n, n * 0.7, rgb(if i % 3 == 0 { 0x5c3c38 } else { 0x46302e }));
                im.set(x as i32 - 1, yy as i32 - 1, rgb(0x8a6860))
            }
            im.ell(C, GY - 4.0, rx * 0.5, 2.0, rb[3])
        }
    }
    for i in 0..5 {
        // bubbles going up through it
        let u = (p.t / TAU + i as f32 * 0.21).fract();
        let x = C + [-0.55, 0.4, -0.1, 0.62, -0.35][i] * rx;
        let yy = GY - 3.0 - u * ry * 1.3;
        let n = 1 + (i % 2) as i32;
        im.rect(x as i32, yy as i32, n, n, ra[4])
    }
    // the shine on the top of it
    im.ell(C - rx * 0.42, y - ry * 0.52, rx * 0.24, ry * 0.14, rb[4]);
    im.rect((C - rx * 0.66) as i32, (y - ry * 0.25) as i32, 2, 3, rb[4]);
    im.line((C + rx * 0.6) as i32, (y + ry * 0.55) as i32, (C + rx * 0.8) as i32, (y + ry * 0.2) as i32, ra[4]);
    let top = y - ry + 0.5;
    match id {
        "slime" => {
            // it has been lying still long enough for things to grow on it
            let s = (p.t + 0.5).sin() * 1.5;
            for (x, h, k) in [(-4.0, 5.0, 0.6), (1.0, 8.0, 1.0), (5.0, 4.0, 1.3)] {
                im.line((C + x) as i32, top as i32 + 2, (C + x + s * k) as i32, (top - h) as i32, rgb(0x4c8838))
            }
            im.ell(C + 1.0 + s - 2.4, top - 8.0, 2.6, 1.4, rgb(0x70c048));
            im.ell(C + 1.0 + s + 2.4, top - 7.0, 2.4, 1.3, rgb(0x98e068));
            im.ell(C - 4.0 + s * 0.6, top - 5.0, 2.8, 1.8, rgb(0xd86048));
            im.set((C - 5.0 + s * 0.6) as i32, top as i32 - 6, rgb(0xffe8d0));
            im.set((C - 3.0 + s * 0.6) as i32, top as i32 - 5, rgb(0xffe8d0));
            for (x, v) in [(-9.0, 3.0), (8.0, 2.5), (-7.0, 5.0)] {
                im.ell(C + x, top + v, 2.0, 1.1, rgb(0x489048))
            }
        }
        "tideslime" => {
            // a wave that is always about to break
            for i in 0..3 {
                let x = C - 6.0 + i as f32 * 6.0 + p.t.sin();
                im.ell(x, top + 1.0 - (i == 1) as i32 as f32 * 2.0, 3.6, 3.0, ra[3]);
                im.ell(x + 1.4, top + 1.2 - (i == 1) as i32 as f32 * 2.0, 2.0, 1.7, ra[1]);
                im.ell(x - 1.6, top - 1.4 - (i == 1) as i32 as f32 * 2.0, 2.0, 1.0, white())
            }
        }
        _ => {
            for (i, x) in [-6.0f32, -1.0, 4.5].into_iter().enumerate() {
                let h = [6.0, 10.0, 7.0][i] + (p.t * 2.0 + i as f32 * 2.0).sin() * 2.0 + p.wind * 4.0;
                let q = (p.t + i as f32).sin() * 1.5;
                im.poly(&[(C + x - 3.0, top + 3.0), (C + x + q, top - h), (C + x + 3.0, top + 3.0)], rgb(0xe85820));
                im.poly(&[(C + x - 1.6, top + 3.0), (C + x + q * 0.6, top - h * 0.55), (C + x + 1.6, top + 3.0)], rgb(0xffb838));
                im.rect((C + x) as i32, top as i32, 1, 3, rgb(0xfff0a8))
            }
        }
    }
    let ey = y - ry * 0.08 - p.wind;
    let (w, h) = if p.hurt > 0.0 || p.rest > 0.0 && p.t < 0.8 { (4, 1) } else { (3, 5) };
    for k in [-1.0f32, 1.0] {
        let x = C + k * 5.0;
        im.rect(x as i32 - 2, ey as i32 - 2, w + 1, h.max(2), dark());
        if h > 1 {
            im.rect(x as i32 - 1, ey as i32 - 2, 2, 2, white());
            im.set(x as i32, ey as i32 + 1, rb[3])
        }
        if p.wind > 0.2 || p.hit > 0.0 {
            im.line((x - k * 2.0) as i32, ey as i32 - 2, (x + k * 3.0) as i32, ey as i32 - 4, dark())
        }
    }
    let m = (1.0 + p.hit * 3.0 + p.wind) as i32;
    im.rect(C as i32 - 2 - p.hit as i32, ey as i32 + 5, 4 + p.hit as i32 * 2, m, dark());
    if m > 2 {
        im.rect(C as i32 - 1, ey as i32 + 4 + m, 3, 1, rgb(0xc85868))
    }
}

fn bat(im: &mut Img, id: &str, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    let ghost = id == "ghostbat";
    // folded back to dive, spread to draw up, and hanging when it's tired
    let flap =
        if p.hit > 0.0 { 0.55 + p.t.sin() * 0.12 } else { p.t.sin() * (1.0 - p.wind * 0.6) - p.wind * 0.75 + p.rest * 0.35 };
    let fold = p.hit * 0.3;
    let by = 26.0 - flap * 1.6 - p.wind * 2.0;
    for s in [-1.0f32, 1.0] {
        let sh = (C + s * 4.0, by - 2.0);
        let wr = (C + s * (12.0 - fold * 8.0), by - 8.0 + flap * 9.0);
        let tip = |x: f32, y: f32| (C + s * (x - fold * x * 0.5), by + y + flap * (x * 0.62) + fold * 6.0);
        let tips = [tip(22.5, -3.0), tip(21.0, 4.0), tip(16.5, 8.5), tip(10.5, 10.5), tip(5.0, 8.0)];
        let d = if s < 0.0 { 1 } else { 0 };
        im.poly(&[sh, wr, tips[0]], ra[1 + d]);
        for k in 0..4 {
            let (q, r) = (tips[k], tips[k + 1]);
            let dip = 0.7;
            let m = (((q.0 + r.0) / 2.0) * dip + wr.0 * (1.0 - dip), ((q.1 + r.1) / 2.0) * dip + wr.1 * (1.0 - dip));
            im.poly(&[wr, q, m, r], ra[if k % 2 == 1 { d } else { 1 + d }]);
            if k == 3 {
                im.poly(&[wr, m, r, sh], ra[d])
            }
            // veins
            let v = ((wr.0 + m.0) / 2.0, (wr.1 + m.1) / 2.0);
            im.line(v.0 as i32, v.1 as i32, m.0 as i32, m.1 as i32, ra[if k % 2 == 1 { 1 } else { 2 } + d]);
            if id == "cinderbat" {
                // the edges are still alight
                let g = [0xffe080, 0xff9840, 0xf06020][(k + (p.t * 2.0) as usize) % 3];
                im.line(q.0 as i32, q.1 as i32, m.0 as i32, m.1 as i32, rgb(g));
                im.line(m.0 as i32, m.1 as i32, r.0 as i32, r.1 as i32, rgb(g))
            }
        }
        for t in tips.iter().take(4) {
            im.line(wr.0 as i32, wr.1 as i32, t.0 as i32, t.1 as i32, rb[1 + d])
        }
        im.thick(sh.0, sh.1, wr.0, wr.1, 1.1, rb[1 + d]);
        im.line(wr.0 as i32, wr.1 as i32, (wr.0 + s * 1.0) as i32, wr.1 as i32 - 3, rgb(0xf0e8d8));
        if ghost {
            // holes that the light comes through
            for (x, y) in [(15.0, 2.0), (18.0, 0.0), (11.0, 5.0)] {
                let h = tip(x, y);
                im.rect(h.0 as i32, h.1 as i32, 2, 2, 0)
            }
        }
    }
    // feet tucked up, or reaching
    let reach = p.hit * 4.0;
    for s in [-1i32, 1] {
        im.line(24 + s * 2, by as i32 + 7, 24 + s * 3, (by + 10.0 + reach) as i32, ra[1]);
        for q in -1..2 {
            im.line(24 + s * 3, (by + 10.0 + reach) as i32, 24 + s * 3 + q, (by + 12.0 + reach) as i32, rgb(0xe8dcc8))
        }
    }
    let fur = |u: f32, v: f32, x: i32, y: i32| if hash(x, y / 2, 5) % 4 == 0 { -0.6 } else { 0.1 } - u * v * 0.2;
    orb(im, C, by + 3.0, 5.6, 7.0, a, fur);
    im.ell_with(C, by + 4.0, 3.4, 4.4, |_, _, x, y| if (x + y) % 3 == 0 { ra[4] } else { ra[3] });
    // a ruff
    for i in -3..4i32 {
        im.line(24 + i * 2, by as i32 - 2, 24 + i * 2 + i.signum(), by as i32 + 2 - i.abs(), ra[if i % 2 == 0 { 4 } else { 3 }])
    }
    let hy = by - 6.0 + p.rest * 2.0 + p.wind;
    for s in [-1.0f32, 1.0] {
        let lean = p.hit * 3.0;
        let (k, n) = (if s < 0.0 { 3 } else { 1 }, rgb(0xd89098));
        im.poly(&[(C + s * 1.5, hy - 3.0), (C + s * (7.5 + lean), hy - 13.0 + lean), (C + s * 7.0, hy)], ra[k]);
        im.poly(
            &[(C + s * 3.2, hy - 3.0), (C + s * (6.5 + lean), hy - 10.0 + lean), (C + s * 6.0, hy - 1.0)],
            if ghost { ra[2] } else { n },
        );
        im.line((C + s * 4.0) as i32, hy as i32 - 3, (C + s * 6.0) as i32, hy as i32 - 8, ra[1])
    }
    orb(im, C, hy, 6.8, 6.0, a, fur);
    for s in [-1.0f32, 1.0] {
        let g = if ghost {
            0xc8f4ff
        } else if id == "cinderbat" {
            0xffd050
        } else {
            0xf8d868
        };
        if p.hurt > 0.0 {
            im.rect((C + s * 3.2) as i32 - 2, hy as i32, 4, 1, dark())
        } else {
            eye(im, C + s * 3.2, hy, 3, 3, g, if p.wind + p.hit > 0.3 { s * -0.8 } else { 0.0 });
            if !ghost {
                im.set((C + s * 2.8) as i32, hy as i32, dark())
            }
        }
    }
    // a leaf for a nose, and a mouth under it
    im.poly(&[(C - 1.6, hy + 3.0), (C, hy), (C + 1.6, hy + 3.0)], rgb(0xb87880));
    let m = (1.0 + (p.wind + p.hit) * 3.0) as i32;
    im.rect(22, hy as i32 + 4, 5, m, rgb(0x401420));
    for x in [22, 26] {
        im.rect(x, hy as i32 + 4, 1, 2.min(m + 1), white())
    }
}

fn clod(im: &mut Img, id: &str, a: u32, b: u32, p: P) {
    use crate::props::stone;
    let (ra, rb) = (ramp(a), ramp(b));
    let deep = id == "deepclod";
    let step = p.t.sin();
    let sink = p.rest * 3.0 + p.wind * 2.5 + p.hurt * 2.0;
    let up = (p.t * 2.0).cos().abs() * 1.4 * (1.0 - p.rest) - sink;
    let lean = p.hit * 3.0;
    // feet, and the small stones that follow it about
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let lift = (step * s).max(0.0) * 3.0 * (1.0 - p.rest - p.wind).max(0.0);
        stone(im, C + s * 7.0, GY - 3.0 - lift, 5.4, 3.8, 4 + i as u32, a, 0.75);
        stone(im, C + s * 6.4, GY - 7.5 - lift * 0.5 - up * 0.3, 3.6, 3.2, 11 + i as u32, a, 0.65)
    }
    let by = 27.0 - up;
    // arms: up over its head before it throws itself at you
    let arm = |im: &mut Img, s: f32, front: bool| {
        let swing = step * s * 3.0 * (1.0 - p.wind).max(0.0);
        let (ex, ey) = (C + s * (15.0 - p.wind * 1.0), by + 1.0 - p.wind * 11.0 - p.hit * 4.0 + swing * 0.5);
        let (hx, hy) =
            (C + s * (16.5 - p.wind * 5.0 - p.hit * 2.0), by + 9.0 - p.wind * 25.0 - p.hit * 3.0 - swing + p.rest * 3.0);
        stone(im, ex, ey, 3.6, 4.0, 21, a, if front { 1.0 } else { 0.75 });
        stone(im, hx, hy.max(5.0), 5.0, 4.8, 7, a, if front { 1.1 } else { 0.85 });
        for q in -1..2 {
            im.rect((hx + q as f32 * 2.6) as i32, (hy.max(5.0) + 3.0) as i32, 1, 2, ra[0])
        }
    };
    arm(im, 1.0, false);
    stone(im, C + lean * 0.3, by, 13.4, 12.2, if deep { 12 } else { 5 }, a, 1.0);
    stone(im, C - 7.0, by - 7.5, 6.0, 4.6, 31, a, 1.15);
    stone(im, C + 7.5, by - 6.5, 5.6, 4.6, 37, a, 0.9);
    // cracks with something warm in them
    let hot = rb[if p.wind + p.hit > 0.3 { 4 } else { 2 }];
    for (x0, y0, x1, y1) in [(-10, 2, -6, 6), (-6, 6, -7, 9), (6, 7, 10, 4), (1, -11, 3, -7), (3, -7, 1, -5)] {
        im.line(24 + x0, by as i32 + y0, 24 + x1, by as i32 + y1, hot);
        im.line(24 + x0, by as i32 + y0 - 1, 24 + x1, by as i32 + y1 - 1, ra[0])
    }
    if deep {
        // crystals have had time to grow
        for (x, y, h, k) in [
            (-9.0f32, -11.0f32, 9.0f32, -0.3f32),
            (-4.5, -12.0, 12.0, -0.05),
            (6.0, -10.0, 10.0, 0.25),
            (10.5, -8.0, 6.0, 0.5),
            (-12.5, 4.0, 5.0, -0.8),
        ] {
            let (x, y) = (C + x, by + y);
            let t = (x + h * k, y - h);
            im.poly(&[(x - 2.2, y + 1.0), (t.0 - 0.6, t.1 + 2.0), t, (t.0 + 1.2, t.1 + 2.0), (x + 2.2, y + 1.0)], rb[2]);
            im.poly(&[(x - 2.2, y + 1.0), (t.0 - 0.6, t.1 + 2.0), t, (x - 0.2, y + 1.0)], rb[4]);
            im.line((x + 1.2) as i32, y as i32, t.0 as i32, t.1 as i32 + 2, rb[1])
        }
    } else {
        // moss, a fern and a snail that hasn't noticed
        for (x, y, n) in [(-9.0, -11.0, 3.6), (-4.0, -12.0, 3.0), (8.0, -10.5, 3.4), (-12.0, -3.0, 2.0)] {
            im.ell(C + x, by + y, n, 1.9, rgb(0x5c8040));
            im.ell(C + x - 0.8, by + y - 0.7, n * 0.6, 1.0, rgb(0x90b458))
        }
        for q in -2..3i32 {
            im.line(18, by as i32 - 12, 18 + q * 2 + step as i32, by as i32 - 17 + q.abs(), rgb(0x74a048))
        }
        im.ell(C + 8.0, by - 12.6, 2.2, 2.0, rgb(0xc88858));
        im.set(32, by as i32 - 13, rgb(0x7c4c30));
        im.rect(33, by as i32 - 12, 4, 1, rgb(0xe8d0a8));
        im.set(36, by as i32 - 13, rgb(0xe8d0a8))
    }
    for (x, y, n) in [(-10.5f32, 5.0f32, 2.2f32), (11.0, 1.0, 2.0), (4.0, 9.5, 1.7)] {
        stone(im, C + x, by + y, n, n, 9, b, 1.3)
    }
    arm(&mut *im, -1.0, true);
    // a brow like a shelf
    let ey = by - 1.0 + lean;
    for s in [-1.0f32, 1.0] {
        let x = C + s * 5.0;
        im.ell(x, ey, 3.6, 3.2, ra[0]);
        if p.hurt > 0.0 {
            im.line(x as i32 - 2, ey as i32 - 1, x as i32 + 1, ey as i32 + 1, rgb(0xffe070))
        } else {
            let h = if p.rest > 0.0 { 1.0 } else { 2.0 };
            im.ell(x, ey + 0.5, 2.0, h, rgb(0xf0a030));
            im.rect(x as i32 - 1, ey as i32, 2, h as i32, rgb(0xfff0a0))
        }
        im.thick(x - s * 3.6, ey - 2.0, x + s * 3.4, ey - 3.6, 1.2, ra[3]);
        im.line((x - s * 3.6) as i32, ey as i32 - 1, (x + s * 3.4) as i32, ey as i32 - 2, ra[0])
    }
    let m = 2.0 + p.wind * 2.0 + p.hit * 3.0 + p.rest;
    im.rect(19, ey as i32 + 6, 11, m as i32, dark());
    for (i, x) in (19..30).enumerate() {
        if i % 3 == 0 {
            im.rect(x, ey as i32 + 6, 2, 1, ra[4])
        } else if i % 3 == 1 && m > 3.0 {
            im.rect(x, ey as i32 + 5 + m as i32, 2, 1, ra[3])
        }
    }
}

fn crab(im: &mut Img, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    let s0 = p.t.sin();
    let low = p.wind * 2.0 + p.rest * 3.0 + p.hurt * 2.0;
    let by = 34.0 + low - (p.t * 2.0).sin().abs() * 0.8;
    // four legs a side, each with two joints
    for s in [-1.0f32, 1.0] {
        for i in 0..4 {
            let k = i as f32;
            let lift = ((p.t * 1.0 + k * PI / 2.0 + s).sin()).max(0.0) * 2.6 * (1.0 - p.rest);
            let knee = (C + s * (14.0 + k * 0.8), by - 1.0 - 2.5 + k * 1.3 - lift);
            let foot = (C + s * (18.5 - k * 1.8), GY - 0.5 - lift + k * 0.3);
            let d = if s < 0.0 { 2 } else { 1 };
            im.thick(C + s * 8.0, by + k * 0.8, knee.0, knee.1, 1.3, ra[d]);
            im.thick(knee.0, knee.1, foot.0, foot.1, 0.9, ra[d - 1 + (i % 2)]);
            im.set(knee.0 as i32, knee.1 as i32 - 1, ra[4]);
            im.rect(foot.0 as i32, foot.1 as i32 - 1, 1, 2, rgb(0x3c2020))
        }
    }
    // claws: low and wide as it comes, and snapping shut when it gets there
    for s in [-1.0f32, 1.0] {
        let big = if s < 0.0 { 1.15 } else { 0.92 };
        let (x, y) =
            (C + s * (16.0 + p.wind * 1.0 - p.hit * 5.0), by - 9.0 - p.wind * 9.0 + p.hit * 1.0 + s0 * s * 1.2 + p.rest * 7.0);
        let open = 1.4 + p.wind * 2.8 - p.hit * 1.2 + (s0 * s).max(0.0);
        im.thick(C + s * 9.0, by - 2.0, C + s * 14.5, by - 4.0 - p.wind * 4.0, 1.8, ra[1]);
        im.thick(C + s * 14.5, by - 4.0 - p.wind * 4.0, x, y + 2.0, 1.6, ra[2]);
        orb(im, x, y, 5.0 * big, 4.6 * big, a, |_, _, px, py| if hash(px, py, 4) % 9 == 0 { 0.8 } else { 0.0 });
        // the two halves of it, with teeth between
        im.poly(&[(x - s * 3.4, y - 2.0), (x - s * (2.0 + open), y - 9.0 * big), (x + s * 0.5, y - 3.0)], ra[3]);
        im.poly(&[(x + s * 0.4, y - 3.0), (x + s * (1.0 + open), y - 8.0 * big), (x + s * 4.4, y - 1.0)], ra[2]);
        for q in 0..3 {
            im.set((x - s * (1.4 + open * q as f32 * 0.25)) as i32, (y - 4.0 - q as f32 * 1.6) as i32, rb[4])
        }
    }
    // the shell, ridged, with limpets on it
    orb(im, C, by, 12.6, 8.2, a, |u, v, x, y| {
        let ridge = ((u * 7.0).sin() * 0.35) * (1.0 - v.abs());
        ridge + if v > 0.35 { -0.8 } else { 0.0 } + if hash(x / 2, y / 2, 11) % 13 == 0 { 0.9 } else { 0.0 }
    });
    for i in -5..6i32 {
        // spines along the front edge of it
        im.rect(24 + i * 2, by as i32 + 3 - i * i / 9, 1, 2, ra[if i % 2 == 0 { 4 } else { 0 }])
    }
    for (x, y) in [(-8.0f32, -3.0f32), (-5.5, -5.0), (8.5, -2.5)] {
        im.ell(C + x, by + y, 1.9, 1.6, rgb(0xd8d0c0));
        im.set((C + x) as i32, (by + y) as i32, rgb(0x5c5048))
    }
    // somebody's lantern, grown into its back
    let g = 0.75 + (p.t * 2.0).sin() * 0.25 + p.wind * 0.4;
    let ly = by - 11.0;
    im.rect(19, ly as i32 + 5, 11, 2, rgb(0x5a4430));
    im.rect(20, ly as i32 - 4, 9, 9, rgb(0x6c4c28));
    im.rect(21, ly as i32 - 3, 7, 8, rgb(0xf0a838));
    im.ell(C, ly + 1.0, 2.6 + g, 3.0 + g, rgb(0xffdc78));
    im.ell(C, ly + 1.5, 1.6, 2.2, rgb(0xfffae0));
    im.rect(24, ly as i32 - 4, 1, 9, rgb(0x8a6434));
    im.poly(&[(C - 6.5, ly - 3.5), (C - 2.0, ly - 8.0), (C + 2.5, ly - 8.0), (C + 7.0, ly - 3.5)], rgb(0x7c5830));
    im.line(18, ly as i32 - 4, 30, ly as i32 - 4, rgb(0xb88848));
    im.line(22, ly as i32 - 10, 26, ly as i32 - 10, rgb(0xb88848));
    im.set(21, ly as i32 - 9, rgb(0xb88848));
    im.set(27, ly as i32 - 9, rgb(0xb88848));
    // weed hanging from it
    for (x, n) in [(-7, 7), (7, 5)] {
        for j in 0..n {
            im.set(
                24 + x + ((p.t + j as f32 * 0.8).sin() * 1.2) as i32,
                ly as i32 + 3 + j,
                rgb(if j % 2 == 0 { 0x5c7c40 } else { 0x7ca050 }),
            )
        }
    }
    for s in [-1.0f32, 1.0] {
        let (x, y) = (C + s * 4.5 + s0 * 0.6, by - 1.0 - p.wind * 2.0 + p.rest * 2.0);
        im.line((C + s * 3.5) as i32, by as i32 + 3, x as i32, y as i32, ra[3]);
        im.ell(x, y, 2.3, 2.3, white());
        im.rect(x as i32, y as i32, 1, 2, dark());
        if p.hurt > 0.0 || p.rest > 0.0 {
            im.rect(x as i32 - 2, y as i32 - 2, 5, 2, ra[2])
        } else if p.wind + p.hit > 0.3 {
            im.line((x - s * 2.0) as i32, y as i32 - 1, (x + s * 2.0) as i32, y as i32 - 3, ra[0])
        }
    }
    // mouthparts, always busy
    for q in -2..3i32 {
        im.rect(24 + q * 2, by as i32 + 6, 1, 2 + ((p.t * 2.0 + q as f32).sin() > 0.0) as i32, rb[if q % 2 == 0 { 3 } else { 1 }])
    }
}

fn jelly(im: &mut Img, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    // it opens like an umbrella and shuts again
    let beat = p.t.sin() * 0.5 + 0.5;
    let puff = beat * (1.0 - p.wind) - p.wind * 0.6 + p.hit * 0.9 - p.rest * 0.3;
    let (rx, ry) = (13.0 + puff * 2.2, 12.5 - puff * 1.8);
    let y = 18.0 - puff * 1.5 + p.rest * 2.0;
    // fine stinging threads, and four thick frilled arms in front of them
    for i in 0..9 {
        let x0 = C - rx * 0.85 + i as f32 * rx * 0.21;
        let n = 17 + (i * 5 % 7);
        for j in 0..n {
            let v = j as f32;
            let x = x0 + (p.t + v * 0.28 + i as f32).sin() * (v * 0.16) + (x0 - C) * v * 0.012 * (1.0 + p.hit * 2.0);
            im.set(x as i32, (y + 2.0 + v) as i32, if (j + i) % 4 == 0 { rb[4] } else { ra[1] })
        }
    }
    for i in 0..4 {
        let x0 = C - 6.0 + i as f32 * 4.0;
        for j in 0..15 {
            let v = j as f32;
            let w = (2.4 - v * 0.13).max(0.7);
            let x = x0 + (p.t + v * 0.4 + i as f32 * 1.4).sin() * (v * 0.2);
            im.ell(x, y + 2.0 + v * 1.25, w, 1.2, ra[if j % 2 == 0 { 3 } else { 2 }]);
            im.set((x + w) as i32, (y + 2.0 + v * 1.25) as i32, rb[4])
        }
    }
    im.ell_with(C, y, rx, ry, |u, v, px, py| {
        if v > 0.28 + (u * 11.0 + p.t).sin() * 0.06 {
            return 0;
        }
        let r = u * u + v * v;
        let rib = (u * 8.5).sin().abs() < 0.22 && r > 0.25;
        let l = 0.35 - u * 0.5 - v * 0.7 + if r > 0.78 { 0.9 } else { 0.0 } - if rib { 0.5 } else { 0.0 };
        tone(rgb(a), ((l + (bayer(px, py) - 0.5) * 0.4) * 1.6).round() / 1.6)
    });
    // what it is thinking with, and it lights up first
    let g = (p.wind + p.hit).min(1.0);
    for (x, yy) in [(-4.2f32, -3.0f32), (4.2, -3.0), (-3.4, 1.0), (3.4, 1.0)] {
        im.ell(C + x, y + yy - 2.5, 3.0, 2.2, mix(ra[4], rb[3], 0.4 + g * 0.6));
        im.ell(C + x, y + yy - 2.5, 1.5, 1.0, if g > 0.4 { white() } else { ra[1] })
    }
    // the frill round its edge
    for i in 0..15 {
        let u = (i as f32 - 7.0) / 7.2;
        let x = C + u * rx;
        let yy = y + ry * 0.3 + (p.t * 2.0 + i as f32 * 1.7).sin() * 0.9;
        im.ell(x, yy, 1.7, 1.9, rb[if i % 2 == 0 { 3 } else { 2 }]);
        im.set(x as i32, yy as i32 + 1, rb[4])
    }
    im.ell(C - rx * 0.45, y - ry * 0.6, 3.4, 1.5, white());
    im.rect((C - rx * 0.72) as i32, (y - ry * 0.3) as i32, 2, 3, rb[4]);
    for s in [-1.0f32, 1.0] {
        let x = C + s * 4.6;
        let yy = y + 1.0;
        if p.hurt > 0.0 || p.rest > 0.0 {
            im.rect(x as i32 - 2, yy as i32, 4, 1, dark())
        } else {
            im.rect(x as i32 - 1, yy as i32 - 2, 3, 4, dark());
            im.set(x as i32 - 1, yy as i32 - 2, white())
        }
    }
    im.rect(23, y as i32 + 2, 3, 1 + (g * 2.0) as i32, dark())
}

fn sporeling(im: &mut Img, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    let stalk = 0xecdcbe;
    let rs = ramp(stalk);
    let s0 = p.t.sin();
    let sq = p.wind * 4.0 - p.hit * 2.5 + p.rest * 2.0 + p.hurt * 2.0 + (p.t * 2.0).sin() * 0.5;
    // feet of root
    for s in [-1.0f32, 1.0] {
        let lift = (s0 * s).max(0.0) * 2.5 * (1.0 - p.wind - p.rest).max(0.0);
        im.thick(C + s * 4.0, GY - 6.0, C + s * 5.0, GY - 2.0 - lift, 2.6, rs[1]);
        for q in -1..2 {
            im.thick(C + s * 5.0, GY - 2.0 - lift, C + s * 5.0 + q as f32 * 3.0, GY - lift, 0.9, rs[if q == 0 { 2 } else { 1 }])
        }
    }
    let by = GY - 12.0 + sq * 0.5;
    orb(
        im,
        C,
        by,
        7.6 + sq * 0.3,
        8.6 - sq * 0.3,
        stalk,
        |u, _, x, y| if (x * 2 + y / 5) % 5 == 0 { -0.5 } else { 0.0 } - u * 0.2,
    );
    // arms with nothing much at the end of them
    for s in [-1.0f32, 1.0] {
        let up = p.wind * 7.0 + p.hit * 9.0;
        let hand = (C + s * (12.0 + p.hit * 2.0), by + 3.0 - up + s0 * s * 2.0 + p.rest * 3.0);
        im.thick(C + s * 6.0, by - 1.0, C + s * 10.0, by + 1.0 - up * 0.4, 1.6, rs[if s < 0.0 { 3 } else { 1 }]);
        im.thick(C + s * 10.0, by + 1.0 - up * 0.4, hand.0, hand.1, 1.3, rs[if s < 0.0 { 3 } else { 1 }]);
        im.ell(hand.0, hand.1, 1.9, 1.7, rs[2])
    }
    // a ragged collar, where the cap was joined to it once
    for i in -7..8i32 {
        im.rect(24 + i, by as i32 - 5, 1, 2 + (hash(i, 2, 9) % 3) as i32, rs[if i % 2 == 0 { 4 } else { 3 }])
    }
    let cy = by - 7.0 + sq * 0.4;
    let (rx, ry) = (17.0 + sq * 0.5, 14.5 - sq * 0.6 + p.hit * 1.5);
    // gills
    im.ell_with(C, cy + 0.5, rx * 0.94, 4.2, |u, v, x, _| {
        if (x + (u * 4.0) as i32) % 2 == 0 {
            rs[1]
        } else if v < 0.0 {
            rs[0]
        } else {
            rs[3]
        }
    });
    im.ell_with(C, cy, rx, ry, |u, v, px, py| {
        let edge = 0.07 + (u * 9.0).sin() * 0.05 - u * u * 0.05;
        if v > edge {
            return 0;
        }
        let l = 0.7 - u * 0.9 - v * 0.5 - (u * u + v * v) * 0.9 + if v > edge - 0.1 { -0.9 } else { 0.0 };
        tone(rgb(a), (((l + (bayer(px, py) - 0.5) * 0.4) * 1.6).round() / 1.6).clamp(-2.0, 1.8))
    });
    // warts, each with its own light and shade
    for (x, y, n) in [
        (-9.0f32, -5.0f32, 2.6f32),
        (-2.5, -9.5, 3.2),
        (6.0, -7.0, 2.7),
        (11.5, -2.5, 1.9),
        (1.5, -4.0, 1.9),
        (-13.5, -1.5, 1.5),
        (-5.0, -2.0, 1.3),
    ] {
        im.ell(C + x + 0.6, cy + y + 0.7, n, n * 0.75, ra[0]);
        im.ell(C + x, cy + y, n, n * 0.75, rb[2]);
        im.ell(C + x - 0.5, cy + y - 0.5, n * 0.55, n * 0.4, rb[4])
    }
    // a small one growing on it, and a beetle
    im.rect(35, cy as i32 - 9, 1, 4, rs[3]);
    im.ell(35.5, cy - 9.5, 2.6, 1.7, ra[3]);
    im.ell(C - 8.0, cy - 10.0, 1.6, 1.2, rgb(0x2c4038));
    im.set(15, cy as i32 - 11, rgb(0x70b090));
    // spores come out of it when it lets go
    let n = 4.0 + p.wind * 4.0 + p.hit * 14.0;
    for i in 0..n as i32 {
        let u = (p.t / TAU + i as f32 * 0.137).fract();
        let x = C + ((i * 37 % 40) as f32 - 20.0) * (0.7 + u * 0.4);
        im.set(x as i32, (cy - 4.0 - u * (8.0 + p.hit * 8.0) + (i % 5) as f32) as i32, rb[if i % 2 == 0 { 4 } else { 3 }])
    }
    for s in [-1.0f32, 1.0] {
        let (x, y) = (C + s * 3.4, by - 0.5);
        if p.hurt > 0.0 || p.rest > 0.0 && p.t < 1.0 {
            im.rect(x as i32 - 1, y as i32 + 1, 3, 1, dark())
        } else {
            im.rect(x as i32 - 1, y as i32 - 1, 3, 4, dark());
            im.rect(x as i32 - 1, y as i32 - 1, 1, 2, white())
        }
        im.ell(x + s * 1.6, y + 4.0, 1.4, 0.9, rgb(0xe8a088))
    }
    let m = (p.wind * 2.0 + p.hit * 3.0) as i32 + 1;
    im.rect(23, by as i32 + 4, 3, m, rgb(0x5c2c30))
}

fn rootling(im: &mut Img, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    let s0 = p.t.sin();
    let low = p.wind * 3.0 + p.rest * 3.5 + p.hurt * 2.0 - p.hit * 1.0;
    let by = 28.0 + low - (p.t * 2.0).cos().abs() * 0.8;
    // six roots to walk on
    for i in 0..6 {
        let k = i as f32 - 2.5;
        let lift = (p.t + i as f32 * PI / 1.5).sin().max(0.0) * 3.0 * (1.0 - p.wind - p.rest).max(0.0);
        let knee = (C + k * 4.6, by + 11.0 - lift * 0.5);
        let foot = (C + k * 6.0 + k.signum() * 1.5, GY - 0.5 - lift);
        let c = ra[1 + (i % 2)];
        im.thick(C + k * 2.0, by + 6.0, knee.0, knee.1, 1.9, c);
        im.thick(knee.0, knee.1, foot.0, foot.1, 1.1, c);
        im.line(foot.0 as i32, foot.1 as i32, (foot.0 + k.signum() * 3.0) as i32, foot.1 as i32 + 1, ra[1])
    }
    // arms of root, plaited, with fingers of briar
    for s in [-1.0f32, 1.0] {
        let e = (C + s * (13.0 - p.hit * 1.0), by - 1.0 - p.wind * 7.0 - p.hit * 2.0 + s0 * s * 1.5 + p.rest * 3.0);
        let h =
            (C + s * (16.0 - p.wind * 1.5 + p.hit * 1.0), by + 5.0 - p.wind * 18.0 - p.hit * 7.0 - s0 * s * 3.0 + p.rest * 3.0);
        let c = if s < 0.0 { 3 } else { 1 };
        im.thick(C + s * 7.0, by - 1.0, e.0, e.1, 2.4, ra[c - (c == 3) as usize]);
        im.thick(e.0, e.1, h.0, h.1, 1.8, ra[c - (c == 3) as usize]);
        im.line((C + s * 7.0) as i32, by as i32 - 2, e.0 as i32, e.1 as i32 - 1, ra[c]);
        im.line(e.0 as i32, e.1 as i32, h.0 as i32, h.1 as i32, ra[c]);
        for q in 0..4 {
            let v = (q as f32 - 1.5) * 0.5 + PI / 2.0 - s * (p.wind + p.hit) * 1.6;
            im.thick(h.0, h.1, h.0 + v.cos() * 5.5, h.1 + v.sin() * 5.0, 0.6, ra[if q % 2 == 0 { 3 } else { 1 }])
        }
        im.ell(e.0 + s, e.1 - 2.0, 1.8, 1.1, rb[3])
    }
    // the body is a knot, with the grain going round it
    orb(im, C, by, 10.4, 11.0, a, |u, v, x, y| {
        let g = ((v * 6.0 + (u * 3.0).sin() * 1.6 + u * 2.0) * 2.2).sin();
        (if g > 0.55 {
            -0.9
        } else if g < -0.7 {
            0.5
        } else {
            0.0
        }) + if hash(x / 2, y, 3) % 11 == 0 { -0.5 } else { 0.0 }
    });
    for (x0, y0, x1, y1) in [(-9, -3, -4, -8), (-7, 7, 0, 10), (4, -9, 9, -2), (3, 9, 8, 5)] {
        im.thick(C + x0 as f32, by + y0 as f32, C + x1 as f32, by + y1 as f32, 1.0, ra[3]);
        im.line(24 + x0, by as i32 + y0 + 1, 24 + x1, by as i32 + y1 + 1, ra[0])
    }
    for (x, y, n) in [(-8.0, 2.0, 2.4), (7.5, 6.5, 2.0)] {
        im.ell(C + x, by + y, n, 1.5, rgb(0x6c9048));
        im.ell(C + x - 0.5, by + y - 0.5, n * 0.5, 0.8, rb[4])
    }
    // leaves that stand up when it is angry
    let ang = (p.wind + p.hit).min(1.0);
    for i in 0..9 {
        let k = i as f32 - 4.0;
        let v = -PI / 2.0 + k * (0.3 - ang * 0.07) + (p.t + i as f32).sin() * 0.06;
        let l = 11.0 + (i % 3) as f32 * 2.5 + ang * 3.0 - p.rest * 2.0;
        let (x0, y0) = (C + k * 1.6, by - 9.0 + k.abs() * 0.4);
        let droop = p.rest * k.abs() * 1.2;
        for j in 0..=10 {
            let u = j as f32 / 10.0;
            let w = (u * PI).sin() * 2.3 + 0.3;
            let (x, y) = (x0 + v.cos() * l * u, y0 + v.sin() * l * u + droop * u * u);
            im.ell(x, y, w, w * 0.8, rb[if i % 2 == 0 { 2 } else { 1 } + (k < 0.0) as usize])
        }
        im.line(x0 as i32, y0 as i32, (x0 + v.cos() * l * 0.9) as i32, (y0 + v.sin() * l * 0.9 + droop) as i32, rb[4])
    }
    // one flower
    let fl = (C + 7.0, by - 12.0);
    for i in 0..5 {
        let v = i as f32 / 5.0 * TAU;
        im.ell(fl.0 + v.cos() * 2.2, fl.1 + v.sin() * 2.0, 1.4, 1.3, rgb(0xf0d0d8))
    }
    im.ell(fl.0, fl.1, 1.2, 1.1, rgb(0xf0b840));
    for s in [-1.0f32, 1.0] {
        let (x, y) = (C + s * 4.2, by - 1.0);
        im.ell(x, y, 3.0, 2.8, ra[0]);
        if p.hurt > 0.0 {
            im.rect(x as i32 - 2, y as i32, 4, 1, rgb(0xffb040))
        } else {
            let r = 1.3 + ang * 0.7 - p.rest * 0.4;
            im.ell(x, y, r, r, rgb(0xff9830));
            im.set(x as i32, y as i32, rgb(0xfff0b0))
        }
        im.line((x - s * 3.0) as i32, y as i32 - 1, (x + s * 3.0) as i32, y as i32 - 4, ra[1])
    }
    // a mouth that is only a split in the wood, until it opens
    let m = 1.0 + ang * 4.0 + p.rest;
    for i in -4..5i32 {
        let h = (m * (1.0 - (i as f32 / 5.0).powi(2))).max(1.0) as i32;
        im.rect(24 + i, by as i32 + 5 - h / 3, 1, h, dark());
        if i % 2 == 0 && m > 2.0 {
            im.set(24 + i, by as i32 + 5 - h / 3, rgb(0xe8d8a8));
            im.set(24 + i, by as i32 + 4 - h / 3 + h, rgb(0xe8d8a8))
        }
    }
}

fn ember(im: &mut Img, p: P) {
    let hot = [0x7c241cu32, 0xb83820, 0xe06028, 0xf49438, 0xf8c858, 0xfff4b8];
    let big = 1.0 + p.hit * 0.15 + p.wind * 0.1 - p.rest * 0.16 - p.hurt * 0.1;
    let tall = 0.92 + p.hit * 0.1 - p.wind * 0.3 - p.rest * 0.3;
    let y0 = 32.5;
    let lick = |x: f32, k: f32| -> f32 {
        let v = [
            (24.0f32, 21.0f32, 5.0f32, 0.0f32),
            (16.5, 12.0, 3.6, 2.0),
            (31.5, 14.0, 3.6, 4.0),
            (20.0, 16.0, 3.0, 1.1),
            (28.0, 17.0, 3.0, 5.2),
        ];
        v.iter()
            .map(|(c, h, w, q)| {
                (h * tall + (p.t * 2.0 + q).sin() * 2.2)
                    * k
                    * (1.0 - (x - c - (p.t + q).cos() * 1.2).abs() / (w * (0.6 + k * 0.5))).max(0.0)
            })
            .fold(0.0, f32::max)
    };
    // one flame inside another, each hotter
    for (i, k) in [1.0f32, 0.84, 0.66, 0.46].into_iter().enumerate() {
        let r = 13.5 * k * big;
        for x in (24.0 - r) as i32..=(24.0 + r) as i32 {
            let q = (x as f32 + 0.5 - 24.0) / r;
            if q.abs() >= 1.0 {
                continue;
            }
            let base = (1.0 - q * q).sqrt();
            let top = y0 + (i as f32) * 1.6 - base * r * 0.72 - lick(x as f32 + 0.5, k) * k;
            let bot = y0 + (i as f32) * 1.0 + base * r * 0.82;
            for y in top as i32..bot as i32 {
                im.set(x, y, rgb(hot[i + 1 + (bayer(x, y) > 0.86) as usize]))
            }
        }
    }
    im.ell(C, y0 + 4.0, 4.6 * big, 3.2, rgb(hot[5]));
    // coals in the bottom of it
    for (x, y, n) in [(-8.0, 9.0, 2.4), (-3.0, 11.0, 2.8), (3.5, 10.6, 2.6), (8.0, 8.4, 2.2)] {
        im.ell(C + x, y0 + y, n, n * 0.8, rgb(0x3c2420));
        im.ell(C + x - 0.5, y0 + y - 0.6, n * 0.6, n * 0.4, rgb(0x6c4438));
        if (p.t * 2.0 + x).sin() > 0.0 {
            im.set((C + x) as i32, (y0 + y) as i32, rgb(0xff8c38))
        }
    }
    // sparks, going up, or gathered in
    for i in 0..9 {
        let u = (p.t / TAU + i as f32 * 0.113).fract();
        let u = if p.wind > 0.0 { 1.0 - u } else { u };
        let x = C + ((i * 29 % 34) as f32 - 17.0) * (0.5 + u * 0.6);
        let y = y0 - 2.0 - u * 26.0;
        let n = if u < 0.4 { 2 } else { 1 };
        im.rect(x as i32, y as i32, n, n, rgb(hot[3 + i as usize % 3]))
    }
    for s in [-1.0f32, 1.0] {
        let (x, y) = (C + s * 4.6, y0 - 0.5);
        if p.hurt > 0.0 || p.rest > 0.0 && p.t < 1.2 {
            im.rect(x as i32 - 2, y as i32 + 1, 4, 1, dark())
        } else {
            im.ell(x, y, 2.3, 3.2, dark());
            im.rect(x as i32 - 1, y as i32 - 2, 2, 2, white());
            im.set(x as i32, y as i32 + 1, rgb(0xf07830));
            if p.wind + p.hit > 0.3 {
                im.line((x - s * 3.0) as i32, y as i32 - 2, (x + s * 3.0) as i32, y as i32 - 4, rgb(hot[0]))
            }
        }
    }
    let m = p.wind * 3.0 + p.hit * 4.0;
    im.ell(C, y0 + 5.0, 1.8 + m * 0.4, 0.8 + m * 0.5, rgb(0x4c1414));
    if m > 2.0 {
        im.ell(C, y0 + 5.5, 1.2, 1.2, rgb(hot[4]))
    }
}

fn bonelamp(im: &mut Img, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    let s0 = p.t.sin();
    let low = p.rest * 4.0 + p.wind * 2.0 + p.hurt * 2.0;
    let lean = p.hit * 4.0 - p.wind * 2.0;
    let hip = (C - 2.0 - lean * 0.3, 33.0 + low);
    let sh = (C - 3.0 + lean, 21.0 + low * 1.3 + (p.t * 2.0).sin() * 0.6);
    // the back of an old keeper's coat
    for x in -11..12i32 {
        let hem = hip.1 + 6.0 + (hash(x / 2, 4, 3) % 6) as f32 + (p.t + x as f32 * 0.5).sin() * 1.3;
        for y in sh.1 as i32 + (x * x / 22)..hem as i32 {
            let u = (y as f32 - sh.1) / 20.0;
            let w = 8.0 + u * 4.0;
            if (x as f32).abs() > w {
                continue;
            }
            let k = -0.9 + if x.rem_euclid(4) == 0 { -0.7 } else { 0.0 } - u * 0.5;
            im.set((sh.0 + (hip.0 - sh.0) * u) as i32 + x, y, tone(rgb(0x46586a), k))
        }
    }
    for s in [-1.0f32, 1.0] {
        let go = s0 * s * (1.0 - p.wind - p.rest).max(0.0);
        let knee = (hip.0 + s * 3.5 + s * low * 0.5, hip.1 + 5.5 - low * 0.3 - go.max(0.0) * 1.5);
        let foot = (C - 2.0 + s * 4.5 + lean * s * 0.6, GY - 1.0 - go.max(0.0) * 3.0);
        let d = if s < 0.0 { 3 } else { 1 };
        im.thick(hip.0 + s * 2.5, hip.1, knee.0, knee.1, 1.0, ra[d]);
        im.thick(knee.0, knee.1, foot.0, foot.1, 0.9, ra[d]);
        im.ell(knee.0, knee.1, 1.6, 1.4, ra[d + 1]);
        // boots, both left ones
        im.rect(foot.0 as i32 - 2, foot.1 as i32 - 3, 4, 4, rgb(0x54402e));
        im.rect(foot.0 as i32 - 3, foot.1 as i32, 6, 2, rgb(0x3c2c22));
        im.set(foot.0 as i32 - 1, foot.1 as i32 - 2, rgb(0x907050))
    }
    // spine, hips and ribs, one behind another
    for i in 0..7 {
        let u = i as f32 / 6.0;
        let (x, y) = (sh.0 + (hip.0 - sh.0) * u, sh.1 + (hip.1 - sh.1) * u);
        im.rect(x as i32 - 1, y as i32, 3, 1, ra[if i % 2 == 0 { 3 } else { 1 }])
    }
    im.ell(hip.0, hip.1, 4.8, 2.4, ra[2]);
    im.ell(hip.0 - 1.0, hip.1 - 0.6, 3.0, 1.2, ra[3]);
    im.rect(hip.0 as i32 - 1, hip.1 as i32, 1, 2, dark());
    im.rect(hip.0 as i32 + 2, hip.1 as i32, 1, 2, dark());
    for i in 0..4 {
        let y = sh.1 + 2.0 + i as f32 * 2.3;
        let w = [6.5, 7.0, 6.2, 4.6][i];
        let x = sh.0 + (hip.0 - sh.0) * (i as f32 * 0.17);
        for s in [-1.0f32, 1.0] {
            for j in 1..w as i32 {
                let v = j as f32 / w;
                im.set((x + s * j as f32) as i32, (y + v * v * 2.2) as i32, ra[if s < 0.0 { 4 } else { 2 }]);
            }
            im.rect((x + s * w) as i32, (y + 2.0) as i32, 1, 1, ra[1])
        }
    }
    im.rect(sh.0 as i32, sh.1 as i32 + 1, 1, 9, ra[4]);
    // what is left of the coat in front, with a button on it
    for (s, n) in [(-1.0f32, 13), (1.0, 10)] {
        for y in 0..n {
            let x = sh.0 + s * (8.5 - y as f32 * 0.12);
            im.rect(
                x as i32 - 1,
                sh.1 as i32 + y,
                3,
                1,
                tone(rgb(0x46586a), if s < 0.0 { 0.7 } else { -0.2 } - (y % 4 == 3) as i32 as f32 * 0.5),
            )
        }
    }
    im.rect((sh.0 - 8.0) as i32, sh.1 as i32 + 5, 1, 1, rgb(0xe8c060));
    im.rect((sh.0 - 8.0) as i32, sh.1 as i32 + 9, 1, 1, rgb(0xe8c060));
    // the free hand, for catching hold
    let h = (sh.0 - 13.0 + p.hit * 2.0 + p.wind, sh.1 + 10.0 - p.wind * 12.0 - p.hit * 5.0 + s0 * 1.5);
    let e = (sh.0 - 12.0, sh.1 + 4.0 - p.wind * 2.0);
    im.ell(sh.0 - 8.0, sh.1 + 0.5, 2.3, 1.9, ra[3]);
    im.thick(sh.0 - 8.0, sh.1 + 1.0, e.0, e.1, 0.9, ra[3]);
    im.thick(e.0, e.1, h.0, h.1, 0.8, ra[3]);
    for q in -1..2 {
        im.line(
            h.0 as i32,
            h.1 as i32,
            (h.0 + q as f32 * 2.0 - 1.0) as i32,
            (h.1 + if p.wind > 0.3 { -4.0 } else { 4.0 }) as i32,
            ra[4],
        )
    }
    // and the one with the lamp, that it swings at you
    let l = (sh.0 + 12.0 + p.hit * 2.0 - p.wind * 2.0, sh.1 + 6.0 - p.wind * 13.0 + p.hit * 1.0 - s0 + p.rest * 1.0);
    im.ell(sh.0 + 8.0, sh.1 + 0.5, 2.2, 1.9, ra[1]);
    im.thick(sh.0 + 8.0, sh.1 + 1.0, sh.0 + 11.5, sh.1 + 4.0 - p.wind * 4.0, 0.9, ra[1]);
    im.thick(sh.0 + 11.5, sh.1 + 4.0 - p.wind * 4.0, l.0, l.1, 0.8, ra[2]);
    let (lx, ly) = (l.0 + (p.t + 1.0).sin() * 0.8, l.1 + 2.0);
    im.line(l.0 as i32 - 2, ly as i32, l.0 as i32 + 2, ly as i32, rgb(0x3c4448));
    im.poly(&[(lx - 4.0, ly + 3.0), (lx, ly - 0.5), (lx + 4.0, ly + 3.0)], rgb(0x4c585c));
    im.rect(lx as i32 - 3, ly as i32 + 3, 7, 8, rgb(0x2c3438));
    im.rect(lx as i32 - 2, ly as i32 + 4, 5, 6, rb[2]);
    im.ell(lx + 0.5, ly + 7.0, 1.9, 2.6 + (p.t * 2.0).sin() * 0.5, rb[4]);
    im.rect(lx as i32, ly as i32 + 6, 1, 2, white());
    im.rect(lx as i32 - 3, ly as i32 + 10, 7, 2, rgb(0x4c585c));
    // the skull, with the jaw hung loosely, and the cap that it was given with the job
    let hd = (sh.0 + lean * 0.3, sh.1 - 8.0 + p.rest * 2.5 + p.hurt);
    let jaw = 1.0 + (p.wind + p.hit) * 3.0 + p.rest * 1.5;
    im.rect(hd.0 as i32 - 1, hd.1 as i32 + 5, 3, 4, ra[1]);
    im.poly(
        &[(hd.0 - 4.0, hd.1 + 4.0), (hd.0 + 4.0, hd.1 + 4.0), (hd.0 + 3.0, hd.1 + 6.0 + jaw), (hd.0 - 3.0, hd.1 + 6.0 + jaw)],
        ra[1],
    );
    im.rect(hd.0 as i32 - 3, hd.1 as i32 + 5, 7, jaw as i32, dark());
    orb(im, hd.0, hd.1, 7.6, 6.8, a, |u, v, _, _| if u > 0.3 && v > 0.2 { -0.6 } else { 0.3 });
    im.rect(hd.0 as i32 - 4, hd.1 as i32 + 4, 9, 2, ra[3]);
    for q in -3..5i32 {
        im.rect(hd.0 as i32 + q, hd.1 as i32 + 5, 1, 1, if q % 2 == 0 { dark() } else { ra[4] });
        if jaw > 2.0 && q % 2 != 0 && q.abs() < 4 {
            im.set(hd.0 as i32 + q, hd.1 as i32 + 4 + jaw as i32, ra[3])
        }
    }
    for s in [-1.0f32, 1.0] {
        let (x, y) = (hd.0 + s * 3.2, hd.1 + 0.5);
        im.ell(x, y, 2.4, 2.5, dark());
        if p.hurt < 0.5 {
            let n = if p.wind + p.hit > 0.3 { 2 } else { 1 };
            im.rect(x as i32, y as i32, n, n, rb[4]);
            im.set(x as i32, y as i32 + 1, rb[2])
        }
    }
    im.rect(hd.0 as i32, hd.1 as i32 + 3, 1, 2, dark());
    im.line(hd.0 as i32 + 3, hd.1 as i32 - 6, hd.0 as i32 + 5, hd.1 as i32 - 2, ra[0]);
    im.ell(hd.0, hd.1 - 5.0, 7.6, 3.4, rgb(0x34485c));
    im.ell(hd.0 - 1.5, hd.1 - 6.2, 4.8, 1.6, rgb(0x54708a));
    im.rect(hd.0 as i32 - 8, hd.1 as i32 - 4, 16, 2, rgb(0x1e2a38));
    im.rect(hd.0 as i32 - 1, hd.1 as i32 - 6, 3, 2, rgb(0xe8c060))
}

/// A hood with a hem that never settles: how wide it is at each height, and what it is made of.
#[allow(clippy::too_many_arguments)]
fn cloak(im: &mut Img, x0: f32, top: f32, neck: f32, hem: f32, head: f32, wide: f32, a: u32, p: P, seed: u32) {
    for y in top as i32..im.h {
        let v = y as f32;
        let half = if v < neck {
            head * (1.0 - ((neck - v) / (neck - top)).powi(2)).max(0.0).sqrt()
        } else {
            head * 0.86 + (wide - head * 0.86) * ((v - neck) / (hem - neck)).powf(0.75)
        };
        let k = ((v - neck) / (hem - neck)).max(0.0);
        let sway = (p.t + k * 3.4).sin() * k * head * 0.28 - p.hit * k * 3.0;
        for x in 0..im.w {
            let u = (x as f32 + 0.5 - x0 - sway) / half.max(0.1);
            if u.abs() > 1.0 {
                continue;
            }
            // tongues of it, torn
            let n = (u * 6.0 + 7.0) as i32;
            let end = hem - (hash(n, 2, seed) % 9) as f32 * 0.8 + (p.t * 2.0 + n as f32 * 1.9).sin() * 1.6
                - (((u * 6.0 + 7.0).fract() - 0.5).abs() * 9.0) * (hem - neck) / 28.0;
            if v > end {
                continue;
            }
            let fold = (u * 8.0 + (v * 0.13 + p.t * 0.5).sin() * 1.3).sin();
            let weave = if hash(x, y / 3, seed) % 17 == 0 { -0.5 } else { 0.0 };
            let l = 0.55 - u * 1.15 + if v > neck { fold * 0.8 - k * 0.9 } else { 0.3 } + weave;
            let l = ((l + (bayer(x, y) - 0.5) * 0.35) * 1.6).round() / 1.6;
            im.set(x, y, tone(rgb(a), l.clamp(-2.3, 1.7)))
        }
    }
}

fn shade(im: &mut Img, a: u32, b: u32, p: P) {
    let (ra, rb) = (ramp(a), ramp(b));
    let y = p.rest * 4.0 + p.wind * 2.0 - p.hit * 1.0 + (p.t * 2.0).sin() * 0.6;
    let x = C + p.hit * 2.0;
    // arms longer than they ought to be
    for s in [-1.0f32, 1.0] {
        let e = (x + s * (13.0 - p.hit * 2.0), 25.0 + y - p.wind * 9.0 - p.hit * 1.0);
        let h = (x + s * (17.0 - p.hit * 4.0), 32.0 + y - p.wind * 24.0 + p.hit * 2.0 + (p.t + s).sin() * 2.0);
        im.thick(x + s * 7.0, 22.0 + y, e.0, e.1, 3.0, ra[if s < 0.0 { 2 } else { 0 }]);
        im.thick(e.0, e.1, h.0, h.1, 2.2, ra[if s < 0.0 { 3 } else { 1 }]);
        for q in 0..4 {
            // rags from the sleeve
            let u = q as f32 / 3.0;
            let (rx, ry) = (e.0 + (h.0 - e.0) * u, e.1 + (h.1 - e.1) * u);
            im.line(
                rx as i32,
                ry as i32 + 1,
                rx as i32 - s as i32,
                ry as i32 + 4 + (q * 3) % 4,
                ra[if q % 2 == 0 { 0 } else { 1 }],
            )
        }
        let v0 = if p.wind > 0.3 { -PI / 2.0 } else { PI / 2.0 };
        for q in -1..3i32 {
            let v = v0 + (q as f32 - 0.5) * 0.42 * if p.wind > 0.3 { 1.0 } else { -1.0 };
            im.thick(h.0, h.1, h.0 + v.cos() * 6.5, h.1 + v.sin() * 6.5, 0.6, rgb(if q % 2 == 0 { 0xc8b8b0 } else { 0x94857e }))
        }
    }
    cloak(im, x, 4.0 + y, 21.0 + y, 46.0, 10.6, 13.5, a, p, 31);
    // the hood's edge, and nothing inside it but lamps
    im.ell(x, 15.5 + y, 8.4, 8.6, ra[3]);
    im.ell(x + 0.6, 16.0 + y, 8.0, 8.2, ra[0]);
    im.ell(x, 16.4 + y, 7.2, 7.4, rgb(0x120c14));
    let open = (p.wind + p.hit).min(1.0);
    for s in [-1.0f32, 1.0] {
        let (ex, ey) = (x + s * 3.4, 15.0 + y);
        if p.hurt > 0.0 {
            im.rect(ex as i32 - 2, ey as i32, 4, 1, rb[3]);
            continue;
        }
        im.ell(ex, ey, 2.5 + open * 0.4, 2.3 + open * 0.7, rb[1]);
        im.ell(ex, ey, 1.8, 1.7 + open * 0.5, rb[3]);
        im.rect(ex as i32, ey as i32 - 1, 1, 2, white());
        // light runs down from them
        im.line((ex + s) as i32, ey as i32 + 3, (ex + s) as i32, ey as i32 + 4 + ((p.t + s).sin() * 1.5 + 1.5) as i32, rb[2])
    }
    if open > 0.2 {
        // and more of them than there should be
        for (dx, dy) in [(-5.0, -4.0), (5.0, -4.0), (0.0, -5.5)] {
            im.rect((x + dx) as i32, (15.0 + y + dy) as i32, 1, 1 + open as i32, rb[3])
        }
        let m = (open * 4.0) as i32;
        im.rect(x as i32 - 3, 20 + y as i32, 6, m, rb[1]);
        for q in -3..3 {
            if q % 2 == 0 {
                im.rect(x as i32 + q, 20 + y as i32, 1, m - 1, rgb(0x120c14))
            }
        }
    }
    // the clasp of a cloak that belonged to somebody
    im.ell(x, 25.0 + y, 2.0, 1.8, rb[2]);
    im.set(x as i32 - 1, 24 + y as i32, rb[4]);
    for i in 0..6 {
        let u = (p.t / TAU + i as f32 * 0.17).fract();
        let px = x + ((i * 17 % 30) as f32 - 15.0) + (u * 7.0).sin() * 2.0;
        im.set(px as i32, (44.0 - u * 26.0) as i32, rb[if u < 0.5 { 3 } else { 2 }])
    }
}

/// The Gloam: antlers, a torn cloak, and every light that it ever swallowed.
fn gloam(a: u32, b: u32, p: P) -> Img {
    let (ra, rb) = (ramp(a), ramp(b));
    let mut im = Img::new(104, 104);
    let c = 52.0;
    let bone = ramp(0x9a8878);
    let y = p.rest * 6.0 + p.wind * 3.0 - p.hit * 2.0 + (p.t * 2.0).sin() * 0.8;
    let open = (p.wind + p.hit).min(1.0);
    for s in [-1.0f32, 1.0] {
        let q = p.t.cos() * 0.6;
        let d = if s < 0.0 { 3 } else { 1 };
        for (x0, y0, x1, y1, w) in [
            (6.0, 21.0, 12.0, 15.0, 2.4),
            (12.0, 15.0, 22.0, 11.0, 2.0),
            (22.0, 11.0, 33.0, 12.0, 1.5),
            (33.0, 12.0, 40.0, 5.0 + q, 1.0),
            (12.0, 15.0, 14.0, 3.0 + q, 1.5),
            (14.0, 7.0, 9.0, 2.0 + q, 0.9),
            (22.0, 11.0, 25.0, 1.0 + q, 1.3),
            (24.0, 5.0, 29.0, 1.0 + q, 0.8),
            (29.0, 11.5, 33.0, 4.0 + q, 0.9),
            (33.0, 12.0, 41.0, 15.0 + q, 0.9),
        ] {
            im.thick(c + s * x0, y0 + y, c + s * x1, y1 + y, w, bone[d]);
            im.line((c + s * x0) as i32, (y0 + y - w * 0.6) as i32, (c + s * x1) as i32, (y1 + y - w * 0.6) as i32, bone[d + 1])
        }
        // moss hangs from them, and small lamps that are still alight
        for (x, yy, n) in [(16.0, 14.0, 9), (27.0, 12.5, 12), (36.0, 12.0, 7)] {
            let sw = (p.t + x).sin() * 1.5;
            im.line((c + s * x) as i32, (yy + y) as i32, (c + s * x + sw) as i32, (yy + y) as i32 + n, ra[3]);
            let (lx, ly) = (c + s * x + sw, yy + y + n as f32 + 1.0);
            im.ell(lx, ly, 2.0, 2.2, rb[1]);
            im.ell(lx, ly, 1.1, 1.4, rb[if ((p.t * 2.0 + x).sin()) > -0.3 { 4 } else { 2 }])
        }
    }
    cloak(&mut im, c, 14.0 + y, 42.0 + y, 101.0, 17.0, 31.0, a, p, 77);
    // a mantle of dead leaves and feathers over the shoulders
    for row in 0..3 {
        for i in -9..10i32 {
            let u = i as f32 / 9.0;
            let x = c + u * (21.0 + row as f32 * 2.0);
            let yy = 44.0 + y + u * u * 6.0 + row as f32 * 3.5 + (i.rem_euclid(2)) as f32;
            let k = (i + row * 2).rem_euclid(4) as usize;
            im.poly(&[(x - 2.2, yy), (x + 2.2, yy), (x + u * 2.0, yy + 6.5)], [ra[1], ra[2], ra[0], bone[0]][k]);
            im.line(x as i32, yy as i32, (x + u * 1.6) as i32, yy as i32 + 5, [ra[2], ra[3], ra[1], bone[2]][k])
        }
    }
    // the hood, and a face like a deer's skull inside it
    im.ell(c, 32.0 + y, 14.0, 14.5, ra[3]);
    im.ell(c + 0.8, 32.8 + y, 13.4, 14.0, ra[0]);
    im.ell(c, 33.4 + y, 12.0, 12.8, rgb(0x120c16));
    im.poly(
        &[
            (c - 7.5, 27.0 + y),
            (c + 7.5, 27.0 + y),
            (c + 4.0, 41.0 + y),
            (c + 2.5, 45.0 + y + open * 2.0),
            (c - 2.5, 45.0 + y + open * 2.0),
            (c - 4.0, 41.0 + y),
        ],
        bone[2],
    );
    im.poly(&[(c - 7.5, 27.0 + y), (c - 1.0, 27.0 + y), (c - 1.0, 44.0 + y), (c - 4.0, 41.0 + y)], bone[3]);
    im.ell(c, 26.5 + y, 8.0, 4.0, bone[3]);
    im.line(52, 24 + y as i32, 53, 30 + y as i32, bone[0]);
    im.line(53, 30 + y as i32, 51, 34 + y as i32, bone[0]);
    for s in [-1.0f32, 1.0] {
        let (x, yy) = (c + s * 5.4, 31.0 + y);
        im.poly(
            &[(x - s * 3.6, yy + 2.4), (x + s * 3.0, yy - 3.4), (x + s * 3.6, yy + 1.0), (x + s * 0.5, yy + 3.6)],
            rgb(0x120c16),
        );
        let g = 1.3 + open * 0.9;
        if p.hurt < 0.5 {
            im.ell(x, yy, g + 0.8, g + 0.5, rb[1]);
            im.ell(x, yy, g, g, rb[3]);
            im.rect(x as i32, yy as i32 - 1, 1, 2, white())
        }
        im.rect((c + s * 1.6) as i32, 39 + y as i32, 1, 3, rgb(0x241a20))
    }
    for i in -3..4i32 {
        im.rect(52 + i, 44 + y as i32 + (open * 2.0) as i32, 1, 2, if i % 2 == 0 { bone[4] } else { rgb(0x120c16) })
    }
    // the lights behind its ribs, brighter when it means to let them out
    let g = p.t.sin() * 1.2 + open * 2.5 - p.rest * 1.5;
    let (rx, ry) = (15.0, 15.5);
    let by = 66.0 + y;
    im.ell(c, by, rx, ry, rgb(0x1c121c));
    im.ell(c, by + 1.0, 11.0 + g, 11.0 + g, mix(rgb(0x1c121c), rb[1], 0.5));
    im.ell(c, by + 1.5, 7.8 + g, 8.2 + g, mix(rb[1], rb[2], 0.5));
    im.ell(c, by + 2.0, 5.2 + g * 0.7, 6.0 + g * 0.7, rb[2]);
    im.ell(c, by + 2.5, 3.0 + g * 0.4, 3.8 + g * 0.4, rb[4]);
    for i in 0..14 {
        // each of them was somebody's
        let q = p.t * if i % 2 == 0 { 1.0 } else { -1.0 } + i as f32 * 0.9;
        let r = 6.0 + (i % 4) as f32 * 2.0;
        let (x, yy) = (c + q.cos() * r, by + q.sin() * r * 0.95);
        im.rect(x as i32, yy as i32, 1 + (i % 3 == 0) as i32, 1 + (i % 3 == 0) as i32, rb[if i % 2 == 0 { 4 } else { 3 }])
    }
    for k in 0..5 {
        for s in [-1.0f32, 1.0] {
            let (y0, w) = (by - 11.0 + k as f32 * 5.0, [13.0, 15.0, 15.5, 14.0, 10.0][k] + p.wind * 1.5);
            for j in 2..w as i32 {
                let v = j as f32 / w;
                let yy = y0 + v * v * 4.0 - (v * PI).sin() * 1.4;
                im.rect((c + s * j as f32) as i32, yy as i32, 1, 2, bone[if s < 0.0 { 3 } else { 2 }]);
                im.set((c + s * j as f32) as i32, yy as i32 + 2, bone[0])
            }
        }
        im.rect(51, (by - 12.0) as i32 + k as i32 * 5, 3, 4, bone[if k % 2 == 0 { 3 } else { 2 }])
    }
    // hands that could close round a house
    for s in [-1.0f32, 1.0] {
        let e = (c + s * (32.0 - p.hit * 3.0), 56.0 + y - p.wind * 16.0 - p.hit * 5.0);
        let h = (c + s * (37.0 - p.hit * 6.0), 74.0 + y - p.wind * 42.0 - p.hit * 4.0 + (p.t + s).sin() * 2.5);
        let d = if s < 0.0 { 3 } else { 1 };
        im.thick(c + s * 21.0, 48.0 + y, e.0, e.1, 5.4, ra[d - 1]);
        im.thick(e.0, e.1, h.0, h.1, 3.8, ra[d - 1]);
        im.thick(c + s * 20.0, 46.0 + y, e.0 - 1.0, e.1 - 2.0, 2.2, ra[d]);
        for q in 0..6 {
            let u = q as f32 / 5.0;
            let (x, yy) = (e.0 + (h.0 - e.0) * u, e.1 + (h.1 - e.1) * u);
            let n = 7.0 + (q * 5 % 6) as f32;
            im.poly(
                &[(x - 2.5, yy), (x + 2.5, yy), (x - s * 1.0 + (p.t + q as f32).sin(), yy + n)],
                ra[if q % 2 == 0 { 0 } else { 1 }],
            )
        }
        im.ell(h.0, h.1, 3.6, 3.2, bone[2]);
        let up = p.wind > 0.3;
        for q in 0..5 {
            let v = if up { -PI / 2.0 } else { PI / 2.0 } + (q as f32 - 2.0) * (0.26 + open * 0.12);
            let k = (h.0 + v.cos() * 8.0, h.1 + v.sin() * 8.0);
            let v2 = v + s * if up { 0.35 } else { 0.25 };
            im.thick(h.0, h.1, k.0, k.1, 1.1, bone[2 + (q % 2)]);
            im.ell(k.0, k.1, 1.4, 1.3, bone[3]);
            im.thick(k.0, k.1, k.0 + v2.cos() * 8.0, k.1 + v2.sin() * 8.0, 0.6, bone[4])
        }
    }
    im.outline();
    im
}
