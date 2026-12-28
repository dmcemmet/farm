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
    b.roof(1, 28, w - 2, wy - 26, 8, 0x5a4a54, 0);
    // open forge bay
    b.im.rect(98, h - 46, 44, 46, rgb(0x2a1c28));
    b.beam(96, h - 48, 48, 4, 0x6a4a38);
    b.beam(96, h - 46, 3, 46, 0x6a4a38);
    b.beam(141, h - 46, 3, 46, 0x6a4a38);
    for j in 0..12 {
        for i in 0..20 {
            let d = ((i as f32 - 10.0) / 10.0).powi(2) + ((j as f32 - 10.0) / 10.0).powi(2);
            if d < 1.0 {
                b.im.set(
                    108 + i,
                    h - 34 + j,
                    if d < 0.2 {
                        rgb(0xfff0a0)
                    } else if d < 0.5 {
                        rgb(0xffb040)
                    } else {
                        rgb(0xd85028)
                    },
                )
            }
        }
    }
    b.lights.push((118, h - 14));
    b.im.rect(104, h - 11, 28, 11, rgb(0x5a5464));
    b.im.rect(104, h - 11, 28, 2, rgb(0x8a8494));
    for i in 0..4 {
        b.im.rect(136 - i, h - 42 + i * 3, 1, 8, rgb(0xa8a8b8))
    }
    b.sign(dx - 30, wy + 8, 22, 15, 0xb8885c, "anvil");
    b.window(18, wy + 14, 16, 14, 0x8a6a50, None);
    b.door(dx, h, 0x7a4a38, false);
    b.dormer(34, 36, 0x8a8490, 0x5a4a54, 0x8a6a50);
    b.vane(76, 25, "arrow");
    b.seasonal(dx - 2, h);
    b.lantern(dx - 7, h - 38);
    for (i, c) in [(0, 0xb8b8c8u32), (6, 0xd8a058), (12, 0x8a88a0)] {
        b.im.rect(40 + i, h - 16, 2, 16, rgb(0x8a5a40));
        b.im.rect(38 + i, h - 19, 6, 4, rgb(c));
        b.im.rect(38 + i, h - 19, 6, 1, tone(rgb(c), 1.5))
    }
    b.im.ell(26.0, h as f32 - 5.0, 8.0, 5.0, rgb(0x3a3440));
    for k in 0..9 {
        b.im.rect(20 + (hash(k, 1, 2) % 12) as i32, h - 9 + (hash(k, 2, 2) % 6) as i32, 2, 2, rgb(0x6a6478))
    }
}

pub(super) fn carpenter(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 60;
    let wy = h - wall_h;
    b.chimney(123, 17, 28);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Log, 0xb07848);
    b.roof(1, 28, w - 2, wy - 26, 10, 0x5a7a4a, 0);
    b.gable(40, 24, 28, 42, Wall::Log, 0xb07848, 0x5a7a4a);
    b.dormer(110, 36, 0xc08850, 0x5a7a4a, 0xe8d0a0);
    b.vane(84, 25, "arrow");
    b.window(34, 46, 12, 12, 0xe8d0a0, None);
    for x in [20, 108] {
        b.window(x, wy + 13, 18, 15, 0xe8d0a0, None);
        b.planter(x - 1, wy + 31, 20)
    }
    b.sign(dx - 3, wy + 1, 22, 13, 0xe0b878, "saw");
    b.door(dx, h, 0xa86038, false);
    b.lantern(dx - 6, h - 38);
    b.seasonal(dx + 4, h);
    b.im.thick(140.0, h as f32 - 2.0, 134.0, h as f32 - 42.0, 1.6, rgb(0xd8a868));
    b.im.thick(146.0, h as f32 - 2.0, 140.0, h as f32 - 46.0, 1.6, rgb(0xc89050));
    b.im.rect(14, h - 7, 20, 3, rgb(0xd8a868));
    b.im.rect(14, h - 7, 20, 1, rgb(0xf4d098));
    for x in [16, 30] {
        b.im.rect(x, h - 4, 2, 4, rgb(0x8a5a40))
    }
    for k in 0..3 {
        for i in 0..4 - k {
            b.im.ball(44.0 + i as f32 * 6.0 + k as f32 * 3.0 + 4.0, h as f32 - 3.5 - k as f32 * 5.0, 3.4, 3.2, 0xd8a868);
            b.im.ell(44.0 + i as f32 * 6.0 + k as f32 * 3.0 + 4.0, h as f32 - 3.5 - k as f32 * 5.0, 1.4, 1.2, rgb(0xa87848))
        }
    }
}

