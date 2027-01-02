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
use std::f32::consts::{PI, TAU};

mod angling;
mod animals;
mod bits;
mod duel;
mod eel;
mod fight;
mod ground;
mod light;
mod lots;
mod people;
mod plots;
mod scenery;
mod strzyga;
mod tools;
mod weather;
mod wild;
use angling::*;
pub use light::*;
pub use people::look_of;
use people::*;
use plots::Stir;
pub use wild::{passing, Daypart};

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

/// A number that floats up from where a blow landed.
#[derive(Clone, Debug)]
pub struct Num {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub text: String,
    pub col: u32,
}

/// How the world looks: the camera, and everything that is only for show. Nothing in it is saved, and no rule asks it.
pub struct View {
    /// Where the Bellkeeper's head has been, newest first, and which way you are from her.
    trail: Vec<(f32, f32)>,
    seen_x: f32,
    /// The middle of the picture, in world pixels.
    pub cam: (f32, f32),
    /// What the camera looks at instead of you, in world pixels.
    pub gaze: Option<(f32, f32)>,
    /// The building you're choosing a place for.
    pub lay: Option<lots::Lay>,
    /// Sparks, leaves, splashes and smoke.
    pub bits: Vec<Bit>,
    pub nums: Vec<Num>,
    /// What, where, for how long already, how big, and the colour.
    pub marks: Vec<(fight::Mark, f32, f32, f32, f32, u32)>,
    /// Sparks from one monster to another.
    pub arcs: Vec<((f32, f32), (f32, f32), f32)>,
    /// What has just happened to which tile of soil, and how long ago.
    plots: Vec<((i32, i32), Stir, f32)>,
    /// The tile last stood on.
    trod: (MapId, (i32, i32)),
    pub shake: f32,
    pub flash: f32,
    /// Signs over people's heads: who, which, and for how long already.
    pub emotes: Vec<(usize, char, f32)>,
    /// The ground of this map, baked into one picture.
    pub ground: Img,
    /// Changes whenever `ground` does.
    pub ground_id: u64,
    wet: Vec<u8>,
    seed: u32,
    ground_key: Ground,
    /// Which tiles of path were up when the ground was drawn, and the next drawing of it if one is under way.
    lifted: usize,
    /// Counts arrivals, so that small things can differ from one to the next.
    visit: i32,
    /// Birds put up from a bath since then: which, and when.
    flown: Vec<((i32, i32), f32)>,
    wild: wild::Wild,
    redraw: Option<(usize, std::thread::JoinHandle<Img>)>,
    /// Get the maps next door ready before they are walked into. The game does; tests and pictures don't need to.
    pub ahead: bool,
    /// Ground drawn already, most recent last, and the one being drawn ahead of time.
    kept: Vec<(Ground, usize, Img)>,
    next: Option<(Ground, usize, std::thread::JoinHandle<Img>)>,
    snap: bool,
    pub leaf_t: f32,
    pub hide_player: bool,
    /// Something on screen moved during the last frame.
    pub busy: bool,
    /// Only others are moving: half the frame rate is plenty.
    pub stir: bool,
    /// The time to the instant, for what flies, runs or falls. Drawings that only change now and then go by the other clock.
    pub now: f32,
    /// Nothing is being saved: let falling things fall evenly too.
    pub smooth: bool,
}

/// Which drawing of the ground: map, season, and the floor and day in the mine.
type Ground = (Option<MapId>, usize, u32, u32);
/// How many maps' ground is kept. A big one takes ten megabytes.
const KEEP: usize = 5;
/// How much of the bottom of the screen the toolbar takes up.
const BAR: f32 = 34.0;

