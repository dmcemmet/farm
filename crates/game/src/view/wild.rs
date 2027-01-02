//! Wild things: beasts that mind their own business until you come close, and birds passing over.
use super::*;

/// One wild thing on the ground, where it lives, and how long ago it bolted.
struct Beast {
    kind: &'static str,
    coat: u32,
    x: i32,
    y: i32,
    /// When it bolted, from where, and which way.
    gone: Option<(f32, i32, i32, i32)>,
}
/// Wild animals in sight. They are only for show.
#[derive(Default)]
pub(super) struct Wild {
    key: (i32, u32, Daypart),
    beasts: Vec<Beast>,
    /// Who is passing over in each lane: which turn it is, and the middle of the view when it began.
    lanes: [(i32, i32, i32); 2],
}

/// The part of the day, as the wild things have it.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Daypart {
    #[default]
    Day,
    Dusk,
    Night,
}
use Daypart::*;

/// One sort of beast: when it is about, how likely a map is to have it on a day of each season, and how many at most.
type Kin = (&'static str, &'static [Daypart], [f32; 4], i32);
const KIN: [Kin; 7] = [
    ("bird", &[Day], [1.0, 0.9, 0.7, 0.6], 7),
    ("rabbit", &[Day, Dusk], [0.8, 0.6, 0.5, 0.35], 3),
    // busy with its stores in the autumn
    ("squirrel", &[Day], [0.4, 0.4, 0.9, 0.25], 4),
    ("duck", &[Day, Dusk], [0.7, 0.6, 0.5, 0.0], 3),
    // asleep all winter, both of these
    ("frog", &[Day, Dusk, Night], [0.6, 0.7, 0.2, 0.0], 3),
    ("hedgehog", &[Dusk, Night], [0.4, 0.5, 0.6, 0.0], 2),
    ("crab", &[Day, Dusk, Night], [0.5, 0.9, 0.4, 0.0], 4),
];
/// Whether it lives on this map at all, whatever the day.
fn native(id: MapId, kind: &str) -> bool {
    match kind {
        "bird" => true,
        "crab" => matches!(id, MapId::Beach | MapId::Cove),
        "rabbit" | "frog" => !matches!(id, MapId::Beach | MapId::Town | MapId::Cove),
        _ => !matches!(id, MapId::Beach | MapId::Cove),
    }
}
/// Who is about today, and how many. It holds for the whole day, however often you come by.
fn dwellers(id: MapId, day: u32, season: usize, phase: Daypart) -> impl Iterator<Item = (usize, &'static str, i32)> {
    let seed = key(&format!("{id:?}"), &[day]) as u32;
    KIN.iter().enumerate().filter_map(move |(j, &(kind, when, odds, most))| {
        let j2 = j as i32;
        let here = native(id, kind) && when.contains(&phase) && hf(j2, 1, seed) < odds[season];
        let n = 1 + (hf(j2, 2, seed) * most as f32 * odds[season]) as i32;
        here.then_some((j, kind, n.min(most)))
    })
}
/// Who goes over, if anybody: what, how many, how fast, and how high above their shadows. `lane` 0 is for the big ones
/// and flocks and 1 for the small ones, and `pick`, out of twenty, says who it is this time.
pub fn passing(id: MapId, season: usize, phase: Daypart, lane: usize, pick: u32) -> Option<(&'static str, i32, f32, i32)> {
    let sea = matches!(id, MapId::Beach | MapId::Town | MapId::Cove);
    let kind = match (lane, phase, season, pick) {
        (0, Night, _, 0..=2) => "owl",
        (0, Night, ..) => return None,
        (0, Day, _, 10..=17) if sea => "gull",
        (0, Day | Dusk, 0, 0..=5) | (0, Day | Dusk, 1, 0..=8) => "swallow",
        // north in the spring, south in the autumn
        (0, Day, 0, 6..=7) | (0, Day, 2, 0..=5) => "goose",
        (0, Day | Dusk, 2, 6..=9) | (0, Day | Dusk, 3, 0..=6) => "crow",
        (1, Night, 0, 0..=6) | (1, Night, 1, 0..=10) | (1, Night, 2, 0..=4) => "bat",
        (1, Day, 0, 0..=4) | (1, Day, 1, 0..=1) | (1, Day, 2, 0..=4) | (1, Day, 3, 0..=3) => "robin",
        (1, Day, 0, 5..=8) | (1, Day, 1, 5..=9) => "finch",
        (1, Day, _, 10..=12) => "tit",
        _ => return None,
    };
    let more = (pick % 4) as i32;
    Some(match kind {
        "owl" => (kind, 1, 52.0, 60),
        "gull" => (kind, 1 + more, 62.0, 80),
        "swallow" => (kind, 3 + more, 118.0, 70),
        "goose" => (kind, 5 + more, 74.0, 110),
        "crow" => (kind, 2 + more % 3, 70.0, 80),
        "bat" => (kind, 1 + more % 3, 84.0, 40),
        "finch" => (kind, 1 + more % 2, 92.0, 34),
        _ => (kind, 1, 92.0, 34),
    })
}
/// The small birds of a season: 0 robin, 1 tit, 2 finch, which is gone when the leaves turn.
pub(super) fn songbird(season: usize, h: u32) -> u32 {
    h % if season < 2 { 3 } else { 2 }
}

