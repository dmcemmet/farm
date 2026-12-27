//! Exterior buildings. Each is composed from walls, roofs, gables, windows and trimmings.
//! Images are anchored bottom-centre on their map footprint.
use crate::canvas::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Wall { Plank, Plaster, Timber, Stone, Brick, Log }

pub struct B { pub im: Img, pub lit: bool, pub season: usize, pub lights: Vec<(i32, i32)> }

impl B {
    fn new(w: i32, h: i32, lit: bool, season: usize) -> B { B { im: Img::new(w, h), lit, season, lights: vec![] } }

    pub fn wall(&mut self, x: i32, y: i32, w: i32, h: i32, m: Wall, col: u32) {
        let r = ramp(col);
        for j in 0..h { for i in 0..w {
            let edge = if i < 2 { 0.7 } else if i > w - 4 { -0.9 } else { 0.0 };
            let l = 0.35 - j as f32 / h as f32 * 0.7 + edge + (bayer(x + i, y + j) - 0.5) * 0.5;
            let mut l = if j < 5 { l - 1.5 + j as f32 * 0.22 } else { l };
            let c = match m {
                Wall::Plank => { let k = j % 5; if k == 4 { l -= 1.5 } else if k == 0 { l += 0.5 } if (i + (j / 5) * 23) % 37 == 0 { l -= 1.0 } if hash(i / 5, j / 5, 3) % 9 == 0 { l -= 0.35 } r[2] }
                Wall::Plaster | Wall::Timber => { if noise(i as f32 / 5.0, j as f32 / 4.0, 3) > 0.72 { l -= 0.45 } r[2] }
                Wall::Stone => {
                    let row = j / 7; let off = (hash(row, 1, 5) % 9) as i32; let cw = 11;
                    let (cx, cy) = ((i + off) % cw, j % 7);
                    let v = hf((i + off) / cw, row, 9) - 0.5;
                    if cx == 0 || cy == 6 { l -= 1.9 } else if cy == 0 || cx == 1 { l += 0.8 } else if cy == 5 { l -= 0.5 }
                    l += v * 1.4; r[2]
                }
                Wall::Brick => { let row = j / 4; let (cx, cy) = ((i + row % 2 * 4) % 8, j % 4); if cx == 7 || cy == 3 { l += 1.3 } else { l += (hf((i + row % 2 * 4) / 8, row, 2) - 0.5) * 1.6 } r[2] }
                Wall::Log => { let k = (j % 7) as f32; l += 0.9 - (k - 1.5).abs() * 0.42; if k == 6.0 { l = -2.6 } if hash(i / 7, j / 7, 8) % 6 == 0 && j % 7 == 3 { l -= 0.8 } r[2] }
            };
            self.im.set(x + i, y + j, tone(c, l));
        } }
        if m == Wall::Timber {
            let t = 0x6a4430;
            for bx in [0, w / 4, w / 2, w * 3 / 4, w - 4] { self.beam(x + bx, y + 2, 4, h - 2, t) }
            self.beam(x, y + 2, w, 3, t); self.beam(x, y + h / 2 + 2, w, 3, t);
            for (a, b) in [(4, w / 4), (w * 3 / 4 + 4, w - 4)] { let (x0, x1, y0, y1) = (x + a, x + b, y + h / 2 + 5, y + h); for k in 0..3 { self.im.line(x0 + k, y1, x1 - 3 + k, y0, ramp(t)[2 - (k == 2) as usize]) } }
        }
        if m == Wall::Log { for bx in [x - 2, x + w - 3] { let mut j = 0; while j < h { self.im.ball(bx as f32 + 2.5, y as f32 + j as f32 + 3.0, 3.2, 3.2, col); self.im.set(bx + 2, y + j + 2, r[4]); j += 7 } } }
        // foundation stones
        if m != Wall::Stone { for i in 0..w { for j in 0..4 { let c = ramp(0x8a8698); let k = (i + j / 4) % 9; self.im.set(x + i, y + h - 4 + j, if j == 0 { c[3] } else if k == 0 || j == 3 { c[0] } else { c[1 + (hash(i / 9, 0, 3) % 2) as usize] }) } } }
    }
    pub fn beam(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let r = ramp(c);
        self.im.rect(x, y, w, h, r[2]);
        self.im.rect(x, y, w, 1, r[3]); self.im.rect(x, y, 1, h, r[3]);
        self.im.rect(x, y + h - 1, w, 1, r[0]); self.im.rect(x + w - 1, y, 1, h, r[1]);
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
                    1 => { l = 0.8 - t * 1.4 + (noise(i as f32 / 2.0, j as f32 / 7.0, 4) - 0.5) * 3.0; if k == 5 { l -= 1.0 } }
                    2 => { if i % 9 == 0 { l += 1.2 } else if i % 9 == 1 { l -= 1.2 } l -= v * 0.8 }
                    _ => { let round = if k == 5 { true } else if k == 4 { sx == 0 || sx == 7 } else { false }; if round { l -= 1.7 } else if k == 0 { l -= 0.9 } else if k == 3 { l += 0.5 } if sx == 0 { l -= 0.6 } }
                }
                if i - ins < 3 { l += 0.7 } if w - ins - i < 5 { l -= 0.9 }
                self.im.set(x + i, y + j, tone(rgb(col), l));
            }
        }
        // ridge and eaves
        let r = ramp(col);
        for i in inset - 1..w - inset + 1 { self.im.set(x + i, y - 1, r[4]); self.im.set(x + i, y, r[3]); self.im.set(x + i, y + 1, if i % 6 == 0 { r[1] } else { r[2] }); self.im.set(x + i, y + 2, r[0]) }
        for i in 0..w { self.im.set(x + i, y + h, r[0]); self.im.set(x + i, y + h + 1, tone(rgb(0x7a5238), 0.6)); self.im.set(x + i, y + h + 2, tone(rgb(0x7a5238), -1.6)) }
    }
    /// Front-facing gable: triangular wall under two roof edges.
    pub fn gable(&mut self, cx: i32, y: i32, half: i32, h: i32, m: Wall, wall: u32, roof: u32) {
        let mut t = B::new(self.im.w, self.im.h, false, 0);
        t.wall(cx - half, y, half * 2, h + 6, m, wall);
        for j in 0..h { let e = half * j / h; for i in -e..e { let c = t.im.get(cx + i, y + j); self.im.set(cx + i, y + j, c) } }
        let r = ramp(roof);
        for k in 0..=half + 3 {
            let yy = y + h * k / half;
            for s in [-1, 1] { let xx = cx + s * k - (s < 0) as i32; for d in -5..2 { let c = if d == -5 { r[4] } else if d < -2 { if s < 0 { r[3] } else { r[2] } } else if d < 0 { r[if s < 0 { 2 } else { 1 }] } else if d == 0 { r[0] } else { tone(rgb(0x7a5238), 0.4) }; self.im.set(xx, yy + d, c) } if k % 5 == 4 { for d in -4..0 { self.im.set(xx, yy + d, r[1]) } } }
        }
    }
    pub fn window(&mut self, x: i32, y: i32, w: i32, h: i32, frame: u32, shutters: Option<u32>) {
        if let Some(s) = shutters { let r = ramp(s); for sx in [x - 5, x + w + 1] { self.im.rect(sx, y, 4, h, r[2]); let mut j = 1; while j < h - 1 { self.im.rect(sx + 1, y + j, 2, 1, r[1]); j += 2 } self.im.rect(sx, y, 4, 1, r[3]); self.im.rect(sx + 3, y, 1, h, r[1]) } }
        let r = ramp(frame);
        self.im.rect(x - 1, y - 1, w + 2, h + 2, r[1]);
        self.im.rect(x - 1, y - 1, w + 2, 1, r[4]);
        for j in 0..h { for i in 0..w {
            let c = if self.lit { tone(rgb(0xffd070), 1.6 - (j as f32 / h as f32) * 2.4) } else { let g = (i + j) as f32 / (w + h) as f32; let c = mix(rgb(0x5a88b8), rgb(0xa8dcf0), 1.0 - g); if (i + j) % 9 < 2 { rgb(0xd8f4ff) } else { c } };
            self.im.set(x + i, y + j, c);
        } }
        self.im.rect(x + w / 2, y, 1, h, r[2]); self.im.rect(x, y + h / 2, w, 1, r[2]);
        self.im.rect(x, y, w, 1, tone(rgb(0x203050), if self.lit { 1.5 } else { 0.0 }));
        self.im.rect(x - 2, y + h, w + 4, 2, r[3]); self.im.rect(x - 2, y + h + 1, w + 4, 1, r[1]);
        self.lights.push((x + w / 2, y + h / 2));
    }
    pub fn planter(&mut self, x: i32, y: i32, w: i32) {
        let c = [[0xf07898u32, 0xffe070], [0xf05048, 0xffffff], [0xf09030, 0xc84878], [0xd83848, 0xf4f8ff]][self.season];
        self.im.rect(x, y, w, 4, rgb(0x8a5a3c)); self.im.rect(x, y, w, 1, rgb(0xb8804c)); self.im.rect(x, y + 3, w, 1, rgb(0x5a3a2c));
        for i in 0..w { let h = (hash(i, x, 4) % 3) as i32; self.im.rect(x + i, y - h, 1, h + 1, ramp(0x4f9a48)[1 + (i % 3) as usize]); }
        for i in 0..w / 2 { let k = hash(i, x, 8); self.im.rect(x + i * 2, y - 1 - (k % 3) as i32, 2, 1, rgb(c[(k / 7 % 2) as usize])) }
    }
    pub fn door(&mut self, x: i32, y1: i32, col: u32, round: bool) {
        let r = ramp(col); let (w, h) = (14, 24); let y = y1 - h; let x = x + 1;
        self.im.rect(x - 2, y - 2, w + 4, h + 2, rgb(0x5a3c30)); self.im.rect(x - 2, y - 2, w + 4, 1, rgb(0xb08058)); self.im.rect(x - 2, y - 2, 1, h + 2, rgb(0x96684a));
        for j in 0..h { for i in 0..w { let k = i % 5; self.im.set(x + i, y + j, if k == 4 { r[0] } else if k == 0 { r[3] } else if j < 3 { r[1] } else { r[2] }) } }
        self.im.rect(x, y + 6, w, 1, r[0]); self.im.rect(x, y + 18, w, 1, r[0]);
        if round { for (i, j) in [(0, 0), (1, 0), (2, 0), (0, 1), (0, 2), (w - 1, 0), (w - 2, 0), (w - 3, 0), (w - 1, 1), (w - 1, 2)] { self.im.set(x + i, y + j, rgb(0x5a3c30)) } }
        let g = if self.lit { rgb(0xffd878) } else { rgb(0x88b8d8) };
        self.im.rect(x + 4, y + 4, 6, 6, r[0]); self.im.rect(x + 5, y + 5, 4, 4, g); self.im.set(x + 5, y + 5, rgb(0xf0fcff));
        self.im.rect(x + 11, y + 13, 2, 2, rgb(0xf0c040)); self.im.set(x + 12, y + 14, rgb(0xa87820));
        // step
        self.im.rect(x - 3, y1 - 2, w + 6, 2, rgb(0xb0acb8)); self.im.rect(x - 3, y1 - 1, w + 6, 1, rgb(0x7a7688));
    }
    pub fn chimney(&mut self, x: i32, y: i32, h: i32) {
        self.wall(x, y, 10, h, Wall::Brick, 0x9a5a50);
        self.im.rect(x - 1, y - 3, 12, 4, rgb(0xb0a8b0)); self.im.rect(x - 1, y - 3, 12, 1, rgb(0xd8d4d8)); self.im.rect(x - 1, y, 12, 1, rgb(0x6a6070)); self.im.rect(x + 2, y - 3, 6, 1, rgb(0x2a2030));
    }
    pub fn awning(&mut self, x: i32, y: i32, w: i32, h: i32, a: u32, b: u32) {
        for j in 0..h { for i in 0..w { let s = (i / 6) % 2 == 0; let l = 0.8 - j as f32 / h as f32 * 1.6; if j == h - 1 && (i % 6 == 0 || i % 6 == 5) { continue } self.im.set(x + i, y + j, tone(rgb(if s { a } else { b }), l)) } }
        self.im.rect(x, y, w, 1, tone(rgb(a), 2.0));
        for i in 0..w { for d in 0..3 { let c = self.im.get(x + i, y + h + d); if c != 0 { self.im.set(x + i, y + h + d, tone(c, -1.3)) } } }
    }
    /// Hanging sign with a little emblem.
    pub fn sign(&mut self, x: i32, y: i32, w: i32, h: i32, board: u32, emblem: &str) {
        self.beam(x, y, w, h, board);
        let (cx, cy) = (x + w / 2, y + h / 2);
        let p = |b: &mut B, v: &[(i32, i32, i32, i32, u32)]| for (dx, dy, w, h, c) in v { b.im.rect(cx + dx, cy + dy, *w, *h, rgb(*c)) };
        match emblem {
            "lantern" => p(self, &[(-1, -5, 3, 1, 0x4a3828), (-3, -4, 7, 1, 0xf4d070), (-3, -3, 7, 6, 0xffe890), (-1, -2, 3, 4, 0xffffff), (-3, 3, 7, 1, 0xf4d070), (-3, -3, 1, 6, 0x4a3828), (3, -3, 1, 6, 0x4a3828)]),
            "sack" => p(self, &[(-3, -2, 6, 6, 0xf4e4c0), (-2, -4, 4, 2, 0xd8b888), (-1, 0, 2, 2, 0x60a840)]),
            "anvil" => p(self, &[(-5, -2, 10, 3, 0x3a3848), (-2, 1, 4, 2, 0x3a3848), (-3, 3, 7, 1, 0x3a3848), (-5, -2, 10, 1, 0x8a88a0)]),
            "saw" => p(self, &[(-5, -1, 8, 3, 0xd8dce8), (-5, 2, 1, 1, 0xd8dce8), (-3, 2, 1, 1, 0xd8dce8), (-1, 2, 1, 1, 0xd8dce8), (1, 2, 1, 1, 0xd8dce8), (3, -2, 3, 4, 0x7a4a30)]),
            "cross" => p(self, &[(-1, -4, 3, 9, 0xe85868), (-4, -1, 9, 3, 0xe85868)]),
            "moth" => p(self, &[(-5, -3, 4, 5, 0xf4e8c0), (2, -3, 4, 5, 0xf4e8c0), (-1, -3, 3, 7, 0x6a4a80), (-4, -2, 2, 2, 0x8a60a0), (3, -2, 2, 2, 0x8a60a0)]),
            "hen" => p(self, &[(-3, -1, 6, 4, 0xfff8ec), (1, -4, 3, 4, 0xfff8ec), (4, -2, 2, 1, 0xf0a030), (1, -5, 2, 1, 0xe04040), (-5, -3, 3, 3, 0xe8dccc)]),
            "fish" => p(self, &[(-3, -2, 6, 4, 0x70b8e0), (3, -3, 2, 6, 0x4888c0), (-2, -1, 1, 1, 0x101020)]),
            _ => {}
        }
    }
    pub fn ivy(&mut self, x: i32, y: i32, w: i32, h: i32, seed: u32) {
        let col = [0x5aa848u32, 0x3f8f44, 0xc86830, 0x7a8a78][self.season];
        for i in 0..w * h / 9 {
            let (dx, dy) = (hf(i, 1, seed), hf(i, 2, seed));
            if dx > 1.0 - dy * 0.75 { continue }
            let (px, py) = (x + (dx * w as f32) as i32, y + (dy * h as f32) as i32);
            let r = ramp(col);
            self.im.over(px, py, r[2]); self.im.over(px + 1, py, r[3]); self.im.over(px, py + 1, r[1]); self.im.over(px + 1, py + 1, r[1]);
        }
    }
    fn finish(mut self) -> (Img, Vec<(i32, i32)>) {
        self.im.outline();
        if self.season == 3 { snow(&mut self.im, 5) }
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
                    let mut n = 0; while n < 14 && s.on(x, y + n) { n += 1 }
                    if n > 4 { for k in 0..d.min(n - 2) { im.set(x, y + k, if k == d - 1 { rgb(0xa8bce0) } else if k == 0 { rgb(0xffffff) } else { rgb(0xe8f0fc) }) } }
                }
                run = 1;
            } else { run = -1 }
        }
    }
}

