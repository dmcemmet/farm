//! Stage fighting, drawn: the silver sword, the strzyga under the Mausoleum, and everything that flies off her.
use super::fight::smooth;
use super::strzyga::{nth, once, quill, round, silence, Look2};
use super::*;
use sim::duel::CUT;
use sim::event::{Actor, Scene};
use std::f32::consts::{PI, TAU};

const SILVER: u32 = 0xdce8f0;

fn facing(d: Dir) -> f32 {
    match d {
        Dir::Right => 0.0,
        Dir::Down => PI / 2.0,
        Dir::Left => PI,
        Dir::Up => -PI / 2.0,
    }
}

/// A silver sword in somebody's hand, and what the hand is doing. `left` is how much of a cut is still to come, from 1 to 0.
pub(super) struct Held {
    pub at: (f32, f32, f32),
    pub dir: Dir,
    pub left: f32,
    pub spin: bool,
    pub down: bool,
    pub ready: bool,
}

impl View {
    /// Lean in: everything in the world grows about a spot, and the spot moves to the middle.
    pub(super) fn closer(&self, f: &mut Frame, z: f32, at: (f32, f32)) {
        let (sx, sy) = self.world_to_screen(f, at.0, at.1);
        let (sx, sy, u) = (sx as f32, sy as f32, (z - 1.0).min(1.0));
        let (ox, oy) = (sx + (f.w as f32 / 2.0 - sx) * u, sy + (f.h as f32 / 2.0 - sy) * u);
        let px = |x: i32| ((x as f32 - sx) * z + ox).round() as i32;
        let py = |y: i32| ((y as f32 - sy) * z + oy).round() as i32;
        let (fw, fh) = (f.w, f.h);
        f.world.retain_mut(|q| {
            let (x, y) = (px(q.x as i32), py(q.y as i32));
            let (x1, y1) = (px(q.x as i32 + q.w as i32), py(q.y as i32 + q.h as i32));
            let lean = ((q.flags as i32 >> 16) as f32 * z) as i32;
            if x1 + lean.max(0) < 0 || y1 < 0 || x + lean.min(0) > fw || y > fh {
                return false;
            }
            (q.x, q.y, q.w, q.h) = (x as i16, y as i16, (x1 - x) as i16, (y1 - y) as i16);
            q.flags = q.flags & 0xffff | (lean as u32) << 16;
            true
        });
        f.lights.retain_mut(|l| {
            let (x, y, r) = (px(l.x as i32), py(l.y as i32), (l.r as f32 * z) as i32);
            (l.x, l.y, l.r) = (x as i16, y as i16, r as i16);
            x + r > 0 && y + r > 0 && x - r < fw && y - r < fh
        })
    }
    /// Somebody with a sword out. False if the ordinary drawing will do.
    pub(super) fn duellist(&mut self, c: &mut Dc, s: &Scene, a: &Actor, l: &Look) -> bool {
        let d = &s.duel;
        if d.beast.is_none() && !d.armed || a.id == "princess" {
            return false;
        }
        self.stir = true;
        let down = d.stance == "low" && !a.moving;
        let pose = if a.swing > 0.0 {
            Pose::Swing((((CUT - a.swing) / CUT * 3.0) as u8).min(2))
        } else if a.z > 2.0 {
            Pose::Work(0, -7, 2, 8, -3)
        } else if a.moving {
            Pose::Walk(((a.walk / 11.0) as u32 % 4) as u8)
        } else if down {
            Pose::Work(2, -5, 11, 6, 12)
        } else if d.stance == "ready" {
            Pose::Work(0, 3, 4, 7, 2)
        } else {
            Pose::Walk(0)
        };
        let (h, x, y) = (hash_look(l), a.x, a.y);
        if let (true, Some((tx, ty))) = (a.swift, a.to) {
            // where he was a moment ago, and a moment before that
            let (dx, dy) = (tx - x, ty - y);
            let n = (dx * dx + dy * dy).sqrt().max(1.0);
            let sp = c.get("rush", &[h, a.dir as u32], || art::chars::sprite(l, a.dir, Pose::Walk(1)));
            for k in 1..5 {
                let b = k as f32 * 9.0;
                let (gx, gy) = ((x - dx / n * b) as i32, (y - dy / n * b) as i32);
                c.push(y as i32 - k, quad(sp, gx - 16, gy - 45 - a.z as i32).flat((110 - k as u32 * 22) << 24 | 0xb8ccd8))
            }
        }
        Self::person(c, l, h, x, y, a.z, a.dir, pose, false, None, None);
        if a.id == sim::hunter::HUNTER {
            let from = a.to.filter(|_| a.swift).map_or((0.0, 0.0), |(tx, ty)| (tx - x, ty - y));
            Self::cats_eyes(c, l, (x, y, a.z), a.dir, pose, from)
        }
        if d.armed {
            let ready = d.stance == "ready" || a.moving;
            self.silver(c, Held { at: (x, y, a.z), dir: a.dir, left: a.swing / CUT, spin: a.spin, down, ready })
        }
        true
    }

