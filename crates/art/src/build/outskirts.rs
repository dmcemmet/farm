//! Houses and workshops round the edges, and the harbour.
use super::*;

pub(super) fn smithy(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 60;
    let wy = h - wall_h;
    b.chimney(118, 9, 40);
    b.chimney(120, 9, 40);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0x8a8490);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xa8a0a8, true);
    b.roof(1, 28, w - 2, wy - 26, 8, 0x5a4a54, Tile::Slab, Pitch::Plain);
    // open forge bay
    b.im.rect(98, h - 46, 44, 46, rgb(0x2a1c28));
    b.beam(96, h - 48, 48, 4, 0x6a4a38);
    b.beam(96, h - 46, 3, 46, 0x6a4a38);
    b.beam(141, h - 46, 3, 46, 0x6a4a38);
    // the hearth at the back under its hood, and the anvil before it
    for y in 0..18 {
        for x in 0..42 {
            let edge = y % 5 == 4 || (x + y / 5 % 2 * 4) % 8 == 7;
            b.im.set(99 + x, h - 44 + y, tone(rgb(0x4c3a3c), if edge { -1.2 } else { 0.0 }))
        }
    }
    let s = rgb(0x7c7680);
    b.im.poly(
        &[(110.0, h as f32 - 44.0), (128.0, h as f32 - 44.0), (134.0, h as f32 - 35.0), (104.0, h as f32 - 35.0)],
        tone(s, -0.4),
    );
    b.im.poly(
        &[(110.0, h as f32 - 44.0), (115.0, h as f32 - 44.0), (112.0, h as f32 - 35.0), (104.0, h as f32 - 35.0)],
        tone(s, 0.8),
    );
    b.im.rect(103, h - 36, 32, 2, tone(s, 1.2));
    b.im.rect(103, h - 34, 32, 1, tone(s, -2.0));
    b.im.rect(105, h - 33, 28, 11, rgb(0x2c1c20));
    for (x, t, c) in [
        (111, 6, 0xc84c28u32),
        (126, 6, 0xc84c28),
        (118, 9, 0xd85c2c),
        (114, 6, 0xf0943c),
        (122, 7, 0xf0943c),
        (118, 6, 0xffd870),
    ] {
        let (x, y) = (x as f32, h as f32 - 21.0);
        b.im.blob(
            &[(x - 3.0, y), (x - 2.4, y - t as f32 * 0.5), (x, y - t as f32 - 1.0), (x + 2.4, y - t as f32 * 0.5), (x + 3.0, y)],
            rgb(c),
        )
    }
    for k in 0..12 {
        let c = [0x4a2824u32, 0xd8582c, 0xf8a848][k as usize % 3];
        b.im.ell(107.5 + k as f32 * 2.2, h as f32 - 21.6 + (k % 2) as f32, 1.8, 1.3, rgb(c))
    }
    b.im.rect(103, h - 21, 32, 3, tone(s, 1.0));
    b.im.rect(103, h - 18, 32, 9, s);
    for y in 0..9 {
        for x in 0..32 {
            if y % 5 == 4 || (x + y / 5 * 4) % 9 == 8 {
                b.im.set(103 + x, h - 18 + y, tone(s, -1.4))
            }
        }
    }
    b.im.rect(99, h - 9, 42, 9, rgb(0x4a4048));
    b.im.rect(99, h - 9, 42, 1, rgb(0x342c34));
    b.lights.push((118, h - 24));
    b.put("anvil", 0, 119, h);
    b.sign(dx - 18, wy + 26, "anvil");
    b.window(24, wy + 14, 16, 14, 0x8a6a50, None);
    b.door(dx, h, 0x7a4a38, false);
    b.dormer(32, 36, 0x8a8490, 0x5a4a54, 0x8a6a50);
    b.vane(76, 25, "arrow");
    b.seasonal(dx, h);
    b.lantern(dx - 7, h - 38);
    b.put("tools", 0, 40, h - 6);
    b.put("coal", 0, 21, h);
}

