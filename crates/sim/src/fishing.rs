//! Fishing. Fish show as shadows in the water; cast near one and it comes. Once hooked it is played out there on the line:
//! it runs to one side or the other, or leaps, and the rod bends as you hold on. Ease off or lean the rod against a run,
//! reel while it rests, and bring it in before the line is all gone.
use crate::data::*;
use crate::map::*;
use crate::world::*;
use std::f32::consts::TAU;

/// What sometimes comes up on the hook along with a fish.
pub const SNAGS: [&str; 8] = ["geode", "old_coin", "sea_glass", "coal", "silver_ore", "topaz", "bait", "glass_float"];

/// A fish that can be seen in the water.
#[derive(Clone, Debug)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    /// The way it is heading, in radians.
    pub a: f32,
    /// Seconds until it turns.
    pub t: f32,
    pub size: u8,
    pub fish: usize,
    /// It has seen the float.
    pub interested: bool,
}

/// How far a cast has got, in the order it happens.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Charge,
    Fly,
    Wait,
    Bite,
    Reel,
    Caught,
}

/// What a hooked fish is up to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move {
    Rest,
    /// About to run: to the left (-1) or the right (1) of the line, or (0) to leap.
    Tell(i32),
    Run(i32),
    Leap,
}

/// A line in the water. The fight is described in docs/DESIGN.md.
#[derive(Clone, Debug)]
pub struct Fishing {
    pub phase: Phase,
    /// Seconds in this phase.
    pub t: f32,
    /// How far the cast will go, from 0 to 1.
    pub power: f32,
    /// Where the float is now.
    pub bob: (f32, f32),
    /// Where you stand.
    pub from: (f32, f32),
    pub fish: usize,
    /// Where the float fell.
    pub cast: (f32, f32),
    pub act: Move,
    /// How long it keeps that up.
    pub left: f32,
    /// Line still out: landed at 0, all gone at `SPOOL`.
    pub line: f32,
    /// How far to the side it has got.
    pub side: f32,
    /// How hard the rod is bent. The line parts at 1.
    pub strain: f32,
    /// What the fish has left in it.
    pub vigour: f32,
    /// Which way the rod is held over.
    pub lean: f32,
    /// The rod has never been bent too far.
    pub perfect: bool,
    pub got: Option<Stack>,
}
/// Line on the reel. When it has all run out, so has the fish.
pub const SPOOL: f32 = 1.3;
/// Past this the line sings, and the catch won't be perfect.
pub const TAUT: f32 = 0.75;

impl Fishing {
    /// Across the cast: the way a fish runs when it runs to the right.
    pub fn across(&self) -> (f32, f32) {
        let (x, y) = (self.cast.0 - self.from.0, self.cast.1 - self.from.1);
        if x.abs() > y.abs() {
            (0.0, 1.0)
        } else {
            (1.0, 0.0)
        }
    }
    /// The way to lean: against the run.
    pub fn against(&self) -> f32 {
        match self.act {
            Move::Tell(d) | Move::Run(d) => -d as f32,
            _ => 0.0,
        }
    }
    /// Whether to let the button go just now.
    pub fn ease(&self) -> bool {
        self.act != Move::Rest
    }
}

