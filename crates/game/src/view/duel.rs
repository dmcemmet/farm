//! Stage fighting, drawn: the silver sword, the thing under the Mausoleum, and everything that flies off it.
use super::fight::smooth;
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
        if d.beast.is_none() && !d.armed || a.id == "listener" {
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
        if d.armed {
            self.silver(c, a, down, d.stance == "ready")
        }
        true
    }

    fn silver(&mut self, c: &mut Dc, a: &Actor, down: bool, ready: bool) {
        let (x, y, yi) = (a.x, a.y - 14.0 - a.z, a.y as i32);
        let f = facing(a.dir);
        let flip = if a.dir == Dir::Left { -1.0 } else { 1.0 };
        let angle = if a.swing > 0.0 {
            let u = 1.0 - a.swing / CUT;
            let u = 1.0 - (1.0 - u) * (1.0 - u);
            let (from, span) = if a.spin { (f, TAU) } else { (f - 1.9 * flip, 3.6 * flip) };
            let now = from + span * u;
            // what it has swept through, bright at the edge
            let fade = (a.swing / CUT * 1.6).min(1.0);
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
        } else if down {
            PI / 2.0 - 0.9 * flip
        } else if a.z > 2.0 {
            f - 2.2 * flip
        } else if ready || a.moving {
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
                -3..=-1 => 0xff4a3428,
                0 => 0xffb8a070,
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
        if q < 0.5 && a.swing <= 0.0 {
            let t = q * 2.0 * 19.0;
            let (px, py) = ((hx + ux * t) as i32, (hy + uy * t) as i32);
            c.push(z + 1, quad(wh, px - 1, py - 1).size(3, 3).flat(0xffffffff))
        }
    }

    /// The Unsaid, on a stage of its own.
    pub(super) fn horror(&mut self, c: &mut Dc, s: &Scene, t: f32) {
        let d = &s.duel;
        let wh = c.a.white;
        for r in &d.rags {
            let u = d.clock * 9.0 + r.vx;
            let z = r.y as i32 + 16;
            for k in 0..7 {
                let b = k as f32 * 0.016;
                let (x, y) = (r.x - r.vx * b, r.y - r.vy * b + (u - k as f32 * 0.8).sin() * 2.6);
                let fade = (r.life * 3.0).min(1.0) * (1.0 - k as f32 * 0.1);
                let col = if k == 0 {
                    0xfff8e8
                } else if k % 2 == 0 {
                    0xd8ccbc
                } else {
                    0xa89c90
                };
                c.push(z, quad(wh, x as i32 - 2, y as i32 - 1).size(4, 3).flat(((fade * 250.0) as u32) << 24 | col))
            }
        }
        let Some(mood) = d.beast.as_deref() else { return };
        self.stir = true;
        let (x, y) = (d.at.0 as i32, d.at.1 as i32);
        let fast = matches!(mood, "rear" | "scream" | "lunge");
        let f = (t * if mood == "held" {
            1.0
        } else if fast {
            12.0
        } else {
            5.0
        }) as u32
            % 4;
        let sp = c.get("beast", &[f], || art::critters::monster("unsaid", f as u8));
        let (w, h) = (sp.w as i32, sp.h as i32);
        let up = |secs: f32| smooth((d.since / secs).clamp(0.0, 1.0));
        let shiver = |n: i32| ((t * 34.0) as i32 % 2 * 2 - 1) * n;
        let bob = ((t * 2.2).sin() * 2.5) as i32;
        // how wide and how tall, and how far it has been pushed about
        let (ww, hh, ox, lift) = match mood {
            "low" => (w + 16, h * 2 / 5, 0, 0),
            "rise" => {
                let u = up(1.2);
                (w + 16 - (u * 16.0) as i32, h * 2 / 5 + (u * h as f32 * 0.75) as i32, shiver(1), (u * 6.0) as i32)
            }
            "rear" => {
                let u = up(0.35);
                (w - (u * 6.0) as i32, h + (u * 18.0) as i32, shiver(1), 8)
            }
            "lunge" => (w + 24, h - 12, 0, 2),
            "scream" => {
                let u = up(0.5);
                (w + (u * 14.0) as i32, h + (u * 14.0) as i32, shiver(2), 10)
            }
            "held" => (w - 4, h + 8, shiver(1), 6),
            "split" => (w, h + 8, 0, 4),
            _ => (w + 4, h + 10, 0, 6 + bob),
        };
        c.pool(x, y + 2, 46);
        let top = y - hh + 4 - lift;
        if mood == "split" {
            // cut clean through on the slant: the top half slides, and what was inside comes out
            let u = up(1.5);
            let half = h / 2;
            let (a, b) = (Sp { h: half as _, ..sp }, Sp { y: sp.y + half as i16, h: (h - half) as _, ..sp });
            let gap = (u * 9.0) as i32;
            c.push(y, quad(b, x - w / 2 - gap / 2, top + half + gap / 2));
            c.push(y + 1, quad(a, x - w / 2 + gap, top - gap / 2));
            let pulse = (t * 20.0).sin() * 0.15 + 0.85;
            for i in 0..11 {
                // beams
                let a = i as f32 / 11.0 * TAU + t * 0.25;
                let len = u * (70.0 + (i * 37 % 50) as f32);
                for k in 3..(len / 3.0) as i32 {
                    let r = k as f32 * 3.0;
                    let n = 1 + k / 6;
                    let fade = ((1.0 - r / len.max(1.0)) * 150.0 * pulse) as u32;
                    c.push(
                        y + 3,
                        quad(wh, x + (a.cos() * r) as i32 - n / 2, top + half + (a.sin() * r * 0.8) as i32 - n / 2)
                            .size(n + 1, n + 1)
                            .flat(fade << 24 | 0xfff0c8),
                    )
                }
            }
            for k in -26..27i32 {
                let n = ((1.0 - (k as f32 / 27.0).powi(2)).max(0.0).sqrt() * (2.0 + u * 7.0)) as i32;
                c.push(y + 2, quad(wh, x + k, top + half - n / 2 - k / 6).size(1, n.max(1)).flat(0xfffff4d8))
            }
            c.light(x, top + half, 60 + (u * 130.0) as i32, 0xffe8b8, 240);
            return;
        }
        if mood == "lunge" && d.to.is_some() {
            for k in 1..4 {
                c.push(y - k, quad(sp, x - ww / 2, top - k * 12).size(ww, hh).flat((90 - k as u32 * 22) << 24 | 0xc8bcb0))
            }
        }
        let q = quad(sp, x - ww / 2 + ox, top).size(ww, hh);
        c.push(y, q);
        if d.sore > 0.0 {
            c.push(y, q.flat(0xd0fffaf0))
        }
        let eyes = top + hh * 11 / h;
        c.light(x, eyes, if fast { 62 } else { 40 }, 0xf0d898, if fast { 230 } else { 170 });
        if mood == "scream" {
            // nothing comes out of it, in rings
            for k in 0..3 {
                let u = (d.since * 0.9 + k as f32 / 3.0) % 1.0;
                let r = 14.0 + u * 130.0;
                for i in 0..90 {
                    let a = i as f32 / 90.0 * TAU;
                    let p = (x + (a.cos() * r) as i32, eyes + 8 + (a.sin() * r * 0.7) as i32);
                    c.push(
                        16000,
                        quad(wh, p.0, p.1)
                            .size(3, 3)
                            .flat((((1.0 - u) * 170.0) as u32) << 24 | if k == 1 { 0x181214 } else { 0xe8dcc8 }),
                    )
                }
            }
        }
        if mood == "held" {
            // his sign, drawn on the floor in light
            let u = up(0.5);
            for (r, n, turn) in [(40.0, 72, 1.0), (31.0, 54, -1.0)] {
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
                let p = (x + (a.cos() * 36.0) as i32, y - 2 + (a.sin() * 16.0) as i32);
                let tall = (u * (16.0 + (t * 6.0 + i as f32).sin() * 5.0)) as i32;
                c.push(p.1 + 2, quad(wh, p.0, p.1 - tall).size(2, tall).flat(0x90ffd070))
            }
            c.light(x, y - 6, 84, 0xffc860, 220)
        }
    }
}
