//! Fishing: visible fish shadows and casting as in Mistria, a catch bar in the spirit of Stardew.
use crate::data::*;
use crate::map::*;
use crate::world::*;
use std::f32::consts::TAU;

#[derive(Clone, Debug)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub a: f32,
    pub t: f32,
    pub size: u8,
    pub fish: usize,
    pub interested: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Charge,
    Fly,
    Wait,
    Bite,
    Reel,
    Caught,
}

#[derive(Clone, Debug)]
pub struct Fishing {
    pub phase: Phase,
    pub t: f32,
    pub power: f32,
    pub bob: (f32, f32),
    pub from: (f32, f32),
    pub fish: usize,
    /// Catch bar, all in 0..1
    pub bar: f32,
    pub bar_v: f32,
    pub bar_h: f32,
    pub fish_y: f32,
    pub fish_to: f32,
    pub progress: f32,
    pub perfect: bool,
    pub got: Option<Stack>,
}

impl World {
    pub fn fish_pool(&self) -> Vec<usize> {
        let place = match self.p.map {
            MapId::Town => {
                if self.p.x > 80.0 * TILE {
                    "sea"
                } else {
                    "river"
                }
            }
            MapId::Forest => {
                if self.p.x > 25.0 * TILE * 1.4 {
                    "river"
                } else {
                    "lake"
                }
            }
            MapId::Farm => "lake",
            MapId::Beach => "sea",
            MapId::Mountain => "lake",
            MapId::Mine => {
                if biome_of(self) == 3 {
                    "lava"
                } else {
                    "mine"
                }
            }
            _ => return vec![],
        };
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

    fn roll_fish(&mut self) -> Option<usize> {
        let p = self.fish_pool();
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
                if let Some(f) = self.roll_fish() {
                    let d = DATA.fish[f].difficulty;
                    self.shadows.push(Shadow {
                        x: x as f32 * TILE + 8.0,
                        y: y as f32 * TILE + 8.0,
                        a: self.rng.f() * TAU,
                        t: self.rng.f() * 3.0,
                        size: if d > 70 {
                            2
                        } else if d > 35 {
                            1
                        } else {
                            0
                        },
                        fish: f,
                        interested: false,
                    });
                }
            }
        }
        let bob = self.fishing.as_ref().filter(|f| f.phase == Phase::Wait).map(|f| f.bob);
        for i in 0..self.shadows.len() {
            let mut s = self.shadows[i].clone();
            s.t -= dt;
            if s.t <= 0.0 && !s.interested {
                s.a += (self.rng.f() - 0.5) * 2.4;
                s.t = 0.8 + self.rng.f() * 2.0
            }
            let mut sp = 9.0;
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
            bar: 0.0,
            bar_v: 0.0,
            bar_h: 0.2,
            fish_y: 0.3,
            fish_to: 0.4,
            progress: 0.35,
            perfect: true,
            got: None,
        });
    }

    /// Bar length from the wiki: 96px + 8/level of a 568px track, widened slightly for a shorter fight.
    pub fn fishing_bar(&self) -> f32 {
        ((96.0 + 8.0 * (self.p.level(S_FISH) as f32 + self.p.buff("fishing") as f32) + 24.0 * self.p.tier("rod") as f32) / 568.0
            * 1.35)
            .min(0.55)
    }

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
                    f.phase = Phase::Fly;
                    f.t = 0.0;
                    self.sfx("cast");
                }
            }
            Phase::Fly => {
                if f.t > 0.4 {
                    let g = self.map(self.p.map).at((f.bob.0 / TILE) as i32, (f.bob.1 / TILE) as i32);
                    if g != G::Water && !(g == G::Lava && self.p.map == MapId::Mine) {
                        self.toast("The line needs to land in water.");
                        return;
                    }
                    let cost = (4.0 - self.p.level(S_FISH) as f32 * 0.1).max(2.0);
                    self.p.stamina = (self.p.stamina - cost).max(0.0);
                    self.ev.push(Ev::Fx("splash", self.p.map, f.bob.0, f.bob.1));
                    self.sfx("plop");
                    f.phase = Phase::Wait;
                    let bait = self.p.take(it("bait"), 1);
                    let near = self
                        .shadows
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (i, ((s.x - f.bob.0).powi(2) + (s.y - f.bob.1).powi(2)).sqrt()))
                        .filter(|s| s.1 < 58.0)
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    let mut wait = 1.5 + self.rng.f() * 7.0 - self.p.level(S_FISH) as f32 * 0.25;
                    if let Some((i, d)) = near {
                        // Landing close to a visible shadow is what gets you bites.
                        self.shadows[i].interested = true;
                        f.fish = self.shadows[i].fish;
                        wait = 0.6 + d / 26.0;
                    } else if let Some(k) = self.roll_fish() {
                        f.fish = k
                    } else {
                        self.toast("Nothing seems to live here.");
                        return;
                    }
                    if bait {
                        wait *= 0.5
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
                    self.sfx("bite");
                    self.ev.push(Ev::Fx("splash", self.p.map, f.bob.0, f.bob.1));
                }
            }
            Phase::Bite => {
                if press {
                    f.phase = Phase::Reel;
                    f.t = 0.0;
                    f.bar_h = self.fishing_bar();
                    f.bar = 0.2;
                    f.fish_y = 0.3;
                    self.sfx("hook");
                } else if f.t > 1.1 {
                    self.toast("It got away...");
                    return self.lose_shadow(&f);
                }
            }
            Phase::Reel => {
                let d = &DATA.fish[f.fish];
                let diff = d.difficulty as f32 / 100.0;
                // hold to rise, release to sink, with momentum
                f.bar_v += if c.use_held || c.interact { 2.3 } else { -2.0 } * dt;
                f.bar_v *= 1.0 - 1.2 * dt;
                f.bar += f.bar_v * dt;
                if f.bar < 0.0 {
                    f.bar = 0.0;
                    f.bar_v = -f.bar_v * 0.35
                }
                if f.bar > 1.0 - f.bar_h {
                    f.bar = 1.0 - f.bar_h;
                    f.bar_v = -f.bar_v * 0.2
                }
                let turn = match d.style {
                    FishStyle::Dart => 0.9 + diff * 2.4,
                    FishStyle::Mixed => 0.6 + diff * 2.0,
                    _ => 0.4 + diff * 1.5,
                };
                if self.rng.chance(turn * dt) {
                    let reach = 0.18 + diff * 0.6;
                    f.fish_to = (f.fish_y + (self.rng.f() * 2.0 - 1.0) * reach).clamp(0.04, 0.96);
                    if d.style == FishStyle::Sinker {
                        f.fish_to = (f.fish_to - 0.22).max(0.03)
                    }
                }
                let sp = match d.style {
                    FishStyle::Dart => 0.35 + diff * 1.0,
                    _ => 0.25 + diff * 0.65,
                };
                f.fish_y += (f.fish_to - f.fish_y).clamp(-sp * dt, sp * dt);
                let inside = f.fish_y >= f.bar && f.fish_y <= f.bar + f.bar_h;
                if inside {
                    f.progress += 0.36 * dt
                } else {
                    f.progress -= if self.p.perk("steady") { 0.16 } else { 0.24 } * dt;
                    if f.t > 0.8 {
                        f.perfect = false
                    }
                }
                if f.progress <= 0.0 {
                    self.toast("The line went slack. It got away!");
                    self.sfx("deny");
                    return self.lose_shadow(&f);
                }
                if f.progress >= 1.0 {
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
                        let t = *self.rng.pick(&[
                            "geode",
                            "old_coin",
                            "sea_glass",
                            "coal",
                            "silver_ore",
                            "topaz",
                            "bait",
                            "glass_float",
                        ]);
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
fn biome_of(w: &World) -> u32 {
    w.mine.as_ref().map(|m| m.map.biome).unwrap_or(0)
}
