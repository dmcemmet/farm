//! What you can have built wherever you like on the farm.
use super::*;

/// A pane with leaves behind it: how light it is here, and what shows through.
fn pane(x: i32, y: i32, up: f32, lit: bool, seed: u32) -> u32 {
    let sky = if lit { mix(rgb(0xf4c878), rgb(0xffe8b0), up) } else { mix(rgb(0x7cb0b4), rgb(0xc4e4e4), up) };
    // greenery stands thicker towards the floor
    let leaf = noise(x as f32 / 4.5, y as f32 / 3.6, seed) + noise(x as f32 / 2.0, y as f32 / 2.0, seed + 1) * 0.3;
    let c = if leaf > 0.62 + up * 0.75 {
        let g = tone(rgb(0x5c9c54), (leaf - 0.95) * 3.0);
        mix(g, sky, if lit { 0.25 } else { 0.32 })
    } else {
        sky
    };
    let fruit = hash(x / 2, y / 2, seed + 2);
    if leaf > 0.85 + up * 0.75 && fruit % 29 == 0 {
        return rgb([0xe06048, 0xf0b848, 0xf08898][fruit as usize / 29 % 3]);
    }
    if !lit && (x + y).rem_euclid(34) < 3 {
        tone(c, 0.9)
    } else {
        c
    }
}

pub(super) fn greenhouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let (wood, brick) = (ramp(0xe4ece4), 16);
    let (wy, top) = (h - 58, 16);
    // the glass roof, in from the ends towards the ridge
    let inset = |y: i32| (wy - 1 - y) * 13 / (wy - top);
    for y in top..wy {
        let (a, z) = (2 + 13 - (13 - inset(y)), w - 2 - inset(y));
        for x in a..z {
            let up = 1.0 - (y - top) as f32 / (wy - top) as f32;
            b.im.set(x, y, pane(x, y, 0.45 + up * 0.55, lit, 51))
        }
        b.im.set(a, y, wood[1]);
        b.im.set(a + 1, y, wood[3]);
        b.im.set(z - 1, y, wood[0]);
        b.im.set(z - 2, y, wood[2])
    }
    // glazing bars lean with the slope
    for k in 1..9 {
        for y in top..wy {
            let (a, z) = (2 + inset(y), w - 2 - inset(y));
            let x = a + (z - a) * k / 9;
            b.im.set(x, y, wood[3]);
            b.im.set(x + 1, y, wood[1])
        }
    }
    for y in [top, (top + wy) / 2, wy - 2] {
        let (a, z) = (2 + inset(y), w - 2 - inset(y));
        b.im.rect(a, y, z - a, 2, wood[3]);
        b.im.rect(a, y + 1, z - a, 1, wood[1])
    }
    // one light is propped open, to let the heat out
    b.im.rect(97, 37, 13, 3, wood[4]);
    b.im.rect(97, 40, 13, 1, wood[0]);
    b.im.rect(103, 41, 1, 5, wood[1]);
    b.im.rect(14, top - 4, w - 28, 4, wood[2]);
    b.im.rect(14, top - 4, w - 28, 1, wood[4]);
    b.im.rect(14, top - 1, w - 28, 1, wood[0]);
    for x in [14, w - 17] {
        b.im.rect(x, top - 8, 3, 8, wood[3]);
        b.im.rect(x, top - 10, 3, 2, wood[4])
    }
    // the front: glass down to a low wall of brick
    for y in wy..h - brick {
        for x in x0 + 2..x0 + iw - 2 {
            let up = 1.0 - (y - wy) as f32 / 42.0;
            b.im.set(x, y, pane(x, y, up * 0.55, lit, 52))
        }
    }
    b.wall(x0 + 2, h - brick, iw - 4, brick, Wall::Brick, 0xb4705a);
    b.im.rect(x0 + 1, h - brick - 2, iw - 2, 3, wood[3]);
    b.im.rect(x0 + 1, h - brick, iw - 2, 1, wood[0]);
    b.im.rect(x0, wy - 1, iw, 3, wood[4]);
    b.im.rect(x0, wy + 2, iw, 1, wood[0]);
    for x in (x0 + 2..x0 + iw).step_by(14) {
        let x = x.min(x0 + iw - 4);
        b.im.rect(x, wy + 2, 2, h - brick - wy - 3, wood[3]);
        b.im.rect(x + 2, wy + 3, 1, h - brick - wy - 4, mix(wood[0], rgb(0x6c9ca0), 0.5))
    }
    b.im.rect(x0 + 2, wy + 15, iw - 4, 1, wood[2]);
    // a small porch round the door, with a pane in the peak
    for y in 0..18 {
        let half = 2 + y;
        for x in dx + 8 - half..dx + 8 + half {
            let edge = (x - dx - 8).abs() >= half - 3;
            b.im.set(x, wy - 18 + y, if edge { wood[if x < dx + 8 { 4 } else { 2 }] } else { pane(x, y, 0.9, lit, 53) })
        }
    }
    b.im.rect(dx - 10, wy, 36, 3, wood[4]);
    b.im.rect(dx - 10, wy + 3, 36, 1, wood[0]);
    b.im.rect(dx - 8, wy + 4, 32, h - wy - 4, wood[2]);
    b.im.rect(dx - 8, wy + 4, 2, h - wy - 4, wood[4]);
    b.im.rect(dx + 22, wy + 4, 2, h - wy - 4, wood[0]);
    b.door(dx, h, 0x6c9c84, false);
    b.planter(x0 + 6, h - 9, 22);
    b.planter(x0 + iw - 32, h - 9, 22);
    b.lights.push((34, h - 34));
    b.lights.push((112, h - 34))
}