impl Default for View {
    fn default() -> Self {
        View {
            cam: (0.0, 0.0),
            gaze: None,
            lay: None,
            bits: vec![],
            nums: vec![],
            marks: vec![],
            arcs: vec![],
            plots: vec![],
            trod: (MapId::Void, (0, 0)),
            shake: 0.0,
            flash: 0.0,
            emotes: vec![],
            ground: Img::new(16, 16),
            ground_id: 0,
            wet: vec![],
            seed: 1,
            ground_key: (None, 9, 0, 0),
            lifted: 0,
            visit: 0,
            flown: vec![],
            wild: Default::default(),
            redraw: None,
            ahead: false,
            kept: vec![],
            next: None,
            snap: true,
            leaf_t: 0.0,
            hide_player: false,
            trail: vec![],
            seen_x: 0.0,
            busy: false,
            stir: false,
            now: 0.0,
            smooth: false,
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
    /// Down the mine, where lamplight throws the shadows.
    deep: bool,
    /// Out of doors.
    open: bool,
    /// Leafy things that may stand in front of others, how much of a thing and of a person they cover before they thin
    /// out, in hundredths, and what they may hide: which line it stands on and where it is.
    leafy: Vec<(usize, i32, i32)>,
    small: Vec<(i32, [i32; 4], bool)>,
}

impl Dc<'_> {
    fn seen(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        x + w > self.cx && y + h > self.cy && x < self.cx + self.w && y < self.cy + self.h
    }
    /// In sight, or near enough for its shadow to be: low sun throws one a long way to the side.
    fn near(&self, x: i32, y: i32, w: i32, h: i32) -> bool {
        let far = if self.sun.dark > 0 { (h as f32 * self.sun.lean) as i32 } else { 0 };
        self.seen(x + far.min(0), y, w + far.abs(), h)
    }
    fn get(&mut self, tag: &str, n: &[u32], f: impl FnOnce() -> Img) -> Sp {
        self.a.get(key(tag, n), f)
    }
    /// World-space quad with an explicit sort line.
    fn push(&mut self, z: i32, q: Quad) {
        self.items.push((z, Quad { x: q.x - self.cx as i16, y: q.y - self.cy as i16, ..q }))
    }
    /// The last thing drawn can hide others behind its leaves.
    fn leaves(&mut self, things: i32, people: i32) {
        self.leafy.push((self.items.len() - 1, things, people))
    }
    /// The last thing drawn is worth seeing through leaves.
    fn worth(&mut self) {
        if let Some((z, q)) = self.items.last() {
            self.small.push((*z, [q.x, q.y, q.w, q.h].map(i32::from), false))
        }
    }
    /// So is somebody standing here.
    fn someone(&mut self, x: i32, y: i32, tall: i32) {
        self.small.push((y, [x - 6 - self.cx, y - tall - self.cy, 12, tall], true))
    }
    /// Leaves thin out where they stand in front of something worth seeing.
    fn part(&mut self) {
        for &(i, things, people) in &self.leafy {
            let (z, q) = self.items[i];
            let [l, t, w, h] = [q.x, q.y, q.w, q.h].map(i32::from);
            let hides = self.small.iter().any(|&(y, [a, b, c, d], person)| {
                let wide = (l + w).min(a + c) - l.max(a);
                let high = (t + h).min(b + d) - t.max(b);
                y < z && wide > 0 && high > 0 && wide * high * 100 > c * d * if person { people } else { things }
            });
            if hides {
                let a = (q.tint >> 24) * 0x80 / 255;
                self.items[i].1.tint = q.tint & 0xff_ffff | a << 24
            }
        }
    }
    /// Indoors, the top of a wall is nearer than what stands beside or against it, so it hides whatever sticks out past it.
    fn tuck(&mut self, m: &Map) {
        let top = |x: i32, y: i32| art::terrain::wall_top(m, x, y);
        for (z, q) in &mut self.items {
            if q.w != q.sw || q.h != q.sh || *z > 16000 {
                continue;
            }
            let (l, t) = (q.x as i32 + self.cx, q.y as i32 + self.cy);
            let mid = l + q.w as i32 / 2;
            // the line on the floor that it stands along
            let foot = if *z > -20000 { *z } else { t + q.h as i32 / 2 };
            if top(mid, foot) || m.at(mid.div_euclid(16), foot.div_euclid(16)) == G::Void {
                continue;
            }
            let left = (l..mid).rev().find(|x| top(*x, foot)).map_or(0, |x| x + 1 - l) as i16;
            let right = (mid..l + q.w as i32).find(|x| top(*x, foot)).map_or(0, |x| l + q.w as i32 - x) as i16;
            q.sx += if q.flags & 2 == 0 { left } else { right };
            q.x += left;
            q.w -= left + right;
            q.sw = q.w;
            // chimney breasts and stove pipes go up through the ceiling, not over it
            if *z > -20000 && (t < 3 || m.at(mid.div_euclid(16), foot.div_euclid(16)) == G::Wall) {
                let up = (t..foot).rev().find(|y| top(mid, *y)).map_or(0, |y| y + 1 - t) as i16;
                q.sy += up;
                q.y += up;
                q.h -= up;
                q.sh = q.h
            }
        }
    }
    /// The rails of a fence up to the post above, if it goes on that way.
    fn fence_run(&mut self, ties: u8, x: i32, y: i32, z: i32, col: u32) {
        if ties & 4 != 0 {
            let sp = self.get("fencerun", &[col], || art::props::fence_run(col));
            self.push(z - 1, quad(sp, x * 16 + 6, y * 16 - 13))
        }
    }

    /// Standing on a tile footprint: bottom-centre anchored.
    /// Something standing on the ground there. False if it is out of sight and wasn't drawn.
    fn stand(&mut self, s: Sp, tx: i32, ty: i32, w: i32, h: i32, z: i32, tint: u32) -> bool {
        let x = tx * 16 + w * 8 - s.w as i32 / 2;
        let y = (ty + h) * 16 - s.h as i32;
        if z > -20000 {
            self.rest(tx * 16 + w * 8, (ty + h) * 16, (w * 16).max(s.w as i32 - 8));
            self.cast(s, x, y + s.h as i32 - 1, false)
        }
        let seen = self.seen(x, y, s.w as i32, s.h as i32);
        if seen {
            self.push(z, quad(s, x, y).tint(tint))
        }
        seen
    }
}

/// How the tile under the pointer, or the one ahead, is marked.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Something is about to be put down here.
    Place,
    /// A hoe or a can would work here.
    Tend,
    /// A click here does something.
    Hover,
}