impl View {
    /// Where the wild things live on this map, and whether each has run off.
    pub fn fauna(&self) -> Vec<(&'static str, i32, i32, bool)> {
        self.wild.beasts.iter().map(|b| (b.kind, b.x, b.y, b.gone.is_some())).collect()
    }
    /// Whether this sort of beast would stand here.
    fn suits(w: &World, kind: &str, x: i32, y: i32) -> bool {
        let id = w.p.map;
        let (tx, ty) = (x.div_euclid(16), y.div_euclid(16));
        let g = w.map(id).at(tx, ty);
        match kind {
            // all of a duck has to be on the water
            "duck" => {
                [(-1, 0), (1, 0), (0, -1), (0, 1), (0, 0)]
                    .iter()
                    .all(|d| w.map(id).inside(tx + d.0, ty + d.1) && w.map(id).at(tx + d.0, ty + d.1) == G::Water)
                    && !(-4..5).any(|d| [-3, 3].iter().any(|s| w.map(id).at(tx + s, ty + d) == G::Cliff))
            }
            _ if w.tile_blocked(id, tx, ty, false) => false,
            "crab" => g == G::Sand,
            "bird" => g != G::Water,
            _ => matches!(g, G::Grass | G::Meadow) && !(id == MapId::Farm && w.soil.contains_key(&(tx, ty))),
        }
    }
    /// The nearest water to jump into.
    fn pool_by(w: &World, x: i32, y: i32) -> Option<(i32, i32)> {
        let m = w.map(w.p.map);
        let (tx, ty) = (x.div_euclid(16), y.div_euclid(16));
        [(1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0), (0, 2), (0, -2)]
            .iter()
            .map(|d| (tx + d.0, ty + d.1))
            .find(|&(x, y)| m.inside(x, y) && m.at(x, y) == G::Water)
            .map(|(x, y)| (x * 16 + 8, y * 16 + 10))
    }
    /// Decides who is about, when you arrive and when the light changes.
    fn settle_wild(&mut self, w: &World, season: usize, phase: Daypart) {
        let key = (self.visit, w.day, phase);
        if self.wild.key == key {
            return;
        }
        // when the light changes the ones already out go off in their own time, and others turn up out of sight
        let later = (self.wild.key.0, self.wild.key.1) == (key.0, key.1);
        self.wild.key = key;
        if !later {
            self.wild.beasts.clear()
        }
        let m = w.map(w.p.map);
        let seed = self.visit as u32 ^ w.day.wrapping_mul(977);
        let off = if later { 320.0 } else { 90.0 };
        for (j, kind, n) in dwellers(w.p.map, w.day, season, phase) {
            if self.wild.beasts.iter().any(|b| b.kind == kind) {
                continue;
            }
            for i in 0..n {
                let k = j as i32 * 64 + i;
                // frogs and ducks are choosy, and get more goes at finding a place
                let spot = (0..90).find_map(|t| {
                    let x = (hf(k, t * 2, seed) * m.w as f32 * 16.0) as i32;
                    let y = (hf(k, t * 2 + 1, seed) * m.h as f32 * 16.0) as i32;
                    let ok = Self::suits(w, kind, x, y) && (kind != "frog" || Self::pool_by(w, x, y).is_some());
                    // nobody is caught standing next to the door you come out of
                    (ok && (w.p.x - x as f32).hypot(w.p.y - y as f32) > off).then_some((x, y))
                });
                if let Some((x, y)) = spot {
                    let coat = match kind {
                        "rabbit" if season == 3 => 2,
                        "bird" => songbird(season, hash(k, 7, seed)),
                        _ => hash(k, 7, seed) % 2,
                    };
                    self.wild.beasts.push(Beast { kind, coat, x, y, gone: None })
                }
            }
        }
    }
    /// Moves them and draws them, and sends them off when you come too near.
    pub(super) fn beasts(&mut self, w: &World, c: &mut Dc, t: f32, season: usize, phase: Daypart) {
        self.settle_wild(w, season, phase);
        let mut beasts = std::mem::take(&mut self.wild.beasts);
        // its time is over, and nobody sees it go
        beasts.retain(|b| {
            let up = KIN.iter().any(|k| k.0 == b.kind && k.1.contains(&phase));
            up || b.gone.is_none() && c.seen(b.x - 60, b.y - 50, 120, 90)
        });
        for (i, b) in beasts.iter_mut().enumerate() {
            if let Some((at, x, y, way)) = b.gone {
                let s = t - at;
                if (0.0..6.0).contains(&s) {
                    self.bolt(w, c, b, s, (x, y, way))
                }
                continue;
            }
            if !c.seen(b.x - 60, b.y - 50, 120, 90) {
                continue;
            }
            // it stays a while, moves a little way, and stays again
            let long = 1.7 + hf(i as i32, 3, 95) * 1.6;
            let turn = t / long + hf(i as i32, 4, 95) * 9.0;
            let (k, f) = (turn.floor() as i32, turn.fract());
            let spot = |k: i32| {
                let k = k.div_euclid(2);
                let (x, y) = (b.x + (hf(k, i as i32, 96) * 60.0) as i32 - 30, b.y + (hf(k, i as i32, 97) * 26.0) as i32 - 13);
                if Self::suits(w, b.kind, x, y) && Self::suits(w, b.kind, (x + b.x) / 2, (y + b.y) / 2) {
                    (x, y)
                } else {
                    (b.x, b.y)
                }
            };
            let (from, to) = (spot(k - 1), spot(k));
            let near = b.kind == "bird" || b.kind == "frog" || b.kind == "rabbit";
            let share = if near { 0.3 } else { 1.0 };
            let going = from != to && f < share;
            let u = if going { f / share } else { 1.0 };
            let x = from.0 + ((to.0 - from.0) as f32 * u) as i32;
            let y = from.1 + ((to.1 - from.1) as f32 * u) as i32;
            let far = (((to.0 - from.0).pow(2) + (to.1 - from.1).pow(2)) as f32).sqrt();
            let hops = (far / 12.0).ceil().max(1.0);
            let left = to.0 < from.0 && from != to || from == to && hash(k.div_euclid(2), i as i32, 98) % 2 == 0;
            if going {
                self.stir = true
            }
            let d = (w.p.x - x as f32).hypot(w.p.y - y as f32);
            let wary = match b.kind {
                "duck" | "hedgehog" => 0.0,
                "crab" => 34.0,
                "frog" => 30.0,
                _ => 50.0,
            };
            if d < wary && w.scene.is_none() {
                b.gone = Some((t, x, y, if (x as f32) < w.p.x { -1 } else { 1 }));
                self.busy = true
            }
            let beat = (t * 1.3) as u32 + i as u32 * 5;
            let idle = (beat % 5 == 0) as u32;
            let (f, up) = match b.kind {
                "hedgehog" if d < 40.0 => (1, 0),
                "hedgehog" => (if going && (t * 5.0) as u32 % 2 == 0 { 2 } else { 0 }, 0),
                "crab" => (if going { (t * 8.0) as u32 % 2 } else { 0 }, 0),
                "duck" => (if going { 0 } else { idle }, 0),
                _ if going => {
                    let a = (u * hops).fract();
                    (if a < 0.7 { 2 } else { 0 }, ((a * PI).sin() * 4.0) as i32)
                }
                _ => (idle, 0),
            };
            if b.kind == "duck" {
                let bob = ((t * 1.6 + i as f32).sin() > 0.3) as i32;
                let sp = c.get("beast", &[key("duck", &[]) as u32, b.coat, f], || art::wild::beast("duck", b.coat, f));
                if going {
                    // a wake behind it
                    let wh = c.a.white;
                    for k in 1..4 {
                        let x = x + if left { 6 + k * 5 } else { -8 - k * 5 };
                        c.push(y - 1, quad(wh, x, y - 1 - k % 2 * 2).size(4 - k / 2, 1).flat(0x70e8f4f4))
                    }
                }
                c.push(y, quad(sp, x - 12, y - 14 + bob).flip(left));
                continue;
            }
            self.beast(w, c, b, f, (x, y, up), left)
        }
        self.wild.beasts = beasts;
    }
    /// One of them on the ground at `x`, `y`, `up` in the air.
    fn beast(&mut self, w: &World, c: &mut Dc, b: &Beast, f: u32, (x, y, up): (i32, i32, i32), left: bool) {
        let z = Self::among(w, x, y);
        c.someone(x, y, 9);
        if b.kind == "bird" {
            let f = [0, 2, 0][f as usize % 3];
            let sp = c.get("bather", &[b.coat, f], || art::critters::bather(b.coat, f));
            c.shadow(x, y - 1, 8);
            c.cast(sp, x - 8, y - 14 + sp.h as i32, left);
            return c.push(z, quad(sp, x - 8, y - 13 - up).flip(left));
        }
        let sp = c.get("beast", &[key(b.kind, &[]) as u32, b.coat, f], || art::wild::beast(b.kind, b.coat, f));
        c.shadow(x, y - 1, 12);
        c.cast(sp, x - 12, y + 1, left);
        c.push(z, quad(sp, x - 12, y - 16 - up).flip(left))
    }
    /// Off it goes, `s` seconds ago.
    fn bolt(&mut self, w: &World, c: &mut Dc, b: &Beast, s: f32, (x, y, way): (i32, i32, i32)) {
        let left = way < 0;
        match b.kind {
            "bird" => {
                let (x, y) = (x + (s * 80.0) as i32 * way, y - (s * 34.0 + s * s * 26.0) as i32);
                if !c.seen(x - 12, y - 12, 24, 24) {
                    return;
                }
                self.busy = true;
                let k = ["robin", "tit", "finch"][b.coat as usize % 3];
                Self::wing(c, k, (s * 13.0) as u32 % 4, x, y - 6, left)
            }
            "frog" => {
                let Some((px, py)) = Self::pool_by(w, b.x, b.y).or(Self::pool_by(w, x, y)) else { return };
                let u = s / 0.55;
                if u < 1.0 {
                    self.busy = true;
                    let at = (x + ((px - x) as f32 * u) as i32, y + ((py - y) as f32 * u) as i32, ((u * PI).sin() * 12.0) as i32);
                    self.beast(w, c, b, 2, at, px < x)
                } else if u < 2.2 {
                    // rings where it went in
                    self.busy = true;
                    let r = ((u - 1.0) * 9.0) as i32 + 2;
                    let wh = c.a.white;
                    let a = ((2.2 - u) * 160.0) as u32;
                    for (dx, dy, w) in [(-r, 0, 2), (r - 1, 0, 2), (-r / 2, -r / 3, r), (-r / 2, r / 3, r)] {
                        c.push(-24000, quad(wh, px + dx, py + dy).size(w, 1).flat(a << 24 | 0xe8f4f4))
                    }
                }
            }
            "crab" => {
                // sideways, and then into the sand
                if s < 0.9 {
                    self.busy = true;
                    self.beast(w, c, b, (s * 14.0) as u32 % 2, (x + (s * 62.0) as i32 * way, y, 0), left)
                } else if s < 1.3 {
                    self.busy = true;
                    let sp = c.get("beast", &[key("crab", &[]) as u32, b.coat, 0], || art::wild::beast("crab", b.coat, 0));
                    let down = ((s - 0.9) * 22.0) as i16;
                    let mut q = quad(sp, x + (0.9 * 62.0) as i32 * way - 12, y - 16 + down as i32);
                    (q.h, q.sh) = (17 - down, 17 - down);
                    c.push(y, q)
                }
            }
            _ => {
                let u = (s * 3.4).fract();
                let (x, y) = (x + (s * 125.0) as i32 * way, y - (s * 12.0) as i32);
                if c.seen(x - 12, y - 20, 24, 24) {
                    self.busy = true;
                    self.beast(w, c, b, if u < 0.72 { 2 } else { 0 }, (x, y, ((u * PI).sin() * 5.0) as i32), left)
                }
            }
        }
    }
    fn wing(c: &mut Dc, kind: &str, f: u32, x: i32, y: i32, left: bool) {
        let sp = c.get("flier", &[key(kind, &[]) as u32, f], || art::wild::flier(kind, f));
        c.push(16000, quad(sp, x - 12, y - 9).flip(left))
    }
    /// Birds going over: a flock now and then, and one or two small ones a little more often.
    pub(super) fn flocks(&mut self, w: &World, c: &mut Dc, t: f32, season: usize, phase: Daypart) {
        for lane in 0..2 {
            let every = [42.0, 22.0][lane];
            // each lane waits a little before its first
            let turn = (t + hf(self.visit, lane as i32, 88) * 9.0) / every - 0.3;
            let (k, s) = (turn.floor() as i32, turn.fract() * every);
            if k < 0 {
                continue;
            }
            let h = hash(k, lane as i32, 89 + self.visit as u32);
            let Some((kind, n, pace, high)) = passing(w.p.map, season, phase, lane, h / 10 % 20) else { continue };
            let at = &mut self.wild.lanes[lane];
            if at.0 != k + 1 {
                *at = (k + 1, c.cx + c.w / 2, c.cy + c.h / 2)
            }
            let (_, mx, my) = *at;
            let way = if h / 40 % 2 == 0 { 1.0 } else { -1.0 };
            let run = s * pace - c.w as f32 / 2.0 - 60.0;
            let slope = (hf(k, 5, h) - 0.5) * 0.4;
            let row = (hf(k, 6, h) - 0.6) * c.h as f32 * 0.6;
            for i in 0..n {
                // geese keep to a wedge; the rest keep more or less together
                let (back, side) = if kind == "goose" {
                    ((i + 1) / 2 * 17, (i + 1) / 2 * 11 * if i % 2 == 0 { 1 } else { -1 })
                } else {
                    (i * 15 + (hf(i, k, 90) * 22.0) as i32, (hf(i, k, 91) * 70.0) as i32 - 35)
                };
                let me = t + hf(i, k, 92) * 3.0;
                let along = run - back as f32;
                let dip = match kind {
                    "swallow" => (me * 1.9).sin() * 16.0,
                    "bat" => (me * 3.1).sin() * 9.0 + (me * 7.3).sin() * 4.0,
                    "goose" | "crow" | "owl" => (me * 1.1).sin() * 2.0,
                    "gull" => (me * 0.8).sin() * 7.0,
                    // small birds fly in bounds
                    _ => -((me * 1.6 % 1.0) * PI).sin() * 10.0,
                };
                let x = mx + (along * way) as i32;
                let y = my + (row + side as f32 + along * slope + dip) as i32;
                if !c.seen(x - 14, y - 14, 28, 28 + high) {
                    continue;
                }
                self.stir = true;
                // the big ones row a few strokes and then glide
                let glide = match kind {
                    "gull" => me % 3.4 > 0.9,
                    "owl" => me % 2.6 > 1.1,
                    "swallow" => me % 1.3 > 0.7,
                    "crow" | "goose" | "bat" => false,
                    _ => me * 1.6 % 1.0 > 0.55,
                };
                let beat = match kind {
                    "goose" | "crow" => 7.0,
                    "gull" | "owl" => 6.0,
                    _ => 13.0,
                };
                Self::wing(c, kind, if glide { 1 } else { (me * beat) as u32 % 4 }, x, y, way < 0.0);
                if c.sun.dark > 40 {
                    c.blob(x + (high as f32 * c.sun.lean * 0.5) as i32, y + high, if kind == "goose" { 12 } else { 8 }, 255)
                }
            }
        }
    }
}