    /// Torsten's sword, and the streak it leaves.
    pub(super) fn silver(&mut self, c: &mut Dc, a: Held) {
        let (x, y, yi) = (a.at.0, a.at.1 - 14.0 - a.at.2, a.at.1 as i32);
        let f = facing(a.dir);
        let flip = if a.dir == Dir::Left { -1.0 } else { 1.0 };
        let angle = if a.left > 0.0 {
            let u = 1.0 - a.left;
            let u = 1.0 - (1.0 - u) * (1.0 - u);
            let (from, span) = if a.spin { (f, TAU) } else { (f - 1.9 * flip, 3.6 * flip) };
            let now = from + span * u;
            // what it has swept through, bright at the edge
            let fade = (a.left * 1.6).min(1.0);
            let back = if a.spin { now - (4.6 * u).min(4.6) } else { from };
            for (r, t, k) in [(34.0, 11.0, 1.0), (40.0, 3.0, 0.55)] {
                fight::slash(c, yi + 3, x, y + 2.0, r, t, back, now, SILVER, fade * k)
            }
            c.light(
                x as i32 + (now.cos() * 26.0) as i32,
                y as i32 + (now.sin() * 20.0) as i32,
                52,
                0xc8dcf0,
                (fade * 230.0) as i32,
            );
            now
        } else if a.down {
            PI / 2.0 - 0.9 * flip
        } else if a.at.2 > 2.0 {
            f - 2.2 * flip
        } else if a.ready {
            f - 0.9 * flip
        } else {
            PI / 2.0 + 0.5 * flip
        };
        let (ux, uy) = (angle.cos(), angle.sin() * 0.85);
        let (hx, hy) = (x + 5.0 * flip + ux * 3.0, y + 2.0 + uy * 3.0);
        let z = yi + if a.dir == Dir::Up { -1 } else { 2 };
        let wh = c.a.white;
        for i in -3..21 {
            let t = i as f32;
            let (px, py) = ((hx + ux * t) as i32, (hy + uy * t) as i32);
            let col = match i {
                -3..=-1 => 0xff6a4630,
                0 => 0xffd8dce0,
                18..=20 => 0xffffffff,
                i if i % 2 == 0 => 0xffeef4f8,
                _ => 0xffc4d0dc,
            };
            let w = if i == 0 { 4 } else { 2 };
            c.push(z, quad(wh, px - (w - 2) / 2, py).size(w, 2).flat(col))
        }
        // it gives back whatever light there is
        c.light((hx + ux * 14.0) as i32, (hy + uy * 14.0) as i32, 34, 0xc0d4e8, 150);
        let q = (self.now * 0.9) % 1.0;
        if q < 0.5 && a.left <= 0.0 {
            let t = q * 2.0 * 19.0;
            let (px, py) = ((hx + ux * t) as i32, (hy + uy * t) as i32);
            c.push(z + 1, quad(wh, px - 1, py - 1).size(3, 3).flat(0xffffffff))
        }
    }

