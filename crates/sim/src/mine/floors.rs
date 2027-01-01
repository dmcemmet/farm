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
            _ => generate(self.floor_seed(), floor),
        }
    }
    pub fn enter_floor(&mut self, floor: u32) {
        let floor = floor.clamp(1, 100);
        let holy = floor == self.temple_floor();
        let (map, start) = self.floor_plan(if holy { FloorKind::Temple } else { FloorKind::Normal }, floor);
        let mut r = Rng::mix(&[self.seed, self.day as u64, floor as u64, 9]);
        if self.p.map == MapId::Mine {
            self.sweep(48.0)
        }
        self.drops.retain(|d| d.map != MapId::Mine);
        self.objs.insert(MapId::Mine, Default::default());
        self.dents.retain(|k, _| k.0 != MapId::Mine);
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
        let b = biome(floor);
        let mut free: Vec<(i32, i32)> = vec![];
        for y in 0..map.h {
            for x in 0..map.w {
                let d = (x - start.0).abs() + (y - start.1).abs();
                if map.at(x, y) == G::CaveFloor && !map.is_solid(x, y) && d > 2 && map.warp_at(x, y).is_none() {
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
        if r.chance(0.35) && !matches!(kind, FloorKind::Boss | FloorKind::Temple) {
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
            FloorKind::Temple => {
                if self.flag("quiet_bell") {
                    0
                } else {
                    9
                }
            }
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
}

pub(crate) fn generate(seed: u64, floor: u32) -> (Map, (i32, i32)) {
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

pub(crate) fn spawn(kind: usize, p: (i32, i32), floor: u32, r: &mut Rng) -> Mon {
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
    }
}
