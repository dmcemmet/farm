//! Crops, trees, machines, animals and the overnight update.
use crate::data::*;
use crate::map::*;
use crate::npc::closest;
use crate::rng::Rng;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Advance a crop by `rate` days (fractional part resolved by the caller's rng).
pub fn grow(c: &mut Crop, _rate: f32) {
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

pub struct AnimalKind {
    pub id: &'static str,
    pub name: &'static str,
    pub barn: bool,
    pub price: i64,
    pub every: u32,
    pub grown: u32,
    pub product: &'static str,
    pub large: &'static str,
    /// Coat colours, common to rare.
    pub coats: &'static [(u32, u32)],
}
pub const ANIMALS: [AnimalKind; 8] = [
    AnimalKind {
        id: "chicken",
        name: "Chicken",
        barn: false,
        price: 800,
        every: 1,
        grown: 3,
        product: "egg",
        large: "large_egg",
        coats: &[(0xfaf6ee, 0xe8d8c0), (0xb8713c, 0x8a4c28), (0x4a4450, 0x2e2a36), (0x8ab8e0, 0x5a88c0), (0xffd44a, 0xe89a20)],
    },
    AnimalKind {
        id: "duck",
        name: "Duck",
        barn: false,
        price: 1200,
        every: 2,
        grown: 5,
        product: "duck_egg",
        large: "feather",
        coats: &[(0xf4f0e4, 0xd8d0b8), (0x8a6a4a, 0x5e4630), (0x4a8a6a, 0x6a5040), (0xf0a0c0, 0xd07098)],
    },
    AnimalKind {
        id: "rabbit",
        name: "Rabbit",
        barn: false,
        price: 4000,
        every: 4,
        grown: 6,
        product: "rabbit_wool",
        large: "rabbit_wool",
        coats: &[(0xe8dccc, 0xc8b49c), (0x8a6a50, 0x684c38), (0x5a5660, 0x3e3a46), (0xc8b8f0, 0x9a88d0)],
    },
    AnimalKind {
        id: "cow",
        name: "Cow",
        barn: true,
        price: 1500,
        every: 1,
        grown: 5,
        product: "milk",
        large: "large_milk",
        coats: &[(0xf8f4ec, 0x3a3438), (0xc88450, 0xf4e4d0), (0x5a4038, 0x3e2a26), (0xf4b8c8, 0xffffff), (0x98b8e8, 0xe8f0ff)],
    },
    AnimalKind {
        id: "goat",
        name: "Goat",
        barn: true,
        price: 3200,
        every: 2,
        grown: 5,
        product: "goat_milk",
        large: "goat_milk",
        coats: &[(0xe8e0d0, 0xb8a890), (0x8a6448, 0x5c4030), (0x484450, 0xd8d4dc), (0xf0c060, 0xc08830)],
    },
    AnimalKind {
        id: "sheep",
        name: "Sheep",
        barn: true,
        price: 5000,
        every: 3,
        grown: 4,
        product: "wool",
        large: "wool",
        coats: &[(0xf6f2ea, 0x4a4048), (0xd8c4a4, 0x6a4c3a), (0x5c5864, 0x2e2a34), (0xf4c0d8, 0x8a5870), (0xb8d8f8, 0x50688a)],
    },
    AnimalKind {
        id: "alpaca",
        name: "Alpaca",
        barn: true,
        price: 7500,
        every: 3,
        grown: 6,
        product: "alpaca_wool",
        large: "alpaca_wool",
        coats: &[(0xe8c498, 0xc89a68), (0xf8f0e4, 0xd8c8b0), (0x7a5440, 0x583a2c), (0xb0a0e0, 0x8070b8)],
    },
    AnimalKind {
        id: "pig",
        name: "Pig",
        barn: true,
        price: 9000,
        every: 1,
        grown: 8,
        product: "truffle",
        large: "truffle",
        coats: &[(0xf4b0a8, 0xd88880), (0x6a5a5c, 0xf0b8b0), (0xc88858, 0xa06438), (0xf8d860, 0xd8a830)],
    },
];
pub fn animal_kind(id: &str) -> &'static AnimalKind {
    ANIMALS.iter().find(|a| a.id == id).expect("animal kind")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Animal {
    pub kind: String,
    pub name: String,
    pub coat: u8,
    pub age: u32,
    /// 0..1000
    pub friend: i32,
    /// 0..255
    pub mood: i32,
    pub fed: bool,
    pub petted: bool,
    pub ready: bool,
    pub since: u32,
    pub expecting: bool,
    #[serde(skip)]
    pub map: Option<MapId>,
    #[serde(skip)]
    pub x: f32,
    #[serde(skip)]
    pub y: f32,
    #[serde(skip)]
    pub dir: Dir,
    #[serde(skip)]
    pub t: f32,
    #[serde(skip)]
    pub moving: bool,
    #[serde(skip)]
    pub eating: f32,
}
impl Animal {
    pub fn k(&self) -> &'static AnimalKind {
        animal_kind(&self.kind)
    }
    pub fn adult(&self) -> bool {
        self.age >= self.k().grown
    }
    pub fn hearts(&self) -> i32 {
        self.friend / 200
    }
}

pub const COOP_CAP: [usize; 4] = [0, 4, 6, 8];
const NAMES: [&str; 28] = [
    "Bun",
    "Clover",
    "Pickle",
    "Mabel",
    "Truffle",
    "Button",
    "Pudding",
    "Hazel",
    "Sprout",
    "Dumpling",
    "Biscuit",
    "Fern",
    "Marble",
    "Waffle",
    "Nutmeg",
    "Olive",
    "Pepper",
    "Mochi",
    "Juniper Jr",
    "Bramble",
    "Toffee",
    "Maple",
    "Figgy",
    "Posy",
    "Noodle",
    "Tansy",
    "Crumpet",
    "Moss",
];

/// Pines and spruces: green all winter, and they drop cones.
pub fn evergreen(kind: u8) -> bool {
    matches!(kind, 1 | 6)
}
/// What grows wild at a spot. Trees of a kind stand together, willows keep to the water and conifers to the heights.
pub fn wild_tree(map: &Map, x: i32, y: i32, roll: u32) -> u8 {
    let h = |a: i32, b: i32, s: u32| crate::rng::hash2(a, b, s);
    let wet = (-3..=3).any(|b| (-3..=3).any(|a| map.at(x + a, y + b) == G::Water));
    if wet && h(x, y, 311) % 5 < 3 {
        return 4;
    }
    if map.id == MapId::Mountain {
        return [1, 6, 1, 6, 5][(h(x / 7, y / 7, 312) as usize + (h(x, y, 313) % 4 == 0) as usize) % 5];
    }
    let stand = [0, 3, 8, 2, 7, 1, 9, 5, 6, 0, 2][h(x / 9, y / 8, 314) as usize % 11];
    if h(x, y, 315) % 5 < 2 {
        stand
    } else {
        [0, 2, 3, 1, 7, 8, 5, 6, 0, 3][(roll + h(x, y, 316)) as usize % 10]
    }
}

/// The clearest ground on the farm on the first morning.
pub const FIRST_PLOT: (std::ops::RangeInclusive<i32>, std::ops::RangeInclusive<i32>) = (42..=57, 30..=39);

impl World {
    pub fn farm_building_blocks(&self, x: i32, y: i32) -> bool {
        use crate::player::*;
        let on = |a: (i32, i32, i32, i32)| (a.0..a.0 + a.2).contains(&x) && (a.1..a.1 + a.3).contains(&y);
        // the old coop and barn stand there from the start; only the doors depend on their being mended
        on(COOP_PLOT) && !(self.coop > 0 && (x, y) == COOP_DOOR) || on(BARN_PLOT) && !(self.barn > 0 && (x, y) == BARN_DOOR)
    }

    /// First-day scatter of trees, stones, weeds and grass.
    pub fn populate(&mut self) {
        self.scatter(&[MapId::Farm, MapId::Forest, MapId::Town, MapId::Mountain]);
        let mut c: Vec<Option<Stack>> = vec![None; 36];
        c[0] = Some(Stack::new(it("wood"), 20));
        c[1] = Some(Stack::new(it("cabbage_seeds"), 2));
        c[2] = Some(Stack::new(it("torch"), 4));
        self.put(MapId::FarmHouse, 13, 6, Obj::Chest(c));
        for _ in 0..3 {
            self.spawn_forage()
        }
    }

    /// Trees, stones, weeds and grass over the wild parts of these areas.
    pub fn scatter(&mut self, areas: &[MapId]) {
        let mut r = Rng::mix(&[self.seed, 1]);
        for (id, tree, rock, weed, twig, grass, big) in [
            (MapId::Farm, 0.055, 0.05, 0.09, 0.04, 0.05, 0.004),
            (MapId::Forest, 0.10, 0.008, 0.03, 0.02, 0.05, 0.012),
            (MapId::Town, 0.035, 0.0, 0.01, 0.006, 0.03, 0.0),
            (MapId::Mountain, 0.05, 0.05, 0.01, 0.01, 0.02, 0.0),
        ] {
            if !areas.contains(&id) {
                continue;
            }
            let map = static_map(id);
            for y in 0..map.h {
                for x in 0..map.w {
                    if !map.is_wild(x, y) {
                        continue;
                    }
                    let g = map.at(x, y);
                    let mut f = r.f();
                    // a first plot by the lane, with nothing heavier on it than weeds
                    if id == MapId::Farm && FIRST_PLOT.0.contains(&x) && FIRST_PLOT.1.contains(&y) {
                        f = 0.105 + f * 0.6
                    }
                    let grassy = matches!(g, G::Grass | G::Meadow);
                    let mut lim = 0.0;
                    let mut hit = |p: f32| {
                        lim += p;
                        f < lim
                    };
                    let near_tree =
                        (-1..=1).any(|a| (-1..=1).any(|b| matches!(self.obj(id, x + a, y + b), Some(Obj::Tree { .. }))));
                    let o = if grassy && !near_tree && hit(tree) {
                        let roll = r.below(5) as u32;
                        let kind = wild_tree(map, x, y, roll);
                        Obj::Tree { kind, stage: if r.chance(0.85) { 4 } else { r.range(1, 3) as u8 }, hp: 14, fruit: 0, age: 0 }
                    } else if hit(rock) || g == G::Rock && r.chance(0.12) {
                        Obj::Rock { kind: if id == MapId::Farm && r.chance(0.03) { 9 } else { 0 }, hp: 2 }
                    } else if grassy && hit(weed) {
                        Obj::Weed(r.below(3) as u8)
                    } else if grassy && hit(twig) {
                        Obj::Twig
                    } else if grassy && hit(grass) {
                        Obj::Grass(r.below(3) as u8)
                    } else if grassy && hit(big) {
                        Obj::BigStump { hp: 16 }
                    } else {
                        continue;
                    };
                    let o = if let Obj::Rock { kind: 9, .. } = o { Obj::Rock { kind: 9, hp: 12 } } else { o };
                    self.put(id, x, y, o);
                }
            }
        }
    }

    /// Saves from before the town grew: clear what grew where streets and houses now are, move anything the
    /// player had set down there to open ground, and step them out of any wall.
    pub(crate) fn settle_into_new_maps(&mut self) {
        let map = static_map(MapId::Town);
        let old = self.objs.remove(&MapId::Town).unwrap_or_default();
        let kept: Vec<_> = old.into_iter().filter(|(_, o)| o.placed()).collect();
        self.scatter(&[MapId::Town]);
        for ((x, y), o) in kept {
            let free = |w: &World, x: i32, y: i32| {
                map.inside(x, y)
                    && !map.is_solid(x, y)
                    && matches!(map.at(x, y), G::Grass | G::Sand)
                    && map.spots.values().all(|s| (s.0 - x).abs() + (s.1 - y).abs() > 2)
                    && !w.obj(MapId::Town, x, y).is_some_and(Obj::placed)
            };
            let spot = nearest((x, y), 0..80, |x, y| free(self, x, y));
            let (x, y) = spot.unwrap_or((x, y));
            self.put(MapId::Town, x, y, o);
        }
        let farm = static_map(MapId::Farm);
        if let Some(o) = self.objs.get_mut(&MapId::Farm) {
            o.retain(|p, o| {
                farm.at(p.0, p.1) != G::Dirt
                    || !matches!(
                        o,
                        Obj::Tree { kind: 0..=9, .. }
                            | Obj::Rock { .. }
                            | Obj::Weed(_)
                            | Obj::Twig
                            | Obj::Grass(_)
                            | Obj::Stump { .. }
                            | Obj::BigStump { .. }
                    )
            })
        }
        // older farms had open ground where the ruins of the coop and barn stand now
        for (lv, a) in [(self.coop, crate::player::COOP_PLOT), (self.barn, crate::player::BARN_PLOT)] {
            if lv > 0 {
                continue;
            }
            for (x, y) in (a.0..a.0 + a.2).flat_map(|x| (a.1..a.1 + a.3).map(move |y| (x, y))) {
                if let Some(c) = self.soil.remove(&(x, y)).and_then(|s| s.crop) {
                    self.give(Stack::new(c.def().seeds, 1));
                }
                let Some(o) = self.objs.get_mut(&MapId::Farm).and_then(|o| o.remove(&(x, y))) else { continue };
                if matches!(
                    o,
                    Obj::Tree { kind: 0..=9, .. }
                        | Obj::Rock { .. }
                        | Obj::Weed(_)
                        | Obj::Grass(_)
                        | Obj::Forage(_)
                        | Obj::Dig
                        | Obj::Twig
                        | Obj::Stump { .. }
                        | Obj::BigStump { .. }
                ) {
                    continue;
                }
                let free = |w: &World, x: i32, y: i32| {
                    farm.inside(x, y)
                        && farm.at(x, y) == G::Grass
                        && !w.tile_blocked(MapId::Farm, x, y, false)
                        && w.obj(MapId::Farm, x, y).is_none()
                        && !w.soil.contains_key(&(x, y))
                };
                let to = nearest((x, y), 0..60, |x, y| free(self, x, y));
                if let Some((x, y)) = to {
                    self.put(MapId::Farm, x, y, o)
                }
            }
        }
        if self.p.map == MapId::Town {
            (self.p.x, self.p.y) = (58.0 * TILE + 8.0, 45.0 * TILE + 12.0)
        }
    }

    /// Things the player has set down that now stand in a wall, a pond or a new piece of furniture move to the nearest
    /// open tile; plain growth there goes, and a crop comes back as its seed.
    pub(crate) fn settle_farm(&mut self) {
        for id in [MapId::Farm, MapId::FarmHouse] {
            let map = static_map(id);
            let bad = |x: i32, y: i32| !map.inside(x, y) || map.is_solid(x, y) || map.at(x, y) == G::Water;
            let mut stuck: Vec<_> = self.objs.get(&id).into_iter().flatten().map(|(p, _)| *p).filter(|p| bad(p.0, p.1)).collect();
            stuck.sort();
            for (x, y) in stuck {
                let Some(o) = self.objs.get_mut(&id).and_then(|o| o.remove(&(x, y))) else { continue };
                if !o.placed() {
                    continue;
                }
                let to = nearest((x, y), 1..60, |x, y| {
                    !bad(x, y) && self.obj(id, x, y).is_none() && !(id == MapId::Farm && self.soil.contains_key(&(x, y)))
                });
                if let Some((x, y)) = to {
                    self.put(id, x, y, o)
                }
            }
        }
        let farm = static_map(MapId::Farm);
        let mut lost: Vec<_> =
            self.soil.keys().filter(|p| farm.is_solid(p.0, p.1) || farm.at(p.0, p.1) == G::Water).copied().collect();
        lost.sort();
        for p in lost {
            if let Some(c) = self.soil.remove(&p).and_then(|s| s.crop) {
                self.give(Stack::new(c.def().seeds, 1))
            }
        }
        if self.p.map == MapId::FarmHouse {
            (self.p.x, self.p.y) = (8.5 * TILE, 5.8 * TILE)
        }
    }

    fn spawn_forage(&mut self) {
        let s = self.season();
        let table: [&[&str]; 4] = [
            &["wild_leek", "dandelion", "violet", "fiddlehead", "morel"],
            &["wild_grape", "sweet_pea", "spiceberry", "chanterelle", "fiddlehead"],
            &["hazelnut", "blackberry", "elderberry", "red_cap", "chanterelle"],
            &["winter_fern", "frost_berry", "snow_truffle", "crocus", "holly"],
        ];
        for (id, n, cap) in
            [(MapId::Forest, 5, 14), (MapId::Town, 2, 5), (MapId::Mountain, 2, 6), (MapId::Beach, 3, 8), (MapId::Farm, 1, 3)]
        {
            let have =
                self.objs.get(&id).map(|o| o.values().filter(|v| matches!(v, Obj::Forage(_) | Obj::Dig)).count()).unwrap_or(0);
            if have >= cap {
                continue;
            }
            let map = static_map(id);
            for _ in 0..n {
                for _ in 0..40 {
                    let (x, y) = (self.rng.below(map.w as usize) as i32, self.rng.below(map.h as usize) as i32);
                    if !map.is_wild(x, y) || self.obj(id, x, y).is_some() || self.soil.contains_key(&(x, y)) && id == MapId::Farm
                    {
                        continue;
                    }
                    let o = if self.rng.chance(0.18) {
                        Obj::Dig
                    } else if id == MapId::Beach {
                        Obj::Forage(it(self.rng.pick(&["sea_shell", "coral", "sea_glass", "driftwood", "sea_shell"])))
                    } else {
                        Obj::Forage(it(self.rng.pick(table[s])))
                    };
                    self.put(id, x, y, o);
                    break;
                }
            }
        }
    }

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
        self.give(Stack { id: def.item, n: 1, q, of: None });
        if n > 1 {
            self.give(Stack { id: def.item, n: n - 1, q: 0, of: None })
        }
        // Stardew's formula: 16 * ln(0.018 * price + 1)
        let xp = (16.0 * (0.018 * def.item.def().price as f32 + 1.0).ln()).round() as u32;
        self.xp(S_FARM, xp);
        self.count("harvest", 1);
        self.fx("leaf", x, y);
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

    // ---- machines ----
    pub fn work_machine(&mut self, x: i32, y: i32) {
        let m = self.p.map;
        let Some(Obj::Machine { id, input, out, left }) = self.obj(m, x, y).cloned() else { return };
        let key = id.key();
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
                    ) =>
            {
                Some((Stack { of: Some(h.id), ..Stack::new(it("wine"), 1) }, 1, None, 5400.0))
            }
            "keg" if hc == Cat::Crop => Some((Stack { of: Some(h.id), ..Stack::new(it("juice"), 1) }, 1, None, 3600.0)),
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

    // ---- animals ----
    pub fn add_animal(&mut self, kind: &str, coat: u8) {
        let used: Vec<String> = self.animals.iter().map(|a| a.name.clone()).collect();
        let free: Vec<_> = NAMES.iter().filter(|n| !used.contains(&n.to_string())).collect();
        let name = if free.is_empty() { format!("Bun {}", used.len()) } else { free[self.rng.below(free.len())].to_string() };
        self.animals.push(Animal {
            kind: kind.into(),
            name,
            coat,
            age: 0,
            friend: 0,
            mood: 180,
            fed: true,
            petted: false,
            ready: false,
            since: 0,
            expecting: false,
            map: None,
            x: 0.0,
            y: 0.0,
            dir: Dir::Down,
            t: 0.0,
            moving: false,
            eating: 0.0,
        });
        self.place_animals();
    }
    pub fn animals_in(&self, barn: bool) -> usize {
        self.animals.iter().filter(|a| a.k().barn == barn).count()
    }
    pub fn animal_near(&self, t: (i32, i32)) -> Option<usize> {
        let (cx, cy) = (t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 10.0);
        closest(
            self.animals
                .iter()
                .enumerate()
                .filter(|(_, a)| a.map == Some(self.p.map))
                .map(|(i, a)| (i, (a.x - cx).abs().max((a.y - cy).abs()))),
            15.0,
        )
    }
    pub fn pet_animal(&mut self, i: usize) {
        let shep = self.p.perk("shepherd");
        let a = &mut self.animals[i];
        let (x, y, m) = (a.x, a.y, a.map.unwrap());
        if a.ready && a.adult() && a.kind != "pig" {
            // Stardew's produce quality model.
            let k = a.k();
            let score = a.friend as f32 / 1000.0 - (1.0 - a.mood as f32 / 225.0) + if shep { 0.2 } else { 0.0 };
            let large = k.large != k.product && a.friend >= 200 && self.rng.chance((a.friend as f32 + a.mood as f32) / 1600.0);
            let q = if score > 0.95 && self.rng.chance(score / 2.0) {
                3
            } else if self.rng.chance(score / 2.0) {
                2
            } else if self.rng.chance(score) {
                1
            } else {
                0
            };
            let rare = a.kind == "chicken" && a.coat == 4;
            let id = if rare && self.rng.chance(0.25) {
                "golden_egg"
            } else if large {
                k.large
            } else {
                k.product
            };
            a.ready = false;
            a.friend = (a.friend + 5).min(1000);
            self.give(Stack { id: it(id), n: 1, q, of: None });
            self.xp(S_RANCH, 10);
            self.count("produce", 1);
            self.sfx("pickup");
        }
        let a = &mut self.animals[i];
        if !a.petted {
            a.petted = true;
            a.friend = (a.friend + if shep { 30 } else { 15 }).min(1000);
            a.mood = (a.mood + 35).min(255);
            a.eating = 0.0;
            a.moving = false;
            a.t = 1.5;
            let v = match a.kind.as_str() {
                "chicken" => "cluck",
                "duck" => "quack",
                "cow" => "moo",
                "goat" | "sheep" => "baa",
                "pig" => "oink",
                _ => "squeak",
            };
            self.ev.push(Ev::Fx("heart", m, x, y - 14.0));
            self.sfx(v);
            self.xp(S_RANCH, 5);
            self.count("pets", 1);
            self.p.act = Some(Action { kind: ActKind::Pet, t: 0.0, dur: 0.35, done: true, target: (0, 0), charge: 0 });
        } else {
            let s = format!(
                "{} the {}  {}",
                a.name,
                a.k().name,
                "♥".repeat(a.hearts() as usize) + &"♡".repeat(5 - a.hearts() as usize)
            );
            self.toast(s);
        }
    }
    pub fn treat_animal(&mut self, i: usize) {
        let a = &self.animals[i];
        let (barn, full) = (a.k().barn, a.hearts() >= 3 && a.adult());
        let cap = COOP_CAP[if barn { self.barn } else { self.coop } as usize];
        if !full {
            return self.toast(format!("{} isn't fond enough of you yet (3 hearts).", a.name));
        }
        if self.animals_in(barn) >= cap {
            return self.toast("There's no room for a little one.");
        }
        self.p.take_held(1);
        self.animals[i].expecting = true;
        let (x, y, m) = (self.animals[i].x, self.animals[i].y, self.p.map);
        self.ev.push(Ev::Fx("heart", m, x, y - 14.0));
        self.toast(format!("{} looks delighted. Check back in the morning!", self.animals[i].name));
        self.sfx("magic");
    }

    pub fn place_animals(&mut self) {
        let out = self.weather == Weather::Sun || self.weather == Weather::Wind;
        let outside = out && self.season() != 3 && self.hour() < self.sun().1 - 1.0;
        let (mut c, mut b) = (0, 0);
        for a in &mut self.animals {
            let barn = a.k().barn;
            let i = if barn {
                b += 1;
                b - 1
            } else {
                c += 1;
                c - 1
            };
            if outside {
                a.map = Some(MapId::Farm);
                let (x, y) = if barn { (62 + i % 5 * 2, 19 + i / 5 * 2) } else { (53 + i % 4 * 2, 19 + i / 4 * 2) };
                a.x = x as f32 * TILE + 8.0;
                a.y = y as f32 * TILE + 12.0;
            } else {
                let m = if barn { MapId::Barn } else { MapId::Coop };
                a.map = Some(m);
                let s = static_map(m).spots[&format!("a{}", i % 8)];
                a.x = s.0 as f32 * TILE + 8.0;
                a.y = s.1 as f32 * TILE + 12.0;
            }
            a.t = i as f32 * 0.7;
        }
    }

    pub(crate) fn tick_animals(&mut self, dt: f32) {
        if self.animals.is_empty() {
            return;
        }
        if self.hour() >= self.sun().1 - 1.0
            && self.animals.iter().any(|a| a.map == Some(MapId::Farm))
            && self.p.map != MapId::Farm
        {
            self.place_animals();
        }
        for i in 0..self.animals.len() {
            let mut a = self.animals[i].clone();
            if a.map != Some(self.p.map) {
                continue;
            }
            a.t -= dt;
            if a.t <= 0.0 {
                a.moving = !a.moving && self.rng.chance(0.6);
                a.t = 0.6 + self.rng.f() * 2.2;
                a.eating = 0.0;
                if a.moving {
                    a.dir = [Dir::Down, Dir::Up, Dir::Left, Dir::Right][self.rng.below(4)]
                } else if self.rng.chance(0.5) {
                    a.eating = a.t
                }
            }
            if a.moving {
                let (dx, dy) = a.dir.v();
                let sp = if a.k().barn { 14.0 } else { 20.0 };
                let (nx, ny) = (a.x + dx as f32 * sp * dt, a.y + dy as f32 * sp * dt);
                let m = a.map.unwrap();
                let (tx, ty) = ((nx / TILE) as i32, (ny / TILE) as i32);
                // Keep the herd around the pasture side of the farm.
                let home = m != MapId::Farm || (48..76).contains(&tx) && (18..42).contains(&ty);
                if home
                    && !self.box_blocked(m, nx, ny, false)
                    && self.map(m).at(tx, ty) != G::Water
                    && self.map(m).warp_at(tx, ty).is_none()
                {
                    a.x = nx;
                    a.y = ny;
                } else {
                    a.t = 0.0
                }
            }
            if a.eating > 0.0 && a.map == Some(MapId::Farm) {
                let t = ((a.x / TILE) as i32, (a.y / TILE) as i32);
                if let Some(Obj::Grass(_)) = self.obj(MapId::Farm, t.0, t.1) {
                    self.remove(MapId::Farm, t.0, t.1);
                    a.fed = true;
                    a.friend = (a.friend + 8).min(1000);
                    a.mood = 255;
                }
            }
            if a.kind == "pig" && a.ready && a.adult() && a.map == Some(MapId::Farm) && self.rng.chance(dt * 0.05) {
                let t = ((a.x / TILE) as i32, (a.y / TILE) as i32);
                if self.obj(MapId::Farm, t.0, t.1).is_none() && !self.soil.contains_key(&t) {
                    self.put(MapId::Farm, t.0, t.1, Obj::Forage(it("truffle")));
                    a.ready = false;
                }
            }
            self.animals[i] = a;
        }
    }

    // ---- day change ----
    /// Finish the day: ship goods, grow things, roll the weather, wake up.
    pub fn end_day(&mut self, passed_out: bool) {
        let mut sum = Summary { passed_out, ..Default::default() };
        let mut by: std::collections::BTreeMap<String, (u32, i64)> = Default::default();
        let mult = 1.0 + if self.rank() >= 9 { 0.05 } else { 0.0 } + if self.flag("built_harbour") { 0.05 } else { 0.0 };
        for s in std::mem::take(&mut self.ship) {
            let pk = match s.id.def().cat {
                Cat::Crop | Cat::Flower | Cat::Fruit if self.p.perk("tiller") => 1.1,
                Cat::Animal if self.p.perk("rancher") => 1.2,
                Cat::Fish if self.p.perk("fisher") => 1.25,
                Cat::Bar if self.p.perk("smith") => 1.3,
                Cat::Artisan | Cat::Dish if self.p.perk("connoisseur") => 1.2,
                _ => 1.0,
            };
            let g = (s.price() as f64 * s.n as f64 * pk * mult) as i64;
            let e = by.entry(s.name()).or_default();
            e.0 += s.n;
            e.1 += g;
            self.count("ship", s.n);
            *self.stats.entry(format!("ship_{}", s.id.key())).or_default() += s.n;
        }
        for (k, (n, g)) in by {
            sum.total += g;
            sum.lines.push((k, n, g));
        }
        sum.lines.sort_by_key(|l| -l.2);
        self.p.gold += sum.total;
        sum.renown = ((sum.total / 60) as u32).min(40);
        self.add_renown(sum.renown);
        if passed_out {
            let fee = (self.p.gold / 10).min(1000);
            self.p.gold -= fee;
            sum.notes.push(format!("Someone carried you home. Lost {fee}g along the way."));
        }
        let (old_season, late) = (self.season(), self.min >= 1440.0);
        let winter_before = old_season == 3;
        self.day += 1;
        self.min = DAY_START;
        self.acc_min = 0.0;
        self.weather = self.tomorrow;
        let new_season = self.season() != old_season;
        self.mine = None;
        self.objs.remove(&MapId::Mine);
        self.fest = None;
        self.fest_done = None;

        // crops
        let season = self.season();
        let retain = self.p.perk("dew");
        let keys: Vec<_> = self.soil.keys().copied().collect();
        let scare: Vec<(i32, i32)> = self
            .objs
            .get(&MapId::Farm)
            .map(|o| {
                o.iter()
                    .filter(|(_, v)| matches!(v, Obj::Machine { id, .. } if id.key() == "scarecrow"))
                    .map(|(k, _)| *k)
                    .collect()
            })
            .unwrap_or_default();
        let mut crows = 0;
        let planted = self.soil.values().filter(|s| s.crop.is_some()).count();
        for k in keys {
            let mut s = self.soil.remove(&k).unwrap();
            let quick = matches!(s.fert.map(|f| f.key()), Some("speed_gro"));
            let dewy = matches!(s.fert.map(|f| f.key()), Some("retain_soil"));
            if let Some(c) = &mut s.crop {
                if !c.dead {
                    if s.water {
                        grow(c, 1.0);
                        if quick && self.rng.chance(0.17) || self.p.perk("agronomist") && self.rng.chance(0.1) {
                            grow(c, 1.0)
                        }
                    }
                    if new_season && !c.def().seasons[season] {
                        c.dead = true
                    }
                    if planted > 15
                        && crows < 3
                        && self.rng.chance(0.004)
                        && !scare.iter().any(|p| (p.0 - k.0).pow(2) + (p.1 - k.1).pow(2) <= 64)
                    {
                        crows += 1;
                        s.crop = None;
                    }
                }
            }
            let keep = s.crop.is_some() || !self.rng.chance(0.12);
            s.water = s.water && (dewy && self.rng.chance(0.66) || retain && self.rng.chance(0.25));
            if keep {
                self.soil.insert(k, s);
            }
        }
        if crows > 0 {
            sum.notes.push(format!("Crows ate {crows} of your crops. A scarecrow would help."))
        }
        if new_season {
            sum.notes.push(format!("{} has come to Wickmere.", SEASONS[season]))
        }

        // sprinklers, machines, trees
        let farm: Vec<((i32, i32), Obj)> =
            self.objs.get(&MapId::Farm).map(|o| o.iter().map(|(k, v)| (*k, v.clone())).collect()).unwrap_or_default();
        for ((x, y), o) in farm {
            match o {
                Obj::Machine { id, input, out, left } => match id.key() {
                    k if k.starts_with("sprinkler") => {
                        let v = sprinkled(k, (x, y));
                        self.wet(&v);
                        if k == "sprinkler_feed" {
                            for t in &v {
                                if let Some(so) = self.soil.get_mut(t) {
                                    if so.fert.is_none() && so.crop.is_none() {
                                        so.fert = Some(it("fertilizer"))
                                    }
                                }
                            }
                        }
                    }
                    "bee_house" if season != 3 && out.is_none() => {
                        let k = format!("bee_{x}_{y}");
                        let d = *self.stats.get(&k).unwrap_or(&0) + 1;
                        self.stats.insert(k.clone(), d);
                        if d >= 4 {
                            self.stats.insert(k, 0);
                            let mut near = None;
                            for (p, s) in &self.soil {
                                if (p.0 - x).abs() + (p.1 - y).abs() <= 5 {
                                    if let Some(c) = &s.crop {
                                        if c.ripe() && c.def().form == "flower" {
                                            near = Some(c.item)
                                        }
                                    }
                                }
                            }
                            self.put(
                                MapId::Farm,
                                x,
                                y,
                                Obj::Machine { id, input, out: Some(Stack { of: near, ..Stack::new(it("honey"), 1) }), left },
                            );
                        }
                    }
                    _ => {}
                },
                Obj::Tree { kind, mut stage, hp, mut fruit, mut age } => {
                    age += 1;
                    if kind >= 10 {
                        if age % 5 == 0 && stage < 4 {
                            stage += 1
                        }
                        if age >= 21 {
                            stage = 4
                        }
                        let f = FRUIT_TREES[kind as usize - 10];
                        if stage == 4 && f.1 == season {
                            fruit = (fruit + 1).min(3)
                        } else if f.1 != season {
                            fruit = 0
                        }
                    } else if stage < 4 && season != 3 && self.rng.chance(0.25) {
                        stage += 1
                    }
                    let hp = if stage == 4 { 14.max(hp) } else { hp };
                    self.put(MapId::Farm, x, y, Obj::Tree { kind, stage, hp, fruit, age });
                    if kind < 10 && stage == 4 && self.rng.chance(0.02) {
                        let (a, b) = (x + self.rng.range(-3, 3), y + self.rng.range(-3, 3));
                        if static_map(MapId::Farm).is_wild(a, b)
                            && self.obj(MapId::Farm, a, b).is_none()
                            && !self.soil.contains_key(&(a, b))
                            && !self.tile_blocked(MapId::Farm, a, b, false)
                        {
                            self.put(MapId::Farm, a, b, Obj::Tree { kind, stage: 0, hp: 4, fruit: 0, age: 0 });
                        }
                    }
                }
                _ => {}
            }
        }
        for m in self.objs.values_mut() {
            for o in m.values_mut() {
                if let Obj::Machine { left, .. } = o {
                    *left -= 480.0
                }
            }
        }
        // wild places recover
        for id in [MapId::Forest, MapId::Mountain, MapId::Town] {
            let map = static_map(id);
            for _ in 0..6 {
                let (x, y) = (self.rng.below(map.w as usize) as i32, self.rng.below(map.h as usize) as i32);
                if map.is_wild(x, y) && self.obj(id, x, y).is_none() && self.objs.get(&id).map(|o| o.len()).unwrap_or(0) < 420 {
                    let o = if map.at(x, y) == G::Rock {
                        Obj::Rock { kind: if self.rng.chance(0.15) { 1 } else { 0 }, hp: 2 }
                    } else {
                        match self.rng.below(4) {
                            0 => Obj::Twig,
                            1 => Obj::Weed(self.rng.below(3) as u8),
                            2 => Obj::Grass(self.rng.below(3) as u8),
                            _ => Obj::Tree {
                                kind: {
                                    let roll = self.rng.below(4) as u32;
                                    wild_tree(map, x, y, roll)
                                },
                                stage: 1,
                                hp: 8,
                                fruit: 0,
                                age: 0,
                            },
                        }
                    };
                    self.put(id, x, y, o);
                }
            }
            let k: Vec<_> = self
                .objs
                .get(&id)
                .map(|o| o.iter().filter(|(_, v)| matches!(v, Obj::Tree { stage, .. } if *stage < 4)).map(|(k, _)| *k).collect())
                .unwrap_or_default();
            for (x, y) in k {
                if self.rng.chance(0.2) {
                    if let Some(Obj::Tree { stage, hp, .. }) = self.obj_mut(id, x, y) {
                        *stage += 1;
                        *hp = 14;
                    }
                }
            }
        }
        if new_season {
            for m in self.objs.values_mut() {
                m.retain(|_, o| !matches!(o, Obj::Forage(_)))
            }
        }
        if winter_before && season == 0 || season != 3 {
            // farm grass spreads slowly
            for _ in 0..4 {
                let (x, y) = (self.rng.range(4, 75), self.rng.range(20, 50));
                if static_map(MapId::Farm).is_wild(x, y)
                    && self.obj(MapId::Farm, x, y).is_none()
                    && !self.soil.contains_key(&(x, y))
                {
                    let v = self.rng.below(3) as u8;
                    self.put(MapId::Farm, x, y, Obj::Grass(v));
                }
            }
        }
        self.spawn_forage();

        self.animals_overnight(&mut sum);

        // recovery (Mistria leaves you a quarter short after fainting)
        let r = if passed_out {
            0.75
        } else if late {
            0.9
        } else {
            1.0
        };
        self.p.stamina = self.p.max_stamina * r;
        self.p.health = self.p.max_health * r;
        self.p.mana = self.p.max_mana;
        self.p.buffs.clear();
        self.p.act = None;
        self.p.charge = 0.0;
        self.p.z = 0.0;
        self.p.vz = 0.0;
        self.p.swim = false;
        self.fishing = None;
        if let Some((t, d)) = self.p.upgrading.clone() {
            if self.day >= d {
                *self.p.tiers.entry(t.clone()).or_default() += 1;
                self.p.upgrading = None;
                self.count("upgrade", 1);
                self.give(Stack::new(it(&t), 1));
                sum.notes.push(format!("Emeric left your new {} by the door.", tool_name(&t, self.p.tier(&t))));
            }
        }
        if let Some((b, d)) = self.build_queue.clone() {
            if self.day >= d {
                match b.as_str() {
                    "coop" => self.coop += 1,
                    "barn" => self.barn += 1,
                    _ => self.p.house += 1,
                }
                self.build_queue = None;
                sum.notes.push(format!("Bram finished work on your {b}."));
            }
        }
        self.roll_weather();
        self.p.map = MapId::FarmHouse;
        self.p.x = 4.5 * TILE;
        self.p.y = 5.8 * TILE;
        self.p.dir = Dir::Down;
        self.last_summary = sum;
        self.start_day();
        self.ev.push(Ev::Open(Ui::DaySummary));
        self.ev.push(Ev::Warp);
    }

    fn wet(&mut self, v: &[(i32, i32)]) {
        for p in v {
            if let Some(s) = self.soil.get_mut(p) {
                s.water = true
            }
        }
    }

    fn animals_overnight(&mut self, sum: &mut Summary) {
        let mut born = vec![];
        let mut hungry = 0;
        for i in 0..self.animals.len() {
            let mut a = self.animals[i].clone();
            if !a.fed && self.hay > 0 {
                self.hay -= 1;
                a.fed = true;
                a.mood = (a.mood + 10).min(255);
            }
            if !a.fed {
                a.friend = (a.friend - 20).max(0);
                a.mood = (a.mood - 100).max(0);
                hungry += 1;
            }
            if !a.petted {
                a.friend = (a.friend - (10 - a.friend / 200)).max(0);
                a.mood = (a.mood - 20).max(0);
            }
            a.age += 1;
            a.since += 1;
            if a.adult() && a.fed && a.since >= a.k().every && (a.mood >= 70 || self.rng.chance(a.mood as f32 / 70.0)) {
                a.ready = true;
                a.since = 0;
            }
            if a.expecting {
                a.expecting = false;
                let n = a.k().coats.len();
                // Mostly the parent's coat; sometimes a step rarer.
                let c = if self.rng.chance(0.3) {
                    (a.coat as usize + 1).min(n - 1)
                } else if self.rng.chance(0.3) {
                    self.rng.below(n - 1)
                } else {
                    a.coat as usize
                };
                born.push((a.kind.clone(), c as u8));
            }
            a.fed = false;
            a.petted = false;
            self.animals[i] = a;
        }
        if hungry > 0 {
            sum.notes.push(format!("{hungry} of your animals went hungry. They need hay or fresh grass."))
        }
        for (k, c) in born {
            self.add_animal(&k, c);
            let a = self.animals.last().unwrap();
            sum.notes.push(format!("A baby {} was born! You named it {}.", a.k().name.to_lowercase(), a.name));
        }
    }

    fn roll_weather(&mut self) {
        // tomorrow's forecast; festivals always get fair weather
        let d = self.day + 1;
        let (s, dom) = ((d / 28 % 4) as usize, d % 28 + 1);
        if DATA.fests.iter().any(|f| f.season == s && f.day == dom) {
            self.tomorrow = if s == 3 { Weather::Snow } else { Weather::Sun };
            return;
        }
        let r = self.rng.f();
        self.tomorrow = match s {
            0 => {
                if r < 0.2 {
                    Weather::Rain
                } else if r < 0.35 {
                    Weather::Wind
                } else {
                    Weather::Sun
                }
            }
            1 => {
                if r < 0.1 {
                    Weather::Rain
                } else if r < 0.2 {
                    Weather::Storm
                } else {
                    Weather::Sun
                }
            }
            2 => {
                if r < 0.2 {
                    Weather::Rain
                } else if r < 0.25 {
                    Weather::Storm
                } else if r < 0.45 {
                    Weather::Wind
                } else {
                    Weather::Sun
                }
            }
            _ => {
                if r < 0.55 {
                    Weather::Snow
                } else {
                    Weather::Sun
                }
            }
        };
        if self.day < 2 {
            self.tomorrow = if self.day == 1 { Weather::Rain } else { Weather::Sun }
        }
    }

    pub(crate) fn start_day(&mut self) {
        if self.raining() {
            for s in self.soil.values_mut() {
                s.water = true
            }
        }
        self.works_overnight();
        self.place_npcs_for_day();
        self.place_animals();
        self.roll_requests();
        if let Some(f) = self.festival_today() {
            self.last_summary.notes.push(format!("Today: the {} at {}!", f.name, MapId::from_key(&f.map).unwrap().title()));
        }
        let today = (self.season(), self.dom());
        for n in &DATA.npcs {
            if n.birthday == today && n.id != "isolde" && !self.not_arrived(&n.id) {
                self.last_summary.notes.push(format!("It's {}'s birthday.", n.first))
            }
        }
        self.check_quests();
    }
}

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
pub const TIER_NAMES: [&str; 6] = ["Worn", "Copper", "Iron", "Silver", "Gold", "Glimmerite"];
pub fn tool_name(t: &str, tier: u8) -> String {
    if crate::loot::blade(t).is_some() {
        return it(t).def().name.clone();
    }
    format!("{} {}", TIER_NAMES[tier.min(5) as usize], it(t).def().name)
}
fn machine_help(k: &str) -> &'static str {
    match k {
        "furnace" => "Hold 5 ore (and have 1 coal) to smelt a bar.",
        "preserves" => "Hold a fruit or vegetable to make jam.",
        "keg" => "Hold fruit for wine or vegetables for juice.",
        "cheese_press" => "Hold milk to make cheese.",
        "mayo_maker" => "Hold an egg to make mayonnaise.",
        "loom" => "Hold wool or fleece to weave cloth.",
        "mill" => "Hold wheat, beet, sunflower, corn or truffle.",
        "seed_maker" => "Hold a crop to turn it into seeds.",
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
