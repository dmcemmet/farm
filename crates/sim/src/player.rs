//! Player movement, tools, item use and interaction.
use crate::data::*;
use crate::map::*;
use crate::world::*;

pub const REACH: f32 = 30.0;
pub const COOP_DOOR: (i32, i32) = (57, 16);
pub const BARN_DOOR: (i32, i32) = (66, 16);
/// x, y, width, height
pub const COOP_PLOT: (i32, i32, i32, i32) = (55, 13, 6, 4);
pub const BARN_PLOT: (i32, i32, i32, i32) = (63, 12, 8, 5);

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

impl World {
    pub fn target_tile(&self, aim: Option<(f32, f32)>) -> (i32, i32) {
        let (px, py) = self.p.tile();
        if let Some((ax, ay)) = aim {
            let t = tile_at(ax, ay);
            if (t.0 - px).abs() <= 1 && (t.1 - py).abs() <= 1 {
                return t;
            }
        }
        let (dx, dy) = self.p.dir.v();
        (px + dx, py + dy)
    }

    pub(crate) fn tick_player(&mut self, dt: f32, c: &Control) {
        self.p.hurt = (self.p.hurt - dt).max(0.0);
        self.p.cool = (self.p.cool - dt).max(0.0);
        self.p.moving = false;
        let mut fire = None;
        if let Some(a) = &mut self.p.act {
            a.t += dt;
            if a.t >= a.dur * 0.45 && !a.done {
                a.done = true;
                fire = Some(a.clone());
            }
            if a.t >= a.dur {
                self.p.act = None;
            }
        }
        if let Some(a) = fire {
            match &a.kind {
                ActKind::Swing(tool) => self.perform(*tool, a.target, a.charge),
                ActKind::Eat(id) => self.finish_eating(*id),
                _ => {}
            }
        }
        if self.p.z > 0.0 || self.p.vz > 0.0 {
            self.p.vz -= 520.0 * dt;
            self.p.z += self.p.vz * dt;
            if self.p.z <= 0.0 {
                self.p.z = 0.0;
                self.p.vz = 0.0;
                let (tx, ty) = self.p.tile();
                let wet = self.map(self.p.map).at(tx, ty) == G::Water;
                self.ev.push(Ev::Fx(if wet { "splash" } else { "dust" }, self.p.map, self.p.x, self.p.y));
                self.sfx(if wet { "splash" } else { "land" });
            }
        }
        if self.fishing.is_some() {
            return;
        }
        let busy = self.p.act.is_some();
        if !busy {
            self.move_player(dt, c)
        }
        if self.scene.is_some() {
            return;
        }

        if c.jump && self.p.z == 0.0 && !busy {
            self.p.vz = 138.0;
            self.p.z = 0.01;
            self.sfx("jump");
        }
        if busy || self.p.swim && self.p.z == 0.0 {
            if c.interact && self.p.swim {
                self.dive()
            }
            return;
        }
        if c.interact {
            if let Some(a) = c.aim {
                self.face_towards(a)
            }
            self.interact(self.target_tile(c.aim));
            return;
        }
        if let Some(s) = c.spell {
            self.cast(s);
            return;
        }
        self.tick_use(dt, c);
    }

    fn face_towards(&mut self, a: (f32, f32)) {
        let (dx, dy) = (a.0 - self.p.x, a.1 - (self.p.y - 6.0));
        if dx.abs() + dy.abs() > 6.0 {
            self.p.dir = Dir::of(dx, dy)
        }
    }

    fn move_player(&mut self, dt: f32, c: &Control) {
        let len = (c.mx * c.mx + c.my * c.my).sqrt();
        self.p.dance = (self.p.dance - dt).max(0.0);
        if len > 0.15 {
            self.p.dance = 0.0;
            if let Some((x, y)) = self.p.seat.take() {
                self.p.x = x;
                self.p.y = y
            }
        }
        let m = self.p.map;
        if len > 0.15 {
            let k = if len > 1.0 { 1.0 / len } else { 1.0 };
            let (tx, ty) = self.p.tile();
            let mut sp = if c.walk || len < 0.6 { 52.0 / len.clamp(0.4, 1.0) } else { 92.0 };
            if self.p.swim {
                sp = if self.p.perk("swimmer") { 84.0 } else { 58.0 }
            }
            if matches!(self.obj(m, tx, ty), Some(Obj::Deco(i)) if i.key().ends_with("_path")) {
                sp *= 1.15
            }
            sp *= 1.0 + self.p.buff("speed") as f32 * 0.12;
            if self.p.stamina <= 0.0 {
                sp *= 0.6
            }
            if self.p.charge > 0.0 {
                sp *= 0.35
            }
            let (dx, dy) = (c.mx * k * sp * dt, c.my * k * sp * dt);
            if self.p.charge <= 0.0 || c.aim.is_none() {
                self.p.dir = Dir::of(c.mx, c.my)
            }
            let air = self.p.z > 0.0;
            let stuck = self.box_blocked(m, self.p.x, self.p.y, air);
            let (ox, oy) = (self.p.x, self.p.y);
            if stuck || !self.box_blocked(m, self.p.x + dx, self.p.y, air) {
                self.p.x += dx;
            } else if dy.abs() < 0.2 {
                self.nudge(m, dx, 0.0, sp * dt, air);
            }
            if stuck || !self.box_blocked(m, self.p.x, self.p.y + dy, air) {
                self.p.y += dy;
            } else if dx.abs() < 0.2 {
                self.nudge(m, 0.0, dy, sp * dt, air);
            }
            let (w, h) = (self.map(m).w as f32 * TILE, self.map(m).h as f32 * TILE);
            self.p.x = self.p.x.clamp(6.0, w - 6.0);
            self.p.y = self.p.y.clamp(8.0, h - 1.0);
            let d = ((self.p.x - ox).powi(2) + (self.p.y - oy).powi(2)).sqrt();
            self.p.moving = d > 0.05;
            let before = (self.p.walk / 22.0) as i32;
            self.p.walk += d;
            if (self.p.walk / 22.0) as i32 != before && !air {
                let g = self.map(m).at(tx, ty);
                self.sfx(if self.p.swim {
                    "swim"
                } else {
                    match g {
                        G::Cobble | G::Rock | G::CaveFloor => "step_stone",
                        G::Plank | G::Floor => "step_wood",
                        _ => "step_grass",
                    }
                });
                if self.p.swim {
                    self.ev.push(Ev::Fx("ripple", m, self.p.x, self.p.y))
                }
            }
        }
        let (tx, ty) = self.p.tile();
        if self.p.z == 0.0 {
            self.p.swim = self.map(m).at(tx, ty) == G::Water && !self.obj(m, tx, ty).is_some();
        }
        if self.warp_cool <= 0.0 {
            if m == MapId::Farm {
                if self.coop > 0 && (tx, ty) == COOP_DOOR {
                    let e = interior_entry(MapId::Coop);
                    self.sfx("door");
                    return self.warp(MapId::Coop, e.0, e.1);
                }
                if self.barn > 0 && (tx, ty) == BARN_DOOR {
                    let e = interior_entry(MapId::Barn);
                    self.sfx("door");
                    return self.warp(MapId::Barn, e.0, e.1);
                }
            }
            if let Some(w) = self.map(m).warp_at(tx, ty).cloned() {
                if self.can_enter(w.to) {
                    if !w.to.outdoor() || !m.outdoor() {
                        self.sfx("door")
                    }
                    self.warp(w.to, w.tx, w.ty);
                } else {
                    self.p.y += 6.0;
                    self.warp_cool = 0.5;
                }
            }
        }
    }

