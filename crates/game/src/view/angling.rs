//! The line, the float and the fish.
use super::*;

impl View {
    pub(super) fn fishing(&mut self, w: &World, f: &sim::fishing::Fishing, c: &mut Dc, t: f32) {
        self.busy = true;
        let (dx, dy) = w.p.dir.v();
        let tip = (w.p.x as i32 + dx * 14 + if dx == 0 { 7 } else { 0 }, w.p.y as i32 - 34 + dy * 6);
        // the harder the pull, the further over the rod goes
        let bend = if f.phase == Phase::Reel { (f.strain * 4.0) as i32 } else { 0 };
        let sp = c.get("rodup", &[w.p.dir as u32, bend as u32], || {
            let mut im = Img::new(34, 30);
            let mut last = (6.0, 27.0);
            for i in 1..=8 {
                let k = i as f32 / 8.0;
                let to = (6.0 + 22.0 * k, 27.0 - 24.0 * k + bend as f32 * 2.2 * k * k - bend as f32 * 1.6 * (k * PI).sin());
                im.thick(last.0, last.1, to.0, to.1, if i < 4 { 1.0 } else { 0.6 }, rgb(if i < 3 { 0x7a5030 } else { 0xb07838 }));
                last = to
            }
            im.outline();
            if w.p.dir == Dir::Left {
                im = im.flip()
            }
            im
        });
        let tip = (tip.0, tip.1 + bend * 2);
        let q = match w.p.dir {
            Dir::Left => (tip.0 - 5, tip.1 - 3 - bend * 2),
            Dir::Right => (tip.0 - 28, tip.1 - 3 - bend * 2),
            _ => (tip.0 - 27, tip.1 - 3 - bend * 2),
        };
        if f.phase != Phase::Caught {
            c.push(w.p.y as i32 + 1, quad(sp, q.0, q.1))
        }
        // out of the water and back
        let leap = if f.act == sim::fishing::Move::Leap { ((1.0 - f.left / 0.7).clamp(0.0, 1.0) * PI).sin() * 24.0 } else { 0.0 };
        let bob = match f.phase {
            Phase::Fly => {
                let k = (f.t / 0.4).min(1.0);
                let z = (k * PI).sin() * 26.0;
                Some((tip.0 as f32 + (f.bob.0 - tip.0 as f32) * k, tip.1 as f32 + (f.bob.1 - tip.1 as f32) * k - z))
            }
            Phase::Wait => Some((f.bob.0, f.bob.1 + ((t * 2.0) as i32 % 2) as f32)),
            Phase::Bite => Some((f.bob.0, f.bob.1 + 3.0)),
            Phase::Reel => Some((f.bob.0 + (f.t * 9.0).sin(), f.bob.1 + 2.0 - leap)),
            _ => None,
        };
        if let Some((bx, by)) = bob {
            let wh = c.a.white;
            for i in 0..=16 {
                let k = i as f32 / 16.0;
                let sag = (k * PI).sin() * if f.phase == Phase::Reel { 6.0 * (1.0 - f.strain * 2.0).max(0.0) } else { 7.0 };
                c.push(
                    by as i32 + 30,
                    quad(
                        wh,
                        (tip.0 as f32 + (bx - tip.0 as f32) * k) as i32,
                        (tip.1 as f32 + (by - tip.1 as f32) * k + sag) as i32,
                    )
                    .size(1, 1)
                    .flat(if f.phase == Phase::Reel && f.strain > sim::fishing::TAUT {
                        0xffff9070
                    } else {
                        0xc0ffffff
                    }),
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
            if f.phase == Phase::Reel {
                // it throws up water as it goes
                let fast = matches!(f.act, sim::fishing::Move::Run(_));
                for i in 0..if fast { 7 } else { 3 } {
                    let k = (t * if fast { 3.0 } else { 1.2 } + i as f32 * 0.37).fract();
                    let a = i as f32 * 2.4;
                    let (x, y) = (
                        f.bob.0 + a.cos() * (3.0 + k * 9.0),
                        f.bob.1 + 5.0 + a.sin() * (1.0 + k * 4.0) - (k * PI).sin() * if fast { 7.0 } else { 1.0 },
                    );
                    c.push(by as i32 + 30, quad(wh, x as i32, y as i32).size(2 - (k > 0.6) as i32, 1).flat(0xb0e8f4f4))
                }
            }
            if leap > 0.0 {
                let id = DATA.fish[f.fish].item;
                let sp = c.get("item", &[id.0 as u32], || art::items::icon(id));
                c.push(by as i32 + 32, quad(sp, bx as i32 - 8, by as i32 - 4))
            }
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