pub(super) fn ranch(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(25, 19, 24);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0xe8c078);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf8f0e0, false);
    b.roof(1, 28, w - 2, wy - 26, 10, 0x8a5a3c, 1);
    b.gable(118, 22, 28, 42, Wall::Plank, 0xe8c078, 0x8a5a3c);
    b.im.rect(110, 44, 16, 14, rgb(0x5a3828));
    b.im.ell(118.0, 54.0, 7.0, 5.0, rgb(0xe8c858));
    b.beam(108, 43, 20, 2, 0xf8f0e0);
    for x in [18, 110] {
        b.window(x, wy + 13, 16, 14, 0xf8f0e0, Some(0xb85040));
        b.planter(x - 2, wy + 30, 20)
    }
    b.sign(dx - 28, wy + 7, 20, 14, 0x6a4a34, "hen");
    b.awning(dx - 7, h - 46, 30, 8, 0x8a5a3c, 0x9a6a48);
    b.door(dx, h, 0xb85040, false);
    b.vane(70, 25, "hen");
    b.dormer(44, 36, 0xe8c078, 0x9a6848, 0xf8f0e0);
    b.lantern(dx + 19, h - 37);
    b.seasonal(dx, h);
    for (x, c) in [(134, 0xe8c858u32), (142, 0xd8b048)] {
        b.im.rect(x - 2, h - 10, 11, 10, rgb(c));
        for k in 0..5 {
            b.im.rect(x - 2 + k * 2, h - 9 + k % 3, 1, 7, tone(rgb(c), if k % 2 == 0 { 1.2 } else { -1.2 }))
        }
        b.im.rect(x + 3, h - 10, 1, 10, rgb(0xa85848))
    }
    b.im.ell(36.0, h as f32 - 20.0 - 2.0, 0.1, 0.1, 0);
    b.roses(&[(11, h - 2), (12, h - 34), (12, h - 52), (30, h - 54)], 0xffe070);
}

pub(super) fn beachhut(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(19, 15, 24);
    b.wall(x0 + 4, wy, iw - 8, wall_h - 3, Wall::Plank, 0x8ab8c0);
    b.corners(x0 + 4, wy, iw - 8, wall_h - 3, 0xf4f4ec, false);
    b.roof(1, 24, w - 2, wy - 20, 8, 0xd8b468, 1);
    for x in [18, 98] {
        b.window(x, wy + 13, 18, 15, 0xf8f4e8, Some(0xf0f0e8));
    }
    b.sign(dx - 24, wy + 8, 19, 13, 0xe8d8b8, "fish");
    // stilts, net and life ring
    for x in [16, 50, 94, 122] {
        b.beam(x, h - 6, 4, 6, 0x7a5a44)
    }
    for i in 0..14 {
        for j in 0..14 {
            if (i + j) % 4 == 0 || (i - j + 20) % 4 == 0 {
                b.im.set(44 + i, wy + 24 + j, rgb(0xd8ccb0))
            }
        }
    }
    b.im.ell(51.0, wy as f32 + 31.0, 6.0, 6.0, rgb(0xf4f0e8));
    b.im.ell(51.0, wy as f32 + 31.0, 2.6, 2.6, rgb(0x6a98a4));
    for (x, y) in [(-6, -1), (3, -1), (-1, -6), (-1, 3)] {
        b.im.rect(51 + x, wy + 31 + y, 3, 3, rgb(0xe05048))
    }
    b.door(dx, h, 0xe07850, false);
    b.vane(100, 21, "fish");
    b.lantern(dx - 6, h - 37);
    b.dormer(56, 30, 0xa8ccd0, 0xd8b468, 0xf8f4e8);
    for (k, c) in [0xf06050u32, 0xf8f0e0, 0x58a0c8, 0xf0c048].into_iter().enumerate() {
        let x = 26 + k as i32 * 9;
        b.im.rect(x + 1, h - 13, 1, 4, rgb(0xb8a888));
        b.im.ball(x as f32 + 1.5, h as f32 - 7.0, 2.8, 3.2, c);
        b.im.rect(x - 1, h - 7, 6, 1, rgb(0xffffff))
    }
    b.im.rect(24, h - 14, 34, 1, rgb(0xb8a888));
    b.im.thick(118.0, h as f32 - 1.0, 124.0, h as f32 - 52.0, 1.0, rgb(0xd8a868));
    b.im.thick(122.0, h as f32 - 1.0, 128.0, h as f32 - 48.0, 1.0, rgb(0xa87848));
}