    /// Slide around corners so that gamepad movement through doorways feels forgiving.
    fn nudge(&mut self, m: MapId, dx: f32, dy: f32, step: f32, air: bool) {
        for o in [3.0, 6.0, 8.0] {
            for s in [-1.0, 1.0] {
                let (ox, oy) = if dx != 0.0 { (0.0, o * s) } else { (o * s, 0.0) };
                if !self.box_blocked(m, self.p.x + ox + dx, self.p.y + oy + dy, air)
                    && !self.box_blocked(
                        m,
                        self.p.x + ox.signum() * step.min(o) * (ox != 0.0) as i32 as f32,
                        self.p.y + oy.signum() * step.min(o) * (oy != 0.0) as i32 as f32,
                        air,
                    )
                {
                    if ox != 0.0 {
                        self.p.x += ox.signum() * step.min(o)
                    }
                    if oy != 0.0 {
                        self.p.y += oy.signum() * step.min(o)
                    }
                    return;
                }
            }
        }
    }

    /// Shops keep hours; homes are open while someone is awake.
    fn can_enter(&mut self, to: MapId) -> bool {
        let h = self.hour();
        let (a, b) = match to {
            MapId::Store | MapId::Smithy | MapId::Carpenter | MapId::Ranch | MapId::Clinic => (8.0, 21.0),
            MapId::Museum => (8.0, 19.0),
            MapId::Manor | MapId::BeachHut | MapId::WitchHut | MapId::Hermitage => (7.0, 23.0),
            _ => return true,
        };
        if h >= a && h < b {
            return true;
        }
        let f = |x: f32| format!("{}{}", if x > 12.0 { x - 12.0 } else { x } as u32, if x >= 12.0 { "pm" } else { "am" });
        self.toast(format!("{} is open {} to {}.", to.title(), f(a), f(b)));
        self.sfx("locked");
        false
    }

    fn tick_use(&mut self, dt: f32, c: &Control) {
        let Some(s) = self.p.held().cloned() else {
            self.p.charge = 0.0;
            return;
        };
        let key = s.id.key();
        let chargeable = matches!(key, "hoe" | "can") && self.p.tier(key) > 0;
        if chargeable {
            if c.use_pressed {
                self.p.armed = true
            }
            if c.use_held && self.p.armed {
                let a = self.p.charge;
                self.p.charge += dt * 2.2;
                let cap = self.p.tier(key) as f32;
                if self.p.charge.floor() > a.floor() && a < cap {
                    self.sfx("charge")
                }
                self.p.charge = self.p.charge.min(cap + 0.01);
            } else if self.p.armed {
                let ch = self.p.charge.floor() as u8;
                self.p.charge = 0.0;
                self.p.armed = false;
                if let Some(a) = c.aim {
                    self.face_towards(a)
                }
                self.swing(s.id, self.target_tile(c.aim), ch);
            }
            return;
        }
        self.p.charge = 0.0;
        if key == "rod" {
            if c.use_pressed {
                if let Some(a) = c.aim {
                    self.face_towards(a)
                }
                self.begin_cast();
            }
            return;
        }
        if c.use_pressed
            || c.use_held && s.id.def().cat == Cat::Tool
            || c.use_held && matches!(s.id.def().cat, Cat::Seed | Cat::Fertilizer)
        {
            if let Some(a) = c.aim {
                self.face_towards(a)
            }
            let t = self.target_tile(c.aim);
            if s.id.def().cat == Cat::Tool {
                self.swing(s.id, t, 0);
            } else {
                self.use_item(t, c.use_pressed);
            }
        }
    }

    pub fn swing(&mut self, tool: ItemId, target: (i32, i32), charge: u8) {
        if self.p.act.is_some() {
            return;
        }
        if self.p.stamina <= 0.0 && !crate::loot::is_weapon(tool.key()) {
            self.toast("You're exhausted. Eat something or get some rest.");
            self.sfx("deny");
            return;
        }
        let dur = match tool.key() {
            k if crate::loot::blade(k).is_some() => crate::loot::blade(k).unwrap().dur,
            "sword" => 0.28,
            "scythe" => 0.30,
            "can" => 0.40,
            _ => 0.38,
        };
        self.sfx(match tool.key() {
            "can" => "pour",
            _ => "swing",
        });
        self.p.act = Some(Action { kind: ActKind::Swing(tool), t: 0.0, dur, done: false, target, charge });
    }

