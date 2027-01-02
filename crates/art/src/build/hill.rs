//! The press house on Ladder Hill.
use super::*;

/// Long, low and thick in the wall, so that it's the same cool inside all summer: living rooms at one end, and carts in
/// at the other.
pub(super) fn presshouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, x0, iw, .. } = lot;
    let wall_h = 56;
    let wy = h - wall_h;
    b.chimney(26, 12, 26);
    b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0xb8ac94);
    b.corners(x0 + 2, wy, iw - 4, wall_h, 0xd0c4a8, true);
    b.roof(1, 24, w - 2, wy - 20, 7, 0xb8684c, Tile::Pan, Pitch::Plain);
    // the cart door is a gable of its own, with a round arch and the hoist over it
    b.gable(dx + 8, 14, 34, 50, Wall::Stone, 0xb8ac94, 0xb8684c);
    let (cx, top) = (dx + 8, h - 40);
    for y in top - 12..h {
        for x in cx - 21..cx + 21 {
            let d = if y < top { ((x - cx) as f32 / 20.5).powi(2) + ((top - y) as f32 / 12.5).powi(2) } else { 0.0 };
            let e = if y < top { ((x - cx) as f32 / 16.5).powi(2) + ((top - y) as f32 / 9.0).powi(2) } else { 0.0 };
            if d > 1.0 {
                continue;
            }
            let side = (x - cx).abs() > 16;
            if side || e > 1.0 {
                let k = if y < top { (x - cx) / 5 + 20 } else { y / 7 };
                b.im.set(x, y, tone(rgb(0xd0c4a8), if k % 2 == 0 { 0.4 } else { -0.5 }))
            } else {
                let p = (x - cx + 32) % 8;
                let c = rgb(0x5c7c60);
                let l = if p == 7 || x == cx {
                    -1.7
                } else if p == 0 {
                    0.8
                } else {
                    0.0
                } + (hf(x, y / 6, 971) - 0.5) * 0.6;
                b.im.set(x, y, tone(c, l))
            }
        }
    }
    for y in [top + 4, h - 14] {
        b.im.rect(cx - 16, y, 11, 2, rgb(0x3c3c40));
        b.im.rect(cx + 5, y, 11, 2, rgb(0x3c3c40))
    }
    b.im.rect(cx + 2, h - 22, 2, 4, rgb(0xd8b860));
    b.im.rect(cx - 4, h - 22, 2, 4, rgb(0xd8b860));
    // the loft
    b.im.rect(cx - 6, 36, 12, 11, rgb(0x4c3828));
    b.im.rect(cx - 5, 37, 10, 10, rgb(0x5c7c60));
    b.im.rect(cx, 37, 1, 10, rgb(0x3c5444));
    b.beam(cx - 1, 27, 3, 6, 0x8c6844);
    b.sign(x0 + 72, wy + 20, "grapes");
    b.window(18, wy + 15, 15, 15, 0xe8dcc0, Some(0x5c7c60));
    b.window(50, wy + 15, 15, 15, 0xe8dcc0, Some(0x5c7c60));
    b.window(w - 31, wy + 17, 11, 11, 0xe8dcc0, None);
    b.lantern(cx - 29, h - 34);
    b.put("barrel", 0, w - 22, h);
    b.put("barrel", 1, 74, h);
    b.planter(16, h - 9, 20);
    if b.season < 3 {
        b.ivy(x0 + 3, wy + 2, 9, wall_h - 8, 977)
    }
}
