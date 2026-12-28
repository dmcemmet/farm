//! The Underglow: 100 generated floors, five biomes, monsters and combat.
use crate::data::*;
use crate::map::*;
use crate::rng::{hash2, Rng};
use crate::world::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ai {
    Hop,
    Fly,
    Ambush,
    Shoot,
    Chase,
    Shade,
    Boss,
}

pub struct MonKind {
    pub id: &'static str,
    pub name: &'static str,
    pub ai: Ai,
    pub hp: i32,
    pub dmg: i32,
    pub speed: f32,
    pub xp: u32,
    pub loot: &'static str,
    pub biome: u32,
    pub col: (u32, u32),
}
macro_rules! mk {
    ($id:expr,$n:expr,$ai:ident,$hp:expr,$d:expr,$s:expr,$xp:expr,$l:expr,$b:expr,$c:expr) => {
        MonKind { id: $id, name: $n, ai: Ai::$ai, hp: $hp, dmg: $d, speed: $s, xp: $xp, loot: $l, biome: $b, col: $c }
    };
}
pub const MONSTERS: [MonKind; 16] = [
    mk!("slime", "Moss Slime", Hop, 18, 6, 78.0, 4, "slime_goo", 0, (0x68c860, 0xc0ffb0)),
    mk!("bat", "Cave Bat", Fly, 14, 7, 62.0, 5, "bat_wing", 0, (0x6e5860, 0xb89a98)),
    mk!("clod", "Rock Clod", Ambush, 28, 8, 48.0, 7, "clod_core", 0, (0x9aa0ac, 0xf0a870)),
    mk!("tideslime", "Tide Slime", Hop, 42, 11, 86.0, 8, "slime_goo", 1, (0x4898d8, 0xb0e8ff)),
    mk!("crab", "Lantern Crab", Chase, 55, 13, 56.0, 10, "crab_shell", 1, (0xd06848, 0xffb090)),
    mk!("jelly", "Drift Jelly", Shoot, 38, 12, 26.0, 10, "slime_goo", 1, (0xd888c8, 0xffe0f8)),
    mk!("sporeling", "Sporeling", Shoot, 70, 15, 30.0, 13, "spore_cap", 2, (0xa04c5c, 0xf0dcc0)),
    mk!("rootling", "Rootling", Chase, 95, 17, 62.0, 14, "fiber", 2, (0x8a6840, 0x90c858)),
    mk!("deepclod", "Deep Clod", Ambush, 110, 19, 54.0, 15, "clod_core", 2, (0x7a7a90, 0xd0e0f8)),
    mk!("ember", "Ember Wisp", Shoot, 110, 21, 42.0, 18, "ember_ash", 3, (0xf06828, 0xffe060)),
    mk!("magslime", "Magma Slime", Hop, 150, 24, 96.0, 20, "slime_goo", 3, (0xd84020, 0xffb040)),
    mk!("cinderbat", "Cinder Bat", Fly, 105, 22, 78.0, 18, "bat_wing", 3, (0x8a3028, 0xff9040)),
    mk!("bonelamp", "Bonelamp", Chase, 190, 27, 66.0, 25, "bone_shard", 4, (0xece4d0, 0x58d8c8)),
    mk!("shade", "Gloamling", Shade, 160, 29, 84.0, 28, "gloam_wisp", 4, (0x4c4250, 0xf0c070)),
    mk!("ghostbat", "Pale Flit", Fly, 140, 26, 88.0, 24, "gloam_wisp", 4, (0xb8c0c8, 0xffffff)),
    mk!("gloam", "The Gloam", Boss, 1400, 30, 40.0, 500, "gloam_wisp", 9, (0x443844, 0xf0b058)),
];

#[derive(Clone, Debug)]
pub struct Mon {
    pub kind: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max: i32,
    pub t: f32,
    pub state: u8,
    pub flash: f32,
    pub z: f32,
    pub anim: f32,
    pub dead: bool,
}
impl Mon {
    pub fn k(&self) -> &'static MonKind {
        &MONSTERS[self.kind]
    }
}
#[derive(Clone, Debug)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub dmg: i32,
    pub col: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorKind {
    Normal,
    Lift,
    Arena,
    Lever,
    Treasure,
    Fountain,
    Boss,
}

pub struct Mine {
    pub floor: u32,
    pub map: Map,
    pub mons: Vec<Mon>,
    pub shots: Vec<Shot>,
    pub kind: FloorKind,
    pub ladder: bool,
    pub start: (i32, i32),
}

pub const BIOMES: [&str; 5] = ["Upper Hollows", "Tidal Caves", "Deeproot", "Cinderways", "Lantern Ruins"];
pub fn biome(floor: u32) -> u32 {
    ((floor.max(1) - 1) / 20).min(4)
}