    /// Morwen, on a stage of her own.
    pub(super) fn horror(&mut self, c: &mut Dc, s: &Scene, t: f32) {
        let d = &s.duel;
        let wh = c.a.white;
        for r in &d.rags {
            quill(c, r.x, r.y, (r.vx, r.vy), r.life * 3.0, d.clock)
        }
        let Some(mood) = d.beast.as_deref() else { return };
        let (x, y) = (d.at.0 as i32, d.at.1 as i32);
        let up = |secs: f32| smooth((d.since / secs).clamp(0.0, 1.0));
        let on = |secs: f32| once(d.since / secs);
        let shiver = |n: i32| ((t * 34.0) as i32 % 2 * 2 - 1) * n;
        // what she looks like for each thing that the script can ask of her
        let (pic, f, lift, dx) = match mood {
            "low" => ("heap", round(t, 5.0), 0, 0),
            "rise" => ("rise", on(1.5), 0, 0),
            "twist" => ("twist", on(1.3), 0, 0),
            "rear" => ("spread", on(0.4), 0, shiver((d.since > 0.3) as i32)),
            "throw" => ("loose", on(0.35), 0, 0),
            "lunge" => ("pounce", round(t, 14.0), 5, 0),
            "claw" | "backclaw" if d.since < 0.16 => ("raise", on(0.16), 0, 0),
            "claw" | "backclaw" => ("rake", once((d.since - 0.16) / 0.3), 0, 0),
            "crouch" => ("coil", on(0.35), 0, 0),
            "leap" => ("leap", on(0.3), (d.since.powi(2) * 900.0) as i32, 0),
            "dive" => ("dive", round(t, 16.0), ((0.22 - d.since).max(0.0) * 1000.0) as i32, 0),
            "feed" => ("feed", round(t, 7.0), 0, 0),
            "pant" => ("pant", round(t, 8.0), 0, 0),
            "scream" => ("scream", round(t, 14.0), 0, shiver(1)),
            "held" | "split" => ("reel", round(t, if mood == "held" { 8.0 } else { 2.0 }), 2, shiver(1)),
            _ => ("prowl", round(t, 8.0), 0, 0),
        };
        let high = (lift as f32 / 170.0).min(1.0);
        c.pool(x, y + 2, 50 - (high * 26.0) as i32);
        if lift > 230 {
            return;
        }
        let back = mood == "backclaw";
        if matches!(mood, "lunge" | "claw" | "backclaw") && d.to.is_some() || mood == "dive" && lift > 0 {
            let (tx, ty) = d.to.map_or((d.at.0, d.at.1 + 1.0), |t| (t.0, t.1));
            let (vx, vy) = (tx - d.at.0, ty - d.at.1);
            let l = (vx * vx + vy * vy).sqrt().max(1.0);
            let sp = c.get("morwen", &[nth(pic), f], || art::strzyga::strzyga(pic, f));
            let z = art::strzyga::SIZE;
            for k in 1..5 {
                let b = k as f32 * 11.0;
                let (gx, gy) = if mood == "dive" { (x, y - k * 18) } else { (x - (vx / l * b) as i32, y - (vy / l * b) as i32) };
                let g = quad(sp, gx - z / 2, gy + 6 - z - lift).flip(back);
                c.push(y - k, g.flat((100 - k as u32 * 20) << 24 | 0xb8a890))
            }
        }
        let hot = if d.gloom_to > 0.7 || mood == "held" { 2 } else { (d.gloom_to > 0.5) as u8 };
        let veil = (d.sore > 0.0).then_some(0xd0fffaf0);
        if mood == "split" {
            // the cut is only a line of light, and she comes undone from it, a feather at a time
            let u = up(1.5);
            self.morwen(
                c,
                Look2 { mood: pic, f, lift, flip: false, hot: 0 },
                x + dx,
                y,
                t,
                Some(((u * 200.0) as u32) << 24 | 0xfff0c8),
            );
            let mid = y - 44;
            let pulse = (t * 20.0).sin() * 0.15 + 0.85;
            for i in 0..13 {
                let a = i as f32 / 13.0 * TAU + t * 0.25;
                let len = u * (80.0 + (i * 37 % 60) as f32);
                for k in 3..(len / 3.0) as i32 {
                    let r = k as f32 * 3.0;
                    let n = 1 + k / 6;
                    let fade = ((1.0 - r / len.max(1.0)) * 150.0 * pulse) as u32;
                    let p = (x + (a.cos() * r) as i32 - n / 2, mid + (a.sin() * r * 0.8) as i32 - n / 2);
                    c.push(y + 3, quad(wh, p.0, p.1).size(n + 1, n + 1).flat(fade << 24 | 0xfff0c8))
                }
            }
            for i in 0..90i32 {
                let a = art::canvas::hash(i, 1, 77) as i32 & 0xffff;
                let q = (d.since * 0.6 + (i * 29 % 90) as f32 / 90.0) % 1.0;
                let (ox, oy) = ((a % 70 - 35) as f32, (a / 64 % 84) as f32);
                let px = x as f32 + ox * (1.0 + q * 2.2) + (q * 9.0 + i as f32).sin() * 6.0;
                let py = y as f32 - oy - q * 60.0 * u;
                let fade = (u * 2.0).min(1.0) * (1.0 - q);
                let col = [0x74604e, 0xc4ac8c, 0xf4ecd8][(a / 7 % 3) as usize];
                let (w, h) = if (q * 6.0 + i as f32).sin() > 0.0 { (6, 2) } else { (2, 6) };
                c.push(y + 4, quad(wh, px as i32, py as i32).size(w, h).flat(((fade * 255.0) as u32) << 24 | col))
            }
            for k in -30..31i32 {
                let n = ((1.0 - (k as f32 / 31.0).powi(2)).max(0.0).sqrt() * (2.0 + u * 7.0)) as i32;
                c.push(y + 2, quad(wh, x + k, mid - n / 2 - k / 3).size(1, n.max(1)).flat(0xfffff4d8))
            }
            c.light(x, mid, 60 + (u * 130.0) as i32, 0xffe8b8, 240);
            return;
        }
        let at = self.morwen(c, Look2 { mood: pic, f, lift, flip: back, hot }, x + dx, y, t, veil);
        if pic == "rake" {
            let to = s.actors.iter().find(|a| a.id == "torsten").map_or((d.at.0, d.at.1 + 20.0), |a| (a.x, a.y));
            let a = (to.1 - d.at.1).atan2(to.0 - d.at.0);
            self.rakes(c, d.at.0, d.at.1 - 26.0, a, ((d.since - 0.16) / 0.36).min(1.0), back)
        }
        if mood == "scream" {
            silence(c, at, t, 150.0)
        }
        if mood == "held" {
            // his sign, drawn on the floor in light
            let u = up(0.5);
            for (r, n, turn) in [(46.0, 84, 1.0), (36.0, 62, -1.0)] {
                for i in 0..n {
                    let v = i as f32 / n as f32;
                    if v > u {
                        break;
                    }
                    let a = v * TAU + t * 0.5 * turn;
                    let p = (x + (a.cos() * r) as i32, y - 2 + (a.sin() * r * 0.45) as i32);
                    c.push(if a.sin() > 0.0 { y + 2 } else { y - 2 }, quad(wh, p.0, p.1).size(2, 2).flat(0xf0ffd880))
                }
            }
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + t * 0.5;
                let p = (x + (a.cos() * 41.0) as i32, y - 2 + (a.sin() * 18.0) as i32);
                let tall = (u * (16.0 + (t * 6.0 + i as f32).sin() * 5.0)) as i32;
                c.push(p.1 + 2, quad(wh, p.0, p.1 - tall).size(2, tall).flat(0x90ffd070))
            }
            c.light(x, y - 6, 90, 0xffc860, 220)
        }
    }
}
