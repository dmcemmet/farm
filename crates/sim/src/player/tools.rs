//! Swinging a tool, and what it does to whatever it hits.
use super::*;

/// What a blow takes off a tree, by the metal of the axe. A grown tree stands 14.
pub const AXE: [i32; 6] = [2, 3, 4, 6, 8, 12];
/// What a blow takes off a rock, by the metal of the pickaxe.
pub const PICK: [i32; 6] = [1, 2, 3, 4, 6, 9];
/// What a tile of the farm's old dirt track stands, and one of its cobbles.
pub const TRACK: i32 = 5;
/// A cobble takes a little more.
pub const COBBLE: i32 = 8;
/// The gems in each stretch of the mine.
pub const GEMS: [[&str; 3]; 5] = [
    ["quartz", "amethyst", "topaz"],
    ["quartz", "aquamarine", "jade"],
    ["amethyst", "emerald", "jade"],
    ["ruby", "emerald", "diamond"],
    ["diamond", "moonstone", "ruby"],
];

/// How many tiles a full can waters, by its metal.
pub const CAN: [u8; 6] = [30, 40, 55, 70, 85, 100];

impl World {
    pub fn can_holds(&self) -> u8 {
        CAN[self.p.tier("can").min(5) as usize]
    }
    /// Somewhere to fill the can: a well, a pump, or open water.
    pub fn can_fill(&self, (x, y): (i32, i32)) -> bool {
        self.wet_at(self.p.map, x, y)
            || self.frozen(self.p.map) && self.holes.contains(&(x, y))
            || self.prop_at(self.p.map, x, y).is_some_and(|p| matches!(p.kind.as_str(), "well" | "pump" | "lilypool"))
    }
    pub(super) fn fill_can(&mut self, t: (i32, i32)) {
        if self.p.water < self.can_holds() {
            self.p.water = self.can_holds();
            self.sfx("splash");
            self.fx("splash", t.0, t.1)
        }
    }

    /// Whether a tool would do anything there, so that holding the button down never wastes a swing.
    pub(super) fn worth(&self, key: &str, (x, y): (i32, i32)) -> bool {
        let m = self.p.map;
        let farm = m.tilled();
        let o = self.obj(m, x, y);
        let shrub = |x: i32, y: i32| {
            farm && !self.cleared.contains(&(x, y))
                && !self.farm_building_blocks(x, y)
                && static_map(m).props.iter().any(|p| p.plant() && p.covers(x, y))
        };
        match key {
            "hoe" => matches!(o, Some(Obj::Dig)) || self.tillable(x, y),
            "can" => farm && self.p.water > 0 && self.soil.get(&(x, y)).is_some_and(|s| !s.water),
            "scythe" => {
                let (dx, dy) = self.p.dir.v();
                [(x, y), (x + dy, y + dx), (x - dy, y - dx)].into_iter().any(|(x, y)| match self.obj(m, x, y) {
                    Some(o) => matches!(o, Obj::Weed(_) | Obj::Grass(_) | Obj::Crate(_)),
                    None => match self.soil.get(&(x, y)).filter(|_| farm) {
                        Some(s) => s.crop.as_ref().is_some_and(|c| c.dead || c.ripe()),
                        None => shrub(x, y),
                    },
                })
            }
            "axe" => match o {
                Some(Obj::BigStump { .. }) => self.p.tier(key) > 0,
                Some(o) => matches!(o, Obj::Tree { .. } | Obj::Stump { .. } | Obj::Twig | Obj::Crate(_)),
                None => shrub(x, y),
            },
            "pick" => match o {
                Some(Obj::Rock { kind, .. }) => *kind != 9 || self.p.tier(key) > 1,
                Some(o) => matches!(o, Obj::Crate(_)),
                None if !farm => self.cuttable(x, y),
                None => match self.soil.get(&(x, y)) {
                    Some(s) => s.crop.as_ref().is_none_or(|c| c.dead),
                    None => self.path_at(x, y),
                },
            },
            "net" => self.nettable(),
            _ => true,
        }
    }