impl World {
    /// What sort of water this is. The same river runs down off the ridge, through the wood and the town, and out over the beach.
    pub fn water_at(&self, m: MapId, x: f32, y: f32) -> Option<&'static str> {
        let (x, y) = (x / TILE, y / TILE);
        Some(match m {
            _ if m.sea(x as i32, y as i32) => "sea",
            MapId::Town => "river",
            MapId::Forest if x > 35.0 => "river",
            MapId::Beach => "river",
            MapId::Mountain if x < 24.0 && y > 27.0 => "river",
            MapId::Forest | MapId::Farm | MapId::Mountain | MapId::Hush => "lake",
            MapId::Fen => "fen",
            MapId::Mine if biome_of(self) == 3 => "lava",
            MapId::Mine => "mine",
            _ => return None,
        })
    }
    /// What swims in this water at this hour.
    fn fish_in(&self, place: Option<&str>) -> Vec<usize> {
        let Some(place) = place else { return vec![] };
        let (s, h) = (self.season(), self.hour());
        (0..DATA.fish.len())
            .filter(|i| {
                let f = &DATA.fish[*i];
                f.places.iter().any(|p| p == place)
                    && f.seasons[s]
                    && h >= f.hours.0 as f32
                    && h < f.hours.1 as f32
                    && match f.weather.as_str() {
                        "rain" => self.raining(),
                        "sun" => !self.raining(),
                        _ => true,
                    }
                    && (f.item.key() != "anglerlight" || self.mine.as_ref().is_some_and(|m| m.floor >= 81))
            })
            .collect()
    }

    fn roll_fish(&mut self, x: f32, y: f32) -> Option<usize> {
        let p = self.fish_in(self.water_at(self.p.map, x, y));
        if p.is_empty() {
            return None;
        }
        let lv = self.p.level(S_FISH) as f32 + self.p.buff("fishing") as f32;
        // Harder fish are rarer, less so as you learn.
        let w: Vec<f32> = p.iter().map(|i| (110.0 - DATA.fish[*i].difficulty as f32 + lv * 4.0).max(4.0)).collect();
        let mut r = self.rng.f() * w.iter().sum::<f32>();
        for (i, k) in p.iter().zip(&w) {
            if r < *k {
                return Some(*i);
            }
            r -= k;
        }
        p.last().copied()
    }

    /// Fills the water with fish when you arrive, and keeps them swimming.
    pub(crate) fn tick_shadows(&mut self, dt: f32) {
        let m = self.p.map;
        if self.shadow_map != Some(m) {
            self.shadows.clear();
            self.shadow_map = Some(m);
            let map = self.map(m);
            let mut water: Vec<(i32, i32)> = vec![];
            for y in 1..map.h - 1 {
                for x in 1..map.w - 1 {
                    if (-1..=1).all(|a| (-1..=1).all(|b| map.at(x + a, y + b) == G::Water)) {
                        water.push((x, y))
                    }
                }
            }
            let n = if m == MapId::Mine { water.len() / 6 } else { (water.len() / 26).min(26) };
            for _ in 0..n {
                let (x, y) = water[self.rng.below(water.len())];
                if let Some(f) = self.roll_fish(x as f32 * TILE + 8.0, y as f32 * TILE + 8.0) {
                    let d = DATA.fish[f].difficulty;
                    self.shadows.push(Shadow {
                        x: x as f32 * TILE + 8.0,
                        y: y as f32 * TILE + 8.0,
                        a: self.rng.f() * TAU,
                        t: self.rng.f() * 3.0,
                        size: size_of(d),
                        fish: f,
                        interested: false,
                    });
                }
            }
        }
        let bob = self.fishing.as_ref().filter(|f| matches!(f.phase, Phase::Wait | Phase::Bite)).map(|f| f.bob);
        let hooked = self.fishing.as_ref().filter(|f| f.phase == Phase::Reel).map(|f| (f.bob, f.from, f.act, f.across()));
        for i in 0..self.shadows.len() {
            let mut s = self.shadows[i].clone();
            s.t -= dt;
            if s.t <= 0.0 && !s.interested {
                s.a += (self.rng.f() - 0.5) * 2.4;
                s.t = 0.8 + self.rng.f() * 2.0
            }
            let mut sp = 9.0;
            if let (true, Some((b, from, act, (ax, ay)))) = (s.interested, hooked) {
                // on the line: it points where it's pulling
                (s.x, s.y) = (b.0, b.1 + 5.0);
                let away = (b.1 - from.1).atan2(b.0 - from.0);
                s.a = if let Move::Run(d) = act { (ay * d as f32).atan2(ax * d as f32) } else { away };
                self.shadows[i] = s;
                continue;
            }
            if s.interested {
                if let Some(b) = bob {
                    s.a = (b.1 - s.y).atan2(b.0 - s.x);
                    sp = 26.0
                } else {
                    s.interested = false
                }
            }
            let (nx, ny) = (s.x + s.a.cos() * sp * dt, s.y + s.a.sin() * sp * dt);
            if self.map(m).at((nx / TILE) as i32, (ny / TILE) as i32) == G::Water {
                s.x = nx;
                s.y = ny
            } else {
                s.a += 2.0
            }
            self.shadows[i] = s;
        }
    }

    /// Starts swinging the rod back. Letting go of the button casts.
    pub fn begin_cast(&mut self) {
        if self.p.stamina <= 0.0 {
            return self.toast("You're too tired to fish.");
        }
        self.fishing = Some(Fishing {
            phase: Phase::Charge,
            t: 0.0,
            power: 0.0,
            bob: (0.0, 0.0),
            from: (self.p.x, self.p.y),
            fish: 0,
            cast: (0.0, 0.0),
            act: Move::Rest,
            left: 0.8,
            line: 0.7,
            side: 0.0,
            strain: 0.2,
            vigour: 1.0,
            lean: 0.0,
            perfect: true,
            got: None,
        });
    }

    /// How much the line will take: skill, a better rod, and something good to eat.
    pub fn line_strength(&self) -> f32 {
        1.0 + 0.07 * (self.p.level(S_FISH) as f32 + self.p.buff("fishing") as f32)
            + 0.22 * self.p.tier("rod") as f32
            + if self.charm("silk_line") { 0.4 } else { 0.0 }
    }
    /// What a fish does next.
    fn next_move(&mut self, f: &mut Fishing) {
        let d = &DATA.fish[f.fish];
        let diff = d.difficulty as f32 / 100.0;
        let r = self.rng.f();
        (f.act, f.left) = match f.act {
            Move::Rest => {
                let leaps = d.style != FishStyle::Sinker && diff > 0.3 && self.rng.chance(0.2 + diff * 0.15);
                let way = if leaps {
                    0
                } else if self.rng.chance(0.5) {
                    1
                } else {
                    -1
                };
                (Move::Tell(way), 0.5 - diff * 0.2)
            }
            Move::Tell(0) => (Move::Leap, 0.7),
            Move::Tell(way) => {
                let long = match d.style {
                    FishStyle::Dart => 0.45 + r * 0.4,
                    FishStyle::Sinker => 1.2 + r * 0.8,
                    _ => 0.7 + r * 0.6,
                };
                (Move::Run(way), long * (0.6 + diff * 0.7) * (0.5 + f.vigour * 0.5))
            }
            // a quick fish may turn straight round
            Move::Run(way) if d.style == FishStyle::Dart && self.rng.chance(0.35 * f.vigour) => (Move::Tell(-way), 0.25),
            _ => {
                let rest = match d.style {
                    FishStyle::Dart => 0.6 + r * 0.5,
                    FishStyle::Smooth => 1.2 + r * 0.9,
                    _ => 0.9 + r * 0.8,
                };
                (Move::Rest, rest + (1.0 - f.vigour) * 0.9)
            }
        };
        if matches!(f.act, Move::Run(_) | Move::Leap) {
            self.sfx(if f.act == Move::Leap { "splash" } else { "reel" });
            self.ev.push(Ev::Fx("splash", self.p.map, f.bob.0, f.bob.1))
        }
    }

    /// One moment of the fight. Returns whether the fish is still on.
    fn play_fish(&mut self, f: &mut Fishing, dt: f32, c: &Control) -> bool {
        let diff = DATA.fish[f.fish].difficulty as f32 / 100.0;
        let strength = self.line_strength();
        let hold = c.use_held || c.interact;
        // the stick or the keys lean the rod; so does the pointer, to either side of the float
        let (ax, ay) = f.across();
        let mut lean = c.mx * ax + c.my * ay;
        if let (true, Some(a)) = (lean == 0.0, c.aim) {
            lean = ((a.0 - f.bob.0) * ax + (a.1 - f.bob.1) * ay) / 24.0
        }
        f.lean += (lean.clamp(-1.0, 1.0) - f.lean) * (dt * 12.0).min(1.0);
        f.left -= dt;
        if f.left <= 0.0 {
            self.next_move(f)
        }
        match f.act {
            Move::Rest | Move::Tell(_) => {
                f.side += (0.0 - f.side) * dt * 1.5;
                f.vigour = (f.vigour - 0.03 * dt).max(0.0);
                if hold {
                    f.line -= (0.34 - 0.1 * diff) * (1.25 - 0.45 * f.vigour) * dt;
                    f.strain += (0.4 - f.strain) * dt * 2.0
                }
            }
            Move::Run(way) => {
                let with = f.lean * way as f32;
                // leaning against it tires it and takes some of the pull; leaning along with it does the opposite
                let pull = 1.0 - (-with).max(0.0) * 0.55 + with.max(0.0) * 0.4;
                f.side = (f.side + way as f32 * dt * 1.4 * pull).clamp(-1.0, 1.0);
                f.vigour = (f.vigour - (0.07 + (-with).max(0.0) * 0.32 / (0.6 + diff)) * dt).max(0.0);
                let speed = (0.12 + 0.24 * diff) * (0.5 + 0.5 * f.vigour) * pull;
                if hold {
                    f.strain += (0.8 + 1.5 * diff) * pull / strength * dt;
                    f.line += speed * 0.2 * dt
                } else {
                    f.line += speed * if self.p.perk("steady") { 0.6 } else { 1.0 } * dt
                }
            }
            Move::Leap => {
                f.vigour = (f.vigour - 0.12 * dt).max(0.0);
                if hold {
                    f.strain += 1.5 / strength * dt
                }
            }
        }
        if !hold {
            f.strain = (f.strain - 1.4 * dt).max(0.0)
        }
        if f.strain > TAUT {
            f.perfect = false
        }
        // the float goes where the fish does
        let k = 0.3 + f.line * 0.75;
        f.bob = (
            f.from.0 + (f.cast.0 - f.from.0) * k + ax * f.side * 20.0,
            f.from.1 + (f.cast.1 - f.from.1) * k + ay * f.side * 20.0,
        );
        let lost = if f.strain >= 1.0 {
            "The line snapped!"
        } else if f.line >= SPOOL {
            "It took all the line and got away!"
        } else {
            return true;
        };
        self.toast(lost);
        self.sfx("deny");
        false
    }

    /// Takes a cast through its phases. Dropping `fishing` is how it ends.
    pub(crate) fn tick_fishing(&mut self, dt: f32, c: &Control) {
        let Some(mut f) = self.fishing.take() else { return };
        f.t += dt;
        let press = c.use_pressed || c.interact;
        match f.phase {
            Phase::Charge => {
                f.power = 1.0 - ((f.t * 1.1) % 2.0 - 1.0).abs();
                if !c.use_held && f.t > 0.05 {
                    let (dx, dy) = self.p.dir.v();
                    let d = 26.0 + f.power * 62.0;
                    f.bob = (self.p.x + dx as f32 * d, self.p.y - 4.0 + dy as f32 * d);
                    f.cast = f.bob;
                    f.line = 0.6 + f.power * 0.2;
                    f.phase = Phase::Fly;
                    f.t = 0.0;
                    self.sfx("cast");
                }
            }
            Phase::Fly => {
                if f.t > 0.4 {
                    let t = ((f.bob.0 / TILE) as i32, (f.bob.1 / TILE) as i32);
                    let g = self.map(self.p.map).at(t.0, t.1);
                    if self.ice_at(self.p.map, t.0, t.1) {
                        self.toast("It slides away over the ice. You'd need a hole. A pickaxe would make one.");
                        return;
                    }
                    if g != G::Water && !(g == G::Lava && self.p.map == MapId::Mine) {
                        self.toast("The line needs to land in water.");
                        return;
                    }
                    let cost = (4.0 - self.p.level(S_FISH) as f32 * 0.1).max(2.0);
                    let cost = if self.scorching() { cost * HEAT } else { cost };
                    self.p.stamina = (self.p.stamina - cost).max(0.0);
                    self.ev.push(Ev::Fx("splash", self.p.map, f.bob.0, f.bob.1));
                    self.sfx("plop");
                    f.phase = Phase::Wait;
                    let bait = self.p.take(it("bait"), 1);
                    let cork = self.charm("cork_float");
                    let near = self
                        .shadows
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, ((s.x - f.bob.0).powi(2) + (s.y - f.bob.1).powi(2)).sqrt()))
                        .filter(|s| s.1 < if cork { 92.0 } else { 58.0 })
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    let mut wait = 1.5 + self.rng.f() * 7.0 - self.p.level(S_FISH) as f32 * 0.25;
                    if let Some((i, d)) = near {
                        // Landing close to a visible shadow is what gets you bites.
                        self.shadows[i].interested = true;
                        f.fish = self.shadows[i].fish;
                        wait = 0.6 + d / 26.0;
                    } else if let Some(k) = self.roll_fish(f.bob.0, f.bob.1) {
                        f.fish = k
                    } else {
                        self.toast("Nothing seems to live here.");
                        return;
                    }
                    if bait {
                        wait *= 0.5
                    }
                    if cork {
                        wait *= 0.75
                    }
                    f.t = -wait.max(0.5);
                }
            }
            Phase::Wait => {
                if press {
                    return self.sfx("reel");
                }
                if f.t >= 0.0 {
                    f.phase = Phase::Bite;
                    f.t = 0.0;
                    if !self.shadows.iter().any(|s| s.interested) {
                        // it came up from too deep to be seen
                        self.shadows.push(Shadow {
                            x: f.bob.0,
                            y: f.bob.1 + 5.0,
                            a: 0.0,
                            t: 1.0,
                            size: size_of(DATA.fish[f.fish].difficulty),
                            fish: f.fish,
                            interested: true,
                        })
                    }
                    self.sfx("bite");
                    self.ev.push(Ev::Fx("splash", self.p.map, f.bob.0, f.bob.1));
                }
            }
            Phase::Bite => {
                if press {
                    f.phase = Phase::Reel;
                    f.t = 0.0;
                    self.sfx("hook");
                } else if f.t > 1.1 {
                    self.toast("It got away...");
                    return self.lose_shadow(&f);
                }
            }
            Phase::Reel => {
                if !self.play_fish(&mut f, dt, c) {
                    return self.lose_shadow(&f);
                }
                if f.line <= 0.0 {
                    let d = &DATA.fish[f.fish];
                    let lv = self.p.level(S_FISH) as f32;
                    let mut q = if self.rng.chance(0.05 + lv * 0.03) {
                        2
                    } else if self.rng.chance(0.15 + lv * 0.05) {
                        1
                    } else {
                        0
                    };
                    if f.perfect {
                        q = [1, 2, 3, 3][q as usize]
                    }
                    let s = Stack { id: d.item, n: 1, q, of: None };
                    let mut xp = (q as u32 + 1) * 3 + d.difficulty / 3;
                    if f.perfect {
                        xp = xp * 12 / 5
                    }
                    self.give(s.clone());
                    self.xp(S_FISH, xp);
                    self.count("catch", 1);
                    if self.fest.as_ref().is_some_and(|x| x.active.is_some()) {
                        self.fest_score(1)
                    }
                    if self.rng.chance(0.08) || self.p.perk("treasure") && self.rng.chance(0.12) {
                        let t = self.rng.pick(&SNAGS);
                        self.give(Stack::new(it(t), 1));
                    }
                    self.sfx("catch");
                    if f.perfect {
                        self.toast("Perfect catch!")
                    }
                    f.got = Some(s);
                    f.phase = Phase::Caught;
                    f.t = 0.0;
                    if let Some(i) = self.shadows.iter().position(|s| s.interested) {
                        self.shadows.remove(i);
                    }
                }
            }
            Phase::Caught => {
                if f.t > 1.3 || f.t > 0.3 && press {
                    return;
                }
            }
        }
        self.fishing = Some(f);
    }

    fn lose_shadow(&mut self, _f: &Fishing) {
        if let Some(i) = self.shadows.iter().position(|s| s.interested) {
            self.shadows.remove(i);
        }
    }
}
fn size_of(difficulty: u32) -> u8 {
    (difficulty > 35) as u8 + (difficulty > 70) as u8
}
fn biome_of(w: &World) -> u32 {
    w.mine.as_ref().map(|m| m.map.biome).unwrap_or(0)
}
