//! Exterior buildings. Each is composed from walls, roofs, gables, windows and trimmings.
//! Images are anchored bottom-centre on their map footprint.
use crate::canvas::*;
use std::f32::consts::PI;

mod farmstead;
mod flowers;
mod hill;
mod listening;
mod outskirts;
mod plots;
mod reed;
pub mod signs;
pub mod terrace;
mod trim;
mod village;
mod wreck;

pub use plots::pond;

/// What a wall is made of.
#[derive(Clone, Copy, PartialEq)]
pub enum Wall {
    Plank,
    Plaster,
    Timber,
    Stone,
    Brick,
    Log,
}

/// A house being built up, back to front. Each house is a function that calls these.
pub struct B {
    pub im: Img,
    pub lit: bool,
    pub season: usize,
    /// Where its lamps and its lit windows are, for the night.
    pub lights: Vec<(i32, i32)>,
    tiles: Img,
    /// The glass so far, which lights up after dark.
    panes: Vec<(i32, i32, i32, i32)>,
}

/// What a roof is covered with.
#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Scale,
    Thatch,
    Seam,
    Pan,
    Diamond,
    Bands,
    Shake,
    Slab,
    Board,
    Zigzag,
}
/// How a roof's sides fall: straight, spreading at the foot, or steep below a break.
#[derive(Clone, Copy, PartialEq)]
pub enum Pitch {
    Plain,
    Flare,
    Broken,
}
/// How far down a broken roof turns steep.
const KERB: f32 = 0.36;

impl B {
    fn new(w: i32, h: i32, lit: bool, season: usize) -> B {
        B { im: Img::new(w, h), lit, season, lights: vec![], tiles: Img::new(w, h), panes: vec![] }
    }