/// Smoke rises from here (relative to the image), if the building has a chimney.
pub fn chimney_at(kind: &str) -> Option<(i32, i32)> {
    Some(match kind { "farmhouse" => (127, 10), "inn" => (32, 10), "smithy" => (124, 6), "store" => (32, 14), "carpenter" => (128, 14), "ranch" => (30, 16), "witchhut" => (92, 14), "beachhut" => (24, 12), "manor" => (34, 8), _ => return None })
}

/// `var`: house level for the farmhouse, building tier for coop and barn.
pub fn building(kind: &str, var: u32, season: usize, lit: bool) -> Option<(Img, Vec<(i32, i32)>)> {
    // (footprint w, h, extra height, door offset)
    let (fw, fh, up, door) = match kind {
        "farmhouse" => (9, 5, 34, 4), "inn" => (11, 6, 40, 5), "store" => (9, 5, 30, 4), "museum" => (10, 5, 40, 4), "clinic" => (7, 4, 34, 3),
        "smithy" => (9, 5, 26, 4), "carpenter" => (9, 5, 30, 4), "ranch" => (9, 5, 28, 4), "manor" => (13, 5, 52, 6), "beachhut" => (8, 4, 34, 4),
        "witchhut" => (7, 4, 50, 3), "hermitage" => (6, 4, 24, 3), "coop" => (6, 4, 30, 2), "barn" => (8, 5, 38, 3), _ => return None,
    };
    let (w, h) = (fw * 16 + 16, fh * 16 + up);
    let mut b = B::new(w, h, lit, season);
    let dx = 8 + door * 16;
    let x0 = 8;
    let iw = fw * 16;
    match kind {
        "farmhouse" => {
            let wall_h = 46; let wy = h - wall_h;
            b.chimney(122, 13, 30);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0xecd8b4);
            b.roof(1, 28, w - 2, wy - 26, 12, 0xb84c44, 0);
            b.gable(dx + 8, 22, 32, 50, Wall::Plank, 0xecd8b4, 0xb84c44);
            b.window(dx + 2, 44, 12, 12, 0xf8f0e0, None);
            for x in [18, 108] { b.window(x, wy + 13, 16, 14, 0xf8f0e0, Some(0x4a7a8a)); b.planter(x - 2, wy + 31, 20) }
            // porch
            let py = h - 34;
            b.beam(dx - 22, py, 60, 4, 0x9a6a44); for x in [dx - 21, dx - 5 - 2, dx + 19, dx + 34] { b.beam(x, py + 3, 3, 31, 0xc8986a) }
            b.awning(dx - 24, py - 8, 64, 9, 0xb84c44, 0xa84038);
            b.door(dx, h, 0x4a7a5a, false);
            for x in [dx - 19, dx + 22] { for k in 0..4 { b.im.rect(x + k * 4 - 1, h - 12, 1, 11, rgb(0xe8c898)) } b.im.rect(x - 2, h - 13, 15, 2, rgb(0xf0d8b0)) }
            if var >= 1 { b.window(x0 + 8, 40, 10, 8, 0xf8f0e0, None); b.window(130, 48, 8, 8, 0xf8f0e0, None) }
            b.ivy(x0 + 2, wy, 12, 42, 5);
        }
        "inn" => {
            let wall_h = 62; let wy = h - wall_h;
            b.chimney(27, 12, 30);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Timber, 0xf0e0c0);
            b.wall(x0 + 2, h - 32, iw - 4, 32, Wall::Stone, 0xa89c98);
            b.roof(1, 32, w - 2, wy - 30, 14, 0x3f6a80, 0);
            b.gable(44, 30, 26, 46, Wall::Timber, 0xf0e0c0, 0x3f6a80); b.gable(148, 30, 26, 46, Wall::Timber, 0xf0e0c0, 0x3f6a80);
            for x in [38, 142] { b.window(x, 56, 12, 13, 0x8a5a3c, None) }
            for x in [22, 60, 118, 154] { b.window(x, wy + 9, 12, 13, 0x8a5a3c, Some(0xb84c3c)) }
            for x in [18, 52, 122, 156] { b.window(x, h - 25, 15, 14, 0x8a5a3c, None); b.planter(x - 1, h - 8, 17) }
            b.awning(dx - 14, h - 36, 44, 9, 0xb83c44, 0xf4e8d0);
            b.sign(dx - 5, wy + 6, 26, 18, 0x7a4a30, "lantern");
            b.door(dx, h, 0x8a3c34, true);
            for x in [dx - 7, dx + 19] { b.im.rect(x, h - 22, 4, 6, rgb(if lit { 0xffe890 } else { 0xd8c080 })); b.im.rect(x, h - 23, 4, 1, rgb(0x3a3040)); b.im.rect(x, h - 16, 4, 1, rgb(0x3a3040)); b.lights.push((x + 2, h - 19)) }
            b.ivy(x0 + iw - 26, wy, 24, 60, 9);
        }
        "store" => {
            let wall_h = 50; let wy = h - wall_h;
            b.chimney(27, 17, 24);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0xa8c8a0);
            b.roof(1, 30, w - 2, wy - 28, 10, 0x6a5a88, 0);
            b.gable(dx + 8, 20, 36, 44, Wall::Plank, 0xb8d4ae, 0x6a5a88);
            b.sign(dx - 9, 44, 34, 16, 0xe0b878, "sack");
            for x in [16, 102] { b.window(x, h - 32, 34, 18, 0xf4ecd8, None); for k in 0..4 { let c = [0xe85848u32, 0xf0a038, 0x68b850, 0xf0e070][(k + x as usize) % 4]; b.im.ball(x as f32 + 5.0 + k as f32 * 8.0, h as f32 - 17.0, 3.0, 2.6, c) } b.awning(x - 3, h - 42, 40, 11, 0x4a9a68, 0xf8f4e4) }
            b.door(dx, h, 0x5a6aa8, false);
            for (x, c) in [(56, 0xe89038), (62, 0xd84848)] { b.beam(x, h - 9, 7, 9, 0xb8844c); b.im.ball(x as f32 + 3.5, h as f32 - 10.0, 3.6, 2.6, c) }
        }
        "museum" => {
            let wall_h = 60; let wy = h - wall_h;
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0xc4bcc8);
            b.roof(1, 34, w - 2, wy - 32, 18, 0x4a7a70, 2);
            b.gable(dx + 8, 26, 50, 38, Wall::Plaster, 0xdcd4dc, 0x4a7a70);
            b.sign(dx - 5, 45, 26, 15, 0x5a4a78, "moth");
            for x in [dx - 34, dx - 14, dx + 25, dx + 45] { let c = ramp(0xe8e0e4); for i in 0..6 { b.im.rect(x + i, wy + 6, 1, wall_h - 6, c[[3, 4, 3, 2, 2, 1][i as usize]]) } b.im.rect(x - 1, wy + 5, 8, 3, c[3]); b.im.rect(x - 1, h - 4, 8, 4, c[2]); b.im.rect(x - 1, h - 1, 8, 1, c[0]) }
            for x in [16, 138] { b.window(x, wy + 16, 14, 24, 0xf0e8e8, None) }
            b.window(dx - 25, wy + 18, 8, 20, 0xf0e8e8, None); b.window(dx + 33, wy + 18, 8, 20, 0xf0e8e8, None);
            b.door(dx, h, 0x5a4a78, true);
        }
        "clinic" => {
            let wall_h = 48; let wy = h - wall_h;
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plaster, 0xf4f0ec);
            b.roof(1, 24, w - 2, wy - 22, 10, 0x5a98b0, 0);
            b.gable(dx + 8, 16, 28, 38, Wall::Plaster, 0xf4f0ec, 0x5a98b0);
            b.sign(dx, 35, 16, 15, 0xfff8f4, "cross");
            for x in [16, 90] { b.window(x, wy + 13, 18, 15, 0xd8e8f0, Some(0x78b8c8)); b.planter(x - 1, wy + 32, 20) }
            b.beam(x0 + 2, wy + 6, iw - 4, 2, 0x88c0cc);
            b.door(dx, h, 0x4a90a0, false);
            b.ivy(100, wy, 18, 34, 3);
        }
        "smithy" => {
            let wall_h = 48; let wy = h - wall_h;
            b.chimney(118, 9, 40); b.chimney(120, 9, 40);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0x8a8490);
            b.roof(1, 28, w - 2, wy - 26, 8, 0x5a4a54, 0);
            // open forge bay
            b.im.rect(98, h - 34, 44, 34, rgb(0x2a1c28)); b.beam(96, h - 36, 48, 4, 0x6a4a38); b.beam(96, h - 34, 3, 34, 0x6a4a38); b.beam(141, h - 34, 3, 34, 0x6a4a38);
            for j in 0..12 { for i in 0..20 { let d = ((i as f32 - 10.0) / 10.0).powi(2) + ((j as f32 - 10.0) / 10.0).powi(2); if d < 1.0 { b.im.set(108 + i, h - 22 + j, if d < 0.2 { rgb(0xfff0a0) } else if d < 0.5 { rgb(0xffb040) } else { rgb(0xd85028) }) } } }
            b.lights.push((118, h - 14)); b.im.rect(104, h - 11, 28, 11, rgb(0x5a5464)); b.im.rect(104, h - 11, 28, 2, rgb(0x8a8494));
            for i in 0..4 { b.im.rect(136 - i, h - 30 + i * 3, 1, 8, rgb(0xa8a8b8)) }
            b.sign(dx - 30, wy + 8, 22, 15, 0xb8885c, "anvil");
            b.window(18, wy + 14, 16, 14, 0x8a6a50, None);
            b.door(dx, h, 0x7a4a38, false);
        }
        "carpenter" => {
            let wall_h = 48; let wy = h - wall_h;
            b.chimney(123, 17, 28);
            b.wall(x0 + 3, wy, iw - 6, wall_h, Wall::Log, 0xb07848);
            b.roof(1, 28, w - 2, wy - 26, 10, 0x5a7a4a, 0);
            b.gable(40, 24, 28, 42, Wall::Log, 0xb07848, 0x5a7a4a);
            b.window(34, 46, 12, 12, 0xe8d0a0, None);
            for x in [20, 108] { b.window(x, wy + 13, 18, 15, 0xe8d0a0, None); b.planter(x - 1, wy + 31, 20) }
            b.sign(dx - 3, wy + 1, 22, 13, 0xe0b878, "saw");
            b.door(dx, h, 0xa86038, false);
            for k in 0..3 { for i in 0..4 - k { b.im.ball(44.0 + i as f32 * 6.0 + k as f32 * 3.0 + 4.0, h as f32 - 3.5 - k as f32 * 5.0, 3.4, 3.2, 0xd8a868); b.im.ell(44.0 + i as f32 * 6.0 + k as f32 * 3.0 + 4.0, h as f32 - 3.5 - k as f32 * 5.0, 1.4, 1.2, rgb(0xa87848)) } }
        }
        "ranch" => {
            let wall_h = 46; let wy = h - wall_h;
            b.chimney(25, 19, 24);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, 0xe8c078);
            b.roof(1, 28, w - 2, wy - 26, 10, 0x8a5a3c, 1);
            b.gable(118, 22, 28, 42, Wall::Plank, 0xe8c078, 0x8a5a3c);
            b.im.rect(110, 44, 16, 14, rgb(0x5a3828)); b.im.ell(118.0, 54.0, 7.0, 5.0, rgb(0xe8c858)); b.beam(108, 43, 20, 2, 0xf8f0e0);
            for x in [18, 110] { b.window(x, wy + 13, 16, 14, 0xf8f0e0, Some(0xb85040)); b.planter(x - 2, wy + 30, 20) }
            b.sign(dx - 28, wy + 7, 20, 14, 0x6a4a34, "hen");
            b.awning(dx - 7, h - 34, 30, 8, 0x8a5a3c, 0x9a6a48);
            b.door(dx, h, 0xb85040, false);
        }
        "manor" => {
            let wall_h = 66; let wy = h - wall_h;
            b.chimney(29, 11, 34); b.chimney(184, 11, 34);
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Brick, 0xa86058);
            b.roof(1, 32, w - 2, wy - 30, 20, 0x4a4a6a, 0);
            b.gable(dx + 8, 20, 40, 48, Wall::Brick, 0xb06a60, 0x4a4a6a);
            b.im.ell(dx as f32 + 8.0, 52.0, 9.0, 9.0, rgb(0xf4ecdc)); b.im.ell(dx as f32 + 8.0, 52.0, 7.0, 7.0, rgb(if lit { 0xffe08a } else { 0xfffcf0 })); b.im.line(dx + 8, 52, dx + 8, 47, rgb(0x302838)); b.im.line(dx + 8, 52, dx + 11, 54, rgb(0x302838)); b.lights.push((dx + 8, 52));
            for x in [52, 164] { b.gable(x, 40, 15, 24, Wall::Plaster, 0xf4ecdc, 0x4a4a6a); b.window(x - 4, 54, 8, 8, 0xf4ecdc, None) }
            for x in [20, 46, 72, 134, 160, 186] { b.window(x, wy + 9, 12, 15, 0xf8f4ec, Some(0x34405a)); b.window(x, wy + 36, 12, 17, 0xf8f4ec, Some(0x34405a)) }
            b.beam(x0 + 2, wy + 28, iw - 4, 3, 0xf4ecdc);
            for x in [dx - 14, dx + 25] { let c = ramp(0xf4ecdc); for i in 0..5 { b.im.rect(x + i, h - 38, 1, 38, c[[3, 3, 2, 2, 1][i as usize]]) } }
            b.beam(dx - 18, h - 42, 52, 5, 0xf4ecdc);
            b.window(dx + 1, wy + 9, 14, 13, 0xf8f4ec, None);
            b.door(dx, h, 0x34405a, true);
            for x in [18, 44, 70, 132, 158, 184] { b.im.ball(x as f32 + 8.0, h as f32 - 5.0, 9.0, 6.0, [0x5aa84c, 0x43904a, 0x7a9a48, 0x6a8a78][season]) }
        }
        "beachhut" => {
            let wall_h = 46; let wy = h - wall_h;
            b.chimney(19, 15, 24);
            b.wall(x0 + 4, wy, iw - 8, wall_h - 3, Wall::Plank, 0x8ab8c0);
            b.roof(1, 24, w - 2, wy - 20, 8, 0xd8b468, 1);
            for x in [18, 98] { b.window(x, wy + 13, 18, 15, 0xf8f4e8, Some(0xf0f0e8)); }
            b.sign(dx - 24, wy + 8, 19, 13, 0xe8d8b8, "fish");
            // stilts, net and life ring
            for x in [16, 50, 94, 122] { b.beam(x, h - 6, 4, 6, 0x7a5a44) }
            for i in 0..14 { for j in 0..14 { if (i + j) % 4 == 0 || (i - j + 20) % 4 == 0 { b.im.set(44 + i, wy + 24 + j, rgb(0xd8ccb0)) } } }
            b.im.ell(dx as f32 + 25.0, wy as f32 + 18.0, 6.0, 6.0, rgb(0xf4f0e8)); b.im.ell(dx as f32 + 25.0, wy as f32 + 18.0, 2.6, 2.6, rgb(0x6a98a4)); for (x, y) in [(-6, -1), (3, -1), (-1, -6), (-1, 3)] { b.im.rect(dx + 25 + x, wy + 18 + y, 3, 3, rgb(0xe05048)) }
            b.door(dx, h, 0xe07850, false);
        }
        "witchhut" => {
            let wall_h = 46; let wy = h - wall_h;
            b.chimney(87, 17, 40);
            b.wall(x0 + 4, wy, iw - 8, wall_h, Wall::Timber, 0xb8a0b8);
            // crooked pointed roof
            let c = ramp(0x5a3a7a);
            for j in 0..wy + 4 { let t = j as f32 / (wy + 4) as f32; let bend = (1.0 - t) * (1.0 - t) * -14.0; let half = 2.0 + t.powf(1.25) * (w as f32 / 2.0 - 3.0); let cx = w as f32 / 2.0 + bend; for x in (cx - half) as i32..=(cx + half) as i32 { let d = (x as f32 - cx) / half; let k = j % 6; let mut l = 0.7 - d * 1.2 + (hf((x + j / 6 * 4) / 8, j / 6, 3) - 0.5) * 1.3; if k == 5 { l -= 1.6 } if (x + j / 6 % 2 * 4) % 8 == 0 { l -= 0.6 } b.im.set(x, j + 1, tone(c[2], l)) } }
            for i in 0..w - 6 { b.im.set(3 + i, wy + 5, c[0]) }
            b.im.ell(w as f32 / 2.0 - 2.0, 48.0, 8.0, 8.0, rgb(0x4a3040)); b.lit = true; b.im.ell(w as f32 / 2.0 - 2.0, 48.0, 6.0, 6.0, rgb(0xb0f0a0)); b.im.rect(w / 2 - 3, 42, 1, 12, rgb(0x4a3040)); b.im.rect(w / 2 - 8, 47, 12, 1, rgb(0x4a3040)); b.lights.push((w / 2 - 2, 48)); b.lit = lit;
            for x in [18, 90] { b.window(x, wy + 14, 14, 14, 0x6a4a5a, None) }
            for (x, c) in [(20, 0xd84858), (30, 0xe8a050), (98, 0xb070d0), (104, 0xd84858)] { b.im.rect(x, h - 7, 3, 7, rgb(0xf0e4cc)); b.im.ell(x as f32 + 1.5, h as f32 - 7.0, 4.5, 3.4, rgb(c)); b.im.rect(x - 1, h - 9, 2, 1, rgb(0xfff4e4)); b.im.rect(x + 3, h - 8, 1, 1, rgb(0xfff4e4)); b.im.rect(x - 3, h - 5, 9, 1, tone(rgb(c), -1.8)) }
            b.door(dx, h, 0x4a8a6a, true);
            b.ivy(x0 + 4, 40, 30, 60, 4);
        }
        "hermitage" => {
            let wall_h = 48; let wy = h - wall_h;
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Stone, 0x9a98a0);
            b.roof(2, 22, w - 4, wy - 20, 14, 0x7a6a50, 1);
            b.im.rect(w / 2 - 6, 4, 12, 18, rgb(0x8a8890)); b.im.rect(w / 2 - 4, 8, 8, 14, rgb(0x2a2434)); b.im.ball(w as f32 / 2.0, 15.0, 3.6, 4.0, 0xe0b040); b.im.poly(&[(w as f32 / 2.0 - 9.0, 6.0), (w as f32 / 2.0, -2.0), (w as f32 / 2.0 + 9.0, 6.0)], rgb(0x7a6a50));
            for x in [18, 82] { b.window(x, wy + 14, 10, 16, 0x6a6470, None) }
            b.door(dx, h, 0x6a5040, true);
            b.ivy(x0 + 2, wy - 6, 26, 54, 12);
        }
        "coop" => {
            let wall_h = 40; let wy = h - wall_h;
            let col = [0xd8604c, 0xd8604c, 0xd86a50, 0xe07850][var.min(3) as usize];
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, col);
            b.roof(1, 22, w - 2, wy - 20, 8, 0xe0c080, 1);
            b.gable(w / 2, 14, 30, 38, Wall::Plank, col, 0xc8a468);
            b.window(w / 2 - 6, 34, 12, 10, 0xf8f0e0, None);
            b.beam(x0 + 2, wy + 4, iw - 4, 2, 0xf8f0e0);
            b.window(76, wy + 14, 14, 12, 0xf8f0e0, None);
            b.im.rect(18, h - 13, 12, 13, rgb(0x3a2430)); b.beam(16, h - 15, 16, 2, 0xf8f0e0); for k in 0..5 { b.im.rect(19 + k, h - 2 - k * 2, 10, 1, rgb(0xc89058)) }
            b.door(dx, h, 0xf0e0c0, false);
            for k in 0..var as i32 { b.im.rect(94 + k * 4, wy + 8, 2, 2, rgb(0xffd850)) }
        }
        _ => {
            let wall_h = 52; let wy = h - wall_h;
            let col = [0xb84440, 0xb84440, 0xb04a48, 0xa85050][var.min(3) as usize];
            b.wall(x0 + 2, wy, iw - 4, wall_h, Wall::Plank, col);
            // gambrel roof
            b.roof(1, 34, w - 2, wy - 32, 14, 0x6a6478, 0);
            b.gable(w / 2, 14, 46, 52, Wall::Plank, col, 0x6a6478);
            b.im.rect(w / 2 - 9, 34, 18, 18, rgb(0x4a2c2c)); b.im.ell(w as f32 / 2.0, 47.0, 8.0, 6.0, rgb(0xe8c858)); for i in 0..8 { b.im.set(w / 2 - 7 + i * 2, 43 + (i % 3), rgb(0xfff0a0)) } b.beam(w / 2 - 11, 32, 22, 2, 0xf8f0e0); b.beam(w / 2 - 11, 52, 22, 2, 0xf8f0e0);
            // double door with cross braces
            let (a, y) = (dx - 8, h - 32);
            b.im.rect(a - 2, y - 2, 36, 34, rgb(0xf8f0e0)); for k in 0..2 { let x = a + k * 16; b.im.rect(x, y, 16, 32, rgb(0x8a3430)); for i in 0..4 { b.im.rect(x + i * 4 + 3, y, 1, 32, rgb(0x6a2428)) } for i in 0..16 { b.im.rect(x + i, y + i * 2, 1, 2, rgb(0xf0e4d4)); b.im.rect(x + 15 - i, y + i * 2, 1, 2, rgb(0xf0e4d4)) } b.im.rect(x, y, 16, 1, rgb(0xf0e4d4)); b.im.rect(x, y, 1, 32, rgb(0xf0e4d4)) }
            b.beam(x0 + 2, wy + 5, iw - 4, 2, 0xf8f0e0);
            b.window(20, wy + 18, 14, 12, 0xf8f0e0, None); b.window(110, wy + 18, 14, 12, 0xf8f0e0, None);
            for k in 0..var as i32 { b.im.rect(120 + k * 4, wy + 10, 2, 2, rgb(0xffd850)) }
        }
    }
    Some(b.finish())
}