impl View {
    /// What falling things go by.
    fn even(&self, t: f32) -> f32 {
        if self.smooth {
            self.now
        } else {
            (t * 15.0).floor() / 15.0
        }
    }
    /// A new one for another world.
    pub fn fresh(&self) -> View {
        View { ahead: self.ahead, ..Default::default() }
    }
    /// Forgets what was in the air, as when you go through a door.
    pub fn reset(&mut self) {
        self.snap = true;
        self.bits.clear();
        self.nums.clear();
        self.marks.clear();
        self.arcs.clear();
        self.plots.clear()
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
        let (mut px, mut py) = self.gaze.unwrap_or((w.p.x, w.p.y - 12.0));
        if let Some(s) = &w.scene {
            if let Some(a) = s.line.as_ref().and_then(|l| l.who.as_ref()).and_then(|id| s.actors.iter().find(|a| &a.id == id)) {
                px = (px + a.x) / 2.0;
                py = (py + a.y - 12.0) / 2.0
            }
        }
        // the one worth watching is kept in the picture, as tall as she is
        let boss = w.mine.as_ref().filter(|m| w.p.map == MapId::Mine && m.kind == sim::mine::FloorKind::Under);
        if let Some(b) = boss.and_then(|m| m.mons.first()).filter(|_| w.scene.is_none()) {
            px += (b.x - px).clamp(-150.0, 150.0) * 0.4;
            py += (b.y - 40.0 - py).clamp(-150.0, 60.0) * 0.45
        }
        if let Some((x, y)) = w.scene.as_ref().and_then(|s| s.look) {
            (px, py) = (x, y - 12.0);
            // a scene may look past the bottom of a room, so that the talk doesn't hide anybody
            if !w.p.map.outdoor() && mh > vh as f32 {
                return (f(px, vw as f32, mw), py.max(vh as f32 / 2.0));
            }
        }
        // the way out of a room is at the bottom of it, so rooms are kept clear of the toolbar
        let bar = if w.p.map.outdoor() || w.p.map == MapId::Mine { 0.0 } else { BAR };
        (f(px, vw as f32, mw), f(py, vh as f32 - bar, mh) + bar / 2.0)
    }
    fn which(w: &World, id: MapId) -> Ground {
        (
            Some(id),
            if id.outdoor() { w.season() } else { 0 },
            (w.mine.as_ref().map_or(0, |m| m.floor) + w.drain_look() * 1000) * (id == MapId::Mine) as u32
                + (id == MapId::Fen && w.flag("fen_low")) as u32 * (1 + w.reed as u32),
            // a house with another room in it is another house
            w.day * (id == MapId::Mine) as u32 + w.p.house as u32 * (id == MapId::FarmHouse) as u32,
        )
    }
    fn lifted(w: &World, id: MapId) -> usize {
        if id == MapId::FarmHouse {
            // new paper on the walls, or a new room
            let d = w.home.decor.iter().fold(0, |k, d| k * 101 + d.paper as usize * 10 + d.floor as usize);
            return d;
        }
        if id != MapId::Farm {
            return 0;
        }
        w.lifted.iter().fold(0, |k, t| art::canvas::hash(t.0, t.1, k as u32) as usize + 1)
    }
    fn keep(&mut self, k: Ground, lifted: usize, im: Img) {
        self.kept.retain(|g| g.0 .0 != k.0);
        self.kept.push((k, lifted, im));
        if self.kept.len() > KEEP {
            self.kept.remove(0);
        }
    }
    /// Whether the ground of a map is drawn already.
    pub fn ready(&self, w: &World, m: MapId) -> bool {
        self.kept.iter().any(|g| (g.0, g.1) == (Self::which(w, m), Self::lifted(w, m)))
    }
    /// Draw the ground of somewhere you could walk to from here, one at a time, on a thread of its own.
    fn look_ahead(&mut self, w: &World) {
        if let Some((k, l, job)) = self.next.take_if(|n| n.2.is_finished()) {
            if let Ok(im) = job.join() {
                self.keep(k, l, im)
            }
        }
        if self.next.is_some() || self.redraw.is_some() {
            return;
        }
        let want = w.map(w.p.map).warps.iter().map(|p| p.to).filter(|m| m.outdoor() && *m != w.p.map);
        let todo = want.map(|m| (Self::which(w, m), Self::lifted(w, m), m));
        let Some((k, l, m)) = todo.into_iter().find(|t| !self.kept.iter().any(|g| (g.0, g.1) == (t.0, t.1))) else { return };
        let (map, season) = (w.ground(m).into_owned(), k.1);
        self.next = Some((k, l, std::thread::spawn(move || art::terrain::bake_quietly(&map, season))))
    }
    /// Draws the ground again if the map, the season or the soil has changed, and otherwise does nothing.
    fn bake(&mut self, w: &World) {
        let id = w.p.map;
        let m = w.map(id);
        let k = Self::which(w, id);
        let lifted = Self::lifted(w, id);
        let ground = if k != self.ground_key {
            if k.0 != self.ground_key.0 {
                self.visit = art::canvas::hash(self.visit + 1, w.day as i32, w.min as u32) as i32 & 0xffff;
                self.flown.clear()
            }
            self.redraw = None;
            let old = std::mem::replace(&mut self.ground, Img::new(1, 1));
            if self.ground_key.0.is_some_and(|m| m.outdoor()) {
                self.keep(self.ground_key, self.lifted, old)
            }
            self.lifted = lifted;
            // drawn before, or being drawn now, or not at all yet
            if let Some((key, l, job)) = self.next.take_if(|n| (n.0, n.1) == (k, lifted) || n.2.is_finished()) {
                if let Ok(im) = job.join() {
                    self.keep(key, l, im)
                }
            }
            match self.kept.iter().position(|g| (g.0, g.1) == (k, lifted)) {
                Some(i) => self.kept.remove(i).2,
                None => art::terrain::bake(&w.ground(id), k.1),
            }
        } else if let Some((n, job)) = self.redraw.take_if(|r| r.1.is_finished()) {
            let Ok(im) = job.join() else { return };
            self.lifted = n;
            im
        } else {
            // drawing a whole map takes longer than a frame, so a path that's taken up fades out once it's ready
            if self.redraw.is_none() && self.lifted != lifted {
                let (m, season) = (w.ground(id).into_owned(), k.1);
                self.redraw = Some((lifted, std::thread::spawn(move || art::terrain::bake(&m, season))))
            }
            self.seen_x = w.p.x;
            self.busy |= self.redraw.is_some();
            if self.ahead {
                self.look_ahead(w)
            }
            return;
        };
        self.ground_key = k;
        self.ground = ground;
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
    /// The same, for something the interface draws there.
    pub fn world_to_ui(&self, f: &Frame, x: f32, y: f32) -> (i32, i32) {
        f.to_ui(self.world_to_screen(f, x, y))
    }
    pub fn screen_to_world(&self, f: &Frame, x: i32, y: i32) -> (f32, f32) {
        (x as f32 - (f.w / 2) as f32 + self.cam.0.round(), y as f32 - (f.h / 2) as f32 + self.cam.1.round())
    }
    /// Draw everything. `t` is the quantised animation clock, `target` the tile under the cursor.
    /// Ease the camera to where it should be, or jump if that is far off.
    fn follow(&mut self, w: &World, f: &Frame, dt: f32) {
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
    }

    /// The whole picture of the world: ground, everything standing on it from back to front, weather and light.
    pub fn draw(&mut self, w: &World, atlas: &mut Atlas, f: &mut Frame, t: f32, dt: f32, target: Option<((i32, i32), Mark)>) {
        self.bake(w);
        self.follow(w, f, dt);
        let ticks = (t * 8.0) as u32;
        let shake = if self.shake > 0.0 { ((ticks % 2) as i32 * 2 - 1) * (self.shake * 3.0).ceil() as i32 } else { 0 };
        let (cx, cy) = (self.cam.0.round() as i32 - f.w / 2 + shake, self.cam.1.round() as i32 - f.h / 2);
        let id = w.p.map;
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
            deep: id == MapId::Mine,
            open: id.outdoor(),
            leafy: vec![],
            small: vec![],
        };

        self.liquid(w, &mut c, f, season, t);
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

        if id.tilled() {
            self.field(w, &mut c, ticks)
        }
        self.props(w, &mut c, season, lit, dusk, t);
        self.objects(w, &mut c, season, lit, t);
        self.drops(w, &mut c);
        self.people(w, &mut c, t);
        if let Some(s) = &w.scene {
            self.staging(w, s, &mut c, season, t)
        }
        if let Some(mine) = &w.mine {
            if id == MapId::Mine {
                self.monsters(mine, &mut c, t)
            }
        }
        let phase = if hour > down + 0.7 || hour < up - 0.5 {
            Daypart::Night
        } else if dusk {
            Daypart::Dusk
        } else {
            Daypart::Day
        };
        self.insects(w, &mut c, self.now);
        weather::shooting(w, &mut c, (cx, cy), (f.w, f.h), t);
        self.critters(w, &mut c, self.now, season, phase);

        if let Some((at, good)) = target {
            Self::marker(w, &mut c, at, good)
        }
        self.ghost(&mut c, season);
        if let Some(fi) = &w.fishing {
            self.fishing(w, fi, &mut c, t)
        }
        self.specks(&mut c);
        self.marks(&mut c);
        if !id.outdoor() && id != MapId::Mine {
            c.tuck(w.map(id))
        }
        if w.scene.is_none() {
            c.part()
        }
        c.items.sort_by_key(|i| i.0);
        f.world.extend(c.items.iter().map(|i| i.1));

        if out && (!night || w.scene.as_ref().is_some_and(|s| s.sky.is_some())) {
            weather::draw(w, c.a, f, (cx, cy), season, self.even(t))
        }
        let gloom = w.scene.as_ref().map_or(0.0, |s| s.duel.gloom);
        let amb = mix(ambient(w, hour, night), 0xff2c_3448, gloom);
        f.ambient = amb & 0xffffff;
        let bright = (amb >> 16 & 255) + (amb >> 8 & 255) + (amb & 255);
        if bright < 640 {
            let (px, py) = (w.p.x as i32, w.p.y as i32 - 12);
            if id == MapId::Mine && gloom > 0.3 {
                c.light(px, py, 46, 0xffd8a0, 110)
            } else if id == MapId::Mine {
                c.light(
                    px,
                    py,
                    if w.charm("carbide_lamp") { 158 } else { 118 }
                        + if w.trick(sim::wear::Trick::Lamp) { 40 } else { 0 }
                        + w.p.buff("light") * 40,
                    0xffd8a0,
                    190,
                )
            } else if bright < 480 {
                c.light(px, py, 54, 0xffd8a0, 90)
            }
        }
        if bright < 700 || id == MapId::Mine {
            f.lights = std::mem::take(&mut c.lights)
        }
        if let Some(s) = w.scene.as_ref().filter(|s| s.duel.zoom > 1.0) {
            self.closer(f, s.duel.zoom, s.duel.focus)
        }
        if self.flash > 0.0 {
            let wh = c.a.white;
            f.ui.push(quad(wh, 0, 0).size(f.uw, f.uh).flat(((self.flash.min(1.0) * 220.0) as u32) << 24 | 0xfff8e8))
        }
        self.numbers(c.a, f);
    }
}
