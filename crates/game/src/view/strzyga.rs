//! Morwen o' the Hush, in the fight and in the scene after it: which of her moods to show, and what flies off her.
use super::fight::{slash, smooth};
use super::*;
use art::strzyga::{eyes, strzyga, FRAMES, SIZE};
use sim::mine::{strzyga::*, Mon, GONE, REST, STRIKE, WIND};
use std::f32::consts::TAU;

const BONE: u32 = 0xf4ecd8;
const AMBER: u32 = 0xffc050;

/// One picture of her: a mood, how far into it, how far off the ground, and which way round.
#[derive(Clone, Copy)]
pub(super) struct Look2 {
    pub mood: &'static str,
    pub f: u32,
    pub lift: i32,
    pub flip: bool,
    /// How wild she is: 0 to 2.
    pub hot: u8,
}

/// Which mood it is, for the sheet of pictures.
pub(super) fn nth(mood: &str) -> u32 {
    art::strzyga::MOODS.iter().position(|m| *m == mood).unwrap() as u32
}
/// Seen once round while it lasts, or over and over at so many pictures a second.
pub(super) fn once(u: f32) -> u32 {
    ((u * FRAMES as f32) as u32).min(FRAMES - 1)
}
pub(super) fn round(t: f32, fps: f32) -> u32 {
    (t * fps) as u32 % FRAMES
}

impl View {
    /// Draw her, and say where her eyes are.
    pub(super) fn morwen(&mut self, c: &mut Dc, l: Look2, x: i32, y: i32, t: f32, veil: Option<u32>) -> (i32, i32) {
        self.stir = true;
        let sp = c.get("morwen", &[nth(l.mood), l.f], || strzyga(l.mood, l.f));
        let top = y + 2 - (SIZE - 4) - l.lift;
        let q = quad(sp, x - SIZE / 2, top).flip(l.flip);
        c.push(y, q);
        if let Some(v) = veil {
            c.push(y, q.flat(v))
        }
        let (ex, ey) = eyes(l.mood, l.f);
        let (ex, ey) = (x + if l.flip { SIZE / 2 - ex } else { ex - SIZE / 2 }, top + ey);
        let big = 36 + l.hot as i32 * 12;
        c.light(ex, ey, big, AMBER, 170 + l.hot as i32 * 30);
        c.light(x, y - 34 - l.lift, 74, 0xc8b8a0, 120);
        // she sheds when she is angry
        let wh = c.a.white;
        for i in 0..l.hot as i32 * 7 {
            let u = (t * 0.45 + i as f32 * 0.137).fract();
            let side = ((i * 41 % 90) - 45) as f32;
            let px = x as f32 + side * (0.6 + u) + (t * 2.0 + i as f32).sin() * 6.0;
            let py = y as f32 - 84.0 + u * 84.0 - l.lift as f32;
            let flat = (t * 3.0 + i as f32).sin() > 0.0;
            let a = (((1.0 - u) * 3.0).min(1.0) * 220.0) as u32;
            let (w, h) = if flat { (5, 1) } else { (2, 4) };
            c.push(y + 1, quad(wh, px as i32, py as i32).size(w, h).flat(a << 24 | if i % 3 == 0 { 0xc4ac8c } else { 0x74604e }))
        }
        (ex, ey)
    }

