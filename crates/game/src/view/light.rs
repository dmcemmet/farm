//! Daylight, lamps and shadows.
use super::*;

impl Dc<'_> {
    /// The shadow a sprite throws on the ground from its foot at `y`.
    pub(super) fn cast(&mut self, s: Sp, x: i32, y: i32, flip: bool) {
        if self.sun.dark == 0 || s.h < 9 {
            return;
        }
        let (len, lean) = (((s.h as f32 * self.sun.len) as i32).max(3), (s.h as f32 * self.sun.lean) as i32);
        if !self.seen(x + lean.min(0), y - len, s.w as i32 + lean.abs(), len) {
            return;
        }
        self.push(-29000, quad(s, x, y - len).size(s.w as i32, len).flip(flip).flat(self.sun.dark << 24 | 0x1c2820).lean(lean));
    }
    /// Indoors things only darken the boards they stand on.
    pub(super) fn contact(&mut self, tx: i32, ty: i32, w: i32, h: i32) {
        let ww = w * 16 + 6;
        let s = self.get("contact", &[ww as u32], || {
            let mut im = Img::new(ww, 11);
            for y in 0..11 {
                for x in 0..ww {
                    let e = (x.min(ww - 1 - x) as f32 / 4.0).min((10 - y) as f32 / 4.0).min(1.0);
                    if e > 0.0 {
                        im.set(x, y, ((e * 92.0) as u32) << 24 | 0x2a1a14)
                    }
                }
            }
            im
        });
        self.push(-25000, quad(s, tx * 16 - 1, (ty + h) * 16 - 7));
    }
    pub(super) fn light(&mut self, x: i32, y: i32, r: i32, color: u32, power: i32) {
        let (x, y) = (x - self.cx, y - self.cy);
        if x + r < 0 || y + r < 0 || x - r > self.w || y - r > self.h {
            return;
        }
        self.lights.push(Light { x: x as i16, y: y as i16, r: r as i16, power: power as i16, color });
    }
    /// Underground there is no sun, but lamplight still leaves a soft dark pool at a thing's foot, thrown down and to the right.
    pub(super) fn pool(&mut self, x: i32, y: i32, w: i32) {
        let ww = w + 10;
        let s = self.get("pool", &[ww as u32], || {
            let mut im = Img::new(ww, 12);
            for y in 0..12 {
                for x in 0..ww {
                    let (dx, dy) = ((x as f32 + 0.5) / ww as f32 * 2.0 - 1.0, (y as f32 + 0.5) / 6.0 - 1.0);
                    let e = ((1.0 - dx * dx - dy * dy) * 2.2).clamp(0.0, 1.0);
                    if e > 0.0 {
                        im.set(x, y, ((e * 150.0) as u32) << 24 | 0x100a0e)
                    }
                }
            }
            im
        });
        self.push(-29000, quad(s, x - w / 2 - 3, y - 7));
    }
    /// The soft patch under a thing on a dull day. As the sun comes out it gives way to the shadow the sun throws.
    pub(super) fn shadow(&mut self, x: i32, y: i32, w: i32) {
        let k = 255 - self.sun.dark.min(SHADE) * 255 / SHADE;
        if k > 8 {
            self.blob(x, y, w, k)
        }
    }
    /// What stands on the ground darkens it a little along its foot while there is no sun to throw a shadow.
    pub(super) fn rest(&mut self, x: i32, y: i32, w: i32) {
        let k = SHADE.saturating_sub(self.sun.dark) * 255 / SHADE;
        if !self.open || k <= 8 || !self.seen(x - w / 2 - 6, y - 8, w + 12, 13) {
            return;
        }
        let ww = w + 12;
        let s = self.get("rest", &[ww as u32], || {
            let mut im = Img::new(ww, 13);
            for y in 0..13 {
                for x in 0..ww {
                    let (dx, dy) = ((6 - x.min(ww - 1 - x)).max(0) as f32 / 6.0, (y as f32 - 6.0) / 6.5);
                    let e = 1.0 - (dx * dx + dy * dy).sqrt();
                    if e > 0.0 {
                        im.set(x, y, ((e * 150.0).min(84.0) as u32) << 24 | 0x1c2820)
                    }
                }
            }
            im
        });
        self.push(-29500, quad(s, x - ww / 2, y - 8).tint(k << 24 | 0xffffff))
    }
    /// The same patch at a strength of its own, for what flies overhead.
    pub(super) fn blob(&mut self, x: i32, y: i32, w: i32, k: u32) {
        let s = self.get("shadow", &[w as u32], || {
            let (fw, h) = (w as f32, w / 2);
            let mut im = Img::new(w, h);
            for y in 0..h {
                for x in 0..w {
                    let (dx, dy) = ((x as f32 + 0.5) / fw * 2.0 - 1.0, (y as f32 + 0.5) / h as f32 * 2.0 - 1.0);
                    let d = dx * dx + dy * dy;
                    if d < 1.0 {
                        im.set(x, y, if d < 0.55 { 0x501c2820 } else { 0x301c2820 })
                    }
                }
            }
            im
        });
        self.push(-30000, quad(s, x - w / 2, y - w / 4).tint(k << 24 | 0xffffff));
    }
}