/// Offerings that break the seal on floors 20, 40, 60 and 80.
pub fn seal_cost(floor: u32) -> Option<[(&'static str, u32); 2]> {
    Some(match floor {
        20 => [("copper_bar", 3), ("quartz", 2)],
        40 => [("iron_bar", 4), ("aquamarine", 1)],
        60 => [("silver_bar", 4), ("emerald", 1)],
        80 => [("gold_bar", 4), ("ruby", 1)],
        _ => return None,
    })
}

fn generate(seed: u64, floor: u32) -> (Map, (i32, i32)) {
    for attempt in 0..50 {
        let mut r = Rng::mix(&[seed, floor as u64, attempt, 5]);
        let big = floor % 10 == 0;
        let (w, h) = if floor == 100 {
            (27, 20)
        } else if big {
            (30, 22)
        } else {
            (30 + r.below(12) as i32, 24 + r.below(8) as i32)
        };
        let mut m = Map::blank(MapId::Mine, w, h, G::CaveWall);
        m.biome = biome(floor);
        if floor == 100 {
            m.blob(13, 10, 11, 7, G::CaveFloor);
        } else {
            let p = 0.42 + r.f() * 0.04;
            for y in 3..h - 2 {
                for x in 2..w - 2 {
                    if !r.chance(p) {
                        m.set(x, y, G::CaveFloor)
                    }
                }
            }
            for _ in 0..4 {
                let old = m.g.clone();
                for y in 3..h - 2 {
                    for x in 2..w - 2 {
                        let n = (-1..=1)
                            .flat_map(|a| (-1..=1).map(move |b| (a, b)))
                            .filter(|(a, b)| old[((y + b) * w + x + a) as usize] == G::CaveWall)
                            .count();
                        m.set(x, y, if n >= 5 { G::CaveWall } else { G::CaveFloor });
                    }
                }
            }
            // Two-tile minimum wall height so that faces render properly.
            for y in 3..h - 3 {
                for x in 2..w - 2 {
                    if m.at(x, y) == G::CaveWall && m.at(x, y - 1) == G::CaveFloor && m.at(x, y + 1) == G::CaveFloor {
                        m.set(x, y, G::CaveFloor)
                    }
                }
            }
        }
        // keep the largest connected cavern
        let mut label = vec![0u32; (w * h) as usize];
        let (mut best, mut best_n, mut cur) = (0, 0, 0);
        for y in 0..h {
            for x in 0..w {
                if m.at(x, y) == G::CaveWall || label[(y * w + x) as usize] != 0 {
                    continue;
                }
                cur += 1;
                let mut st = vec![(x, y)];
                label[(y * w + x) as usize] = cur;
                let mut n = 0;
                while let Some((a, b)) = st.pop() {
                    n += 1;
                    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                        let q = (a + dx, b + dy);
                        if m.inside(q.0, q.1) && m.at(q.0, q.1) != G::CaveWall && label[(q.1 * w + q.0) as usize] == 0 {
                            label[(q.1 * w + q.0) as usize] = cur;
                            st.push(q);
                        }
                    }
                }
                if n > best_n {
                    best_n = n;
                    best = cur
                }
            }
        }
        if best_n < 150 {
            continue;
        }
        for i in 0..label.len() {
            if label[i] != best {
                m.g[i] = G::CaveWall
            }
        }
        // entrance: a floor tile with wall above, as high as possible
        let mut start = None;
        'o: for y in 3..h - 3 {
            for k in 0..w / 2 {
                for x in [w / 2 + k, w / 2 - k] {
                    if m.at(x, y) == G::CaveFloor
                        && m.at(x, y - 1) == G::CaveWall
                        && m.at(x, y - 2) == G::CaveWall
                        && m.at(x, y + 1) == G::CaveFloor
                        && m.at(x - 1, y) == G::CaveFloor
                        && m.at(x + 1, y) == G::CaveFloor
                    {
                        start = Some((x, y));
                        break 'o;
                    }
                }
            }
        }
        let Some(start) = start else { continue };
        // pools of water or lava
        if floor != 100 && r.chance(if m.biome == 1 || m.biome == 3 { 0.75 } else { 0.25 }) {
            let g = if m.biome == 3 { G::Lava } else { G::Water };
            for _ in 0..1 + r.below(2) {
                let (cx, cy) = (r.range(6, w - 7), r.range(7, h - 6));
                if (cx - start.0).abs() + (cy - start.1).abs() < 7 {
                    continue;
                }
                let (rx, ry) = (r.range(2, 3), r.range(1, 2));
                for y in cy - ry..=cy + ry {
                    for x in cx - rx..=cx + rx {
                        let e = ((x - cx) as f32 / (rx as f32 + 0.5)).powi(2) + ((y - cy) as f32 / (ry as f32 + 0.5)).powi(2);
                        // leave a walkable rim so the pool never cuts the level in two
                        let rim = (-1..=1).all(|a| (-1..=1).all(|b| m.at(x + a, y + b) != G::CaveWall));
                        if e < 1.0 && rim {
                            m.set(x, y, g)
                        }
                    }
                }
            }
        }
        m.warps.push(Warp { x: start.0, y: start.1 - 1, to: MapId::Mountain, tx: 33, ty: 11 });
        m.set(start.0, start.1 - 1, G::CaveFloor);
        m.prop("mineexit", start.0, start.1 - 1, 1, 1, false);
        // decoration
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                if m.at(x, y) == G::CaveFloor
                    && m.at(x, y - 1) == G::CaveWall
                    && (x, y - 1) != (start.0, start.1 - 1)
                    && hash2(x, y, floor) % 9 == 0
                {
                    m.prop("cavelight", x, y - 1, 1, 1, false);
                }
            }
        }
        return (m, start);
    }
    // Practically unreachable fallback: one plain chamber.
    let mut m = Map::blank(MapId::Mine, 24, 18, G::CaveWall);
    m.biome = biome(floor);
    m.rect(3, 4, 18, 11, G::CaveFloor);
    m.set(12, 3, G::CaveFloor);
    m.warps.push(Warp { x: 12, y: 3, to: MapId::Mountain, tx: 33, ty: 11 });
    m.prop("mineexit", 12, 3, 1, 1, false);
    (m, (12, 4))
}

