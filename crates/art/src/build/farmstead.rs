//! The player's own buildings.
use super::*;

pub(super) fn farmhouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, var, .. } = lot;
    // what Bram has painted it: see `sim::home::house_look`
    let (look, var) = (var, var & 3);
    let (roof, tile) = [
        (0xb84c44u32, Tile::Scale),
        (0x74787c, Tile::Scale),
        (0x6c8458, Tile::Scale),
        (0x5c7f96, Tile::Scale),
        (0xd0b070, Tile::Thatch),
        (0x7c5450, Tile::Scale),
    ][(look >> 2 & 7).min(5) as usize];
    let (wall, post) =
        [(0xecd8b4u32, 0xf8f0e0u32), (0xf0efe6, 0xffffff), (0xbccaa8, 0xf0f0e0), (0xe0b8a4, 0xf8ece0), (0xb08458, 0x8a6240)]
            [(look >> 5 & 7).min(4) as usize];
    let (door, shutter) =
        [(0x4a7a5au32, 0x4a7a8au32), (0xa04840, 0xa04840), (0xc89a40, 0xc89a40), (0x3f6448, 0x3f6448), (0x3c3a3c, 0x3c3a3c)]
            [(look >> 8 & 7).min(4) as usize];
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(122, 13, 30);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, wall);
    b.corners(x0 + 2, wy, iw - 4, wall_h, post, false);
    b.roof(1, 28, w - 2, wy - 26, 12, roof, tile, Pitch::Flare);
    b.gable(dx + 8, 22, 32, 50, Wall::Plank, wall, roof);
    b.vane(dx + 8, 18, "moth");
    b.dormer(32, 36, wall, roof, post);
    if var >= 1 {
        b.dormer(128, 36, wall, roof, post)
    }
    b.window(dx + 2, 44, 12, 12, post, None);
    for x in [26, 118] {
        b.window(x, wy + 13, 16, 14, post, Some(shutter));
        b.planter(x - 2, wy + 31, 20)
    }
    // porch
    let py = h - 46;
    b.beam(dx - 22, py, 60, 4, 0x9a6a44);
    for x in [dx - 21, dx - 5 - 2, dx + 19, dx + 34] {
        b.beam(x, py + 3, 3, 43, 0xc8986a)
    }
    b.awning(dx - 24, py - 8, 64, 9, roof, tone(rgb(roof), -0.8) & 0xff_ffff);
    b.door(dx, h, door, false);
    for x in [dx - 19, dx + 22] {
        for k in 0..4 {
            b.im.rect(x + k * 4 - 1, h - 12, 1, 11, rgb(0xe8c898))
        }
        b.im.rect(x - 2, h - 13, 15, 2, rgb(0xf0d8b0))
    }
    b.lantern(dx - 13, h - 37);
    b.seasonal(dx, h);
    b.roses(&[(12, h - 2), (13, h - 20), (12, h - 48), (20, h - 54), (40, h - 55)], 0xf07090);
    b.put("crate", 2, 128, h);
}

pub(super) fn coop(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, var, .. } = lot;
    let wall_h = 52;
    let wy = h - wall_h;
    let col = [0xd8604c, 0xd8604c, 0xd86a50, 0xe07850][var.min(3) as usize];
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, col);
    b.roof(1, 22, w - 2, wy - 20, 8, 0xe0c080, Tile::Thatch, Pitch::Plain);
    b.gable(dx + 8, 14, 30, 38, Wall::Plank, col, 0xc8a468);
    b.window(dx + 2, 34, 12, 10, 0xf8f0e0, None);
    b.beam(x0 + 2, wy + 4, iw - 4, 2, 0xf8f0e0);
    b.window(76, wy + 14, 14, 12, 0xf8f0e0, None);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf8f0e0, false);
    b.im.rect(20, h - 13, 12, 13, rgb(0x3a2430));
    b.beam(18, h - 15, 16, 2, 0xf8f0e0);
    for k in 0..5 {
        b.im.rect(21 + k, h - 2 - k * 2, 10, 1, rgb(0xc89058))
    }
    b.door(dx, h, 0xf0e0c0, false);
    b.put("bale", 0, 82, h);
    for k in 0..var as i32 {
        b.im.rect(94 + k * 4, wy + 8, 2, 2, rgb(0xffd850))
    }
}

