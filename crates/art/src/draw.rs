//! The renderer contract: a sprite atlas plus a compact per-frame draw list, and a software
//! rasteriser that serves as the reference for the GPU backend.
use crate::canvas::*;
use std::collections::HashMap;

/// The width and height of the atlas, in pixels.
pub const ATLAS: i32 = 2048;

/// Where a sprite is in the atlas.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Sp {
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
}

/// Lazily drawn sprites packed on shelves.
pub struct Atlas {
    pub img: Img,
    map: HashMap<u64, Sp>,
    shelves: Vec<(i32, i32, i32)>, // y, height, x cursor
    bottom: i32,
    /// Regions changed since the last upload.
    pub dirty: Vec<Sp>,
    pub white: Sp,
}
/// FNV-1a over a tag and numbers; the identity of a sprite.
pub fn key(tag: &str, n: &[u32]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in tag.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3)
    }
    for v in n {
        for b in v.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3)
        }
        h = h.rotate_left(5)
    }
    h
}
impl Default for Atlas {
    fn default() -> Self {
        Self::new()
    }
}
impl Atlas {
    /// An empty one.
    pub fn new() -> Atlas {
        let mut a = Atlas {
            img: Img::new(ATLAS, ATLAS),
            map: HashMap::new(),
            shelves: vec![],
            bottom: 0,
            dirty: vec![],
            white: Sp::default(),
        };
        a.seed();
        a
    }
    fn seed(&mut self) {
        let mut w = Img::new(4, 4);
        w.rect(0, 0, 4, 4, rgb(0xffffff));
        let s = self.put(key("white", &[]), &w);
        self.white = Sp { x: s.x + 1, y: s.y + 1, w: 2, h: 2 }
    }
    /// Call between frames: starts over when nearly full. Returns true if everything was dropped.
    pub fn maintain(&mut self) -> bool {
        if self.bottom < ATLAS - 460 {
            return false;
        }
        self.clear();
        true
    }
    /// Throws everything out. Sprites are drawn again as they are asked for.
    pub fn clear(&mut self) {
        self.img.px.fill(0);
        self.map.clear();
        self.shelves.clear();
        self.bottom = 0;
        self.dirty.clear();
        self.dirty.push(Sp { x: 0, y: 0, w: ATLAS as i16, h: ATLAS as i16 });
        self.seed()
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn used(&self) -> f32 {
        self.bottom as f32 / ATLAS as f32
    }
    pub fn get(&mut self, k: u64, f: impl FnOnce() -> Img) -> Sp {
        if let Some(s) = self.map.get(&k) {
            return *s;
        }
        let im = f();
        self.put(k, &im)
    }
    /// Finds room for a picture, row by row, and remembers it under `k`.
    fn put(&mut self, k: u64, im: &Img) -> Sp {
        let (w, h) = (im.w + 1, im.h + 1);
        let i = self.shelves.iter().position(|s| s.1 >= h && s.1 <= h + 6 + h / 5 && s.2 + w <= ATLAS);
        let i = match i {
            Some(i) => i,
            None => {
                let hh = (h + 3) / 4 * 4;
                if self.bottom + hh > ATLAS {
                    return self.white;
                }
                self.shelves.push((self.bottom, hh, 0));
                self.bottom += hh;
                self.shelves.len() - 1
            }
        };
        let s = &mut self.shelves[i];
        let sp = Sp { x: s.2 as i16, y: s.0 as i16, w: im.w as i16, h: im.h as i16 };
        s.2 += w;
        for y in 0..im.h {
            let d = ((sp.y as i32 + y) * ATLAS + sp.x as i32) as usize;
            self.img.px[d..d + im.w as usize].copy_from_slice(&im.px[(y * im.w) as usize..((y + 1) * im.w) as usize])
        }
        self.map.insert(k, sp);
        self.dirty.push(sp);
        sp
    }
}

/// Texture alpha with the tint as flat colour.
pub const FLAT: u8 = 1;
/// A piece of the atlas, or of the ground, put on the screen. The layout is the one the graphics card reads.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Hash)]
pub struct Quad {
    /// Which piece.
    pub sx: i16,
    pub sy: i16,
    pub sw: i16,
    pub sh: i16,
    /// Where it goes, and how big it is there.
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
    /// ARGB multiplier.
    pub tint: u32,
    /// bit 0 page (0 atlas, 1 ground), bit 1 mirror, bits 2..4 mode, bits 16.. how far the top edge leans to the right
    pub flags: u32,
}
/// A lamp: where, how wide, how strong, and in what colour.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Hash)]
pub struct Light {
    pub x: i16,
    pub y: i16,
    pub r: i16,
    pub power: i16,
    pub color: u32,
}

/// Everything needed to put one picture on screen.
#[derive(Clone, Default)]
pub struct Frame {
    /// Screen pixels per game pixel. The world is drawn at 1 and enlarged; the interface is
    /// drawn straight at this size so illustrations keep their detail.
    pub scale: i32,
    /// Screen pixels per pixel of the interface, which has a size of its own: `uw` by `uh`.
    pub ui_scale: i32,
    pub uw: i32,
    pub uh: i32,
    pub w: i32,
    pub h: i32,
    pub world: Vec<Quad>,
    pub ui: Vec<Quad>,
    pub lights: Vec<Light>,
    /// Multiplied into the world, 0xRRGGBB.
    pub ambient: u32,
}
impl Frame {
    pub fn clear(&mut self, w: i32, h: i32) {
        self.w = w;
        self.h = h;
        self.world.clear();
        self.ui.clear();
        self.lights.clear();
        self.ambient = 0xffffff
    }
    /// Equal hashes mean an identical picture, so the GPU can stay asleep.
    pub fn hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        struct F(u64);
        impl Hasher for F {
            fn finish(&self) -> u64 {
                self.0
            }
            fn write(&mut self, b: &[u8]) {
                for c in b.chunks(8) {
                    let mut v = [0u8; 8];
                    v[..c.len()].copy_from_slice(c);
                    self.write_u64(u64::from_le_bytes(v))
                }
            }
            fn write_u64(&mut self, v: u64) {
                self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517cc1b727220a95)
            }
            fn write_u32(&mut self, v: u32) {
                self.write_u64(v as u64)
            }
            fn write_i32(&mut self, v: i32) {
                self.write_u64(v as u32 as u64)
            }
            fn write_i16(&mut self, v: i16) {
                self.write_u64(v as u16 as u64)
            }
        }
        let mut h = F(0x9e3779b97f4a7c15);
        (self.w, self.h, self.scale, self.ui_scale, self.ambient).hash(&mut h);
        self.world.hash(&mut h);
        self.ui.hash(&mut h);
        self.lights.hash(&mut h);
        h.finish()
    }
    /// Where a spot in the world's part of the picture is for the interface.
    pub fn to_ui(&self, p: (i32, i32)) -> (i32, i32) {
        let (s, u) = (self.scale.max(1), self.ui_scale.max(1));
        ((p.0 * s).div_euclid(u), (p.1 * s).div_euclid(u))
    }
    pub fn lit(&self) -> bool {
        self.ambient != 0xffffff || !self.lights.is_empty()
    }
}

