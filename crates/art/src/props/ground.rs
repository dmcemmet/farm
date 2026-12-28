//! What grows on or is laid on a single tile.
use super::*;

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
            im.rect(2, 7, 16, 15, r[2]);
            for k in 0..3 {
                im.rect(2, 7 + k * 5, 16, 1, r[3]);
                im.rect(2, 11 + k * 5, 16, 1, r[1])
            }
            im.line(4, 20, 15, 9, r[3]);
            im.line(5, 20, 16, 9, r[1]);
            beam(&mut im, 2, 7, 3, 15, c);
            beam(&mut im, 15, 7, 3, 15, c);
            im.rect(2, 5, 16, 2, r[4])
        }
        "ladder" => {
            im.rect(2, 6, 16, 16, rgb(0x120c1c));
            im.rect(1, 5, 18, 2, rgb(0x6a6478));
            im.rect(1, 21, 18, 2, rgb(0x4a4458));
            beam(&mut im, 5, 3, 2, 19, 0xc89058);
            beam(&mut im, 13, 3, 2, 19, 0xc89058);
            for y in [6, 10, 14, 18] {
                im.rect(7, y, 6, 1, w[4]);
                im.rect(7, y + 1, 6, 1, w[1])
            }
        }
        "lever" => {
            im.rect(4, 17, 12, 5, rgb(0x7a7688));
            im.rect(4, 17, 12, 1, rgb(0xb0acc0));
            im.rect(8, 15, 4, 3, rgb(0x4a4658));
            if on {
                im.thick(10.0, 16.0, 15.0, 8.0, 1.0, rgb(0xc8c4d4));
                im.ball(15.0, 7.0, 2.5, 2.5, 0x58d878)
            } else {
                im.thick(10.0, 16.0, 5.0, 8.0, 1.0, rgb(0xc8c4d4));
                im.ball(5.0, 7.0, 2.5, 2.5, 0xe84848)
            }
        }
        "treasure" => {
            beam(&mut im, 2, 12, 16, 10, 0xa85c30);
            im.ell_with(10.0, 12.0, 8.0, 6.0, |_, dy, _, y| if dy > 0.0 { 0 } else { ramp(0xc87840)[if y < 8 { 3 } else { 2 }] });
            for x in [4, 14] {
                im.rect(x, 7, 2, 15, rgb(0xf0c040));
                im.rect(x + 1, 7, 1, 15, rgb(0xb88420))
            }
            im.rect(2, 12, 16, 1, rgb(0xf0c040));
            im.rect(8, 11, 4, 5, rgb(0xffe080));
            im.rect(9, 13, 2, 2, rgb(0x4a2c20))
        }
        "fountain" => {
            im = Img::new(28, 34);
            im.ell(14.0, 26.0, 12.5, 6.0, rgb(0x8a88a0));
            im.ell(14.0, 24.5, 12.5, 6.0, rgb(0xb8b4cc));
            im.ell(14.0, 24.5, 10.0, 4.4, rgb(if on { 0x5a586a } else { 0x58c8e8 }));
            if !on {
                im.ell(12.0, 24.0, 5.0, 1.6, rgb(0xa8f0ff))
            }
            cyl(&mut im, 11, 12, 6, 13, 0xb8b4cc);
            im.ell(14.0, 12.0, 6.5, 3.0, rgb(0xd0cce0));
            im.ball(14.0, 7.0, 3.0, 3.6, 0xd8d4e8);
            if !on {
                let o = (frame % 2) as i32;
                for x in [7, 20] {
                    im.rect(x, 13 + o, 1, 10, rgb(0xc8f4ff));
                    im.rect(x + 1, 14 - o, 1, 9, rgb(0x78d8f0))
                }
            }
        }
        "lift" => {
            im = Img::new(24, 38);
            im.rect(2, 6, 20, 30, rgb(0x2a2434));
            beam(&mut im, 2, 4, 3, 32, 0x8a6a4a);
            beam(&mut im, 19, 4, 3, 32, 0x8a6a4a);
            beam(&mut im, 0, 2, 24, 4, 0x9a7a54);
            for x in [8, 12, 16] {
                im.rect(x, 12, 1, 21, rgb(0x8a88a0))
            }
            im.rect(5, 12, 14, 1, rgb(0xb0aec0));
            im.rect(5, 22, 14, 1, rgb(0xb0aec0));
            im.rect(5, 33, 14, 2, rgb(0x6a6878));
            im.line(12, 6, 12, 12, rgb(0xd0c8b0));
            im.rect(19, 18, 4, 6, rgb(0x5a586a));
            im.set(20, 20, rgb(0x60f080));
            im.set(20, 22, rgb(0xf06050))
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
            let edge = |on: bool, d: i32| on || d >= 1 + (hash(x / 2 + y / 2, d, 3) % 2) as i32;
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
