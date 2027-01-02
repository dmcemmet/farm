//! The line, the float and the fish.
use super::*;

/// How the rod is held: the front hand and the back one, measured forward and down from the shoulders, and from the
/// front hand to the tip.
pub(super) fn grip(dir: Dir, phase: Phase) -> ((i8, i8), (i8, i8), (i32, i32)) {
    let side = matches!(dir, Dir::Left | Dir::Right);
    match (phase, side) {
        (Phase::Charge, true) => ((-3, 1), (-1, 5), (-14, -24)),
        (Phase::Charge, false) => ((5, 1), (3, 5), (10, -26)),
        (_, true) => ((9, 4), (4, 8), (25, -21)),
        _ if dir == Dir::Up => ((3, 3), (1, 7), (9, -28)),
        _ => ((2, 5), (-2, 8), (16, -18)),
    }
}

impl View {
    /// The rod, the line and the float, and the fish on the end of it.
    pub(super) fn fishing(&mut self, w: &World, f: &sim::fishing::Fishing, c: &mut Dc, t: f32) {
        self.busy = true;
        // the harder the pull, the further over the rod goes
        let bend = if f.phase == Phase::Reel { (f.strain * 4.0) as i32 } else { 0 };
        let look = w.p.avatar.look();
        let (front, rear, (tx, ty)) = grip(w.p.dir, f.phase);
        let flip = if w.p.dir == Dir::Left { -1 } else { 1 };
        let shoulder = w.p.y.round() as i32 - 45 + art::chars::shoulder(&look);
        let hand = |h: (i8, i8)| (w.p.x.round() as i32 + h.0 as i32 * flip - (flip < 0) as i32, shoulder + h.1 as i32);
        let (hx, hy) = hand(front);
        // where a bent rod's tip ends up: further forward, and lower
        let at = |k: f32| {
            let b = bend as f32;
            (tx as f32 * k + b * 1.2 * k * k, ty as f32 * k + b * 2.4 * k * k * k)
        };
        let (ex, ey) = at(1.0);
        let tip = (hx + ex as i32 * flip, hy + ey as i32);
        if f.phase != Phase::Caught {
            let sp = c.get("rodup", &[w.p.dir as u32, bend as u32, (f.phase == Phase::Charge) as u32], || {
                let mut im = Img::new(80, 80);
                let (ox, oy) = (40.0, 56.0);
                let n = (tx as f32).hypot(ty as f32);
                // the butt sticks out behind the hands
                let butt = (ox - tx as f32 / n * 9.0, oy - ty as f32 / n * 9.0);
                im.thick(butt.0, butt.1, ox + tx as f32 / n * 3.0, oy + ty as f32 / n * 3.0, 1.4, rgb(0xc89c68));
                im.thick(butt.0, butt.1, butt.0, butt.1, 1.4, rgb(0x6c4428));
                let mut last = (ox + tx as f32 / n * 3.0, oy + ty as f32 / n * 3.0);
                for i in 2..=10 {
                    let q = at(i as f32 / 10.0);
                    let to = (ox + q.0, oy + q.1);
                    im.thick(
                        last.0,
                        last.1,
                        to.0,
                        to.1,
                        if i < 6 { 0.9 } else { 0.5 },
                        rgb(if i < 6 { 0x8c5c34 } else { 0xb48048 }),
                    );
                    last = to
                }
                // the reel hangs under the grip
                im.ball(ox + 2.0, oy + 2.6, 2.2, 2.2, 0x8c949c);
                im.outline();
                if flip < 0 {
                    im = im.flip()
                }
                im
            });
            let z = if w.p.dir == Dir::Up { -1 } else { 1 };
            c.push(w.p.y as i32 + z, quad(sp, if flip < 0 { hx - 39 } else { hx - 40 }, hy - 56));
            if z > 0 {
                // fingers over the cork
                let skin = art::canvas::ramp(look.skin);
                let wh = c.a.white;
                for h in [rear, front] {
                    let (x, y) = hand(h);
                    c.push(w.p.y as i32 + 2, quad(wh, x - 1, y - 1).size(3, 2).flat(skin[3]));
                    c.push(w.p.y as i32 + 2, quad(wh, x - 1, y + 1).size(3, 1).flat(skin[1]))
                }
            }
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

/// A dark shape under the water, heading one of sixteen ways.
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
