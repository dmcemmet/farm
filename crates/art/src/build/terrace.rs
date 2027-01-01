//! The terrace on the square: four houses sharing their side walls, so nothing here reaches past its own plot.
use super::*;

/// How the front of a house rises above its eaves.
enum Crest {
    /// In steps, like a stair up each side.
    Steps,
    /// In one long curve, out at the foot and round at the head.
    Bell,
}

/// The state of a house that nobody lives in yet.
pub const EMPTY: u32 = 9;

impl B {
    /// The house itself: a roof running through to the neighbours, a front `wall_h` high, and a coping where the side walls come up.
    fn row(&mut self, lot: &Lot, top: i32, wall_h: i32, (m, wall): (Wall, u32), (tile, roof): (Tile, u32)) {
        let &Lot { h, x0, iw, .. } = lot;
        let wy = h - wall_h;
        self.wall(x0, wy, iw, wall_h, m, wall);
        self.roof(x0, top, iw, wy - top + 2, 0, roof, tile, Pitch::Plain);
        let c = ramp(0xc0b4a8);
        for x in [x0, x0 + iw - 3] {
            for (i, k) in [3, 2, 0].into_iter().enumerate() {
                self.im.rect(x + i as i32, top - 2, 1, wy - top + 3, c[k])
            }
        }
        self.im.rect(x0, top - 2, iw, 2, tone(rgb(roof), 1.2));
        self.im.rect(x0, top, iw, 1, tone(rgb(roof), -1.6));
    }
    /// A front wall carried up in front of the roof, from the eaves at `foot` to `top`, with a stone edge.
    fn crest(&mut self, cx: i32, top: i32, foot: i32, half: i32, shape: Crest, (m, wall): (Wall, u32), stone: u32) {
        let h = foot - top;
        let mut t = B::new(self.im.w, self.im.h, false, 0);
        t.wall(cx - half, top, half * 2, h + 6, m, wall);
        let reach = |j: i32| -> i32 {
            let k = j as f32 / h as f32;
            match shape {
                Crest::Steps => 6 + (half - 6) * (j * 4 / h).min(4) / 3,
                Crest::Bell if k < 0.3 => 5 + (((k / 0.3) * (2.0 - k / 0.3)).sqrt() * 5.0) as i32,
                Crest::Bell => 10 + ((half - 10) as f32 * ((k - 0.3) / 0.7).powf(2.2)) as i32,
            }
            .min(half)
        };
        let edge = ramp(stone);
        for j in 0..h {
            let e = reach(j);
            let over = if j < 2 { 0 } else { reach(j - 2) };
            for i in -e..e {
                let rim = i < -e + 2 || i >= e - 2;
                let cap = i < -over || i >= over;
                let c = if cap {
                    edge[if j < 2 || i < -over && i > -over - 2 { 4 } else { 3 }]
                } else if rim {
                    edge[if i < 0 { 3 } else { 1 }]
                } else {
                    t.im.get(cx + i, top + j)
                };
                self.im.set(cx + i, top + j, c)
            }
            // it throws a little shade on the slates behind
            for d in 0..3 {
                let c = self.im.get(cx + e + d, top + j);
                if c != 0 && e + d < half {
                    self.im.set(cx + e + d, top + j, tone(c, -1.2))
                }
            }
        }
        // the eaves are gone where the wall runs straight up
        for y in foot - 1..foot + 6 {
            for x in cx - half..cx + half {
                let c = t.im.get(x, y.min(foot + 5));
                self.im.set(x, y, c)
            }
        }
    }
    /// A tall sash window with a stone sill and lintel.
    fn sash(&mut self, x: i32, y: i32, w: i32, h: i32, stone: u32) {
        self.window(x, y, w, h, 0xf0ece0, None);
        self.im.rect(x - 2, y - 4, w + 4, 2, tone(rgb(stone), 0.5));
        self.im.rect(x - 2, y - 2, w + 4, 1, tone(rgb(stone), -1.4))
    }
    /// A shop window over a panelled stall riser.
    pub(super) fn front(&mut self, x: i32, h: i32, w: i32, wood: u32) {
        self.im.rect(x - 2, h - 40, w + 4, 40, rgb(wood));
        self.im.rect(x - 2, h - 40, 1, 40, tone(rgb(wood), 1.2));
        self.im.rect(x + w + 1, h - 40, 1, 40, tone(rgb(wood), -1.4));
        self.window(x, h - 36, w, 21, 0xf4ecd8, None);
        for k in 0..2 {
            let (a, pw) = (x + 1 + k * (w / 2), w / 2 - 2);
            self.im.rect(a, h - 11, pw, 8, tone(rgb(wood), -1.3));
            self.im.rect(a + 1, h - 10, pw - 1, 7, tone(rgb(wood), 0.5))
        }
        self.im.rect(x - 2, h - 2, w + 4, 2, tone(rgb(wood), -1.8))
    }
}