pub(super) fn harbour(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 62;
    let wy = h - wall_h;
    b.chimney(23, 15, 28);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0x6a8a94);
    b.wall(x0 + 2, h - 14, iw - 4, 14, Wall::Stone, 0x98948c);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf0ece0, false);
    b.roof(1, 32, w - 2, wy - 30, 10, 0x5a5450, 0);
    b.gable(112, 24, 32, 48, Wall::Plank, 0x7a9aa4, 0x5a5450);
    // hoist over the loft doors
    b.im.rect(103, 47, 18, 18, rgb(0x5a3a28));
    b.beam(104, 48, 8, 17, 0xb07a4c);
    b.beam(112, 48, 8, 17, 0xa06a40);
    b.beam(110, 38, 5, 4, 0x6a4a34);
    b.im.rect(112, 42, 1, 9, rgb(0xd8c8a0));
    b.im.rect(111, 50, 3, 3, rgb(0x5a5a66));
    b.dormer(44, 38, 0x7a9aa4, 0x5a5450, 0xf0ece0);
    b.vane(74, 29, "fish");
    for x in [18, 100, 124] {
        b.window(x, wy + 14, 15, 14, 0xf0ece0, None)
    }
    b.sign(dx - 5, wy + 2, 26, 14, 0x3a5a6a, "wheel");
    b.door(dx, h, 0xb85a40, false);
    b.lantern(dx - 7, h - 38);
    b.seasonal(dx, h);
    // life ring, coil of rope, buoys
    b.im.ell(47.0, wy as f32 + 24.0, 7.0, 7.0, rgb(0xf4f0e8));
    b.im.ell(47.0, wy as f32 + 24.0, 3.2, 3.2, rgb(0x5a7a84));
    for (x, y) in [(-7, -1), (4, -1), (-1, -7), (-1, 4)] {
        b.im.rect(47 + x, wy + 24 + y, 3, 3, rgb(0xc85040))
    }
    for k in 0..3 {
        b.im.ell(26.0, h as f32 - 3.0 - k as f32 * 2.5, 7.0 - k as f32 * 0.6, 2.6, rgb(0x8a6a44));
        b.im.ell(26.0, h as f32 - 3.8 - k as f32 * 2.5, 6.0 - k as f32 * 0.6, 1.8, rgb(0xd0ac74))
    }
    for (k, c) in [0xc85040u32, 0xf0e8d8, 0xe0a840].into_iter().enumerate() {
        let x = 106 + k as i32 * 9;
        b.im.rect(x, h - 16, 1, 5, rgb(0xb8a888));
        b.im.ball(x as f32 + 0.5, h as f32 - 8.0, 3.2, 4.0, c)
    }
}

pub(super) fn netloft(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 56;
    let wy = h - wall_h;
    b.chimney(17, 14, 24);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Plank, 0xc8785a);
    b.corners(x0 + 3, wy, iw - 6, wall_h, 0xf4ecdc, false);
    b.roof(1, 28, w - 2, wy - 26, 9, 0x6a6460, 0);
    b.gable(86, 22, 26, 40, Wall::Plank, 0xd08a68, 0x6a6460);
    b.window(80, 41, 12, 11, 0xf4ecdc, None);
    b.dormer(38, 34, 0xd08a68, 0x6a6460, 0xf4ecdc);
    for x in [16, 88] {
        b.window(x, wy + 12, 16, 14, 0xf4ecdc, Some(0x4a6a78))
    }
    // nets drying along the eaves
    for i in 0..46 {
        let sag = ((i % 23) as f32 / 23.0 * PI).sin() * 7.0;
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
    b.beam(14, h - 10, 14, 10, 0xa8784c);
    b.im.rect(15, h - 11, 12, 2, rgb(0xb8c8d0));
    b.im.rect(18, h - 13, 5, 2, rgb(0x8aa4b4));
}