    /// A stretch of wall, in any of the materials.
    pub fn wall(&mut self, x: i32, y: i32, w: i32, h: i32, m: Wall, col: u32) {
        let r = ramp(col);
        for j in 0..h {
            for i in 0..w {
                let edge = if i < 2 {
                    0.7
                } else if i > w - 4 {
                    -0.9
                } else {
                    0.0
                };
                let l = 0.35 - j as f32 / h as f32 * 0.7 + edge + (bayer(x + i, y + j) - 0.5) * 0.5;
                let mut l = if j < 5 { l - 1.5 + j as f32 * 0.22 } else { l };
                let c = match m {
                    Wall::Plank => {
                        let k = j % 5;
                        if k == 4 {
                            l -= 1.5
                        } else if k == 0 {
                            l += 0.5
                        }
                        if (i + (j / 5) * 23) % 37 == 0 {
                            l -= 1.0
                        }
                        if hash(i / 5, j / 5, 3) % 9 == 0 {
                            l -= 0.35
                        }
                        r[2]
                    }
                    Wall::Plaster | Wall::Timber => {
                        if noise(i as f32 / 5.0, j as f32 / 4.0, 3) > 0.72 {
                            l -= 0.45
                        }
                        r[2]
                    }
                    Wall::Stone => {
                        let row = j / 7;
                        let off = (hash(row, 1, 5) % 9) as i32;
                        let cw = 11;
                        let (cx, cy) = ((i + off) % cw, j % 7);
                        let v = hf((i + off) / cw, row, 9) - 0.5;
                        if cx == 0 || cy == 6 {
                            l -= 1.9
                        } else if cy == 0 || cx == 1 {
                            l += 0.8
                        } else if cy == 5 {
                            l -= 0.5
                        }
                        l += v * 1.4;
                        r[2]
                    }
                    Wall::Brick => {
                        let row = j / 4;
                        let (cx, cy) = ((i + row % 2 * 4) % 8, j % 4);
                        if cx == 7 || cy == 3 {
                            l += 1.3
                        } else {
                            l += (hf((i + row % 2 * 4) / 8, row, 2) - 0.5) * 1.6
                        }
                        r[2]
                    }
                    Wall::Log => {
                        let k = (j % 7) as f32;
                        l += 0.9 - (k - 1.5).abs() * 0.42;
                        if k == 6.0 {
                            l = -2.6
                        }
                        if hash(i / 7, j / 7, 8) % 6 == 0 && j % 7 == 3 {
                            l -= 0.8
                        }
                        r[2]
                    }
                };
                self.im.set(x + i, y + j, tone(c, l));
            }
        }
        if m == Wall::Timber {
            let t = 0x6a4430;
            for bx in [0, w / 4, w / 2, w * 3 / 4, w - 4] {
                self.beam(x + bx, y + 2, 4, h - 2, t)
            }
            self.beam(x, y + 2, w, 3, t);
            self.beam(x, y + h / 2 + 2, w, 3, t);
            for (a, b) in [(4, w / 4), (w * 3 / 4 + 4, w - 4)] {
                let (x0, x1, y0, y1) = (x + a, x + b, y + h / 2 + 5, y + h);
                for k in 0..3 {
                    self.im.line(x0 + k, y1, x1 - 3 + k, y0, ramp(t)[2 - (k == 2) as usize])
                }
            }
        }
        if m == Wall::Log {
            for bx in [x - 2, x + w - 3] {
                let mut j = 0;
                while j < h {
                    self.im.ball(bx as f32 + 2.5, y as f32 + j as f32 + 3.0, 3.2, 3.2, col);
                    self.im.set(bx + 2, y + j + 2, r[4]);
                    j += 7
                }
            }
        }
        // foundation stones
        if m != Wall::Stone {
            for i in 0..w {
                for j in 0..4 {
                    let c = ramp(0x8a8698);
                    let k = (i + j / 4) % 9;
                    self.im.set(
                        x + i,
                        y + h - 4 + j,
                        if j == 0 {
                            c[3]
                        } else if k == 0 || j == 3 {
                            c[0]
                        } else {
                            c[1 + (hash(i / 9, 0, 3) % 2) as usize]
                        },
                    )
                }
            }
        }
    }
    pub fn beam(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let r = ramp(c);
        self.im.rect(x, y, w, h, r[2]);
        self.im.rect(x, y, w, 1, r[3]);
        self.im.rect(x, y, 1, h, r[3]);
        self.im.rect(x, y + h - 1, w, 1, r[0]);
        self.im.rect(x + w - 1, y, 1, h, r[1]);
    }
    /// Roof slope facing the viewer. `inset` narrows the ridge, `pitch` is how the sides run down from it.
    #[allow(clippy::too_many_arguments)]
    pub fn roof(&mut self, x: i32, y: i32, w: i32, h: i32, inset: i32, col: u32, tile: Tile, pitch: Pitch) {
        let side = |j: i32| {
            let t = j as f32 / h as f32;
            (inset as f32
                * match pitch {
                    Pitch::Plain => 1.0 - t,
                    Pitch::Flare => (1.0 - t).powf(2.1),
                    Pitch::Broken if t < KERB => 1.0 - t * 0.9,
                    Pitch::Broken => (1.0 - t) * 0.42,
                }) as i32
        };
        // a second colour for the roofs that have a pattern laid into them
        let pale = mix(rgb(col), rgb(0xe8d0a8), 0.34);
        for j in 0..h {
            let t = j as f32 / h as f32;
            let ins = side(j);
            for i in ins..w - ins {
                let (row, k) = (j / 6, j % 6);
                let sx = (i + (row % 2) * 4 + 40) % 8;
                let v = hf((i + (row % 2) * 4) / 8, row, col % 97) - 0.5;
                let mut c = rgb(col);
                let mut l = 1.0 - t * 1.5 + v * 1.1;
                match tile {
                    Tile::Thatch => {
                        // straw in long bundles, combed downwards
                        l = 0.7 - t * 1.2 + (noise(i as f32 / 1.6, j as f32 / 9.0, 4) - 0.5) * 2.6;
                        l += (noise(i as f32 / 11.0, j as f32 / 7.0, 6) - 0.5) * 1.4;
                        // a thicker ridge, cut in points and stitched down
                        let point = 10 + ((i % 12) - 6).abs() / 2;
                        if j < point {
                            l += 0.6;
                            if j == 5 || (i + j) % 6 == 0 && (3..8).contains(&j) {
                                l -= 1.5
                            }
                        } else if j < point + 2 {
                            l -= 1.8
                        }
                    }
                    Tile::Seam => {
                        if i % 9 == 0 {
                            l += 1.2
                        } else if i % 9 == 1 {
                            l -= 1.2
                        }
                        l -= v * 0.8
                    }
                    Tile::Pan => {
                        // round clay tiles, lapping in columns
                        let (p, k, row) = (i % 6, j % 8, j / 8);
                        let v = hf(i / 6, row, col % 89) - 0.5;
                        l = 0.7 - t * 1.2 + v * 1.3 + [-1.5, 0.1, 1.0, 0.8, 0.1, -0.7][p as usize];
                        let lip = if (2..4).contains(&p) { 7 } else { 6 };
                        if k == lip {
                            l -= 1.6
                        } else if k == lip - 1 {
                            l += 0.4
                        }
                    }
                    Tile::Diamond => {
                        let (a, b) = ((i + j).div_euclid(10), (i - j + 200).div_euclid(10));
                        let (p, q) = ((i + j).rem_euclid(10), (i - j + 200).rem_euclid(10));
                        l = 0.8 - t * 1.4 + (hf(a, b, col % 83) - 0.5) * 1.5;
                        if p == 9 || q == 0 {
                            l -= 1.6
                        } else if p == 0 || q == 9 {
                            l += 0.6
                        }
                    }
                    Tile::Bands | Tile::Scale => {
                        let band = tile == Tile::Bands && (row + 1) % 4 < 2;
                        if band {
                            c = pale
                        }
                        // bands are pointed, the rest is round
                        let low = if band { 5 - ((sx - 4).abs() + 1) / 2 } else { 5 - (sx == 0 || sx == 7) as i32 };
                        if k >= low {
                            l -= 1.7
                        } else if k == 0 {
                            l -= 0.9
                        } else if k == 3 {
                            l += 0.5
                        }
                        if sx == 0 {
                            l -= 0.6
                        }
                    }
                    Tile::Shake => {
                        // split by hand: no two the same width or length
                        let (row, k) = (j / 7, j % 7);
                        let mut at = -((hash(row, 1, 61) % 7) as i32);
                        let mut n = 0;
                        while at + 5 + (hash(n, row, 62) % 6) as i32 <= i {
                            at += 5 + (hash(n, row, 62) % 6) as i32;
                            n += 1
                        }
                        l = 0.8 - t * 1.3 + (hf(n, row, 63) - 0.5) * 2.2 + (hf(i, j / 4, 64) - 0.5) * 0.5;
                        let low = 5 + (hash(n, row, 65) % 2) as i32;
                        if k >= low || i == at {
                            l -= 1.7
                        } else if k == low - 1 {
                            l += 0.5
                        }
                    }
                    Tile::Slab => {
                        // stone, in courses that grow towards the eaves
                        let (mut row, mut top) = (0, 0);
                        while top + 5 + row <= j {
                            top += 5 + row;
                            row += 1
                        }
                        let wide = 10 + row * 2;
                        let i = i + row * 7;
                        l = 0.7 - t * 1.2 + (hf(i / wide, row, 71) - 0.5) * 1.8 + (hf(i, j, 72) - 0.5) * 0.5;
                        if j == top + 4 + row || i % wide == 0 {
                            l -= 1.7
                        } else if j == top || i % wide == 1 {
                            l += 0.6
                        }
                    }
                    Tile::Board => {
                        // tarred boards with a batten over every join
                        let p = i % 8;
                        l = 0.5 - t * 1.1 + (hf(i / 8, 0, 73) - 0.5) * 1.1 + (noise(i as f32, j as f32 / 6.0, 74) - 0.5) * 0.9;
                        l += match p {
                            0 => 1.3,
                            1 => 0.5,
                            2 => -1.6,
                            _ => 0.0,
                        };
                        if j % 15 == 9 && (p == 4 || p == 7) {
                            l -= 1.6
                        }
                    }
                    Tile::Zigzag => {
                        let z = (j + ((i % 16) - 8).abs()) / 6;
                        if z % 3 == 0 {
                            c = pale
                        }
                        if k == 5 || sx == 0 {
                            l -= 1.4
                        } else if k == 0 {
                            l += 0.3
                        }
                    }
                }
                if i - ins < 3 {
                    l += 0.7
                }
                if w - ins - i < 5 {
                    l -= 0.9
                }
                if pitch == Pitch::Broken {
                    // where the steep half begins
                    match j - (h as f32 * KERB) as i32 {
                        -2 => l = 1.6,
                        -1 => l = 0.6,
                        0 | 1 => l = -2.2,
                        d if d > 1 => l -= 0.25,
                        _ => {}
                    }
                }
                self.im.set(x + i, y + j, tone(c, l));
            }
        }
        // weather: moss in the damp corners, a few replaced tiles, leaves that nobody has swept
        let moss = [0x7aa850u32, 0x5f9848, 0xb08038, 0x7a9080][self.season];
        for i in 0..w * h / 26 {
            let (mx, my) = (hf(i, w, 31), hf(i, h, 32));
            let edge = (mx - 0.5).abs() * 2.0;
            if my < 0.55 && edge < 0.8 {
                continue;
            }
            let (px, py) = (x + inset / 2 + (mx * (w - inset) as f32) as i32, y + (my * h as f32) as i32);
            if noise(px as f32 / 9.0, py as f32 / 5.0, 77) < 0.52 {
                continue;
            }
            self.im.over(px, py, rgb(moss));
            self.im.over(px + 1, py, tone(rgb(moss), 0.8));
            self.im.over(px, py + 1, tone(rgb(moss), -1.0));
        }
        if tile == Tile::Scale {
            for i in 0..w / 22 {
                let (tx, ty) =
                    ((hf(i, 5, col % 91) * (w - 40) as f32) as i32 / 8 * 8 + 20, (hf(i, 6, col % 91) * h as f32) as i32 / 6 * 6);
                let c = tone(rgb(col), if i % 2 == 0 { 1.7 } else { -1.2 });
                let off = if (ty / 6) % 2 == 1 { 4 } else { 0 };
                for dy in 1..4 {
                    for dx in 1..7 {
                        self.im.over(x + tx - off + dx, y + ty + dy, c)
                    }
                }
            }
        }
        // ridge tiles
        let r = ramp(col);
        for i in inset - 1..w - inset + 1 {
            let k = (i - inset + 60) % 9;
            self.im.set(x + i, y - 2, if k == 0 { r[1] } else { r[3] });
            self.im.set(
                x + i,
                y - 1,
                if k == 0 {
                    r[0]
                } else if k == 1 {
                    rgb(0xfff4e0)
                } else {
                    r[4]
                },
            );
            self.im.set(x + i, y, if k == 0 { r[0] } else { r[3] });
            self.im.set(x + i, y + 1, if k == 0 { r[0] } else { r[2] });
            self.im.set(x + i, y + 2, r[0])
        }
        if tile == Tile::Zigzag || tile == Tile::Diamond {
            // an iron crest along the top
            for i in (inset + 3..w - inset - 3).step_by(5) {
                self.im.rect(x + i, y - 5, 1, 3, rgb(0x4a4a52));
                self.im.rect(x + i - 1, y - 4, 3, 1, rgb(0x6c6c76))
            }
        }
        for j in 3..h - 1 {
            let ins = side(j);
            for i in ins + 1..w - ins - 1 {
                let c = self.im.get(x + i, y + j);
                self.tiles.set(x + i, y + j, c)
            }
        }
        // the eaves stand proud of the wall: fascia, gutter, rafter ends and the shade beneath
        for i in 0..w {
            for d in 4..11 {
                let c = self.im.get(x + i, y + h + d);
                if c != 0 && i > 5 && i < w - 6 {
                    self.im.set(
                        x + i,
                        y + h + d,
                        tone(mix(c, rgb(0x4a3a78), 0.22 - (d - 4) as f32 * 0.02), -1.5 + (d - 4) as f32 * 0.16),
                    )
                }
            }
            if tile == Tile::Thatch {
                // straw hangs over the edge, trimmed in a soft wave
                let long = 3 + ((i as f32 / 7.0).sin() * 1.3 + hf(i, 0, 75) * 1.4) as i32;
                for d in 0..=long {
                    let l = (hf(i, d / 2, 76) - 0.5) * 1.4 - d as f32 * 0.3;
                    self.im.set(x + i, y + h + d, if d == long { tone(rgb(col), -2.4) } else { tone(rgb(col), l) })
                }
                continue;
            }
            self.im.set(x + i, y + h, r[0]);
            self.im.set(x + i, y + h + 1, rgb(0xe8dcc8));
            self.im.set(x + i, y + h + 2, rgb(0xb8a898));
            self.im.set(x + i, y + h + 3, rgb(0x5a4048));
        }
        let mut i = 9;
        while i < w - 10 && tile != Tile::Thatch {
            for d in 4..6 {
                for k in 0..3 {
                    let q = (x + i + k, y + h + d);
                    if self.im.on(q.0, q.1) {
                        self.im.set(q.0, q.1, rgb(if d == 4 { 0x9a6c4c } else { 0x5a3a34 }))
                    }
                }
            }
            i += 11
        }
    }
    /// Front-facing gable: triangular wall under two roof edges.
    pub fn gable(&mut self, cx: i32, y: i32, half: i32, h: i32, m: Wall, wall: u32, roof: u32) {
        let mut t = B::new(self.im.w, self.im.h, false, 0);
        t.wall(cx - half, y, half * 2, h + 6, m, wall);
        for j in 0..h {
            let e = half * j / h;
            for i in -e..e {
                let c = t.im.get(cx + i, y + j);
                self.im.set(cx + i, y + j, c)
            }
        }
        let r = ramp(roof);
        // the roof edge shades the wall beneath it
        for j in 0..h + 4 {
            for i in -half..half {
                let e = half * j / h;
                let d = e - i.abs();
                if (0..7).contains(&d) {
                    let c = self.im.get(cx + i, y + j);
                    if c != 0 {
                        self.im.set(cx + i, y + j, tone(mix(c, rgb(0x4a3a78), 0.16), -1.2 + d as f32 * 0.14))
                    }
                }
            }
        }
        if half > 20 {
            let t = rgb(0xf4e8d4);
            for k in 0..9 {
                self.im.set(cx - k, y + h / 4 + 6, t);
                self.im.set(cx + k - 1, y + h / 4 + 6, t)
            }
            self.im.rect(cx - 1, y + 4, 2, h / 4 + 3, t);
            self.im.rect(cx, y + 5, 1, h / 4 + 2, rgb(0xb8a090))
        }
        for k in 0..=half + 3 {
            let yy = y + h * k / half;
            for s in [-1, 1] {
                let xx = cx + s * k - (s < 0) as i32;
                for d in -5..2 {
                    let c = if d == -5 {
                        r[4]
                    } else if d < -2 {
                        if s < 0 {
                            r[3]
                        } else {
                            r[2]
                        }
                    } else if d < 0 {
                        r[if s < 0 { 2 } else { 1 }]
                    } else if d == 0 {
                        r[0]
                    } else {
                        tone(rgb(0x7a5238), 0.4)
                    };
                    self.im.set(xx, yy + d, c)
                }
                if k % 5 == 4 {
                    for d in -4..0 {
                        self.im.set(xx, yy + d, r[1])
                    }
                }
            }
        }
    }
    /// A window with its frame and sill, and shutters if it has them.
    pub fn window(&mut self, x: i32, y: i32, w: i32, h: i32, frame: u32, shutters: Option<u32>) {
        if let Some(s) = shutters {
            let r = ramp(s);
            for sx in [x - 7, x + w + 2] {
                self.im.rect(sx, y - 1, 5, h + 2, r[0]);
                self.im.rect(sx, y - 1, 4, h + 1, r[2]);
                for j in 1..h - 1 {
                    if j % 2 == 1 && (j - h / 2).abs() > 1 {
                        self.im.rect(sx + 1, y + j, 2, 1, r[1])
                    }
                }
                self.im.rect(sx, y - 1, 4, 1, r[4]);
                self.im.rect(sx, y, 1, h, r[3]);
                // a little cut-out heart of light
                self.im.set(sx + 1, y + h / 2, r[0]);
                self.im.set(sx + 2, y + h / 2, r[0]);
            }
        }
        let r = ramp(frame);
        // lintel, casing
        self.im.rect(x - 2, y - 3, w + 4, 2, r[3]);
        self.im.rect(x - 2, y - 3, w + 4, 1, r[4]);
        self.im.rect(x - 1, y - 1, w + 2, h + 2, r[1]);
        self.im.rect(x - 2, y - 1, 1, h + 1, r[3]);
        self.im.rect(x + w + 1, y - 1, 1, h + 1, r[1]);
        let v = hash(x, y, 4);
        let lace = [0xfff4e8u32, 0xf8d0c8, 0xd0e4f0, 0xf4e0a8][(v % 4) as usize];
        for j in 0..h {
            for i in 0..w {
                let g = (i + j) as f32 / (w + h) as f32;
                let mut c = if self.lit {
                    tone(rgb(0xffcc68), 1.7 - (j as f32 / h as f32) * 2.2)
                } else {
                    mix(rgb(0x3e6a9c), rgb(0x9cd4ec), 1.0 - g)
                };
                // curtains tied back
                let open = 1.0 + (j as f32 / h as f32 - 0.55).abs() * 5.0;
                let e = (i.min(w - 1 - i)) as f32;
                if w >= 10 && (e < open || j < 2 + (i % 3 == 1) as i32) {
                    c = if self.lit {
                        mix(rgb(lace), rgb(0xffb858), 0.4)
                    } else {
                        tone(rgb(lace), if i % 2 == 0 { -0.2 } else { -1.1 })
                    }
                } else if !self.lit && (i + j + 1) % 11 < 2 {
                    c = rgb(0xd8f4ff)
                }
                self.im.set(x + i, y + j, c);
            }
        }
        // something on the sill: a plant, a cat, a jug
        if w >= 12 {
            let (sx, sy) = (x + w / 2, y + h);
            let k = if self.lit { 0.5 } else { 0.0 };
            let d = |c: u32| mix(rgb(c), rgb(0x7a3a30), k);
            match v / 4 % 4 {
                0 => {
                    self.im.rect(sx + 1, sy - 3, 3, 3, d(0xc87048));
                    self.im.rect(sx, sy - 6, 5, 3, d(0x58a050));
                    self.im.set(sx + 2, sy - 7, d(0xf07090))
                }
                1 => {
                    self.im.rect(sx - 4, sy - 4, 4, 4, d(0x4a3a48));
                    self.im.set(sx - 4, sy - 5, d(0x4a3a48));
                    self.im.set(sx - 1, sy - 5, d(0x4a3a48));
                    self.im.set(sx, sy - 1, d(0x4a3a48))
                }
                2 => {
                    self.im.rect(sx + 1, sy - 4, 3, 4, d(0x88a8d8));
                    self.im.set(sx + 4, sy - 3, d(0x88a8d8))
                }
                _ => {}
            }
        }
        self.im.rect(x + w / 2, y, 1, h, r[2]);
        self.im.rect(x, y + h / 2 - 1, w, 1, r[2]);
        for i in 0..w {
            let c = self.im.get(x + i, y);
            self.im.set(x + i, y, tone(mix(c, rgb(0x283058), 0.4), -0.6))
        }
        self.im.rect(x - 3, y + h, w + 6, 2, r[3]);
        self.im.rect(x - 3, y + h, w + 6, 1, r[4]);
        self.im.rect(x - 3, y + h + 2, w + 6, 1, r[0]);
        for i in -2..w + 3 {
            for d in 3..5 {
                let c = self.im.get(x + i, y + h + d);
                if c != 0 {
                    self.im.set(x + i, y + h + d, tone(c, -0.9))
                }
            }
        }
        self.lights.push((x + w / 2, y + h / 2));
        self.panes.push((x, y, w, h));
    }
    /// Little roofed window standing out of the slope.
    pub fn dormer(&mut self, cx: i32, y: i32, wall: u32, roof: u32, frame: u32) {
        let r = ramp(roof);
        for j in 0..18 {
            for i in 0..6 {
                self.im.over(cx + 10 + i - j / 4, y + 8 + j, tone(self.im.get(cx + 10 + i - j / 4, y + 8 + j), -1.2))
            }
        }
        self.wall(cx - 9, y + 5, 18, 17, Wall::Plank, wall);
        self.window(cx - 5, y + 9, 10, 9, frame, None);
        for k in 0..13 {
            for s in [-1, 1] {
                let xx = cx + s * k - (s < 0) as i32;
                let yy = y + k * 3 / 5;
                for d in 0..5 {
                    self.im.set(
                        xx,
                        yy + d,
                        if d == 0 {
                            r[4]
                        } else if d == 4 {
                            r[0]
                        } else if s < 0 {
                            r[3]
                        } else {
                            r[1]
                        },
                    )
                }
            }
        }
    }
    /// Iron weathervane on a ridge.
    pub fn vane(&mut self, x: i32, y: i32, what: &str) {
        let c = rgb(0x3a3448);
        let g = rgb(0xf0c850);
        self.im.rect(x, y - 12, 1, 13, c);
        self.im.set(x, y - 6, g);
        let m = match what {
            "hen" => &["....##..", "#..####.", "##.###..", ".#####..", "..###..."][..],
            "fish" => &["........", "#..####.", "########", "#..####.", "........"][..],
            "moon" => &["...##...", "..##....", "..##....", "..###..#", "...###.."][..],
            _ => &["...#....", "..##....", "########", "..##....", "...#...."][..],
        };
        self.im.blit(&Img::text(m, &[('#', 0xd8a840)]), x - 4, y - 17);
    }
    /// Blossom climbing a wall or up round a door.
    pub fn roses(&mut self, pts: &[(i32, i32)], col: u32) {
        let g = ramp([0x4f9a48u32, 0x3f8a44, 0xa87838, 0x6a7a68][self.season]);
        for p in pts.windows(2) {
            let n = (p[1].0 - p[0].0).abs().max((p[1].1 - p[0].1).abs()).max(1);
            for k in 0..=n {
                let (x, y) = (p[0].0 + (p[1].0 - p[0].0) * k / n, p[0].1 + (p[1].1 - p[0].1) * k / n);
                self.im.over(x, y, g[0]);
                for q in 0..4 {
                    let v = hash(x * 5 + q, y, 6);
                    let (dx, dy) = ((v % 7) as i32 - 3, (v / 7 % 6) as i32 - 2);
                    if self.season == 3 && v % 3 != 0 {
                        continue;
                    }
                    self.im.over(x + dx, y + dy, g[2 + (v / 50 % 2) as usize]);
                    self.im.over(x + dx, y + dy + 1, g[1]);
                    if self.season < 2 && v % 9 == 0 {
                        let c = rgb(col);
                        self.im.over(x + dx, y + dy, c);
                        self.im.over(x + dx + 1, y + dy, tone(c, 1.2));
                        self.im.over(x + dx, y + dy + 1, tone(c, -1.0));
                        self.im.over(x + dx + 1, y + dy + 1, c)
                    }
                }
            }
        }
    }
    /// Pale boards or dressed stones up both corners, and a downpipe.
    pub fn corners(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, stone: bool) {
        let r = ramp(c);
        for (bx, s) in [(x, 0), (x + w - 5, 1)] {
            for j in 5..h - 4 {
                if stone {
                    let k = j / 6;
                    let ww = if k % 2 == 0 { 7 } else { 4 };
                    let bx = if s == 1 { x + w - ww } else { x };
                    for i in 0..ww {
                        self.im.set(
                            bx + i,
                            y + j,
                            if j % 6 == 5 {
                                r[0]
                            } else if j % 6 == 0 {
                                r[4]
                            } else {
                                r[2 + (s == 0) as usize]
                            },
                        )
                    }
                } else {
                    for i in 0..5 {
                        self.im.set(bx + i, y + j, if j < 10 { r[1] } else { r[[4, 3, 3, 2, 0][i as usize]] })
                    }
                }
            }
        }
        let px = x + w - 5;
        for j in 4..h - 3 {
            self.im.set(px, y + j, rgb(0x9a98a8));
            self.im.set(px + 1, y + j, rgb(0x6a6878));
            self.im.set(px + 2, y + j, rgb(0x4a4458));
            if j % 14 == 8 {
                self.im.rect(px - 1, y + j, 5, 1, rgb(0x4a4458))
            }
        }
        self.im.rect(px - 2, y + h - 4, 4, 2, rgb(0x6a6878));
    }
    fn wreath(&mut self, dx: i32, h: i32) {
        let c = [[0x68b050u32, 0xf8a0c0], [0x4f9a48, 0xffe070], [0xc07838, 0xe84838], [0x3a7a58, 0xe84848]][self.season];
        let (wx, wy) = (dx as f32 + 8.0, h as f32 - 27.0);
        for k in 0..14 {
            let a = k as f32 * 0.449;
            self.im.set((wx + a.cos() * 3.4) as i32, (wy + a.sin() * 3.4) as i32, ramp(c[0])[1 + (k % 3) as usize]);
            if k % 4 == 0 {
                self.im.set((wx + a.cos() * 3.4) as i32, (wy + a.sin() * 3.4) as i32, rgb(c[1]))
            }
        }
    }
    /// A door that stands on line `y1`.
    pub fn door(&mut self, x: i32, y1: i32, col: u32, round: bool) {
        let r = ramp(col);
        let (w, h) = (18, 36);
        let y = y1 - h;
        let x = x - 1;
        self.im.rect(x - 2, y - 2, w + 4, h + 2, rgb(0x5a3c30));
        self.im.rect(x - 2, y - 2, w + 4, 1, rgb(0xb08058));
        self.im.rect(x - 2, y - 2, 1, h + 2, rgb(0x96684a));
        for j in 0..h {
            for i in 0..w {
                let k = i % 6;
                self.im.set(
                    x + i,
                    y + j,
                    if k == 5 {
                        r[0]
                    } else if k == 0 {
                        r[3]
                    } else if j < 3 {
                        r[1]
                    } else {
                        r[2]
                    },
                )
            }
        }
        self.im.rect(x, y + 17, w, 1, r[0]);
        self.im.rect(x, y + 18, w, 1, r[4]);
        self.im.rect(x, y + 29, w, 1, r[0]);
        if round {
            for (i, j) in [(0, 0), (1, 0), (2, 0), (0, 1), (0, 2), (w - 1, 0), (w - 2, 0), (w - 3, 0), (w - 1, 1), (w - 1, 2)] {
                self.im.set(x + i, y + j, rgb(0x5a3c30))
            }
        }
        let g = if self.lit { rgb(0xffd878) } else { rgb(0x88b8d8) };
        self.im.rect(x + 4, y + 5, 10, 9, r[0]);
        self.im.rect(x + 5, y + 6, 8, 7, g);
        self.im.rect(x + 9, y + 6, 1, 7, r[1]);
        self.im.rect(x + 5, y + 9, 8, 1, r[1]);
        self.im.set(x + 5, y + 6, rgb(0xf0fcff));
        self.im.set(x + 6, y + 6, rgb(0xf0fcff));
        self.im.set(x + 5, y + 7, rgb(0xf0fcff));
        self.im.rect(x + 4, y + 14, 10, 1, r[4]);
        self.im.rect(x + 15, y + 20, 2, 2, rgb(0xf0c040));
        self.im.set(x + 16, y + 21, rgb(0xa87820));
        // hinges, transom glass and a little hood
        for hy in [4, 24] {
            self.im.rect(x, y + hy, 5, 1, rgb(0x2a2030))
        }
        self.im.rect(x - 4, y - 5, w + 8, 3, rgb(0xb8845c));
        self.im.rect(x - 4, y - 5, w + 8, 1, rgb(0xe8c090));
        self.im.rect(x - 4, y - 2, w + 8, 1, rgb(0x3a2030));
        // step, seen from above, with its mat
        self.im.rect(x - 4, y1 - 4, w + 8, 4, rgb(0xc8c4cc));
        self.im.rect(x - 1, y1 - 4, w + 2, 2, rgb(0xc08850));
        for k in 0..9 {
            self.im.set(x + k * 2, y1 - 4, rgb(0x8a5838))
        }
        self.im.rect(x - 4, y1 - 2, w + 8, 1, rgb(0xe4e0e4));
        self.im.rect(x - 4, y1 - 1, w + 8, 1, rgb(0x7a7688));
    }
    /// A pair of doors under one lintel, meeting at `mid`.
    pub fn doors(&mut self, mid: i32, y1: i32, col: u32) {
        self.door(mid - 17, y1, col, false);
        for y in y1 - 44..y1 {
            for i in 0..24 {
                let c = self.im.get(mid - 1 - i, y);
                self.im.set(mid + i, y, c)
            }
        }
        self.im.rect(mid, y1 - 36, 1, 36, tone(rgb(col), -2.4))
    }
    pub fn chimney(&mut self, x: i32, y: i32, h: i32) {
        self.wall(x, y, 10, h, Wall::Brick, 0x9a5a50);
        for j in 0..h {
            self.im.set(x + 9, y + j, rgb(0x5a3038));
            self.im.set(x + 8, y + j, tone(self.im.get(x + 8, y + j), -1.0));
            self.im.set(x, y + j, tone(self.im.get(x, y + j), 0.8))
        }
        for (px, c) in [(x + 1, 0xc87850u32), (x + 5, 0xb86844)] {
            self.im.rect(px, y - 8, 4, 6, rgb(c));
            self.im.rect(px, y - 8, 1, 6, tone(rgb(c), 1.2));
            self.im.rect(px + 3, y - 8, 1, 6, tone(rgb(c), -1.2));
            self.im.rect(px, y - 8, 4, 1, rgb(0x2a2030))
        }
        self.im.rect(x - 1, y - 3, 12, 4, rgb(0xb0a8b0));
        self.im.rect(x - 1, y - 3, 12, 1, rgb(0xd8d4d8));
        self.im.rect(x - 1, y, 12, 1, rgb(0x6a6070));
        self.im.rect(x + 2, y - 3, 6, 1, rgb(0x2a2030));
    }
    pub fn awning(&mut self, x: i32, y: i32, w: i32, h: i32, a: u32, b: u32) {
        for j in 0..h {
            for i in 0..w {
                let s = (i / 6) % 2 == 0;
                let l = 0.8 - j as f32 / h as f32 * 1.6;
                if j == h - 1 && (i % 6 == 0 || i % 6 == 5) {
                    continue;
                }
                self.im.set(x + i, y + j, tone(rgb(if s { a } else { b }), l))
            }
        }
        self.im.rect(x, y, w, 1, tone(rgb(a), 2.0));
        for i in 0..w {
            for d in 0..3 {
                let c = self.im.get(x + i, y + h + d);
                if c != 0 {
                    self.im.set(x + i, y + h + d, tone(c, -1.3))
                }
            }
        }
    }
    /// A trade sign hung from two hooks, its lower edge at `foot` and its middle at `mid`.
    pub fn sign(&mut self, mid: i32, foot: i32, what: &str) {
        let im = signs::board(what);
        let (x, y) = (mid - im.w / 2, foot - im.h);
        // it stands off the wall a little
        for i in 0..im.w {
            for d in 0..2 {
                let c = self.im.get(x + i, foot + d);
                if c != 0 {
                    self.im.set(x + i, foot + d, tone(c, -1.4))
                }
            }
        }
        if signs::bare(what) {
            let bar = rgb(0x34303a);
            self.im.rect(x - 1, y - 4, im.w + 2, 1, bar);
            self.im.rect(x - 1, y - 5, im.w + 2, 1, rgb(0x74707c));
            for h in [x + im.w / 4, x + im.w - 1 - im.w / 4] {
                // down to wherever the thing itself begins
                let n = (0..im.h).find(|&k| im.on(h - x, k)).unwrap_or(0);
                for k in 0..4 + n {
                    self.im.set(h, y - 4 + k, if k % 2 == 0 { bar } else { rgb(0x9c98a4) })
                }
            }
        } else {
            for h in [x + im.w / 2 - 5, x + im.w / 2 + 4] {
                self.im.rect(h, y - 2, 1, 4, rgb(0x2c2024))
            }
        }
        self.im.blit(&im, x, y)
    }
    pub fn ivy(&mut self, x: i32, y: i32, w: i32, h: i32, seed: u32) {
        let col = [0x5aa848u32, 0x3f8f44, 0xc86830, 0x7a8a78][self.season];
        for i in 0..w * h / 9 {
            let (dx, dy) = (hf(i, 1, seed), hf(i, 2, seed));
            if dx > 1.0 - dy * 0.75 {
                continue;
            }
            let (px, py) = (x + (dx * w as f32) as i32, y + (dy * h as f32) as i32);
            let r = ramp(col);
            self.im.over(px, py, r[2]);
            self.im.over(px + 1, py, r[3]);
            self.im.over(px, py + 1, r[1]);
            self.im.over(px + 1, py + 1, r[1]);
        }
    }
    /// What the season leaves lying on the bare roof: a blanket of snow with the odd tile showing, or a scatter of leaves.
    fn weather(&mut self) {
        let (w, h) = (self.im.w, self.im.h);
        let bare = |b: &B, x: i32, y: i32| b.tiles.on(x, y) && b.tiles.get(x, y) == b.im.get(x, y);
        let rows: Vec<i32> = (0..h).filter(|&y| (0..w).any(|x| bare(self, x, y))).collect();
        let (Some(&top), Some(&end)) = (rows.first(), rows.last()) else { return };
        if self.season == 2 {
            for i in 0..w * (end - top) / 90 {
                let (x, y) = ((hash(i, 1, 44) % w as u32) as i32, top + (hash(i, 2, 44) % (end - top).max(1) as u32) as i32);
                // they gather towards the gutter
                if !bare(self, x, y) || !bare(self, x + 2, y + 1) || hf(i, 3, 44) > 0.25 + (y - top) as f32 / (end - top) as f32 {
                    continue;
                }
                let c = rgb([0xd86a28, 0xb83c28, 0xe8b038, 0xa8602c][hash(i, 4, 44) as usize % 4]);
                self.im.set(x, y, c);
                self.im.set(x + 1, y, tone(c, 0.9));
                self.im.set(x + 1, y + 1, tone(c, -1.2));
                if i % 2 == 0 {
                    self.im.set(x + 2, y + 1, tone(c, -0.4))
                }
            }
            return;
        }
        if self.season != 3 {
            return;
        }
        let lies = |x: i32, y: i32| {
            // it slides off the lower courses first, and never quite evenly
            let down = (y - top) as f32 / (end - top).max(1) as f32;
            let n = noise(x as f32 / 17.0, y as f32 / 8.0, 45) * 0.7 + noise(x as f32 / 5.0, y as f32 / 4.0, 46) * 0.3;
            n > 0.17 + down * down * 0.42
        };
        let src: Vec<bool> = (0..w * h).map(|i| bare(self, i % w, i / w)).collect();
        let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && src[(y * w + x) as usize] && lies(x, y);
        for y in top..=end {
            for x in 0..w {
                if !on(x, y) {
                    // a line of shade where the blanket ends
                    if on(x, y - 1) && src[(y * w + x) as usize] {
                        self.im.set(x, y, mix(self.im.get(x, y), rgb(0x3c4c78), 0.35))
                    }
                    continue;
                }
                let under = self.im.get(x, y);
                let c = if !on(x, y + 1) {
                    rgb(0xb0c4e4)
                } else if !on(x, y - 1) || !on(x - 1, y) {
                    rgb(0xffffff)
                } else if hash(x / 2, y, 47) % 23 == 0 {
                    rgb(0xd4e2f4)
                } else {
                    rgb(0xecf3fc)
                };
                self.im.set(x, y, mix(c, under, 0.05))
            }
        }
        // icicles along the eaves
        for x in 1..w - 1 {
            let Some(y) = (0..h).rev().find(|&y| src[(y * w + x) as usize]) else { continue };
            let k = hash(x, 5, 48);
            if y + 8 < end || k % 5 > 1 {
                continue;
            }
            for i in 0..2 + (k / 5 % 4) as i32 {
                self.im.over(x, y + 2 + i, rgb(if i == 0 { 0xf4faff } else { 0xc0daf0 }))
            }
        }
    }
    fn finish(mut self) -> (Img, Vec<(i32, i32)>) {
        self.weather();
        self.im.outline();
        if self.season == 3 {
            snow(&mut self.im, 5)
        }
        (self.im, self.lights)
    }
}

