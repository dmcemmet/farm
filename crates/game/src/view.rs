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
        let dark = 92.0 * ((h - up) / 1.2).min((down - h) / 1.4).clamp(0.0, 1.0);
        Sun { lean: a * 1.45 * long, len: (0.3 + 0.26 * a * a) * long, dark: dark as u32 }
    }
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
    /// The shadow a sprite throws on the ground from its foot at `y`.
    fn cast(&mut self, s: Sp, x: i32, y: i32, flip: bool) {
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
    fn contact(&mut self, tx: i32, ty: i32, w: i32, h: i32) {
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
    fn light(&mut self, x: i32, y: i32, r: i32, color: u32, power: i32) {
        let (x, y) = (x - self.cx, y - self.cy);
        if x + r < 0 || y + r < 0 || x - r > self.w || y - r > self.h {
            return;
        }
        self.lights.push(Light { x: x as i16, y: y as i16, r: r as i16, power: power as i16, color });
    }
    fn shadow(&mut self, x: i32, y: i32, w: i32) {
        let s = self.get("shadow", &[w as u32], || {
            let mut im = Img::new(w, w / 2);
            im.ell(w as f32 / 2.0 - 0.5, w as f32 / 4.0 - 0.5, w as f32 / 2.0, w as f32 / 4.0, 0x50201030);
            im
        });
        self.push(-30000, quad(s, x - w / 2, y - w / 4));
    }
}

fn hash_look(l: &Look) -> u32 {
    let k = key(&format!("{l:?}"), &[]);
    (k ^ k >> 32) as u32
}
fn wall_prop(k: &str) -> bool {
    art::room::hung(k)
        || matches!(k, "window" | "painting" | "wallshelf" | "cavelight" | "mineexit" | "bottles" | "dartboard" | "bigfish")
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
        _ => 0xffffff,
    };
    let f = |k: u32| ((c >> k & 255) * (m >> k & 255) / 255) << k;
    f(16) | f(8) | f(0)
}

