//! The Bellkeeper, drawn along wherever she has just been.
use super::*;
use art::eel;
use sim::mine::sluice::{BELL, DRAINED};
use sim::mine::{Mon, GONE, REST, STRIKE, WIND};
use std::f32::consts::{PI, TAU};

const LONG: usize = 38;
const GAP: f32 = 4.5;

impl View {
    /// The Bellkeeper, drawn along the way her head has come.
    pub(super) fn eel(&mut self, c: &mut Dc, q: &Mon, t: f32) {
        let here = (q.x, q.y);
        let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        if self.trail.first().is_none_or(|p| far(*p, here) > 60.0) {
            // she comes out of nowhere with her tail already behind her
            self.trail = (0..LONG)
                .map(|k| {
                    let a = k as f32 * 0.32;
                    (q.x + a.sin() * 26.0 - k as f32 * 0.5, q.y - 8.0 + a.cos() * 13.0 - 5.0)
                })
                .collect()
        }
        // the rest of her is drawn after her head like a rope, and off the bricks as soon as she turns back
        let back = q.state == GONE || q.state == STRIKE && q.what == 9;
        let (a, b, w, h) = sim::mine::sluice::POOL;
        let mut ahead = here;
        for p in &mut self.trail {
            if back && !in_pool(p.0, p.1) {
                let to = (
                    p.0.clamp((a * 16 + 10) as f32, ((a + w) * 16 - 10) as f32),
                    p.1.clamp((b * 16 + 12) as f32, ((b + h) * 16 - 6) as f32),
                );
                let d = far(to, *p).max(0.1);
                let k = (4.0 / d).min(1.0);
                (p.0, p.1) = (p.0 + (to.0 - p.0) * k, p.1 + (to.1 - p.1) * k)
            }
            let d = far(*p, ahead);
            if d > GAP {
                (p.0, p.1) = (ahead.0 + (p.0 - ahead.0) / d * GAP, ahead.1 + (p.1 - ahead.1) / d * GAP)
            }
            ahead = *p
        }
        let stuck = q.fed > 0.0;
        // the middle of her, in the picture: (x, y on the floor, how high above it)
        let mut line: Vec<(f32, f32, f32)> = if stuck {
            // round and round the bell
            let (bx, by) = (BELL.0 as f32 * 16.0 + 16.0, BELL.1 as f32 * 16.0 + 22.0);
            let sp = c.get("prop", &[key("chapelbell", &[]) as u32, 0, 0, 0, 0, 0], || {
                art::props::prop("chapelbell", 0, 0, 0, false, "")
            });
            c.push(by as i32 - 2, quad(sp, bx as i32 - sp.w as i32 / 2, by as i32 - sp.h as i32));
            let shake = if q.flash > 0.0 { (t * 50.0).sin() * 2.0 } else { 0.0 };
            (0..LONG)
                .map(|k| {
                    let u = k as f32 / LONG as f32;
                    let a = 1.35 - u * TAU * 1.5 + (t * 3.0 + u * 9.0).sin() * 0.06;
                    let r = 27.0 + u * 17.0 + (t * 4.0 + u * 12.0).sin() * 1.5;
                    (bx + a.cos() * r + shake, by - 4.0 + a.sin() * r * 0.55, 5.0)
                })
                .collect()
        } else {
            let mut v: Vec<(f32, f32, f32)> = self.trail.iter().map(|p| (p.0, p.1, 4.0)).collect();
            for (k, p) in v.iter_mut().enumerate() {
                let w = (t * 5.0 - k as f32 * 0.45).sin() * (k as f32 * 0.25).min(3.5);
                let n = self.trail.get(k + 1).or(self.trail.get(k.wrapping_sub(1))).copied().unwrap_or(here);
                let (dx, dy) = (n.0 - self.trail[k].0, n.1 - self.trail[k].1);
                let l = dx.hypot(dy).max(0.1);
                (p.0, p.1) = (p.0 - dy / l * w, p.1 + dx / l * w * 0.6)
            }
            v
        };
        let under = q.state == GONE;
        let part = q.part();
        if q.state == WIND {
            // up on her neck, and back
            let up = (part * 3.0).min(1.0);
            let sway = (t * 7.0).sin() * 2.0;
            let neck: Vec<_> = (0..9)
                .map(|k| {
                    let u = 1.0 - k as f32 / 9.0;
                    (q.x + (u * PI * 1.2).sin() * 8.0 - part * 5.0 * u + sway * u, q.y, 4.0 + u * 44.0 * up)
                })
                .collect();
            line = neck.into_iter().chain(line.into_iter().skip(2)).collect()
        } else if q.state == STRIKE || q.state == REST {
            for (k, p) in line.iter_mut().enumerate().take(8) {
                p.2 += q.z * (1.0 - k as f32 / 8.0)
            }
        }
        let n = line.len();
        let dry = |w: &(f32, f32, f32)| stuck || !in_pool(w.0, w.1);
        for k in (1..n).rev() {
            let (a, b) = (line[k - 1], line[k]);
            let way = ((a.1 - a.2 - b.1 + b.2).atan2(a.0 - b.0) / TAU * eel::WAYS as f32).round().rem_euclid(eel::WAYS as f32);
            let r = eel::girth(k, n);
            let odd = k % 4 < 2;
            let sp = c.get("eel", &[r, way as u32, odd as u32], || eel::slice(r, way as u32, odd));
            let (x, y) = (b.0 as i32 - sp.w as i32 / 2, (b.1 - b.2) as i32 - sp.h as i32 / 2);
            let risen = b.2 > 6.0 || dry(&b);
            if risen {
                if k % 3 == 0 && b.2 < 6.0 {
                    c.pool(b.0 as i32, b.1 as i32 + 3, r as i32 * 2)
                }
                let z = if b.2 > 6.0 { q.y as i32 } else { b.1 as i32 };
                c.push(z, quad(sp, x, y));
                if q.flash > 0.1 {
                    c.push(z, quad(sp, x, y).flat(0xb0fff8e8))
                }
            } else {
                // only the dark of her, through the water, and now and then her back
                c.push(-20500, quad(sp, x, y + 3).flat(0xff16324a));
                let hump = |k: usize| (t * 1.1 - k as f32 * 0.16).sin() > 0.72 && k < n - 6 && k > 2;
                if hump(k) {
                    c.push(-20400, quad(sp, x, y));
                    if !hump(k + 1) || !hump(k - 1) {
                        // the water closes round it
                        for i in 0..5 {
                            let a = (i as f32 - 2.0) * 0.28 * r as f32;
                            c.push(
                                -20300,
                                quad(c.a.white, (b.0 + a) as i32 - 1, (b.1 + a.abs() * 0.3) as i32).size(4, 2).flat(0xe0c0dcdc),
                            )
                        }
                    }
                }
            }
        }
        let wh = c.a.white;
        if under {
            // and a bow wave
            let d = (q.vx.hypot(q.vy)).max(1.0);
            for s in [-1.0f32, 1.0] {
                for j in 1..6 {
                    let (bx, by) = (q.x - q.vx / d * j as f32 * 4.0, q.y - q.vy / d * j as f32 * 4.0);
                    let (x, y) = (bx - q.vy / d * s * j as f32 * 2.5, by + q.vx / d * s * j as f32 * 2.0);
                    if in_pool(x, y) {
                        c.push(-20300, quad(wh, x as i32, y as i32 - 4).size(3, 1).flat(0xa0c8dcd8))
                    }
                }
            }
            return;
        }
        let (h, nk) = (line[0], line[2.min(n - 1)]);
        let (dx, dy) = (h.0 - nk.0, (h.1 - h.2) - (nk.1 - nk.2));
        let mood = match q.state {
            WIND => 1 + (part > 0.45) as u32,
            STRIKE if q.what == 0 => 2,
            REST if stuck && q.fed < DRAINED - 0.5 => 1,
            REST => 3,
            _ => 0,
        };
        let left = if q.state == WIND { self.seen_x < q.x } else { dx < 0.0 };
        let tilt = if q.state == WIND { 0.25 } else { dy.atan2(dx.abs().max(1.0)).clamp(-1.1, 1.1) };
        let step = (tilt * 8.0).round();
        let sp = c.get("eelhead", &[mood, (step + 20.0) as u32], || {
            let im = eel::head(mood);
            if step == 0.0 {
                im
            } else {
                im.turned(step / 8.0, 52, 1.0)
            }
        });
        let lead = if left { -9 } else { 9 };
        let z = if stuck {
            q.y as i32 + 60
        } else if q.state == WIND {
            q.y as i32 + 2
        } else {
            h.1 as i32 + 3
        };
        let at = quad(sp, h.0 as i32 - sp.w as i32 / 2 + lead, (h.1 - h.2) as i32 - sp.h as i32 / 2 - 2).flip(left);
        c.push(z, at);
        if q.flash > 0.1 {
            c.push(z, at.flat(0xb0fff8e8))
        }
        if q.state == WIND {
            let on = ((q.anim * (10.0 + part * 14.0)).sin() * 0.5 + 0.5) * part;
            c.push(z, at.flat(((on * 150.0) as u32) << 24 | 0xffd8a0));
            // foam where she comes up, or a ring for as far as her tail will reach
            for j in 0..14 {
                let a = j as f32 / 14.0 * TAU + t * 0.6;
                let r = 11.0 + (j % 3) as f32 * 2.0;
                c.push(
                    q.y as i32 + 1,
                    quad(wh, (q.x + a.cos() * r) as i32, (q.y + a.sin() * r * 0.45) as i32).size(3, 2).flat(0xffd8e8e4),
                )
            }
            if q.what == 2 {
                for j in 0..56 {
                    let a = j as f32 / 56.0 * TAU;
                    let (x, y) = (q.x + a.cos() * 74.0, q.y + a.sin() * 74.0);
                    c.push(-20000, quad(wh, x as i32, y as i32).size(2, 2).flat(((80.0 + part * 150.0) as u32) << 24 | 0xe8a070))
                }
            }
        }
        if mood == 3 {
            for i in 0..3 {
                let a = t * 7.0 + i as f32 * TAU / 3.0;
                let (x, y) = (h.0 as i32 + lead + (a.cos() * 13.0) as i32, (h.1 - h.2) as i32 - 17 + (a.sin() * 3.0) as i32);
                c.push(z + 1, quad(wh, x - 1, y).size(3, 1).flat(0xffffe08c));
                c.push(z + 1, quad(wh, x, y - 1).size(1, 3).flat(0xffffe08c))
            }
        }
    }
}
fn in_pool(x: f32, y: f32) -> bool {
    let (a, b, w, h) = sim::mine::sluice::POOL;
    (a * 16..(a + w) * 16).contains(&(x as i32)) && (b * 16..(b + h) * 16).contains(&(y as i32))
}