pub(super) fn gablehouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(97, 12, 30);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Timber, 0xf0e4c8);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0x7a5a44, false);
    b.roof(1, 30, w - 2, wy - 28, 9, 0x5a8078, 0);
    b.gable(dx + 8, 14, 38, 58, Wall::Timber, 0xf0e4c8, 0x5a8078);
    // a clock without a hurry
    b.im.ell(dx as f32 + 8.0, 41.0, 8.0, 8.0, rgb(0x7a5a44));
    b.im.ell(dx as f32 + 8.0, 41.0, 6.4, 6.4, rgb(if lit { 0xffe8a8 } else { 0xfaf4e4 }));
    b.im.line(dx + 8, 41, dx + 8, 36, rgb(0x302830));
    b.im.line(dx + 8, 41, dx + 11, 43, rgb(0x302830));
    for x in [15, 89] {
        b.window(x, wy + 13, 17, 15, 0x7a5a44, Some(0xd89a50));
        b.planter(x - 1, wy + 31, 19)
    }
    b.door(dx, h, 0xd08a40, true);
    b.lantern(dx - 7, h - 38);
    b.seasonal(dx, h);
    b.vane(dx + 8, 11, "arrow");
    b.ivy(x0 + 4, wy, 12, 40, 7);
    // an easel by the step
    b.im.line(82, h - 1, 86, h - 18, rgb(0x8a6040));
    b.im.line(91, h - 1, 87, h - 18, rgb(0x8a6040));
    b.im.rect(80, h - 17, 14, 10, rgb(0xf8f4e8));
    b.im.rect(81, h - 16, 12, 4, rgb(0x9cc8d8));
    b.im.rect(81, h - 12, 12, 4, rgb(0x4a88a0));
    b.im.rect(88, h - 15, 2, 2, rgb(0xf0c050));
}

pub(super) fn lamphouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 56;
    let wy = h - wall_h;
    b.chimney(19, 14, 24);
    b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Stone, 0xd0c4b0);
    b.corners(x0 + 3, wy, iw - 6, wall_h, 0xb0785c, true);
    b.roof(1, 24, w - 2, wy - 22, 9, 0x4a7a70, 0);
    b.gable(86, 20, 24, 36, Wall::Stone, 0xd0c4b0, 0x4a7a70);
    b.im.ell(86.0, 42.0, 5.5, 5.5, rgb(0xb0785c));
    b.im.ell(86.0, 42.0, 4.0, 4.0, rgb(if lit { 0xffe08a } else { 0x8ab4bc }));
    b.im.rect(86, 38, 1, 8, rgb(0xb0785c));
    b.im.rect(82, 42, 8, 1, rgb(0xb0785c));
    for x in [17, 88] {
        b.window(x, wy + 13, 15, 14, 0xf4ecdc, Some(0x4a7a70))
    }
    b.sign(dx - 2, wy + 1, 20, 13, 0x6a4a34, "lantern");
    b.door(dx, h, 0x4a7a70, true);
    b.lantern(dx - 7, h - 37);
    b.seasonal(dx, h);
    // broom and oil cans
    b.im.line(112, h - 2, 108, h - 36, rgb(0xc89a60));
    b.im.rect(109, h - 8, 6, 7, rgb(0xd8b860));
    for (x, c) in [(16, 0x8a6a4au32), (23, 0x5a7a74)] {
        b.im.rect(x, h - 8, 6, 8, rgb(c));
        b.im.rect(x, h - 8, 1, 8, tone(rgb(c), 1.0));
        b.im.rect(x + 2, h - 10, 2, 2, rgb(0xb8a070))
    }
}