pub fn look_of(w: &World, id: &str) -> Look {
    if id == "player" {
        return w.p.avatar.look();
    }
    sim::data::npc_ix(id)
        .map(|i| w.look(i))
        .or_else(|| sim::event::stranger(id).map(|s| sim::data::parse_look(s.2)))
        .unwrap_or_else(|| w.p.avatar.look())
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

    /// React to a particle event from the simulation.
    pub fn fx(&mut self, kind: &str, x: f32, y: f32, season: usize) {
        let (n, cols, sp, up, g, life, size): (i32, &[u32], f32, f32, f32, f32, i32) = match kind {
            "splash" => (10, &[0xffffff, 0xb8ecff, 0x68b8f0], 46.0, 90.0, 300.0, 0.5, 2),
            "ripple" => {
                self.bits.push(Bit {
                    x,
                    y,
                    z: 0.0,
                    vx: 0.0,
                    vy: 0.0,
                    vz: 0.0,
                    t: 0.0,
                    life: 0.7,
                    col: 0xffffff,
                    size: 1,
                    kind: 2,
                });
                return;
            }
            "dust" => (6, &[0xe8d8b8, 0xc8b090], 30.0, 20.0, 40.0, 0.35, 2),
            "dirt" => (8, &[0x8a5c3c, 0xb8845c, 0x6a4430], 34.0, 80.0, 320.0, 0.45, 2),
            "water" => (7, &[0x88d0ff, 0xd8f4ff, 0x58a8e8], 22.0, 40.0, 260.0, 0.4, 1),
            "leaf" => (8, &[0x68b848, 0x98d868, 0x4a9040], 40.0, 60.0, 180.0, 0.6, 2),
            "wood" => (8, &[0xd8a868, 0x9a6c44, 0xf0d098], 48.0, 80.0, 320.0, 0.5, 2),
            "rock" => (9, &[0xb8b8c8, 0x80808e, 0xe0e0ec], 52.0, 90.0, 340.0, 0.5, 2),
            "treehit" | "treefall" => {
                let c = rgb(art::props::leaf_col(0, season));
                for _ in 0..if kind == "treehit" { 6 } else { 26 } {
                    let (a, b, d) = (self.rnd(), self.rnd(), self.rnd());
                    self.bits.push(Bit {
                        x: x + a * 44.0 - 22.0,
                        y: y + 4.0,
                        z: 20.0 + b * 38.0,
                        vx: d * 20.0 - 10.0,
                        vy: 0.0,
                        vz: -14.0 - a * 14.0,
                        t: 0.0,
                        life: 1.3,
                        col: tone(c, d * 2.0 - 1.0),
                        size: 2,
                        kind: 1,
                    })
                }
                return;
            }
            "sparkle" => (9, &[0xfff8c0, 0xffffff, 0xffd860], 26.0, 34.0, -10.0, 0.7, 1),
            "magic" => (22, &[0xc8a8ff, 0xffffff, 0x88e8ff, 0xffe8a0], 60.0, 50.0, -20.0, 0.9, 2),
            "heart" => {
                for i in 0..3 {
                    let a = self.rnd();
                    self.bits.push(Bit {
                        x: x - 8.0 + i as f32 * 8.0,
                        y,
                        z: 14.0,
                        vx: a * 8.0 - 4.0,
                        vy: 0.0,
                        vz: 20.0,
                        t: i as f32 * -0.12,
                        life: 1.0,
                        col: 0xf05068,
                        size: 1,
                        kind: 3,
                    })
                }
                return;
            }
            _ => (12, &[0xffffff, 0xd8d0e8, 0xa8a0c0], 42.0, 24.0, -8.0, 0.5, 3),
        };
        for _ in 0..n {
            let (a, b, c, d) = (self.rnd() * TAU, self.rnd(), self.rnd(), self.rnd());
            self.bits.push(Bit {
                x,
                y,
                z: 4.0,
                vx: a.cos() * sp * b,
                vy: a.sin() * sp * b * 0.5,
                vz: up * (0.5 + c * 0.5),
                t: 0.0,
                life: life * (0.7 + d * 0.5),
                col: cols[(c * 97.0) as usize % cols.len()],
                size,
                kind: 0,
            });
            if let Some(q) = self.bits.last_mut() {
                if g < 0.0 {
                    q.kind = 4
                }
            }
        }
    }

    pub fn tick(&mut self, dt: f32, w: &World) {
        self.stir = false;
        self.busy = !self.bits.is_empty() || !self.nums.is_empty() || self.shake > 0.0 || self.flash > 0.0;
        for b in &mut self.bits {
            b.t += dt;
            if b.t < 0.0 {
                continue;
            }
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.z += b.vz * dt;
            if b.kind == 0 {
                b.vz -= 300.0 * dt;
                if b.z < 0.0 {
                    b.z = 0.0;
                    b.vz *= -0.3;
                    b.vx *= 0.5
                }
            }
            if b.kind == 1 {
                b.x += (b.t * 7.0 + b.z).sin() * 14.0 * dt;
                if b.z < 0.0 {
                    b.z = 0.0;
                    b.vz = 0.0
                }
            }
        }
        self.bits.retain(|b| b.t < b.life);
        for n in &mut self.nums {
            n.t += dt
        }
        self.nums.retain(|n| n.t < 0.8);
        for e in &mut self.emotes {
            e.2 -= dt
        }
        self.emotes.retain(|e| e.2 > 0.0);
        self.shake = (self.shake - dt * 2.0).max(0.0);
        self.flash = (self.flash - dt * 2.0).max(0.0);
        let m = w.map(w.p.map);
        // chimney smoke and drifting leaves
        self.leaf_t -= dt;
        if self.leaf_t <= 0.0 && w.p.map.outdoor() {
            self.leaf_t = 0.55;
            for p in &m.props {
                if w.prop_stage(w.p.map, &p.kind) != sim::works::Stage::Done {
                    continue;
                }
                if let Some((cx, cy)) = art::build::chimney_at(&p.kind) {
                    let Some(hh) = art::build::height(&p.kind) else { continue };
                    let (x, y) = ((p.x * 16 - 8 + cx) as f32, ((p.y + p.h) * 16 - hh + cy) as f32);
                    if (x - self.cam.0).abs() < 300.0 && (y - self.cam.1).abs() < 200.0 && (w.season() != 1 || w.hour() > 17.0) {
                        let r = self.rnd();
                        self.bits.push(Bit {
                            x,
                            y,
                            z: 0.0,
                            vx: 5.0 + r * 4.0,
                            vy: -13.0,
                            vz: 0.0,
                            t: 0.0,
                            life: 2.4,
                            col: 0xe8e4ec,
                            size: 3,
                            kind: 5,
                        })
                    }
                }
            }
        }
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

    fn props(&mut self, w: &World, c: &mut Dc, season: usize, lit: bool, dusk: bool, t: f32) {
        let id = w.p.map;
        if id == MapId::Town {
            if let Some(s) = w.current_work() {
                let (x, y) = s.sign;
                let sp = c.get("notice", &[], art::ruin::notice);
                c.shadow(x * 16 + 8, y * 16 + 13, 14);
                c.push(y * 16 + 12, quad(sp, x * 16 - 3, y * 16 - 17))
            }
        }
        let m = w.map(id);
        let fr = (t * 5.0) as u32 % 4;
        let slow = (t * 1.6) as u32 % 8;
        for p in &m.props {
            if p.kind == "plaza" {
                let sp = c.get("plaza", &[season as u32], || art::props::prop("plaza", 0, season, 0, false, ""));
                c.stand(sp, p.x, p.y, p.w, p.h, -31000, 0xffff_ffff);
                continue;
            }
            if !c.seen(p.x * 16 - 40, (p.y + p.h) * 16 - 250, p.w * 16 + 80, 260) {
                continue;
            }
            let z = (p.y + p.h) * 16 - if p.h > 1 { 2 } else { 4 };
            let k = p.kind.as_str();
            if p.soft()
                && (w.obj(id, p.x, p.y).is_some()
                    || id == MapId::Farm && (w.soil.contains_key(&(p.x, p.y)) || w.tile_blocked(id, p.x, p.y, false)))
            {
                continue;
            }
            match k {
                "oaktree" | "birchtree" | "mapletree" | "bigtree" | "pinetree" | "ancienttree" => {
                    let kind = match k {
                        "pinetree" => 1,
                        "oaktree" => 0,
                        "birchtree" => 2,
                        "mapletree" => 3,
                        _ => sim::farm::wild_tree(m, p.x, p.y, p.var),
                    };
                    self.tree(w, c, p.x + (p.w - 1) / 2, p.y + p.h - 1, kind, 0, season, slow);
                    continue;
                }
                "pasture_animal" => {
                    let kinds = ["cow", "sheep", "goat", "alpaca"];
                    let kd = kinds[p.var as usize % 4];
                    let f = if (slow + p.var) % 8 < 4 { 4 } else { 0 };
                    let left = p.var % 2 == 0;
                    let s =
                        c.get("animal", &[p.var % 4, 0, 0, 2, f], || art::critters::animal(kd, 0, false, Dir::Right, f as u8));
                    let (x, y) = (p.x * 16 + 8, p.y * 16 + 14);
                    c.shadow(x, y, 20);
                    c.push(z, quad(s, x - 16, y - 26).flip(left));
                    continue;
                }
                _ => {}
            }
            let var = match k {
                "farmhouse" => w.p.house as u32,
                "table" => (p.w * 100 + p.h) as u32 + if id == MapId::Inn && p.var == 1 { 0 } else { p.var % 4 * 10000 },
                "counter" | "doorway" => p.w as u32,
                "hearth" => (p.y > 1) as u32,
                "lantern_tower" => w.flag("lantern_lit") as u32,
                "mine_gate" => w.flag("mine_open") as u32,
                "flame_shrine" => ["flame_root", "flame_tide", "flame_ember", "flame_frost"]
                    .iter()
                    .enumerate()
                    .map(|(i, f)| (w.flag(f) as u32) << i)
                    .sum(),
                "case" => {
                    if (w.museum.len() as u32) > p.var % 24 {
                        1 + p.var % 5
                    } else {
                        0
                    }
                }
                "trough" => (w.hay > 0) as u32,
                "flowerbed" => p.w as u32 * 1000 + p.var % 7,
                "cavelight" => m.biome,
                "hedge" | "chair" | "armchair" => p.var,
                "bench" => 1,
                _ => p.var % 12,
            };
            let kh = key(k, &[]) as u32;
            // what has not been mended yet
            let stage = w.prop_stage(id, k) as u8;
            if k == "bandstand" {
                let on = lit && stage == 2;
                let sp = c.get("band", &[stage as u32, season as u32, on as u32], || art::ruin::bandstand(stage, season, on));
                c.stand(sp, p.x, p.y, p.w, p.h, if stage == 0 { -26000 } else { z }, 0xffff_ffff);
                if on {
                    let (x, y) = (p.x * 16 + 40, (p.y + p.h) * 16);
                    for dx in [-17, 19] {
                        c.light(x + dx, y - 51, 58, 0xffc870, 200)
                    }
                }
                continue;
            }
            if stage < 2 && k == "fountain" {
                let sp = c.get("dry", &[stage as u32], || art::ruin::dry(stage));
                c.stand(sp, p.x, p.y, p.w, p.h, z, 0xffff_ffff);
                continue;
            }
            if id == MapId::Farm
                && matches!(k, "flowerbed" | "planter" | "hydrangea")
                && (30..52).contains(&p.x)
                && (12..24).contains(&p.y)
                && w.stage("roof") != sim::works::Stage::Done
            {
                let sp = c.get("withered", &[kh, var, season as u32], || art::ruin::withered(k, var, season));
                c.stand(sp, p.x, p.y, p.w, p.h, z, 0xffff_ffff);
                continue;
            }
            if stage < 2 && matches!(k, "window" | "hearth") {
                let sp = c.get("shabby", &[kh, stage as u32, p.x as u32], || {
                    if k == "window" {
                        art::ruin::boarded(stage, p.x as u32 / 3)
                    } else {
                        art::ruin::cold_hearth(stage)
                    }
                });
                c.stand(sp, p.x, p.y, p.w, p.h, if k == "window" { (p.y + 1) * 16 - 20 } else { z }, 0xffff_ffff);
                continue;
            }
            if stage < 2 && art::build::height(k).is_some() {
                self.unmended(w, c, id, k, var, (p.x, p.y, p.w, p.h), season, lit, dusk);
                continue;
            }
            let lit = lit && stage == 2; // broken lamps stay dark
            if let Some(h) = art::build::height(k) {
                let on = lit && k != "coop" && k != "barn";
                let sp =
                    c.get("bld", &[kh, var, season as u32, on as u32], || art::build::building(k, var, season, on).unwrap().0);
                c.stand(sp, p.x, p.y, p.w, p.h, z, 0xffff_ffff);
                if on {
                    let lights = c.a_lights(k, var, season);
                    let (ox, oy) = (p.x * 16 - 8, (p.y + p.h) * 16 - h);
                    for (lx, ly) in lights {
                        c.light(ox + lx, oy + ly, 30, 0xffc060, if dusk { 150 } else { 50 })
                    }
                }
                continue;
            }
            if k == "board_chest" && w.rank() <= w.rank_claimed && p.var % 2 > 5 {
                continue;
            }
            let anim = matches!(
                k,
                "hearth"
                    | "forge"
                    | "cauldron"
                    | "flame_shrine"
                    | "searock"
                    | "lantern_tower"
                    | "boat"
                    | "rowboat"
                    | "ship"
                    | "fountain"
                    | "laundry"
                    | "campfire"
                    | "inncat"
            );
            let fr = if k == "inncat" { slow / 2 } else { fr };
            // things that only move indoors move a little better
            let fr = if anim { fr % 2 } else { 0 };
            let fr = match k {
                "hearth" | "bigforge" | "breadoven" | "bellows" | "cauldron" => (t * 6.0) as u32 % 4,
                "wallclock" | "gclock" => (t * 2.0) as u32 % 4,
                "stove" | "candles" | "frogtank" | "quench" => slow % 4,
                "spinwheel" => 0,
                _ => fr,
            };
            let plit = lit && matches!(k, "lamppost" | "window" | "lamp" | "lantern_tower" | "stall")
                || matches!(k, "lamp")
                || lit && k == "campfire"
                || k == "buffet" && w.inn_party()
                || k == "table" && id == MapId::Inn && p.var == 1;
            let st = key(&m.style, &[]) as u32;
            let sp = c.get("prop", &[kh, var, season as u32, fr, plit as u32, st], || {
                art::props::prop(k, var, season, fr as u8, plit, &m.style)
            });
            let bob = if matches!(k, "boat" | "rowboat" | "ship" | "lilypad") { (slow / 2 % 2) as i32 } else { 0 };
            let z = match k {
                "chair" | "armchair" => p.y * 16 + 2,
                "lilypad" | "rail" if k == "lilypad" => -27000,
                "stairs" | "mushring" | "mat" | "sill" => -26000,
                "rocker" => p.y * 16 + 2,
                "logs" | "basket" => p.y * 16 + 6,
                _ if wall_prop(k) => (p.y + 1) * 16 - 20,
                _ => z,
            };
            // a mirrored chair on the far side of a table faces it
            // you can see yourself through the tower when you walk behind it
            let behind = k == "lantern_tower"
                && w.scene.is_none()
                && (w.p.x - (p.x * 16 + p.w * 8) as f32).abs() < 36.0
                && w.p.y < (p.y * 16 + 8) as f32
                && w.p.y > (p.y * 16 - 170) as f32;
            c.stand(sp, p.x, p.y, p.w, p.h, z, if behind { 0x90ff_ffff } else { 0xffff_ffff });
            if !id.outdoor() && z > -20000 && !wall_prop(k) && k != "doorway" {
                c.contact(p.x, p.y, p.w, p.h)
            }
            if k == "window" && !id.outdoor() && !lit && !w.raining() {
                // the sun comes in, and crosses the floor while the day goes by
                let hour = w.hour();
                let s = Sun::at(hour, w.sky(), w.sun());
                if s.dark > 20 {
                    let len = 18 + (s.len * 30.0) as i32;
                    let n = (s.lean * 16.0) as i32;
                    let sp = c.get("sunbeam", &[], || {
                        let mut im = Img::new(14, 24);
                        for y in 0..24 {
                            for x in 0..14 {
                                if x != 6 && x != 7 && y != 11 && y != 12 {
                                    im.set(x, y, 0xff000000 | 0xffffff)
                                }
                            }
                        }
                        im
                    });
                    c.push(
                        -27000,
                        quad(sp, p.x * 16 + 1 - n, (p.y + 1) * 16)
                            .size(14, len)
                            .flat(
                                (s.dark * 3 / 4) << 24
                                    | if hour < 9.0 {
                                        0xffe0a8
                                    } else if hour > 16.0 {
                                        0xffc888
                                    } else {
                                        0xfff4d0
                                    },
                            )
                            .lean(n),
                    )
                }
            }
            if let Some(q) = c.items.last_mut() {
                q.1.y += bob as i16
            }
            if matches!(k, "tallgrass" | "beachgrass" | "fern" | "wildflowers") {
                // brushing through it, and the odd breeze
                let near = (w.p.x - p.x as f32 * 16.0 - 8.0).abs() < 13.0
                    && (w.p.y - p.y as f32 * 16.0 - 12.0).abs() < 9.0
                    && w.p.moving;
                let puff = (slow + (p.x * 2 + p.y) as u32 / 3) % 8 < if w.sky() == Weather::Wind { 4 } else { 1 };
                if let Some(q) = c.items.last_mut() {
                    q.1.x += if near { (t * 8.0) as i16 % 2 * 2 - 1 } else { puff as i16 };
                    if p.var % 2 == 0 {
                        q.1.flags |= 2
                    }
                }
            }
            if matches!(k, "bush" | "hydrangea" | "rocks" | "log" | "driftwood") && p.var % 2 == 0 {
                if let Some(q) = c.items.last_mut() {
                    q.1.flags |= 2
                }
            }
            let (x, y) = (p.x * 16 + p.w * 8, (p.y + p.h) * 16);
            match k {
                "lamppost" if lit => c.light(x, y - 38, 62, 0xffc870, 230),
                "hearth" => {
                    let f = [0, 3, 1, 2][fr as usize];
                    c.light(x, y - 12, 62 + f, 0xff9848, 200);
                    c.light(x, y + 14, 46 + f, 0xff8838, 90)
                }
                "bigforge" | "breadoven" => {
                    let f = [0, 3, 1, 2][fr as usize];
                    c.light(x - if k == "breadoven" { 13 } else { 0 }, y - 20, 74 + f, 0xff8c3c, 215);
                    c.light(x, y + 16, 60 + f, 0xff8838, 110)
                }
                "nightstand" | "sconce" if dusk => c.light(x, y - 26, 48, 0xffd890, 180),
                "candles" => c.light(x, y - 14, 34, 0xffc870, 150),
                "greathearth" => {
                    self.stir = true;
                    let k = (t * 12.0) as u32 % 12;
                    let sp = c.get("flames", &[k], || art::props::flames(k));
                    c.push(y, quad(sp, x - 25, y - 32));
                    // it never burns twice at the same height
                    let f = ((t * 7.0).sin() * 3.0 + (t * 11.3).sin() * 2.0) as i32;
                    c.light(x, y - 16, 112 + f, 0xffa050, 225);
                    c.light(x, y + 24, 84 + f, 0xff8838, 120);
                    // embers go up the chimney, not into the room
                    for i in 0..4 {
                        let q = t * 0.6 + i as f32 * 0.26;
                        let (n, q) = (q as i32, q.fract());
                        let ex = x - 12 + (hash(i, n, 5) % 24) as i32;
                        c.push(
                            y + 1,
                            quad(c.a.white, ex + ((q * 9.0 + i as f32).sin() * 2.0) as i32, y - 14 - (q * 14.0) as i32)
                                .size(1, 1)
                                .flat((((1.0 - q) * 255.0) as u32) << 24 | 0xffd080),
                        )
                    }
                }
                "innpost" => c.light(x, y - 38, 70, 0xffc880, 170),
                "bottles" if dusk => c.light(x, y + 2, 34, 0xffc880, 90),
                "lamp" => c.light(x, y - 24, 58, 0xffd890, 190),
                "stove" | "kitchen" => c.light(x, y - 14, 26, 0xff9848, 70),
                "cauldron" => c.light(x, y - 18, 40, 0x70e070, 120),
                "altar" | "vesper_shrine" => c.light(x, y - 30, 44, 0xb8a0ff, 120),
                "lantern_tower" if var == 1 => c.light(x, y - 198, 230, 0xffd070, 256),
                "flame_shrine" => {
                    for i in 0..4 {
                        if var >> i & 1 == 1 {
                            c.light(x - 15 + i * 10, y - 34, 44, [0x80f090, 0x70c0ff, 0xffa050, 0xd8d8ff][i as usize], 130)
                        }
                    }
                }
                "cavelight" => {
                    c.light(x, y - 8, 52, [0xffb84a, 0x60e0f8, 0xa0f070, 0xff7838, 0xf0d898][m.biome.min(4) as usize], 190)
                }
                "mineexit" => c.light(x, y - 8, 60, 0xd8ecff, 200),
                "window" if !dusk => c.light(x, y + 4, 34, 0xfff0d0, 60),
                "campfire" if lit => c.light(x, y - 8, 64 + fr as i32 * 2, 0xff9848, 210),
                "stall" if lit => c.light(x, y - 24, 40, 0xffc870, 120),
                _ => {}
            }
        }
        if id == MapId::FarmHouse {
            self.shabby(w, c, t)
        }
        if id == MapId::Farm {
            for (k, lv, x, y, bw, bh) in [("coop", w.coop, 55, 13, 6, 4), ("barn", w.barn, 63, 12, 8, 5)] {
                if w.prop_stage(id, k) != sim::works::Stage::Done {
                    self.unmended(w, c, id, k, lv as u32, (x, y, bw, bh), season, lit, dusk);
                    continue;
                }
                let sp = c.get("bld", &[key(k, &[]) as u32, lv as u32, season as u32, lit as u32], || {
                    art::build::building(k, lv as u32, season, lit).unwrap().0
                });
                c.stand(sp, x, y, bw, bh, (y + bh) * 16 - 2, 0xffff_ffff);
                if lit {
                    c.light(x * 16 + bw * 8, (y + bh) * 16 - 20, 40, 0xffc060, 120)
                }
            }
        }
    }

    /// The farmhouse before anybody has been kind to it: a hole in the floor, cobwebs, and a bucket under the drip.
    fn shabby(&mut self, w: &World, c: &mut Dc, t: f32) {
        use sim::works::Stage;
        let st = w.stage("floor");
        if st != Stage::Done {
            let k = st as u8;
            let sp = c.get("floorhole", &[k as u32], || art::ruin::floor_hole(k));
            c.push(-26000, quad(sp, 8 * 16 - 1, 6 * 16 - 1))
        }
        if w.stage("hearth") != Stage::Done {
            for (n, x) in [(0u32, 16), (1, 15 * 16 - 15)] {
                let sp = c.get("cobweb", &[n], || art::ruin::cobweb(n == 0));
                c.push(2 * 16, quad(sp, x, if n == 0 { 12 } else { 14 }))
            }
        }
        if w.stage("roof") != Stage::Done {
            let (x, y) = (4 * 16 + 1, 7 * 16 + 1);
            let sp = c.get("bucket", &[], art::ruin::bucket);
            c.shadow(x + 7, y + 12, 12);
            c.push(y + 12, quad(sp, x, y));
            // drip
            if w.raining() || w.min < 660.0 {
                let q = (t * 0.7).fract();
                let h = (1.0 - q * q * 1.6) * 60.0;
                if h > 0.0 {
                    c.push(y + 13, quad(c.a.white, x + 7, y + 3 - h as i32).size(1, 3).flat(0xd0b8dcec))
                }
            }
        }
    }

    /// A ruin, a bare plot, a leaking house, or any of them with the builders in.
    fn unmended(
        &mut self,
        w: &World,
        c: &mut Dc,
        id: MapId,
        k: &str,
        var: u32,
        p: (i32, i32, i32, i32),
        season: usize,
        lit: bool,
        dusk: bool,
    ) {
        let s = sim::works::site_of(id, k);
        let old = s.is_some_and(|s| w.stage(s.id) != sim::works::Stage::Done);
        let raising = w.prop_stage(id, k) == sim::works::Stage::Raising;
        let (fresh, ruin) = (old && s.unwrap().fresh, old && s.unwrap().ruin());
        // people live in the leaking ones, and light their lamps
        let on = lit && !ruin && !fresh && !matches!(k, "coop" | "barn");
        let sp = c.get(
            "ruin",
            &[key(k, &[]) as u32, var, season as u32, raising as u32 | (old as u32) << 1 | (on as u32) << 2],
            || {
                if raising {
                    art::ruin::raising(k, var, season, on, old).unwrap()
                } else if fresh {
                    art::ruin::plot(p.2, p.3, season)
                } else {
                    art::ruin::ruined(k, var, season, on, ruin).unwrap()
                }
            },
        );
        let foot = (p.1 + p.3) * 16;
        c.stand(sp, p.0, p.1, p.2, p.3, if fresh && !raising { -26000 } else { foot - 2 }, 0xffff_ffff);
        if on {
            if let Some(h) = art::build::height(k) {
                for (lx, ly) in c.a_lights(k, var, season) {
                    c.light(p.0 * 16 - 8 + lx, foot - h + ly, 30, 0xffc060, if dusk { 150 } else { 50 })
                }
            }
        }
    }

    fn tree(&mut self, w: &World, c: &mut Dc, tx: i32, ty: i32, kind: u8, fruit: u8, season: usize, slow: u32) {
        let (x, y) = (tx * 16 + 8, ty * 16 + 16);
        if !c.seen(x - 40, y - 108, 80, 112) {
            return;
        }
        c.shadow(x, y - 3, 34);
        let bare = season == 3 && !sim::farm::evergreen(kind);
        let shape = hash(tx, ty, 62) % if kind >= 10 { 8 } else { 3 };
        let sp = c.get("trunk", &[kind as u32], || art::props::tree_trunk(kind));
        if !bare {
            c.push(y - 4, quad(sp, x - 14, y - 30))
        }
        let sp = c.get("top", &[kind as u32, season as u32, fruit.min(3) as u32, shape], || {
            art::props::tree_top(kind, season, fruit, shape)
        });
        // hide-and-seek: fade the canopy when somebody is behind it
        let behind = |px: f32, py: f32| (px - x as f32).abs() < 24.0 && py < y as f32 - 6.0 && py > y as f32 - 66.0;
        let fade = !bare && behind(w.p.x, w.p.y) && w.scene.is_none();
        let v = hash(tx, ty, 61);
        let tint = [0xffffffu32, 0xf4fcf0, 0xfff8ec, 0xecf4ec, 0xffffff][v as usize % 5];
        let sway = if !bare
            && (slow + (tx * 3 + ty) as u32) % 8 < if w.sky() == Weather::Wind || w.sky() == Weather::Storm { 4 } else { 1 }
        {
            1
        } else {
            0
        };
        let hit = w.p.act.as_ref().is_some_and(|a| a.done && a.target == (tx, ty) && a.t < a.dur * 0.8);
        if c.sun.dark > 0 {
            let up = if bare {
                0
            } else if kind == 4 {
                6
            } else {
                20
            };
            let (len, lean) = (((sp.h as i32 + up) as f32 * c.sun.len) as i32, ((sp.h as i32 + up) as f32 * c.sun.lean) as i32);
            if up > 0 {
                let k = up as f32;
                let (l, n) = ((k * c.sun.len) as i32 + 2, (k * c.sun.lean) as i32);
                let wh = c.a.white;
                c.push(-29000, quad(wh, x - 3, y - 3 - l).size(6, l).flat(c.sun.dark << 24 | 0x1c2820).lean(n))
            }
            let (dx, dy) = ((up as f32 * c.sun.lean) as i32, (up as f32 * c.sun.len) as i32 + 2);
            let h = (len - dy).max(6);
            c.push(
                -29000,
                quad(sp, x - sp.w as i32 / 2 + dx, y - 3 - dy - h)
                    .size(sp.w as i32, h)
                    .flip(v / 5 % 2 == 0)
                    .flat(c.sun.dark << 24 | 0x1c2820)
                    .lean(lean - dx),
            );
        }
        c.push(
            y - 3,
            quad(
                sp,
                x - sp.w as i32 / 2 + sway + hit as i32,
                y - sp.h as i32
                    - if bare {
                        0
                    } else if kind == 4 {
                        6
                    } else {
                        20
                    },
            )
            .flip(v / 5 % 2 == 0)
            .tint(if fade { 0x7800_0000 } else { 0xff00_0000 } | tint),
        );
    }

    fn objects(&mut self, w: &World, c: &mut Dc, season: usize, lit: bool, t: f32) {
        let id = w.p.map;
        let Some(objs) = w.objs.get(&id) else { return };
        let biome = w.map(id).biome;
        let fr = (t * 5.0) as u32 % 2;
        let slow = (t * 1.6) as u32 % 8;
        // the mine floor is strewn with rubble, bones, pools and lost tools
        if id == MapId::Mine {
            let m = w.map(id);
            for y in c.cy / 16 - 1..(c.cy + c.h) / 16 + 2 {
                for x in c.cx / 16 - 1..(c.cx + c.w) / 16 + 2 {
                    let v = hash(x, y, 91 + m.biome);
                    if v % 7 != 0 || m.is_solid(x, y) || m.at(x, y) == sim::map::G::Water || objs.contains_key(&(x, y)) {
                        continue;
                    }
                    let k = [0, 1, 2, 0, 1, 2, 3, 4, 4, 5, 6, 7, 8, 2][(v / 7 % 14) as usize];
                    let sp = c.get("litter", &[m.biome, k], || art::props::litter(m.biome, k));
                    let (px, py) = (x * 16 - 2 + (v / 101 % 5) as i32 - 2, y * 16 - 3);
                    c.push(if k == 6 { -30001 } else { y * 16 + 8 }, quad(sp, px, py).flip(v / 997 % 2 == 0));
                    if matches!(k, 4 | 8) {
                        c.light(
                            px + 10,
                            py + 8,
                            20,
                            [0xffc870, 0x80e8f8, 0xb8f088, 0xff9058, 0xf4dc98][m.biome.min(4) as usize],
                            70,
                        )
                    }
                }
            }
        }
        for (&(x, y), o) in objs {
            if !c.seen(x * 16 - 32, y * 16 - 72, 80, 100) {
                continue;
            }
            let z = y * 16 + 12;
            let (mx, my) = (x * 16 + 8, y * 16 + 16);
            let hit = w.p.act.as_ref().is_some_and(|a| a.done && a.target == (x, y) && a.t < a.dur * 0.8) as i32;
            let go = |c: &mut Dc, k: &str, on: bool| {
                let sp =
                    c.get("gobj", &[key(k, &[]) as u32, biome, on as u32, fr], || art::props::ground_obj(k, biome, on, fr as u8));
                c.stand(sp, x, y, 1, 1, z, 0xffff_ffff)
            };
            match o {
                Obj::Tree { kind, stage: 4, fruit, .. } => self.tree(w, c, x, y, *kind, *fruit, season, slow),
                Obj::Tree { kind, stage, .. } => {
                    let sp = c
                        .get("sap", &[*kind as u32, *stage as u32, season as u32], || art::props::sapling(*kind, *stage, season));
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff)
                }
                Obj::Stump { .. } => go(c, "stump", false),
                Obj::BigStump { .. } => go(c, "bigstump", false),
                Obj::Rock { kind, .. } => {
                    let v = hash(x, y, 77);
                    let sp = c.get("rock", &[*kind as u32, biome, v % 8], || art::props::rock(*kind, biome, v % 8));
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                    if let Some(q) = c.items.last_mut() {
                        if v / 8 % 2 == 0 {
                            q.1.flags |= 2
                        }
                        q.1.x += hit as i16
                    }
                    if *kind == 6 {
                        c.light(mx, my - 8, 26, [0xff90b0, 0x90c0ff, 0x90f0a8, 0xd0a8ff][v as usize % 4], 80)
                    }
                    if *kind == 5 {
                        c.light(mx, my - 8, 24, 0x70ffe8, 70)
                    }
                }
                Obj::Weed(v) => {
                    let sp = c.get("weed", &[*v as u32 % 4, season as u32], || art::props::weed(*v % 4, season));
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff)
                }
                Obj::Grass(v) => {
                    let sp = c.get("grass", &[*v as u32 % 4, season as u32], || art::props::grass(*v % 4, season));
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                    if (slow + x as u32) % 6 == 0 {
                        if let Some(q) = c.items.last_mut() {
                            q.1.x += 1
                        }
                    }
                }
                Obj::Twig => go(c, "twig", false),
                Obj::Forage(i) => {
                    c.shadow(mx, my - 3, 12);
                    let sp = c.get("item", &[i.0 as u32], || art::items::icon(*i));
                    c.push(z, quad(sp, x * 16, y * 16 - 2))
                }
                Obj::Dig => go(c, "dig", false),
                Obj::Crate(_) => go(c, "crate", false),
                Obj::Ladder => {
                    go(c, "ladder", false);
                    c.light(mx, my - 8, 34, 0xc8d8ff, 110)
                }
                Obj::Lever(on) => go(c, "lever", *on),
                Obj::Cache(k, open) => {
                    go(c, ["cache0", "cache1", "cache2"][*k as usize % 3], *open);
                    if !open && *k == 1 {
                        c.light(mx, my - 8, 26, 0xffd890, 90)
                    }
                }
                Obj::Treasure(_) => {
                    go(c, "treasure", false);
                    c.light(mx, my - 8, 34, 0xffd870, 130)
                }
                Obj::Fountain(used) => {
                    go(c, "fountain", *used);
                    if !used {
                        c.light(mx, my - 14, 46, 0x80e8ff, 170)
                    }
                }
                Obj::Lift => {
                    go(c, "lift", false);
                    c.light(mx, my - 20, 44, 0xffc870, 160)
                }
                Obj::Chest(_) => {
                    let sp = c.get("mach", &[it("chest").0 as u32, 0, 0], || art::props::machine("chest", 0, false));
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff)
                }
                Obj::Deco(i) => {
                    let k = i.key();
                    if k == "fence" {
                        let f = |a: i32| matches!(objs.get(&(a, y)), Some(Obj::Deco(j)) if j == i) as u32;
                        let mask = f(x - 1) | f(x + 1) << 1;
                        let sp = c.get("fence", &[mask], || art::props::fence(mask as u8, 0xb8804c));
                        c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                        continue;
                    }
                    let sp = c.get("mach", &[i.0 as u32, fr, lit as u32], || art::props::machine(k, fr as u8, lit));
                    if k.ends_with("_path") {
                        c.push(-30500, quad(sp, x * 16, y * 16));
                        continue;
                    }
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                    if k == "torch" {
                        c.light(mx, my - 16, 48 + fr as i32, 0xffa850, 190)
                    }
                    if k == "lamp_post" && lit {
                        c.light(mx, my - 38, 60, 0xffc870, 220)
                    }
                    if k == "moth_statue" && lit {
                        c.light(mx, my - 24, 30, 0xb8a0ff, 90)
                    }
                }
                Obj::Machine { id: i, input, out, left } => {
                    // sprinklers run for the first hour and a half of the day
                    let spray = i.key().starts_with("sprinkler") && w.hour() < 7.5 && !w.raining();
                    let on = spray || input.is_some() && *left > 0.0;
                    let sp = c.get("mach", &[i.0 as u32, if on { fr } else { 0 }, on as u32], || {
                        art::props::machine(i.key(), if on { fr as u8 } else { 0 }, on)
                    });
                    c.stand(sp, x, y, 1, 1, z, 0xffff_ffff);
                    if spray {
                        for (k, (tx, ty)) in sim::farm::sprinkled(i.key(), (x, y)).into_iter().enumerate() {
                            let n = ((t * 6.0) as usize + k * 3) % 4;
                            let sp = c.get("spray", &[n as u32], || {
                                let mut im = Img::new(14, 12);
                                for q in 0..4 {
                                    let (a, b) = ((q * 4 + n * 3) % 13, (q * 5 + n * 4) % 11);
                                    im.set(a as i32, b as i32, rgb(0xd8f0f4));
                                    im.set(a as i32, b as i32 + 1, rgb(0x9cd0e0))
                                }
                                im
                            });
                            c.push(ty * 16 + 14, quad(sp, tx * 16 + 1, ty * 16));
                        }
                    }
                    if on && i.key() == "furnace" {
                        c.light(mx, my - 8, 38, 0xff9040, 150)
                    }
                    if let (Some(s), true) = (out, *left <= 0.0) {
                        // a little speech bubble with what's ready
                        let b = c.get("bubble", &[], || bubble(20, 22));
                        let sp = c.get("item", &[s.id.0 as u32], || art::items::icon(s.id));
                        let up = (slow / 2 % 2) as i32;
                        c.push(z + 60, quad(b, x * 16 - 2, y * 16 - 30 - up));
                        c.push(z + 60, quad(sp, x * 16, y * 16 - 29 - up));
                    }
                }
            }
        }
        if let Some(fe) = &w.fest {
            // garlands strung between poles around the gathering
            let d = &DATA.fests[fe.def];
            let ring: Vec<(i32, i32)> = (0..24)
                .filter_map(|i| sim::map::resolve_spot(&format!("{}.f{i}", d.map)))
                .filter(|s| s.0 == id)
                .map(|s| (s.1, s.2))
                .collect();
            if !ring.is_empty() {
                let (lx, hx) = (ring.iter().map(|p| p.0).min().unwrap(), ring.iter().map(|p| p.0).max().unwrap());
                let (ly, hy) = (ring.iter().map(|p| p.1).min().unwrap(), ring.iter().map(|p| p.1).max().unwrap());
                let glow = d.from >= 1800 || d.id == "starfeast";
                let cols: [u32; 4] = match d.id.as_str() {
                    "blossom" => [0xf8a8c8, 0xffffff, 0xf07898, 0xffe0a0],
                    "fair" => [0xe08030, 0xf0c040, 0xb04830, 0x809040],
                    "hollow" => [0xe87828, 0x7848a0, 0x50a060, 0xd8d0e0],
                    "derby" | "starfeast" => [0xd83848, 0xf8f8ff, 0x3a9058, 0xf0c850],
                    "sprig" => [0x68b848, 0xf0e060, 0xf08090, 0xffffff],
                    _ => [0x48a0d8, 0xf0d060, 0xf07858, 0xffffff],
                };
                let poles: Vec<(i32, i32)> = [
                    (lx - 1, hy - 1),
                    (lx - 1, ly),
                    ((lx + hx) / 2 - 3, ly - 2),
                    ((lx + hx) / 2 + 3, ly - 2),
                    (hx + 1, ly),
                    (hx + 1, hy - 1),
                ]
                .iter()
                .map(|p| (p.0 * 16 + 8, p.1 * 16 + 14))
                .collect();
                let post = c.get("festpole", &[season as u32], || {
                    let mut im = Img::new(10, 46);
                    im.rect(4, 4, 2, 41, rgb(0xb07c4c));
                    im.rect(5, 4, 1, 41, rgb(0x885838));
                    for y in 0..10 {
                        im.rect(4, 8 + y * 4, 2, 1, rgb(0xf4ece0))
                    }
                    im.ball(5.0, 3.0, 2.6, 2.6, 0xf0c040);
                    im.outline();
                    im
                });
                for p in &poles {
                    c.push(p.1, quad(post, p.0 - 5, p.1 - 45))
                }
                for (n, k) in poles.windows(2).enumerate() {
                    let ((ax, ay), (bx, by)) = (k[0], k[1]);
                    let len = (((bx - ax).pow(2) + (by - ay).pow(2)) as f32).sqrt();
                    let z = ay.max(by) + 2;
                    let steps = (len / 3.0) as i32;
                    let wh = c.a.white;
                    for i in 0..=steps {
                        let q = i as f32 / steps as f32;
                        let sag = 14.0 * 4.0 * q * (1.0 - q) + (t * 1.2 + n as f32 + q * 5.0).sin().round() * 0.8;
                        let (x, y) = (ax + ((bx - ax) as f32 * q) as i32, ay - 40 + ((by - ay) as f32 * q + sag) as i32);
                        if !c.seen(x - 40, y - 40, 80, 80) {
                            continue;
                        }
                        c.push(z, quad(wh, x, y).size(3, 1).flat(0xff5a4050));
                        if i % 3 == 1 {
                            let col = cols[(i / 3 + n as i32) as usize % 4];
                            if glow {
                                let s = c.get("lampion", &[col], || {
                                    let mut im = Img::new(9, 11);
                                    im.rect(3, 0, 3, 2, rgb(0x503848));
                                    im.ball(4.5, 5.8, 3.8, 4.2, col);
                                    im.rect(3, 4, 3, 3, mix(rgb(col), rgb(0xfffbe0), 0.7));
                                    im.outline();
                                    im
                                });
                                c.push(z + 1, quad(s, x - 4, y));
                                if lit && i % 6 == 1 {
                                    c.light(x, y + 5, 40, mix(rgb(col), rgb(0xffe0a0), 0.5) & 0xffffff, 130)
                                }
                            } else {
                                let s = c.get("flag", &[col], || {
                                    let mut im = Img::new(8, 9);
                                    im.poly(&[(1.0, 1.0), (7.0, 1.0), (4.0, 8.0)], rgb(col));
                                    im.rect(1, 1, 6, 1, tone(rgb(col), 1.2));
                                    im.outline();
                                    im
                                });
                                c.push(z + 1, quad(s, x - 4, y))
                            }
                        }
                    }
                }
            }
            for (x, y) in &fe.items {
                let doll = DATA.fests[fe.def].kind == "hunt";
                let sp = c.get("festitem", &[doll as u32], || {
                    if doll {
                        let mut im = art::props::machine("scarecrow", 0, false);
                        im = im.crop(2, 2, 20, 28);
                        im
                    } else {
                        art::items::icon(it("moth_dust"))
                    }
                });
                c.stand(sp, *x, *y, 1, 1, y * 16 + 12, 0xffff_ffff);
                if fr == 0 {
                    let wh = c.a.white;
                    c.push(y * 16 + 40, quad(wh, x * 16 + 12, y * 16 - 6).size(2, 2).flat(0xffffffc0))
                }
                c.light(x * 16 + 8, y * 16 + 8, 30, 0xffe8a0, 120);
            }
        }
    }

    fn person(c: &mut Dc, l: &Look, lh: u32, x: f32, y: f32, z: f32, dir: Dir, pose: Pose, swim: bool, tint: Option<u32>) {
        let (xi, yi) = (x.round() as i32, y.round() as i32);
        if !c.seen(xi - 16, yi - 52, 32, 56) {
            return;
        }
        let pk = match pose {
            Pose::Walk(f) => f as u32,
            Pose::Swing(f) => 10 + f as u32,
            Pose::Hold => 20,
            Pose::Sit => 21,
            Pose::Blink | Pose::Bust => 22,
            Pose::Reach(s, a, b, c, d) => {
                1 << 30 | (s as u32) << 28 | [a, b, c, d].iter().fold(0, |k, v| k << 6 | (*v as i32 + 32) as u32)
            }
        };
        let sp = c.get("char", &[lh, dir as u32, pk], || art::chars::sprite(l, dir, pose));
        let mut q = quad(sp, xi - 16, yi - 45 - z as i32);
        if swim {
            q.sh = 33;
            q.h = 33;
            q.y += 11
        } else {
            c.shadow(xi, yi - 1, 16);
            c.cast(sp, xi - 16, yi - 1, false)
        }
        c.push(yi, q);
        if let Some(k) = tint {
            c.push(yi, q.flat(k))
        }
        if swim {
            let s = c.get("wake", &[], || {
                let mut im = Img::new(22, 5);
                im.ell(10.5, 2.0, 11.0, 2.4, 0x90e8fcff);
                im
            });
            c.push(yi + 1, quad(s, xi - 11, yi - 3))
        }
    }

    /// Somebody busy: the body, what they hold, and what comes off it.
    fn act(c: &mut Dc, l: &Look, x: f32, y: f32, a: &art::life::Act, dir: Dir) {
        use art::life::Bit;
        let (xi, yi) = (x.round() as i32, y.round() as i32);
        Self::person(c, l, hash_look(l), x, y, a.lift as f32, a.dir, a.pose, false, None);
        let sit = matches!(a.pose, Pose::Sit | Pose::Reach(true, ..));
        let (m, top) = (if dir == Dir::Left { -1 } else { 1 }, yi - art::life::shoulder(l, sit) - a.lift);
        for it in &a.items {
            let sp = c.get("held", &[key(it.kind, &[]) as u32, it.f as u32], || art::life::tool(it.kind, it.f));
            let (w, h) = (sp.w as i32, sp.h as i32);
            c.push(yi + it.z, quad(sp, xi + it.x * m - w / 2, top + it.y - h / 2).flip(m < 0));
        }
        for p in &a.puffs {
            let wh = c.a.white;
            let k = p.k.fract();
            let (px, py) = (xi + p.x * m, top + p.y);
            let z = yi + 3;
            let fade = (((1.0 - k) * 230.0) as u32) << 24;
            match p.kind {
                Bit::Note => {
                    let sp = c.get("note", &[], || {
                        let mut im = Img::text(&["..###", "..#.#", "..#.#", "###.#", "###.."], &[('#', 0xf4e4b8)]);
                        im.outline();
                        im
                    });
                    c.push(17000, quad(sp, px + ((k * 9.0).sin() * 3.0) as i32, py - (k * 18.0) as i32).tint(fade | 0xffffff))
                }
                Bit::Steam => {
                    let s = 2 + (k * 3.0) as i32;
                    c.push(
                        z,
                        quad(wh, px + ((k * 7.0).sin() * 2.0) as i32, py - (k * 14.0) as i32)
                            .size(s, s)
                            .flat((((1.0 - k) * 110.0) as u32 * 0x1000000) | 0xf4f0ec),
                    )
                }
                Bit::Spark => {
                    let o = (k * 7.0) as i32;
                    c.push(z, quad(wh, px + o * m, py - o / 2).size(1, 1).flat(0xffffe090));
                    c.push(z, quad(wh, px - o * m / 2, py - o).size(1, 1).flat(0xfff0a040))
                }
                Bit::Drop => {
                    c.push(z, quad(wh, px + (k * 3.0) as i32 * m, py + (k * k * 13.0) as i32).size(1, 2).flat(fade | 0x90c8e0))
                }
                Bit::Chip => c.push(
                    z,
                    quad(wh, px + (k * 6.0) as i32 * m, py - 4 + ((k - 0.4) * (k - 0.4) * 24.0) as i32)
                        .size(2, 1)
                        .flat(fade | 0xd8b078),
                ),
                Bit::Ball => {
                    let q = if k < 0.5 { k * 2.0 } else { 2.0 - k * 2.0 };
                    if m > 0 {
                        c.push(
                            z + 8,
                            quad(wh, px + (q * 24.0) as i32, py - (q * (1.0 - q) * 44.0) as i32).size(4, 4).flat(0xffc85848),
                        );
                        c.push(
                            z + 9,
                            quad(wh, px + 1 + (q * 24.0) as i32, py - (q * (1.0 - q) * 44.0) as i32).size(1, 1).flat(0xfff0b0a0),
                        )
                    }
                }
                Bit::Crumb => {
                    c.push(z, quad(wh, px + (k * 5.0) as i32 * m, py + (k * k * 15.0) as i32).size(1, 1).flat(0xffe8d0a0))
                }
                Bit::Dust => {
                    let s = 2 + (k * 2.0) as i32;
                    c.push(
                        z,
                        quad(wh, px + (k * 5.0) as i32 * m, py - (k * 5.0) as i32)
                            .size(s, s - 1)
                            .flat((((1.0 - k) * 120.0) as u32 * 0x1000000) | 0xd8c8a8),
                    )
                }
            }
        }
    }
    /// An umbrella for the walk home.
    fn brolly(c: &mut Dc, i: usize, x: f32, y: f32, l: &Look) {
        let sp = c.get("held", &[key("umbrella", &[]) as u32, i as u32 % 4], || art::life::tool("umbrella", i as u8 % 4));
        c.push(y as i32 + 2, quad(sp, x as i32 - 7, y as i32 - art::life::shoulder(l, false) - 26));
    }
    /// Somebody's plate and cup, on the table in front of them.
    fn supper(c: &mut Dc, w: &World, i: usize, tx: i32, ty: i32, dir: Dir, drinking: bool) {
        let near = |x: i32, y: i32| {
            w.map(MapId::Inn).props.iter().any(|p| matches!(p.kind.as_str(), "table" | "counter") && p.covers(x, y))
        };
        let (v, (dx, dy)) = (
            dir.v(),
            match dir {
                Dir::Down => (3, 13),
                Dir::Up => (3, -9),
                Dir::Right => (12, 0),
                Dir::Left => (-6, 0),
            },
        );
        if !near(tx + v.0, ty + v.1) {
            return;
        }
        let (x, y) = (tx * 16 + dx, ty * 16 + dy);
        let z = (ty + v.1) * 16 + 15;
        let food = (w.day as usize + i) % 4;
        let sp = c.get("held", &[key("plate", &[]) as u32, food as u32], || art::life::tool("plate", food as u8));
        c.push(z, quad(sp, x, y));
        if !drinking {
            let m = c.get("held", &[key("mug", &[]) as u32, 0], || art::life::tool("mug", 0));
            c.push(
                z,
                quad(
                    m,
                    if matches!(dir, Dir::Down | Dir::Up) { x + 9 } else { x + 2 },
                    y - if matches!(dir, Dir::Down | Dir::Up) { 1 } else { 5 },
                ),
            )
        }
    }
    /// Friday at the Lantern Rest: paper lanterns, flags, and a good deal of light.
    fn party(&self, w: &World, c: &mut Dc, t: f32) {
        let wh = c.a.white;
        let cols = [0xc85848u32, 0xe0b048, 0x5c9080, 0xe8dcc0];
        for (n, (ax, bx, y)) in
            [(16, 256, 34), (256, 592, 34), (16, 136, 88), (136, 344, 88), (344, 592, 88)].into_iter().enumerate()
        {
            let steps = (bx - ax) / 3;
            for i in 0..=steps {
                let q = i as f32 / steps as f32;
                let (x, yy) =
                    (ax + i * 3, y + (36.0 * q * (1.0 - q)) as i32 + ((t * 1.1 + q * 6.0 + n as f32).sin() * 0.7).round() as i32);
                c.push(16000, quad(wh, x, yy).size(3, 1).flat(0xff5a4038));
                if i % 4 == 2 {
                    let col = rgb(cols[(i as usize / 4 + n) % 4]);
                    for k in 0..4 {
                        c.push(16001, quad(wh, x - 1 + k / 2, yy + 1 + k).size(5 - k / 2 * 2 - k % 2, 1).flat(col))
                    }
                }
            }
        }
        for (i, x) in [72, 190, 300, 410, 520].into_iter().enumerate() {
            let y = 52 + (i as i32 % 2) * 8 + ((t * 1.3 + i as f32).sin() * 0.8).round() as i32;
            let sp = c.get("plamp", &[i as u32 % 3], || {
                let k = ramp([0xe07848, 0xe8b850, 0xc85858][i % 3]);
                let mut im = Img::new(13, 18);
                im.rect(6, 0, 1, 3, rgb(0x5a4038));
                im.ell(6.5, 9.0, 5.5, 6.0, k[2]);
                im.ell(6.0, 8.5, 3.6, 5.0, k[4]);
                im.ell(6.0, 9.0, 1.8, 3.4, rgb(0xfff4c8));
                im.rect(4, 2, 5, 2, k[0]);
                im.rect(4, 14, 5, 2, k[0]);
                im.rect(6, 16, 1, 2, rgb(0xe8c860));
                im
            });
            c.push(16002, quad(sp, x - 6, y));
            c.light(x, y + 22, 74, 0xffc078, 210);
        }
        // confetti when the glasses go up
        if w.cheer > 0.0 {
            let k = (2.4 - w.cheer) / 2.4;
            for i in 0..80 {
                let (x, y) = (20 + (hash(i, 3, 91) % 560) as i32, 40 + (hash(i, 5, 91) % 130) as i32);
                c.push(
                    16500,
                    quad(wh, x + ((t * 4.0 + i as f32).sin() * 3.0) as i32, y + (k * 90.0) as i32)
                        .size(2, 1 + (i + (t * 8.0) as i32) % 2)
                        .flat(rgb(cols[i as usize % 4])),
                )
            }
        }
    }

    /// Scenery, floods and fireworks belonging to a story scene.
    fn staging(&mut self, w: &World, s: &sim::event::Scene, c: &mut Dc, season: usize, t: f32) {
        let wh = c.a.white;
        let fr = (t * 5.0) as u32 % 2;
        for e in &s.extras {
            let k = key(&e.kind, &[]) as u32;
            let sp = c.get("prop", &[k, 0, season as u32, fr, 1, 0], || art::props::prop(&e.kind, 0, season, fr as u8, true, ""));
            let bob =
                if matches!(e.kind.as_str(), "boat" | "rowboat" | "ship") { ((t * 1.3).sin() * 1.4).round() as i32 } else { 0 };
            c.push(e.y as i32 + 2, quad(sp, e.x as i32 - sp.w as i32 / 2, e.y as i32 + 3 - sp.h as i32 + bob));
            if e.kind == "campfire" {
                c.light(e.x as i32, e.y as i32 - 10, 70, 0xffa050, 220)
            }
        }
        if let Some((y, _)) = s.flood {
            self.stir = true;
            let wf = (t * 5.0) as u32 % 8;
            let m = w.map(w.p.map);
            for tx in (c.cx.div_euclid(16)).max(0)..=((c.cx + c.w) / 16).min(m.w - 1) {
                let edge = y + (tx as f32 * 0.9).sin() * 5.0 + (tx as f32 * 0.37 + t * 0.9).sin() * 3.0;
                let mut yy = edge as i32;
                let sp = c.get("liq", &[0, wf], || art::terrain::liquid(0, wf as u8));
                c.push(-20000, quad(wh, tx * 16, yy - 2).size(16, 2).flat(0x90f0f4ec));
                while yy < c.cy + c.h {
                    let h = 16 - yy.rem_euclid(16);
                    let part = Sp {
                        x: sp.x + (tx % 2) as i16 * 16,
                        y: sp.y + (yy.div_euclid(16) % 2) as i16 * 16 + yy.rem_euclid(16) as i16,
                        w: 16,
                        h: h as u16 as _,
                    };
                    c.push(-20000, quad(part, tx * 16, yy));
                    yy += h;
                }
            }
        }
        if s.confetti {
            self.stir = true;
            let cols = [0xc85848u32, 0xe0b048, 0x5c9080, 0xe8dcc0];
            for i in 0..90 {
                let x =
                    c.cx + ((hash(i, 3, 91) % 2000) as i32 + ((t * 2.0 + i as f32).sin() * 6.0) as i32 - c.cx).rem_euclid(c.w);
                let y =
                    c.cy + ((hash(i, 5, 91) % 2000) as i32 + (t * (24.0 + (i % 5) as f32 * 5.0)) as i32 - c.cy).rem_euclid(c.h);
                let f = (t * 6.0) as u32 + i as u32;
                c.push(16500, quad(wh, x, y).size(1 + (f % 2) as i32, 2 - (f % 2) as i32).flat(rgb(cols[i as usize % 4])));
            }
        }
        if s.fireworks {
            self.stir = true;
            for b in 0..4i32 {
                let q = t * 0.42 + b as f32 * 0.27;
                let (n, k) = (q as i32, q.fract());
                let x = c.cx + 40 + (hash(b, n, 61) % (c.w as u32 - 80)) as i32;
                let y = c.cy + 26 + (hash(b, n, 62) % (c.h as u32 / 3)) as i32;
                let col = [0xf0c060u32, 0xe07858, 0x90c8a8, 0xf4e8c8][((n + b) % 4) as usize];
                if k < 0.25 {
                    let r = k / 0.25;
                    c.push(16600, quad(wh, x, c.cy + c.h - ((c.cy + c.h - y) as f32 * r) as i32).size(1, 4).flat(0xffffe8b0));
                    continue;
                }
                let r = (k - 0.25) / 0.75;
                let fade = ((1.0 - r) * 255.0) as u32;
                for ring in 0..2 {
                    for i in 0..18 {
                        let a = i as f32 * 0.349 + ring as f32 * 0.17;
                        let d = (1.0 - (1.0 - r).powi(3)) * (62.0 - ring as f32 * 24.0);
                        let sz = if r < 0.55 { 3 } else { 2 };
                        c.push(
                            16600,
                            quad(wh, x + (a.cos() * d) as i32, y + (a.sin() * d * 0.9 + r * r * 16.0) as i32)
                                .size(sz, sz)
                                .flat(fade << 24 | col),
                        );
                    }
                }
                c.light(x, y, 120, mix(rgb(col), 0xffffffff, 0.4) & 0xffffff, ((1.0 - r) * 420.0).min(255.0) as i32);
            }
        }
    }

    fn people(&mut self, w: &World, c: &mut Dc, t: f32) {
        if w.p.map == MapId::Inn && w.inn_party() && w.scene.is_none() {
            self.party(w, c, t);
            if w.cheer > 0.0 {
                self.stir = true
            }
        }
        let id = w.p.map;
        let step = |walk: f32| ((walk / 9.0) as u32 % 4) as u8;
        let blink = |i: u32| ((t * 4.0) as u32 + i * 7) % 17 == 0;
        if let Some(s) = &w.scene {
            for (i, a) in s.actors.iter().enumerate() {
                let l = look_of(w, &a.id);
                let pose = if a.moving {
                    Pose::Walk(step(a.walk))
                } else if blink(i as u32) && a.dir == Dir::Down {
                    Pose::Blink
                } else {
                    Pose::Walk(0)
                };
                if let (Some((d, to)), false) = (a.act, a.moving) {
                    self.stir = true;
                    let sit = w.seat_at(id, (a.x / 16.0) as i32, (a.y / 16.0) as i32).is_some();
                    let me = if matches!(d, sim::life::Doing::Dance | sim::life::Doing::Cheer) { t } else { t + i as f32 * 2.37 };
                    Self::act(c, &l, a.x, a.y, &art::life::act(d, to, sit, me), to);
                } else {
                    Self::person(c, &l, hash_look(&l), a.x, a.y, 0.0, a.dir, pose, false, None)
                }
                if let Some((ch, _)) = a.emote {
                    emote(c, ch, a.x as i32, a.y as i32 - 52)
                }
            }
        } else {
            for (i, n) in w.npcs.iter().enumerate() {
                if n.map != id || w.npc_hidden(i) {
                    continue;
                }
                if w.asleep(i) {
                    // tucked in, with only a head to show for it
                    let (x, y) = (n.tile().0 * 16, n.tile().1 * 16);
                    let lk = &w.look(i);
                    let sp = c.get("abed", &[hash_look(lk)], || {
                        let mut im = art::chars::sprite(lk, Dir::Down, Pose::Blink);
                        let top = 45 - art::life::shoulder(lk, false) - 14;
                        im = im.crop(5, top.max(0), 22, 17);
                        im
                    });
                    c.push((y + 32) + 1, quad(sp, x - 3, y - 11));
                    let k = (t * 0.6 + i as f32 * 0.4) % 1.0;
                    if k < 0.7 {
                        if let Some(g) = art::font::GLYPHS.get(&'z') {
                            let s = c.get("g", &['z' as u32], || g.clone());
                            c.push(17001, quad(s, x + 12 + (k * 5.0) as i32, y - 10 - (k * 12.0) as i32).flat(0xd0f4ecdc))
                        }
                    }
                    continue;
                }
                if !c.seen(n.x as i32 - 24, n.y as i32 - 60, 48, 70) {
                    continue;
                }
                let l = &w.look(i);
                let (tx, ty) = n.tile();
                let me = t + i as f32 * 2.37; // nobody keeps time with anybody else
                let wet = id.outdoor() && w.raining();
                if let Some((d, dir)) = w.doing(i) {
                    let sit = w.seat_at(id, tx, ty).is_some();
                    // partners, and a toast, are the exceptions
                    let me = if matches!(d, sim::life::Doing::Dance | sim::life::Doing::Cheer) {
                        t + (tx / 2) as f32 * 0.0
                    } else {
                        me
                    };
                    let turned = n.dir != dir && d.idle(); // somebody has their attention
                    let mut a = art::life::act(d, if n.pause > 0.0 || turned { n.dir } else { dir }, sit, me);
                    if n.pause > 0.0 {
                        a.items.clear();
                        a.puffs.clear();
                        a.lift = 0;
                        a.pose = if sit { Pose::Sit } else { Pose::Walk(0) }
                    }
                    if a.pose == Pose::Walk(0) && a.dir == Dir::Down && blink(i as u32) {
                        a.pose = Pose::Blink
                    }
                    Self::act(c, l, n.x, n.y, &a, dir);
                    if wet && !sit && !matches!(d, sim::life::Doing::Fish) {
                        Self::brolly(c, i, n.x, n.y, l)
                    }
                    if sit && w.inn_evening() && id == MapId::Inn {
                        Self::supper(c, w, i, tx, ty, dir, a.items.iter().any(|q| q.kind == "mug"))
                    }
                    // the odd word reaches you
                    if d == sim::life::Doing::Chat && n.pause <= 0.0 && me % 9.0 < 1.6 {
                        emote(c, if id == MapId::Inn && i % 3 == 0 { '♥' } else { '~' }, n.x as i32, n.y as i32 - 52)
                    }
                } else {
                    if n.moving {
                        self.stir = true
                    }
                    let pose = if n.moving {
                        Pose::Walk(step(n.walk))
                    } else if blink(i as u32) && n.dir == Dir::Down {
                        Pose::Blink
                    } else {
                        Pose::Walk(0)
                    };
                    Self::person(c, l, hash_look(l), n.x, n.y, 0.0, n.dir, pose, false, None);
                    if wet {
                        Self::brolly(c, i, n.x, n.y, l)
                    }
                }
                // somebody with something on their mind
                if w.errand_with(i).is_some() && !w.bubbles.iter().any(|b| b.npc == i) {
                    let sp = c.get("errand", &[], || {
                        let mut m = Img::text(
                            &[".cccccc.", "cwwwwwwc", "cwllllwc", "cwwwwwwc", "cwlllwwc", "cwwwwwwc", ".cccccc."],
                            &[('c', 0xc89858), ('w', 0xf8ecd0), ('l', 0x8a6040)],
                        );
                        m.outline();
                        m
                    });
                    c.push(17002, quad(sp, n.x as i32 - 5, n.y as i32 - 58 + ((t * 2.0).sin() * 1.5) as i32))
                } else if w.ready_tale(i).is_some() && !w.bubbles.iter().any(|b| b.npc == i) {
                    let sp = c.get("mind", &[], || {
                        let mut m = Img::text(
                            &[".yyyyyyy.", "yyyyyyyyy", "yy#yy#y#y", "yyyyyyyyy", ".yyyyyyy.", "...yyy...", "....y...."],
                            &[('y', 0xf0c860), ('#', 0x5a3828)],
                        );
                        m.outline();
                        m
                    });
                    c.push(17002, quad(sp, n.x as i32 - 5, n.y as i32 - 58 + ((t * 2.0).sin() * 1.5) as i32))
                }
                if let Some(e) = self.emotes.iter().find(|e| e.0 == i) {
                    emote(c, e.1, n.x as i32, n.y as i32 - 52)
                } else if w.dom() == DATA.npcs[i].birthday.1 && w.season() == DATA.npcs[i].birthday.0 && n.met && !n.gifted {
                    emote(c, '★', n.x as i32, n.y as i32 - 52)
                }
                if DATA.npcs[i].id == "vesper" {
                    c.light(n.x as i32, n.y as i32 - 18, 60, 0xc8b0ff, 170)
                }
            }
        }
        if self.hide_player || w.scene.as_ref().is_some_and(|s| s.absent) {
            return self.pets(w, c, t);
        }
        // the player
        let p = &w.p;
        let l = p.avatar.look();
        let lh = hash_look(&l);
        let mut pose = if p.moving {
            Pose::Walk(step(p.walk))
        } else if blink(3) && p.dir == Dir::Down {
            Pose::Blink
        } else {
            Pose::Walk(0)
        };
        if p.z > 0.0 {
            pose = Pose::Walk(1)
        }
        if p.seat.is_some() && p.act.is_none() {
            Self::act(
                c,
                &l,
                p.x,
                p.y,
                &art::life::act(
                    if w.cheer > 0.0 && id == MapId::Inn { sim::life::Doing::Cheer } else { sim::life::Doing::Idle },
                    p.dir,
                    true,
                    t,
                ),
                p.dir,
            );
            return self.pets(w, c, t);
        }
        if p.dance > 0.0 && p.act.is_none() {
            self.stir = true;
            Self::act(c, &l, p.x, p.y, &art::life::act(sim::life::Doing::Dance, Dir::Right, false, t), Dir::Right);
            return self.pets(w, c, t);
        }
        let mut held: Option<(Sp, i32, i32, bool, i32)> = None;
        if let Some(a) = &p.act {
            let k = (a.t / a.dur).clamp(0.0, 0.999);
            match &a.kind {
                ActKind::Swing(tool) => {
                    let f = (k * 3.0) as u8;
                    pose = Pose::Swing(f);
                    held = Some(swing(c, w, *tool, f, p.dir))
                }
                ActKind::Eat(i) | ActKind::Hold(i) => {
                    pose = if k < 0.5 || matches!(a.kind, ActKind::Hold(_)) { Pose::Hold } else { Pose::Blink };
                    let sp = c.get("item", &[i.0 as u32], || art::items::icon(*i));
                    held = Some((sp, -8, if k < 0.5 { -54 } else { -34 }, false, 2))
                }
                ActKind::Spell => pose = Pose::Hold,
                ActKind::Pet => pose = Pose::Swing(2),
                ActKind::Sleep => pose = Pose::Blink,
            }
        } else if let Some(fi) = &w.fishing {
            pose = if fi.phase == Phase::Charge {
                Pose::Swing(0)
            } else if fi.phase == Phase::Caught {
                Pose::Hold
            } else {
                Pose::Swing(2)
            };
            if let (Phase::Caught, Some(s)) = (&fi.phase, &fi.got) {
                let sp = c.get("item", &[s.id.0 as u32], || art::items::icon(s.id));
                held = Some((sp, -8, -54, false, 2))
            }
        } else if p.charge > 0.0 {
            pose = Pose::Swing(0);
            if let Some(h) = p.held() {
                held = Some(swing(c, w, h.id, 0, p.dir))
            }
        } else if let Some(h) = p.held() {
            if h.id.def().cat != Cat::Tool && !p.swim && w.scene.is_none() && !(p.z > 0.0) && h.giftable() {
                let sp = c.get("item", &[h.id.0 as u32], || art::items::icon(h.id));
                pose = if p.moving { pose } else { Pose::Hold };
                if !p.moving {
                    held = Some((sp, -8, -52, false, 1))
                }
            }
        }
        let hurt = p.hurt > 0.0 && (p.hurt * 12.0) as i32 % 2 == 0;
        let (px, py) = (p.x.round() as i32, p.y.round() as i32);
        if let Some((sp, dx, dy, fl, z)) = held {
            if z < 0 {
                c.push(py - 1, quad(sp, px + dx, py + dy - p.z as i32).flip(fl))
            }
        }
        Self::person(c, &l, lh, p.x, p.y, p.z, p.dir, pose, p.swim && p.z <= 0.0, if hurt { Some(0xa0ff6060) } else { None });
        if let Some((sp, dx, dy, fl, z)) = held {
            if z >= 0 {
                c.push(py + 1, quad(sp, px + dx, py + dy - p.z as i32).flip(fl))
            }
        }
        // sword arc
        if let Some(Action { kind: ActKind::Swing(tool), t: at, dur, .. }) = &p.act {
            if (sim::loot::is_weapon(tool.key()) || tool.key() == "scythe") && at / dur > 0.33 && at / dur < 0.8 {
                let d = p.dir as u32;
                let sp = c.get("arc", &[d], || arc(p.dir));
                let (vx, vy) = p.dir.v();
                c.push(py + 2, quad(sp, px - 24 + vx * 8, py - 36 + vy * 8));
            }
        }
        if p.charge >= 1.0 {
            for (x, y) in sim::player::charge_area(p.charge as u8, w.target_tile(None), p.dir) {
                let sp = c.get("charge", &[], || {
                    let mut im = Img::new(16, 16);
                    im.rect(1, 1, 14, 14, 0x50fff0a0);
                    im
                });
                c.push(-28500, quad(sp, x * 16, y * 16))
            }
        }
        self.pets(w, c, t)
    }
    fn pets(&mut self, w: &World, c: &mut Dc, t: f32) {
        let id = w.p.map;
        for (i, a) in w.animals.iter().enumerate() {
            if a.map != Some(id) {
                continue;
            }
            let (x, y) = (a.x as i32, a.y as i32);
            if !c.seen(x - 20, y - 30, 40, 36) {
                continue;
            }
            if a.moving {
                self.stir = true
            }
            let f = if a.eating > 0.0 {
                4
            } else if a.moving {
                (t * 6.0) as u32 % 4
            } else {
                0
            };
            let k = sim::farm::ANIMALS.iter().position(|k| k.id == a.kind).unwrap_or(0) as u32;
            let left = a.dir == Dir::Left;
            let d = if left { Dir::Right } else { a.dir };
            let sp = c.get("pet", &[k, a.coat as u32, !a.adult() as u32, d as u32, f], || {
                art::critters::animal(&a.kind, a.coat, !a.adult(), d, f as u8)
            });
            c.shadow(x, y, if a.k().barn { 22 } else { 12 });
            c.push(y, quad(sp, x - 16, y - 26).flip(left));
            if a.ready && a.adult() && a.k().barn {
                let b = c.get("item", &[it(a.k().product).0 as u32], || art::items::icon(it(a.k().product)));
                let bb = c.get("bubble", &[], || bubble(20, 22));
                let u = ((t * 1.6) as u32 / 2 % 2) as i32;
                c.push(y + 40, quad(bb, x - 10, y - 50 - u));
                c.push(y + 40, quad(b, x - 8, y - 49 - u))
            }
            if let Some(e) = self.emotes.iter().find(|e| e.0 == 1000 + i) {
                emote(c, e.1, x, y - 42)
            }
        }
    }

    fn monsters(&mut self, m: &sim::mine::Mine, c: &mut Dc, t: f32) {
        for q in &m.mons {
            let (x, y) = (q.x as i32, q.y as i32);
            if !c.seen(x - 40, y - 76, 80, 80) {
                continue;
            }
            self.busy = true;
            let k = q.k();
            let boss = k.ai == Ai::Boss;
            let f = if k.ai == Ai::Ambush && q.state == 0 { 9 } else { ((t * 6.0 + q.anim) as u32) % 4 };
            let sp = c.get("mon", &[q.kind as u32, f], || art::critters::monster(k.id, f as u8));
            let (w, h) = (sp.w as i32, sp.h as i32);
            if f != 9 {
                c.shadow(x, y, if boss { 44 } else { 16 })
            }
            let fly = if matches!(k.ai, Ai::Fly) || matches!(k.ai, Ai::Shade) { 8 } else { 0 };
            let base = quad(sp, x - w / 2, y - h + 3 - q.z as i32 - fly).flip(q.vx < -1.0 && !boss);
            if q.dead {
                let a = (q.flash * 500.0).clamp(0.0, 200.0) as u32;
                c.push(y, base.flat(a << 24 | 0xffffff))
            } else {
                c.push(y, base);
                if q.flash > 0.0 {
                    c.push(y, base.flat(0xe0ffffff))
                }
                if q.hp < q.max && !boss {
                    let wh = c.a.white;
                    c.push(y + 60, quad(wh, x - 9, y + 3).size(18, 3).flat(0xff201028));
                    c.push(y + 60, quad(wh, x - 8, y + 4).size((16 * q.hp / q.max).max(1), 1).flat(0xfff05858))
                }
            }
            if matches!(k.id, "ember" | "magslime" | "cinderbat") {
                c.light(x, y - 10, 36, 0xff8040, 150)
            }
            if matches!(k.id, "crab" | "bonelamp" | "jelly") {
                c.light(x, y - 12, 34, k.col.1, 130)
            }
        }
        for s in &m.shots {
            self.busy = true;
            let (x, y) = (s.x as i32, s.y as i32);
            let sp = c.get("shot", &[s.col, (t * 8.0) as u32 % 2], || {
                let mut im = Img::new(10, 10);
                let r = if (t * 8.0) as u32 % 2 == 0 { 4.0 } else { 3.4 };
                im.ell(4.5, 4.5, r, r, rgb(s.col));
                im.ell(4.0, 4.0, 2.0, 2.0, rgb(0xffffff));
                im.outline();
                im
            });
            c.push(y + 10, quad(sp, x - 5, y - 5));
            c.light(x, y, 28, s.col, 170);
        }
    }

    fn critters(&mut self, w: &World, c: &mut Dc, t: f32, season: usize, dusk: bool) {
        let id = w.p.map;
        if !id.outdoor() || w.raining() {
            return;
        }
        let m = w.map(id);
        let wt = (t * 8.0).floor() / 8.0;
        // butterflies by day, fireflies and moths after dark
        let n = if season == 3 {
            if dusk {
                6
            } else {
                0
            }
        } else {
            22
        };
        for i in 0..n {
            let (hx, hy) = (hf(i, 1, 91) * m.w as f32 * 16.0, hf(i, 2, 91) * m.h as f32 * 16.0);
            let a = wt * (0.3 + hf(i, 3, 91) * 0.4) + i as f32;
            let (x, y) = ((hx + a.sin() * 34.0 + (a * 2.3).sin() * 9.0) as i32, (hy + (a * 1.7).cos() * 18.0) as i32);
            if !c.seen(x - 8, y - 8, 16, 16) {
                continue;
            }
            if dusk {
                if (wt * 1.5 + i as f32 * 1.3).sin() > -0.2 && season != 3 {
                    let wh = c.a.white;
                    c.push(15000, quad(wh, x, y).size(2, 2).flat(0xfff0ffa0));
                    c.light(x, y, 14, 0xe0ff80, 150)
                }
            } else {
                let f = (wt * 8.0) as u32 % 2 + (i as u32 % 3) * 2;
                let sp = c.get("amb", &[0, f], || art::critters::ambient("butterfly", f as u8));
                c.push(15000, quad(sp, x, y));
            }
        }
        // sparrows that take off when approached
        for i in 0..14 {
            let (x, y) = ((hf(i, 5, 93 + w.day) * m.w as f32 * 16.0) as i32, (hf(i, 6, 93 + w.day) * m.h as f32 * 16.0) as i32);
            if m.is_solid(x / 16, y / 16) || m.at(x / 16, y / 16) == G::Water || dusk {
                continue;
            }
            let d = ((w.p.x - x as f32).powi(2) + (w.p.y - y as f32).powi(2)).sqrt();
            if d < 44.0 || !c.seen(x - 8, y - 60, 16, 70) {
                continue;
            }
            let hop = ((wt * 2.0) as u32 + i as u32) % 7 == 0;
            let fly = if d < 74.0 { (74.0 - d) as i32 * 2 } else { 0 };
            let f = if fly > 0 { (wt * 8.0) as u32 % 2 } else { (((wt * 1.5) as u32 + i as u32) % 3 == 0) as u32 };
            let sp = c.get("amb", &[1, f], || art::critters::ambient("bird", f as u8));
            c.push(if fly > 0 { 16000 } else { y }, quad(sp, x + fly, y - 8 - fly - hop as i32 * 2).flip(i % 2 == 0 && fly == 0));
        }
    }

    fn fishing(&mut self, w: &World, f: &sim::fishing::Fishing, c: &mut Dc, t: f32) {
        self.busy = true;
        let (dx, dy) = w.p.dir.v();
        let tip = (w.p.x as i32 + dx * 14 + if dx == 0 { 7 } else { 0 }, w.p.y as i32 - 34 + dy * 6);
        let sp = c.get("rodup", &[w.p.dir as u32], || {
            let mut im = Img::new(34, 30);
            let (a, b) = match w.p.dir {
                Dir::Right | Dir::Down | Dir::Up => ((6.0, 27.0), (28.0, 3.0)),
                Dir::Left => ((28.0, 27.0), (6.0, 3.0)),
            };
            im.thick(a.0, a.1, b.0, b.1, 0.8, rgb(0xb07838));
            im.outline();
            im
        });
        let q = match w.p.dir {
            Dir::Left => (tip.0 - 5, tip.1 - 3),
            Dir::Right => (tip.0 - 28, tip.1 - 3),
            _ => (tip.0 - 27, tip.1 - 3),
        };
        if f.phase != Phase::Caught {
            c.push(w.p.y as i32 + 1, quad(sp, q.0, q.1))
        }
        let bob = match f.phase {
            Phase::Fly => {
                let k = (f.t / 0.4).min(1.0);
                let z = (k * PI).sin() * 26.0;
                Some((tip.0 as f32 + (f.bob.0 - tip.0 as f32) * k, tip.1 as f32 + (f.bob.1 - tip.1 as f32) * k - z))
            }
            Phase::Wait => Some((f.bob.0, f.bob.1 + ((t * 2.0) as i32 % 2) as f32)),
            Phase::Bite => Some((f.bob.0, f.bob.1 + 3.0)),
            Phase::Reel => Some((f.bob.0 + (f.t * 9.0).sin() * 4.0, f.bob.1 + 2.0)),
            _ => None,
        };
        if let Some((bx, by)) = bob {
            let wh = c.a.white;
            for i in 0..=16 {
                let k = i as f32 / 16.0;
                let sag = (k * PI).sin() * if f.phase == Phase::Reel { 1.0 } else { 7.0 };
                c.push(
                    by as i32 + 30,
                    quad(
                        wh,
                        (tip.0 as f32 + (bx - tip.0 as f32) * k) as i32,
                        (tip.1 as f32 + (by - tip.1 as f32) * k + sag) as i32,
                    )
                    .size(1, 1)
                    .flat(0xc0ffffff),
                )
            }
            let sp = c.get("bobber", &[], || {
                let mut im = Img::new(7, 8);
                im.ell(3.0, 3.5, 2.5, 2.8, rgb(0xf04040));
                im.rect(1, 4, 5, 3, rgb(0xffffff));
                im.outline();
                im
            });
            c.push(by as i32 + 31, quad(sp, bx as i32 - 3, by as i32 - 5));
            if f.phase == Phase::Bite {
                emote(c, '!', w.p.x as i32, w.p.y as i32 - 52)
            }
        }
        if f.phase == Phase::Charge {
            let wh = c.a.white;
            let (x, y) = (w.p.x as i32 - 14, w.p.y as i32 - 52);
            c.push(16000, quad(wh, x, y).size(28, 6).flat(0xff3a2030));
            c.push(
                16000,
                quad(wh, x + 1, y + 1).size((26.0 * f.power) as i32, 4).flat(if f.power > 0.9 { 0xffffe060 } else { 0xff78d060 }),
            );
        }
    }
}