pub fn quad(s: Sp, x: i32, y: i32) -> Quad {
    Quad { sx: s.x, sy: s.y, sw: s.w, sh: s.h, x: x as i16, y: y as i16, w: s.w, h: s.h, tint: 0xffff_ffff, flags: 0 }
}
impl Quad {
    pub fn flip(mut self, on: bool) -> Quad {
        if on {
            self.flags |= 2
        }
        self
    }
    pub fn tint(mut self, c: u32) -> Quad {
        self.tint = c;
        self
    }
    pub fn flat(mut self, c: u32) -> Quad {
        self.tint = c;
        self.flags |= (FLAT as u32) << 2;
        self
    }
    pub fn size(mut self, w: i32, h: i32) -> Quad {
        self.w = w as i16;
        self.h = h as i16;
        self
    }
    /// Push the top edge `k` pixels to the right and leave the bottom where it is.
    pub fn lean(mut self, k: i32) -> Quad {
        self.flags = self.flags & 0xffff | (k as i16 as u16 as u32) << 16;
        self
    }
    pub fn leaning(&self) -> i32 {
        (self.flags >> 16) as u16 as i16 as i32
    }
    pub fn ground(mut self) -> Quad {
        self.flags |= 1;
        self
    }
}

fn blend(d: &mut u32, s: u32, tint: u32, flat: bool) {
    let sa = s >> 24;
    if sa == 0 {
        return;
    }
    let a = sa * (tint >> 24) / 255;
    let c = if flat {
        tint
    } else if tint & 0xffffff == 0xffffff {
        s
    } else {
        let m = |k: u32| ((s >> k & 255) * (tint >> k & 255) / 255) << k;
        m(16) | m(8) | m(0)
    };
    if a == 255 {
        *d = 0xff00_0000 | c & 0xffffff;
        return;
    }
    let m = |k: u32| (((c >> k & 255) * a + (*d >> k & 255) * (255 - a) + 127) / 255) << k;
    *d = 0xff00_0000 | m(16) | m(8) | m(0);
}
fn put(out: &mut Img, q: &Quad, pages: &[&Img; 2]) {
    if q.w <= 0 || q.h <= 0 {
        return;
    }
    let src = pages[(q.flags & 1) as usize];
    let flat = q.flags >> 2 & 7 == FLAT as u32;
    let (x0, y0, w, h) = (q.x as i32, q.y as i32, q.w as i32, q.h as i32);
    for y in y0.max(0)..(y0 + h).min(out.h) {
        let sy = q.sy as i32 + (y - y0) * q.sh as i32 / h;
        if sy < 0 || sy >= src.h {
            continue;
        }
        let x0 = x0 + q.leaning() * (h - 1 - (y - y0)) / h;
        for x in x0.max(0)..(x0 + w).min(out.w) {
            let k = (x - x0) * q.sw as i32 / w;
            let sx = q.sx as i32 + if q.flags & 2 != 0 { q.sw as i32 - 1 - k } else { k };
            if sx < 0 || sx >= src.w {
                continue;
            }
            blend(&mut out.px[(y * out.w + x) as usize], src.px[(sy * src.w + sx) as usize], q.tint, flat);
        }
    }
}
/// Number of brightness steps in lamp light: visible bands, like the hardware of the era.
pub const LIGHT_STEPS: f32 = 24.0;
/// Reference renderer at game resolution.
pub fn raster(f: &Frame, atlas: &Img, ground: &Img) -> Img {
    raster_at(f, atlas, ground, 1)
}
/// Reference renderer at `k` screen pixels per game pixel; the interface keeps its proportion to the world.
pub fn raster_at(f: &Frame, atlas: &Img, ground: &Img, k: i32) -> Img {
    let k = k.max(1);
    let mut out = Img::new(f.w, f.h);
    out.px.fill(rgb(0x140f1c));
    let pages = [atlas, ground];
    for q in &f.world {
        put(&mut out, q, &pages)
    }
    if f.lit() {
        let amb =
            [(f.ambient >> 16 & 255) as f32 / 255.0, (f.ambient >> 8 & 255) as f32 / 255.0, (f.ambient & 255) as f32 / 255.0];
        let mut l = vec![[0f32; 3]; (f.w * f.h) as usize];
        for q in &f.lights {
            let r = q.r as i32;
            if r <= 0 {
                continue;
            }
            let c = [(q.color >> 16 & 255) as f32 / 255.0, (q.color >> 8 & 255) as f32 / 255.0, (q.color & 255) as f32 / 255.0];
            for y in (q.y as i32 - r).max(0)..(q.y as i32 + r).min(f.h) {
                for x in (q.x as i32 - r).max(0)..(q.x as i32 + r).min(f.w) {
                    let (dx, dy) = ((x as f32 + 0.5 - q.x as f32) / r as f32, (y as f32 + 0.5 - q.y as f32) / r as f32);
                    let k = (1.0 - dx * dx - dy * dy).max(0.0);
                    let k = k * k * q.power as f32 / 256.0;
                    let p = &mut l[(y * f.w + x) as usize];
                    for i in 0..3 {
                        p[i] += c[i] * k
                    }
                }
            }
        }
        for (d, l) in out.px.iter_mut().zip(&l) {
            // lamplight lifts the ambient without clipping. One step is taken for all three channels:
            // stepping them apart leaves a red rim on every ring, since red fades last.
            let l: [f32; 3] = std::array::from_fn(|i| 1.0 - (1.0 - l[i].min(1.0)) * (1.0 - amb[i]));
            let top = l[0].max(l[1]).max(l[2]).max(0.001);
            let q = (top * LIGHT_STEPS + 0.5).floor() / LIGHT_STEPS / top;
            let m = |k: u32, v: f32| (((*d >> k & 255) as f32 * v * q).round() as u32).min(255) << k;
            *d = 0xff00_0000 | m(16, l[0]) | m(8, l[1]) | m(0, l[2])
        }
    }
    if k > 1 {
        let mut big = Img::new(f.w * k, f.h * k);
        for (y, row) in big.px.chunks_mut((f.w * k) as usize).enumerate() {
            let s = &out.px[(y as i32 / k * f.w) as usize..][..f.w as usize];
            for (d, c) in row.chunks_mut(k as usize).zip(s) {
                d.fill(*c)
            }
        }
        out = big
    }
    let k = (k * f.ui_scale.max(1) / f.scale.max(1)).max(1);
    for q in &f.ui {
        put(&mut out, &Quad { x: q.x * k as i16, y: q.y * k as i16, w: q.w * k as i16, h: q.h * k as i16, ..*q }, &pages)
    }
    out
}