impl World {
    pub fn enter_mine_gate(&mut self) {
        if !self.flag("mine_open") {
            return self.toast(if self.rank() < 2 {
                "Rusted shut. Wickmere would need to be a livelier town (Rank 2) to reopen it."
            } else {
                "The gate is rusted shut. Perhaps Greta knows more."
            });
        }
        if self.deepest >= 5 {
            self.ev.push(Ev::Open(Ui::Lift))
        } else {
            self.enter_floor(1)
        }
    }

    pub fn enter_floor(&mut self, floor: u32) {
        let floor = floor.clamp(1, 100);
        let (map, start) = generate(self.seed ^ (self.day as u64) << 20, floor);
        let mut r = Rng::mix(&[self.seed, self.day as u64, floor as u64, 9]);
        self.objs.insert(MapId::Mine, Default::default());
        let kind = if floor == 100 {
            FloorKind::Boss
        } else if floor % 5 == 0 {
            FloorKind::Lift
        } else if floor < 3 {
            FloorKind::Normal
        } else {
            match r.below(100) {
                0..=11 => FloorKind::Arena,
                12..=21 => FloorKind::Lever,
                22..=27 => FloorKind::Treasure,
                28..=32 => FloorKind::Fountain,
                _ => FloorKind::Normal,
            }
        };
        let b = biome(floor);
        let mut free: Vec<(i32, i32)> = vec![];
        for y in 0..map.h {
            for x in 0..map.w {
                let d = (x - start.0).abs() + (y - start.1).abs();
                if map.at(x, y) == G::CaveFloor && d > 2 && map.warp_at(x, y).is_none() {
                    free.push((x, y))
                }
            }
        }
        let mut objs: Vec<((i32, i32), Obj)> = vec![];
        let take = |r: &mut Rng, free: &mut Vec<(i32, i32)>| -> Option<(i32, i32)> {
            if free.is_empty() {
                None
            } else {
                let i = r.below(free.len());
                Some(free.swap_remove(i))
            }
        };
        let rocks = match kind {
            FloorKind::Boss => 0,
            FloorKind::Arena | FloorKind::Treasure | FloorKind::Fountain => free.len() / 14,
            _ => free.len() / 6,
        };
        for _ in 0..rocks {
            let Some(p) = take(&mut r, &mut free) else { break };
            let f = r.f();
            let depth = (floor % 20) as f32 / 20.0;
            // Ore type follows depth, exactly one biome per metal as in Mistria.
            let k = if f < 0.13 + depth * 0.06 {
                1 + b as u8
            } else if f < 0.17 && b > 0 {
                b as u8
            } else if f < 0.22 {
                7
            } else if f < 0.225 + 0.02 {
                6
            } else if f < 0.26 {
                8
            } else {
                0
            };
            let hp = match k {
                0 => 2 + b as i32,
                7 | 8 => 3 + b as i32,
                6 => 5 + b as i32 * 2,
                _ => 4 + b as i32 * 3,
            };
            objs.push((p, Obj::Rock { kind: k, hp }));
        }
        for _ in 0..r.below(5) + 1 {
            if kind == FloorKind::Boss {
                break;
            }
            if let Some(p) = take(&mut r, &mut free) {
                objs.push((p, Obj::Crate(b as u8)))
            }
        }
        let shrooms: &[&str] = &["red_cap", "chanterelle", "morel"];
        if r.chance(0.3) && kind != FloorKind::Boss {
            if let Some(p) = take(&mut r, &mut free) {
                objs.push((p, Obj::Forage(it(r.pick(shrooms)))))
            }
        }
        if r.chance(0.35) && kind != FloorKind::Boss {
            if let Some(p) = take(&mut r, &mut free) {
                objs.push((p, Obj::Dig))
            }
        }
        let far = free.iter().copied().max_by_key(|p| (p.0 - start.0).abs() + (p.1 - start.1).abs()).unwrap_or(start);
        let mut ladder = false;
        match kind {
            FloorKind::Lift => {
                objs.push(((start.0 + 1, start.1), Obj::Lift));
                if seal_cost(floor).is_some() && !self.flag(&format!("seal{floor}")) {
                    objs.push((far, Obj::Lever(false)));
                } else {
                    objs.push((far, Obj::Ladder));
                }
                ladder = true;
            }
            FloorKind::Lever => objs.push((far, Obj::Lever(false))),
            FloorKind::Treasure => {
                let v: &[(&str, u32)] = &[
                    ("geode", 3),
                    ("bread", 4),
                    ("speed_gro", 10),
                    ("topaz", 2),
                    ("mana_drop", 1),
                    ("coal", 12),
                    ("starlight_jelly", 1),
                    ("heat_scroll", 1),
                    ("heart_crystal", 1),
                    ("stamina_fruit", 1),
                ];
                let (i, n) = *r.pick(v);
                objs.push((far, Obj::Treasure(Stack::new(it(i), n))));
            }
            FloorKind::Fountain => objs.push((far, Obj::Fountain(false))),
            _ => {}
        }
        let mut loot = Rng::mix(&[self.seed, self.day as u64, floor as u64, 19]);
        for k in self.hide_loot(&mut loot, floor, kind) {
            // tucked against a wall where there is one, out of the way of the ladder
            let taken = |p: &(i32, i32)| objs.iter().any(|o| o.0 == *p);
            let spots: Vec<(i32, i32)> = free
                .iter()
                .copied()
                .filter(|p| {
                    !taken(p)
                        && map.at(p.0, p.1 - 1) == G::CaveWall
                        && map.at(p.0, p.1 + 1) == G::CaveFloor
                        && !map.props.iter().any(|q| q.x == p.0 && q.y == p.1 - 1)
                })
                .collect();
            if !spots.is_empty() {
                let p = spots[loot.below(spots.len())];
                if !taken(&p) {
                    objs.push((p, Obj::Cache(k, false)))
                }
            }
        }
        for (p, o) in objs {
            self.put(MapId::Mine, p.0, p.1, o);
        }

        let mut mons = vec![];
        let pool: Vec<usize> = (0..MONSTERS.len()).filter(|i| MONSTERS[*i].biome == b).collect();
        let n = match kind {
            FloorKind::Boss => 0,
            FloorKind::Arena => 6 + r.below(3),
            FloorKind::Lift | FloorKind::Fountain => 0,
            _ if floor == 1 => 0,
            _ => 2 + r.below(4),
        };
        for _ in 0..n {
            for _ in 0..30 {
                let p = free[r.below(free.len())];
                if (p.0 - start.0).abs() + (p.1 - start.1).abs() < 7 {
                    continue;
                }
                let k = *r.pick(&pool);
                mons.push(spawn(k, p, floor, &mut r));
                break;
            }
        }
        if kind == FloorKind::Boss && !self.flag("isolde_free") {
            mons.push(spawn(15, (13, 7), floor, &mut r));
        }
        self.mine = Some(Box::new(Mine { floor, map, mons, shots: vec![], kind, ladder, start }));
        self.warp(MapId::Mine, start.0, start.1);
        self.warp_cool = 0.8;
        self.p.dir = Dir::Down;
        if floor > self.deepest {
            self.deepest = floor;
            if floor % 5 == 0 {
                self.toast(format!("The lift now stops at floor {floor}."))
            }
            if floor % 20 == 1 {
                self.toast(format!("You have reached the {}.", BIOMES[b as usize]))
            }
        }
        if kind == FloorKind::Arena {
            self.toast("The way down is sealed until every monster is gone!")
        }
        if kind == FloorKind::Boss && !self.flag("isolde_free") && !self.flag("flame_frost") {
            self.toast("The dark here is immense. Without the four flames you can't end this.");
        }
        self.sfx("descend");
        self.check_quests();
    }