pub(super) fn carpenter(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 60;
    let wy = h - wall_h;
    b.chimney(123, 17, 28);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Log, 0xb07848);
    b.roof(1, 28, w - 2, wy - 26, 10, 0x5a7a4a, Tile::Shake, Pitch::Plain);
    b.gable(40, 24, 28, 42, Wall::Log, 0xb07848, 0x5a7a4a);
    b.dormer(120, 36, 0xc08850, 0x5a7a4a, 0xe8d0a0);
    b.vane(84, 25, "arrow");
    b.window(34, 46, 12, 12, 0xe8d0a0, None);
    for x in [31, 111] {
        b.window(x, wy + 13, 18, 15, 0xe8d0a0, None);
        b.planter(x - 1, wy + 31, 20)
    }
    b.sign(dx + 8, wy + 15, "saw");
    b.door(dx, h, 0xa86038, false);
    b.lantern(dx - 6, h - 38);
    b.seasonal(dx, h);
    b.put("planks", 0, 128, h);
    b.put("trestle", 0, 26, h);
    b.put("logs", 0, 49, h);
}

pub(super) fn ranch(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(25, 19, 24);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0xe8c078);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf8f0e0, false);
    b.roof(1, 28, w - 2, wy - 26, 10, 0x8a5a3c, Tile::Bands, Pitch::Flare);
    b.gable(120, 22, 28, 42, Wall::Plank, 0xe8c078, 0x8a5a3c);
    b.im.rect(112, 44, 16, 14, rgb(0x5a3828));
    b.im.ell(120.0, 54.0, 7.0, 5.0, rgb(0xe8c858));
    b.beam(110, 43, 20, 2, 0xf8f0e0);
    for x in [32, 112] {
        b.window(x, wy + 13, 16, 14, 0xf8f0e0, Some(0xb85040));
        b.planter(x - 2, wy + 30, 20)
    }
    b.awning(dx - 7, h - 46, 30, 8, 0x8a5a3c, 0x9a6a48);
    b.sign(dx + 8, wy + 13, "hen");
    b.door(dx, h, 0xb85040, false);
    b.vane(70, 25, "hen");
    b.dormer(40, 36, 0xe8c078, 0x9a6848, 0xf8f0e0);
    b.lantern(dx + 19, h - 37);
    b.seasonal(dx, h);
    b.put("bale", 0, 130, h);
    b.roses(&[(11, h - 2), (12, h - 34), (12, h - 52), (24, h - 54)], 0xffe070);
}

pub(super) fn beachhut(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(19, 15, 24);
    b.wall(x0 + 4, wy, iw - 8, wall_h - 3, Wall::Plank, 0x8ab8c0);
    b.corners(x0 + 4, wy, iw - 8, wall_h - 3, 0xf4f4ec, false);
    b.roof(1, 24, w - 2, wy - 20, 8, 0xd8b468, Tile::Thatch, Pitch::Plain);
    for x in [36, 106] {
        b.window(x, wy + 13, 18, 15, 0xf8f4e8, Some(0xf0f0e8));
    }
    b.sign(dx + 8, wy + 18, "fish");
    // stilts, net and life ring
    for x in [16, 50, 94, 122] {
        b.beam(x, h - 6, 4, 6, 0x7a5a44)
    }
    for i in 0..14 {
        for j in 0..14 {
            if (i + j) % 4 == 0 || (i - j + 20) % 4 == 0 {
                b.im.set(14 + i, wy + 24 + j, rgb(0xd8ccb0))
            }
        }
    }
    b.put("ring", 0, 22, wy + 42);
    b.door(dx, h, 0xe07850, false);
    b.vane(100, 21, "fish");
    b.lantern(dx - 6, h - 37);
    b.dormer(45, 30, 0xa8ccd0, 0xd8b468, 0xf8f4e8);
    b.im.rect(22, h - 17, 38, 2, rgb(0x8a6a4c));
    b.im.rect(22, h - 17, 38, 1, rgb(0xc0a078));
    for (k, c) in [0xc85044, 0xe0d8c4, 0x4c88a8, 0xd8a844].into_iter().enumerate() {
        b.put("float", c, 27 + k as i32 * 9, h)
    }
    b.put("planks", 0, 112, h);
}

