//! The village proper: the inn, the bakery and the public buildings.
use super::*;

pub(super) fn inn(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 74;
    let wy = h - wall_h;
    b.chimney(27, 12, 30);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Timber, 0xf0e0c0);
    b.wall(x0 + 2, h - 44, iw - 4, 44, Wall::Stone, 0xa89c98);
    b.corners(x0 + 2, h - 44, iw - 4, 44, 0xc8bcb8, true);
    b.roof(1, 32, w - 2, wy - 30, 14, 0x3f6a80, Tile::Scale, Pitch::Flare);
    b.gable(45, 30, 26, 46, Wall::Timber, 0xf0e0c0, 0x3f6a80);
    b.gable(147, 30, 26, 46, Wall::Timber, 0xf0e0c0, 0x3f6a80);
    b.dormer(96, 38, 0xf0e0c0, 0x3f6a80, 0x8a5a3c);
    b.vane(96, 29, "moth");
    for (x, c) in [
        (20, 0xe85848u32),
        (32, 0xf8d060),
        (44, 0x68a8d8),
        (56, 0xf8f0e0),
        (68, 0xe85848),
        (80, 0xf8d060),
        (92, 0x68a8d8),
        (104, 0xf8f0e0),
        (116, 0xe85848),
        (128, 0xf8d060),
        (140, 0x68a8d8),
        (152, 0xf8f0e0),
        (164, 0xe85848),
    ] {
        let y = h - 46 + ((x - 92) * (x - 92) % 3) / 2;
        b.im.rect(x - 5, y, 12, 1, rgb(0x6a4a40));
        for k in 0..4 {
            b.im.rect(x - 3 + k, y + 1 + k, 7 - k * 2, 1, tone(rgb(c), 0.6 - k as f32 * 0.4))
        }
    }
    for x in [39, 141] {
        b.window(x, 56, 12, 13, 0x8a5a3c, None)
    }
    for x in [23, 55, 125, 157] {
        b.window(x, wy + 9, 12, 13, 0x8a5a3c, Some(0xb84c3c))
    }
    for x in [21, 54, 123, 156] {
        b.window(x, h - 37, 15, 14, 0x8a5a3c, None);
        b.planter(x - 1, h - 20, 17)
    }
    b.awning(dx - 14, h - 48, 44, 9, 0xb83c44, 0xf4e8d0);
    b.sign(dx + 8, wy + 25, "mug");
    b.door(dx, h, 0x8a3c34, true);
    b.lantern(dx - 7, h - 36);
    b.lantern(dx + 19, h - 36);
    b.ivy(x0 + iw - 26, wy, 24, 60, 9);
    b.seasonal(dx, h);
    b.put("barrel", 0, 45, h);
    b.put("barrel", 0, 147, h);
}