    /// Stardew's ladder odds: 2% + luck + 1/remaining rocks, +4% once the floor is cleared of monsters.
    pub(crate) fn maybe_ladder(&mut self, x: i32, y: i32, from_kill: bool) {
        let rocks =
            self.objs.get(&MapId::Mine).map(|o| o.values().filter(|v| matches!(v, Obj::Rock { .. })).count()).unwrap_or(0);
        let luck = self.luck();
        let Some(m) = &mut self.mine else { return };
        if m.ladder || m.map.at(x, y) != G::CaveFloor {
            return;
        }
        let alive = m.mons.iter().filter(|m| !m.dead).count();
        let p = match m.kind {
            FloorKind::Arena => {
                if alive == 0 {
                    1.0
                } else {
                    0.0
                }
            }
            FloorKind::Lever | FloorKind::Boss => 0.0,
            _ if from_kill => 0.15,
            _ => 0.02 + luck * 0.2 + 1.0 / (rocks as f32 + 1.0) + if alive == 0 { 0.04 } else { 0.0 },
        } + if self.p.perk("spelunker") && !from_kill && m.kind == FloorKind::Normal { 0.04 } else { 0.0 }
            + if !from_kill && m.kind == FloorKind::Normal && self.charm("canary_feather") { 0.03 } else { 0.0 };
        if self.rng.chance(p)
            || rocks == 0 && alive == 0 && !matches!(self.mine.as_ref().unwrap().kind, FloorKind::Lever | FloorKind::Boss)
        {
            self.mine.as_mut().unwrap().ladder = true;
            self.put(MapId::Mine, x, y, Obj::Ladder);
            self.sfx("ladder");
            self.fx("puff", x, y);
            self.toast("A ladder down!");
        }
    }