pub(super) fn store(b: &mut B, lot: &Lot) {
    let &Lot { h, dx, x0, iw, .. } = lot;
    let wy = h - 84;
    b.chimney(x0 + 4, 14, 26);
    b.row(lot, 26, 84, (Wall::Plank, 0xa0bc98), (Tile::Shake, 0x7c6a50));
    b.gable(x0 + iw / 2, 19, 24, 34, Wall::Plank, 0xb0c8a6, 0x7c6a50);
    b.window(x0 + iw / 2 - 6, 36, 11, 11, 0xf4ecd8, None);
    for x in [15, 36, 57] {
        b.window(x, wy + 8, 8, 14, 0xf4ecd8, None)
    }
    b.beam(x0, h - 58, iw, 3, 0xf4ecd8);
    b.front(48, h, 20, 0x4a7a5c);
    for k in 0..3 {
        let c = [0xd86050u32, 0xe0a048, 0x78a858][k];
        b.im.ball(51.0 + k as f32 * 6.0, h as f32 - 19.0, 2.6, 2.3, c)
    }
    b.awning(44, h - 47, 27, 10, 0x4a8a60, 0xf4eedc);
    b.sign(dx + 8, h - 41, "basket");
    b.door(dx, h, 0x4a7a78, false);
    b.roses(&[(11, h - 14), (11, h - 32), (12, h - 48)], 0xf0e4ec);
    b.put("pot", 0, dx - 9, h);
    b.wreath(dx, h);
}

pub(super) fn clinic(b: &mut B, lot: &Lot) {
    let &Lot { h, dx, x0, iw, .. } = lot;
    let wy = h - 98;
    b.chimney(x0 + iw - 14, 13, 26);
    b.row(lot, 24, 98, (Wall::Plaster, 0xeceae4), (Tile::Diamond, 0x5c8698));
    b.dormer(x0 + 18, 28, 0xeceae4, 0x5c8698, 0xd8e4e8);
    b.beam(x0, wy + 3, iw, 3, 0xa8c4c8);
    b.beam(x0, h - 60, iw, 3, 0xa8c4c8);
    for x in [15, 39] {
        b.sash(x, wy + 11, 10, 19, 0xb0c8cc)
    }
    b.lantern(dx - 9, h - 36);
    b.lantern(dx + 21, h - 36);
    b.sign(dx + 8, h - 41, "cross");
    b.door(dx, h, 0x4a8894, false);
    if b.season == 3 {
        b.wreath(dx, h)
    };
}

pub(super) fn postoffice(b: &mut B, lot: &Lot) {
    let &Lot { h, dx, x0, iw, .. } = lot;
    let wy = h - 86;
    let brick = (Wall::Brick, 0xa8685a);
    b.chimney(x0 + 3, 20, 26);
    b.row(lot, 34, 86, brick, (Tile::Zigzag, 0x56645f));
    b.crest(x0 + iw / 2, 14, wy, iw / 2, Crest::Steps, brick, 0xe4d8c0);
    b.sash(x0 + iw / 2 - 5, 32, 10, 13, 0xe4d8c0);
    b.beam(x0, wy + 1, iw, 3, 0xe4d8c0);
    b.beam(x0, h - 58, iw, 3, 0xe4d8c0);
    for x in [15, 39] {
        b.sash(x, wy + 11, 10, 14, 0xe4d8c0)
    }
    b.lantern(dx - 9, h - 36);
    b.lantern(dx + 21, h - 36);
    b.sign(dx + 8, h - 41, "letter");
    b.door(dx, h, 0x9c4434, true);
    if b.season == 3 {
        b.wreath(dx, h)
    };
}

pub(super) fn tearoom(b: &mut B, lot: &Lot) {
    let &Lot { h, dx, x0, iw, var, .. } = lot;
    let wy = h - 84;
    // nobody is in: no flowers out, nothing in the window
    let kept = var != EMPTY;
    let cream = (Wall::Plaster, 0xecd8bc);
    b.chimney(x0 + iw - 13, 14, 26);
    b.row(lot, 24, 84, cream, (Tile::Pan, 0xa4604f));
    b.crest(x0 + 19, 14, wy, 19, Crest::Bell, cream, 0xf4ecdc);
    b.window(x0 + 14, 33, 10, 11, 0x5a7a6a, None);
    b.window(14, wy + 5, 24, 15, 0x5a7a6a, None);
    if kept {
        b.planter(13, wy + 21, 26)
    }
    b.window(52, wy + 5, 11, 15, 0x5a7a6a, None);
    b.beam(x0, h - 58, iw, 3, 0x5a7a6a);
    b.front(12, h, 19, 0x5a7a6a);
    if kept {
        for (k, c) in [0xa84c44u32, 0x4a7280, 0xc89c48, 0x6a8a4a].into_iter().enumerate() {
            b.im.rect(13 + k as i32 * 3, h - 23 - (k as i32 % 3), 2, 6 + (k as i32 % 3), rgb(c))
        }
        b.im.rect(26, h - 20, 5, 3, rgb(0xf4e6d0));
        b.im.set(28, h - 21, rgb(0xc84c48));
    }
    b.awning(8, h - 47, 27, 10, 0x5a7a6a, 0xf0e8d4);
    b.sign(dx + 8, h - 41, "tea");
    b.door(dx, h, 0xa4604f, true);
    b.roses(&[(68, h - 3), (69, h - 20), (68, h - 36), (69, h - 50)], 0xe4a0a4);
    if kept {
        b.put("pot", 0, dx + 25, h);
        b.wreath(dx, h)
    }
}