    /// Her, in the middle of a fight.
    pub(super) fn strzyga(&mut self, c: &mut Dc, q: &Mon, t: f32) {
        let (x, y) = (q.x as i32, q.y as i32);
        let wh = c.a.white;
        let hot = temper(q);
        let part = q.part();
        let (mut mood, mut f, mut lift) = ("prowl", round(q.anim, 9.0), 0);
        let mut flip = false;
        if q.dead || q.reel > 0.0 {
            (mood, f) = ("reel", round(t, 9.0))
        } else if q.state == REST {
            (mood, f) = ("pant", round(t, 8.0))
        } else if waking(q) {
            // up off the floor, and then her head goes the whole way round
            let u = WAKE - q.t;
            (mood, f) = if u < 1.7 { ("rise", once(u / 1.7)) } else { ("twist", once((u - 1.7) / (WAKE - 1.7))) }
        } else if q.state == WIND {
            mood = match q.what {
                CLAWS => "raise",
                QUILLS | SCREAM => "spread",
                FURY => "scream",
                _ => "coil",
            };
            f = if q.what == FURY { round(t, 14.0) } else { once(part) };
            flip = q.what == CLAWS && q.more % 2 == 1
        } else if q.state == STRIKE {
            (mood, f) = match q.what {
                CLAWS => ("rake", once(part)),
                QUILLS => ("loose", once(part)),
                SWOOP => ("dive", round(t, 16.0)),
                SCREAM => ("scream", round(t, 14.0)),
                _ => ("feed", round(t, 7.0)),
            };
            flip = q.what == CLAWS && q.more % 2 == 1;
            lift = q.z as i32
        } else if q.state == GONE {
            (mood, f) = ("leap", once(part * 4.0));
            lift = ((part * 4.0).powi(2) * 150.0) as i32
        }
        // her shadow says where she will come down
        let high = (lift as f32 / 150.0).min(1.0);
        c.pool(x, y + 2, 50 - (high * 26.0) as i32);
        let falls = q.what == SWOOP && (q.state == GONE && part > 0.3 || q.state == STRIKE);
        if falls || q.what == FURY && q.state == WIND {
            let sure = q.state == STRIKE || q.what == FURY || part > 0.72;
            let far = if q.what == FURY { THUMP + 14.0 } else { THUMP };
            let on = if sure { (t * 26.0).sin() * 0.3 + 0.7 } else { 0.4 };
            for i in 0..72 {
                if !sure && i % 6 < 2 {
                    continue;
                }
                let a = i as f32 / 72.0 * TAU + t * 0.8;
                let p = (x + (a.cos() * far) as i32, y + (a.sin() * far) as i32);
                c.push(
                    -27400,
                    quad(wh, p.0 - 1, p.1).size(4, 3).flat(((on * 250.0) as u32) << 24 | if sure { 0xe86c38 } else { 0xe8c890 }),
                )
            }
        }
        if q.state == GONE && part > 0.25 {
            return;
        }
        if q.state == STRIKE && q.what == CLAWS || hot == 2 && q.state == STRIKE && q.what == SWOOP {
            // where she was a moment ago
            let sp = c.get("morwen", &[nth(mood), f], || strzyga(mood, f));
            for k in 1..4 {
                let b = k as f32 * 0.035;
                let (gx, gy) = ((q.x - q.vx * b) as i32, (q.y - q.vy * b) as i32 - if q.what == SWOOP { k * 16 } else { 0 });
                let g = quad(sp, gx - SIZE / 2, gy + 2 - (SIZE - 4) - lift).flip(flip);
                c.push(y - k, g.flat((100 - k as u32 * 26) << 24 | 0xb8a890))
            }
        }
        let wind = if q.state == WIND { part } else { 0.0 };
        let x = if wind > 0.45 { x + (t * 30.0) as i32 % 2 * 2 - 1 } else { x };
        let veil = if q.dead {
            Some(0xa0fff0d8)
        } else if q.flash > 0.1 {
            Some(if open(q) { 0xc0fff8e8 } else { 0x60c8b8a0 })
        } else if q.slow > 0.0 {
            Some(if q.cold { 0x609cd8e0 } else { 0x3878a048 })
        } else if wind > 0.0 {
            let on = ((q.anim * (10.0 + wind * 14.0)).sin() * 0.5 + 0.5) * wind;
            Some(((on * 120.0) as u32) << 24 | 0xffd8a0)
        } else {
            None
        };
        let at = self.morwen(c, Look2 { mood, f, lift, flip, hot }, x, y, t, veil);
        if q.state == STRIKE && q.what == CLAWS {
            self.rakes(c, q.x, q.y - 26.0, q.vy.atan2(q.vx), part, flip)
        }
        if q.state == STRIKE && q.what == SCREAM || q.what == FURY && q.state == WIND {
            silence(c, at, t, 110.0)
        }
        if q.state == STRIKE && q.what == FEED {
            // whatever was in the bowls goes across the room to her
            for (k, (bx, by)) in sim::hunter::BOWLS.iter().enumerate() {
                let (bx, by) = (*bx as f32 * 16.0 + 8.0, *by as f32 * 16.0);
                for i in 0..12 {
                    let u = (t * 0.55 + i as f32 / 12.0 + k as f32 * 0.07).fract();
                    let s = smooth(u);
                    let wave = (u * 9.0 + k as f32 * 2.0).sin() * 9.0 * (1.0 - u);
                    let p = (
                        bx + (at.0 as f32 - bx) * s,
                        by + (at.1 as f32 + 6.0 - by) * s - (u * std::f32::consts::PI).sin() * 22.0 + wave,
                    );
                    let n = if i % 3 == 0 { 3 } else { 2 };
                    c.push(
                        15000,
                        quad(wh, p.0 as i32, p.1 as i32).size(n, n).flat(0xd0000000 | if i % 2 == 0 { BONE } else { 0xe8c878 }),
                    )
                }
                c.light(bx as i32, by as i32, 30, 0xe8c878, 150)
            }
            c.light(at.0, at.1, 60, 0xf0d8a0, 220)
        }
        if wind > 0.0 && !matches!(q.what, FURY | FEED) {
            let head = at.1 - 34 - (wind < 0.2) as i32 * 2;
            for (dx, dy, w, h, col) in [(-2, -1, 5, 10, 0xff2a1c1c), (-1, 0, 3, 5, 0xffffd070), (-1, 6, 3, 2, 0xffffd070)] {
                c.push(16000, quad(wh, x + dx, head + dy).size(w, h).flat(col))
            }
        }
        if q.reel > 0.0 {
            for i in 0..4 {
                let a = t * 7.0 + i as f32 * TAU / 4.0;
                let (sx, sy) = (at.0 + (a.cos() * 15.0) as i32, at.1 - 16 + (a.sin() * 4.0) as i32);
                let z = y + if a.sin() > 0.0 { 2 } else { -1 };
                c.push(z, quad(wh, sx - 1, sy).size(3, 1).flat(0xffffe08c));
                c.push(z, quad(wh, sx, sy - 1).size(1, 3).flat(0xffffe08c))
            }
        }
        if q.burn.0 > 0.0 {
            for i in 0..14 {
                let u = (t * 1.7 + i as f32 * 0.37).fract();
                let col = if q.burn.2 { [0xc8b070, 0xc8845c, 0xe8d8a8] } else { [0xf07830, 0xffc050, 0xfff0b0] }[i as usize % 3];
                let s = if u < 0.5 { 3 } else { 1 };
                c.push(y + 1, quad(wh, x + (i * 11 % 37) - 18, y - 14 - (u * 26.0) as i32 - i * 4).size(s, s).flat(rgb(col)))
            }
        }
    }