pub(super) fn museum(b: &mut B, lot: &Lot) {
    let &Lot { w, h, x0, iw, .. } = lot;
    let wall_h = 72;
    let wy = h - wall_h;
    let mid = w / 2;
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0xc4bcc8);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xe8e0e4, true);
    b.roof(1, 34, w - 2, wy - 32, 18, 0x4a7a70, Tile::Seam, Pitch::Plain);
    b.gable(mid, 26, 50, 38, Wall::Plaster, 0xdcd4dc, 0x4a7a70);
    b.vane(mid, 22, "moon");
    b.dormer(26, 44, 0xdcd4dc, 0x4a7a70, 0xf0e8e8);
    b.dormer(150, 44, 0xdcd4dc, 0x4a7a70, 0xf0e8e8);
    b.sign(mid, 61, "jar");
    for x in [mid - 55, mid - 29, mid + 23, mid + 49] {
        let c = ramp(0xe8e0e4);
        for i in 0..6 {
            b.im.rect(x + i, wy + 6, 1, wall_h - 6, c[[3, 4, 3, 2, 2, 1][i as usize]])
        }
        b.im.rect(x - 1, wy + 5, 8, 3, c[3]);
        b.im.rect(x - 1, h - 4, 8, 4, c[2]);
        b.im.rect(x - 1, h - 1, 8, 1, c[0])
    }
    for x in [16, w - 28] {
        b.window(x, wy + 18, 12, 24, 0xf0e8e8, None)
    }
    b.doors(mid, h, 0x6a5844);
    for x in [mid - 41, mid + 32] {
        b.im.rect(x, wy + 14, 9, 30, rgb(0x44705c));
        b.im.rect(x, wy + 14, 9, 1, rgb(0xf0c850));
        b.im.rect(x + 1, wy + 15, 1, 28, rgb(0x5a8a78));
        b.im.poly(
            &[(x as f32, wy as f32 + 44.0), (x as f32 + 4.5, wy as f32 + 49.0), (x as f32 + 9.0, wy as f32 + 44.0)],
            rgb(0x44705c),
        );
        b.im.rect(x + 3, wy + 24, 3, 6, rgb(0xf0d890));
        b.im.rect(x + 1, wy + 25, 7, 3, rgb(0xf0d890))
    }
    b.put("urn", 0, 13, h);
    b.put("urn", 0, w - 13, h);
    b.lantern(mid - 23, h - 38);
    b.lantern(mid + 18, h - 38);
}

pub(super) fn manor(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, lit, .. } = lot;
    let wall_h = 78;
    let wy = h - wall_h;
    b.chimney(29, 11, 34);
    b.chimney(185, 11, 34);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Brick, 0xa86058);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf4ecdc, true);
    b.roof(1, 32, w - 2, wy - 30, 20, 0x4c585c, Tile::Scale, Pitch::Broken);
    b.gable(dx + 8, 20, 40, 48, Wall::Brick, 0xb06a60, 0x4c585c);
    b.im.ell(dx as f32 + 8.0, 52.0, 9.0, 9.0, rgb(0xf4ecdc));
    b.im.ell(dx as f32 + 8.0, 52.0, 7.0, 7.0, rgb(if lit { 0xffe08a } else { 0xfffcf0 }));
    b.im.line(dx + 8, 52, dx + 8, 47, rgb(0x302838));
    b.im.line(dx + 8, 52, dx + 11, 54, rgb(0x302838));
    b.lights.push((dx + 8, 52));
    for x in [54, 170] {
        b.gable(x, 40, 15, 24, Wall::Plaster, 0xf4ecdc, 0x4c585c);
        b.window(x - 4, 54, 8, 8, 0xf4ecdc, None)
    }
    for x in [24, 48, 72, 140, 164, 188] {
        b.window(x, wy + 9, 12, 15, 0xf8f4ec, Some(0x34405a));
        b.window(x, wy + 36, 12, 17, 0xf8f4ec, Some(0x34405a))
    }
    b.beam(x0 + 2, wy + 28, iw - 4, 3, 0xf4ecdc);
    for x in [dx - 14, dx + 25] {
        let c = ramp(0xf4ecdc);
        for i in 0..5 {
            b.im.rect(x + i, h - 50, 1, 50, c[[3, 3, 2, 2, 1][i as usize]])
        }
    }
    b.beam(dx - 18, h - 54, 52, 5, 0xf4ecdc);
    b.window(dx + 2, wy + 9, 12, 13, 0xf8f4ec, None);
    b.door(dx, h, 0x34405a, true);
    b.vane(dx + 8, 16, "moon");
    b.lantern(dx - 6, h - 40);
    b.lantern(dx + 18, h - 40);
    for k in 0..9 {
        let x = dx - 18 + k * 6;
        b.im.rect(x, h - 61, 2, 7, rgb(0xf4ecdc));
        b.im.rect(x + 1, h - 61, 1, 7, rgb(0xb8b0b8))
    }
    b.im.rect(dx - 19, h - 62, 54, 2, rgb(0xfff8ec));
    b.ivy(x0 + 2, wy + 2, 34, 60, 21);
    for x in [22, 46, 70, 138, 162, 186] {
        b.put("bush", 0, x + 8, h)
    }
}