pub(super) fn barn(b: &mut B, lot: &Lot) {
    let &Lot { w, h, var, .. } = lot;
    let (mid, back) = (w / 2, 18);
    let red = rgb([0xac4840, 0xac4840, 0xa44c44, 0x9c5048][var.min(3) as usize]);
    let (slate, cream) = (rgb(0x6c6870), rgb(0xf0e6d4));
    // a gambrel end: a shallow slope to the knee, then a steep one to the eaves
    let edge = |d: i32| if d < 42 { 36 + d * 17 / 42 } else { 53 + (d - 42) * 26 / 20 };
    for x in mid - 62..mid + 62 {
        let left = x < mid;
        let d = if left { mid - 1 - x } else { x - mid };
        let (y, steep) = (edge(d), d >= 42);
        // the roof runs back from us, so its courses do too
        let along = if steep { 45 + (d - 42) * 3 / 2 } else { d * 15 / 14 };
        let row = along / 6;
        for k in 0..back {
            let v = hf((k + row % 2 * 4) / 8, row + left as i32 * 40, 9) - 0.5;
            let mut l = if left { 0.7 } else { -0.3 } - steep as i32 as f32 * 0.9 + v * 1.0;
            if along % 6 == 0 && !steep {
                l -= 1.3
            }
            if (k + row % 2 * 4) % 8 == 0 {
                l -= 1.0
            }
            if k == back - 1 {
                l += 1.4
            }
            b.im.set(x, y - 1 - k, tone(slate, l));
            b.tiles.set(x, y - 1 - k, tone(slate, l))
        }
        if d < 58 {
            for y in y..h {
                let (i, seam) = (x - (mid - 58), (x - mid + 60) % 6);
                let mut l = (hf(i / 6, 1, 23) - 0.5) * 0.9 + (noise(x as f32 / 2.0, y as f32 / 9.0, 31) - 0.5) * 1.1;
                l += match seam {
                    0 => -1.6,
                    1 => 0.8,
                    _ => 0.0,
                };
                b.im.set(x, y, tone(red, (l * 1.6).round() / 1.6))
            }
            for k in 0..5 {
                let y = y + if steep { 10 } else { 5 } + k;
                b.im.set(x, y, tone(b.im.get(x, y), -1.6 + k as f32 * 0.3))
            }
        }
        for k in 0..if steep { 9 } else { 5 } {
            let last = if steep { 8 } else { 4 };
            b.im.set(
                x,
                y + k,
                tone(
                    cream,
                    if k == 0 {
                        1.0
                    } else if k == last {
                        -2.0
                    } else {
                        -0.2 - !left as i32 as f32 * 0.3
                    },
                ),
            )
        }
    }
    b.vane(mid, 19, "hen");
    // stone footing and corner boards
    for x in mid - 58..mid + 58 {
        for y in 0..6 {
            let cut = y == 5 || (x + y / 3 * 5) % 10 == 0;
            b.im.set(
                x,
                h - 6 + y,
                tone(
                    rgb(0x8c868c),
                    if cut {
                        -1.6
                    } else if y % 3 == 0 {
                        0.9
                    } else {
                        0.0
                    },
                ),
            )
        }
    }
    for x in [mid - 58, mid + 54] {
        b.beam(x, 84, 4, h - 84, 0xf0e6d4)
    }
    // hay in the loft, under its hoist
    b.im.rect(mid - 11, 47, 22, 21, cream);
    b.im.rect(mid - 9, 49, 18, 17, rgb(0x34221e));
    b.im.blob(
        &[(-9.0, 0.0), (-8.0, -7.0), (-3.0, -10.0), (3.0, -9.0), (8.0, -6.0), (9.0, 0.0)].map(|p| (mid as f32 + p.0, 66.0 + p.1)),
        rgb(0xc89c44),
    );
    for k in 0..26 {
        let (x, y) = (mid - 8 + (hash(k, 1, 6) % 15) as i32, 57 + (hash(k, 2, 6) % 8) as i32);
        if b.im.get(x, y) != rgb(0x34221e) {
            b.im.rect(x, y, 2, 1, tone(rgb(0xc89c44), [1.4, -1.2, 0.8][k as usize % 3]))
        }
    }
    b.im.rect(mid - 13, 66, 26, 2, tone(cream, 0.9));
    b.im.rect(mid - 13, 68, 26, 1, tone(red, -2.6));
    b.beam(mid - 2, 42, 4, 5, 0x7a5844);
    b.im.rect(mid, 47, 1, 7, rgb(0xd8c090));
    b.im.rect(mid - 1, 54, 3, 2, rgb(0x5c6068));
    // the doors, on a rail, wide enough for a cow to change her mind
    let (top, a) = (h - 43, mid - 20);
    b.im.rect(a - 6, top - 6, 52, 3, rgb(0x54525c));
    b.im.rect(a - 6, top - 6, 52, 1, rgb(0x8c8c98));
    b.im.rect(a - 2, top - 3, 44, h - top + 3, tone(red, -2.8));
    for k in 0..2 {
        let x = a + k * 20;
        for y in top..h {
            for i in 0..20 {
                let l = if i % 5 == 4 { -1.6 } else { (hf(i / 5, k, 7) - 0.5) * 0.7 - 0.7 };
                b.im.set(x + i, y, tone(red, l))
            }
        }
        // a rail across the middle and a brace in each half
        let dir = |i: i32| if k == 0 { i } else { 19 - i };
        for i in 2..18 {
            for (y0, n) in [(top + 3, 16), (top + 24, 16)] {
                let y = y0 + (if y0 == top + 3 { 19 - dir(i) } else { dir(i) }) * n / 19;
                b.im.rect(x + i, y, 1, 3, cream);
                b.im.set(x + i, y + 3, tone(red, -2.6))
            }
        }
        for (y, d) in [(top, 3), (top + 20, 3), (h - 3, 3)] {
            b.im.rect(x, y, 20, d, cream);
            b.im.rect(x, y, 20, 1, tone(cream, 0.9));
            b.im.rect(x, y + d, 20, (y + d < h) as i32, tone(red, -2.6))
        }
        for i in [0, 17] {
            b.im.rect(x + i, top, 3, h - top, tone(cream, if i == 0 { 0.3 } else { -0.7 }));
            b.im.rect(x + i + 2, top, 1, h - top, tone(cream, -1.5))
        }
        b.im.rect(x + 9, top - 5, 3, 5, rgb(0x54525c));
        b.im.rect(x + if k == 0 { 15 } else { 3 }, top + 25, 2, 5, rgb(0x3c3a44))
    }
    for x in [mid - 48, mid + 36] {
        b.window(x, 91, 12, 12, 0xf0e6d4, None)
    }
    b.lantern(mid - 30, h - 41);
    b.lantern(mid + 25, h - 41);
    b.put("bale", 0, mid - 44, h);
    b.put("barrel", 0, mid + 41, h);
    for k in 0..var as i32 {
        b.im.rect(mid - 4 * var as i32 / 2 + k * 4 + 1, 73, 2, 2, rgb(0xe8c050))
    }
}
