//! The line, the float and the fish.
use super::*;

impl View {
    pub(super) fn fishing(&mut self, w: &World, f: &sim::fishing::Fishing, c: &mut Dc, t: f32) {
        self.busy = true;
        let (dx, dy) = w.p.dir.v();
        let tip = (w.p.x as i32 + dx * 14 + if dx == 0 { 7 } else { 0 }, w.p.y as i32 - 34 + dy * 6);
        let sp = c.get("rodup", &[w.p.dir as u32], || {
            let mut im = Img::new(34, 30);
            let (a, b) = match w.p.dir {
                Dir::Right | Dir::Down | Dir::Up => ((6.0, 27.0), (28.0, 3.0)),
                Dir::Left => ((28.0, 27.0), (6.0, 3.0)),
            };
            im.thick(a.0, a.1, b.0, b.1, 0.8, rgb(0xb07838));
            im.outline();
            im
        });
        let q = match w.p.dir {
            Dir::Left => (tip.0 - 5, tip.1 - 3),
            Dir::Right => (tip.0 - 28, tip.1 - 3),
            _ => (tip.0 - 27, tip.1 - 3),
        };
        if f.phase != Phase::Caught {
            c.push(w.p.y as i32 + 1, quad(sp, q.0, q.1))
        }
        let bob = match f.phase {
            Phase::Fly => {
                let k = (f.t / 0.4).min(1.0);
                let z = (k * PI).sin() * 26.0;
                Some((tip.0 as f32 + (f.bob.0 - tip.0 as f32) * k, tip.1 as f32 + (f.bob.1 - tip.1 as f32) * k - z))
            }
            Phase::Wait => Some((f.bob.0, f.bob.1 + ((t * 2.0) as i32 % 2) as f32)),
            Phase::Bite => Some((f.bob.0, f.bob.1 + 3.0)),
            Phase::Reel => Some((f.bob.0 + (f.t * 9.0).sin() * 4.0, f.bob.1 + 2.0)),
            _ => None,
        };
        if let Some((bx, by)) = bob {
            let wh = c.a.white;
            for i in 0..=16 {
                let k = i as f32 / 16.0;
                let sag = (k * PI).sin() * if f.phase == Phase::Reel { 1.0 } else { 7.0 };
                c.push(
                    by as i32 + 30,
                    quad(
                        wh,
                        (tip.0 as f32 + (bx - tip.0 as f32) * k) as i32,
                        (tip.1 as f32 + (by - tip.1 as f32) * k + sag) as i32,
                    )
                    .size(1, 1)
                    .flat(0xc0ffffff),
                )
            }
            let sp = c.get("bobber", &[], || {
                let mut im = Img::new(7, 8);
                im.ell(3.0, 3.5, 2.5, 2.8, rgb(0xf04040));
                im.rect(1, 4, 5, 3, rgb(0xffffff));
                im.outline();
                im
            });
            c.push(by as i32 + 31, quad(sp, bx as i32 - 3, by as i32 - 5));
            if f.phase == Phase::Bite {
                emote(c, '!', w.p.x as i32, w.p.y as i32 - 52)
            }
        }
        if f.phase == Phase::Charge {
            let wh = c.a.white;
            let (x, y) = (w.p.x as i32 - 14, w.p.y as i32 - 52);
            c.push(16000, quad(wh, x, y).size(28, 6).flat(0xff3a2030));
            c.push(
                16000,
                quad(wh, x + 1, y + 1).size((26.0 * f.power) as i32, 4).flat(if f.power > 0.9 { 0xffffe060 } else { 0xff78d060 }),
            );
        }
    }
}

pub(super) fn fish_shadow(size: u8, a: u32, wag: u32) -> Img {
    let mut im = Img::new(24, 24);
    let an = a as f32 / 16.0 * TAU;
    let (l, th) = [(4.5, 1.8), (6.5, 2.5), (9.0, 3.4)][size as usize];
    let (c, s) = (an.cos(), an.sin());
    for y in 0..24 {
        for x in 0..24 {
            let (dx, dy) = (x as f32 - 11.5, y as f32 - 11.5);
            let (u, v) = (dx * c + dy * s, -dx * s + dy * c);
            let body = (u / l).powi(2) + (v / th).powi(2) < 1.0;
            let tw = wag as f32 * 2.0 - 1.0;
            let tail = u < -l + 1.0 && u > -l - 3.0 && (v - tw * 0.8).abs() < (-l + 1.6 - u) * 0.8;
            if body || tail {
                im.set(x, y, 0x70203058)
            }
        }
    }
    im
}