/// A blanket of snow over whatever in these columns comes up to somewhere in `rows`, thickest where it lies flat.
pub fn drift(im: &mut Img, cols: (i32, i32), rows: std::ops::Range<i32>, depth: i32, seed: u32) {
    let s = im.clone();
    let top = |x: i32| rows.clone().take_while(|y| *y < s.h).find(|y| s.on(x, *y) && s.on(x, y + 3));
    for x in cols.0..cols.1.min(s.w) {
        let Some(y) = top(x) else { continue };
        let steep = match (top(x - 4), top(x + 4)) {
            (Some(a), Some(b)) => ((a - b).abs() as f32 / 8.0).min(1.5),
            _ => 1.0,
        };
        // it ends in soft scallops
        let n = (noise(x as f32 / 9.0, 3.0, seed) - 0.5) * 0.6;
        let d = (depth as f32 * (1.0 + n) * (1.0 - steep * 0.3)) as i32;
        for k in 0..d.max(2) {
            if !s.on(x, y + k) {
                break;
            }
            let c = if k >= d - 1 {
                0xa8bce0
            } else if k >= d - 3 {
                0xd4e0f4
            } else if k == 0 {
                0xffffff
            } else {
                0xecf2fc
            };
            im.set(x, y + k, rgb(c))
        }
    }
}