    /// Nothing in front of the hoe or the can but beds that have had it.
    fn soil_done(&self, key: &str, t: (i32, i32), charge: u8) -> bool {
        self.p.map.tilled()
            && charge_area(charge.min(self.p.tier(key)), t, self.p.dir)
                .into_iter()
                .all(|t| self.soil.get(&t).is_some_and(|s| key == "hoe" && s.wild == 0 || key == "can" && s.water))
    }

    /// Starts swinging a tool, unless there would be no point. It lands part of the way through the swing.
    pub fn swing(&mut self, tool: ItemId, target: (i32, i32), charge: u8) {
        if self.p.act.is_some() {
            return;
        }
        if tool.key() == "can" && self.can_fill(target) {
            return self.fill_can(target);
        }
        // the bed is wet, or turned over, already
        if matches!(tool.key(), "hoe" | "can") && self.soil_done(tool.key(), target, charge) {
            return;
        }
        if tool.key() == "can" && self.p.water == 0 {
            self.toast("The can is empty. Fill it at the well, or at any water.");
            self.sfx("deny");
            return;
        }
        if self.p.stamina <= 0.0 {
            self.toast("You're exhausted. Eat something or get some rest.");
            self.sfx("deny");
            return;
        }
        // better metal is lighter in the hand as well as sharper
        let dur = match tool.key() {
            "scythe" => 0.34,
            "net" => 0.4,
            "can" => 0.42,
            "hoe" => 0.38,
            _ => 0.46,
        } * (1.0 - 0.05 * self.p.tier(tool.key()) as f32);
        // every third blow at the same thing is a full one
        let solid = match (tool.key(), self.obj(self.p.map, target.0, target.1)) {
            ("axe", Some(Obj::Tree { .. } | Obj::Stump { .. } | Obj::BigStump { .. })) | ("pick", Some(Obj::Rock { .. })) => true,
            ("pick", None) => self.p.map == MapId::Farm && self.path_at(target.0, target.1),
            _ => false,
        };
        let charge = if solid {
            self.rhythm = (target, if self.rhythm.0 == target { self.rhythm.1 % 3 + 1 } else { 1 });
            (self.rhythm.1 == 3) as u8
        } else {
            charge
        };
        self.sfx(match tool.key() {
            "can" => "pour",
            _ => "swing",
        });
        self.p.act = Some(Action { target, charge, ..Action::new(ActKind::Swing(tool), dur) });
    }

    /// The blow told: it stands a moment, and shakes a little if it was a full one.
    fn bite(&mut self, bit: Bite, full: bool) {
        if let Some(a) = &mut self.p.act {
            a.bit = bit;
            a.hold = if full { 0.09 } else { 0.045 }
        }
        if full && bit == Bite::In {
            self.ev.push(Ev::Shake(0.12));
            self.sfx("thud");
            // not across your own back
            if self.p.dir != Dir::Up {
                let (x, y) = self.rhythm.0;
                self.fx("hit", x, y)
            }
        }
    }

    /// What a job takes out of you. A scorching day takes half as much again.
    pub(crate) fn tire(&mut self, base: f32, skill: usize) {
        let c = (base - self.p.level(skill) as f32 * 0.1).max(0.5)
            * if self.charm("work_gloves") { 0.8 } else { 1.0 }
            * if self.scorching() { HEAT } else { 1.0 };
        self.p.stamina = (self.p.stamina - c).max(0.0);
        if self.p.stamina == 0.0 {
            self.toast("You're worn out...")
        }
    }

