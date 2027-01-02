//! What grows on or is laid on a single tile.
use super::*;
use crate::coffer::Coffer;

/// A growing crop, 20x36 (gourds and heads are wider at the base).
/// A blade that bends as it rises: thick and dark at the foot, light at the tip.
fn blade(im: &mut Img, x: i32, foot: i32, bend: f32, h: i32, g: &[u32; 5]) {
    for k in 0..h {
        let u = k as f32 / h as f32;
        let c = g[if u < 0.3 {
            1
        } else if u < 0.7 {
            2
        } else {
            3
        }];
        let a = x + (bend * u * u).round() as i32;
        im.set(a, foot - k, c);
        if u < 0.55 {
            im.set(a + 1, foot - k, g[1])
        }
    }
}

/// A weed, in one of its kinds.
pub fn weed(v: u8, season: usize) -> Img {
    let mut im = Img::new(20, 20);
    let leaf = [0x5a9440, 0x4c8438, 0xa07c40, 0x8e9c90][season];
    let g = ramp(leaf);
    match v {
        0 => {
            // couch grass, falling every way
            for (x, bend, h) in [
                (8, -8.0, 8),
                (11, 8.0, 8),
                (9, -2.0, 17),
                (11, 3.0, 16),
                (8, -5.0, 13),
                (12, 5.0, 13),
                (7, -3.0, 9),
                (12, 2.0, 10),
                (10, 0.0, 12),
            ] {
                blade(&mut im, x, 19, bend, h, &g)
            }
            return im;
        }
        1 => {
            // clover
            for (x, y, r) in [(5.0, 14.0, 4.2), (15.0, 14.0, 4.2), (10.0, 15.4, 4.6), (10.0, 10.4, 4.6)] {
                im.ball(x, y, r, r * 0.8, leaf)
            }
            for (x, y) in [(5, 11), (14, 12), (9, 7)] {
                let c = rgb([0xe8a0bc, 0xe0d8c8, 0xc06848, 0xd4e0e0][season]);
                im.rect(x, y, 3, 2, c);
                im.rect(x, y - 1, 2, 1, tone(c, 1.2));
                im.set(x + 2, y + 1, tone(c, -1.2))
            }
        }
        2 => {
            // a dandelion: a flat rosette, two flowers and a clock
            for (dx, dy) in [(-8.0, -1.0), (8.0, -1.0), (-6.0, -5.0), (6.0, -5.0), (-3.0, 1.0), (3.0, 1.0)] {
                im.thick(10.0, 17.0, 10.0 + dx, 17.0 + dy, 1.0, g[2]);
                im.line(10, 16, (10.0 + dx * 0.8) as i32, (16.0 + dy) as i32, g[3])
            }
            let c = rgb([0xf4cc40, 0xf4cc40, 0xd88c3c, 0xe4ecec][season]);
            for (x, y) in [(5, 7), (14, 9)] {
                im.line(x, y + 2, 9 + x / 8, 16, g[1]);
                im.ell(x as f32 + 0.5, y as f32, 2.6, 2.0, tone(c, -1.0));
                im.ell(x as f32 + 0.2, y as f32 - 0.5, 2.0, 1.4, tone(c, 0.8))
            }
            im.line(10, 5, 10, 16, g[1]);
            im.ball(10.5, 4.0, 2.6, 2.6, 0xe4e6dc)
        }
        _ => {
            // nettles: pairs of leaves up a stem, smaller as they go
            im.rect(10, 3, 1, 16, g[0]);
            for (y, l) in [(16, 6.0f32), (12, 5.4), (8, 4.2), (5, 2.8)] {
                for s in [-1.0f32, 1.0] {
                    for k in 0..(l * 2.0) as i32 {
                        let u = k as f32 / (l * 2.0);
                        let x = 10.5 + s * (0.8 + u * l);
                        let y = y as f32 - (u * std::f32::consts::PI).sin() * 1.6 + u * 1.4;
                        let thick = 1.7 * (1.0 - u).sqrt();
                        im.ell(x, y, 0.8, thick, g[if s < 0.0 { 3 } else { 2 }]);
                        im.set(x as i32, (y + thick) as i32, g[1])
                    }
                }
            }
            im.ell(10.5, 3.0, 1.6, 1.4, g[4])
        }
    }
    im.outline();
    im
}

