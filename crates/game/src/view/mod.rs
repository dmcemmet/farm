//! Turns the simulation state into quads and lights.
use art::canvas::*;
use art::chars::Pose;
use art::draw::*;
use sim::data::Look;
use sim::fishing::Phase;
use sim::mine::Ai;
use sim::world::Obj;
use sim::*;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod angling;
mod animals;
mod bits;
mod light;
mod people;
mod scenery;
use angling::*;
pub use light::*;
pub use people::look_of;
use people::*;

/// A short-lived speck.
#[derive(Clone, Debug)]
pub struct Bit {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub t: f32,
    pub life: f32,
    pub col: u32,
    pub size: i32,
    pub kind: u8,
}

#[derive(Clone, Debug)]
pub struct Num {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub text: String,
    pub col: u32,
}

pub struct View {
    pub cam: (f32, f32),
    pub bits: Vec<Bit>,
    pub nums: Vec<Num>,
    pub shake: f32,
    pub flash: f32,
    pub emotes: Vec<(usize, char, f32)>,
    pub ground: Img,
    /// Changes whenever `ground` does.
    pub ground_id: u64,
    wet: Vec<u8>,
    seed: u32,
    ground_key: (Option<MapId>, usize, u32, u32),
    snap: bool,
    pub leaf_t: f32,
    pub hide_player: bool,
    /// Something on screen moved during the last frame.
    pub busy: bool,
    /// Only others are moving: half the frame rate is plenty.
    pub stir: bool,
}

impl Default for View {
    fn default() -> Self {
        View {
            cam: (0.0, 0.0),
            bits: vec![],
            nums: vec![],
            shake: 0.0,
            flash: 0.0,
            emotes: vec![],
            ground: Img::new(16, 16),
            ground_id: 0,
            wet: vec![],
            seed: 1,
            ground_key: (None, 9, 0, 0),
            snap: true,
            leaf_t: 0.0,
            hide_player: false,
            busy: false,
            stir: false,
        }
    }
}

struct Dc<'a> {
    a: &'a mut Atlas,
    items: Vec<(i32, Quad)>,
    lights: Vec<Light>,
    cx: i32,
    cy: i32,
    w: i32,
    h: i32,
    sun: Sun,
}

impl Dc<'_> {
    fn seen(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        x + w > self.cx && y + h > self.cy && x < self.cx + self.w && y < self.cy + self.h
    }
    fn get(&mut self, tag: &str, n: &[u32], f: impl FnOnce() -> Img) -> Sp {
        self.a.get(key(tag, n), f)
    }
    /// World-space quad with an explicit sort line.
    fn push(&mut self, z: i32, q: Quad) {
        self.items.push((z, Quad { x: q.x - self.cx as i16, y: q.y - self.cy as i16, ..q }))
    }
    /// Standing on a tile footprint: bottom-centre anchored.
    fn stand(&mut self, s: Sp, tx: i32, ty: i32, w: i32, h: i32, z: i32, tint: u32) {
        let x = tx * 16 + w * 8 - s.w as i32 / 2;
        let y = (ty + h) * 16 - s.h as i32;
        if z > -20000 {
            self.cast(s, x, y + s.h as i32 - 1, false)
        }
        if self.seen(x, y, s.w as i32, s.h as i32) {
            self.push(z, quad(s, x, y).tint(tint))
        }
    }
}