    /// Apply a tool to the world immediately (animation already handled).
    /// Following Mistria, a swing that achieves nothing costs no stamina.
    pub fn perform(&mut self, tool: ItemId, t: (i32, i32), charge: u8) {
        let m = self.p.map;
        let key = tool.key();
        let tier = self.p.tier(key);
        match key {
            "hoe" => {
                let mut n = 0;
                for (x, y) in charge_area(charge.min(tier), t, self.p.dir) {
                    if let Some(Obj::Dig) = self.obj(m, x, y) {
                        self.dig_up(x, y);
                        n += 1;
                        continue;
                    }
                    // whatever is growing there comes up with the sod
                    if m.tilled() && matches!(self.obj(m, x, y), Some(Obj::Weed(_) | Obj::Grass(_))) {
                        self.cut(x, y);
                    }
                    if self.till(x, y) {
                        n += 1;
                    }
                }
                if n == 0 && m.tilled() && self.path_at(t.0, t.1) && self.obj(m, t.0, t.1).is_none() {
                    self.toast("The path is packed too hard for a hoe. A pickaxe will break it, given time.");
                    self.sfx("clink");
                }
                if n > 0 {
                    self.tire(2.0 + charge as f32, S_FARM);
                    self.sfx("till");
                    self.bite(Bite::In, false)
                }
            }
            "can" => {
                let mut n = 0;
                for (x, y) in charge_area(charge.min(tier), t, self.p.dir) {
                    if !m.tilled() || self.p.water == 0 {
                        break;
                    }
                    if let Some(s) = self.soil.get_mut(&(x, y)) {
                        let new = !s.water;
                        if new {
                            s.water = true;
                            self.p.water -= 1;
                            n += 1;
                        }
                        self.fx(if new { "wet" } else { "water" }, x, y);
                    }
                }
                self.count("water", n);
                if n > 0 && self.p.water == 0 {
                    self.toast("That was the last of the water.")
                }
                if n > 0 {
                    self.tire(1.5 + charge as f32, S_FARM)
                }
            }
            "scythe" => {
                let (dx, dy) = self.p.dir.v();
                let mut hit = false;
                for (x, y) in [t, (t.0 + dy, t.1 + dx), (t.0 - dy, t.1 - dx)] {
                    hit |= self.cut(x, y);
                }
                if hit {
                    self.sfx("cut");
                    self.bite(Bite::In, false)
                }
            }
            "net" => {
                if self.net() {
                    self.sfx("rustle");
                    self.bite(Bite::In, false)
                }
            }
            "axe" => self.chop(t.0, t.1, tier, charge > 0),
            "pick" if self.cuttable(t.0, t.1) => self.cut_ice(t.0, t.1),
            "pick" => self.pick(t.0, t.1, tier, charge > 0),
            _ => {}
        }
    }

    fn dent(&mut self, x: i32, y: i32) {
        let n = self.dents.entry((self.p.map, x, y)).or_default();
        *n = n.saturating_add(1)
    }

    /// Ground a hoe would turn over. What grows wild on it comes up with the sod.
    fn tillable(&self, x: i32, y: i32) -> bool {
        if !self.p.map.tilled()
            || self.soil.get(&(x, y)).is_some_and(|s| s.wild == 0 || s.crop.is_some())
            || self.obj(self.p.map, x, y).is_some_and(|o| !matches!(o, Obj::Weed(_) | Obj::Grass(_)))
        {
            return false;
        }
        let shrub = static_map(self.p.map).props.iter().any(|p| p.plant() && p.covers(x, y));
        if self.p.map == MapId::Farm && self.farm_building_blocks(x, y)
            || !shrub && self.tile_blocked(self.p.map, x, y, false)
            || !matches!(static_map(self.p.map).at(x, y), G::Grass | G::Meadow | G::Dirt)
        {
            return false;
        }
        if static_map(self.p.map).props.iter().any(|p| !p.plant() && p.covers(x, y)) {
            return false;
        }
        self.p.map != MapId::Farm || !self.path_at(x, y)
    }
    /// Digs a bed. False if nothing can be dug here.
    pub fn till(&mut self, x: i32, y: i32) -> bool {
        if self.obj(self.p.map, x, y).is_some() || !self.tillable(x, y) {
            return false;
        }
        // a bed the grass is taking back only wants turning over
        if let Some(s) = self.soil.get_mut(&(x, y)) {
            s.wild = 0;
            self.fx("leaf", x, y);
            self.fx("till", x, y);
            return true;
        }
        self.clear_plants(x, y);
        let wet = self.raining() && self.p.map == MapId::Farm;
        self.soil.insert((x, y), Soil { water: wet, ..Default::default() });
        self.fx("till", x, y);
        self.count("till", 1);
        if self.rng.chance(0.06) {
            self.drop_at(x, y, Stack::new(it("clay"), 1))
        }
        true
    }

