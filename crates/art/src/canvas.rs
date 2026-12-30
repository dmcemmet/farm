//! Pixel canvas with the handful of primitives all artwork is built from.
//! Colours are 0xAARRGGBB. Everything is drawn without anti-aliasing.

#[derive(Clone, PartialEq)]
pub struct Img {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

pub const fn rgb(c: u32) -> u32 {
    0xff00_0000 | c
}

fn ch(c: u32) -> (f32, f32, f32) {
    (((c >> 16) & 255) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32)
}
fn un(r: f32, g: f32, b: f32) -> u32 {
    let q = |v: f32| v.round().clamp(0.0, 255.0) as u32;
    0xff00_0000 | q(r) << 16 | q(g) << 8 | q(b)
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ((a1, a2, a3), (b1, b2, b3)) = (ch(a), ch(b));
    un(a1 + (b1 - a1) * t, a2 + (b2 - a2) * t, a3 + (b3 - a3) * t)
}
/// Shade a colour the way 16-bit artists do: shadows drift to violet, highlights to warm yellow.
/// `l` runs from -3 (deep shadow) to +3 (bright highlight).
pub fn tone(c: u32, l: f32) -> u32 {
    if l < 0.0 {
        mix(mix(c, rgb(0x000000), (-l * 0.16).min(0.7)), rgb(0x2a1c30), (-l * 0.17).min(0.6))
    } else {
        mix(mix(c, rgb(0xffffff), (l * 0.13).min(0.7)), rgb(0xfff0a8), (l * 0.12).min(0.5))
    }
}
pub fn ramp(c: u32) -> [u32; 5] {
    let c = rgb(c);
    [tone(c, -2.2), tone(c, -1.0), c, tone(c, 1.0), tone(c, 2.2)]
}
/// Dark outline colour belonging to a fill.
pub fn ink(c: u32) -> u32 {
    mix(mix(c, rgb(0x000000), 0.52), rgb(0x24182c), 0.38)
}

/// 4x4 ordered dither threshold in 0..1
pub fn bayer(x: i32, y: i32) -> f32 {
    const B: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (B[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.0
}
pub fn hash(x: i32, y: i32, s: u32) -> u32 {
    sim::rng::hash2(x, y, s)
}
pub fn hf(x: i32, y: i32, s: u32) -> f32 {
    (hash(x, y, s) & 0xffff) as f32 / 65535.0
}
/// Smooth value noise in 0..1
pub fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (x0 as i32, y0 as i32);
    let a = hf(i, j, s) + (hf(i + 1, j, s) - hf(i, j, s)) * fx;
    let b = hf(i, j + 1, s) + (hf(i + 1, j + 1, s) - hf(i, j + 1, s)) * fx;
    a + (b - a) * fy
}

impl Img {
    pub fn new(w: i32, h: i32) -> Img {
        Img { w, h, px: vec![0; (w * h) as usize] }
    }
    pub fn get(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            0
        } else {
            self.px[(y * self.w + x) as usize]
        }
    }
    pub fn on(&self, x: i32, y: i32) -> bool {
        self.get(x, y) >> 24 != 0
    }
    pub fn set(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c
        }
    }
    /// Set only where something is already drawn (for shading inside a silhouette).
    pub fn over(&mut self, x: i32, y: i32, c: u32) {
        if self.on(x, y) {
            // a see-through colour tints what's there; it doesn't make a hole in it
            let a = c >> 24;
            let under = self.get(x, y);
            self.set(
                x,
                y,
                if (1..255).contains(&a) { mix(under, c, a as f32 / 255.0) & 0xffffff | under & 0xff000000 } else { c },
            )
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, c)
            }
        }
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.set((x0 as f32 + (x1 - x0) as f32 * t).round() as i32, (y0 as f32 + (y1 - y0) as f32 * t).round() as i32, c);
        }
    }
    pub fn thick(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, c: u32) {
        let n = ((x1 - x0).abs().max((y1 - y0).abs()) * 2.0).max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.ell(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, r, r, c);
        }
    }
    /// Filled ellipse. Centre and radii in pixels, pixel centres at +0.5.
    pub fn ell(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u32) {
        self.ell_with(cx, cy, rx, ry, |_, _, _, _| c);
    }
    pub fn ell_with(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, f: impl Fn(f32, f32, i32, i32) -> u32) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx.max(0.01), (y as f32 + 0.5 - cy) / ry.max(0.01));
                if dx * dx + dy * dy <= 1.0 {
                    let c = f(dx, dy, x, y);
                    if c != 0 {
                        self.set(x, y, c)
                    }
                }
            }
        }
    }
    /// Lit ball, in flat bands like everything else here: mostly its own colour, light from the upper
    /// left, a crescent of shade on the far side.
    pub fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: u32) {
        let c = rgb(col);
        let r = [tone(c, -1.5), tone(c, -0.8), c, tone(c, 0.7), tone(c, 1.5)];
        self.ell_with(cx, cy, rx, ry, |dx, dy, _, _| {
            let u = dx * 0.5 + dy * 0.62 + (dx * dx + dy * dy) * 0.2;
            let (hx, hy) = (dx + 0.4, dy + 0.44);
            r[if u > 0.8 {
                0
            } else if u > 0.42 {
                1
            } else if hx * hx + hy * hy < 0.075 {
                4
            } else if u < -0.16 {
                3
            } else {
                2
            }]
        });
    }
    /// Filled polygon (even-odd).
    pub fn poly(&mut self, p: &[(f32, f32)], c: u32) {
        let (mut y0, mut y1) = (f32::MAX, f32::MIN);
        for q in p {
            y0 = y0.min(q.1);
            y1 = y1.max(q.1)
        }
        for y in y0.floor() as i32..=y1.ceil() as i32 {
            let fy = y as f32 + 0.5;
            let mut xs = vec![];
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.1 <= fy) != (b.1 <= fy) {
                    xs.push(a.0 + (fy - a.1) / (b.1 - a.1) * (b.0 - a.0))
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for s in xs.as_chunks::<2>().0 {
                for x in (s[0] - 0.5).ceil() as i32..=(s[1] - 0.5).floor() as i32 {
                    self.set(x, y, c)
                }
            }
        }
    }
    /// Smooth closed shape through the given points.
    pub fn blob(&mut self, p: &[(f32, f32)], c: u32) {
        let n = p.len();
        let mut v = vec![];
        for i in 0..n {
            let (a, b, c2, d) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]);
            for k in 0..8 {
                let t = k as f32 / 8.0;
                let f = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                        + (3.0 * b - a - 3.0 * c + d) * t * t * t)
                };
                v.push((f(a.0, b.0, c2.0, d.0), f(a.1, b.1, c2.1, d.1)));
            }
        }
        self.poly(&v, c);
    }
    pub fn blit(&mut self, s: &Img, x: i32, y: i32) {
        for j in 0..s.h {
            for i in 0..s.w {
                let c = s.px[(j * s.w + i) as usize];
                if c >> 24 != 0 {
                    self.set(x + i, y + j, c)
                }
            }
        }
    }
    pub fn flip(&self) -> Img {
        let mut o = Img::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                o.set(self.w - 1 - x, y, self.get(x, y))
            }
        }
        o
    }
    pub fn crop(&self, x: i32, y: i32, w: i32, h: i32) -> Img {
        let mut o = Img::new(w, h);
        for j in 0..h {
            for i in 0..w {
                o.set(i, j, self.get(x + i, y + j))
            }
        }
        o
    }
    /// Selective outline: transparent pixels touching the shape take a dark version of their neighbour.
    pub fn outline(&mut self) {
        let s = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if s.on(x, y) {
                    continue;
                }
                for (dx, dy) in [(0, 1), (-1, 0), (1, 0), (0, -1)] {
                    if s.on(x + dx, y + dy) {
                        self.set(x, y, ink(s.get(x + dx, y + dy)));
                        break;
                    }
                }
            }
        }
    }
    /// The same, with room made for the line wherever the shape reaches the edge of its picture. Stays centred.
    pub fn outlined(&self) -> Img {
        let touch = |x0: i32, y0: i32, w: i32, h: i32| (0..w * h).any(|i| self.on(x0 + i % w, y0 + i / w));
        let side = (touch(0, 0, 1, self.h) || touch(self.w - 1, 0, 1, self.h)) as i32;
        let (top, foot) = (touch(0, 0, self.w, 1) as i32, touch(0, self.h - 1, self.w, 1) as i32);
        let mut o = Img::new(self.w + side * 2, self.h + top + foot);
        o.blit(self, side, top);
        o.outline();
        o
    }
    /// Shade an already filled region of colour `from` with vertical or diagonal light.
    pub fn relight(&mut self, col: u32, x0: i32, y0: i32, w: i32, h: i32, f: impl Fn(f32, f32) -> f32) {
        let base = rgb(col);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                if self.get(x, y) == base {
                    let l = f((x - x0) as f32 / w as f32, (y - y0) as f32 / h as f32) + (bayer(x, y) - 0.5) * 0.5;
                    self.set(x, y, tone(base, (l * 1.4).round() / 1.4));
                }
            }
        }
    }
    pub fn rotated(&self, a: f32, size: i32) -> Img {
        self.turned(a, size, 1.0)
    }
    /// Rotated about the middle, and enlarged.
    pub fn turned(&self, a: f32, size: i32, k: f32) -> Img {
        let mut o = Img::new(size, size);
        let (s, c) = a.sin_cos();
        let (hc, sc) = (size as f32 / 2.0, (self.w as f32 / 2.0, self.h as f32 / 2.0));
        for y in 0..size {
            for x in 0..size {
                let (dx, dy) = ((x as f32 + 0.5 - hc) / k, (y as f32 + 0.5 - hc) / k);
                o.set(x, y, self.get((dx * c + dy * s + sc.0).floor() as i32, (-dx * s + dy * c + sc.1).floor() as i32));
            }
        }
        o
    }
    /// Draw from text rows; each char is looked up in the palette, '.' and ' ' are transparent.
    pub fn text(rows: &[&str], pal: &[(char, u32)]) -> Img {
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let mut o = Img::new(w, rows.len() as i32);
        for (y, r) in rows.iter().enumerate() {
            for (x, c) in r.chars().enumerate() {
                if let Some(p) = pal.iter().find(|p| p.0 == c) {
                    o.set(x as i32, y as i32, rgb(p.1))
                }
            }
        }
        o
    }
    pub fn save_png(&self, path: &std::path::Path, scale: i32) -> std::io::Result<()> {
        let (w, h) = (self.w * scale, self.h * scale);
        let mut d = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let c = self.get(x / scale, y / scale);
                d.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, (c >> 24) as u8]);
            }
        }
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?
        }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w as u32, h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::High);
        e.write_header()?.write_image_data(&d)?;
        Ok(())
    }
    pub fn load_png(path: &std::path::Path) -> Option<Img> {
        let d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
        let mut r = d.read_info().ok()?;
        let mut b = vec![0; r.output_buffer_size()?];
        let i = r.next_frame(&mut b).ok()?;
        if i.color_type != png::ColorType::Rgba {
            return None;
        }
        let px = b[..(i.width * i.height * 4) as usize]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| (p[3] as u32) << 24 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32)
            .collect();
        Some(Img { w: i.width as i32, h: i.height as i32, px })
    }
}
