//! What comes loose from trees, rocks and beasts lies on the ground until somebody with room for it walks by.
use super::*;

/// How long a thing is in the air, in seconds.
pub const HOP: f32 = 0.42;
/// How near you come before a thing finds its way to you.
const REACH: f32 = 26.0;
/// The most that lies about in the whole valley. Past that, the oldest is gone.
const MOST: usize = 400;

/// Something lying on the ground.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drop {
    pub map: MapId,
    pub x: f32,
    pub y: f32,
    /// Where it came loose.
    pub from: (f32, f32),
    /// Seconds since then.
    pub t: f32,
    /// How fast it is coming to you, if it is.
    pub pull: f32,
    pub what: Stack,
}
impl Drop {
    /// Where to draw it, and how high above that.
    pub fn at(&self) -> (f32, f32, f32) {
        let u = (self.t / HOP).min(1.0);
        let hop = if u < 1.0 { (u * std::f32::consts::PI).sin() * 15.0 } else { 0.0 };
        (self.from.0 + (self.x - self.from.0) * u, self.from.1 + (self.y - self.from.1) * u, hop)
    }
}

impl World {
    /// Something comes loose at this tile of the map you are on.
    pub(crate) fn drop_at(&mut self, x: i32, y: i32, s: Stack) {
        self.drop_px(x as f32 * TILE + 8.0, y as f32 * TILE + 10.0, s)
    }
    /// Scatters a heap around a point, in pixels, and never into water or a wall.
    pub(crate) fn drop_px(&mut self, x: f32, y: f32, s: Stack) {
        let m = self.p.map;
        let free = |w: &World, x: f32, y: f32| {
            let (a, b) = ((x / TILE).floor() as i32, (y / TILE).floor() as i32);
            !w.tile_blocked(m, a, b, false) && w.map(m).at(a, b) != G::Water
        };
        // a big heap falls apart into a few
        let heaps = s.n.min(if s.n > 6 { 5 } else { 3 });
        for i in 0..heaps {
            let n = s.n / heaps + (i < s.n % heaps) as u32;
            // its own dice, so that where a thing rolls changes nothing else
            let mut r =
                Rng::mix(&[self.drops.len() as u64, x.to_bits() as u64, y.to_bits() as u64, self.min.to_bits() as u64, i as u64]);
            let spot = (0..12).find_map(|k| {
                let far = (7.0 + r.f() * 11.0) * if k > 7 { 0.4 } else { 1.0 };
                let a = r.f() * std::f32::consts::TAU;
                let p = (x + a.cos() * far, y + a.sin() * far * 0.7);
                free(self, p.0, p.1).then_some(p)
            });
            let near = [(0, 1), (-1, 0), (1, 0), (0, -1)].map(|d| (x + d.0 as f32 * TILE, y + d.1 as f32 * TILE));
            let (tx, ty) = spot.or_else(|| near.into_iter().find(|p| free(self, p.0, p.1))).unwrap_or((self.p.x, self.p.y));
            let what = Stack { n, ..s.clone() };
            self.drops.push(Drop { map: m, x: tx, y: ty, from: (x, y), t: 0.0, pull: 0.0, what })
        }
        if self.drops.len() > MOST {
            self.drops.drain(..self.drops.len() - MOST);
        }
    }

    /// Draws what is near enough in to you, and picks it up if there is room.
    pub(crate) fn tick_drops(&mut self, dt: f32) {
        if self.drops.is_empty() {
            self.full = false;
            return;
        }
        let (m, x, y) = (self.p.map, self.p.x, self.p.y - 3.0);
        let mut got = vec![];
        let mut full = false;
        for d in self.drops.iter_mut().filter(|d| d.map == m) {
            d.t += dt;
            let (dx, dy) = (x - d.x, y - d.y);
            let far = dx.hypot(dy);
            if d.t < HOP + 0.12 || far > REACH && d.pull == 0.0 {
                continue;
            }
            if !self.p.has_room(&Stack { n: 1, ..d.what.clone() }) {
                full |= far < REACH;
                d.pull = 0.0;
                continue;
            }
            d.pull = (d.pull + dt * 700.0).min(260.0);
            let go = d.pull * dt;
            if far <= go + 5.0 {
                got.push(d.what.clone());
                d.what.n = 0
            } else {
                (d.x, d.y) = (d.x + dx / far * go, d.y + dy / far * go)
            }
        }
        if !got.is_empty() {
            self.sfx("pickup")
        }
        for s in got {
            self.pocket(s, m)
        }
        self.drops.retain(|d| d.what.n > 0);
        // said once, and not again until you have moved on
        if full && !self.full {
            self.toast("Your bag is full.")
        }
        self.full = full
    }
    /// Into the bag with it. What doesn't fit goes back where it was.
    fn pocket(&mut self, s: Stack, m: MapId) {
        let left = self.p.give(s.clone());
        if s.n > left {
            *self.collection.entry(s.id.key().into()).or_default() += s.n - left;
            self.ev.push(Ev::Got(Stack { n: s.n - left, ..s.clone() }))
        }
        if left > 0 {
            let (x, y) = (self.p.x, self.p.y);
            self.drops.push(Drop { map: m, x, y, from: (x, y), t: HOP, pull: 0.0, what: Stack { n: left, ..s } })
        }
    }
    /// Pick up everything within `far` pixels that there is room for: on leaving a floor of the mine, which won't be there again.
    pub fn sweep(&mut self, far: f32) {
        let (m, x, y) = (self.p.map, self.p.x, self.p.y);
        let (near, rest) =
            std::mem::take(&mut self.drops).into_iter().partition(|d: &Drop| d.map == m && (d.x - x).hypot(d.y - y) <= far);
        self.drops = rest;
        for d in near {
            self.pocket(d.what, m)
        }
    }
}