    pub(crate) fn crate_loot(&mut self, b: u8) {
        let r = self.rng.f();
        let ore = ROCKS[1 + b as usize];
        let (i, n) = if r < 0.25 {
            (ore, 2)
        } else if r < 0.4 {
            ("coal", 2)
        } else if r < 0.5 {
            ("wood", 3)
        } else if r < 0.56 {
            ("bread", 1)
        } else if r < 0.6 {
            ("torch", 2)
        } else {
            return;
        };
        self.give(Stack::new(it(i), n));
    }

    pub(crate) fn mine_interact(&mut self, x: i32, y: i32) {
        let Some(o) = self.obj(MapId::Mine, x, y).cloned() else { return };
        let floor = self.mine.as_ref().map(|m| m.floor).unwrap_or(1);
        match o {
            Obj::Ladder => self.enter_floor(floor + 1),
            Obj::Lift => self.ev.push(Ev::Open(Ui::Lift)),
            Obj::Lever(false) => {
                if let Some(c) = seal_cost(floor) {
                    let miss: Vec<String> = c
                        .iter()
                        .filter(|(i, n)| self.p.count(it(i)) < *n)
                        .map(|(i, n)| format!("{n} {}", it(i).def().name))
                        .collect();
                    if !miss.is_empty() {
                        self.sfx("deny");
                        return self.ev.push(Ev::Note(format!(
                            "A lampkeeper's seal bars the way down. It asks for {}.\n\nStill needed: {}.",
                            c.iter().map(|(i, n)| format!("{n} {}", it(i).def().name)).collect::<Vec<_>>().join(" and "),
                            miss.join(", ")
                        )));
                    }
                    for (i, n) in c {
                        self.p.take(it(i), n);
                    }
                    self.flags.insert(format!("seal{floor}"));
                    self.put(MapId::Mine, x, y, Obj::Ladder);
                    self.ev.push(Ev::Flash(0.5));
                    self.ev.push(Ev::Shake(0.5));
                    self.sfx("flame");
                    self.add_renown(25);
                    return self.toast("The seal dissolves into warm light.");
                }
                self.put(MapId::Mine, x, y, Obj::Lever(true));
                self.sfx("clang");
                let spot = [(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)]
                    .into_iter()
                    .find(|p| self.map(MapId::Mine).at(p.0, p.1) == G::CaveFloor && self.obj(MapId::Mine, p.0, p.1).is_none());
                if let Some(p) = spot {
                    self.put(MapId::Mine, p.0, p.1, Obj::Ladder)
                } else {
                    self.put(MapId::Mine, x, y, Obj::Ladder)
                }
                if let Some(m) = &mut self.mine {
                    m.ladder = true
                }
            }
            Obj::Treasure(s) => {
                self.remove(MapId::Mine, x, y);
                self.sfx("fanfare");
                self.give(s);
                if let Some(m) = &mut self.mine {
                    if !m.ladder {
                        m.ladder = true;
                        self.put(MapId::Mine, x, y, Obj::Ladder);
                    }
                }
            }
            Obj::Cache(k, false) => self.search(x, y, k),
            Obj::Fountain(false) => {
                self.put(MapId::Mine, x, y, Obj::Fountain(true));
                self.p.health = (self.p.health + 20.0).min(self.p.max_health);
                self.p.stamina = (self.p.stamina + 20.0).min(self.p.max_stamina);
                self.sfx("magic");
                self.toast("Cool and sweet. +20 health, +20 stamina");
            }
            _ => {}
        }
    }

    pub fn sword_damage(&self, tier: u8) -> i32 {
        [7, 14, 23, 36, 54, 82][tier.min(5) as usize]
            + self.p.level(S_COMBAT) as i32
            + self.p.buff("attack")
            + if self.p.perk("duelist") { 5 } else { 0 }
            + if self.charm("cinder_bead") { 6 } else { 0 }
    }

    /// What a held weapon does before luck comes into it.
    pub fn blade_damage(&self, id: &str) -> i32 {
        let sword = self.sword_damage(self.p.tier("sword"));
        match crate::loot::blade(id) {
            Some(b) => b.dmg + sword - [7, 14, 23, 36, 54, 82][self.p.tier("sword").min(5) as usize],
            None => sword,
        }
    }