pub(super) fn harbour(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 62;
    let wy = h - wall_h;
    b.chimney(23, 15, 28);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0x6a8a94);
    b.wall(x0 + 2, h - 14, iw - 4, 14, Wall::Stone, 0x98948c);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf0ece0, false);
    b.roof(1, 32, w - 2, wy - 30, 10, 0x5a5450, Tile::Board, Pitch::Plain);
    b.gable(117, 26, 29, 46, Wall::Plank, 0x7a9aa4, 0x5a5450);
    // hoist over the loft doors
    b.im.rect(108, 47, 18, 18, rgb(0x5a3a28));
    b.beam(109, 48, 8, 17, 0xb07a4c);
    b.beam(117, 48, 8, 17, 0xa06a40);
    b.beam(115, 38, 5, 4, 0x6a4a34);
    b.im.rect(117, 42, 1, 9, rgb(0xd8c8a0));
    b.im.rect(116, 50, 3, 3, rgb(0x5a5a66));
    b.dormer(34, 38, 0x7a9aa4, 0x5a5450, 0xf0ece0);
    b.vane(74, 29, "fish");
    for x in [26, 99, 120] {
        b.window(x, wy + 14, 15, 14, 0xf0ece0, None)
    }
    b.sign(dx + 8, wy + 17, "anchor");
    b.door(dx, h, 0xb85a40, false);
    b.lantern(dx - 7, h - 38);
    b.seasonal(dx, h);
    // life ring, coil of rope, buoys
    b.put("ring", 0, 53, wy + 35);
    b.put("rope", 0, 32, h);
    b.im.rect(105, h - 19, 28, 1, rgb(0xa88c68));
    for (k, c) in [0xc85044, 0xe0d8c4, 0xd8a844].into_iter().enumerate() {
        b.put("float", c, 110 + k as i32 * 9, h - 2)
    }
}

pub(super) fn netloft(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 56;
    let wy = h - wall_h;
    b.chimney(17, 14, 24);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Plank, 0xc8785a);
    b.corners(x0 + 3, wy, iw - 6, wall_h, 0xf4ecdc, false);
    b.roof(1, 28, w - 2, wy - 26, 9, 0x6a6460, Tile::Board, Pitch::Broken);
    b.gable(93, 25, 21, 34, Wall::Plank, 0xd08a68, 0x6a6460);
    b.window(87, 42, 12, 11, 0xf4ecdc, None);
    b.dormer(35, 34, 0xd08a68, 0x6a6460, 0xf4ecdc);
    for x in [27, 85] {
        b.window(x, wy + 12, 16, 14, 0xf4ecdc, Some(0x4a6a78))
    }
    // nets drying along the eaves
    for i in 0..46 {
        let sag = ((i % 23) as f32 / 23.0 * PI).sin() * 5.0;
        for j in 0..6 + sag as i32 {
            if (i + j) % 7 == 0 || (i - j + 70) % 7 == 0 {
                b.im.set(74 + i, wy + 1 + j, rgb(0xdcd0b0))
            }
        }
    }
    for i in [74, 97, 119] {
        b.im.ball(i as f32, wy as f32 + 2.0, 2.0, 2.0, 0xe0a040)
    }
    b.door(dx, h, 0x4a6a78, false);
    b.lantern(dx + 19, h - 38);
    b.seasonal(dx, h);
    b.put("crate", 3, 30, h);
}

pub(super) fn gablehouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(97, 12, 30);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Timber, 0xf0e4c8);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0x7a5a44, false);
    b.roof(1, 30, w - 2, wy - 28, 9, 0x5a8078, Tile::Zigzag, Pitch::Broken);
    b.gable(dx + 8, 14, 38, 58, Wall::Timber, 0xf0e4c8, 0x5a8078);
    // a clock without a hurry
    b.im.ell(dx as f32 + 8.0, 41.0, 8.0, 8.0, rgb(0x7a5a44));
    b.im.ell(dx as f32 + 8.0, 41.0, 6.4, 6.4, rgb(if lit { 0xffe8a8 } else { 0xfaf4e4 }));
    b.im.line(dx + 8, 41, dx + 8, 36, rgb(0x302830));
    b.im.line(dx + 8, 41, dx + 11, 43, rgb(0x302830));
    for x in [22, 89] {
        b.window(x, wy + 13, 17, 15, 0x7a5a44, Some(0xd89a50));
        b.planter(x - 1, wy + 31, 19)
    }
    b.door(dx, h, 0xd08a40, true);
    b.lantern(dx - 7, h - 38);
    b.seasonal(dx, h);
    b.vane(dx + 8, 11, "arrow");
    b.ivy(x0 + 4, wy, 12, 40, 7);
    // an easel by the step
    b.put("easel", 0, 90, h);
}