pub(super) fn school(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 60;
    let wy = h - wall_h;
    b.chimney(127, 17, 26);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Brick, 0xb87058);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf0e4cc, true);
    b.roof(1, 34, w - 2, wy - 32, 10, 0x5a6a78, Tile::Bands, Pitch::Plain);
    // the bell cote
    b.beam(dx - 1, 14, 18, 20, 0xf0e4cc);
    b.im.rect(dx + 3, 17, 10, 13, rgb(0x3a3038));
    b.im.ball(dx as f32 + 8.0, 23.0, 3.6, 4.0, 0xe0b040);
    b.im.rect(dx + 4, 26, 8, 1, rgb(0xb88830));
    b.im.poly(&[(dx as f32 - 5.0, 15.0), (dx as f32 + 8.0, 3.0), (dx as f32 + 21.0, 15.0)], rgb(0x5a6a78));
    b.im.poly(&[(dx as f32 - 3.0, 14.0), (dx as f32 + 8.0, 4.0), (dx as f32 + 8.0, 14.0)], rgb(0x7a8a98));
    b.gable(dx + 8, 38, 30, 30, Wall::Brick, 0xc07a60, 0x5a6a78);
    for x in [22, 42, 104, 124] {
        b.window(x, wy + 11, 14, 22, 0xf0e4cc, None)
    }
    b.sign(dx + 8, wy + 16, "book");
    b.door(dx, h, 0x4a7a5a, true);
    b.lantern(dx - 7, h - 38);
    b.lantern(dx + 20, h - 38);
    b.seasonal(dx, h);
    for (x, c) in [(24, 0x4a7490), (36, 0xb05444), (128, 0xc09444)] {
        b.put("satchel", c, x, h)
    }
}

pub(super) fn bakery(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(104, 14, 32);
    b.chimney(118, 20, 26);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plaster, 0xf4e2c0);
    b.wall(x0 + 2, h - 13, iw - 4, 13, Wall::Brick, 0xb06a50);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xb06a50, true);
    b.roof(1, 30, w - 2, wy - 28, 10, 0xc08a48, Tile::Pan, Pitch::Flare);
    b.gable(dx + 8, 20, 30, 46, Wall::Plaster, 0xf4e2c0, 0xc08a48);
    b.window(dx + 2, 42, 12, 11, 0x7a5238, None);
    b.dormer(104, 36, 0xf4e2c0, 0xc08a48, 0xf8f0dc);
    b.vane(dx + 8, 17, "hen");
    // the shop window, stacked with this morning
    b.im.rect(82, h - 46, 44, 24, rgb(0x6a4630));
    b.window(84, h - 45, 40, 19, 0xf8f0dc, None);
    for y in [h - 36, h - 28] {
        b.im.rect(85, y, 38, 1, rgb(0x8a6040));
        for k in 0..6 {
            let x = 88 + k * 6;
            let c = [0xd89850u32, 0xc07838, 0xe8b868, 0xb86c3c][(k as usize + y as usize) % 4];
            b.im.ell(x as f32 + 1.5, y as f32 - 2.0, 2.8, 2.2, rgb(c));
            b.im.rect(x, y - 4, 3, 1, tone(rgb(c), 1.4))
        }
    }
    b.awning(80, h - 56, 48, 10, 0xc87850, 0xf8ecd4);
    b.window(22, wy + 12, 17, 14, 0xf8f0dc, Some(0x6a8a74));
    b.planter(21, wy + 29, 19);
    b.sign(dx + 8, wy + 16, "pretzel");
    b.door(dx, h, 0x6a8a74, true);
    b.lantern(dx - 7, h - 38);
    b.seasonal(dx, h);
    b.put("sacks", 0, 110, h);
}