impl View {
    pub fn reset(&mut self) {
        self.snap = true;
        self.bits.clear();
        self.nums.clear()
    }
    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }
    /// Camera centre for a map, clamped so that small rooms sit in the middle.
    fn aim(&self, w: &World, vw: i32, vh: i32) -> (f32, f32) {
        let m = w.map(w.p.map);
        let (mw, mh) = (m.w as f32 * 16.0, m.h as f32 * 16.0);
        let f = |p: f32, v: f32, s: f32| if s <= v { s / 2.0 } else { p.clamp(v / 2.0, s - v / 2.0) };
        let (mut px, mut py) = (w.p.x, w.p.y - 12.0);
        if let Some(s) = &w.scene {
            if let Some(a) = s.line.as_ref().and_then(|l| l.who.as_ref()).and_then(|id| s.actors.iter().find(|a| &a.id == id)) {
                px = (px + a.x) / 2.0;
                py = (py + a.y - 12.0) / 2.0
            }
        }
        if let Some((x, y)) = w.scene.as_ref().and_then(|s| s.look) {
            (px, py) = (x, y - 12.0)
        }
        (f(px, vw as f32, mw), f(py, vh as f32, mh))
    }
    fn bake(&mut self, w: &World) {
        let id = w.p.map;
        let m = w.map(id);
        let k = (
            Some(id),
            if id.outdoor() { w.season() } else { 0 },
            w.mine.as_ref().map_or(0, |m| m.floor),
            w.day * (id == MapId::Mine) as u32,
        );
        if k == self.ground_key {
            return;
        }
        self.ground_key = k;
        self.ground = art::terrain::bake(m, k.1);
        // unique for the life of the program: a new View must never look like an old one to the renderer
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        self.ground_id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let lava = m.g.contains(&G::Lava);
        self.wet = (0..m.w * m.h)
            .map(|i| {
                let (x, y) = (i % m.w * 16, i / m.w * 16);
                if (y..y + 16).any(|y| (x..x + 16).any(|x| self.ground.px[(y * self.ground.w + x) as usize] >> 24 != 255)) {
                    1 + lava as u8
                } else {
                    0
                }
            })
            .collect();
    }
    pub fn world_to_screen(&self, f: &Frame, x: f32, y: f32) -> (i32, i32) {
        ((x - self.cam.0.round()) as i32 + f.w / 2, (y - self.cam.1.round()) as i32 + f.h / 2)
    }
    pub fn screen_to_world(&self, f: &Frame, x: i32, y: i32) -> (f32, f32) {
        (x as f32 - (f.w / 2) as f32 + self.cam.0.round(), y as f32 - (f.h / 2) as f32 + self.cam.1.round())
    }
    /// Draw everything. `t` is the quantised animation clock, `target` the tile under the cursor.
    pub fn draw(&mut self, w: &World, atlas: &mut Atlas, f: &mut Frame, t: f32, dt: f32, target: Option<((i32, i32), bool)>) {
        self.bake(w);
        let to = self.aim(w, f.w, f.h);
        let d = ((to.0 - self.cam.0).powi(2) + (to.1 - self.cam.1).powi(2)).sqrt();
        let pan = w.scene.as_ref().is_some_and(|s| s.look.is_some());
        if self.snap || d > 260.0 && !pan {
            self.cam = to;
            self.snap = false
        } else if d > 0.4 {
            let k = 1.0 - (-dt * if pan { 2.2 } else { 9.0 }).exp();
            self.cam.0 += (to.0 - self.cam.0) * k;
            self.cam.1 += (to.1 - self.cam.1) * k;
            self.busy = true;
        }
        let ticks = (t * 8.0) as u32;
        let shake = if self.shake > 0.0 { ((ticks % 2) as i32 * 2 - 1) * (self.shake * 3.0).ceil() as i32 } else { 0 };
        let (cx, cy) = (self.cam.0.round() as i32 - f.w / 2 + shake, self.cam.1.round() as i32 - f.h / 2);
        let id = w.p.map;
        let m = w.map(id);
        let out = id.outdoor();
        let season = if out { w.season() } else { 0 };
        let night = w.scene.as_ref().is_some_and(|s| s.night);
        let hour = if night { 23.5 } else { w.scene.as_ref().and_then(|s| s.hour).unwrap_or(w.hour()) };
        let (up, down) = w.sun();
        let dusk = hour > down - 0.9 || hour < up + 0.5;
        let lit = dusk || w.raining();
        let mut c = Dc {
            a: atlas,
            items: Vec::with_capacity(600),
            lights: vec![],
            cx,
            cy,
            w: f.w,
            h: f.h,
            sun: if out && !night { Sun::at(hour, w.sky(), w.sun()) } else { Sun::default() },
        };

        // ---- liquid under the baked ground ----
        let (x0, y0) = (cx.div_euclid(16).max(0), cy.div_euclid(16).max(0));
        let (x1, y1) = (((cx + f.w) / 16).min(m.w - 1), ((cy + f.h) / 16).min(m.h - 1));
        let wf = (t * 5.0) as u32 % 8;
        for y in y0..=y1 {
            for x in x0..=x1 {
                // shorelines wander off the grid, so the bake says where water shows
                let g = match self.wet[(y * m.w + x) as usize] {
                    0 => continue,
                    1 => G::Water,
                    _ => G::Lava,
                };
                let kind = if g == G::Lava {
                    3
                } else if id == MapId::Mine {
                    2
                } else if id == MapId::Beach || id == MapId::Town && x > 80 {
                    1
                } else if season == 3 {
                    4
                } else {
                    0
                };
                let s = c.get("liq", &[kind, wf], || art::terrain::liquid(kind as u8, wf as u8));
                let s = Sp { x: s.x + (x % 2) as i16 * 16, y: s.y + (y % 2) as i16 * 16, w: 16, h: 16 };
                f.world.push(quad(s, x * 16 - cx, y * 16 - cy));
                if g == G::Lava && (x + y) % 3 == 0 {
                    c.light(x * 16 + 8, y * 16 + 8, 40, 0xff7030, 120)
                }
            }
        }
        for s in &w.shadows {
            let (sx, sy) = (s.x as i32, s.y as i32);
            if !c.seen(sx - 12, sy - 12, 24, 24) {
                continue;
            }
            let a = ((s.a.rem_euclid(TAU) / TAU * 16.0).round() as u32) % 16;
            let wag = (t * 5.0 + s.x) as u32 % 2;
            let sp = c.get("fshadow", &[s.size as u32, a, wag], || fish_shadow(s.size, a, wag));
            f.world.push(quad(sp, sx - 12 - cx, sy - 12 - cy));
        }
        f.world.push(
            Quad {
                sx: cx.max(0) as i16,
                sy: cy.max(0) as i16,
                sw: f.w.min(self.ground.w - cx.max(0)).max(0) as i16,
                sh: f.h.min(self.ground.h - cy.max(0)).max(0) as i16,
                x: (-cx).max(0) as i16,
                y: (-cy).max(0) as i16,
                w: f.w.min(self.ground.w - cx.max(0)).max(0) as i16,
                h: f.h.min(self.ground.h - cy.max(0)).max(0) as i16,
                tint: 0xffff_ffff,
                flags: 0,
            }
            .ground(),
        );

        // ---- farm soil and crops ----
        if id == MapId::Farm {
            let has = |x: i32, y: i32| w.soil.contains_key(&(x, y));
            for (&(x, y), s) in &w.soil {
                if !c.seen(x * 16 - 16, y * 16 - 32, 48, 64) {
                    continue;
                }
                let mask = has(x, y - 1) as u32
                    | (has(x + 1, y) as u32) << 1
                    | (has(x, y + 1) as u32) << 2
                    | (has(x - 1, y) as u32) << 3;
                let sp = c.get("soil", &[mask, s.water as u32, s.fert.is_some() as u32], || {
                    art::props::soil(mask as u8, s.water, s.fert.is_some())
                });
                c.push(-31000, quad(sp, x * 16, y * 16));
                if let Some(cr) = &s.crop {
                    let d = cr.def();
                    let stage = if cr.regrowing { d.stages.len() - 1 } else { cr.stage as usize };
                    let look = hash(x, y, 41) % art::crops::LOOKS;
                    let sp = c.get("crop", &[cr.item.0 as u32, stage as u32, cr.ripe() as u32, cr.dead as u32, look], || {
                        art::crops::crop(&d.form, d.item.key(), stage, d.stages.len(), cr.ripe(), cr.dead, d.a, d.b, look)
                    });
                    let near = (w.p.x - x as f32 * 16.0 - 8.0).abs() < 10.0
                        && (w.p.y - y as f32 * 16.0 - 10.0).abs() < 8.0
                        && w.p.moving;
                    let sway = if near {
                        (ticks % 2) as i32 * 2 - 1
                    } else if stage > 1 && (ticks / 6 + x as u32) % 5 == 0 {
                        1
                    } else {
                        0
                    };
                    c.push(y * 16 + 13, quad(sp, x * 16 - 2 + sway, y * 16 + 14 - 32));
                }
            }
        }
        self.props(w, &mut c, season, lit, dusk, t);
        self.objects(w, &mut c, season, lit, t);
        self.people(w, &mut c, t);
        if let Some(s) = &w.scene {
            self.staging(w, s, &mut c, season, t)
        }
        if let Some(mine) = &w.mine {
            if id == MapId::Mine {
                self.monsters(mine, &mut c, t)
            }
        }
        self.critters(w, &mut c, t, season, dusk);

        // ---- target marker ----
        if let Some(((tx, ty), good)) = target {
            let sp = c.get("target", &[good as u32], || {
                let mut im = Img::new(16, 16);
                let k = if good { 0xe0fff0b0 } else { 0x80ffffff };
                for (x, y, a, b) in [(0, 0, 1, 1), (15, 0, -1, 1), (0, 15, 1, -1), (15, 15, -1, -1)] {
                    for i in 0..5 {
                        im.set(x + a * i, y, k);
                        im.set(x, y + b * i, k)
                    }
                }
                im
            });
            c.push(-29000, quad(sp, tx * 16, ty * 16));
            // which tiles this sprinkler would reach, or the one already standing there does
            let held = w.p.held().filter(|_| id == MapId::Farm).map(|s| s.id.key()).filter(|k| k.starts_with("sprinkler"));
            let there = match w.obj(id, tx, ty) {
                Some(Obj::Machine { id, .. }) if id.key().starts_with("sprinkler") => Some(id.key()),
                _ => None,
            };
            if let Some(k) = there.or(held) {
                let sp = c.get("reach", &[], || {
                    let mut im = Img::new(16, 16);
                    for i in 1..15 {
                        for j in 1..15 {
                            let edge = i == 1 || j == 1 || i == 14 || j == 14;
                            im.set(i, j, if edge { 0x90f0e0b8 } else { 0x40e8d098 })
                        }
                    }
                    im
                });
                for (x, y) in sim::farm::sprinkled(k, (tx, ty)) {
                    c.push(-29500, quad(sp, x * 16, y * 16))
                }
            }
        }
        // ---- fishing ----
        if let Some(fi) = &w.fishing {
            self.fishing(w, fi, &mut c, t)
        }
        // ---- specks ----
        for b in &self.bits {
            if b.t < 0.0 {
                continue;
            }
            let k = b.t / b.life;
            let (x, y) = (b.x as i32, (b.y - b.z) as i32);
            match b.kind {
                2 => {
                    let n = (k * 4.0) as u32;
                    let sp = c.get("ripple", &[n], || {
                        let mut im = Img::new(26, 14);
                        let r = 4.0 + n as f32 * 2.6;
                        for i in 0..60 {
                            let a = i as f32 * 0.105;
                            im.set((13.0 + a.cos() * r) as i32, (7.0 + a.sin() * r * 0.45) as i32, 0xa0ffffff)
                        }
                        im
                    });
                    c.push(-28000, quad(sp, x - 13, y - 9))
                }
                3 => {
                    let sp = c.get("fxheart", &[], || {
                        let mut im = Img::new(9, 8);
                        art::chars::heart(&mut im, 1, 1, 0xf05068);
                        im
                    });
                    c.push(20000, quad(sp, x - 4, y))
                }
                5 => {
                    let n = (k * 4.0) as u32;
                    let sp = c.get("smoke", &[n], || {
                        let mut im = Img::new(12, 12);
                        im.ell(6.0, 6.0, 2.0 + n as f32, 1.8 + n as f32 * 0.9, (0xb0 - n * 0x24) << 24 | 0xf0ecf4);
                        im
                    });
                    c.push(20000, quad(sp, x - 6, y - 6))
                }
                _ => {
                    let w = c.a.white;
                    let s = if k > 0.7 { (b.size - 1).max(1) } else { b.size };
                    let z = b.y as i32 + 12;
                    c.push(z, quad(w, x, y).size(s, s).flat(rgb(b.col)))
                }
            }
        }
        c.items.sort_by_key(|i| i.0);
        f.world.extend(c.items.iter().map(|i| i.1));

        // ---- weather ----
        if out && (!night || w.scene.as_ref().is_some_and(|s| s.sky.is_some())) {
            let wt = (t * 15.0).floor() as i32;
            let white = c.a.white;
            match w.sky() {
                Weather::Rain | Weather::Storm => {
                    let n = if w.sky() == Weather::Storm { 150 } else { 90 };
                    for i in 0..n {
                        let sp = 15 + (hash(i, 0, 7) % 6) as i32;
                        let x = ((hash(i, 1, 7) % 2000) as i32 - wt * sp / 3 - cx).rem_euclid(f.w + 40) - 20;
                        let y = ((hash(i, 2, 7) % 2000) as i32 + wt * sp - cy).rem_euclid(f.h + 40) - 20;
                        for k in 0..3 {
                            f.world.push(quad(white, x - k, y + k * 3).size(1, 3).flat(0x70c8e0ff))
                        }
                    }
                    for i in 0..n / 3 {
                        let k = wt / 3;
                        let x = (hash(i, k, 9) % f.w as u32) as i32;
                        let y = (hash(i, k, 10) % f.h as u32) as i32;
                        let e = wt % 3;
                        f.world.push(quad(white, x - e, y).size(1 + e * 2, 1).flat(0x60e0f0ff))
                    }
                }
                Weather::Snow => {
                    for i in 0..110 {
                        let sp = 1 + (hash(i, 0, 7) % 3) as i32;
                        let x = ((hash(i, 1, 7) % 2000) as i32 - wt / 2 + ((wt + i * 7) as f32 / 9.0).sin().round() as i32 * 2
                            - cx)
                            .rem_euclid(f.w + 8)
                            - 4;
                        let y = ((hash(i, 2, 7) % 2000) as i32 + wt * sp - cy).rem_euclid(f.h + 8) - 4;
                        let s = 1 + (sp == 3) as i32;
                        f.world.push(quad(white, x, y).size(s, s).flat(0xe0ffffff));
                    }
                }
                _ => {}
            }
            let petals =
                w.scene.as_ref().is_some_and(|s| s.petals) || w.fest.as_ref().is_some_and(|x| DATA.fests[x.def].id == "blossom");
            let n = if petals {
                70
            } else if w.sky() == Weather::Wind {
                40
            } else if season == 2 {
                8
            } else if season == 0 && w.sky() == Weather::Sun {
                6
            } else {
                0
            };
            let cols: [u32; 3] = if petals || season == 0 {
                [0xffc0d8, 0xffe0ec, 0xf8a0c0]
            } else if season == 2 {
                [0xe88038, 0xc84830, 0xf0b840]
            } else {
                [0x88c858, 0x68a840, 0xb0e078]
            };
            for i in 0..n {
                let sp = if w.sky() == Weather::Wind { 5 } else { 1 } + (hash(i, 0, 5) % 2) as i32;
                let x = ((hash(i, 1, 5) % 2000) as i32 + wt * sp - cx).rem_euclid(f.w + 8) - 4;
                let y = ((hash(i, 2, 5) % 2000) as i32 + wt * 2 / 3 + ((wt + i * 11) as f32 / 7.0).sin() as i32 * 3 - cy)
                    .rem_euclid(f.h + 8)
                    - 4;
                let flip = (wt / 3 + i) % 2;
                f.world.push(quad(white, x, y).size(2 + flip, 2 - flip).flat(rgb(cols[i as usize % 3])));
            }
        }

        // ---- light ----
        let amb = if night {
            0x5058a0
        } else if out {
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
        let amb = if w.scene.as_ref().is_some_and(|s| s.past) {
            if night {
                0x8a7a68
            } else {
                0xe0c498
            }
        } else {
            amb
        };
        f.ambient = amb & 0xffffff;
        let bright = (amb >> 16 & 255) + (amb >> 8 & 255) + (amb & 255);
        if bright < 640 {
            let (px, py) = (w.p.x as i32, w.p.y as i32 - 12);
            if id == MapId::Mine {
                c.light(px, py, 118, 0xffd8a0, 190)
            } else if bright < 480 {
                c.light(px, py, 54, 0xffd8a0, 90)
            }
        }
        if bright < 700 || id == MapId::Mine {
            f.lights = std::mem::take(&mut c.lights)
        }
        if self.flash > 0.0 {
            let wh = c.a.white;
            f.ui.push(quad(wh, 0, 0).size(f.w, f.h).flat(((self.flash.min(1.0) * 220.0) as u32) << 24 | 0xfff8e8))
        }
        let nums = self.nums.clone();
        for n in &nums {
            let (sx, sy) = self.world_to_screen(f, n.x, n.y - 14.0 - n.t * 26.0);
            let wd = art::font::text_w(&n.text);
            let mut x = sx - wd / 2;
            for ch in n.text.chars() {
                if let Some(g) = art::font::GLYPHS.get(&ch) {
                    let sp = c.a.get(key("g", &[ch as u32]), || g.clone());
                    for (dx, dy) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                        f.ui.push(quad(sp, x + dx, sy + dy).flat(0xff201028))
                    }
                    f.ui.push(quad(sp, x, sy).flat(rgb(n.col)))
                }
                x += art::font::char_w(ch)
            }
        }
    }
}