pub(super) fn storehouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 54;
    let wy = h - wall_h;
    // thick stone below against the damp, and boards above
    b.wall(x0 + 2, wy, iw - 4, 32, Wall::Plank, 0x9c7c58);
    b.wall(x0 + 2, h - 24, iw - 4, 24, Wall::Stone, 0xa8a294);
    b.beam(x0 + 1, h - 27, iw - 2, 4, 0x7c5c40);
    b.corners(x0 + 2, wy, iw - 4, 28, 0x7c5c40, false);
    b.roof(1, 24, w - 2, wy - 20, 9, 0x6c8070, Tile::Shake, Pitch::Plain);
    b.gable(dx + 8, 12, 27, 42, Wall::Plank, 0x9c7c58, 0x6c8070);
    // the hoist, and the loft door it serves
    b.im.rect(dx + 1, 33, 14, 16, rgb(0x5c4230));
    b.im.rect(dx + 2, 34, 12, 15, rgb(0x8c6844));
    for y in [37, 44] {
        b.im.rect(dx + 2, y, 12, 2, rgb(0x6c5038))
    }
    b.im.rect(dx + 7, 34, 1, 15, rgb(0x5c4230));
    b.beam(dx + 6, 22, 4, 6, 0xb08c5c);
    b.im.rect(dx + 7, 28, 1, 4, rgb(0xd8c8a0));
    b.im.rect(dx + 6, 31, 3, 2, rgb(0x54545c));
    for x in [20, 96] {
        b.window(x, wy + 9, 12, 9, 0xd8c8a8, None)
    }
    b.door(dx, h, 0x6c5038, false);
    b.lantern(dx - 9, h - 34);
    b.put("crate", 1, 20, h);
    b.put("sacks", 0, 101, h)
}

pub(super) fn workshed(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 52;
    let wy = h - wall_h;
    b.chimney(82, 12, 26);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0x8ca090);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xe8e4d4, false);
    b.roof(1, 24, w - 2, wy - 20, 6, 0xa4684c, Tile::Seam, Pitch::Plain);
    // a wide window over the bench, where the light's good
    b.window(67, wy + 13, 24, 15, 0xe8e4d4, None);
    b.window(17, wy + 15, 12, 12, 0xe8e4d4, None);
    b.door(dx, h, 0xb87848, false);
    b.sign(dx + 8, wy + 9, "saw");
    b.lantern(dx - 9, h - 34);
    b.put("barrel", 0, 92, h)
}