    /// Clear one of the farm's own plants for good, whatever size it is.
    fn clear_plants(&mut self, x: i32, y: i32) -> bool {
        if self.p.map != MapId::Farm || self.cleared.contains(&(x, y)) || self.farm_building_blocks(x, y) {
            return false;
        }
        let Some(p) = static_map(MapId::Farm).props.iter().find(|p| p.plant() && p.covers(x, y)) else { return false };
        for (i, j) in (p.x..p.x + p.w).flat_map(|i| (p.y..p.y + p.h).map(move |j| (i, j))) {
            self.cleared.insert((i, j));
            self.fx("leaf", i, j);
        }
        true
    }

    /// What the scythe does to a tile. False if there was nothing to cut.
    pub(super) fn cut(&mut self, x: i32, y: i32) -> bool {
        let m = self.p.map;
        match self.obj(m, x, y).cloned() {
            Some(Obj::Weed(_)) => {
                self.remove(m, x, y);
                self.fx("leaf", x, y);
                if self.rng.chance(0.6) {
                    self.drop_at(x, y, Stack::new(it("fiber"), 1))
                }
                if self.rng.chance(0.04) {
                    self.drop_at(x, y, Stack::new(it("turnip_seeds"), 2))
                }
                self.xp(S_FORAGE, 1);
                true
            }
            Some(Obj::Grass(_)) => {
                self.remove(m, x, y);
                self.fx("leaf", x, y);
                if self.rng.chance(0.5) {
                    self.hay += 1;
                    self.toast(format!("+1 hay in the loft ({})", self.hay));
                }
                true
            }
            Some(Obj::Crate(b)) => {
                self.remove(m, x, y);
                self.fx("wood", x, y);
                self.sfx("break");
                self.crate_loot(x, y, b);
                true
            }
            _ => {
                if m.tilled() {
                    if let Some(s) = self.soil.get(&(x, y)) {
                        if let Some(c) = &s.crop {
                            if c.dead {
                                self.soil.get_mut(&(x, y)).unwrap().crop = None;
                                self.fx("leaf", x, y);
                                return true;
                            }
                            if c.ripe() {
                                return self.harvest(x, y);
                            }
                        }
                    }
                    if !self.soil.contains_key(&(x, y)) && self.obj(m, x, y).is_none() && self.clear_plants(x, y) {
                        if self.rng.chance(0.3) {
                            self.drop_at(x, y, Stack::new(it("fiber"), 1))
                        }
                        return true;
                    }
                }
                false
            }
        }
    }

