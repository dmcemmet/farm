//! Digging out a floor, and what is found on it.
use super::*;

/// Set out on a treasure floor, one of them.
pub const TREASURE: [(&str, u32); 10] = [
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

impl World {
    /// What the gate on the ridge does: says why it's shut, hands you the sword, or lets you in.
    pub fn enter_mine_gate(&mut self) {
        if !self.flag("mine_open") {
            return self.toast(if self.rank() < 2 {
                "Rusted shut. Wickmere would need to be a livelier town (Rank 2) to reopen it."
            } else {
                "The gate is rusted shut. Perhaps Greta knows more."
            });
        }
        if !self.flag("got_sword") {
            let s = Stack::new(it("sword"), 1);
            if !self.p.has_room(&s) {
                return self.toast("Your bag is full.");
            }
            self.flags.insert("got_sword".into());
            self.toast("A sword is leaning by the gate, with a label: \"Odile's. Take it. - Greta\"");
            self.give(s);
            return;
        }
        self.touch_bell();
        if self.deepest >= 5 {
            self.ev.push(Ev::Open(Ui::Lift))
        } else {
            self.enter_floor(1)
        }
    }

    /// The mine is dug anew every day.
    pub(crate) fn floor_seed(&self) -> u64 {
        self.seed ^ (self.day as u64) << 20
    }
    /// The same floor again, for as long as the day lasts.
    pub(crate) fn floor_plan(&self, kind: FloorKind, floor: u32) -> (Map, (i32, i32)) {
        match kind {
            FloorKind::Temple => temple::hall(),
            FloorKind::Under => crate::hunter::undercroft(),
            FloorKind::Sluice => self.drain_plan(),
            _ => digger::generate(self.floor_seed(), floor, kind),
        }
    }
    /// Digs floor `floor` and puts you on it. What kind of floor it is depends on its number and on the day.
    pub fn enter_floor(&mut self, floor: u32) {
        let floor = floor.clamp(1, 100);
        let holy = floor == self.temple_floor();
        let mut r = Rng::mix(&[self.seed, self.day as u64, floor as u64, 9]);
        let kind = if holy {
            FloorKind::Temple
        } else if floor == 100 {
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
        let (map, start) = self.floor_plan(kind, floor);
        if self.p.map == MapId::Mine {
            self.sweep(48.0)
        }
        self.drops.retain(|d| d.map != MapId::Mine);
        self.objs.insert(MapId::Mine, Default::default());
        self.dents.retain(|k, _| k.0 != MapId::Mine);
        let b = biome(floor);
        // only where somebody can walk to
        let walk = digger::steps(&map, start);
        let mut free: Vec<(i32, i32)> = vec![];
        for y in 0..map.h {
            for x in 0..map.w {
                let d = (x - start.0).abs() + (y - start.1).abs();
                let near = walk[(y * map.w + x) as usize] >= 0;
                if near && map.at(x, y) == G::CaveFloor && d > 2 && map.warp_at(x, y).is_none() {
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
            FloorKind::Boss | FloorKind::Temple => 0,
            FloorKind::Arena | FloorKind::Treasure | FloorKind::Fountain => free.len() / 14,
            // a bigger floor isn't a harder one to get out of
            _ => (free.len() / 6).min(56 + free.len() / 40),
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
        if r.chance(0.35) && !matches!(kind, FloorKind::Boss | FloorKind::Temple) {
            if let Some(p) = take(&mut r, &mut free) {
                objs.push((p, Obj::Dig))
            }
        }
        // the longest walk there is, and never where it would be in somebody's way for good
        let far = free
            .iter()
            .copied()
            .filter(|p| digger::spare(&map, *p))
            .max_by_key(|p| (walk[(p.1 * map.w + p.0) as usize], *p))
            .unwrap_or(start);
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
            FloorKind::Temple => {
                objs.retain(|o| o.0 != (26, 6));
                objs.push(((26, 6), Obj::Ladder));
                ladder = true
            }
            FloorKind::Lever => objs.push((far, Obj::Lever(false))),
            FloorKind::Treasure => {
                let (i, n) = r.pick(&TREASURE);
                objs.push((far, Obj::Treasure(Stack::new(it(i), n))));
            }
            FloorKind::Fountain => objs.push((far, Obj::Fountain(false))),
            // somebody got down here before, and left the ladder; finding it is quicker than digging
            FloorKind::Normal if floor > 2 && r.chance(0.35) => {
                objs.push((far, Obj::Ladder));
                ladder = true
            }
            _ => {}
        }
        // the map with what is there for good standing on it
        let mut full = map.clone();
        let mut fill = |p: (i32, i32)| full.solid[(p.1 * map.w + p.0) as usize] = true;
        fill(far);
        if kind == FloorKind::Lift {
            fill((start.0 + 1, start.1))
        }
        let mut loot = Rng::mix(&[self.seed, self.day as u64, floor as u64, 19]);
        for k in self.hide_loot(&mut loot, floor, kind) {
            // tucked against a wall where there is one, out of the way of the ladder
            let taken = |p: &(i32, i32)| objs.iter().any(|o| o.0 == *p);
            let spots: Vec<(i32, i32)> = free
                .iter()
                .copied()
                .filter(|p| {
                    // not right beside anything else that stays: it might be the only way up to it
                    let beside = |q: (i32, i32)| (p.0 - q.0).abs() + (p.1 - q.1).abs() < 2;
                    !taken(p)
                        && !beside(far)
                        && !objs.iter().any(|o| matches!(o.1, Obj::Cache(..)) && beside(o.0))
                        && digger::spare(&full, *p)
                        && map.at(p.0, p.1 - 1) == G::CaveWall
                        && map.at(p.0, p.1 + 1) == G::CaveFloor
                        && !map.props.iter().any(|q| q.x == p.0 && q.y == p.1 - 1)
                })
                .collect();
            if !spots.is_empty() {
                let p = spots[loot.below(spots.len())];
                full.solid[(p.1 * map.w + p.0) as usize] = true;
                objs.push((p, Obj::Cache(k, false)))
            }
        }
        free.retain(|p| !objs.iter().any(|o| o.0 == *p));
        for (p, o) in objs {
            self.put(MapId::Mine, p.0, p.1, o);
        }

        let mut mons = vec![];
        let pool: Vec<usize> = (0..MONSTERS.len()).filter(|i| MONSTERS[*i].biome == b).collect();
        let n = match kind {
            FloorKind::Boss => 0,
            FloorKind::Arena => 6 + r.below(3),
            FloorKind::Temple => {
                if self.flag("quiet_bell") {
                    0
                } else {
                    9
                }
            }
            FloorKind::Lift | FloorKind::Fountain => 0,
            _ if floor == 1 => 0,
            _ => 2 + r.below(4) + (free.len() > 600) as usize,
        };
        for _ in 0..n {
            for _ in 0..30 {
                let p = free[r.below(free.len())];
                if (p.0 - start.0).abs() + (p.1 - start.1).abs() < 7 {
                    continue;
                }
                let k = r.pick(&pool);
                mons.push(spawn(k, p, floor, &mut r));
                break;
            }
        }
        if kind == FloorKind::Boss && !self.flag("isolde_free") {
            mons.push(spawn(15, (13, 7), floor, &mut r));
        }
        self.mine = Some(Box::new(Mine {
            floor,
            map,
            mons,
            shots: vec![],
            bolts: vec![],
            count: 0,
            stop: 0.0,
            kind,
            ladder,
            start,
            friend: None,
            spared: false,
        }));
        self.warp(MapId::Mine, start.0, start.1);
        self.warp_cool = 0.8;
        self.p.dir = Dir::Down;
        self.find_company();
        let company = self.mine.as_ref().is_some_and(|m| !m.mons.is_empty());
        if company && self.flags.insert("fighting".into()) {
            self.toast("Hold the button, then let go, for a charged blow.");
            self.toast("Jump as you walk to leap clear.")
        }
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
        if kind == FloorKind::Temple {
            self.see_temple()
        }
        self.sfx("descend");
        self.check_quests();
    }

    /// Coming down on the edge of something. True if that was the end of this floor.
    pub(crate) fn footing(&mut self) -> bool {
        let Some(m) = &self.mine else { return false };
        let (tx, ty) = self.p.tile();
        let gone = |x: i32, y: i32| m.map.at(x, y) == G::Chasm;
        if !gone(tx, ty) {
            // toes over the edge: a step back from it
            if (-1..=1).any(|a| (-1..=1).any(|b| gone(tx + a, ty + b))) {
                let (cx, cy) = (tx as f32 * TILE + 8.0, ty as f32 * TILE + 11.0);
                self.p.x = self.p.x.clamp(cx - 2.5, cx + 2.5);
                self.p.y = self.p.y.clamp(cy - 2.5, cy + 2.5);
                self.p.kick = (0.0, 0.0)
            }
            return false;
        }
        let (floor, hall) = (m.floor, self.temple_floor());
        // no further than where the lift stops next, and not past anything that has to be seen
        let stop = (floor / 5 + 1) * 5;
        let stop = if floor < hall && hall < stop { hall } else { stop };
        let sealed = !matches!(m.kind, FloorKind::Normal | FloorKind::Treasure | FloorKind::Fountain);
        let hurt = (self.p.max_health * 0.12 + floor as f32 * 0.1).min(self.p.health - 1.0).max(0.0);
        if sealed {
            let d = digger::steps(&m.map, m.start);
            let all = (0..m.map.w * m.map.h).map(|i| (i % m.map.w, i / m.map.w));
            let near = all
                .filter(|p| d[(p.1 * m.map.w + p.0) as usize] >= 0 && !self.tile_blocked(MapId::Mine, p.0, p.1, false))
                .min_by_key(|p| ((p.0 - tx).pow(2) + (p.1 - ty).pow(2), *p))
                .unwrap_or(m.start);
            self.p.health -= hurt;
            self.p.kick = (0.0, 0.0);
            self.ev.push(Ev::Shake(0.5));
            self.sfx("hurt");
            (self.p.x, self.p.y) = (near.0 as f32 * TILE + 8.0, near.1 as f32 * TILE + 11.0);
            self.toast("You catch the edge, and climb back up.");
            return false;
        }
        self.p.health -= hurt;
        self.p.kick = (0.0, 0.0);
        self.ev.push(Ev::Shake(0.5));
        self.sfx("hurt");
        let n = (1 + self.rng.below(3) as u32).min(stop - floor);
        self.count("fell", 1);
        self.enter_floor(floor + n);
        self.toast(if n == 1 { "You fall to the next floor.".into() } else { format!("You fall {n} floors.") });
        true
    }

    /// Stardew's ladder odds: 2% + luck + 1/remaining rocks, +4% once the floor is cleared of monsters.
    pub(crate) fn maybe_ladder(&mut self, x: i32, y: i32, from_kill: bool) {
        let rocks =
            self.objs.get(&MapId::Mine).map(|o| o.values().filter(|v| matches!(v, Obj::Rock { .. })).count()).unwrap_or(0);
        let luck = self.luck();
        let Some(m) = &mut self.mine else { return };
        if m.ladder {
            return;
        }
        // whatever fell on a bridge, or over an edge, leaves it on the nearest firm ground
        let (x, y) = if m.map.at(x, y) == G::CaveFloor {
            (x, y)
        } else {
            let walk = digger::steps(&m.map, m.start);
            let on = |p: &(i32, i32)| m.map.at(p.0, p.1) == G::CaveFloor && walk[(p.1 * m.map.w + p.0) as usize] > 0;
            let all = (0..m.map.w * m.map.h).map(|i| (i % m.map.w, i / m.map.w));
            let Some(p) = all.filter(on).min_by_key(|p| ((p.0 - x).pow(2) + (p.1 - y).pow(2), *p)) else { return };
            p
        };
        let alive = m.mons.iter().filter(|m| !m.dead).count();
        // near the top the way down is easier to come by
        let early = 0.04 * (1.0 - m.floor as f32 / 12.0).max(0.0);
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
            _ => 0.02 + early + luck * 0.2 + 1.0 / (rocks as f32 + 1.0) + if alive == 0 { 0.04 } else { 0.0 },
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

    /// What falls out of a broken crate in biome `b`.
    pub(crate) fn crate_loot(&mut self, x: i32, y: i32, b: u8) {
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
        self.drop_at(x, y, Stack::new(it(i), n));
    }

    /// What the button does down there: ladders, lifts, levers, chests and fountains.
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
                if self.in_drains() {
                    self.open_drain_chest((x, y))
                }
                self.old_seeds(x, y, 0.3);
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
}

impl World {
    /// Harness helper: every rock broken and every monster gone, the last of them wherever it happened to be.
    pub fn dig_out(&mut self) {
        let all: Vec<(i32, i32)> = self.objs.get(&MapId::Mine).into_iter().flatten().map(|o| *o.0).collect();
        for p in all {
            if matches!(self.obj(MapId::Mine, p.0, p.1), Some(Obj::Rock { .. })) {
                self.remove(MapId::Mine, p.0, p.1);
                self.maybe_ladder(p.0, p.1, false)
            }
        }
        for i in 0..self.mine.as_ref().map_or(0, |m| m.mons.len()) {
            let Some(m) = &mut self.mine else { return };
            m.mons[i].dead = true;
            let t = tile_at(m.mons[i].x, m.mons[i].y - 2.0);
            self.maybe_ladder(t.0, t.1, true)
        }
    }
    /// Harness helper: `n` monsters of the place, a little way off.
    pub fn set_monsters(&mut self, n: usize, r: &mut Rng) {
        let (x, y) = self.p.tile();
        let Some(m) = &mut self.mine else { return };
        let pool: Vec<usize> = (0..MONSTERS.len()).filter(|i| MONSTERS[*i].biome == biome(m.floor)).collect();
        m.mons.clear();
        for i in 0..n {
            let k = r.pick(&pool);
            let a = (i as f32 + r.f()) / n as f32 * std::f32::consts::TAU;
            let p = ((x as f32 + a.cos() * 7.0) as i32, (y as f32 + a.sin() * 5.0) as i32);
            m.mons.push(spawn(k, p, m.floor, r))
        }
    }
}

/// A monster of the `kind`th kind on tile `p`, as strong as the floor calls for.
pub(crate) fn spawn(kind: usize, p: (i32, i32), floor: u32, r: &mut Rng) -> Mon {
    let k = &MONSTERS[kind];
    let hp = k.life(floor);
    Mon {
        kind,
        x: p.0 as f32 * TILE + 8.0,
        y: p.1 as f32 * TILE + 12.0,
        vx: 0.0,
        vy: 0.0,
        hp,
        max: hp,
        t: 0.5 + r.f() * 1.5,
        state: if k.ai == Ai::Ambush { HID } else { ROAM },
        flash: 0.0,
        z: 0.0,
        anim: r.f() * 5.0,
        dead: false,
        len: 1.0,
        what: 0,
        kick: (0.0, 0.0),
        reel: 0.0,
        slow: 0.0,
        cold: false,
        burn: (0.0, 0, false),
        by: 0,
        more: 0,
        mood: 0,
        held: 0,
        fed: 0.0,
        home: (0.0, 0.0),
        cool: 0.0,
    }
}
