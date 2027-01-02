//! Insects, where they live, and catching them in a net. `data/bugs.txt`.
//!
//! They throw dice of their own, so that whether there is a butterfly about changes nothing else.
use crate::data::*;
use crate::map::*;
use crate::rng::Rng;
use crate::world::*;
use std::f32::consts::TAU;
use std::sync::LazyLock;

crate::named! { /// How an insect gets about.
Way:
    Flit, Glow, Dart, Crawl, Hop, Skim,
}
impl Way {
    /// It goes over whatever is in the way.
    pub fn flies(self) -> bool {
        matches!(self, Way::Flit | Way::Glow | Way::Dart)
    }
}

/// A line of `bugs.txt`.
pub struct BugDef {
    pub item: ItemId,
    pub places: Vec<String>,
    pub seasons: [bool; 4],
    /// When it's about, in minutes since midnight.
    pub hours: (u32, u32),
    /// It stays at home in the rain.
    pub dry: bool,
    pub way: Way,
    /// How many of them there are, against the others.
    pub odds: u32,
}

/// One insect, somewhere near you.
#[derive(Clone, Debug)]
pub struct Bug {
    /// Its place in `BUGS`.
    pub def: usize,
    pub x: f32,
    pub y: f32,
    /// Where it lives, and never goes far from.
    pub home: (f32, f32),
    /// The way it's going, in radians.
    pub a: f32,
    /// Seconds until it thinks again.
    pub t: f32,
    pub still: bool,
    /// Seconds left of being frightened.
    pub scared: f32,
}

/// The insects where you are.
#[derive(Clone, Debug, Default)]
pub struct Swarm {
    pub bugs: Vec<Bug>,
    /// The map and, in the mine, the floor that they're for.
    at: Option<(MapId, u32)>,
    dice: Option<Rng>,
    /// Seconds until another may turn up.
    next: f32,
    was: (f32, f32),
}

pub static BUGS: LazyLock<Vec<BugDef>> = LazyLock::new(|| {
    script(include_str!("../data/bugs.txt"))
        .map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            let hour = |s: &str| s.parse::<u32>().unwrap() * 60;
            BugDef {
                item: it(f[0]),
                places: f[1].split(',').map(String::from).collect(),
                seasons: ['S', 'U', 'F', 'W'].map(|c| f[2].contains(c)),
                hours: (hour(f[3]), hour(f[4])),
                dry: f[5] == "dry",
                way: Way::named(f[6]).unwrap_or_else(|| panic!("bugs: {l}")),
                odds: f[7].parse().unwrap(),
            }
        })
        .collect()
});

/// How far the net reaches from where it comes down.
const REACH: f32 = 19.0;
/// Nearer than this, something that can hear you coming makes off.
const SHY: f32 = 20.0;
/// An insect never goes further from home than this.
const ROAM: f32 = 44.0;

fn tile(x: f32, y: f32) -> (i32, i32) {
    ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
}