/// Lay snow on every upward-facing edge.
pub fn snow(im: &mut Img, depth: i32) {
    let s = im.clone();
    for x in 0..s.w {
        let mut run = -1;
        for y in 0..s.h {
            if s.on(x, y) {
                if run < 0 && y + 6 < s.h {
                    let d = depth - 2 + (hash(x / 3, y / 5, 71) % 3) as i32;
                    let mut n = 0;
                    while n < 14 && s.on(x, y + n) {
                        n += 1
                    }
                    if n > 4 {
                        for k in 0..d.min(n - 2) {
                            im.set(
                                x,
                                y + k,
                                if k == d - 1 {
                                    rgb(0xa8bce0)
                                } else if k == 0 {
                                    rgb(0xffffff)
                                } else {
                                    rgb(0xe8f0fc)
                                },
                            )
                        }
                    }
                }
                run = 1;
            } else {
                run = -1
            }
        }
    }
}

/// Smoke rises from here (relative to the image), if the building has a chimney.
pub fn chimney_at(kind: &str) -> Option<(i32, i32)> {
    Some(match kind {
        "bakery" => (109, 6),
        "postoffice" => (16, 18),
        "farmhouse" => (127, 10),
        "inn" => (32, 10),
        "smithy" => (124, 6),
        "store" => (17, 12),
        "clinic" => (47, 11),
        "carpenter" => (128, 14),
        "ranch" => (30, 16),
        "witchhut" => (92, 14),
        "beachhut" => (24, 12),
        "manor" => (34, 8),
        "tearoom" => (64, 12),
        "harbour" => (28, 12),
        "netloft" => (22, 12),
        "gablehouse" => (102, 10),
        "lamphouse" => (24, 12),
        "lodge" => (70, 12),
        "stilthouse" => (26, 10),
        "florist" => (84, 12),
        "school" => (132, 14),
        "workshed" => (89, 9),
        _ => return None,
    })
}