pub(super) fn lamphouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 56;
    let wy = h - wall_h;
    b.chimney(19, 14, 24);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Stone, 0xd0c4b0);
    b.corners(x0 + 3, wy, iw - 6, wall_h, 0xb0785c, true);
    b.roof(1, 24, w - 2, wy - 22, 9, 0x4a7a70, Tile::Seam, Pitch::Flare);
    b.gable(93, 22, 20, 32, Wall::Stone, 0xd0c4b0, 0x4a7a70);
    b.im.ell(93.0, 42.0, 5.5, 5.5, rgb(0xb0785c));
    b.im.ell(93.0, 42.0, 4.0, 4.0, rgb(if lit { 0xffe08a } else { 0x8ab4bc }));
    b.im.rect(93, 38, 1, 8, rgb(0xb0785c));
    b.im.rect(89, 42, 8, 1, rgb(0xb0785c));
    for x in [27, 86] {
        b.window(x, wy + 13, 15, 14, 0xf4ecdc, Some(0x4a7a70))
    }
    b.sign(dx + 8, wy + 15, "lantern");
    b.door(dx, h, 0x4a7a70, true);
    b.lantern(dx - 7, h - 37);
    b.seasonal(dx, h);
    // broom and oil cans
    b.put("broom", 0, 110, h);
    b.put("can", 0x86684c, 18, h);
    b.put("can", 0x5a7a74, 27, h);
}