    pub(crate) fn sword_hit(&mut self, id: &str) {
        if self.p.map != MapId::Mine {
            return;
        }
        let (dx, dy) = self.p.dir.v();
        let (cr, reach, push) = crate::loot::blade(id).map_or((0.05, 19.0, 1.0), |b| (b.crit, b.reach, b.push));
        let step = 15.0 + (reach - 19.0) * 0.4;
        let (cx, cy) = (self.p.x + dx as f32 * step, self.p.y - 6.0 + dy as f32 * step);
        let base = self.blade_damage(id);
        let crit = cr * if self.p.perk("keen") { 3.0 } else { 1.0 } + if self.charm("keepers_lens") { 0.08 } else { 0.0 };
        for i in 0..self.mine.as_ref().map_or(0, |m| m.mons.len()) {
            let m = &self.mine.as_ref().unwrap().mons[i];
            let r = if m.k().ai == Ai::Boss { reach + 11.0 } else { reach };
            if m.dead || ((m.x - cx).powi(2) + (m.y - 6.0 - cy).powi(2)).sqrt() > r {
                continue;
            }
            let mut d = self.rng.range(base * 85 / 100, base * 115 / 100).max(1);
            let c = self.rng.chance(crit);
            if c {
                d = d * 5 / 2
            }
            self.hurt_mon(i, d, c, (dx as f32 * push, dy as f32 * push));
        }
        // swat projectiles
        if let Some(m) = &mut self.mine {
            m.shots.retain(|s| (s.x - cx).powi(2) + (s.y - cy).powi(2) > 256.0)
        }
    }

    pub(crate) fn lamp_burst(&mut self) {
        self.ev.push(Ev::Flash(0.35));
        let (px, py) = (self.p.x, self.p.y);
        let d = 40 + self.p.level(S_COMBAT) as i32 * 8;
        for i in 0..self.mine.as_ref().map_or(0, |m| m.mons.len()) {
            let m = &self.mine.as_ref().unwrap().mons[i];
            let (dx, dy) = (m.x - px, m.y - py);
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            if !m.dead && l < 80.0 {
                let k = if matches!(m.k().ai, Ai::Shade | Ai::Boss) { 2 } else { 1 };
                self.hurt_mon(i, d * k, false, (dx / l, dy / l));
            }
        }
    }

    pub fn hurt_mon(&mut self, i: usize, d: i32, crit: bool, push: (f32, f32)) {
        let Some(mine) = &mut self.mine else { return };
        let floor = mine.floor;
        let m = &mut mine.mons[i];
        if m.dead {
            return;
        }
        if m.k().ai == Ai::Ambush && m.state == 0 {
            m.state = 1;
            m.t = 0.5
        }
        m.hp -= d;
        m.flash = 0.18;
        let kb = if m.k().ai == Ai::Boss { 10.0 } else { 150.0 };
        m.vx = push.0 * kb;
        m.vy = push.1 * kb;
        let (x, y, k) = (m.x, m.y, m.k());
        self.ev.push(Ev::Num(MapId::Mine, x, y - 18.0, d, crit));
        self.ev.push(Ev::Sfx("hit"));
        let m = &mut self.mine.as_mut().unwrap().mons[i];
        if m.hp > 0 {
            return;
        }
        m.dead = true;
        self.ev.push(Ev::Fx("poof", MapId::Mine, x, y - 6.0));
        self.sfx("monsterdie");
        self.xp(S_COMBAT, k.xp);
        self.count("slain", 1);
        *self.stats.entry(format!("slain_{}", k.id)).or_default() += 1;
        let luck = self.luck();
        if self.rng.chance(0.55 + luck) {
            let n = self.rng.range(1, 2) as u32;
            self.give(Stack::new(it(k.loot), n))
        }
        if self.rng.chance(0.012) {
            self.give(Stack::new(it("mana_drop"), 1))
        }
        if self.rng.chance(0.006) {
            self.give(Stack::new(it("heart_crystal"), 1))
        }
        if floor >= 60 && self.rng.chance(0.02) {
            self.give(Stack::new(it("moth_dust"), 2))
        }
        if self.p.perk("leech") {
            self.p.health = (self.p.health + 3.0).min(self.p.max_health)
        }
        if k.ai == Ai::Boss {
            self.ev.push(Ev::Shake(1.0));
            self.ev.push(Ev::Flash(1.0));
            if let Some(m) = &mut self.mine {
                m.mons.clear();
                m.shots.clear()
            }
            if self.flag("flame_frost") {
                self.start_event("isolde")
            } else {
                self.toast("The dark gathers itself again. You need the four flames to end this.")
            }
            return;
        }
        let t = ((x / TILE) as i32, ((y - 2.0) / TILE) as i32);
        if self.obj(MapId::Mine, t.0, t.1).is_none() {
            self.maybe_ladder(t.0, t.1, true)
        } else if self.mine.as_ref().is_some_and(|m| m.kind == FloorKind::Arena && !m.ladder && m.mons.iter().all(|m| m.dead)) {
            let s = self.mine.as_ref().unwrap().start;
            self.maybe_ladder(s.0, s.1 + 1, true);
        }
    }

    pub fn hurt_player(&mut self, d: i32, from: (f32, f32)) {
        if self.p.hurt > 0.0 {
            return;
        }
        let def = self.p.buff("defence")
            + self.p.level(S_COMBAT) as i32 / 2
            + if self.p.perk("ironhide") { 4 } else { 0 }
            + if self.charm("limpet_ring") { 3 } else { 0 };
        let d = (d - def).max(1);
        self.p.health -= d as f32;
        self.p.hurt = 0.9;
        self.p.act = None;
        self.ev.push(Ev::Num(self.p.map, self.p.x, self.p.y - 24.0, -d, false));
        self.ev.push(Ev::Shake(0.25));
        self.sfx("hurt");
        let (dx, dy) = (self.p.x - from.0, self.p.y - from.1);
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        for _ in 0..8 {
            let (nx, ny) = (self.p.x + dx / l * 1.8, self.p.y + dy / l * 1.8);
            if !self.box_blocked(self.p.map, nx, ny, false) {
                self.p.x = nx;
                self.p.y = ny
            }
        }
    }