thread_local! { static BLIGHTS: std::cell::RefCell<HashMap<u64, Vec<(i32, i32)>>> = Default::default(); }
impl Dc<'_> {
    fn a_lights(&self, k: &str, var: u32, season: usize) -> Vec<(i32, i32)> {
        BLIGHTS.with(|b| {
            b.borrow_mut().entry(key(k, &[var])).or_insert_with(|| art::build::building(k, var, season, true).unwrap().1).clone()
        })
    }
}

fn bubble(w: i32, h: i32) -> Img {
    let mut im = Img::new(w, h);
    im.rect(1, 1, w - 2, h - 6, rgb(0xfffaf0));
    im.rect(w / 2 - 3, h - 5, 6, 2, rgb(0xfffaf0));
    im.rect(w / 2 - 1, h - 3, 2, 1, rgb(0xfffaf0));
    im.outline();
    im
}
fn emote(c: &mut Dc, ch: char, x: i32, y: i32) {
    let b = c.get("emo", &[], || bubble(16, 18));
    c.push(17000, quad(b, x - 8, y));
    let col = match ch {
        '!' => 0xffd84040,
        '♥' => 0xfff05070,
        '★' => 0xfff0b020,
        _ => 0xff4a3040,
    };
    if let Some(g) = art::font::GLYPHS.get(&ch) {
        let s = c.get("g", &[ch as u32], || g.clone());
        c.push(17001, quad(s, x - s.w as i32 / 2, y + 3).flat(col))
    }
}
/// Tool sprite, offset from the feet, mirrored?, layer (negative = behind).
fn swing(c: &mut Dc, w: &World, tool: ItemId, f: u8, dir: Dir) -> (Sp, i32, i32, bool, i32) {
    let tier = w.p.tier(tool.key()) as u32;
    let can = tool.key() == "can";
    // rotate a quarter turn at a time in the plane of the swing
    let ang = if can { [0.0, 0.25, 0.45][f as usize] } else { [-1.4, -0.2, 0.9][f as usize] };
    let sp = c.get("swing", &[tool.0 as u32, tier, f as u32], || {
        let im = art::items::tool(tool.key(), tier as u8);
        im.rotated(ang, 26)
    });
    let (dx, dy, fl, z) = match dir {
        Dir::Right => ([-12, 2, 4][f as usize], [-46, -38, -24][f as usize], false, 1),
        Dir::Left => ([-14, -28, -30][f as usize], [-46, -38, -24][f as usize], true, 1),
        Dir::Down => (-10, [-48, -36, -20][f as usize], false, 1),
        Dir::Up => (-10, [-46, -50, -44][f as usize], false, -1),
    };
    (sp, dx, dy, fl, z)
}
fn arc(d: Dir) -> Img {
    let mut im = Img::new(48, 48);
    let a0 = match d {
        Dir::Right => 0.0f32,
        Dir::Down => FRAC_PI_2,
        Dir::Left => PI,
        Dir::Up => -FRAC_PI_2,
    };
    for y in 0..48 {
        for x in 0..48 {
            let (dx, dy) = (x as f32 - 23.5, y as f32 - 23.5);
            let r = (dx * dx + dy * dy).sqrt();
            let mut a = dy.atan2(dx) - a0;
            while a > PI {
                a -= TAU
            }
            while a < -PI {
                a += TAU
            }
            let k = 1.0 - (a / 1.15).abs();
            if k <= 0.0 {
                continue;
            }
            let inner = 22.0 - 8.0 * k;
            if r < 22.5 && r > inner {
                im.set(x, y, if r > 20.5 { 0xe0ffffff } else { 0x90e8f4ff })
            }
        }
    }
    im
}
fn fish_shadow(size: u8, a: u32, wag: u32) -> Img {
    let mut im = Img::new(24, 24);
    let an = a as f32 / 16.0 * TAU;
    let (l, th) = [(4.5, 1.8), (6.5, 2.5), (9.0, 3.4)][size as usize];
    let (c, s) = (an.cos(), an.sin());
    for y in 0..24 {
        for x in 0..24 {
            let (dx, dy) = (x as f32 - 11.5, y as f32 - 11.5);
            let (u, v) = (dx * c + dy * s, -dx * s + dy * c);
            let body = (u / l).powi(2) + (v / th).powi(2) < 1.0;
            let tw = wag as f32 * 2.0 - 1.0;
            let tail = u < -l + 1.0 && u > -l - 3.0 && (v - tw * 0.8).abs() < (-l + 1.6 - u) * 0.8;
            if body || tail {
                im.set(x, y, 0x70203058)
            }
        }
    }
    im
}
