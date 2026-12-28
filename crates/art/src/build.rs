//! Exterior buildings. Each is composed from walls, roofs, gables, windows and trimmings.
//! Images are anchored bottom-centre on their map footprint.
use crate::canvas::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq)]
pub enum Wall {
    Plank,
    Plaster,
    Timber,
    Stone,
    Brick,
    Log,
}

pub struct B {
    pub im: Img,
    pub lit: bool,
    pub season: usize,
    pub lights: Vec<(i32, i32)>,
    tiles: Img,
    panes: Vec<(i32, i32, i32, i32)>,
}

impl B {
    fn new(w: i32, h: i32, lit: bool, season: usize) -> B {
        B { im: Img::new(w, h), lit, season, lights: vec![], tiles: Img::new(w, h), panes: vec![] }
    }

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
    /// Roof slope facing the viewer. `inset` narrows the ridge.
    pub fn roof(&mut self, x: i32, y: i32, w: i32, h: i32, inset: i32, col: u32, style: u8) {
        for j in 0..h {
            let t = j as f32 / h as f32;
            let ins = (inset as f32 * (1.0 - t)) as i32;
            for i in ins..w - ins {
                let row = j / 6;
                let k = j % 6;
                let sx = (i + (row % 2) * 4 + 40) % 8;
                let v = hf((i + (row % 2) * 4) / 8, row, col % 97) - 0.5;
                let mut l = 1.0 - t * 1.5 + v * 1.1;
                match style {
                    1 => {
                        l = 0.8 - t * 1.4 + (noise(i as f32 / 2.0, j as f32 / 7.0, 4) - 0.5) * 3.0;
                        if k == 5 {
                            l -= 1.0
                        }
                    }
                    2 => {
                        if i % 9 == 0 {
                            l += 1.2
                        } else if i % 9 == 1 {
                            l -= 1.2
                        }
                        l -= v * 0.8
                    }
                    _ => {
                        let round = if k == 5 {
                            true
                        } else if k == 4 {
                            sx == 0 || sx == 7
                        } else {
                            false
                        };
                        if round {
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
                }
                if i - ins < 3 {
                    l += 0.7
                }
                if w - ins - i < 5 {
                    l -= 0.9
                }
                self.im.set(x + i, y + j, tone(rgb(col), l));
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
        if style == 0 {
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
        for j in 3..h - 1 {
            let ins = (inset as f32 * (1.0 - j as f32 / h as f32)) as i32;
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
            self.im.set(x + i, y + h, r[0]);
            self.im.set(x + i, y + h + 1, rgb(0xe8dcc8));
            self.im.set(x + i, y + h + 2, rgb(0xb8a898));
            self.im.set(x + i, y + h + 3, rgb(0x5a4048));
        }
        let mut i = 9;
        while i < w - 10 {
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
    /// Lantern on a bracket.
    pub fn lantern(&mut self, x: i32, y: i32) {
        self.im.rect(x, y - 2, 5, 1, rgb(0x3a3040));
        self.im.rect(x + 2, y - 1, 1, 1, rgb(0x3a3040));
        self.im.rect(x, y, 5, 1, rgb(0xc8983c));
        self.im.rect(x, y + 1, 5, 6, rgb(if self.lit { 0xffd868 } else { 0xc8b888 }));
        self.im.rect(x + 1, y + 2, 2, 4, rgb(if self.lit { 0xfffce0 } else { 0xf0e8c8 }));
        self.im.rect(x, y + 7, 5, 1, rgb(0x5a4048));
        self.lights.push((x + 2, y + 4));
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
        let px = x + w - 9;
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
    /// What the household has put out for the time of year, either side of the door.
    pub fn seasonal(&mut self, dx: i32, h: i32) {
        let d = [dx - 11, dx + 20];
        match self.season {
            0 => {
                for x in d {
                    self.im.rect(x, h - 6, 7, 6, rgb(0xb86848));
                    self.im.rect(x - 1, h - 7, 9, 2, rgb(0xd88860));
                    for (i, c) in [(0, 0xf07898u32), (3, 0xffe070), (6, 0xf8f0ff)] {
                        self.im.rect(x + i, h - 12 - (i == 3) as i32 * 2, 1, 5 + (i == 3) as i32 * 2, rgb(0x4f9a48));
                        self.im.rect(x + i - 1, h - 14 - (i == 3) as i32 * 2, 3, 3, rgb(c));
                        self.im.set(x + i, h - 14 - (i == 3) as i32 * 2, tone(rgb(c), 1.3))
                    }
                }
            }
            1 => {
                for x in d {
                    self.im.rect(x, h - 7, 7, 7, rgb(0x5a80a8));
                    self.im.rect(x, h - 7, 7, 1, rgb(0xa8c8e0));
                    self.im.ball(x as f32 + 3.5, h as f32 - 10.0, 4.6, 4.0, 0x4f9a48);
                    for (i, j) in [(1, -12), (4, -13), (6, -10), (2, -9)] {
                        self.im.rect(x + i, h + j, 2, 2, rgb(0xf05868))
                    }
                }
            }
            2 => {
                for (x, y, s, c) in [
                    (dx - 7, h - 3, 4.6f32, 0xf08830u32),
                    (dx - 11, h - 8, 3.4, 0xf0a848),
                    (dx + 24, h - 3, 4.8, 0xe87828),
                    (dx + 20, h - 8, 2.8, 0x8aa850),
                ] {
                    self.im.ball(x as f32, y as f32, s, s * 0.8, c);
                    for k in [-1, 1] {
                        self.im.over(x + k * 2, y, tone(rgb(c), -1.3));
                        self.im.over(x + k * 2, y - 1, tone(rgb(c), -1.3))
                    }
                    self.im.rect(x, y - (s * 0.8) as i32 - 1, 1, 2, rgb(0x5a7a38))
                }
            }
            _ => {
                for x in d {
                    self.im.rect(x + 1, h - 4, 5, 4, rgb(0x9a4a40));
                    for k in 0..4 {
                        let e = k;
                        self.im.rect(x + 3 - e, h - 16 + k * 3, 1 + e * 2, 3, ramp(0x3a7a58)[2 - (k % 2) as usize])
                    }
                    self.im.rect(x + 3, h - 18, 1, 2, rgb(0xffe070));
                    for (i, j, c) in [(2, -12, 0xf05050u32), (4, -9, 0xffd860), (1, -7, 0x70b0f0)] {
                        self.im.set(x + i, h + j, rgb(c))
                    }
                }
            }
        }
        // wreath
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
    pub fn planter(&mut self, x: i32, y: i32, w: i32) {
        let c = [[0xf07898u32, 0xffe070], [0xf05048, 0xffffff], [0xf09030, 0xc84878], [0xd83848, 0xf4f8ff]][self.season];
        self.im.rect(x, y, w, 4, rgb(0x8a5a3c));
        self.im.rect(x, y, w, 1, rgb(0xb8804c));
        self.im.rect(x, y + 3, w, 1, rgb(0x5a3a2c));
        for i in 0..w {
            let h = (hash(i, x, 4) % 3) as i32;
            self.im.rect(x + i, y - h, 1, h + 1, ramp(0x4f9a48)[1 + (i % 3) as usize]);
        }
        for i in 0..w / 2 {
            let k = hash(i, x, 8);
            self.im.rect(x + i * 2, y - 1 - (k % 3) as i32, 2, 1, rgb(c[(k / 7 % 2) as usize]))
        }
    }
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
    /// Hanging sign with a little emblem.
    pub fn sign(&mut self, x: i32, y: i32, w: i32, h: i32, board: u32, emblem: &str) {
        self.beam(x, y, w, h, board);
        let (cx, cy) = (x + w / 2, y + h / 2);
        let p = |b: &mut B, v: &[(i32, i32, i32, i32, u32)]| {
            for (dx, dy, w, h, c) in v {
                b.im.rect(cx + dx, cy + dy, *w, *h, rgb(*c))
            }
        };
        match emblem {
            "lantern" => p(
                self,
                &[
                    (-1, -5, 3, 1, 0x4a3828),
                    (-3, -4, 7, 1, 0xf4d070),
                    (-3, -3, 7, 6, 0xffe890),
                    (-1, -2, 3, 4, 0xffffff),
                    (-3, 3, 7, 1, 0xf4d070),
                    (-3, -3, 1, 6, 0x4a3828),
                    (3, -3, 1, 6, 0x4a3828),
                ],
            ),
            "sack" => p(self, &[(-3, -2, 6, 6, 0xf4e4c0), (-2, -4, 4, 2, 0xd8b888), (-1, 0, 2, 2, 0x60a840)]),
            "anvil" => {
                p(self, &[(-5, -2, 10, 3, 0x3a3848), (-2, 1, 4, 2, 0x3a3848), (-3, 3, 7, 1, 0x3a3848), (-5, -2, 10, 1, 0x8a88a0)])
            }
            "saw" => p(
                self,
                &[
                    (-5, -1, 8, 3, 0xd8dce8),
                    (-5, 2, 1, 1, 0xd8dce8),
                    (-3, 2, 1, 1, 0xd8dce8),
                    (-1, 2, 1, 1, 0xd8dce8),
                    (1, 2, 1, 1, 0xd8dce8),
                    (3, -2, 3, 4, 0x7a4a30),
                ],
            ),
            "cross" => p(self, &[(-1, -4, 3, 9, 0xe85868), (-4, -1, 9, 3, 0xe85868)]),
            "moth" => p(
                self,
                &[
                    (-5, -3, 4, 5, 0xf4e8c0),
                    (2, -3, 4, 5, 0xf4e8c0),
                    (-1, -3, 3, 7, 0x6a4a80),
                    (-4, -2, 2, 2, 0x8a60a0),
                    (3, -2, 2, 2, 0x8a60a0),
                ],
            ),
            "hen" => p(
                self,
                &[
                    (-3, -1, 6, 4, 0xfff8ec),
                    (1, -4, 3, 4, 0xfff8ec),
                    (4, -2, 2, 1, 0xf0a030),
                    (1, -5, 2, 1, 0xe04040),
                    (-5, -3, 3, 3, 0xe8dccc),
                ],
            ),
            "cup" => p(
                self,
                &[
                    (-4, -2, 7, 5, 0xfff8ec),
                    (3, -1, 2, 1, 0xfff8ec),
                    (4, 0, 1, 1, 0xfff8ec),
                    (3, 1, 2, 1, 0xfff8ec),
                    (-3, -2, 5, 1, 0x9a5a34),
                    (-5, 3, 9, 1, 0xd8c8b0),
                    (-2, -5, 1, 2, 0xf4e8d8),
                    (1, -5, 1, 2, 0xf4e8d8),
                ],
            ),
            "book" => p(
                self,
                &[
                    (-5, -3, 5, 7, 0xfff8ec),
                    (1, -3, 5, 7, 0xf0e4cc),
                    (0, -3, 1, 8, 0x7a4a30),
                    (-4, -1, 3, 1, 0x8a7a70),
                    (-4, 1, 3, 1, 0x8a7a70),
                    (2, -1, 3, 1, 0x8a7a70),
                    (2, 1, 3, 1, 0x8a7a70),
                ],
            ),
            "loaf" => p(
                self,
                &[
                    (-5, -1, 11, 4, 0xd89850),
                    (-4, -3, 9, 2, 0xe8b468),
                    (-5, 3, 11, 1, 0x9a6034),
                    (-3, -2, 1, 3, 0xf8dca0),
                    (0, -2, 1, 3, 0xf8dca0),
                    (3, -2, 1, 3, 0xf8dca0),
                ],
            ),
            "wheel" => p(
                self,
                &[
                    (-1, -5, 2, 10, 0xe0b878),
                    (-5, -1, 10, 2, 0xe0b878),
                    (-3, -4, 6, 1, 0xc08848),
                    (-3, 3, 6, 1, 0xc08848),
                    (-4, -3, 1, 6, 0xc08848),
                    (3, -3, 1, 6, 0xc08848),
                    (-1, -1, 2, 2, 0x5a3a28),
                ],
            ),
            "fish" => p(self, &[(-3, -2, 6, 4, 0x70b8e0), (3, -3, 2, 6, 0x4888c0), (-2, -1, 1, 1, 0x101020)]),
            _ => {}
        }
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
    fn finish(mut self) -> (Img, Vec<(i32, i32)>) {
        self.im.outline();
        if self.season == 3 {
            snow(&mut self.im, 5)
        }
        (self.im, self.lights)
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
        "farmhouse" => (127, 10),
        "inn" => (32, 10),
        "smithy" => (124, 6),
        "store" => (32, 14),
        "carpenter" => (128, 14),
        "ranch" => (30, 16),
        "witchhut" => (92, 14),
        "beachhut" => (24, 12),
        "manor" => (34, 8),
        "tearoom" => (108, 14),
        "harbour" => (28, 12),
        "netloft" => (22, 12),
        "gablehouse" => (102, 10),
        "lamphouse" => (24, 12),
        "school" => (132, 14),
        _ => return None,
    })
}

/// Pixel height of building art.
pub fn height(kind: &str) -> Option<i32> {
    Some(match kind {
        "farmhouse" => 126,
        "inn" => 148,
        "store" => 122,
        "museum" => 132,
        "clinic" => 110,
        "smithy" => 118,
        "carpenter" => 122,
        "ranch" => 120,
        "manor" => 144,
        "beachhut" => 110,
        "witchhut" => 126,
        "tearoom" => 124,
        "school" => 130,
        "harbour" => 128,
        "netloft" => 110,
        "gablehouse" => 112,
        "bakery" => 112,
        "lamphouse" => 106,
        "hermitage" => 100,
        "coop" => 106,
        "barn" => 130,
        _ => return None,
    })
}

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
        "lamphouse",
        "hermitage",
        "coop",
        "barn",
    ] {
        assert_eq!(height(k), building(k, 0, 0, false).map(|b| b.0.h), "{k}");
    }
}

/// `var`: house level for the farmhouse, building tier for coop and barn.
pub fn building(kind: &str, var: u32, season: usize, lit: bool) -> Option<(Img, Vec<(i32, i32)>)> {
    Some(build(kind, var, season, lit)?.finish())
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

fn build(kind: &str, var: u32, season: usize, lit: bool) -> Option<B> {
    // (footprint w, h, extra height, door offset)
    let (fw, fh, up, door) = match kind {
        "farmhouse" => (9, 5, 34, 4),
        "inn" => (11, 6, 40, 5),
        "store" => (9, 5, 30, 4),
        "museum" => (10, 5, 40, 4),
        "clinic" => (7, 4, 34, 3),
        "smithy" => (9, 5, 26, 4),
        "carpenter" => (9, 5, 30, 4),
        "ranch" => (9, 5, 28, 4),
        "manor" => (13, 5, 52, 6),
        "beachhut" => (8, 4, 34, 4),
        "tearoom" => (8, 5, 32, 3),
        "school" => (9, 5, 38, 4),
        "harbour" => (9, 5, 36, 4),
        "netloft" => (7, 4, 34, 3),
        "gablehouse" => (7, 4, 36, 3),
        "lamphouse" => (7, 4, 30, 3),
        "bakery" => (8, 4, 36, 3),
        "witchhut" => (7, 4, 50, 3),
        "hermitage" => (6, 4, 24, 3),
        "coop" => (6, 4, 30, 2),
        "barn" => (8, 5, 38, 3),
        _ => return None,
    };
    let (w, h) = (fw * 16 + 16, fh * 16 + up + 12); // the front wall has to be taller than the people
    let mut b = B::new(w, h, lit, season);
    let dx = 8 + door * 16;
    let x0 = 8;
    let iw = fw * 16;
    match kind {
        "farmhouse" => {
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
        "inn" => {
            let wall_h = 74;
            let wy = h - wall_h;
            b.chimney(27, 12, 30);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Timber, 0xf0e0c0);
            b.wall(x0 + 2, h - 44, iw - 4, 44, Wall::Stone, 0xa89c98);
            b.corners(x0 + 2, h - 44, iw - 4, 44, 0xc8bcb8, true);
            b.roof(1, 32, w - 2, wy - 30, 14, 0x3f6a80, 0);
            b.gable(44, 30, 26, 46, Wall::Timber, 0xf0e0c0, 0x3f6a80);
            b.gable(148, 30, 26, 46, Wall::Timber, 0xf0e0c0, 0x3f6a80);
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
            for x in [38, 142] {
                b.window(x, 56, 12, 13, 0x8a5a3c, None)
            }
            for x in [22, 60, 118, 154] {
                b.window(x, wy + 9, 12, 13, 0x8a5a3c, Some(0xb84c3c))
            }
            for x in [18, 52, 122, 156] {
                b.window(x, h - 37, 15, 14, 0x8a5a3c, None);
                b.planter(x - 1, h - 20, 17)
            }
            b.awning(dx - 14, h - 48, 44, 9, 0xb83c44, 0xf4e8d0);
            b.sign(dx - 5, wy + 6, 26, 18, 0x7a4a30, "lantern");
            b.door(dx, h, 0x8a3c34, true);
            for x in [dx - 7, dx + 19] {
                b.im.rect(x, h - 34, 4, 6, rgb(if lit { 0xffe890 } else { 0xd8c080 }));
                b.im.rect(x, h - 35, 4, 1, rgb(0x3a3040));
                b.im.rect(x, h - 28, 4, 1, rgb(0x3a3040));
                b.lights.push((x + 2, h - 31))
            }
            b.ivy(x0 + iw - 26, wy, 24, 60, 9);
            b.seasonal(dx, h);
            for x in [40, 146] {
                b.im.rect(x, h - 11, 9, 11, rgb(0x8a5a3c));
                b.im.rect(x + 1, h - 11, 2, 11, rgb(0xb88054));
                for y in [h - 9, h - 3] {
                    b.im.rect(x, y, 9, 1, rgb(0x5a5868))
                }
                b.im.ell(x as f32 + 4.5, h as f32 - 11.0, 4.5, 1.8, rgb(0xc89868))
            }
        }
        "store" => {
            let wall_h = 62;
            let wy = h - wall_h;
            b.chimney(27, 17, 24);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0xa8c8a0);
            b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf4ecd8, false);
            b.roof(1, 30, w - 2, wy - 28, 10, 0x7c6a50, 0);
            b.gable(dx + 8, 20, 36, 44, Wall::Plank, 0xb8d4ae, 0x7c6a50);
            b.dormer(26, 38, 0xb8d4ae, 0x7c6a50, 0xf4ecd8);
            b.dormer(130, 38, 0xb8d4ae, 0x7c6a50, 0xf4ecd8);
            b.sign(dx - 9, 44, 34, 16, 0xe0b878, "sack");
            for x in [16, 102] {
                b.window(x, h - 44, 34, 18, 0xf4ecd8, None);
                for k in 0..4 {
                    let c = [0xe85848u32, 0xf0a038, 0x68b850, 0xf0e070][(k + x as usize) % 4];
                    b.im.ball(x as f32 + 5.0 + k as f32 * 8.0, h as f32 - 29.0, 3.0, 2.6, c)
                }
                b.awning(x - 3, h - 54, 40, 11, 0x4a9a68, 0xf8f4e4)
            }
            b.door(dx, h, 0x4a7a78, false);
            b.lantern(dx + 19, h - 38);
            b.seasonal(dx + 1, h);
            for (i, c) in [0xc84848u32, 0x4a78b8, 0xf0c048, 0x68a858].into_iter().enumerate() {
                b.im.rect(136, h - 6 - i as i32 * 4, 12 - i as i32, 4, rgb(c));
                b.im.rect(136, h - 6 - i as i32 * 4, 12 - i as i32, 1, tone(rgb(c), 1.3))
            }
            b.roses(&[(11, h - 2), (12, h - 36), (11, h - 56)], 0xf8f0ff);
            for (x, c) in [(56, 0xe89038), (62, 0xd84848)] {
                b.beam(x, h - 9, 7, 9, 0xb8844c);
                b.im.ball(x as f32 + 3.5, h as f32 - 10.0, 3.6, 2.6, c)
            }
        }
        "museum" => {
            let wall_h = 72;
            let wy = h - wall_h;
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0xc4bcc8);
            b.corners(x0 + 2, wy, iw - 4, wall_h, 0xe8e0e4, true);
            b.roof(1, 34, w - 2, wy - 32, 18, 0x4a7a70, 2);
            b.gable(dx + 8, 26, 50, 38, Wall::Plaster, 0xdcd4dc, 0x4a7a70);
            b.vane(dx + 8, 22, "moon");
            b.dormer(22, 44, 0xdcd4dc, 0x4a7a70, 0xf0e8e8);
            b.dormer(150, 44, 0xdcd4dc, 0x4a7a70, 0xf0e8e8);
            b.sign(dx - 5, 45, 26, 15, 0x6a5844, "moth");
            for x in [dx - 34, dx - 14, dx + 25, dx + 45] {
                let c = ramp(0xe8e0e4);
                for i in 0..6 {
                    b.im.rect(x + i, wy + 6, 1, wall_h - 6, c[[3, 4, 3, 2, 2, 1][i as usize]])
                }
                b.im.rect(x - 1, wy + 5, 8, 3, c[3]);
                b.im.rect(x - 1, h - 4, 8, 4, c[2]);
                b.im.rect(x - 1, h - 1, 8, 1, c[0])
            }
            for x in [16, 138] {
                b.window(x, wy + 16, 14, 24, 0xf0e8e8, None)
            }
            b.window(dx - 25, wy + 18, 8, 20, 0xf0e8e8, None);
            b.window(dx + 33, wy + 18, 8, 20, 0xf0e8e8, None);
            b.door(dx, h, 0x6a5844, true);
            for x in [dx - 24, dx + 32] {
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
            for x in [10, 162] {
                b.im.ball(x as f32 + 3.0, h as f32 - 14.0, 5.0, 6.0, [0x5aa84c, 0x43904a, 0x7a9a48, 0x6a8a78][season]);
                b.im.rect(x, h - 8, 7, 8, rgb(0xa8a0b0));
                b.im.rect(x - 1, h - 9, 9, 2, rgb(0xd8d0d8))
            }
            b.lantern(dx - 6, h - 38);
            b.lantern(dx + 18, h - 38);
        }
        "clinic" => {
            let wall_h = 60;
            let wy = h - wall_h;
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plaster, 0xf4f0ec);
            b.corners(x0 + 2, wy, iw - 4, wall_h, 0xb8dce4, true);
            b.roof(1, 24, w - 2, wy - 22, 10, 0x5a98b0, 0);
            b.gable(dx + 8, 16, 28, 38, Wall::Plaster, 0xf4f0ec, 0x5a98b0);
            b.dormer(20, 32, 0xf4f0ec, 0x5a98b0, 0xd8e8f0);
            b.chimney(108, 14, 18);
            b.sign(dx, 35, 16, 15, 0xfff8f4, "cross");
            for x in [16, 90] {
                b.window(x, wy + 13, 18, 15, 0xd8e8f0, Some(0x78b8c8));
                b.planter(x - 1, wy + 32, 20)
            }
            b.beam(x0 + 2, wy + 6, iw - 4, 2, 0x88c0cc);
            b.door(dx, h, 0x4a90a0, false);
            b.lantern(dx + 19, h - 38);
            b.seasonal(dx, h);
            b.roses(&[(dx - 6, h - 2), (dx - 5, h - 36), (dx + 2, h - 45), (dx + 14, h - 45)], 0xf8b0d0);
            b.ivy(100, wy, 18, 34, 3);
        }
        "smithy" => {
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
        "carpenter" => {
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
                    b.im.ell(
                        44.0 + i as f32 * 6.0 + k as f32 * 3.0 + 4.0,
                        h as f32 - 3.5 - k as f32 * 5.0,
                        1.4,
                        1.2,
                        rgb(0xa87848),
                    )
                }
            }
        }
        "ranch" => {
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
        "manor" => {
            let wall_h = 78;
            let wy = h - wall_h;
            b.chimney(29, 11, 34);
            b.chimney(184, 11, 34);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Brick, 0xa86058);
            b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf4ecdc, true);
            b.roof(1, 32, w - 2, wy - 30, 20, 0x4c585c, 0);
            b.gable(dx + 8, 20, 40, 48, Wall::Brick, 0xb06a60, 0x4c585c);
            b.im.ell(dx as f32 + 8.0, 52.0, 9.0, 9.0, rgb(0xf4ecdc));
            b.im.ell(dx as f32 + 8.0, 52.0, 7.0, 7.0, rgb(if lit { 0xffe08a } else { 0xfffcf0 }));
            b.im.line(dx + 8, 52, dx + 8, 47, rgb(0x302838));
            b.im.line(dx + 8, 52, dx + 11, 54, rgb(0x302838));
            b.lights.push((dx + 8, 52));
            for x in [52, 164] {
                b.gable(x, 40, 15, 24, Wall::Plaster, 0xf4ecdc, 0x4c585c);
                b.window(x - 4, 54, 8, 8, 0xf4ecdc, None)
            }
            for x in [20, 46, 72, 134, 160, 186] {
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
            b.window(dx + 1, wy + 9, 14, 13, 0xf8f4ec, None);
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
            for x in [18, 44, 70, 132, 158, 184] {
                b.im.ball(x as f32 + 8.0, h as f32 - 5.0, 9.0, 6.0, [0x5aa84c, 0x43904a, 0x7a9a48, 0x6a8a78][season])
            }
        }
        "beachhut" => {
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
        "tearoom" => {
            let wall_h = 60;
            let wy = h - wall_h;
            b.chimney(103, 16, 28);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plaster, 0xf0dcc0);
            b.beam(x0 + 2, h - 18, iw - 4, 18, 0x5a7a6a);
            for x in (x0 + 8..x0 + iw - 6).step_by(10) {
                b.im.rect(x, h - 16, 1, 14, rgb(0x44604f))
            }
            b.corners(x0 + 2, wy, iw - 4, wall_h, 0x5a7a6a, false);
            b.roof(1, 30, w - 2, wy - 28, 10, 0xa8584a, 0);
            b.gable(100, 24, 30, 42, Wall::Plaster, 0xf0dcc0, 0xa8584a);
            b.window(94, 44, 13, 12, 0x5a7a6a, None);
            b.dormer(34, 38, 0xf0dcc0, 0xa8584a, 0xf4ecd8);
            b.vane(62, 27, "moon");
            // a bow window full of books and cakes
            b.im.rect(82, h - 46, 42, 24, rgb(0x44604f));
            b.window(84, h - 45, 38, 19, 0xf4ecd8, None);
            for (k, c) in [0xb84c44u32, 0x4a7a8a, 0xd8a848, 0x6a8a4a, 0x8a5a78, 0xc87848].into_iter().enumerate() {
                b.im.rect(87 + k as i32 * 3, h - 33 - (k as i32 % 3), 2, 6 + (k as i32 % 3), rgb(c))
            }
            for (x, c) in [(109, 0xf8e8d0u32), (116, 0xe88a98)] {
                b.im.rect(x - 2, h - 30, 6, 3, rgb(c));
                b.im.rect(x - 2, h - 31, 6, 1, rgb(0xfff4ec));
                b.im.set(x, h - 32, rgb(0xd84848))
            }
            b.awning(79, h - 56, 48, 10, 0x5a7a6a, 0xf4ecd8);
            b.window(17, wy + 12, 18, 15, 0xf4ecd8, Some(0x5a7a6a));
            b.planter(16, wy + 30, 20);
            b.sign(dx - 3, wy + 1, 22, 14, 0x6a4a34, "cup");
            b.door(dx, h, 0xa8584a, true);
            b.lantern(dx - 7, h - 38);
            b.seasonal(dx, h);
            b.roses(&[(12, h - 2), (12, h - 18), (13, h - 46)], 0xf0a0a8);
        }
        "school" => {
            let wall_h = 60;
            let wy = h - wall_h;
            b.chimney(127, 17, 26);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Brick, 0xb87058);
            b.corners(x0 + 2, wy, iw - 4, wall_h, 0xf0e4cc, true);
            b.roof(1, 34, w - 2, wy - 32, 10, 0x5a6a78, 0);
            // the bell cote
            b.beam(dx - 1, 14, 18, 20, 0xf0e4cc);
            b.im.rect(dx + 3, 17, 10, 13, rgb(0x3a3038));
            b.im.ball(dx as f32 + 8.0, 23.0, 3.6, 4.0, 0xe0b040);
            b.im.rect(dx + 4, 26, 8, 1, rgb(0xb88830));
            b.im.poly(&[(dx as f32 - 5.0, 15.0), (dx as f32 + 8.0, 3.0), (dx as f32 + 21.0, 15.0)], rgb(0x5a6a78));
            b.im.poly(&[(dx as f32 - 3.0, 14.0), (dx as f32 + 8.0, 4.0), (dx as f32 + 8.0, 14.0)], rgb(0x7a8a98));
            b.gable(dx + 8, 38, 30, 30, Wall::Brick, 0xc07a60, 0x5a6a78);
            for x in [18, 38, 102, 122] {
                b.window(x, wy + 11, 14, 22, 0xf0e4cc, None)
            }
            b.sign(dx - 4, wy + 1, 24, 13, 0x4a5a4a, "book");
            b.door(dx, h, 0x4a7a5a, true);
            b.lantern(dx - 7, h - 38);
            b.lantern(dx + 20, h - 38);
            b.seasonal(dx, h);
            for (x, t) in [(20, 0u32), (28, 1), (126, 2)] {
                b.im.rect(x, h - 8, 6, 8, rgb([0x4a7a9a, 0xc85848, 0xd8a840][t as usize]));
                b.im.rect(x + 1, h - 9, 4, 1, rgb(0x5a3a28))
            }
        }
        "harbour" => {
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
        "netloft" => {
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
        "gablehouse" => {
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
        "bakery" => {
            let wall_h = 58;
            let wy = h - wall_h;
            b.chimney(104, 14, 32);
            b.chimney(118, 20, 26);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plaster, 0xf4e2c0);
            b.wall(x0 + 2, h - 13, iw - 4, 13, Wall::Brick, 0xb06a50);
            b.corners(x0 + 2, wy, iw - 4, wall_h, 0xb06a50, true);
            b.roof(1, 30, w - 2, wy - 28, 10, 0xc08a48, 0);
            b.gable(dx + 8, 20, 30, 46, Wall::Plaster, 0xf4e2c0, 0xc08a48);
            b.window(dx + 2, 42, 12, 11, 0x7a5238, None);
            b.dormer(112, 36, 0xf4e2c0, 0xc08a48, 0xf8f0dc);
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
            b.window(17, wy + 12, 17, 14, 0xf8f0dc, Some(0x6a8a74));
            b.planter(16, wy + 29, 19);
            b.sign(dx - 3, wy + 1, 22, 14, 0x6a4a34, "loaf");
            b.door(dx, h, 0x6a8a74, true);
            b.lantern(dx - 7, h - 38);
            b.seasonal(dx, h);
            // flour sacks by the wall
            for (x, y) in [(128, 0), (124, 0), (126, 6)] {
                b.im.ball(x as f32, h as f32 - 5.0 - y as f32, 4.4, 4.6, 0xe8dcc0);
                b.im.rect(x - 1, h - 11 - y, 3, 2, rgb(0xb8a888))
            }
        }
        "lamphouse" => {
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
        "witchhut" => {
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
                    b.im.set(x, j + 1, tone(c[2], l))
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
                b.im.poly(
                    &[(x as f32, wy as f32 + 12.0), (x as f32 + 3.0, wy as f32 + 20.0), (x as f32 - 2.0, wy as f32 + 20.0)],
                    rgb(c),
                )
            }
            b.im.ell(46.0, h as f32 - 5.0, 7.0, 5.0, rgb(0x3a3448));
            b.im.ell(46.0, h as f32 - 9.0, 6.0, 2.0, rgb(0x90f0a0));
            b.im.ell(45.0, h as f32 - 9.5, 2.0, 0.8, rgb(0xe0ffe0));
        }
        "hermitage" => {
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
        "coop" => {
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
        _ => {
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
    }
    Some(b)
}