    fn tire(&mut self, base: f32, skill: usize) {
        let c = (base - self.p.level(skill) as f32 * 0.1).max(0.5);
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
                    } else if self.till(x, y) {
                        n += 1;
                    }
                }
                if n > 0 {
                    self.tire(2.0 + charge as f32, S_FARM);
                    self.sfx("till");
                }
            }
            "can" => {
                let mut n = 0;
                for (x, y) in charge_area(charge.min(tier), t, self.p.dir) {
                    if m != MapId::Farm {
                        break;
                    }
                    if let Some(s) = self.soil.get_mut(&(x, y)) {
                        if !s.water {
                            s.water = true;
                            n += 1;
                        }
                        self.fx("water", x, y);
                    }
                }
                self.count("water", n);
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
                    self.sfx("cut")
                }
            }
            k if crate::loot::is_weapon(k) => {
                self.sword_hit(k);
                let (x, y) = t;
                if matches!(self.obj(m, x, y), Some(Obj::Weed(_) | Obj::Crate(_))) {
                    self.cut(x, y);
                }
            }
            "axe" => self.chop(t.0, t.1, tier),
            "pick" => self.pick(t.0, t.1, tier),
            _ => {}
        }
    }

    pub fn till(&mut self, x: i32, y: i32) -> bool {
        if self.p.map != MapId::Farm || self.soil.contains_key(&(x, y)) || self.obj(MapId::Farm, x, y).is_some() {
            return false;
        }
        if self.tile_blocked(MapId::Farm, x, y, false)
            || !matches!(static_map(MapId::Farm).at(x, y), G::Grass | G::Meadow | G::Dirt)
        {
            return false;
        }
        if static_map(MapId::Farm).props.iter().any(|p| !p.soft() && p.covers(x, y)) {
            return false;
        }
        let wet = self.raining();
        self.soil.insert((x, y), Soil { water: wet, ..Default::default() });
        self.fx("dirt", x, y);
        self.count("till", 1);
        if self.rng.chance(0.06) {
            self.give(Stack::new(it("clay"), 1))
        }
        true
    }

    fn cut(&mut self, x: i32, y: i32) -> bool {
        let m = self.p.map;
        match self.obj(m, x, y).cloned() {
            Some(Obj::Weed(_)) => {
                self.remove(m, x, y);
                self.fx("leaf", x, y);
                if self.rng.chance(0.6) {
                    self.give(Stack::new(it("fiber"), 1))
                }
                if self.rng.chance(0.04) {
                    self.give(Stack::new(it("turnip_seeds"), 2))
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
                self.crate_loot(b);
                true
            }
            _ => {
                if m == MapId::Farm {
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
                }
                false
            }
        }
    }

    fn chop(&mut self, x: i32, y: i32, tier: u8) {
        let m = self.p.map;
        let dmg = [2, 3, 4, 6, 8, 12][tier.min(5) as usize] + if self.p.perk("lumberjack") { 2 } else { 0 };
        let Some(o) = self.obj(m, x, y).cloned() else { return };
        match o {
            Obj::Tree { kind, stage, hp, fruit, age } => {
                self.tire(2.0, S_WOOD);
                self.sfx("chop");
                self.fx("wood", x, y);
                let hp = hp - dmg;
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
                    self.give(Stack::new(it("wood"), n));
                    let n = self.rng.range(2, 5) as u32;
                    self.give(Stack::new(it("sap"), n));
                    if kind < 10 {
                        if self.rng.chance(0.6) {
                            self.give(Stack::new(it(if crate::farm::evergreen(kind) { "pine_cone" } else { "acorn" }), 1))
                        }
                        self.put(m, x, y, Obj::Stump { hp: 6 });
                    }
                    self.xp(S_WOOD, 12);
                    self.count("trees", 1);
                } else {
                    self.give(Stack::new(it("wood"), 2));
                    self.xp(S_WOOD, 3);
                }
            }
            Obj::Stump { hp } => {
                self.tire(2.0, S_WOOD);
                self.sfx("chop");
                self.fx("wood", x, y);
                if hp - dmg > 0 {
                    self.put(m, x, y, Obj::Stump { hp: hp - dmg });
                } else {
                    self.remove(m, x, y);
                    self.give(Stack::new(it("wood"), 4));
                    self.xp(S_WOOD, 3);
                }
            }
            Obj::BigStump { hp } => {
                if tier < 1 {
                    self.toast("The axe bounces off. You'll need a copper one.");
                    self.sfx("deny");
                    return;
                }
                self.tire(2.0, S_WOOD);
                self.sfx("chop");
                self.fx("wood", x, y);
                if hp - dmg > 0 {
                    self.put(m, x, y, Obj::BigStump { hp: hp - dmg });
                } else {
                    self.remove(m, x, y);
                    self.give(Stack::new(it("hardwood"), 2));
                    self.xp(S_WOOD, 25);
                }
            }
            Obj::Twig => {
                self.remove(m, x, y);
                self.sfx("chop");
                self.fx("wood", x, y);
                self.tire(1.0, S_WOOD);
                let n = self.rng.range(1, 2) as u32;
                self.give(Stack::new(it("wood"), n));
                self.xp(S_WOOD, 1);
            }
            Obj::Crate(_) => {
                self.cut(x, y);
            }
            Obj::Machine { .. } | Obj::Chest(_) | Obj::Deco(_) => self.pick_up_object(x, y),
            _ => {}
        }
    }

    pub fn pick(&mut self, x: i32, y: i32, tier: u8) {
        let m = self.p.map;
        let dmg = [1, 2, 3, 4, 6, 9][tier.min(5) as usize] + self.p.buff("mining").max(0) / 2;
        match self.obj(m, x, y).cloned() {
            Some(Obj::Rock { kind, hp }) => {
                if kind == 9 && tier < 2 {
                    self.toast("That boulder needs an iron pickaxe.");
                    self.sfx("deny");
                    return;
                }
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
            None if m == MapId::Farm => {
                if let Some(s) = self.soil.get(&(x, y)) {
                    if s.crop.is_none() || s.crop.as_ref().unwrap().dead {
                        self.soil.remove(&(x, y));
                        self.fx("dirt", x, y);
                        self.sfx("till");
                    }
                }
            }
            _ => {}
        }
    }

    fn rock_loot(&mut self, kind: u8, x: i32, y: i32) {
        let deep = if self.p.map == MapId::Mine { self.mine.as_ref().map(|m| m.floor).unwrap_or(0) } else { 0 };
        let bonus = self.p.perk("prospector") as u32;
        let (id, n, xp): (&str, u32, u32) = match kind {
            0 => ("stone", self.rng.range(1, 2) as u32, 2),
            1..=5 => (ROCKS[kind as usize], self.rng.range(1, 3) as u32 + bonus, [5, 8, 11, 15, 25][kind as usize - 1]),
            6 => {
                let g: &[&str] = match deep / 20 {
                    0 => &["quartz", "amethyst", "topaz"],
                    1 => &["quartz", "aquamarine", "jade"],
                    2 => &["amethyst", "emerald", "jade"],
                    3 => &["ruby", "emerald", "diamond"],
                    _ => &["diamond", "moonstone", "ruby"],
                };
                (*self.rng.pick(g), 1, 14)
            }
            7 => ("coal", self.rng.range(1, 2) as u32, 4),
            8 => ("geode", 1, 8),
            _ => ("stone", 12, 15),
        };
        self.give(Stack::new(it(id), n));
        if kind == 0 {
            if self.rng.chance(0.05 + self.luck().max(0.0) * 0.2) {
                self.give(Stack::new(it("coal"), 1))
            }
            if self.rng.chance(0.012) {
                self.give(Stack::new(it("geode"), 1))
            }
        }
        self.xp(S_MINE, xp);
        self.count("rocks", 1);
        if self.p.map == MapId::Mine {
            self.maybe_ladder(x, y, false)
        }
    }

    fn dig_up(&mut self, x: i32, y: i32) {
        let m = self.p.map;
        self.remove(m, x, y);
        self.fx("dirt", x, y);
        let arts: Vec<ItemId> =
            (0..DATA.items.len()).map(|i| ItemId(i as u16)).filter(|i| i.def().cat == Cat::Artifact).collect();
        // Prefer things the museum has not seen yet.
        let new: Vec<_> = arts.iter().copied().filter(|a| !self.collection.contains_key(a.key())).collect();
        let r = self.rng.f();
        let id = if r < 0.5 && !new.is_empty() {
            *self.rng.pick(&new)
        } else if r < 0.65 {
            *self.rng.pick(&arts)
        } else if r < 0.8 {
            it("clay")
        } else if r < 0.9 {
            it("geode")
        } else {
            it("moth_dust")
        };
        self.give(Stack::new(id, 1));
        self.xp(S_ARCH, 15);
        self.count("dig", 1);
    }

    fn pick_up_object(&mut self, x: i32, y: i32) {
        let m = self.p.map;
        match self.obj(m, x, y).cloned() {
            Some(Obj::Chest(v)) if v.iter().all(|s| s.is_none()) => {
                self.remove(m, x, y);
                self.give(Stack::new(it("chest"), 1));
            }
            Some(Obj::Chest(_)) => {
                self.toast("Empty the chest first.");
                return;
            }
            Some(Obj::Machine { id, input, out, .. }) => {
                self.remove(m, x, y);
                self.give(Stack::new(id, 1));
                if let Some(s) = out.or(input) {
                    self.give(s)
                }
            }
            Some(Obj::Deco(id)) => {
                self.remove(m, x, y);
                self.give(Stack::new(id, 1));
            }
            _ => return,
        }
        self.sfx("pickup");
    }

    /// Use a non-tool item on a tile.
    pub fn use_item(&mut self, t: (i32, i32), pressed: bool) {
        let Some(s) = self.p.held().cloned() else { return };
        let m = self.p.map;
        let (x, y) = t;
        let cat = s.id.def().cat;
        // giving presents
        if pressed && s.giftable() {
            if let Some(n) = self.npc_near(t) {
                self.gift(n);
                return;
            }
            if s.id.key() == "heart_treat" {
                if let Some(a) = self.animal_near(t) {
                    return self.treat_animal(a);
                }
            }
        }
        match cat {
            Cat::Seed if crop_by_seed(s.id).is_some() => {
                if m != MapId::Farm {
                    return;
                }
                let ci = crop_by_seed(s.id).unwrap();
                let def = &DATA.crops[ci];
                let season = self.season();
                match self.soil.get(&t) {
                    Some(so) if so.crop.is_none() => {
                        if !def.seasons[season] {
                            if pressed {
                                self.toast(format!("{} won't grow in {}.", def.item.def().name, SEASONS[season]));
                                self.sfx("deny")
                            }
                            return;
                        }
                        self.p.take_held(1);
                        self.soil.get_mut(&t).unwrap().crop =
                            Some(Crop { item: def.item, stage: 0, day: 0, regrowing: false, dead: false });
                        self.sfx("plant");
                        self.count("plant", 1);
                    }
                    None if pressed => {
                        self.toast("Till the soil with your hoe first.");
                    }
                    _ => {}
                }
            }
            Cat::Seed | Cat::Sapling => {
                if m != MapId::Farm && m != MapId::Forest {
                    return;
                }
                let g = static_map(m).at(x, y);
                if self.obj(m, x, y).is_some()
                    || self.soil.contains_key(&t) && m == MapId::Farm
                    || self.tile_blocked(m, x, y, false)
                    || !matches!(g, G::Grass | G::Meadow)
                {
                    return self.sfx("deny");
                }
                let kind = if cat == Cat::Sapling {
                    let k = s.id.key().trim_end_matches("_sapling");
                    10 + FRUIT_TREES.iter().position(|f| f.0 == k).unwrap() as u8
                } else if s.id.key() == "acorn" {
                    [0, 2, 3, 4, 5, 7, 8, 9][self.rng.below(8)]
                } else {
                    [1, 1, 6][self.rng.below(3)]
                };
                self.p.take_held(1);
                self.put(m, x, y, Obj::Tree { kind, stage: 0, hp: 4, fruit: 0, age: 0 });
                self.sfx("plant");
            }
            Cat::Fertilizer => {
                if m != MapId::Farm {
                    return;
                }
                if let Some(so) = self.soil.get_mut(&t) {
                    if so.fert.is_none() {
                        so.fert = Some(s.id);
                        self.p.take_held(1);
                        self.sfx("plant");
                    }
                }
            }
            Cat::Machine | Cat::Decor if pressed => {
                let ok = matches!(m, MapId::Farm | MapId::FarmHouse | MapId::Coop | MapId::Barn);
                if !ok {
                    self.toast("You can only place that on your farm.");
                    return self.sfx("deny");
                }
                let sprk = s.id.key().starts_with("sprinkler");
                let on_soil = m == MapId::Farm && self.soil.get(&t).is_some_and(|z| z.crop.is_some() || !sprk);
                let occupied = self.p.tile() == t || on_soil || self.obj(m, x, y).is_some() || self.tile_blocked(m, x, y, false);
                if occupied || self.map(m).warp_at(x, y).is_some() || self.map(m).at(x, y) == G::Water {
                    return self.sfx("deny");
                }
                if sprk {
                    self.soil.remove(&t);
                }
                self.p.take_held(1);
                let o = match s.id.key() {
                    "chest" => Obj::Chest(vec![None; 36]),
                    _ if cat == Cat::Decor => Obj::Deco(s.id),
                    _ => Obj::Machine { id: s.id, input: None, out: None, left: 0.0 },
                };
                self.put(m, x, y, o);
                self.sfx("place");
            }
            _ if pressed => {
                // machines accept items by direct use as well
                if let Some(Obj::Machine { .. }) = self.obj(m, x, y) {
                    self.interact(t);
                    return;
                }
                match s.id.key() {
                    "heart_crystal" => { self.p.take_held(1); self.p.max_health += 15.0; self.p.health += 15.0; self.sfx("levelup"); self.toast("Maximum health +15") }
                    "mana_drop" => { self.p.take_held(1); self.p.max_mana += 1.0; self.p.mana += 1.0; self.sfx("levelup"); self.toast("Maximum mana +1") }
                    "stamina_fruit" => { self.p.take_held(1); self.p.max_stamina += 15.0; self.p.stamina += 15.0; self.sfx("levelup"); self.toast("Maximum stamina +15") }
                    "heat_scroll" => { self.p.take_held(1); self.p.essence += 40; self.sfx("magic"); self.toast("+40 Essence") }
                    "odile_letter" => self.ev.push(Ev::Note(format!("Dear {},\n\nIf you're reading this I've gone to see what's on the other side of the hedge.\n\nThe farm is yours. So is the chair by the kitchen window, the bad tap and the good knife. There's something else I'm leaving you, and I'm sorry, because it isn't finished.\n\nThe light was never mine, dear. I only carried it. Ask the moth. Ask Hesper, on a clear day. And if you ever find my sister, tell her I kept her chair.\n\nAll my love, and mind the thistles,\nOdile", self.p.name))),
                    _ if s.energy() != 0 => self.eat(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    pub fn eat(&mut self) {
        let Some(s) = self.p.held().cloned() else { return };
        if s.energy() == 0 || self.p.act.is_some() {
            return;
        }
        self.p.take_held(1);
        self.p.act = Some(Action { kind: ActKind::Eat(s.id), t: 0.0, dur: 0.7, done: false, target: (0, 0), charge: s.q });
        self.sfx("eat");
        self.count("ate", 1);
    }
    fn finish_eating(&mut self, id: ItemId) {
        let q = self.p.act.as_ref().map(|a| a.charge).unwrap_or(0);
        let mut e = Stack { id, n: 1, q, of: None }.energy() as f32;
        if self.p.perk("gourmand") && id.def().cat == Cat::Dish {
            e *= 1.2
        }
        self.p.stamina = (self.p.stamina + e).clamp(0.0, self.p.max_stamina);
        self.p.health = (self.p.health + e * 0.45).clamp(1.0, self.p.max_health);
        let b: &[(&str, i32)] = match id.key() {
            "pepper_poppers" => &[("speed", 1), ("farming", 1)],
            "miners_lunch" => &[("mining", 2), ("defence", 2)],
            "spicy_eel" => &[("luck", 1), ("speed", 1)],
            "chowder" => &[("fishing", 2)],
            "tomato_stew" => &[("defence", 4)],
            "pumpkin_soup" => &[("luck", 2), ("defence", 2)],
            "mushroom_risotto" => &[("attack", 4)],
            "fruit_tart" => &[("speed", 1)],
            "starlit_supper" => &[("speed", 1), ("luck", 2), ("attack", 5), ("defence", 5)],
            "corn_chowder" => &[("farming", 2)],
            "honey" => &[("speed", 1)],
            _ => &[],
        };
        for (k, a) in b {
            self.p.buffs.retain(|x| x.kind != *k);
            self.p.buffs.push(Buff { kind: k.to_string(), amount: *a, left: 420.0 });
        }
        if matches!(id.key(), "berry_tea" | "starlight_jelly") {
            self.p.mana = (self.p.mana + if id.key() == "berry_tea" { 2.0 } else { 99.0 }).min(self.p.max_mana);
        }
        if id.key() == "starlight_jelly" {
            self.p.stamina = self.p.max_stamina;
            self.p.health = self.p.max_health;
        }
        self.sfx("gulp");
        self.toast(format!("{:+} stamina, {:+} health", e as i32, (e * 0.45) as i32));
    }

    fn dive(&mut self) {
        let (tx, ty) = self.p.tile();
        let key = format!("dive_{}_{}_{}", self.p.map.key(), tx / 4, ty / 4);
        let used = self.stat(&key) == self.day + 1;
        self.fx("splash", tx, ty);
        self.sfx("splash");
        if used {
            return;
        }
        self.stats.insert(key, self.day + 1);
        self.tire(3.0, S_FISH);
        if self.rng.chance(0.45) {
            let v: &[&str] = if self.p.map == MapId::Beach {
                &["sea_shell", "coral", "sea_glass", "driftwood", "glass_float"]
            } else {
                &["clay", "sea_glass", "old_coin", "stone", "moth_dust"]
            };
            let id = it(self.rng.pick(v));
            self.give(Stack::new(id, 1));
            self.xp(S_ARCH, 5);
        }
    }

    // ---- spells ----
    pub fn cast(&mut self, ix: usize) {
        let Some(s) = self.p.spells.get(ix).cloned() else { return };
        let cost = spell_info(&s).1;
        if self.p.mana < cost {
            self.toast("Not enough mana. It returns while you sleep.");
            return self.sfx("deny");
        }
        let (px, py) = self.p.tile();
        match s.as_str() {
            "dewfall" => {
                if self.p.map != MapId::Farm {
                    return self.toast("There is nothing to water here.");
                }
                for y in py - 4..=py + 4 {
                    for x in px - 4..=px + 4 {
                        if let Some(z) = self.soil.get_mut(&(x, y)) {
                            z.water = true;
                            self.fx("water", x, y);
                        }
                    }
                }
            }
            "growth" => {
                if self.p.map != MapId::Farm {
                    return self.toast("There is nothing growing here.");
                }
                let mut n = 0;
                for y in py - 2..=py + 2 {
                    for x in px - 2..=px + 2 {
                        if let Some(Soil { crop: Some(c), .. }) = self.soil.get_mut(&(x, y)) {
                            if !c.dead && !c.ripe() {
                                crate::farm::grow(c, 1.0);
                                n += 1;
                            }
                            self.fx("sparkle", x, y);
                        }
                    }
                }
                if n == 0 {
                    return self.toast("No crops nearby to quicken.");
                }
            }
            "sunbreath" => self.lamp_burst(),
            "mend" => {
                self.p.health = self.p.max_health;
                self.p.stamina = (self.p.stamina + 40.0).min(self.p.max_stamina);
            }
            _ => return,
        }
        self.p.mana -= cost;
        self.p.act = Some(Action { kind: ActKind::Spell, t: 0.0, dur: 0.6, done: true, target: (0, 0), charge: 0 });
        self.ev.push(Ev::Fx("magic", self.p.map, self.p.x, self.p.y - 10.0));
        self.sfx("magic");
        self.count("spells", 1);
    }

    // ---- interaction ----
    /// The thing an "interact" press would do right now; used for the HUD hint.
    pub fn hint(&self, t: (i32, i32)) -> Option<String> {
        let m = self.p.map;
        if self.p.swim {
            return Some("Dive".into());
        }
        if let Some(n) = self.npc_near(t) {
            return Some(format!("Talk to {}", DATA.npcs[n].first));
        }
        if let Some(a) = self.animal_near(t) {
            return Some(format!("Pet {}", self.animals[a].name));
        }
        if let Some(s) = self.work_at(m, t.0, t.1) {
            return Some(if self.works.contains_key(s.id) { "See the Plans" } else { "Look" }.into());
        }
        if let Some(o) = self.obj(m, t.0, t.1) {
            return Some(match o {
                Obj::Forage(i) => format!("Pick {}", i.def().name),
                Obj::Machine { out: Some(_), left, .. } if *left <= 0.0 => "Collect".into(),
                Obj::Machine { id, input: None, .. } if !id.key().starts_with("sprink") && id.key() != "scarecrow" => {
                    format!("Use {}", id.def().name)
                }
                Obj::Chest(_) => "Open Chest".into(),
                Obj::Tree { fruit, .. } if *fruit > 0 => "Pick Fruit".into(),
                Obj::Tree { stage: 4, .. } => "Shake".into(),
                Obj::Ladder => "Climb Down".into(),
                Obj::Lift => "Use Lift".into(),
                Obj::Lever(false) => "Pull Lever".into(),
                Obj::Treasure(_) => "Open".into(),
                Obj::Cache(_, false) => "Search".into(),
                Obj::Fountain(false) => "Drink".into(),
                Obj::Deco(i) if i.key() == "garden_bench" => "Sit".into(),
                _ => return None,
            });
        }
        if m == MapId::Farm {
            if let Some(Soil { crop: Some(c), .. }) = self.soil.get(&t) {
                if c.ripe() {
                    return Some(format!("Harvest {}", c.item.def().name));
                }
            }
        }
        if self.p.seat.is_some() {
            return None;
        }
        if self.can_dance() && self.prop_at(m, t.0, t.1).is_none() {
            return Some("Dance".into());
        }
        if self.inn_evening() && self.prop_at(m, t.0, t.1).is_some_and(|p| p.kind == "roundbell") {
            return Some(format!("Buy a Round ({}g)", self.round_price()));
        }
        self.prop_at(m, t.0, t.1)
            .filter(|p| m == MapId::FarmHouse || !matches!(p.kind.as_str(), "kitchen" | "stove" | "bigbed"))
            .and_then(|p| prop_hint(&p.kind))
            .map(|s| s.into())
    }

    pub fn prop_at(&self, m: MapId, x: i32, y: i32) -> Option<&Prop> {
        self.map(m).props.iter().find(|p| p.covers(x, y) && prop_hint(&p.kind).is_some())
    }

    pub fn interact(&mut self, t: (i32, i32)) {
        let m = self.p.map;
        let (x, y) = t;
        if self.fest_interact(t) {
            return;
        }
        if let Some(n) = self.npc_near(t) {
            return self.talk(n);
        }
        if let Some(a) = self.animal_near(t) {
            return self.pet_animal(a);
        }
        if let Some(s) = self.work_at(m, x, y) {
            return self.look_at_work(s);
        }
        if self.interact_obj(x, y) {
            return;
        }
        if m == MapId::Farm && self.soil.get(&t).is_some_and(|s| s.crop.as_ref().is_some_and(|c| c.ripe())) {
            self.harvest(x, y);
            return;
        }
        if self.p.seat.is_some() {
            return;
        }
        let Some(kind) = self.prop_at(m, x, y).map(|p| p.kind.clone()) else {
            if self.can_dance() {
                self.start_dancing()
            }
            return;
        };
        match kind.as_str() {
            "shipbin" => self.ev.push(Ev::Open(Ui::Ship)),
            "board" => self.ev.push(Ev::Open(Ui::Board)),
            "innboard" => self.ev.push(Ev::Open(Ui::Board)),
            "board_chest" => self.claim_rank(),
            "vesper_shrine" if self.flag("vesper_met") => self.ev.push(Ev::Open(Ui::Perks)),
            "vesper_shrine" => self.toast("A moth of worn stone. It feels as if it's listening."),
            "flame_shrine" => {
                if self.flag("vesper_met") {
                    self.ev.push(Ev::Open(Ui::Shrine))
                } else {
                    self.toast("Four empty bowls, one for each season.")
                }
            }
            "kitchen" | "stove" if m == MapId::FarmHouse => self.ev.push(Ev::Open(Ui::Cook)),
            "bigbed" if m == MapId::FarmHouse => self.ev.push(Ev::Open(Ui::Sleep)),
            "mine_gate" => self.enter_mine_gate(),
            "counter" => self.use_counter(m),
            "chair" | "bench" | "armchair" => self.sit(x, y),
            "inncat" => {
                self.sfx("squeak");
                self.toast(
                    [
                        "Ballast opens one eye, and closes it.",
                        "Ballast purrs like a small mill.",
                        "Ballast puts a paw on your boot. You live here now.",
                    ][self.min as usize / 7 % 3],
                )
            }
            "dartboard" => self.toast("Three darts in the board. Eleven holes in the wall. Most are Greta's."),
            "bigfish" => self.toast("'Caught by N. Crabbe.' Under it, in pencil: 'Bought by N. Crabbe.'"),
            "roundbell" => self.buy_round(),
            "buffet" => self.use_buffet(),
            "stall" => {
                if self.weekday() == 5 && self.min < 1140.0 {
                    self.ev.push(Ev::Open(Ui::Shop("market".into())))
                } else {
                    self.toast("Market stalls. Zephyrine sets up here on Saturdays.")
                }
            }
            "memorial" => {
                let s = if self.flag("isolde_free") {
                    "'ISOLDE VANE, Lampkeeper. She held the door.' The last line has been carved anew."
                } else {
                    "Names of the Wickmere miners who came home. The bottom line has been chiselled smooth."
                };
                self.ev.push(Ev::Note(s.into()));
            }
            "lantern_tower" => {
                let s = if self.flag("lantern_lit") {
                    "The Long Lantern burns. It is exactly as warm as you hoped."
                } else {
                    "The Long Lantern. Cold iron, clouded glass, four empty brackets."
                };
                self.ev.push(Ev::Note(s.into()));
            }
            "bookcase" => {
                let v = [
                    "'On Turnips, Vol. III': the author has strong feelings about volume II.",
                    "'The Slime Who Came to Tea.' Someone has drawn extra slimes.",
                    "'Lamps and Their Keepers.' Whole pages have gone blank with age, but only on alternate nights.",
                    "'A Farmer's Year': water daily, rest often, talk to your neighbours.",
                    "'Fishes of the Lampwater': the page about eels is damp.",
                    "A town ledger. One date is missing entirely.",
                ];
                let i = (self.day as usize + x as usize) % v.len();
                self.ev.push(Ev::Note(v[i].into()));
            }
            "telescope" => {
                let s = if self.hour() >= self.sun().1 {
                    "The stars bend around an empty place above Lantern Head."
                } else {
                    if m == MapId::Town {
                        "Water, all the way out. One sail, a long way off, that never seems to come nearer."
                    } else {
                        "You can see your farm from here. Somebody ought to weed it."
                    }
                };
                self.ev.push(Ev::Note(s.into()));
            }
            "fountain" => self.toast(if self.season() == 3 {
                "Frozen mid-splash. Someone has given the ice a scarf."
            } else {
                "Pennies wink at the bottom. Most of the wishes are Pim's."
            }),
            "ship" => self.ev.push(Ev::Note(
                "The 'Second Thoughts', trading ketch. Ottilie sends her up the coast with your turnips and gets news back."
                    .into(),
            )),
            "bandstand" => self.toast(if self.weekday() == 6 {
                "Caspian plays here on Sundays, and nobody pretends to be busy."
            } else {
                "Eight posts, one roof, very good echo."
            }),
            "bin" => self.toast(
                [
                    "An apple core and a very stern shopping list.",
                    "Somebody has folded their rubbish.",
                    "Empty. Barnaby checks them himself.",
                ][(x + y) as usize % 3],
            ),
            "postbox" => self.toast("Next collection: when Finn remembers."),
            "pump" => self.toast("Three creaks, then water. It's always three."),
            "bicycle" => self.toast("The basket smells of peppermint. Not yours, sadly."),
            "cafe" => self.toast("Someone's left a cup of tea and a crossword. Four across is wrong."),
            "topiary" => self.toast("Clipped with a spirit level, by the look of it."),
            "fingerpost" => self
                .ev
                .push(Ev::Note("North: Hollow Ridge. South: Lampwater Beach. West: Wickfield Farm. East: mind the edge.".into())),
            "well" => self.toast("Cold and clear. Something glints at the bottom."),
            "sign" => self.ev.push(Ev::Note(if x > 60 { "East: Wickmere Village" } else { "South: The Whisperwood" }.into())),
            _ => {}
        }
    }

    fn use_counter(&mut self, m: MapId) {
        let keeper = match m {
            MapId::Store => "mina",
            MapId::Inn => "dot",
            MapId::Smithy => "emeric",
            MapId::Carpenter => "bram",
            MapId::Ranch => "hollis",
            MapId::Clinic => "linnea",
            MapId::Museum => "juniper",
            MapId::Tearoom => "wren",
            MapId::Harbour => "ottilie",
            MapId::Bakery => "toby",
            _ => return,
        };
        let n = &self.npcs[npc_ix(keeper).unwrap()];
        if n.map != m || !n.path.is_empty() {
            return self.toast(format!("Nobody at the counter. {} must be out.", DATA.npcs[npc_ix(keeper).unwrap()].first));
        }
        self.ev.push(Ev::Open(match m {
            MapId::Smithy => Ui::Smith,
            MapId::Carpenter => Ui::Build,
            MapId::Ranch => Ui::Ranch,
            MapId::Museum => Ui::Museum,
            MapId::Store => Ui::Shop("store".into()),
            MapId::Inn => Ui::Shop("inn".into()),
            MapId::Tearoom => Ui::Shop("tearoom".into()),
            MapId::Harbour => Ui::Shop("harbour".into()),
            MapId::Bakery => Ui::Shop("bakery".into()),
            _ => Ui::Shop("clinic".into()),
        }));
    }

    fn interact_obj(&mut self, x: i32, y: i32) -> bool {
        let m = self.p.map;
        let Some(o) = self.obj(m, x, y).cloned() else { return false };
        match o {
            Obj::Forage(id) => {
                self.remove(m, x, y);
                let lv = self.p.level(S_FORAGE) as f32;
                let q = if self.p.perk("naturalist") || self.rng.chance(lv / 30.0) {
                    2
                } else if self.rng.chance(lv / 15.0) {
                    1
                } else {
                    0
                };
                let n = if self.p.perk("gatherer") && self.rng.chance(0.25) { 2 } else { 1 };
                self.give(Stack { id, n, q, of: None });
                self.sfx("pickup");
                self.xp(S_FORAGE, 7);
                self.count("forage", 1);
            }
            Obj::Machine { .. } => self.work_machine(x, y),
            Obj::Chest(_) => {
                self.sfx("chest");
                self.ev.push(Ev::Open(Ui::Chest(m, x, y)));
            }
            Obj::Tree { kind, stage, hp, fruit, age } => {
                if stage < 4 {
                    return true;
                }
                self.fx("treehit", x, y);
                self.sfx("rustle");
                if fruit > 0 && kind >= 10 {
                    let id = it(FRUIT_TREES[kind as usize - 10].0);
                    let q = (age / 112).min(3) as u8;
                    self.give(Stack { id, n: fruit as u32, q, of: None });
                    self.xp(S_FARM, 6);
                    self.put(m, x, y, Obj::Tree { kind, stage, hp, fruit: 0, age });
                }
            }
            Obj::Ladder | Obj::Lever(_) | Obj::Treasure(_) | Obj::Cache(..) | Obj::Fountain(_) | Obj::Lift => {
                self.mine_interact(x, y)
            }
            _ => return false,
        }
        true
    }
}

pub fn prop_hint(k: &str) -> Option<&'static str> {
    Some(match k {
        "shipbin" => "Ship Goods",
        "board" => "Read Board",
        "innboard" => "Read Board",
        "board_chest" => "Claim Rewards",
        "vesper_shrine" => "Commune",
        "flame_shrine" => "Make Offering",
        "kitchen" | "stove" => "Cook",
        "bigbed" => "Sleep",
        "mine_gate" => "Enter Mine",
        "counter" => "Shop",
        "chair" | "bench" | "armchair" => "Sit",
        "inncat" => "Stroke Ballast",
        "dartboard" | "bigfish" => "Look",
        "roundbell" => "Ring the Bell",
        "buffet" => "Help Yourself",
        "stall" => "Browse",
        "memorial" | "sign" | "fingerpost" => "Read",
        "lantern_tower" => "Look",
        "bookcase" => "Read",
        "telescope" => "Look",
        "well" | "fountain" | "ship" | "bandstand" | "bin" | "postbox" | "pump" | "bicycle" | "cafe" | "topiary" => "Look",
        _ => return None,
    })
}

/// (name, mana cost, description)
pub fn spell_info(s: &str) -> (&'static str, f32, &'static str) {
    match s {
        "dewfall" => ("Dewfall", 2.0, "Waters every tilled tile around you."),
        "growth" => ("Quicken", 4.0, "Nearby crops grow by a day."),
        "sunbreath" => ("Lampfire", 3.0, "A burst of light that scorches monsters."),
        _ => ("Mend", 3.0, "Restores health and some stamina."),
    }
}