    /// What the axe does to a tile. `full` is a blow in time with the last one, which does twice as much.
    pub(super) fn chop(&mut self, x: i32, y: i32, tier: u8, full: bool) {
        let m = self.p.map;
        let dmg = AXE[tier.min(5) as usize] + if self.p.perk("lumberjack") { 2 } else { 0 };
        let dmg = dmg * (1 + full as i32);
        let Some(o) = self.obj(m, x, y).cloned() else {
            if self.clear_plants(x, y) {
                self.sfx("cut");
                self.drop_at(x, y, Stack::new(it("fiber"), 1));
            }
            return;
        };
        match o {
            Obj::Tree { kind, stage, hp, fruit, age } => {
                self.tire(2.0, S_WOOD);
                self.sfx("chop");
                self.fx("wood", x, y);
                self.bite(Bite::In, full);
                self.dent(x, y);
                let hp = hp - if stage < 3 { dmg * 3 } else { dmg };
                if hp > 0 {
                    self.put(m, x, y, Obj::Tree { kind, stage, hp, fruit, age });
                    self.fx("treehit", x, y);
                    return;
                }
                self.remove(m, x, y);
                self.sfx("treefall");
                self.ev.push(Ev::Fx(
                    if stage >= 3 { "treefall" } else { "leaf" },
                    m,
                    x as f32 * 16.0 + 8.0,
                    y as f32 * 16.0 + 8.0,
                ));
                if stage >= 3 {
                    let b = if self.p.perk("lumberjack") { 3 } else { 0 };
                    let n = self.rng.range(9, 13) as u32 + b;
                    self.drop_at(x, y, Stack::new(it("wood"), n));
                    let n = self.rng.range(2, 5) as u32;
                    self.drop_at(x, y, Stack::new(it("sap"), n));
                    if kind < 10 {
                        if self.rng.chance(0.6) {
                            self.drop_at(
                                x,
                                y,
                                Stack::new(it(if crate::farm::evergreen(kind) { "pine_cone" } else { "acorn" }), 1),
                            )
                        }
                        self.put(m, x, y, Obj::Stump { hp: 6 });
                    }
                    self.xp(S_WOOD, 12);
                    self.count("trees", 1);
                } else {
                    self.drop_at(x, y, Stack::new(it("wood"), 2));
                    self.xp(S_WOOD, 3);
                }
            }
            Obj::Stump { hp } => {
                self.bite(Bite::In, full);
                self.tire(2.0, S_WOOD);
                self.sfx("chop");
                self.fx("wood", x, y);
                if hp - dmg > 0 {
                    self.put(m, x, y, Obj::Stump { hp: hp - dmg });
                } else {
                    self.remove(m, x, y);
                    self.drop_at(x, y, Stack::new(it("wood"), 4));
                    self.xp(S_WOOD, 3);
                }
            }
            Obj::BigStump { hp } => {
                if tier < 1 {
                    self.toast("The axe bounces off. You'll need a copper one.");
                    self.sfx("clang");
                    self.bite(Bite::Off, full);
                    return;
                }
                self.bite(Bite::In, full);
                self.tire(2.0, S_WOOD);
                self.sfx("chop");
                self.fx("wood", x, y);
                if hp - dmg > 0 {
                    self.put(m, x, y, Obj::BigStump { hp: hp - dmg });
                } else {
                    self.remove(m, x, y);
                    self.drop_at(x, y, Stack::new(it("hardwood"), 2));
                    self.xp(S_WOOD, 25);
                }
            }
            Obj::Twig => {
                self.remove(m, x, y);
                self.sfx("chop");
                self.fx("wood", x, y);
                self.tire(1.0, S_WOOD);
                let n = self.rng.range(1, 2) as u32;
                self.drop_at(x, y, Stack::new(it("wood"), n));
                self.xp(S_WOOD, 1);
            }
            Obj::Crate(_) => {
                self.cut(x, y);
            }
            Obj::Machine { .. } | Obj::Chest(_) | Obj::Deco(_) => self.pick_up_object(x, y),
            _ => {}
        }
    }

    /// What the pickaxe does to a tile, `full` as for `chop`. It also takes up paths.
    pub fn pick(&mut self, x: i32, y: i32, tier: u8, full: bool) {
        let m = self.p.map;
        let dmg = PICK[tier.min(5) as usize] + self.p.buff("mining").max(0) / 2;
        let dmg = dmg * (1 + full as i32);
        match self.obj(m, x, y).cloned() {
            Some(Obj::Rock { kind, hp }) => {
                if kind == 9 && tier < 2 {
                    self.toast("That boulder needs an iron pickaxe.");
                    self.sfx("clang");
                    self.fx("spark", x, y);
                    self.bite(Bite::Off, full);
                    return;
                }
                self.bite(Bite::In, full);
                self.dent(x, y);
                self.tire(2.0, S_MINE);
                self.fx("rock", x, y);
                if hp - dmg > 0 {
                    self.sfx("clink");
                    self.put(m, x, y, Obj::Rock { kind, hp: hp - dmg });
                } else {
                    self.sfx("rockbreak");
                    self.remove(m, x, y);
                    self.rock_loot(kind, x, y);
                }
            }
            Some(Obj::Crate(_)) => {
                self.cut(x, y);
            }
            Some(Obj::Machine { .. } | Obj::Chest(_) | Obj::Deco(_)) => self.pick_up_object(x, y),
            None if m.tilled() => {
                if let Some(s) = self.soil.get(&(x, y)) {
                    if s.crop.as_ref().is_none_or(|c| c.dead) {
                        self.soil.remove(&(x, y));
                        self.fx("dirt", x, y);
                        self.sfx("till");
                    }
                } else if self.path_at(x, y) {
                    // trodden hard over the years: one tile at a time, and several blows to each
                    let had = if self.breaking.0 == (x, y) { self.breaking.1 } else { 0 };
                    let need = if static_map(m).at(x, y) == G::Cobble { COBBLE } else { TRACK };
                    self.bite(Bite::In, full);
                    self.tire(2.0, S_MINE);
                    self.fx("dirt", x, y);
                    self.breaking = ((x, y), had + dmg);
                    if had + dmg < need {
                        self.sfx("clink")
                    } else {
                        self.lifted.insert((x, y));
                        self.sfx("till")
                    }
                }
            }
            _ => {}
        }
    }

