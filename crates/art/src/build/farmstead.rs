//! The player's own buildings.
use super::*;

pub(super) fn farmhouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, var, .. } = lot;
    let wall_h = 58;
    let wy = h - wall_h;
    b.chimney(122, 13, 30);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0xecd8b4);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf8f0e0, false);
    b.roof(1, 28, w - 2, wy - 26, 12, 0xb84c44, 0);
    b.gable(dx + 8, 22, 32, 50, Wall::Plank, 0xecd8b4, 0xb84c44);
    b.vane(dx + 8, 18, "moth");
    b.dormer(28, 36, 0xecd8b4, 0xb84c44, 0xf8f0e0);
    if var >= 1 {
        b.dormer(116, 38, 0xecd8b4, 0xb84c44, 0xf8f0e0)
    }
    b.window(dx + 2, 44, 12, 12, 0xf8f0e0, None);
    for x in [18, 108] {
        b.window(x, wy + 13, 16, 14, 0xf8f0e0, Some(0x4a7a8a));
        b.planter(x - 2, wy + 31, 20)
    }
    // porch
    let py = h - 46;
    b.beam(dx - 22, py, 60, 4, 0x9a6a44);
    for x in [dx - 21, dx - 5 - 2, dx + 19, dx + 34] {
        b.beam(x, py + 3, 3, 43, 0xc8986a)
    }
    b.awning(dx - 24, py - 8, 64, 9, 0xb84c44, 0xa84038);
    b.door(dx, h, 0x4a7a5a, false);
    for x in [dx - 19, dx + 22] {
        for k in 0..4 {
            b.im.rect(x + k * 4 - 1, h - 12, 1, 11, rgb(0xe8c898))
        }
        b.im.rect(x - 2, h - 13, 15, 2, rgb(0xf0d8b0))
    }
    b.lantern(dx - 13, h - 37);
    b.seasonal(dx, h);
    b.roses(&[(12, h - 2), (13, h - 20), (12, h - 48), (20, h - 54), (40, h - 55)], 0xf07090);
    b.im.rect(131, h - 9, 11, 9, rgb(0x8a5a40));
    for k in 0..3 {
        b.im.ball(133.0 + k as f32 * 3.6, h as f32 - 9.0, 2.4, 2.2, 0xd8a868)
    }
}

pub(super) fn coop(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, var, .. } = lot;
    let wall_h = 52;
    let wy = h - wall_h;
    let col = [0xd8604c, 0xd8604c, 0xd86a50, 0xe07850][var.min(3) as usize];
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, col);
    b.roof(1, 22, w - 2, wy - 20, 8, 0xe0c080, 1);
    b.gable(w / 2, 14, 30, 38, Wall::Plank, col, 0xc8a468);
    b.window(w / 2 - 6, 34, 12, 10, 0xf8f0e0, None);
    b.beam(x0 + 2, wy + 4, iw - 4, 2, 0xf8f0e0);
    b.window(76, wy + 14, 14, 12, 0xf8f0e0, None);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf8f0e0, false);
    b.im.rect(34, h - 8, 9, 8, rgb(0xe8c858));
    for k in 0..4 {
        b.im.rect(35 + k * 2, h - 8 + k % 2, 1, 6, rgb(0xb89038))
    }
    b.im.rect(18, h - 13, 12, 13, rgb(0x3a2430));
    b.beam(16, h - 15, 16, 2, 0xf8f0e0);
    for k in 0..5 {
        b.im.rect(19 + k, h - 2 - k * 2, 10, 1, rgb(0xc89058))
    }
    b.door(dx, h, 0xf0e0c0, false);
    for k in 0..var as i32 {
        b.im.rect(94 + k * 4, wy + 8, 2, 2, rgb(0xffd850))
    }
}

pub(super) fn barn(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, var, .. } = lot;
    let wall_h = 64;
    let wy = h - wall_h;
    let col = [0xb84440, 0xb84440, 0xb04a48, 0xa85050][var.min(3) as usize];
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, col);
    // gambrel roof
    b.roof(1, 34, w - 2, wy - 32, 14, 0x6a6478, 0);
    b.gable(w / 2, 14, 46, 52, Wall::Plank, col, 0x6a6478);
    b.im.rect(w / 2 - 9, 34, 18, 18, rgb(0x4a2c2c));
    b.im.ell(w as f32 / 2.0, 47.0, 8.0, 6.0, rgb(0xe8c858));
    for i in 0..8 {
        b.im.set(w / 2 - 7 + i * 2, 43 + (i % 3), rgb(0xfff0a0))
    }
    b.beam(w / 2 - 11, 32, 22, 2, 0xf8f0e0);
    b.beam(w / 2 - 11, 52, 22, 2, 0xf8f0e0);
    // double door with cross braces
    let (a, y) = (dx - 8, h - 44);
    b.im.rect(a - 2, y - 2, 36, 46, rgb(0xf8f0e0));
    for k in 0..2 {
        let x = a + k * 16;
        b.im.rect(x, y, 16, 44, rgb(0x8a3430));
        for i in 0..4 {
            b.im.rect(x + i * 4 + 3, y, 1, 44, rgb(0x6a2428))
        }
        for i in 0..16 {
            b.im.rect(x + i, y + i * 41 / 15, 1, 3, rgb(0xf0e4d4));
            b.im.rect(x + 15 - i, y + i * 41 / 15, 1, 3, rgb(0xf0e4d4))
        }
        b.im.rect(x, y, 16, 1, rgb(0xf0e4d4));
        b.im.rect(x, y, 1, 44, rgb(0xf0e4d4))
    }
    b.beam(x0 + 2, wy + 5, iw - 4, 2, 0xf8f0e0);
    b.window(20, wy + 18, 14, 12, 0xf8f0e0, None);
    b.window(110, wy + 18, 14, 12, 0xf8f0e0, None);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf8f0e0, false);
    b.lantern(dx - 16, h - 44);
    for x in [16, 28] {
        b.im.rect(x, h - 10, 12, 10, rgb(0xe0b850));
        b.im.rect(x, h - 10, 12, 1, rgb(0xf8e090));
        for k in 0..5 {
            b.im.rect(x + 1 + k * 2, h - 8 + k % 3, 1, 5, rgb(0xb88c38))
        }
        b.im.rect(x + 11, h - 10, 1, 10, rgb(0x8a6428))
    }
    for k in 0..var as i32 {
        b.im.rect(120 + k * 4, wy + 10, 2, 2, rgb(0xffd850))
    }
}
