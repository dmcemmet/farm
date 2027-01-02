//! Crops, trees, machines, animals and the overnight update.
use crate::data::*;
use crate::map::*;
use crate::npc::closest;
use crate::rng::Rng;
use crate::world::*;
use serde::{Deserialize, Serialize};

mod animals;
pub mod cellar;
mod land;
mod night;
mod plots;
pub use animals::*;
pub use cellar::*;
pub use land::*;
pub use plots::*;

/// Advance a crop by a day.
pub fn grow(c: &mut Crop) {
    if c.dead {
        return;
    }
    let def = c.def();
    if c.regrowing {
        c.day += 1;
        if c.day >= def.regrow {
            c.regrowing = false;
            c.day = 0;
        }
        return;
    }
    if (c.stage as usize) < def.stages.len() {
        c.day += 1;
        if c.day >= def.stages[c.stage as usize] {
            c.stage += 1;
            c.day = 0;
        }
    }
}

/// How overgrown a bed can get. The next step after that, it is a bed no more.
pub const WILD: u8 = 3;

impl World {
    /// Picks a ripe plant. False if there isn't one. What fertilizer and skill do to its quality is worked out here.
    pub fn harvest(&mut self, x: i32, y: i32) -> bool {
        let Some(s) = self.soil.get(&(x, y)).cloned() else { return false };
        let Some(c) = s.crop else { return false };
        if !c.ripe() {
            return false;
        }
        let def = c.def();
        let lv = self.p.level(S_FARM) as f32 + self.p.buff("farming") as f32;
        let f = match s.fert.map(|f| f.key()) {
            Some("fertilizer") => 1.0,
            Some("fertilizer2") => 2.0,
            _ => 0.0,
        };
        // Stardew's quality curve.
        let gold = 0.2 * (lv / 10.0) + 0.2 * f * ((lv + 2.0) / 12.0) + 0.01 + if self.p.perk("green_thumb") { 0.1 } else { 0.0 };
        let q = if f >= 2.0 && self.rng.chance(gold / 2.0) {
            3
        } else if self.rng.chance(gold) {
            2
        } else if self.rng.chance((gold * 2.0).min(0.75)) {
            1
        } else {
            0
        };
        let mut n = self.rng.range(def.yields.0, def.yields.1) as u32;
        if self.p.perk("bounty") && self.rng.chance(0.2) {
            n += 1
        }
        self.drop_at(x, y, Stack { id: def.item, n: 1, q, of: None });
        if n > 1 {
            self.drop_at(x, y, Stack { id: def.item, n: n - 1, q: 0, of: None })
        }
        // Stardew's formula: 16 * ln(0.018 * price + 1)
        let xp = (16.0 * (0.018 * def.item.def().price as f32 + 1.0).ln()).round() as u32;
        self.xp(S_FARM, xp);
        self.count("harvest", 1);
        self.fx("pick", x, y);
        if q > 1 {
            self.fx("sparkle", x, y)
        }
        if self.p.act.is_none() {
            (self.p.stoop, self.p.stoop_at) = (STOOP, ((x, y), Some(def.item)))
        }
        self.sfx("harvest");
        let so = self.soil.get_mut(&(x, y)).unwrap();
        if def.regrow > 0 {
            let cr = so.crop.as_mut().unwrap();
            cr.regrowing = true;
            cr.day = 0;
        } else {
            so.crop = None;
        }
        true
    }