/// A tuft of grass.
pub fn grass(v: u8, season: usize) -> Img {
    let mut im = Img::new(18, 18);
    let g = ramp([0x78c048, 0x58a03c, 0xc89840, 0xb8c8c0][season]);
    for i in 0..9 {
        let x = 1 + i * 2;
        let h = 6 + (hash(i, v as i32, 3) % 8) as i32;
        let d = (hash(i, v as i32, 5) % 3) as i32 - 1;
        im.line(x, 17, x + d, 17 - h, g[1 + (i % 3) as usize]);
        im.line(x + 1, 17, x + 1, 17 - h / 2, g[1]);
        im.set(x + d, 17 - h, g[4])
    }
    im
}

/// Twig, stumps, diggable spots and everything else that can lie on the ground.
pub fn ground_obj(kind: &str, biome: u32, on: bool, frame: u8) -> Img {
    if let Some(k) = kind.strip_prefix("cache") {
        return crate::loot::cache(k.parse().unwrap_or(0), biome, on);
    }
    let w = ramp(WOOD);
    let mut im = Img::new(20, 24);
    match kind {
        "twig" => {
            // lying flat, so its shadow is tucked in underneath and not thrown
            im.thick(3.0, 20.0, 16.0, 18.0, 1.5, w[2]);
            im.line(4, 18, 16, 16, w[3]);
            im.line(4, 21, 16, 19, w[0]);
            im.line(8, 18, 5, 15, w[2]);
            im.line(8, 19, 6, 16, w[1]);
            im.line(12, 19, 15, 21, w[1]);
            im.ell(3.0, 20.0, 1.5, 1.8, rgb(0xe8c890));
            im.set(3, 20, rgb(0xb88a58));
            im.rect(4, 14, 2, 2, rgb(0x6c9c4c));
            im.set(4, 14, rgb(0x90bc68));
            im.outline();
            for y in (3..24).rev() {
                for x in 1..20 {
                    if im.get(x, y) == 0 && [(0, 1), (1, 1), (1, 2)].iter().any(|(a, b)| im.get(x - a, y - b) >> 24 == 255) {
                        im.set(x, y, 0x5a18_2018)
                    }
                }
            }
            return im;
        }
        "stump" => {
            cyl(&mut im, 4, 13, 12, 9, 0x8a6040);
            im.rect(2, 19, 3, 3, w[1]);
            im.rect(15, 19, 3, 3, w[0]);
            im.ell(10.0, 13.0, 6.5, 3.6, rgb(0xe0b880));
            im.ell(10.0, 13.0, 4.2, 2.2, rgb(0xc89860));
            im.ell(10.0, 13.0, 2.0, 1.0, rgb(0xe8c890))
        }
        "bigstump" => {
            im = Img::new(36, 32);
            cyl(&mut im, 6, 14, 24, 15, 0x7a5840);
            im.poly(&[(6.0, 22.0), (1.0, 30.0), (10.0, 30.0)], w[1]);
            im.poly(&[(29.0, 22.0), (35.0, 30.0), (24.0, 30.0)], w[0]);
            im.ell(18.0, 14.0, 12.5, 6.5, rgb(0xd8a870));
            im.ell(18.0, 14.0, 9.0, 4.5, rgb(0xc08e58));
            im.ell(18.0, 14.0, 6.0, 3.0, rgb(0xd8a870));
            im.ell(18.0, 14.0, 2.6, 1.4, rgb(0xa87848));
            for (x, y) in [(8, 17), (11, 24), (26, 20)] {
                im.rect(x, y, 3, 2, rgb(0x78b050));
                im.rect(x + 1, y + 2, 2, 1, rgb(0x588c40))
            }
            im.ball(28.0, 24.0, 3.0, 2.0, 0xd86048)
        }
        "dig" => {
            let c = ramp(0xb88a5c);
            for (x, dy) in [(6, 0), (10, 2), (13, 0)] {
                let s = if (frame as i32 + x) % 2 == 0 { 0 } else { 1 };
                im.line(x, 21, x + s, 16 - dy, c[3]);
                im.line(x + 1, 21, x + s + 1, 17 - dy, c[1]);
                im.set(x + s, 15 - dy, rgb(0xf0d0a0))
            }
        }
        "crate" => {
            let c = [WOOD, 0x7a98a0, 0x8a7a50, 0x8a4a3c, 0x8a7c68][biome.min(4) as usize];
            let r = ramp(c);
            // the lid from above: three boards and a batten across each end
            for y in 0..8 {
                for x in 0..18 {
                    let l = 1.5 - y as f32 * 0.09 - if y % 3 == 2 { 1.0 } else { 0.0 } - if x > 15 { 0.5 } else { 0.0 };
                    let grain = hash(x / 4, y, biome + 3) % 5 == 0;
                    im.set(1 + x, 4 + y, tone(r[2], l - grain as i32 as f32 * 0.4))
                }
            }
            for x in [3, 15] {
                im.rect(x, 4, 2, 8, tone(r[2], 2.2));
                im.rect(x + 2, 5, 1, 7, tone(r[2], 0.1));
                im.set(x, 5, r[0]);
                im.set(x, 10, r[0])
            }
            // the front, set back under the lid and braced
            for y in 0..11 {
                for x in 0..16 {
                    let l = if y == 0 { -2.6 } else { -0.4 - y as f32 * 0.06 } - if y % 4 == 3 { 0.9 } else { 0.0 };
                    im.set(2 + x, 12 + y, tone(r[2], l))
                }
            }
            for k in 0..9 {
                im.rect(5 + k, 21 - k, 2, 1, tone(r[2], 0.7));
                im.set(7 + k, 21 - k, tone(r[2], -1.8))
            }
            for (x, l) in [(2, 0.9), (15, -0.6)] {
                im.rect(x, 13, 3, 10, tone(r[2], l));
                im.rect(x + 2, 13, 1, 10, tone(r[2], l - 1.0));
                im.set(x + 1, 14, r[0]);
                im.set(x + 1, 21, r[0])
            }
            im.rect(2, 22, 16, 1, tone(r[2], -1.8))
        }
        "ladder" => {
            // a shaft in the floor: its rim, the far wall going down into the dark, and the ladder against it
            im = Img::new(24, 28);
            let s = ramp([0x8a7a70, 0x6a8088, 0x74785c, 0x80584c, 0x84848c][biome.min(4) as usize]);
            for y in 8..27 {
                for x in 1..23 {
                    let (dx, dy) = ((x as f32 - 11.5) / 11.0, (y as f32 - 17.0) / 9.6);
                    let d = dx.powi(4) + dy.powi(4);
                    if d > 1.0 {
                        continue;
                    }
                    let (ix, iy) = ((x as f32 - 11.5) / 8.2, (y as f32 - 17.0) / 6.8);
                    let c = if ix.powi(4) + iy.powi(4) > 1.0 {
                        // rim stones, the near ones showing their faces
                        let joint = (x + (y / 4) * 3) % 5 == 0;
                        let l = if y > 24 { -1.6 } else { 0.7 - (dx + dy) * 0.5 } - joint as i32 as f32 * 1.1;
                        tone(s[2], l)
                    } else {
                        let deep = ((y - 10) as f32 / 9.0).clamp(0.0, 1.0);
                        let joint = (y - 10) % 3 == 2 || (x + (y - 10) / 3 * 2) % 5 == 0;
                        mix(tone(s[2], -1.2 - joint as i32 as f32 * 0.9), rgb(0x0c080c), deep)
                    };
                    im.set(x, y, c)
                }
            }
            let sink = |c: u32, y: i32| mix(rgb(c), rgb(0x0c080c), ((y - 12) as f32 / 10.0).clamp(0.0, 0.92));
            for y in 1..23 {
                for x in [7, 15] {
                    im.set(x, y, sink(0xe0a868, y));
                    im.set(x + 1, y, sink(0x9a6438, y))
                }
                if y % 4 == 3 {
                    for x in 9..15 {
                        im.set(x, y, sink(0xd09858, y));
                        im.set(x, y + 1, sink(0x744628, y + 1))
                    }
                }
            }
        }
        "lever" => {
            // an iron box with a slot in its top
            let g = ramp(0x7a7688);
            im.rect(3, 14, 14, 5, g[3]);
            im.rect(3, 14, 14, 1, g[4]);
            im.rect(15, 14, 2, 5, g[2]);
            im.rect(3, 19, 14, 4, g[1]);
            im.rect(3, 19, 1, 4, g[2]);
            im.rect(3, 22, 14, 1, g[0]);
            for x in [5, 14] {
                im.set(x, 20, g[4])
            }
            im.rect(5, 16, 10, 2, rgb(0x2a2630));
            let (x, c) = if on { (15.0, 0x58b878) } else { (5.0, 0xd05848) };
            im.thick(10.0, 16.5, x, 8.0, 1.2, rgb(0x8c8a96));
            im.line(10, 16, x as i32, 8, rgb(0xd8d4e0));
            im.ball(x, 6.5, 2.7, 2.7, c)
        }
        "treasure" => {
            let c = Coffer { w: 20, lid: 11, body: 10, wood: 0xa85c30, metal: 0xe8b83c, bands: &[3, 15], lock: Some(0xf4cc58) };
            c.draw(&mut im, 0, 2)
        }
        "fountain" => {
            im = Img::new(28, 34);
            let g = ramp(0x9c98a4);
            let water = if on { 0x4a4854 } else { 0x4cb0cc };
            // the basin: a round kerb with a face in front, water sunk inside it
            for y in 21..33 {
                for x in 0..28 {
                    let u = (x as f32 - 13.5) / 12.8;
                    let drop = (1.0 - u * u).max(0.0).sqrt() * 5.4;
                    if u.abs() <= 1.0 && (y as f32) < 27.0 + drop - 0.6 {
                        let joint = (x + 2) % 6 == 0;
                        im.set(x, y, tone(g[2], -0.2 - (u + 0.5).max(0.0) * 1.4 - joint as i32 as f32 * 0.9))
                    }
                }
            }
            im.ell(14.0, 23.0, 13.0, 5.8, g[3]);
            im.ell(13.4, 22.6, 12.0, 5.0, g[4]);
            im.ell(14.0, 23.4, 10.6, 4.4, g[0]);
            im.ell(14.0, 24.0, 10.0, 3.7, rgb(water));
            if !on {
                im.ell(14.0, 25.4, 7.0, 1.6, rgb(0x78cfe0));
                im.ell(14.0, 24.4, 4.6, 1.6, rgb(0xb4ecf4))
            }
            // the stem, and the bowl it fills first
            cyl(&mut im, 11, 12, 6, 13, 0x9c98a4);
            im.ell(14.0, 13.6, 7.4, 3.2, g[1]);
            im.ell(14.0, 12.0, 7.4, 3.0, g[4]);
            im.ell(14.0, 12.2, 6.0, 2.1, rgb(if on { 0x4a4854 } else { 0x78cfe0 }));
            im.ball(14.0, 8.2, 2.8, 3.6, 0xb8b4bc);
            if !on {
                let o = (frame % 2) as i32;
                for x in [7, 20] {
                    im.rect(x, 13 + o, 1, 10, rgb(0xc8f4ff));
                    im.rect(x + 1, 14 - o, 1, 9, rgb(0x78d8f0))
                }
            }
        }
        "lift" => {
            im = Img::new(26, 42);
            let (t, g) = (ramp(0x8a6a4a), ramp(0x8a8894));
            // the cage inside: its back wall, and a floor coming forward
            im.rect(4, 12, 18, 20, rgb(0x2a2430));
            for x in [7, 12, 17] {
                im.rect(x, 12, 1, 18, rgb(0x443c48))
            }
            for y in 0..7 {
                im.rect(
                    4 - (y > 3) as i32,
                    30 + y,
                    18 + 2 * (y > 3) as i32,
                    1,
                    tone(t[2], 0.6 - (y % 3 == 2) as i32 as f32 * 1.2),
                )
            }
            im.rect(3, 37, 20, 3, g[1]);
            im.rect(3, 37, 20, 1, g[3]);
            // posts, and a roof seen from above
            for x in [2, 21] {
                beam(&mut im, x, 11, 3, 28, 0x8a6a4a)
            }
            im.rect(5, 12, 16, 2, rgb(0x16101a));
            for y in 0..8 {
                let l = 1.5 - y as f32 * 0.12 - (y % 3 == 2) as i32 as f32;
                im.rect(1, 2 + y, 24, 1, tone(t[2], l));
                im.rect(23, 2 + y, 2, 1, tone(t[2], l - 0.7))
            }
            im.rect(1, 10, 24, 2, t[1]);
            im.rect(1, 11, 24, 1, t[0]);
            // the wheel it hangs from
            im.ell(13.0, 5.0, 4.6, 2.8, g[1]);
            im.ell(13.0, 4.4, 4.6, 2.6, g[3]);
            im.ell(13.0, 4.4, 2.4, 1.2, g[0]);
            // a gate to the waist
            for x in [6, 9, 13, 16, 19] {
                im.rect(x, 24, 1, 13, g[2])
            }
            im.rect(5, 23, 16, 1, g[4]);
            im.rect(5, 24, 16, 1, g[1]);
            im.rect(5, 36, 16, 1, g[2]);
            im.rect(21, 20, 4, 7, rgb(0x5a586a));
            im.rect(21, 20, 4, 1, rgb(0x8a88a0));
            im.set(22, 22, rgb(0x60d080));
            im.set(22, 24, rgb(0xe06850))
        }
        _ => {}
    }
    if kind != "dig" {
        im.outline()
    }
    im
}