impl World {
    /// Would this insect be about at this hour, on this sort of day?
    pub fn bug_about(&self, d: &BugDef) -> bool {
        let now = self.min as u32;
        d.seasons[self.season()] && d.hours.0 <= now && now < d.hours.1 && !(d.dry && self.raining() && !self.is_under())
    }
    fn is_bug_home(&self, d: &BugDef, x: i32, y: i32) -> bool {
        let m = self.p.map;
        let map = self.map(m);
        let open = |x: i32, y: i32| map.inside(x, y) && !self.tile_blocked(m, x, y, false) && map.at(x, y) != G::Water;
        let stretch = if self.in_drains() { 1 } else { map.biome };
        d.places.iter().any(|p| match p.as_str() {
            "grass" => m.outdoor() && matches!(map.at(x, y), G::Grass | G::Meadow) && open(x, y),
            "wood" => {
                m.outdoor()
                    && matches!(map.at(x, y), G::Grass | G::Meadow)
                    && open(x, y)
                    && (-1..=1).any(|a| {
                        (-1..=1).any(|b| {
                            matches!(self.obj(m, x + a, y + b), Some(crate::world::Obj::Tree { .. }))
                                || map.props.iter().any(|q| q.kind.ends_with("tree") && q.covers(x + a, y + b))
                        })
                    })
            }
            // near enough to the bank for a net
            "water" => {
                m.outdoor()
                    && map.at(x, y) == G::Water
                    && !self.frozen(m)
                    && (-2..=2).any(|a: i32| (-2..=2).any(|b: i32| a.abs() + b.abs() <= 2 && open(x + a, y + b)))
            }
            p => match p.strip_prefix("mine") {
                Some(b) => m == MapId::Mine && stretch.to_string() == b && map.at(x, y) == G::CaveFloor && open(x, y),
                None => m.key() == p && open(x, y),
            },
        })
    }
    /// Puts one insect somewhere that suits it, out of sight if there's somebody to see it arrive.
    fn hatch(&mut self, r: &mut Rng, far: f32) {
        let about: Vec<usize> = (0..BUGS.len()).filter(|k| self.bug_about(&BUGS[*k])).collect();
        let sum: u32 = about.iter().map(|k| BUGS[*k].odds).sum();
        let (w, h) = (self.map(self.p.map).w, self.map(self.p.map).h);
        for _ in 0..12 {
            let mut n = r.below(sum.max(1) as usize) as u32;
            let Some(&k) = about.iter().find(|k| {
                let o = BUGS[**k].odds;
                let hit = n < o;
                n = n.saturating_sub(o);
                hit
            }) else {
                return;
            };
            for _ in 0..24 {
                let (tx, ty) = (r.below(w as usize) as i32, r.below(h as usize) as i32);
                let (x, y) = (tx as f32 * TILE + 8.0, ty as f32 * TILE + 8.0);
                if (x - self.p.x).hypot(y - self.p.y) < far || !self.is_bug_home(&BUGS[k], tx, ty) {
                    continue;
                }
                let b = Bug { def: k, x, y, home: (x, y), a: r.f() * TAU, t: r.f() * 2.0, still: true, scared: 0.0 };
                return self.swarm.bugs.push(b);
            }
        }
    }
    /// Lets the insects in when you arrive, and keeps them moving.
    pub(crate) fn tick_bugs(&mut self, dt: f32) {
        let m = self.p.map;
        if !m.outdoor() && m != MapId::Mine {
            self.swarm.bugs.clear();
            self.swarm.at = None;
            return;
        }
        let here = (m, self.mine.as_ref().map_or(0, |x| x.floor));
        let fresh = self.swarm.at != Some(here);
        let mut r = match self.swarm.dice.take() {
            Some(r) if !fresh => r,
            _ => Rng::mix(&[self.seed, self.day as u64, self.min as u64, m as u64, here.1 as u64, 83]),
        };
        let map = self.map(m);
        let most = match (m, self.season()) {
            (MapId::Mine, _) => 3,
            (_, 3) => 8,
            _ => (map.w * map.h / 260).clamp(6, 16),
        } as usize;
        if fresh {
            self.swarm.bugs.clear();
            self.swarm.at = Some(here);
            self.swarm.was = (self.p.x, self.p.y);
            for _ in 0..most {
                self.hatch(&mut r, 40.0)
            }
        }
        self.swarm.next -= dt;
        if self.swarm.next <= 0.0 {
            self.swarm.next = 3.0;
            // those whose hour is over slip away when nobody is looking
            let (x, y) = (self.p.x, self.p.y);
            let mut all = std::mem::take(&mut self.swarm.bugs);
            all.retain(|b| (b.x - x).hypot(b.y - y) < 260.0 || self.bug_about(&BUGS[b.def]));
            self.swarm.bugs = all;
            if self.swarm.bugs.len() < most {
                self.hatch(&mut r, 260.0)
            }
        }
        let (px, py) = (self.p.x, self.p.y);
        let moving = (px - self.swarm.was.0).hypot(py - self.swarm.was.1) > dt * 20.0;
        self.swarm.was = (px, py);
        let mut all = std::mem::take(&mut self.swarm.bugs);
        for b in &mut all {
            let way = BUGS[b.def].way;
            if moving && !matches!(way, Way::Crawl | Way::Glow) && (b.x - px).hypot(b.y - py) < SHY {
                b.scared = 0.7
            }
            self.move_bug(b, way, &mut r, dt)
        }
        self.swarm.bugs = all;
        self.swarm.dice = Some(r)
    }
    /// One insect goes about its business: it rests, wanders near home, and runs from you when it has been frightened.
    fn move_bug(&self, b: &mut Bug, way: Way, r: &mut Rng, dt: f32) {
        b.t -= dt;
        b.scared = (b.scared - dt).max(0.0);
        let away = (b.home.0 - b.x).hypot(b.home.1 - b.y);
        if b.scared > 0.0 {
            b.a = (b.y - self.p.y).atan2(b.x - self.p.x) + (b.scared * 9.0).sin() * 0.5;
            b.still = false
        } else if b.t <= 0.0 {
            let (rest, go) = match way {
                Way::Flit | Way::Glow => (0.15, 1.6),
                Way::Dart => (0.6, 0.35),
                Way::Crawl => (0.5, 1.8),
                Way::Hop => (0.0, 0.3),
                Way::Skim => (0.0, 0.25),
            };
            // a hop, and then a good long sit
            b.still = if matches!(way, Way::Hop | Way::Skim) { !b.still } else { r.chance(rest) };
            b.t = if b.still { 0.8 + r.f() * 1.8 } else { go * (0.6 + r.f() * 0.8) };
            b.a = if away > ROAM { (b.home.1 - b.y).atan2(b.home.0 - b.x) } else { b.a + (r.f() - 0.5) * 3.4 }
        }
        if b.still {
            return;
        }
        let pace = match way {
            Way::Flit => 17.0,
            Way::Glow => 9.0,
            Way::Dart => 70.0,
            Way::Crawl => 6.0,
            Way::Hop => 62.0,
            Way::Skim => 48.0,
        } * if b.scared > 0.0 && way != Way::Crawl { 2.2f32.min(95.0 / 17.0) } else { 1.0 };
        let (x, y) = (b.x + b.a.cos() * pace * dt, b.y + b.a.sin() * pace * dt * 0.8);
        let (tx, ty) = tile(x, y);
        let m = self.p.map;
        let wet = self.map(m).at(tx, ty) == G::Water;
        let ok = self.map(m).inside(tx, ty)
            && match way {
                Way::Skim => wet,
                w if w.flies() => true,
                _ => !wet && !self.tile_blocked(m, tx, ty, false),
            };
        if ok {
            (b.x, b.y) = (x, y)
        } else {
            b.a += TAU * 0.4
        }
    }