pub(super) fn witchhut(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    let moss = [0x6c9440u32, 0x587f3c, 0x86803c, 0x64784c][b.season];
    b.chimney(87, 17, 40);
    b.wall(x0 + 4, wy, iw - 8, wall_h, Wall::Log, 0x86694c);
    // moss along the tops of the logs, thickest near the ground
    for y in wy..h {
        for x in x0..x0 + iw {
            let low = (y - wy) as f32 / wall_h as f32;
            let c = b.im.get(x, y);
            if c != 0 && noise(x as f32 / 9.0, y as f32 / 5.0, 27) + low * 0.22 > 0.72 {
                b.im.set(x, y, mix(c, tone(rgb(moss), (hf(x / 2, y, 28) - 0.5) * 2.0), 0.72))
            }
        }
    }
    // crooked pointed roof of split shakes, gone green
    let c = ramp(0x6a5a46);
    for j in 0..wy + 4 {
        let t = j as f32 / (wy + 4) as f32;
        let bend = (1.0 - t) * (1.0 - t) * -14.0;
        let half = 2.0 + t.powf(1.25) * (w as f32 / 2.0 - 3.0);
        let cx = w as f32 / 2.0 + bend;
        for x in (cx - half) as i32..=(cx + half) as i32 {
            let d = (x as f32 - cx) / half;
            let k = j % 6;
            let slip = (hf(x / 5, j / 6, 6) * 2.0) as i32;
            let mut l = 0.7 - d * 1.2 + (hf((x + j / 6 * 3) / 5, j / 6, 3) - 0.5) * 1.6;
            if k >= 5 - slip.min(1) {
                l -= 1.6
            }
            if (x + j / 6 % 2 * 3) % 5 == 0 {
                l -= 0.8
            }
            let green = noise(x as f32 / 13.0, j as f32 / 7.0, 31) * 0.7 + noise(x as f32 / 4.0, j as f32 / 3.0, 32) * 0.3;
            let p = if green + t * 0.1 > 0.5 {
                // cushions of it: lit on top, dark under
                let above = noise(x as f32 / 13.0, (j - 2) as f32 / 7.0, 31) * 0.7
                    + noise(x as f32 / 4.0, (j - 2) as f32 / 3.0, 32) * 0.3;
                tone(rgb(moss), (if above + t * 0.1 <= 0.5 { 1.3 } else { 0.0 }) - d * 0.8 + (hf(x / 2, j / 2, 33) - 0.5) * 1.4)
            } else {
                tone(c[2], l)
            };
            b.im.set(x, j + 1, p);
            b.tiles.set(x, j + 1, p)
        }
    }
    for i in 0..w - 6 {
        b.im.set(3 + i, wy + 5, c[0]);
        b.im.set(3 + i, wy + 6, tone(b.im.get(3 + i, wy + 6), -1.4))
    }
    // a round window where there ought to be a loft
    let (rx, ry) = (w as f32 / 2.0 - 2.0, 48.0);
    b.im.ell(rx, ry, 8.6, 8.6, rgb(0x3a2a22));
    b.im.ell(rx, ry, 7.6, 7.6, rgb(0x8c6a48));
    b.im.ell(rx - 0.4, ry - 0.4, 7.2, 7.2, rgb(0xac8658));
    b.im.ell(rx, ry, 5.8, 5.8, rgb(0x3a2a22));
    b.im.ell(rx, ry, 5.0, 5.0, rgb(if lit { 0xffd070 } else { 0x9cc8a4 }));
    b.im.ell(rx - 1.4, ry - 1.4, 2.2, 2.2, rgb(if lit { 0xfff0b8 } else { 0xcce8c8 }));
    b.im.rect(rx as i32, 43, 1, 11, rgb(0x6a4c34));
    b.im.rect(rx as i32 - 5, 48, 11, 1, rgb(0x6a4c34));
    b.lights.push((rx as i32, 48));
    for x in [20, 94] {
        b.window(x, wy + 14, 14, 14, 0x7c5a3c, None)
    }
    b.door(dx, h, 0x5c7448, true);
    b.lantern(dx + 19, h - 36);
    for (x, c) in [(43, 0x7ca858), (50, 0xc0904c)] {
        b.put("herbs", c, x, wy + 30)
    }
    // vines let themselves down from the eaves and climb up from the ground to meet
    let leaf = rgb([0x5c9c44u32, 0x468040, 0xb06834, 0x6c7c64][b.season]);
    let mut strand = |x: i32, y: i32, n: i32, up: bool| {
        let mut x = x;
        for k in 0..n {
            let y = if up { y - k } else { y + k };
            if hash(x, k, 61) % 4 == 0 {
                x += (hash(k, x, 62) % 3) as i32 - 1
            }
            b.im.over(x, y, tone(leaf, -2.4));
            if b.season == 3 && k % 5 != 0 {
                continue;
            }
            let side = if k / 2 % 2 == 0 { -1 } else { 1 };
            if k % 2 == 0 {
                b.im.over(x + side, y, tone(leaf, 0.7));
                b.im.over(x + side * 2, y, tone(leaf, 0.1));
                b.im.over(x + side, y + 1, tone(leaf, -1.2))
            }
            if b.season < 2 && hash(x, k, 63) % 13 == 0 {
                b.im.rect(x, y, 2, 2, rgb(0xe8d8e4));
                b.im.set(x + 1, y + 1, rgb(0xc8a0b0))
            }
        }
    };
    for k in 0..19 {
        let x = 9 + k * 6 + (hash(k, 1, 64) % 4) as i32;
        let door = (dx - 6..dx + 24).contains(&x);
        let glass = (18..38).contains(&x) || (92..110).contains(&x);
        let n = if door {
            7
        } else if glass {
            9
        } else {
            14
        } + (hash(k, 2, 64) % if door || glass { 5 } else { 22 }) as i32;
        strand(x, wy + 3, n, false)
    }
    for (x, n) in [(13, 44), (16, 30), (40, 20), (112, 48), (115, 34), (109, 18), (87, 16)] {
        strand(x, h - 2, n, true)
    }
    for (x, y, n) in [(40, 22, 40), (46, 14, 26), (30, 40, 26), (98, 50, 18)] {
        strand(x, y, n, false)
    }
    // toadstools in the thatch of moss
    for (x, y) in [(34, 50), (38, 53), (97, 58), (76, 36)] {
        b.im.rect(x, y, 2, 3, rgb(0xe4d8bc));
        b.im.rect(x - 1, y - 2, 4, 2, rgb(0xb8583c));
        b.im.rect(x - 1, y - 2, 2, 1, rgb(0xe08c60));
        b.im.rect(x - 1, y, 4, 1, rgb(0x5c3428))
    }
    b.put("cauldron", 0, 41, h);
    b.put("shrooms", 0, 22, h);
    b.put("shrooms", 1, 97, h);
}