/// Tilled soil, run together with its neighbours and frayed into the grass where it ends. `near` has a bit for each
/// neighbour that is tilled too, clockwise from the one above. `wet` says whether it is watered, and `dry` which of the
/// tiles above, right, below and left are tilled but not watered: the damp fades out towards those. `cell` is one of
/// four, so that edges don't repeat from tile to tile.
pub fn soil(near: u8, wet: bool, dry: u8, cell: u8, fert: bool) -> Img {
    let mut im = Img::new(16, 16);
    let (dull, damp) = (rgb(0xb07c4c), rgb(0x7e5136));
    let has = |i: u8| near >> (i % 8) & 1 != 0;
    let (cx, cy) = ((cell % 2) as i32 * 16, (cell / 2) as i32 * 16);
    for y in 0..16 {
        for x in 0..16 {
            let (wx, wy) = (x + cx, y + cy);
            // how far in from each side
            let side = [y, 15 - x, 15 - y, x].map(|d| d as f32);
            let mut d = 99.0f32;
            for i in 0..4u8 {
                let (a, b) = (side[i as usize], side[(i as usize + 1) % 4]);
                let (open_a, open_b) = (!has(i * 2), !has(i * 2 + 2));
                if open_a {
                    // blades of grass hang over it above and below, and it crumbles away at the sides
                    let fray = if i % 2 == 0 { hash(wx / 2, i as i32, 51) % 3 } else { hash(wy / 3, i as i32, 52) % 2 };
                    let along = if i % 2 == 0 { wx } else { wy } as f32 / 32.0 * std::f32::consts::TAU;
                    let bow = 1.1 + (along + i as f32).sin() * 0.9 + (along * 3.0 + i as f32 * 2.0).sin() * 0.6;
                    d = d.min(a - 0.3 - bow - fray as f32 * 0.6)
                }
                if open_a && open_b && a < 7.0 && b < 7.0 {
                    d = d.min(5.6 - (7.0 - a).hypot(7.0 - b))
                }
                if !open_a && !open_b && !has(i * 2 + 1) {
                    d = d.min(a.hypot(b) - 2.2)
                }
            }
            if d < 0.0 {
                // the grass is trodden and muddied where it meets it
                if d >= -1.0 {
                    im.set(x, y, 0x78243c14)
                } else if d >= -2.0 && (wx + wy) % 2 == 0 {
                    im.set(x, y, 0x38243c14)
                }
                continue;
            }
            let mut w = if wet { 1.0f32 } else { 0.0 };
            for i in 0..4 {
                if wet && dry >> i & 1 != 0 {
                    let edge = side[i] - (hash(if i % 2 == 0 { wx / 3 } else { wy / 3 }, i as i32, 53) % 3) as f32;
                    w *= ((edge + (wx + wy).rem_euclid(2) as f32) / 5.0).clamp(0.0, 1.0)
                }
            }
            let base = mix(dull, damp, (w * 3.0).round() / 3.0);
            // the furrows run out before the edge does
            let row = (wy + (hash(wx / 4, 0, 6) % 2) as i32).rem_euclid(4);
            let mut l = [-0.9, 0.5, 0.2, -0.3][row as usize] * if d < 3.0 { 0.35 } else { 1.0 };
            match hash(wx, wy, 31) % 23 {
                0 => l = 0.9,
                1 => l = -1.0,
                _ => {}
            }
            // in the shade of the turf along the top and the left, and lit along the bottom
            let lip = !has(0) && y < 6 || !has(6) && x < 5;
            if d < 1.5 {
                l = if lip { -1.7 } else { -0.8 }
            }
            im.set(x, y, tone(base, l))
        }
    }
    if fert {
        for i in 0..7 {
            let (x, y) = ((hash(i, 1, 8) % 12) as i32 + 2, (hash(i, 2, 8) % 12) as i32 + 2);
            im.over(x, y, rgb(0xe8e0b0))
        }
    }
    im
}

