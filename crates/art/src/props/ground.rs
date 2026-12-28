//! What grows on or is laid on a single tile.
use super::*;
use crate::coffer::Coffer;

/// A growing crop, 20x36 (gourds and heads are wider at the base).
pub fn weed(v: u8, season: usize) -> Img {
    let mut im = Img::new(18, 18);
    let g = ramp([0x5a9c40, 0x4a8a3c, 0xa8803c, 0x98a898][season]);
    match v {
        0 => {
            for (dx, h) in [(-6, 8), (-3, 12), (0, 14), (3, 11), (6, 8)] {
                im.line(9, 17, 9 + dx, 17 - h, g[2 + (dx.abs() % 2) as usize]);
                im.line(10, 17, 10 + dx, 17 - h, g[1])
            }
        }
        1 => {
            for (x, y) in [(5.0, 12.0), (13.0, 12.0), (9.0, 8.0)] {
                im.ball(x, y, 4.2, 3.6, [0x5a9c40, 0x4a8a3c, 0xa8803c, 0x98a898][season])
            }
            for (x, y) in [(4, 9), (12, 9), (9, 5)] {
                im.rect(x, y, 2, 2, rgb([0xf0a0d0, 0xb080e0, 0xd05840, 0xd8e8f8][season]))
            }
        }
        _ => {
            im.line(9, 17, 9, 6, g[1]);
            for y in [7, 10, 13] {
                im.poly(&[(9.0, y as f32), (3.0, y as f32 - 3.0), (4.0, y as f32 + 2.0)], g[3]);
                im.poly(&[(10.0, y as f32), (16.0, y as f32 - 3.0), (15.0, y as f32 + 2.0)], g[2])
            }
            im.rect(8, 3, 3, 3, rgb([0xffe060, 0xffffff, 0xd87838, 0xe8f0f8][season]))
        }
    }
    if v == 1 {
        im.outline()
    }
    im
}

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
            im.thick(3.0, 19.0, 16.0, 14.0, 1.6, w[2]);
            im.line(3, 20, 16, 15, w[1]);
            im.line(9, 17, 7, 12, w[2]);
            im.line(12, 15, 15, 10, w[1]);
            im.ell(3.5, 19.5, 1.6, 1.6, rgb(0xe8c890));
            im.rect(14, 9, 2, 2, rgb(0x7ab850))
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

/// Tilled soil with neighbours joined up. mask bits: 1 up, 2 right, 4 down, 8 left.
pub fn soil(mask: u8, wet: bool, fert: bool) -> Img {
    let mut im = Img::new(16, 16);
    let r = ramp(if wet { 0x74492f } else { 0xb07c4c });
    for y in 0..16 {
        for x in 0..16 {
            let edge = |on: bool, d: i32| on || d > (hash(x / 2 + y / 2, d, 3) % 2) as i32;
            if !(edge(mask & 1 != 0, y) && edge(mask & 8 != 0, x) && edge(mask & 2 != 0, 15 - x) && edge(mask & 4 != 0, 15 - y)) {
                continue;
            }
            let k = (y + (hash(x / 4, 0, 6) % 2) as i32) % 5;
            let l = match k {
                0 => 1,
                1 => 3,
                2 => 2,
                3 => 2,
                _ => 1,
            };
            im.set(
                x,
                y,
                if hash(x, y, 31) % 23 == 0 {
                    r[3]
                } else if hash(x, y, 37) % 19 == 0 {
                    r[1]
                } else {
                    r[l]
                },
            );
            if (mask & 1 == 0 && y < 3) || (mask & 8 == 0 && x < 3) {
                im.set(x, y, r[0])
            }
        }
    }
    if fert {
        for i in 0..7 {
            im.over((hash(i, 1, 8) % 16) as i32, (hash(i, 2, 8) % 16) as i32, rgb(0xe8e0b0))
        }
    }
    im
}

/// mask bits: 1 left, 2 right.
pub fn fence(mask: u8, col: u32) -> Img {
    let mut im = Img::new(18, 22);
    let c = col;
    for y in [9, 15] {
        if mask & 1 != 0 {
            beam(&mut im, 0, y, 9, 3, c)
        }
        if mask & 2 != 0 {
            beam(&mut im, 9, y, 9, 3, c)
        }
    }
    beam(&mut im, 7, 5, 4, 16, c);
    im.rect(7, 4, 4, 1, ramp(c)[4]);
    im.rect(8, 3, 2, 1, ramp(c)[3]);
    let l = mask & 1 != 0;
    let r = mask & 2 != 0;
    im.outline();
    if l {
        for y in 0..22 {
            if y < 8 || y > 18 {
                im.set(0, y, 0)
            }
        }
    }
    if r {
        for y in 0..22 {
            if y < 8 || y > 18 {
                im.set(17, y, 0)
            }
        }
    }
    im
}