pub(super) fn hermitage(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 60;
    let wy = h - wall_h;
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0x9a98a0);
    b.roof(2, 22, w - 4, wy - 20, 14, 0x7a6a50, Tile::Thatch, Pitch::Plain);
    b.im.rect(dx + 2, 4, 12, 18, rgb(0x8a8890));
    b.im.rect(dx + 4, 8, 8, 14, rgb(0x2a2434));
    b.im.ball(dx as f32 + 8.0, 15.0, 3.6, 4.0, 0xe0b040);
    b.im.poly(&[(dx as f32 + 8.0 - 9.0, 6.0), (dx as f32 + 8.0, -2.0), (dx as f32 + 8.0 + 9.0, 6.0)], rgb(0x7a6a50));
    for x in [32, 86] {
        b.window(x, wy + 14, 10, 16, 0x6a6470, None)
    }
    b.door(dx, h, 0x6a5040, true);
    b.ivy(x0 + 2, wy - 6, 26, 54, 12);
    b.lantern(dx + 19, h - 38);
    b.seasonal(dx, h);
}

/// The lamplighter's: crooked, patched, and hung about with lanterns that want mending. `var` 1 once it has been seen to.
pub(super) fn lodge(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, var, lit } = lot;
    let wall_h = 56;
    let wy = h - wall_h;
    let sound = var > 0;
    b.chimney(65, 15, 26);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Plaster, if sound { 0xe4d4b4 } else { 0xc8bca4 });
    b.corners(x0 + 3, wy, iw - 6, wall_h, 0x7c6450, false);
    b.roof(1, 30, w - 2, wy - 28, 9, if sound { 0x8c6450 } else { 0x7c6c60 }, Tile::Slab, Pitch::Plain);
    b.dormer(26, 34, 0xc8bca4, 0x7c6c60, 0x8c7458);
    if !sound {
        // slates gone and never put back: boards nailed over, a sheet of tin, and daub fallen from the laths
        for (x, y, pw, c) in [(50, 40, 20, 0x9c8058u32), (54, 45, 18, 0x86684a), (14, 47, 15, 0xa08a64)] {
            b.im.rect(x, y, pw, 4, rgb(c));
            b.im.rect(x, y, pw, 1, tone(rgb(c), 1.2));
            b.im.rect(x, y + 4, pw, 1, tone(rgb(c), -2.0));
            b.im.set(x + 2, y + 2, rgb(0x3c343a));
            b.im.set(x + pw - 3, y + 2, rgb(0x3c343a))
        }
        for y in 0..13 {
            for x in 0..14 {
                if ((x - 7) as f32 / 7.0).powi(2) + ((y - 6) as f32 / 6.5).powi(2)
                    < 1.0 - (hash(x / 2, y / 2, 91) % 3) as f32 * 0.14
                {
                    b.im.set(x0 + 66 + x - 7, wy + 30 + y, if y % 4 == 3 { rgb(0x5c4838) } else { rgb(0x94785a) })
                }
            }
        }
    }
    b.window(20, wy + 14, 13, 13, 0x8c7458, if sound { Some(0x5a7a6a) } else { None });
    if !sound {
        b.im.rect(20, wy + 22, 13, 2, rgb(0x94785a));
        b.im.rect(20, wy + 22, 13, 1, rgb(0xb89870))
    }
    b.door(dx, h, if sound { 0x4f7468 } else { 0x6c6654 }, false);
    b.lantern(dx - 7, h - 37);
    // old lamp heads along a rail by the door, waiting their turn
    b.im.rect(dx + 21, wy + 13, 24, 2, rgb(0x54463c));
    for k in 0..3 {
        let (x, y) = (dx + 22 + k * 8, wy + 15);
        b.im.rect(x + 2, y, 1, 2, rgb(0x3c3a42));
        b.im.rect(x, y + 2, 5, 7, rgb(0x3c3a42));
        b.im.rect(x + 1, y + 3, 3, 5, rgb(if lit && (sound || k == 1) { 0xffd070 } else { 0x9cac9c }))
    }
    // the ladder leans where it has always leant
    for (x, l) in [(74, 0.6f32), (82, -0.6)] {
        b.im.thick(x as f32, h as f32 - 1.0, x as f32 - 4.0, wy as f32 - 8.0, 0.9, tone(rgb(0xa87c4c), l))
    }
    for k in 0..8 {
        let y = h - 7 - k * 7;
        let x = 74 - (h - 1 - y) * 4 / (wall_h + 7);
        b.im.rect(x, y, 9, 1, rgb(0xc89c64));
        b.im.rect(x, y + 1, 9, 1, rgb(0x6c4c30))
    }
    b.put("can", 0x86684c, 15, h);
    b.seasonal(dx, h);
}