    /// What is in a rock of this kind, which is a place in `ROCKS`.
    pub(super) fn rock_loot(&mut self, kind: u8, x: i32, y: i32) {
        let deep = if self.p.map == MapId::Mine { self.mine.as_ref().map(|m| m.floor).unwrap_or(0) } else { 0 };
        let bonus = self.p.perk("prospector") as u32;
        let (id, n, xp): (&str, u32, u32) = match kind {
            0 => ("stone", self.rng.range(1, 2) as u32, 2),
            1..=5 => (ROCKS[kind as usize], self.rng.range(1, 3) as u32 + bonus, [5, 8, 11, 15, 25][kind as usize - 1]),
            6 => (self.rng.pick(&GEMS[(deep / 20).min(4) as usize]), 1, 14),
            7 => ("coal", self.rng.range(1, 2) as u32, 4),
            8 => ("geode", 1, 8),
            _ => ("stone", 12, 15),
        };
        self.drop_at(x, y, Stack::new(it(id), n));
        if kind == 0 {
            if self.rng.chance(0.05 + self.luck().max(0.0) * 0.2) {
                self.drop_at(x, y, Stack::new(it("coal"), 1))
            }
            if self.rng.chance(0.012) {
                self.drop_at(x, y, Stack::new(it("geode"), 1))
            }
        }
        self.xp(S_MINE, xp);
        self.count("rocks", 1);
        if self.p.map == MapId::Mine {
            self.maybe_ladder(x, y, false)
        }
    }

    /// Turns up whatever a patch of loose earth is hiding.
    pub(super) fn dig_up(&mut self, x: i32, y: i32) {
        let m = self.p.map;
        self.remove(m, x, y);
        self.fx("dirt", x, y);
        if m == MapId::Fen && self.rng.chance(0.8) {
            let n = self.rng.range(2, 4) as u32;
            self.drop_at(x, y, Stack::new(it("peat"), n));
            self.xp(S_ARCH, 6);
            self.count("dig", 1);
            return;
        }
        let arts: Vec<ItemId> = (0..DATA.items.len())
            .map(|i| ItemId(i as u16))
            .filter(|i| i.def().cat == Cat::Artifact && !crate::loot::BELOW.iter().any(|b| b.contains(&i.key())))
            .collect();
        // Prefer things the museum has not seen yet.
        let new: Vec<_> = arts.iter().copied().filter(|a| !self.collection.contains_key(a.key())).collect();
        let r = self.rng.f();
        let id = if r < 0.5 && !new.is_empty() {
            self.rng.pick(&new)
        } else if r < 0.65 {
            self.rng.pick(&arts)
        } else if r < 0.8 {
            it("clay")
        } else if r < 0.9 {
            it("geode")
        } else {
            it("moth_dust")
        };
        self.drop_at(x, y, Stack::new(id, 1));
        self.xp(S_ARCH, 15);
        self.count("dig", 1);
    }
}

/// Tiles affected by a charged hoe or watering can.
pub fn charge_area(tier: u8, t: (i32, i32), d: Dir) -> Vec<(i32, i32)> {
    let (dx, dy) = d.v();
    let (px, py) = (-dy, dx); // perpendicular
    let mut v = vec![];
    let (len, half) = match tier {
        0 => (1, 0),
        1 => (3, 0),
        2 => (5, 0),
        3 => (3, 1),
        4 => (6, 1),
        _ => (5, 2),
    };
    for i in 0..len {
        for j in -half..=half {
            v.push((t.0 + dx * i + px * j, t.1 + dy * i + py * j));
        }
    }
    v
}