    /// Empties a machine that has finished, or puts in what you are holding.
    pub fn work_machine(&mut self, x: i32, y: i32) {
        let m = self.p.map;
        let Some(Obj::Machine { id, input, out, left }) = self.obj(m, x, y).cloned() else { return };
        let key = id.key();
        if key == "anvil" {
            return self.ev.push(Ev::Open(Ui::Forge));
        }
        if key == "cask" {
            return self.work_cask(x, y);
        }
        if let Some(o) = &out {
            if left <= 0.0 {
                if !self.p.has_room(o) {
                    return self.toast("Your bag is full.");
                }
                self.put(m, x, y, Obj::Machine { id, input: None, out: None, left: 0.0 });
                if o.id.def().cat == Cat::Bar {
                    self.count("smelt", o.n);
                    self.xp(S_MINE, 6);
                } else {
                    self.count("artisan", o.n);
                    self.xp(S_COOK, 6);
                }
                self.give(o.clone());
                self.sfx("pickup");
                return;
            }
            return self.toast(format!("Still working... {} left.", fmt_min(left)));
        }
        if key.starts_with("sprinkler") || key == "scarecrow" || key == "bee_house" || input.is_some() {
            return;
        }
        let Some(h) = self.p.held().cloned() else { return self.toast(machine_help(key)) };
        let speed = if self.p.perk("artisan") { 0.8 } else { 1.0 };
        let hc = h.id.def().cat;
        let made: Option<(Stack, u32, Option<(ItemId, u32)>, f32)> = match key {
            "preserves" if matches!(hc, Cat::Crop | Cat::Fruit | Cat::Forage) && h.id.def().energy > 0 => {
                Some((Stack { of: Some(h.id), ..Stack::new(it("jam"), 1) }, 1, None, 1500.0))
            }
            "keg"
                if matches!(hc, Cat::Fruit)
                    || matches!(
                        h.id.key(),
                        "grape"
                            | "strawberry"
                            | "blueberry"
                            | "melon"
                            | "cranberry"
                            | "starfruit"
                            | "icemelon"
                            | "raspberry"
                            | "frostberry"
                            | "saltmelon"
                            | "firstberry"
                    ) =>
            {
                Some((Stack { of: Some(h.id), ..Stack::new(it("wine"), 1) }, 1, None, 5400.0))
            }
            "keg" if hc == Cat::Crop => Some((Stack { of: Some(h.id), ..Stack::new(it("juice"), 1) }, 1, None, 3600.0)),
            // fruit off a tree has to be a good many before one of the stones takes
            "seed_maker" if hc == Cat::Fruit => {
                let tree = FRUIT_TREES.iter().find(|f| f.0 == h.id.key());
                tree.map(|f| (Stack::new(it(&format!("{}_sapling", f.0)), 1), SAPLING_FRUIT, None, 1440.0))
            }
            "seed_maker" => crop_by_item(h.id).map(|c| (Stack::new(DATA.crops[c].seeds, 2), 1, None, 20.0)),
            _ => DATA.processes.iter().find(|p| p.machine == id && p.input == h.id).map(|p| {
                let q = if key == "furnace" { 0 } else { h.q };
                (Stack { q, ..Stack::new(p.out, p.n) }, p.input_n, p.fuel, p.minutes)
            }),
        };
        let Some((o, n, fuel, mins)) = made else { return self.toast(machine_help(key)) };
        if h.n < n {
            return self.toast(format!("You need {} {}.", n, h.id.def().name));
        }
        if let Some((f, k)) = fuel {
            if !self.p.take(f, k) {
                return self.toast(format!("You need {} {} for fuel.", k, f.def().name));
            }
        }
        self.p.take_held(n);
        self.put(m, x, y, Obj::Machine { id, input: Some(Stack { n, ..h }), out: Some(o), left: mins * speed });
        self.sfx(if key == "furnace" { "furnace" } else { "place" });
        self.fx("puff", x, y);
    }
}

/// So many minutes, as people write it: `45m`, `2h 05m`, `3 days`.
pub fn fmt_min(m: f32) -> String {
    let m = m.max(1.0) as u32;
    if m >= 1440 {
        format!("{} days", m.div_ceil(1440))
    } else if m >= 60 {
        format!("{}h {:02}m", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}

/// What tools are made of, by tier.
pub const TIER_NAMES: [&str; 6] = ["Worn", "Copper", "Iron", "Silver", "Gold", "Glimmerite"];

/// What to call a stack the player carries: tools go by the metal they are made of.
pub fn label(s: &Stack, p: &Player) -> String {
    if s.id.def().cat == Cat::Tool {
        tool_name(s.id.key(), p.tier(s.id.key()))
    } else {
        s.name()
    }
}
pub fn tool_name(t: &str, tier: u8) -> String {
    if crate::loot::blade(t).is_some() {
        return it(t).def().name.clone();
    }
    format!("{} {}", TIER_NAMES[tier.min(5) as usize], it(t).def().name)
}

/// How many fruits off a tree the seed maker wants for one sapling.
pub const SAPLING_FRUIT: u32 = 10;

fn machine_help(k: &str) -> &'static str {
    match k {
        "furnace" => "Hold 5 ore (and have 1 coal) to smelt a bar.",
        "preserves" => "Hold a fruit or vegetable to make jam.",
        "keg" => "Hold fruit for wine or vegetables for juice.",
        "cask" => "Hold wine, juice or cheese to leave it here to age.",
        "cheese_press" => "Hold milk to make cheese.",
        "mayo_maker" => "Hold an egg to make mayonnaise.",
        "loom" => "Hold wool or fleece to weave cloth.",
        "mill" => "Hold wheat, beet, sunflower, corn or truffle.",
        "seed_maker" => "Hold a crop for two of its seeds, or ten fruits off a tree for a sapling.",
        _ => "It hums to itself.",
    }
}

/// The tiles a sprinkler standing at `at` waters each morning.
pub fn sprinkled(key: &str, at: (i32, i32)) -> Vec<(i32, i32)> {
    let hit: fn(i32, i32) -> bool = match key {
        "sprinkler" => |a, b| a.abs() + b.abs() == 1,
        "sprinkler_row" => |a, b| b == 0 && a.abs() <= 3,
        "sprinkler2" | "sprinkler_feed" => |a, b| a.abs().max(b.abs()) == 1,
        "sprinkler_spin" => |a, b| a.abs() + b.abs() <= 2,
        "sprinkler3" => |a, b| a.abs().max(b.abs()) <= 2,
        "sprinkler_tower" => |a, b| a * a + b * b <= 18,
        _ => |_, _| false,
    };
    (-4..=4)
        .flat_map(|b| (-4..=4).map(move |a| (a, b)))
        .filter(|&(a, b)| (a, b) != (0, 0) && hit(a, b))
        .map(|(a, b)| (at.0 + a, at.1 + b))
        .collect()
}