/// Made out of what came up in the nets: three sorts of board, a church door, and a roof of their own reed. It stands on
/// legs as tall as the last flood.
pub(super) fn stilthouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let (legs, wall_h) = (13, 46);
    let wy = h - wall_h - legs;
    // under the floor: dark, and the legs standing in it
    for y in h - legs..h {
        for x in x0 + 4..x0 + iw - 4 {
            b.im.set(x, y, rgb(if y < h - legs + 4 { 0x28262a } else { 0x36383a }))
        }
    }
    for x in (x0 + 4..x0 + iw - 6).step_by(20) {
        b.beam(x, h - legs, 5, legs, 0x6c5c48)
    }
    b.chimney(21, 14, 30);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Plank, 0x8c8474);
    // a patch of blue that was a boat, and a patch that was somebody's red gate
    for (px, pw, c) in [(x0 + 6, 17, 0x6c8890u32), (x0 + iw - 26, 20, 0x9c6454)] {
        for y in wy + 26..wy + wall_h - 1 {
            for x in px..px + pw {
                let k = (y - wy) % 6;
                let c = tone(
                    rgb(c),
                    if k == 5 {
                        -1.6
                    } else if k == 0 {
                        0.8
                    } else {
                        0.0
                    } + (hf(x / 5, y / 6, 871) - 0.5) * 0.9,
                );
                b.im.set(x, y, c)
            }
        }
    }
    b.corners(x0 + 3, wy, iw - 6, wall_h, 0x6c5c4a, false);
    b.roof(1, 24, w - 2, wy - 22, 9, 0xb09a62, Tile::Board, Pitch::Plain);
    // thatch: drawn over the boards, and cut thick along the bottom
    for y in 24..wy + 3 {
        for x in 0..w {
            if b.tiles.on(x, y) && b.tiles.get(x, y) == b.im.get(x, y) {
                let t = (y - 24) as f32 / (wy - 21) as f32;
                let strand = (hf(x, y / 8, 872) - 0.5) * 1.3;
                let lap = if (y - 24) % 10 == 9 { -0.9 } else { 0.0 };
                let c = tone(rgb(0xb09a62), 0.8 - t * 0.8 + strand + lap);
                b.im.set(x, y, c);
                b.tiles.set(x, y, c)
            }
        }
    }
    for x in 2..w - 2 {
        for k in 0..5 {
            b.im.set(x, wy + 2 + k, tone(rgb(0x8c7848), [0.9, 0.2, -0.4, -1.0, -2.0][k as usize] + (hf(x, 1, 873) - 0.5) * 1.2))
        }
    }
    for x in [22, 88] {
        b.window(x, wy + 13, 14, 13, 0xd8ccb0, None)
    }
    // steps down from the door
    b.im.rect(dx - 2, h - legs, 21, legs, rgb(0x3a3430));
    for k in 0..3 {
        b.beam(dx - 3, h - legs + 1 + k * 4, 23, 3, 0x9c8664)
    }
    b.door(dx, h - legs, 0x5c6c60, true);
    b.lantern(dx + 21, h - legs - 34);
    // eels hung up to dry, and a row of pipes that are nearly in tune
    b.im.rect(dx - 33, wy + 9, 9, 1, rgb(0x4c4038));
    for (k, n) in [(0, 15), (1, 12), (2, 9), (3, 6)] {
        b.im.rect(dx + 30 + k * 2, wy + 10, 1, n, rgb(0xd0b878));
        b.im.rect(dx + 30 + k * 2, wy + 10 + n, 1, 1, rgb(0x7c6844))
    }
    if lit {
        b.im.rect(dx + 30, wy + 9, 8, 1, rgb(0xb89c68))
    }
    b.seasonal(dx, h - legs);
}
