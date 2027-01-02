//! What is in the air behind a portrait, when a feeling is too big for a face. It's asked for by hand, as in
//! `[sad+rain]`, and seldom: one line in a whole scene, and hardly ever two. `rain`, `sun`, `stars`, `notes`, `dark` or `steam`.
use crate::ui::*;
use art::canvas::{rgb, Img};
use art::draw::quad;

/// The plain colour behind somebody is washed with this.
pub fn wash(air: &str) -> u32 {
    match air {
        "rain" => 0xffb0bccc,
        "sun" => 0xfffff0d0,
        "dark" => 0xff8a8684,
        _ => 0xffff_ffff,
    }
}
/// Whether all of a little picture is inside the arch of the frame, which is 96 across.
fn inside(x: f32, y: f32, w: f32, h: f32) -> bool {
    let at = |x: f32, y: f32| {
        let up = (26.5 - y).max(0.0);
        (1.0..=95.0).contains(&x) && y >= 0.0 && ((x - 48.0) / 47.5).powi(2) + (up / 25.0).powi(2) <= 1.0
    };
    y + h <= 95.0 && at(x, y) && at(x + w, y)
}
fn part(n: f32) -> f32 {
    n - n.floor()
}
/// A number of its own for each of a few things.
fn lot(i: usize, k: usize) -> f32 {
    part(((i * 127 + k * 311) as f32).sin() * 437.58)
}
/// Clear, then there, then clear again.
fn swell(k: f32) -> f32 {
    (k * std::f32::consts::PI).sin().powf(0.7)
}
fn faint(c: u32, a: f32) -> u32 {
    ((a.clamp(0.0, 1.0) * 255.0) as u32) << 24 | c
}

/// Goes between the colour and the face, which are both at `x`, `y`.
pub fn draw(cx: &mut Cx, air: &str, x: i32, y: i32) {
    let t = cx.t;
    match air {
        "rain" => {
            for i in 0..26 {
                let (fall, dx) = (part(lot(i, 1) + t * (0.55 + lot(i, 2) * 0.25)), lot(i, 3) * 92.0 + 2.0);
                let (w, h) = (1, 4 + (i % 3) as i32 * 2);
                let at = (dx - fall * 9.0, fall * 102.0 - 6.0);
                if inside(at.0, at.1, w as f32, h as f32) {
                    cx.fill(r(x + at.0 as i32, y + at.1 as i32, w, h), faint(0xdcecf8, 0.45 + lot(i, 4) * 0.35))
                }
            }
        }
        "sun" => {
            let n = (t * 5.0) as u32 % 6;
            let s = cx.sprite("airsun", &[n], || {
                let mut m = Img::new(96, 96);
                for y in 0..96 {
                    for x in 0..96 {
                        let (dx, dy) = (x as f32 - 47.5, y as f32 - 46.0);
                        let turn = part((dy.atan2(dx) / std::f32::consts::TAU) * 10.0 + n as f32 / 6.0);
                        if turn < 0.5 {
                            let far = (dx * dx + dy * dy).sqrt() / 62.0;
                            m.set(x, y, faint(0xffe49c, (0.72 - far * 0.45).max(0.0)))
                        }
                    }
                }
                crate::hud::arch(&mut m);
                m
            });
            cx.put(s, x, y)
        }
        "stars" => {
            for (i, (sx, sy)) in
                [(14, 30), (80, 24), (9, 58), (85, 52), (26, 14), (70, 9), (88, 76), (6, 80)].into_iter().enumerate()
            {
                let k = part(t * 0.45 + lot(i, 1));
                let n = (swell(k) * 4.0) as i32;
                let gold = if i % 3 == 0 { 0xffffff } else { 0xfff0a8 };
                for (w, h) in [(n * 2 + 1, 1), (1, n * 2 + 1), (n / 2 * 2 + 1, n / 2 * 2 + 1)] {
                    let (a, b) = (sx - w / 2, sy - h / 2);
                    if n > 0 && inside(a as f32, b as f32, w as f32, h as f32) {
                        cx.fill(r(x + a, y + b, w, h), faint(gold, 0.9))
                    }
                }
            }
        }
        "notes" => {
            for i in 0..5 {
                let k = part(t * 0.22 + i as f32 / 5.0);
                let side = if i % 2 == 0 { 8.0 } else { 78.0 };
                let at = (side + (t * 1.7 + i as f32 * 2.0).sin() * 4.0, 84.0 - k * 78.0);
                let s = cx.sprite("airnote", &[i % 2], || note(i % 2 == 1));
                if inside(at.0, at.1, 10.0, 11.0) {
                    cx.f.ui.push(quad(s, x + at.0 as i32, y + at.1 as i32).tint(faint(0xffffff, swell(k))))
                }
            }
        }
        "dark" => {
            let n = (t * 3.0) as u32 % 6;
            let s = cx.sprite("airdark", &[n], || {
                let mut m = Img::new(96, 96);
                let a = n as f32 / 6.0 * std::f32::consts::TAU;
                for y in 0..96 {
                    for x in 0..96 {
                        let (dx, dy) = ((x as f32 - 47.5) / 48.0, (y as f32 - 50.0) / 50.0);
                        let (far, way) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
                        let lap = (way * 5.0 + a).sin() * 0.07 + (way * 9.0 - a).sin() * 0.05;
                        // in four steps, like everything else that fades here
                        let k = (((far + lap - 0.62) / 0.5).clamp(0.0, 1.0) * 4.0).ceil() / 4.0;
                        m.set(x, y, faint(0x16130f, k * 0.85))
                    }
                }
                crate::hud::arch(&mut m);
                m
            });
            cx.put(s, x, y)
        }
        "steam" => {
            for i in 0..6 {
                let k = part(t * 0.8 + (i / 2) as f32 / 3.0);
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let n = 3 + (k * 4.0) as i32;
                let at = (48.0 + side * (26.0 + k * 16.0), 42.0 - k * 22.0);
                let s = cx.sprite("airpuff", &[n as u32], || {
                    let mut m = Img::new(n * 2 + 1, n * 2 + 1);
                    let c = n as f32 + 0.5;
                    m.ell(c, c, n as f32, n as f32, rgb(0xfffaf0));
                    m
                });
                let (a, b) = (at.0 as i32 - n, at.1 as i32 - n);
                if inside(a as f32, b as f32, (n * 2) as f32, (n * 2) as f32) {
                    cx.f.ui.push(quad(s, x + a, y + b).tint(faint(0xffffff, 0.9 - k * 0.8)))
                }
            }
        }
        _ => {}
    }
}
fn note(two: bool) -> Img {
    let rows: &[&str] = if two {
        &["..#######", "..#######", "..#.....#", "..#.....#", "..#.....#", ".##....##", "###...###", "##....##."]
    } else {
        &["...#...", "...##..", "...###.", "...#.#.", "...#...", ".###...", "####...", "###...."]
    };
    let mut m = Img::new(11, 10);
    for (y, l) in rows.iter().enumerate() {
        for (x, c) in l.chars().enumerate() {
            if c == '#' {
                m.set(x as i32 + 1, y as i32 + 1, rgb(0xfff4d0))
            }
        }
    }
    m.outline();
    m
}