/// The same for one of Reedmere's, from its middle and its foot.
pub fn reed_smoke(var: u32) -> Option<(i32, i32)> {
    let (w, h) = reed::size(var);
    reed::smoke(var).map(|(x, y)| (x - w / 2, h - y))
}

/// Pixel height of building art.
pub fn height(kind: &str) -> Option<i32> {
    Some(match kind {
        "farmhouse" => 126,
        "inn" => 148,
        "store" => 142,
        "museum" => 132,
        "clinic" => 154,
        "smithy" => 118,
        "carpenter" => 122,
        "ranch" => 120,
        "manor" => 144,
        "beachhut" => 110,
        "witchhut" => 126,
        "tearoom" => 144,
        "school" => 130,
        "harbour" => 128,
        "netloft" => 110,
        "gablehouse" => 112,
        "bakery" => 112,
        "postoffice" => 150,
        "lamphouse" => 106,
        "hermitage" => 100,
        "lodge" => 108,
        "stilthouse" => 116,
        "florist" => 112,
        "tent" => 74,
        "listening" => 136,
        "hulk" => 146,
        "coop" => 106,
        "barn" => 130,
        "greenhouse" => 122,
        "storehouse" => 106,
        "workshed" => 102,
        "presshouse" => 120,
        _ => return None,
    })
}