/// How dark a shadow is in full sun.
const SHADE: u32 = 92;

/// Where shadows fall just now: how far they lean and how long they are, for each pixel of height, and how dark.
#[derive(Clone, Copy, Default)]
pub struct Sun {
    pub lean: f32,
    pub len: f32,
    pub dark: u32,
}

impl Sun {
    /// The sun comes up over the sea, stands behind the reader at one o'clock, and goes down over the hills.
    pub fn at(hour: f32, w: Weather, day: (f32, f32)) -> Sun {
        if matches!(w, Weather::Rain | Weather::Storm | Weather::Snow) {
            return Sun::default();
        }
        let (up, down) = day;
        // it moves in ten-minute steps, so that a still picture stays still
        let h = (hour * 6.0).floor() / 6.0;
        if h <= up || h >= down {
            return Sun::default();
        }
        let a = (h - 13.0) / if h < 13.0 { 13.0 - up } else { down - 13.0 };
        let long = 1.0 - (down - up - 13.0) * 0.11; // low in winter, high in summer
        let dark = SHADE as f32 * ((h - up) / 1.2).min((down - h) / 1.4).clamp(0.0, 1.0);
        Sun { lean: a * 1.45 * long, len: (0.3 + 0.26 * a * a) * long, dark: dark as u32 }
    }
}

/// Colour of daylight at an hour, 0xRRGGBB.
/// `day` is when the sun rises and sets.
pub fn daylight(h: f32, w: Weather, day: (f32, f32)) -> u32 {
    // night, first light, sunrise, morning gold, noon, afternoon, golden hour, sunset, dusk, night
    let keys: [(f32, u32); 12] = [
        (4.6, 0x5c6c84),
        (5.6, 0xa8acb8),
        (6.2, 0xf4cdb0),
        (7.2, 0xffe6c4),
        (9.0, 0xfff8ea),
        (11.5, 0xffffff),
        (14.5, 0xfffefa),
        (16.8, 0xfff0d0),
        (18.0, 0xffd098),
        (19.0, 0xe0a088),
        (20.2, 0x78869a),
        (26.0, 0x4c5e74),
    ];
    // the table is for an even day, 6 till 7; stretch the real one over it
    let (up, down) = day;
    let h = if h < up {
        6.0 - (up - h)
    } else if h < 13.0 {
        6.0 + (h - up) / (13.0 - up) * 7.0
    } else if h < down {
        13.0 + (h - 13.0) / (down - 13.0) * 6.0
    } else {
        19.0 + (h - down)
    };
    let mut c = keys[11].1;
    for k in keys.windows(2) {
        if h < k[1].0 {
            c = mix(rgb(k[0].1), rgb(k[1].1), ((h - k[0].0) / (k[1].0 - k[0].0)).clamp(0.0, 1.0));
            break;
        }
    }
    let m = match w {
        Weather::Rain => 0xb8c4dcu32,
        Weather::Storm => 0x98a4c4,
        Weather::Snow => 0xe8ecfc,
        Weather::Heat => 0xfff2da,
        _ => 0xffffff,
    };
    let f = |k: u32| ((c >> k & 255) * (m >> k & 255) / 255) << k;
    f(16) | f(8) | f(0)
}

/// The colour everything is seen in, before any lamps.
pub(super) fn ambient(w: &World, hour: f32, night: bool) -> u32 {
    let (id, (up, down)) = (w.p.map, w.sun());
    let m = w.map(id);
    let base = if night {
        0x5058a0
    } else if id.outdoor() {
        daylight(hour, w.sky(), w.sun())
    } else if id == MapId::Mine {
        [0x8478a0, 0x6888a8, 0x7c8868, 0x986058, 0x74707a][m.biome.min(4) as usize]
    } else if id == MapId::Void {
        0x40386c
    } else if id == MapId::Inn && (hour > down || hour < up + 0.2) {
        0xd4b09c
    } else if hour > down || hour < up + 0.2 {
        0xb89890
    } else if w.raining() {
        0xd0d0e0
    } else {
        0xffffff
    };
    if w.scene.as_ref().is_some_and(|s| s.past) {
        if night {
            0x8a7a68
        } else {
            0xe0c498
        }
    } else {
        base
    }
}