pub(super) fn witchhut(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(87, 17, 40);
    b.wall(x0 + 4, wy, iw - 8, wall_h, Wall::Timber, 0xb8ac94);
    // crooked pointed roof
    let c = ramp(0x44604f);
    for j in 0..wy + 4 {
        let t = j as f32 / (wy + 4) as f32;
        let bend = (1.0 - t) * (1.0 - t) * -14.0;
        let half = 2.0 + t.powf(1.25) * (w as f32 / 2.0 - 3.0);
        let cx = w as f32 / 2.0 + bend;
        for x in (cx - half) as i32..=(cx + half) as i32 {
            let d = (x as f32 - cx) / half;
            let k = j % 6;
            let mut l = 0.7 - d * 1.2 + (hf((x + j / 6 * 4) / 8, j / 6, 3) - 0.5) * 1.3;
            if k == 5 {
                l -= 1.6
            }
            if (x + j / 6 % 2 * 4) % 8 == 0 {
                l -= 0.6
            }
            b.im.set(x, j + 1, tone(c[2], l));
            b.tiles.set(x, j + 1, tone(c[2], l))
        }
    }
    for i in 0..w - 6 {
        b.im.set(3 + i, wy + 5, c[0])
    }
    b.im.ell(w as f32 / 2.0 - 2.0, 48.0, 8.0, 8.0, rgb(0x4a3040));
    b.lit = true;
    b.im.ell(w as f32 / 2.0 - 2.0, 48.0, 6.0, 6.0, rgb(0xb0f0a0));
    b.im.rect(w / 2 - 3, 42, 1, 12, rgb(0x4a3040));
    b.im.rect(w / 2 - 8, 47, 12, 1, rgb(0x4a3040));
    b.lights.push((w / 2 - 2, 48));
    b.lit = lit;
    for x in [18, 90] {
        b.window(x, wy + 14, 14, 14, 0x6a4a5a, None)
    }
    for (x, c) in [(20, 0xd84858), (30, 0xe8a050), (98, 0x68a088), (104, 0xd84858)] {
        b.im.rect(x, h - 7, 3, 7, rgb(0xf0e4cc));
        b.im.ell(x as f32 + 1.5, h as f32 - 7.0, 4.5, 3.4, rgb(c));
        b.im.rect(x - 1, h - 9, 2, 1, rgb(0xfff4e4));
        b.im.rect(x + 3, h - 8, 1, 1, rgb(0xfff4e4));
        b.im.rect(x - 3, h - 5, 9, 1, tone(rgb(c), -1.8))
    }
    b.door(dx, h, 0x4a8a6a, true);
    b.ivy(x0 + 4, 40, 30, 60, 4);
    b.lantern(dx + 19, h - 38);
    b.vane(w / 2 - 15, 8, "moon");
    b.dormer(86, 58, 0xb8ac94, 0x4c685a, 0x6a4a5a);
    for (k, c) in [0x88c058u32, 0xa8c878, 0xd8a050, 0x70b0a0].into_iter().enumerate() {
        let x = 38 + k as i32 * 5 + if k > 1 { 24 } else { 0 };
        b.im.rect(x, wy + 10, 1, 3, rgb(0x8a6a50));
        b.im.poly(&[(x as f32, wy as f32 + 12.0), (x as f32 + 3.0, wy as f32 + 20.0), (x as f32 - 2.0, wy as f32 + 20.0)], rgb(c))
    }
    b.im.ell(46.0, h as f32 - 5.0, 7.0, 5.0, rgb(0x3a3448));
    b.im.ell(46.0, h as f32 - 9.0, 6.0, 2.0, rgb(0x90f0a0));
    b.im.ell(45.0, h as f32 - 9.5, 2.0, 0.8, rgb(0xe0ffe0));
}

pub(super) fn hermitage(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 60;
    let wy = h - wall_h;
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0x9a98a0);
    b.roof(2, 22, w - 4, wy - 20, 14, 0x7a6a50, 1);
    b.im.rect(w / 2 - 6, 4, 12, 18, rgb(0x8a8890));
    b.im.rect(w / 2 - 4, 8, 8, 14, rgb(0x2a2434));
    b.im.ball(w as f32 / 2.0, 15.0, 3.6, 4.0, 0xe0b040);
    b.im.poly(&[(w as f32 / 2.0 - 9.0, 6.0), (w as f32 / 2.0, -2.0), (w as f32 / 2.0 + 9.0, 6.0)], rgb(0x7a6a50));
    for x in [18, 82] {
        b.window(x, wy + 14, 10, 16, 0x6a6470, None)
    }
    b.door(dx, h, 0x6a5040, true);
    b.ivy(x0 + 2, wy - 6, 26, 54, 12);
    b.lantern(dx + 19, h - 38);
    b.seasonal(dx, h);
}