/// The sizes that `build` works out have to be the ones each house really has.
#[test]
fn heights_are_right() {
    for k in [
        "farmhouse",
        "inn",
        "store",
        "museum",
        "clinic",
        "smithy",
        "carpenter",
        "ranch",
        "manor",
        "beachhut",
        "witchhut",
        "tearoom",
        "school",
        "harbour",
        "netloft",
        "gablehouse",
        "bakery",
        "postoffice",
        "lamphouse",
        "hermitage",
        "lodge",
        "stilthouse",
        "florist",
        "tent",
        "listening",
        "hulk",
        "coop",
        "barn",
        "greenhouse",
        "storehouse",
        "workshed",
        "presshouse",
    ] {
        assert_eq!(height(k), building(k, 0, 0, false).map(|b| b.0.h), "{k}");
    }
}

/// `var`: house level for the farmhouse, building tier for coop and barn.
pub fn building(kind: &str, var: u32, season: usize, lit: bool) -> Option<(Img, Vec<(i32, i32)>)> {
    let (mut im, lights) = build(kind, var, season, lit)?.finish();
    if season == 3 {
        // roofs that aren't roofs: a dome, canvas, and a cabin on a wreck
        let w = im.w;
        match kind {
            "listening" => drift(&mut im, (39, 148), 0..62, 24, 741),
            // glass is warm, and keeps it only along the ridge
            "greenhouse" => drift(&mut im, (12, w - 12), 4..30, 13, 745),
            "tent" => drift(&mut im, (4, w - 4), 11..50, 15, 742),
            "hulk" => {
                drift(&mut im, (4, 62), 20..90, 9, 743);
                drift(&mut im, (100, 168), 40..100, 7, 744)
            }
            _ => {}
        }
    }
    Some((im, lights))
}