    /// Where the net would come down.
    fn net_at(&self) -> (f32, f32) {
        let (dx, dy) = self.p.dir.v();
        (self.p.x + dx as f32 * 15.0, self.p.y - 2.0 + dy as f32 * 14.0)
    }
    /// Is there anything in front of the net?
    pub(crate) fn nettable(&self) -> bool {
        let (x, y) = self.net_at();
        self.swarm.bugs.iter().any(|b| (b.x - x).hypot(b.y - y) < REACH)
    }
    /// The net comes down. Whatever is under it goes into the bag; whatever isn't has been warned.
    pub(crate) fn net(&mut self) -> bool {
        let (x, y) = self.net_at();
        let mut all = std::mem::take(&mut self.swarm.bugs);
        let mut got = vec![];
        all.retain_mut(|b| {
            let far = (b.x - x).hypot(b.y - y);
            if far < REACH && self.p.has_room(&Stack::new(BUGS[b.def].item, 1)) {
                got.push(b.def);
                return false;
            }
            if far < 54.0 {
                b.scared = 1.1
            }
            true
        });
        self.swarm.bugs = all;
        for k in &got {
            let d = &BUGS[*k];
            self.give(Stack::new(d.item, 1));
            self.count("bugs", 1);
            self.xp(S_FORAGE, 6 + d.item.def().price as u32 / 12)
        }
        !got.is_empty()
    }
    /// Harness helper: one of these, sitting still at a point.
    pub fn set_bug(&mut self, id: &str, x: f32, y: f32) {
        let def = BUGS.iter().position(|b| b.item == it(id)).unwrap();
        self.swarm.at = Some((self.p.map, self.mine.as_ref().map_or(0, |m| m.floor)));
        self.swarm.next = 1e9;
        self.swarm.was = (self.p.x, self.p.y);
        self.swarm.bugs.push(Bug { def, x, y, home: (x, y), a: 0.0, t: 1e9, still: true, scared: 0.0 })
    }
}
