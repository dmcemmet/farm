//! The flower shop beside the rose garden, and the tent by the river.
use super::*;
use crate::room::bunch;

/// White boards, a glass lean-to where the seedlings live, and buckets out along the front.
pub(super) fn florist(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 56;
    let wy = h - wall_h;
    let green = 0x4f7a5c;
    b.chimney(79, 15, 26);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Plank, 0xf0e8d8);
    b.corners(x0 + 3, wy, iw - 6, wall_h, green, false);
    b.roof(1, 28, w - 2, wy - 26, 9, 0x6c8a74, Tile::Scale, Pitch::Flare);
    b.gable(28, 24, 20, 34, Wall::Plank, 0xf6f0e2, 0x6c8a74);
    b.window(23, 44, 10, 10, green, None);
    // the glasshouse, its panes leaning on the wall
    let (gx, gw) = (x0 + 54, iw - 58);
    for y in 0..44 {
        for x in 0..gw {
            let roof = y < 14;
            let bar = x % 10 == 0 || x == gw - 1 || y == 0 || y == 14 || y == 28;
            let c = if bar {
                tone(rgb(green), if roof { 1.2 } else { 0.4 })
            } else if y > 36 {
                tone(rgb(0xb0785c), (x % 5 == 0 || y % 4 == 0) as i32 as f32 * -0.9)
            } else {
                let sky = if lit { rgb(0xf0d890) } else { rgb(0xa8d0c8) };
                let leaf = y > 18 && hash((gx + x) / 3, y / 3, 61) % 3 == 0;
                let glint = (x + y) % 23 < 3;
                tone(if leaf { mix(sky, rgb(0x4f8a48), 0.62) } else { sky }, if glint { 1.0 } else { 0.1 - y as f32 * 0.02 })
            };
            b.im.set(gx + x, h - 44 + y, c)
        }
    }
    b.im.rect(gx, h - 2, gw, 2, tone(rgb(0xb0785c), -1.6));
    b.lights.push((gx + gw / 2, h - 20));
    b.front(13, h, 20, green);
    for (k, v) in [(18, 1usize), (28, 2)] {
        let mut t = Img::new(40, 40);
        bunch(&mut t, 20, 38, v, b.season);
        for y in 21..38 {
            for x in 12..28 {
                if t.on(x, y) && (k - 20 + x) > 13 && (k - 20 + x) < 33 {
                    b.im.set(k - 20 + x, h - 53 + y, t.get(x, y))
                }
            }
        }
    }
    b.awning(9, h - 47, 27, 10, 0xd88c84, 0xf6eedc);
    b.sign(dx + 8, h - 41, "flower");
    b.door(dx, h, 0xa85c50, true);
    // three buckets by the step; nothing stands out in the snow but firs
    for (k, x) in [dx + 24, dx + 36, 14].into_iter().enumerate() {
        if b.season == 3 {
            b.put("pot", 0, x, h);
            continue;
        }
        let z = ramp([0x8c9aa0u32, 0xb08460, 0x7c9484][k]);
        for y in 0..9 {
            b.im.rect(x - 5 + y / 4, h - 9 + y, 11 - y / 4 * 2, 1, z[2]);
            b.im.rect(x - 5 + y / 4, h - 9 + y, 2, 1, z[4]);
            b.im.set(x + 5 - y / 4, h - 9 + y, z[1])
        }
        b.im.rect(x - 6, h - 10, 13, 1, z[4]);
        let s = b.season;
        bunch(&mut b.im, x, h - 10, k, s)
    }
    b.wreath(dx, h)
}

/// `var` 0 is the bramble patch that was there before her.
pub(super) fn tent(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, var, lit, .. } = lot;
    if var == 0 {
        for (k, (x, y)) in [(14, 40), (34, 34), (54, 38), (68, 44), (24, 54), (44, 52), (62, 58), (12, 62), (34, 66), (52, 68)]
            .into_iter()
            .enumerate()
        {
            let im = crate::props::prop("bush", k as u32 * 5 + 1, b.season, 0, false, "");
            b.im.blit(&im, x - im.w / 2, y + 5 - im.h)
        }
        return;
    }
    let canvas = ramp(0xd8c090);
    let (cx, top, foot) = (dx + 8, 14, h - 3);
    let half = |y: i32| 6.0 + (y - top) as f32 / (foot - top) as f32 * 30.0;
    // the long side going back, then the front with its flap
    for y in top..foot {
        let e = half(y);
        for x in (cx as f32 - e) as i32..=(cx as f32 + e) as i32 + 14 {
            let d = x - cx;
            let back = d as f32 > e;
            let seam = (d + 60) % 15 == 0;
            let sag = ((y - top) as f32 * 0.14 + d as f32 * 0.21).sin() * 0.35;
            let patch = (44..53).contains(&x) && (34..43).contains(&y);
            let c = if back {
                tone(canvas[1], sag - 0.3)
            } else if patch {
                let edge = x == 44 || x == 52 || y == 34 || y == 42;
                tone(rgb(0x8c7c9c), if edge { -1.0 } else { 0.3 }) & 0xff00_0000
                    | tone(rgb(0x7c9884), if edge { -1.2 } else { 0.3 }) & 0x00ff_ffff
            } else {
                tone(canvas[2], 0.9 - (d as f32 + e) / (2.0 * e) * 1.3 + sag - seam as i32 as f32 * 0.9)
            };
            if x < w - 2 {
                b.im.set(x, y, c)
            }
        }
    }
    // tied open, with the lamp lit inside
    for y in top + 16..foot {
        let e = (y - top - 16) as f32 * 0.26;
        for x in (cx as f32 - e) as i32..=(cx as f32 + e) as i32 {
            b.im.set(x, y, if lit { mix(rgb(0xf0b050), rgb(0x5c4030), (y - top) as f32 / 90.0) } else { rgb(0x3c3430) })
        }
        for s in [-1.0, 1.0] {
            b.im.rect((cx as f32 + s * (e + 1.0)) as i32, y, 2, 1, if s < 0.0 { canvas[4] } else { canvas[1] })
        }
    }
    b.lights.push((cx, h - 20));
    // pole, pennant, and ropes to the pegs
    b.im.rect(cx, 3, 2, 14, rgb(0x7c5c40));
    b.im.poly(&[(cx as f32 + 2.0, 3.0), (cx as f32 + 13.0, 6.0), (cx as f32 + 2.0, 9.0)], rgb(0xc8603c));
    for (x, y) in [(2, foot), (w - 3, foot - 4)] {
        let (mx, my) = (cx + if x < cx { -12 } else { 22 }, 30);
        b.im.line(mx, my, x, y, rgb(0xe8dcc0));
        b.im.rect(x - 1, y - 2, 2, 5, rgb(0x54504c))
    }
    b.im.rect(cx - 30, foot, 72.min(w - cx + 28), 1, canvas[0]);
    if b.season == 3 {
        snow(&mut b.im, 4)
    }
}