    /// Four claws, drawn through the air.
    pub(super) fn rakes(&mut self, c: &mut Dc, x: f32, y: f32, a: f32, part: f32, back: bool) {
        let u = 1.0 - (1.0 - (part * 1.5).min(1.0)).powi(2);
        let fade = ((1.0 - part) * 1.8).min(1.0);
        let s = if back { -1.0 } else { 1.0 };
        for (k, r) in [48.0, 42.0, 36.0, 30.0].into_iter().enumerate() {
            let lag = k as f32 * 0.07;
            slash(c, y as i32 + 60, x, y, r, 3.6, a - 1.5 * s, a + (-1.5 + 3.0 * (u - lag).max(0.0)) * s, BONE, fade)
        }
        c.light((x + a.cos() * 34.0) as i32, (y + a.sin() * 28.0) as i32, 50, 0xf0e0c0, (fade * 200.0) as i32)
    }
}

/// Nothing comes out of her mouth, in rings.
pub(super) fn silence(c: &mut Dc, at: (i32, i32), t: f32, far: f32) {
    let wh = c.a.white;
    for k in 0..4 {
        let u = (t * 1.1 + k as f32 / 4.0) % 1.0;
        let r = 10.0 + u * far;
        for i in 0..110 {
            let a = i as f32 / 110.0 * TAU;
            let r = r + (a * 9.0 + t * 8.0).sin() * 2.5;
            let p = (at.0 + (a.cos() * r) as i32, at.1 + 8 + (a.sin() * r * 0.72) as i32);
            let col = if k % 2 == 1 { 0x181214 } else { 0xe8dcc8 };
            c.push(15990, quad(wh, p.0, p.1).size(3, 2).flat((((1.0 - u) * 150.0) as u32) << 24 | col))
        }
    }
}

/// A feather thrown like a knife.
pub(super) fn quill(c: &mut Dc, x: f32, y: f32, v: (f32, f32), fade: f32, t: f32) {
    let wh = c.a.white;
    let l = (v.0 * v.0 + v.1 * v.1).sqrt().max(1.0);
    let (ux, uy) = (v.0 / l, v.1 / l);
    let wob = (t * 15.0 + v.0).sin() * 0.16;
    let a = ((fade.clamp(0.0, 1.0) * 250.0) as u32) << 24;
    for k in 0..26 {
        let b = k as f32 * 0.6 - 4.0;
        let s = wob * b * 0.5;
        let (px, py) = (x - ux * b - uy * s, y - uy * b + ux * s);
        let (n, col) = match k {
            0..=3 => (1, 0xfff8e8),
            4..=6 => (2, BONE),
            9 | 13 | 17 => (3, 0xd0b894),
            22.. => (1, 0xd8ccb8),
            _ => (3, 0x8c745c),
        };
        c.push(y as i32 + 16, quad(wh, px as i32 - n / 2, py as i32 - n / 2).size(n, n).flat(a | col))
    }
    for k in 1..5 {
        // the air it has come through
        let b = 12.0 + k as f32 * 4.0;
        c.push(
            y as i32 + 15,
            quad(wh, (x - ux * b) as i32, (y - uy * b) as i32).size(1, 1).flat((a >> 24) / (k + 1) << 24 | 0xf0e8d8),
        )
    }
}