/// Where bare roof shows: not the gables, dormers and chimneys standing in front of it, and none of the walls.
pub fn roof_mask(kind: &str, var: u32) -> Option<Vec<bool>> {
    let b = build(kind, var, 0, false)?;
    Some(
        (0..b.im.w * b.im.h)
            .map(|i| {
                let (x, y) = (i % b.im.w, i / b.im.w);
                b.tiles.on(x, y) && b.tiles.get(x, y) == b.im.get(x, y)
            })
            .collect(),
    )
}

/// Every window, as (x, y, width, height).
pub fn panes(kind: &str, var: u32) -> Vec<(i32, i32, i32, i32)> {
    build(kind, var, 0, false).map(|b| b.panes).unwrap_or_default()
}

/// The plot a building goes up on, in pixels: its picture, where the front door and the walls start, and the state it is in.
struct Lot {
    w: i32,
    h: i32,
    dx: i32,
    x0: i32,
    iw: i32,
    var: u32,
    lit: bool,
}

/// Draws a house by name. None if there is no such house.
fn build(kind: &str, var: u32, season: usize, lit: bool) -> Option<B> {
    if kind == "reedhouse" {
        let (w, h) = reed::size(var);
        let mut b = B::new(w, h, lit, season);
        reed::reedhouse(&mut b, &Lot { w, h, dx: w / 2 - 8, x0: 8, iw: w - 16, var, lit });
        return Some(b);
    }
    // (footprint w, h, extra height, door offset)
    let (fw, fh, up, door) = match kind {
        "farmhouse" => (9, 5, 34, 4),
        "inn" => (11, 6, 40, 5),
        "store" => (4, 5, 50, 1),
        "museum" => (10, 5, 40, 4),
        "clinic" => (3, 5, 62, 1),
        "smithy" => (9, 5, 26, 4),
        "carpenter" => (9, 5, 30, 4),
        "ranch" => (9, 5, 28, 4),
        "manor" => (13, 5, 52, 6),
        "beachhut" => (8, 4, 34, 4),
        "tearoom" => (4, 5, 52, 2),
        "school" => (9, 5, 38, 4),
        "harbour" => (9, 5, 36, 4),
        "netloft" => (7, 4, 34, 3),
        "gablehouse" => (7, 4, 36, 3),
        "lamphouse" => (7, 4, 30, 3),
        "bakery" => (8, 4, 36, 3),
        "postoffice" => (3, 5, 58, 1),
        "witchhut" => (7, 4, 50, 3),
        "lodge" => (5, 4, 32, 2),
        "stilthouse" => (7, 4, 40, 3),
        "florist" => (6, 4, 36, 2),
        "tent" => (4, 3, 14, 1),
        "listening" => (11, 5, 44, 5),
        "hulk" => (11, 4, 70, 3),
        "hermitage" => (6, 4, 24, 3),
        "coop" => (6, 4, 30, 2),
        "barn" => (8, 5, 38, 3),
        "greenhouse" => (8, 5, 30, 3),
        "storehouse" => (7, 4, 30, 3),
        "workshed" => (6, 4, 26, 2),
        "presshouse" => (10, 5, 28, 6),
        _ => return None,
    };
    let (w, h) = (fw * 16 + 16, fh * 16 + up + 12); // the front wall has to be taller than the people
    let mut b = B::new(w, h, lit, season);
    let lot = Lot { w, h, dx: 8 + door * 16, x0: 8, iw: fw * 16, var, lit };
    let raise = match kind {
        "farmhouse" => farmstead::farmhouse,
        "inn" => village::inn,
        "store" => terrace::store,
        "museum" => village::museum,
        "clinic" => terrace::clinic,
        "smithy" => outskirts::smithy,
        "carpenter" => outskirts::carpenter,
        "ranch" => outskirts::ranch,
        "manor" => village::manor,
        "beachhut" => outskirts::beachhut,
        "tearoom" => terrace::tearoom,
        "school" => village::school,
        "harbour" => outskirts::harbour,
        "netloft" => outskirts::netloft,
        "gablehouse" => outskirts::gablehouse,
        "bakery" => village::bakery,
        "postoffice" => terrace::postoffice,
        "lamphouse" => outskirts::lamphouse,
        "witchhut" => outskirts::witchhut,
        "lodge" => outskirts::lodge,
        "stilthouse" => outskirts::stilthouse,
        "florist" => flowers::florist,
        "tent" => flowers::tent,
        "listening" => listening::listening,
        "hulk" => wreck::hulk,
        "hermitage" => outskirts::hermitage,
        "coop" => farmstead::coop,
        "greenhouse" => plots::greenhouse,
        "storehouse" => plots::storehouse,
        "workshed" => plots::workshed,
        "presshouse" => hill::presshouse,
        _ => farmstead::barn,
    };
    raise(&mut b, &lot);
    Some(b)
}