/// What comes up on a bed left empty: a few shoots, then tufts, then more green than brown. `v` is any number.
pub fn overgrown(wild: u8, season: usize, v: u32) -> Img {
    let mut im = Img::new(16, 20);
    let g = ramp([0x68ac40, 0x4a943c, 0xa88638, 0xa8b8b8][season]);
    let n = [0, 5, 11, 19][wild.min(3) as usize];
    // further down is nearer, so it goes on top
    let mut at: Vec<_> = (0..n)
        .map(|i| {
            let h = hash(i, v as i32, 61);
            (6 + (h / 16 % 13) as i32, 1 + (h % 14) as i32, h)
        })
        .collect();
    at.sort();
    for (y, x, h) in at {
        let tall = 1 + wild as i32 + (h / 512 % 3) as i32;
        let lean = (h / 2048 % 3) as i32 - 1;
        im.line(x, y, x + lean, y - tall, g[1 + (h / 64 % 2) as usize]);
        im.line(x + 1, y, x + 1, y - tall / 2, g[2]);
        im.set(x + lean, y - tall, g[3])
    }
    im
}

/// Which way a fence runs on from a post: left 1, right 2, up 4, down 8.
pub fn fence_ties(on: impl Fn(i32, i32) -> bool) -> u8 {
    [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().enumerate().map(|(n, d)| (on(d.0, d.1) as u8) << n).sum()
}

/// A line under and to the right of light timber, and no more: drawn all round, it would be thicker than the rails.
fn undercut(im: &mut Img) {
    let s = im.clone();
    for (x, y) in (0..s.h).flat_map(|y| (0..s.w).map(move |x| (x, y))).filter(|p| !s.on(p.0, p.1)) {
        for (dx, dy) in [(0, -1), (-1, 0)] {
            if s.on(x + dx, y + dy) {
                im.set(x, y, tone(s.get(x + dx, y + dy), if dy < 0 { -2.4 } else { -1.6 }));
                break;
            }
        }
    }
}

/// The rails that run from a post to the next one up the screen, seen from their end. They go behind this post and in front of the other.
pub fn fence_run(col: u32) -> Img {
    let mut im = Img::new(5, 22);
    let r = ramp(col);
    for (x, y, h) in [(1, 1, 20), (3, 1, 20)] {
        im.rect(x, y, 1, h, r[if x == 1 { 3 } else { 1 }]);
    }
    im.rect(2, 1, 1, 20, r[2]);
    im
}

/// One post with its rails to the sides; see [`fence_ties`]. Where the fence turns, the post is a stouter one with a cap.
pub fn fence(mask: u8, col: u32) -> Img {
    let mut im = Img::new(18, 22);
    let r = ramp(col);
    for y in [8, 14] {
        for (bit, x) in [(1, 0), (2, 9)] {
            if mask & bit != 0 {
                im.rect(x, y, 9, 1, r[3]);
                im.rect(x, y + 1, 9, 1, r[2]);
            }
        }
    }
    let (x, w) = if mask & 3 != 0 && mask & 12 != 0 { (6, 5) } else { (7, 4) };
    im.rect(x, 4, w, 17, r[2]);
    im.rect(x, 4, 1, 17, r[3]);
    im.rect(x + w - 1, 4, 1, 17, r[1]);
    im.rect(x, 3, w, 1, r[4]);
    im.rect(x, 20, w, 1, r[1]);
    undercut(&mut im);
    im
}

/// A tile of cobbled path. The pattern repeats every four tiles, so `tx` and `ty` say which part this is; `open` has a bit for each side (north, east, south, west) where the paving ends.
pub fn cobbles(open: u32, tx: i32, ty: i32) -> Img {
    const CELLS: i32 = 11;
    const SIZE: f32 = 64.0 / CELLS as f32;
    let mut im = Img::new(16, 16);
    let stone = |cx: i32, cy: i32| {
        let (a, b) = (cx.rem_euclid(CELLS), cy.rem_euclid(CELLS));
        let j = |k: u32| (hash(a, b, k) % 100) as f32 / 100.0 - 0.5;
        // every other row is set half a stone along
        let x = (cx as f32 + 0.5 + j(501) * 0.45 + (b & 1) as f32 * 0.5) * SIZE;
        let y = (cy as f32 + 0.5 + j(502) * 0.4) * SIZE;
        (x, y, hash(a, b, 503))
    };
    let edge = |x: f32, y: f32| {
        // how far inside the paving a point is, counting only the sides where it ends
        let (l, t) = (tx as f32 * 16.0, ty as f32 * 16.0);
        let d = [y - t, l + 16.0 - x, t + 16.0 - y, x - l];
        (0..4).filter(|k| open >> k & 1 == 1).map(|k| d[k]).fold(99.0, f32::min)
    };
    for py in 0..16 {
        for px in 0..16 {
            let (x, y) = ((tx * 16 + px) as f32 + 0.5, (ty * 16 + py) as f32 + 0.5);
            let (gx, gy) = ((x / SIZE).floor() as i32, (y / SIZE).floor() as i32);
            let (mut best, mut next) = ((99.0f32, (0.0, 0.0, 0u32)), 99.0f32);
            for b in -1..=1 {
                for a in -2..=1 {
                    let s = stone(gx + a, gy + b);
                    let d = ((x - s.0) * 0.92).hypot((y - s.1) * 1.12);
                    if d < best.0 {
                        next = best.0;
                        best = (d, s)
                    } else {
                        next = next.min(d)
                    }
                }
            }
            let (d, (sx, sy, h)) = best;
            // a stone goes in whole or not at all, so the border is as ragged as the stones
            let inside = edge(sx, sy);
            if inside < 1.6 || inside < 3.4 && h % 4 == 0 {
                continue;
            }
            let c = if next - d < 1.15 || d > 3.7 {
                // earth in the joints, moss in some of them
                if d > 4.4 && inside < 5.0 {
                    continue;
                }
                match hash(tx * 16 + px, ty * 16 + py, 504) % 7 {
                    0 | 1 => rgb(0x6c7a4c),
                    2 => rgb(0x7c8c54),
                    _ => rgb(0x645c50),
                }
            } else {
                let base = ramp([0xa8a294, 0x9a9890, 0xb0a48c, 0x8e9490, 0xa4988a, 0xb8b0a0][(h >> 4) as usize % 6]);
                let lean = (x - sx) + (y - sy) * 1.3;
                base[if lean < -2.2 {
                    4
                } else if lean < 0.6 {
                    3
                } else if lean < 2.6 {
                    2
                } else {
                    1
                }]
            };
            im.set(px, py, c)
        }
    }
    im
}