/// A pond with a rim of laid stone, 5 tiles by 4. It lies flat: nothing of it stands up to hide what's behind.
/// `raising` while it's only dug.
pub fn pond(season: usize, raising: bool, f: u32) -> Img {
    let (w, h) = (80, 64);
    let mut im = Img::new(w, h);
    let (cx, cy, rx, ry) = (w as f32 / 2.0, h as f32 / 2.0 + 1.0, 38.0, 28.0);
    let at = |x: i32, y: i32| {
        let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
        // squarer than an ellipse, and not quite even
        let wob = (v.atan2(u) * 3.0).sin() * 0.03 + (v.atan2(u) * 5.0 + 1.0).sin() * 0.02;
        (u.abs().powf(2.6) + v.abs().powf(2.6)).powf(1.0 / 2.6) + wob
    };
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let d = at(x, y);
        if d > 1.0 {
            continue;
        }
        if raising {
            let c = if d > 0.86 { rgb(0x8c6a48) } else { tone(rgb(0x5c4434), -(1.0 - d) * 1.4) };
            im.set(x, y, tone(c, (hf(x / 2, y / 2, 61) - 0.5) * 1.1));
            continue;
        }
        if d > 0.84 {
            continue;
        }
        let c = if season == 3 {
            let ice = mix(rgb(0xb4d0e0), rgb(0xd8e8f0), noise(x as f32 / 9.0, y as f32 / 5.0, 62));
            if noise(x as f32 / 8.0, y as f32 / 8.0, 66) > 0.45 && (x * 2 - y * 3 + (y / 7) * 5).rem_euclid(83) == 0 {
                rgb(0xf0f8fc)
            } else {
                ice
            }
        } else {
            let deep = mix(rgb(0x4c98a0), rgb(0x2f6c84), (1.0 - d / 0.84).powf(0.6));
            let wave = noise(x as f32 / 7.0 + f as f32 * 0.35, y as f32 / 2.4, 63);
            if wave > 0.77 {
                tone(deep, 1.1)
            } else {
                tone(deep, (wave - 0.5) * 0.5)
            }
        };
        // the far bank throws a shadow on the water
        im.set(x, y, if at(x, y - 4) > 0.84 { tone(c, -1.1) } else { c })
    }
    if !raising {
        // the stones, each with its own light
        let n = 30;
        for k in 0..n {
            let a = k as f32 / n as f32 * 2.0 * PI - PI;
            // find the rim along this ray
            let mut r = 0.5;
            while r < 1.3 && at((cx + a.cos() * rx * r) as i32, (cy + a.sin() * ry * r) as i32) < 0.91 {
                r += 0.01
            }
            let (x, y) = (cx + a.cos() * rx * r, cy + a.sin() * ry * r);
            let s = tone(rgb([0x9c968a, 0xa8a090, 0x8c8a84][k as usize % 3]), 0.0);
            let (sw, sh) = (4.6 + hf(k, 1, 64) * 1.2, 3.6 + hf(k, 2, 64) * 0.8);
            im.ell(x, y + 1.0, sw, sh, tone(s, -1.8));
            im.ell(x, y, sw - 0.4, sh - 0.4, s);
            im.ell(x - 0.6, y - 1.0, sw - 1.8, sh - 1.8, if season == 3 { rgb(0xf0f4fa) } else { tone(s, 0.9) })
        }
        if season != 3 {
            // lily pads, and a flower when it's warm
            for (k, (x, y)) in [(22, 22), (29, 19), (57, 46), (24, 29)].into_iter().enumerate() {
                let c = rgb([0x5c9c54, 0x6cac58, 0x689c50, 0x78a850][k]);
                im.ell(x as f32, y as f32 + 1.0, 4.2, 2.8, tone(c, -1.5));
                im.ell(x as f32, y as f32, 4.0, 2.5, c);
                im.set(x + 2, y, tone(c, -1.5));
                im.set(x + 3, y, tone(c, -1.5));
                if season < 2 && k % 2 == 0 {
                    im.rect(x - 2, y - 2, 3, 2, rgb(0xf4c0cc));
                    im.set(x - 1, y - 2, rgb(0xfff0b0))
                }
            }
        }
        // reeds at the back
        for k in 0..7 {
            let (x, tall) = (54 + k * 2 + (k % 2), 9 + hash(k, 3, 65) as i32 % 6);
            let c = rgb(if season > 1 { 0xb0985c } else { 0x6c9850 });
            im.line(x, 16 + k / 2, x + k % 3 - 1, 16 + k / 2 - tall, c);
            if k % 2 == 1 {
                im.rect(x + k % 3 - 1, 16 + k / 2 - tall, 2, 4, rgb(0x7c5434))
            }
        }
    }
    im
}
