//! Reedmere put back: nine families, and no two of them with the same idea of a house. Most are thatched with what grows
//! at the door. Numbered as in `sim::map::fen::HOUSES`.
use super::*;

const STRAW: u32 = 0xc8a458;

/// How big each one is drawn: taller wherever there's nobody to hide behind it.
pub(super) fn size(var: u32) -> (i32, i32) {
    [(84, 96), (86, 104), (90, 98), (84, 118), (82, 102), (84, 98), (82, 88), (86, 90), (96, 96)][var as usize % 9]
}
/// Where the smoke comes out, if that house has a chimney.
pub(super) fn smoke(var: u32) -> Option<(i32, i32)> {
    [
        Some((65, 6)),
        Some((15, 12)),
        Some((72, 4)),
        Some((17, 6)),
        Some((63, 8)),
        Some((16, 6)),
        None,
        Some((66, 8)),
        Some((47, 2)),
    ][var as usize % 9]
}

/// Cut reed along the eaves, thick enough to cast a shadow.
fn eaves(b: &mut B, x0: i32, x1: i32, y: i32, col: u32) {
    for x in x0..x1 {
        let n = (hf(x, 1, 873) - 0.5) * 1.2;
        for (k, l) in [0.9, 0.3, -0.5, -1.2, -2.2].into_iter().enumerate() {
            b.im.set(x, y + k as i32, tone(rgb(col), l + n))
        }
        for k in 5..8 {
            let c = b.im.get(x, y + k);
            if c != 0 {
                b.im.set(x, y + k, tone(c, -1.0))
            }
        }
    }
}
/// Withies woven into a panel, over and under.
fn woven(b: &mut B, x: i32, y: i32, w: i32, h: i32, col: u32) {
    for j in 0..h {
        for i in 0..w {
            let over = (i / 4 + j / 3) % 2 == 0;
            let l = if j % 3 == 2 {
                -1.1
            } else if over {
                0.7
            } else {
                -0.3
            } + if i % 4 == 3 && !over { -0.9 } else { 0.0 };
            b.im.set(x + i, y + j, tone(rgb(col), l))
        }
    }
}
/// Boots on the step, smallest last.
fn boots(b: &mut B, x: i32, foot: i32, n: i32) {
    for k in 0..n {
        let c = [0x6c4a34, 0x3c3c40, 0x8c5040, 0x4c5c44, 0xb89048, 0xa84c40][k as usize % 6];
        let (x, h) = (x + k * 5, 7 - k / 2);
        b.im.rect(x, foot - h, 2, h, tone(rgb(c), 0.6));
        b.im.rect(x + 2, foot - h, 1, h, tone(rgb(c), -0.8));
        b.im.rect(x, foot - 2, 4, 2, rgb(c));
        b.im.rect(x, foot - 1, 4, 1, tone(rgb(c), -1.6))
    }
}