    pub(crate) fn tick_mine(&mut self, dt: f32) {
        if self.p.map != MapId::Mine {
            return;
        }
        let Some(mut mine) = self.mine.take() else { return };
        let (px, py, pz) = (self.p.x, self.p.y, self.p.z);
        let mut hits: Vec<(i32, (f32, f32))> = vec![];
        let mut spawns = vec![];
        let floor = mine.floor;
        let block = |w: &World, map: &Map, x: f32, y: f32| -> bool {
            [(-4.0, -5.0), (4.0, -5.0), (-4.0, 0.0), (4.0, 0.0)].iter().any(|(a, b)| {
                let (tx, ty) = tile_at(x + a, y + b);
                map.is_solid(tx, ty)
                    || map.at(tx, ty) == G::Water
                    || map.warp_at(tx, ty).is_some()
                    || w.obj(MapId::Mine, tx, ty).is_some_and(|o| o.solid())
            })
        };
        for m in &mut mine.mons {
            if m.dead {
                continue;
            }
            let k = m.k();
            m.anim += dt;
            m.flash = (m.flash - dt).max(0.0);
            m.t -= dt;
            let (dx, dy) = (px - m.x, py - m.y);
            let dist = (dx * dx + dy * dy).sqrt().max(0.1);
            let (ux, uy) = (dx / dist, dy / dist);
            let mut mv = (0.0, 0.0);
            let mut fly = false;
            match k.ai {
                Ai::Hop => {
                    if m.state == 0 && m.t <= 0.0 {
                        m.state = 1;
                        m.t = 0.45;
                        if dist < 120.0 {
                            m.vx = ux * k.speed;
                            m.vy = uy * k.speed
                        } else {
                            let a = self.rng.f() * TAU;
                            m.vx = a.cos() * 30.0;
                            m.vy = a.sin() * 30.0
                        }
                    } else if m.state == 1 {
                        m.z = (m.t / 0.45 * PI).sin().max(0.0) * 9.0;
                        mv = (m.vx, m.vy);
                        if m.t <= 0.0 {
                            m.state = 0;
                            m.t = 0.5 + self.rng.f() * 0.8;
                            m.z = 0.0;
                            m.vx = 0.0;
                            m.vy = 0.0
                        }
                    }
                }
                Ai::Fly => {
                    fly = true;
                    m.z = 14.0 + (m.anim * 5.0).sin() * 3.0;
                    if m.t <= 0.0 && dist < 150.0 {
                        m.state = 1 - m.state.min(1);
                        m.t = if m.state == 1 { 1.6 } else { 0.9 }
                    }
                    let s = k.speed;
                    let (tx, ty) = if dist > 150.0 {
                        (0.0, 0.0)
                    } else if m.state == 1 {
                        (ux * s, uy * s)
                    } else {
                        (-uy * s * 0.7 - ux * 12.0, ux * s * 0.7 - uy * 12.0)
                    };
                    m.vx += (tx - m.vx) * (dt * 4.0).min(1.0);
                    m.vy += (ty - m.vy) * (dt * 4.0).min(1.0);
                    mv = (m.vx, m.vy);
                }
                Ai::Ambush => {
                    if m.state == 0 {
                        if dist < 30.0 {
                            m.state = 1;
                            m.t = 0.35
                        }
                    } else if m.t <= 0.0 {
                        m.z = ((m.anim * 9.0).sin().abs()) * 3.0;
                        if dist < 150.0 {
                            mv = (ux * k.speed, uy * k.speed)
                        } else {
                            m.state = 0;
                            m.z = 0.0
                        }
                    }
                }
                Ai::Shoot => {
                    fly = k.id != "sporeling";
                    if fly {
                        m.z = 8.0 + (m.anim * 3.0).sin() * 3.0
                    }
                    let s = k.speed;
                    if dist < 56.0 {
                        mv = (-ux * s, -uy * s)
                    } else if dist > 95.0 && dist < 170.0 {
                        mv = (ux * s, uy * s)
                    }
                    if m.t <= 0.0 && dist < 150.0 {
                        m.t = 2.0 + self.rng.f();
                        m.state = 1;
                        mine.shots.push(Shot {
                            x: m.x,
                            y: m.y - 8.0,
                            vx: ux * 80.0,
                            vy: uy * 80.0,
                            life: 2.6,
                            dmg: k.dmg,
                            col: k.col.1,
                        });
                        self.ev.push(Ev::Sfx("shoot"));
                    }
                }
                Ai::Chase => {
                    if dist < 150.0 {
                        let pulse = if k.id == "crab" && (m.anim % 1.6) > 1.0 { 0.0 } else { 1.0 };
                        mv = (ux * k.speed * pulse, uy * k.speed * pulse);
                    }
                }
                Ai::Shade => {
                    fly = true;
                    if m.state == 0 {
                        mv = (ux * 22.0, uy * 22.0);
                        if dist < 90.0 && m.t <= 0.0 {
                            m.state = 1;
                            m.t = 0.5;
                            m.vx = ux * k.speed * 1.8;
                            m.vy = uy * k.speed * 1.8
                        }
                    } else {
                        mv = (m.vx, m.vy);
                        if m.t <= 0.0 {
                            m.state = 0;
                            m.t = 1.6
                        }
                    }
                }
                Ai::Boss => {
                    fly = true;
                    m.z = 6.0 + (m.anim * 2.0).sin() * 3.0;
                    let rage = m.hp * 2 < m.max;
                    match m.state {
                        1 => {
                            mv = (m.vx, m.vy);
                            if m.t <= 0.0 {
                                m.state = 0;
                                m.t = if rage { 0.9 } else { 1.6 }
                            }
                        }
                        _ => {
                            mv = (ux * 20.0, uy * 20.0);
                            if m.t <= 0.0 {
                                match self.rng.below(4) {
                                    0 | 1 => {
                                        let n = if rage { 16 } else { 10 };
                                        let o = self.rng.f();
                                        for j in 0..n {
                                            let a = (j as f32 + o) / n as f32 * TAU;
                                            mine.shots.push(Shot {
                                                x: m.x,
                                                y: m.y - 14.0,
                                                vx: a.cos() * 62.0,
                                                vy: a.sin() * 62.0,
                                                life: 3.2,
                                                dmg: 22,
                                                col: 0xf0b868,
                                            });
                                        }
                                        self.ev.push(Ev::Sfx("shoot"));
                                        m.t = if rage { 1.3 } else { 2.0 };
                                    }
                                    2 => {
                                        m.state = 1;
                                        m.t = 0.7;
                                        m.vx = ux * 150.0;
                                        m.vy = uy * 150.0
                                    }
                                    _ => {
                                        spawns.push((m.x, m.y));
                                        m.t = 2.4
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if m.flash > 0.0 && k.ai != Ai::Boss {
                mv = (m.vx, m.vy)
            }
            let (nx, ny) = (m.x + mv.0 * dt, m.y + mv.1 * dt);
            if fly {
                m.x = nx.clamp(20.0, mine.map.w as f32 * TILE - 20.0);
                m.y = ny.clamp(30.0, mine.map.h as f32 * TILE - 20.0);
            } else {
                if !block(self, &mine.map, nx, m.y) {
                    m.x = nx
                } else {
                    m.vx = -m.vx * 0.5
                }
                if !block(self, &mine.map, m.x, ny) {
                    m.y = ny
                } else {
                    m.vy = -m.vy * 0.5
                }
            }
            let r = if k.ai == Ai::Boss { 20.0 } else { 11.0 };
            let active = !(k.ai == Ai::Ambush && m.state == 0);
            // hopping over a ground monster avoids the hit
            if active && dist < r && (pz < 6.0 || fly) {
                hits.push((k.dmg + biome(floor) as i32, (m.x, m.y)))
            }
        }
        for s in &mut mine.shots {
            s.life -= dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            if mine.map.is_solid((s.x / TILE) as i32, (s.y / TILE) as i32) {
                s.life = 0.0
            }
            if (s.x - px).abs() < 7.0 && (s.y - (py - 9.0)).abs() < 10.0 && self.p.hurt <= 0.0 && pz < 8.0 {
                hits.push((s.dmg, (s.x, s.y)));
                s.life = 0.0;
            }
        }
        mine.shots.retain(|s| s.life > 0.0);
        mine.mons.retain(|m| !m.dead || m.flash > 0.0 || m.k().ai == Ai::Boss);
        for m in &mut mine.mons {
            if m.dead {
                m.flash -= dt
            }
        }
        for (x, y) in spawns {
            if mine.mons.iter().filter(|m| !m.dead).count() < 5 {
                let mut r = self.rng;
                mine.mons.push(spawn(13, ((x / TILE) as i32, (y / TILE) as i32 + 1), 81, &mut r));
                self.rng.next();
            }
        }
        self.mine = Some(mine);
        for (d, f) in hits {
            self.hurt_player(d, f)
        }
        if self.charm("root_knot") {
            self.p.health = (self.p.health + dt * 0.35).min(self.p.max_health)
        }
    }
}

fn spawn(kind: usize, p: (i32, i32), floor: u32, r: &mut Rng) -> Mon {
    let k = &MONSTERS[kind];
    let hp = if k.ai == Ai::Boss { k.hp } else { k.hp + k.hp * ((floor - 1) % 20) as i32 / 30 };
    Mon {
        kind,
        x: p.0 as f32 * TILE + 8.0,
        y: p.1 as f32 * TILE + 12.0,
        vx: 0.0,
        vy: 0.0,
        hp,
        max: hp,
        t: 0.5 + r.f() * 1.5,
        state: 0,
        flash: 0.0,
        z: 0.0,
        anim: r.f() * 5.0,
        dead: false,
    }
}