/// The way into the cellar: two plank doors on a low slope of stone, against the side of the house, one of them thrown
/// open. While it's being dug there's only the hole, with boards round it.
pub fn hatch(done: bool, season: usize) -> Img {
    let mut im = Img::new(27, 29);
    let s = ramp(0x9a9488);
    let (white, blue) = (rgb(0xf0f4fa), rgb(0xc4d2e8));
    if !done {
        im.ell(13.0, 21.0, 12.0, 6.5, rgb(0x7a5a3c));
        im.ell(13.0, 21.0, 9.5, 4.6, rgb(0x3a2820));
        // a ladder's top
        for x in [10, 15] {
            im.rect(x, 7, 2, 15, rgb(0xb88854))
        }
        for y in [9, 13, 17] {
            im.rect(10, y, 7, 2, rgb(0xd8ac74))
        }
        for x in [2, 23] {
            im.rect(x, 17, 2, 11, rgb(0xb08050));
            im.rect(x, 17, 1, 11, rgb(0xd0a070))
        }
        im.rect(1, 20, 25, 2, rgb(0xc8965c));
        im.rect(1, 20, 25, 1, rgb(0xe4b87c));
        if season == 3 {
            snow(&mut im, 2)
        }
        im.outline();
        return im;
    }
    // the cheeks: stone, and a lintel across the back
    for (x, lit) in [(1, 0.5f32), (22, -0.3)] {
        for y in 7..28 {
            for i in 0..4 {
                let joint = y % 5 == 4 || (i + y / 5 % 2 * 2) % 5 == 0 && i > 0;
                im.set(x + i, y, if joint { s[1] } else { tone(s[2], lit + (y / 5 % 3) as f32 * 0.25) })
            }
        }
    }
    im.rect(1, 5, 25, 3, s[3]);
    im.rect(1, 5, 25, 1, s[4]);
    im.rect(1, 7, 25, 1, s[1]);
    // the left door lies shut
    let w = ramp(0xa06c40);
    for y in 8..26 {
        for i in 0..8 {
            im.set(5 + i, y, tone(if i % 4 == 3 { w[1] } else { w[2] }, 0.9 - (y - 8) as f32 / 16.0))
        }
    }
    for y in [11, 21] {
        im.rect(5, y, 8, 2, rgb(0x5c5a60));
        im.rect(5, y, 8, 1, rgb(0x8c8a90))
    }
    im.rect(10, 16, 2, 2, rgb(0xd8b060));
    // the right one is open: steps going down
    im.rect(13, 8, 9, 18, rgb(0x241c1e));
    for k in 0..4 {
        let (y, l) = (23 - k * 4, -(k as f32) * 0.85);
        im.rect(14, y, 7, 1, tone(rgb(0xb4aca0), l + 0.4));
        im.rect(14, y + 1, 7, 2, tone(rgb(0x7c766e), l - 0.3))
    }
    im.rect(13, 8, 1, 18, w[0]);
    im.rect(1, 26, 25, 2, s[2]);
    im.rect(1, 26, 25, 1, s[4]);
    if season == 3 {
        // it lies on the stone and on the door that's shut, and has slid off the lower half
        for x in 1..26 {
            im.rect(x, 5, 1, 2 + (hash(x / 2, 3, 71) % 2) as i32, white)
        }
        for x in 5..13 {
            let n = 7 + (hash(x / 2, 5, 72) % 4) as i32;
            im.rect(x, 8, 1, n, white);
            im.set(x, 7 + n, blue)
        }
        for x in [1, 22] {
            im.rect(x, 7, 4, 2, white);
            im.rect(x, 9, 4, 1, blue)
        }
        im.rect(1, 26, 25, 1, white)
    }
    im.outline();
    im
}