/// One of Reedmere's houses. Each has a shape of its own, by its number.
pub(super) fn reedhouse(b: &mut B, lot: &Lot) {
    let &Lot { w, h, lit, var, .. } = lot;
    let mid = w / 2 - 8; // where a door in the middle starts
    match var % 9 {
        // the Sallows: limewash, and everything that opens is blue
        0 => {
            let wy = h - 50;
            b.chimney(60, 14, 24);
            b.wall(8, wy, w - 16, 50, Wall::Plaster, 0xf0ead8);
            b.roof(2, 24, w - 4, wy - 22, 9, STRAW, Tile::Thatch, Pitch::Plain);
            eaves(b, 2, w - 2, wy + 1, 0xa88848);
            for x in [14, w - 26] {
                b.window(x, wy + 15, 11, 12, 0xf8f4e8, Some(0x3c6c94))
            }
            b.door(mid, h, 0x3c6c94, false);
            b.put("float", 0xc85044, 14, h);
            b.put("float", 0xe0d8c4, 22, h);
            b.put("rope", 0, w - 17, h);
            b.vane(24, 24, "fish")
        }
        // the Withys: wicker in every frame, and roses let up the corner
        1 => {
            let wy = h - 50;
            b.chimney(10, 20, 24);
            b.wall(8, wy, w - 16, 50, Wall::Plaster, 0xe8c890);
            for x in [11, 27, 50, 66] {
                woven(b, x, wy + 30, 9, 15, 0xa87c44)
            }
            for x in [8, 24, w - 28, w - 12] {
                b.beam(x, wy, 4, 48, 0x6c4c34)
            }
            b.beam(8, wy + 27, w - 16, 3, 0x6c4c34);
            b.roof(2, 30, w - 4, wy - 28, 8, 0xb89850, Tile::Thatch, Pitch::Flare);
            b.gable(w / 2, 18, 23, 34, Wall::Plaster, 0xe8c890, 0xb89850);
            b.window(w / 2 - 6, 36, 12, 11, 0xf4e8cc, None);
            for x in [14, w - 24] {
                b.window(x, wy + 11, 10, 12, 0xf4e8cc, None)
            }
            b.door(mid, h, 0x5c8448, true);
            b.roses(&[(w - 9, h - 2), (w - 10, h - 30), (w - 12, h - 48), (w - 26, h - 52)], 0xe87880);
            b.roses(&[(9, h - 2), (9, h - 24)], 0xe87880);
            b.put("trestle", 0, 17, h)
        }
        // the Oakes: brick, a chimney the size of a cupboard, and a hatch with a shelf under it
        2 => {
            let wy = h - 48;
            b.chimney(64, 12, 30);
            b.chimney(73, 14, 28);
            b.wall(8, wy, w - 16, 48, Wall::Brick, 0xa8604c);
            b.corners(8, wy, w - 16, 48, 0xd8c8a8, true);
            b.roof(2, 26, w - 4, wy - 23, 8, 0xb85c40, Tile::Pan, Pitch::Plain);
            b.dormer(28, 30, 0xf0e4cc, 0xb85c40, 0xf4ecd8);
            b.door(18, h, 0x5c7448, false);
            // the hatch, and something keeping warm on it
            b.im.rect(50, wy + 14, 26, 17, rgb(0x54382c));
            b.im.rect(52, wy + 16, 22, 13, rgb(if lit { 0xffcc70 } else { 0x4c3c34 }));
            for (x, c) in [(55, 0xb87040), (62, 0xd8a858), (69, 0xc08450)] {
                b.im.ell(x as f32, wy as f32 + 27.0, 3.2, 2.2, rgb(c));
                b.im.set(x - 1, wy + 26, tone(rgb(c), 1.2))
            }
            b.beam(47, wy + 30, 32, 3, 0xc89860);
            b.awning(47, wy + 6, 32, 9, 0xc85848, 0xf4ecd8);
            b.put("herbs", 0, 42, wy + 40);
            b.put("sacks", 0, 56, h);
            b.put("barrel", 0, 74, h)
        }
        // the Dunnocks: six children and one way to go, which was up
        3 => {
            let wy = h - 74;
            b.chimney(12, 14, 26);
            b.wall(9, wy, w - 18, 74, Wall::Plank, 0x8ca49c);
            b.corners(9, wy, w - 18, 74, 0xf0ead8, false);
            b.roof(3, 22, w - 6, wy - 20, 12, 0x6c6458, Tile::Shake, Pitch::Plain);
            b.dormer(w / 2 + 12, 20, 0x9cb4ac, 0x6c6458, 0xf4ecd8);
            for x in [17, w / 2 - 6, w - 29] {
                b.window(x, wy + 10, 12, 11, 0xf4ecd8, None)
            }
            b.beam(9, wy + 31, w - 18, 3, 0xf0ead8);
            for x in [16, w - 28] {
                b.window(x, wy + 43, 12, 12, 0xf4ecd8, Some(0xc87848))
            }
            b.door(mid, h, 0xc87848, false);
            boots(b, w - 31, h - 1, 4);
            boots(b, 16, h - 1, 2)
        }
        // the Lambs: stone, slate, and a clock that's right
        4 => {
            let wy = h - 50;
            b.chimney(58, 16, 26);
            b.wall(8, wy, w - 16, 50, Wall::Stone, 0xb8b0a0);
            b.roof(2, 28, w - 4, wy - 26, 10, 0x5c6c78, Tile::Slab, Pitch::Plain);
            b.gable(30, 16, 22, 36, Wall::Stone, 0xc4bcac, 0x5c6c78);
            b.im.ell(30.0, 38.0, 7.5, 7.5, rgb(0x5c4834));
            b.im.ell(30.0, 38.0, 6.0, 6.0, rgb(if lit { 0xffe8a8 } else { 0xf8f2e0 }));
            for (x, y) in [(30, 33), (35, 38), (30, 43), (25, 38)] {
                b.im.set(x, y, rgb(0x5c4834))
            }
            b.im.line(30, 38, 30, 34, rgb(0x302830));
            b.im.line(30, 38, 33, 40, rgb(0x302830));
            b.window(15, wy + 14, 12, 13, 0xf4ecd8, None);
            b.window(w - 27, wy + 14, 12, 13, 0xf4ecd8, None);
            b.planter(w - 29, wy + 30, 16);
            b.planter(13, wy + 30, 16);
            b.door(mid, h, 0x8c4c44, true);
            b.ivy(10, wy, 12, 44, 21)
        }
        // the Teals: painted after themselves, with a loft for whoever is smallest
        5 => {
            let wy = h - 48;
            b.chimney(11, 14, 26);
            b.wall(8, wy, w - 16, 48, Wall::Plank, 0x5c9894);
            b.corners(8, wy, w - 16, 48, 0xf4f0e4, false);
            b.roof(2, 24, w - 4, wy - 22, 7, 0xd0ac60, Tile::Thatch, Pitch::Broken);
            eaves(b, 2, w - 2, wy + 1, 0xa88848);
            b.dormer(w / 2, 26, 0xf4f0e4, 0xd0ac60, 0x5c9894);
            for x in [15, w - 27] {
                b.window(x, wy + 15, 12, 12, 0xf4f0e4, None);
                b.planter(x - 2, wy + 30, 16)
            }
            b.door(mid, h, 0xe8c464, false);
            b.vane(w - 20, 24, "hen")
        }
        // the Cootes: low, loud, and as yellow as she could get it
        6 => {
            let wy = h - 46;
            b.wall(8, wy, w - 16, 46, Wall::Plaster, 0xf0cc70);
            b.corners(8, wy, w - 16, 46, 0xf8f0dc, false);
            b.roof(2, 18, w - 4, wy - 16, 10, 0x8c5c48, Tile::Scale, Pitch::Flare);
            b.gable(w / 2, 10, 21, 30, Wall::Plaster, 0xf0cc70, 0x8c5c48);
            // the window she can see you from
            b.window(w / 2 - 6, 25, 12, 11, 0xf8f0dc, Some(0xc04c40));
            for x in [14, w - 26] {
                b.window(x, wy + 13, 11, 12, 0xf8f0dc, None);
                b.planter(x - 2, wy + 28, 15)
            }
            b.door(mid, h, 0xc04c40, true);
            b.seasonal(mid, h)
        }
        // the Bridgers: nothing nailed that could be jointed, and dead level
        7 => {
            let wy = h - 46;
            b.chimney(61, 16, 22);
            b.wall(8, wy, w - 16, 46, Wall::Log, 0xb88450);
            b.roof(1, 22, w - 2, wy - 20, 6, 0x6c7c58, Tile::Shake, Pitch::Plain);
            b.beam(4, wy + 1, w - 8, 3, 0x7c5838);
            b.window(15, wy + 14, 13, 12, 0xe8d4ac, None);
            b.window(w - 28, wy + 14, 13, 12, 0xe8d4ac, None);
            // a porch on two posts
            b.roof(mid - 10, wy - 2, 37, 10, 3, 0x6c7c58, Tile::Shake, Pitch::Plain);
            b.door(mid, h, 0x8c5c38, false);
            for x in [mid - 8, mid + 22] {
                b.beam(x, wy + 8, 3, 38, 0xd0a068)
            }
            b.put("planks", 0, 20, h);
            b.put("tools", 0, w - 18, h)
        }
        // the Hazels: one house, two front doors, and a line down the middle that nobody is to mention
        _ => {
            let (wy, half) = (h - 48, w / 2);
            b.chimney(half - 5, 10, 26);
            b.wall(8, wy, half - 8, 48, Wall::Plaster, 0xe4b8a0);
            b.wall(half, wy, half - 8, 48, Wall::Plank, 0xa8b888);
            b.roof(2, 24, w - 4, wy - 22, 9, STRAW, Tile::Thatch, Pitch::Plain);
            // hers is slate
            let mut o = B::new(w, h, false, b.season);
            o.roof(2, 24, w - 4, wy - 22, 9, 0x64747c, Tile::Scale, Pitch::Plain);
            for y in 0..h {
                for x in half..w {
                    if b.tiles.on(x, y) && o.im.on(x, y) {
                        let c = o.im.get(x, y);
                        b.im.set(x, y, c);
                        b.tiles.set(x, y, c)
                    } else if y < wy && o.im.on(x, y) {
                        b.im.set(x, y, o.im.get(x, y))
                    }
                }
            }
            b.chimney(half - 5, 10, 18);
            eaves(b, 2, half, wy + 1, 0xa88848);
            b.beam(half - 1, wy + 1, 3, 45, 0x6c5040);
            b.window(13, wy + 15, 11, 12, 0xf4ecd8, None);
            b.window(w - 24, wy + 15, 11, 12, 0xf4ecd8, None);
            b.planter(11, wy + 30, 15);
            b.door(half - 20, h, 0xb0503c, true);
            b.door(half + 5, h, 0x4c7450, false);
            b.put("pot", 0, 14, h);
            b.put("pot", 0, w - 14, h)
        }
    }
}
