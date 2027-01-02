//! Player movement, tools, item use and interaction.
use crate::data::*;
use crate::map::*;
use crate::world::*;

mod hands;
mod interact;
mod strike;
mod tools;
pub use hands::{spell_info, tonic, DIVES};
pub use interact::prop_hint;
pub use tools::CAN;
pub use tools::{charge_area, AXE, COBBLE, GEMS, PICK, TRACK};

/// How far off, in pixels, something dropped is drawn to you.
pub const REACH: f32 = 30.0;

/// Where you go into the coop.
pub const COOP_DOOR: (i32, i32) = (57, 16);

/// The left leaf; the right one is a tile further on.
pub const BARN_DOOR: (i32, i32) = (66, 16);

pub fn at_barn_door(x: i32, y: i32) -> bool {
    y == BARN_DOOR.1 && (0..2).contains(&(x - BARN_DOOR.0))
}

/// Where the cellar's hatch goes, against the side of the house: x, y, width and height. You go in over its lower edge.
pub const CELLAR_PLOT: (i32, i32, i32, i32) = (34, 17, 2, 2);
/// The foot of the steps, in the cellar.
pub const CELLAR_STEPS: (i32, i32) = (6, 1);
/// The ground that the coop stands on: x, y, width and height, in tiles.
pub const COOP_PLOT: (i32, i32, i32, i32) = (55, 13, 6, 4);

/// The ground that the barn stands on.
pub const BARN_PLOT: (i32, i32, i32, i32) = (63, 12, 8, 5);

/// How many tiles away things can be put down with a pointer.
pub const PLACE_REACH: i32 = 4;

/// It goes into a bed and something comes up.
fn sown(id: ItemId) -> bool {
    crop_by_seed(id).is_some()
}

impl World {
    /// The tile a tool would work on: under the pointer if that is next to you, and otherwise the one that way.
    pub fn target_tile(&self, aim: Option<(f32, f32)>) -> (i32, i32) {
        let (px, py) = self.p.tile();
        if let Some((ax, ay)) = aim {
            let t = tile_at(ax, ay);
            if (t.0 - px).abs() <= 1 && (t.1 - py).abs() <= 1 {
                return t;
            }
            // too far: the tile next to you on that side
            let (dx, dy) = Dir::of(ax - self.p.x, ay - (self.p.y - 6.0)).v();
            return (px + dx, py + dy);
        }
        let (dx, dy) = self.p.dir.v();
        (px + dx, py + dy)
    }

    /// Whether what you hold is something to put down on the ground.
    pub fn placing(&self) -> bool {
        self.p.held().is_some_and(|s| {
            sown(s.id) || matches!(s.id.def().cat, Cat::Seed | Cat::Sapling | Cat::Fertilizer | Cat::Machine | Cat::Decor)
        })
    }
    /// Where it would go: anywhere the pointer is within `PLACE_REACH` tiles, or the nearest tile that is.
    pub fn place_tile(&self, aim: Option<(f32, f32)>) -> (i32, i32) {
        let Some((ax, ay)) = aim.filter(|_| self.placing()) else { return self.target_tile(aim) };
        let ((px, py), t) = (self.p.tile(), tile_at(ax, ay));
        (px + (t.0 - px).clamp(-PLACE_REACH, PLACE_REACH), py + (t.1 - py).clamp(-PLACE_REACH, PLACE_REACH))
    }

    /// Whether what is in hand has something to do in the soil of that tile.
    fn wanted(&self, (x, y): (i32, i32)) -> bool {
        let (Some(h), Some(s)) = (self.p.held(), self.soil.get(&(x, y)).filter(|_| self.p.map.tilled())) else {
            return false;
        };
        match h.id.def().cat {
            _ if sown(h.id) => s.crop.is_none(),
            Cat::Fertilizer => s.fert.is_none(),
            _ => h.id.key() == "can" && !s.water,
        }
    }
    /// The tile to work on: the one ahead, or the one you stand on if only that one needs it.
    pub fn work_tile(&self, aim: Option<(f32, f32)>) -> (i32, i32) {
        let (t, under) = (self.place_tile(aim), self.p.tile());
        if aim.is_none() && !self.wanted(t) && self.wanted(under) {
            under
        } else {
            t
        }
    }
    /// A hoe or a can is in hand and that tile has a use for it.
    pub fn tends(&self, t: (i32, i32)) -> bool {
        let key = self.p.held().map(|s| s.id.key()).filter(|k| matches!(*k, "hoe" | "can"));
        self.p.act.is_none() && self.p.charge < 1.0 && key.is_some_and(|k| self.worth(k, t))
    }
    /// What is in hand has something to do on that tile, wherever you are.
    pub fn useful(&self, t: (i32, i32)) -> bool {
        let Some(s) = self.p.held() else { return false };
        match s.id.def().cat {
            _ if sown(s.id) => self.wanted(t),
            Cat::Fertilizer => self.wanted(t),
            Cat::Sapling | Cat::Machine | Cat::Decor => !self.tile_blocked(self.p.map, t.0, t.1, false),
            Cat::Tool if matches!(s.id.key(), "hoe" | "can" | "axe" | "pick" | "scythe") => {
                self.worth(s.id.key(), t) || s.id.key() == "can" && self.can_fill(t)
            }
            _ => false,
        }
    }
    pub fn ripe_at(&self, t: (i32, i32)) -> bool {
        self.p.map.tilled() && self.soil.get(&t).is_some_and(|s| s.crop.as_ref().is_some_and(|c| c.ripe()))
    }
    /// What a press of the other button is about: the tile ahead, or a ripe plant underfoot.
    pub fn reach_tile(&self, aim: Option<(f32, f32)>) -> (i32, i32) {
        let (t, under) = (self.target_tile(aim), self.p.tile());
        if aim.is_none() && self.ripe_at(under) && self.hint(t).is_none() {
            under
        } else {
            t
        }
    }

    /// Everything you do in a step: timers first, then the swing in hand, then walking and the buttons.
    pub(crate) fn tick_player(&mut self, dt: f32, c: &Control) {
        self.p.hurt = (self.p.hurt - dt).max(0.0);
        self.p.cool = (self.p.cool - dt).max(0.0);
        self.p.safe = (self.p.safe - dt).max(0.0);
        self.p.follow = (self.p.follow - dt).max(0.0);
        self.p.stoop = (self.p.stoop - dt).max(0.0);
        self.tick_kick(dt);
        let c = &Control { jump: c.jump || std::mem::take(&mut self.p.leap), ..*c };
        self.p.moving = false;
        let mut fire = None;
        if let Some(a) = &mut self.p.act {
            // a blow that told stands a moment before the arm comes back
            let held = a.hold.min(dt);
            a.hold -= held;
            a.t += dt - held;
            let lands = match &a.kind {
                ActKind::Strike(id, ..) => crate::arms::arm(id.key()).map_or(0.45, |b| b.style.moves().lands),
                _ => 0.45,
            };
            if a.t >= a.dur * lands && !a.done {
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
                ActKind::Strike(..) => self.strike_lands(&a),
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
                if self.p.map == MapId::Mine && self.box_blocked(MapId::Mine, self.p.x, self.p.y, false) && self.footing() {
                    return;
                }
                let wet = self.wet_at(self.p.map, tx, ty);
                self.ev.push(Ev::Fx(if wet { "splash" } else { "dust" }, self.p.map, self.p.x, self.p.y));
                self.sfx(if wet { "splash" } else { "land" });
            }
        }
        if self.fishing.is_some() {
            return;
        }
        let fighting = matches!(self.p.act, Some(Action { kind: ActKind::Strike(..), .. }));
        let work = self.p.act.as_ref().is_some_and(|a| matches!(a.kind, ActKind::Swing(_)) && a.done);
        let begun = self.p.act.as_ref().is_some_and(|a| matches!(a.kind, ActKind::Swing(_)) && a.t > a.dur * 0.2);
        if (fighting || begun) && c.use_pressed {
            self.p.queued = true
        }
        // walking off cuts the end of a swing short
        if work && self.p.act.as_ref().is_some_and(|a| a.t > a.dur * a.free() && a.hold <= 0.0) && c.mx.hypot(c.my) > 0.3 {
            self.p.act = None
        }
        // a leap cuts the end of a blow short
        if fighting && c.jump && self.p.act.as_ref().is_some_and(|a| a.done) {
            self.p.act = None
        }
        let busy = self.p.act.is_some();
        if !busy || fighting {
            self.move_player(dt, c)
        }
        if self.scene.is_some() {
            return;
        }

        if c.jump && self.p.z == 0.0 && !busy {
            self.p.vz = 138.0;
            self.p.z = 0.01;
            self.sfx("jump");
            self.leap(c)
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
            self.interact(self.reach_tile(c.aim));
            return;
        }
        // held down, it goes on picking whatever is ripe
        if c.interact_held && self.p.stoop < STOOP * 0.4 {
            let t = self.reach_tile(c.aim);
            if self.ripe_at(t) && self.npc_near(t).is_none() {
                if let Some(a) = c.aim {
                    self.face_towards(a)
                }
                self.harvest(t.0, t.1);
                return;
            }
        }
        if let Some(s) = c.spell {
            self.cast(s);
            return;
        }
        self.tick_use(dt, c);
    }

    pub(super) fn face_towards(&mut self, a: (f32, f32)) {
        let (dx, dy) = (a.0 - self.p.x, a.1 - (self.p.y - 6.0));
        if dx.abs() + dy.abs() > 6.0 {
            self.p.dir = Dir::of(dx, dy)
        }
    }

    /// Walking, jumping, swimming and sliding. Each axis by itself, so that you slip along a wall.
    pub(super) fn move_player(&mut self, dt: f32, c: &Control) {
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
        if len <= 0.15 {
            self.coast(dt)
        }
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
            sp *= 1.0 + self.p.buff("speed") as f32 * 0.12 + if self.charm("walking_boots") { 0.08 } else { 0.0 };
            if self.trick(crate::wear::Trick::Swift) {
                sp *= 1.12
            }
            if self.p.stamina <= 0.0 {
                sp *= 0.6
            }
            if self.p.stoop > 0.0 && self.p.stoop_at.1.is_some() {
                sp *= 0.6
            }
            let fighting = self.p.act.is_some();
            if self.p.charge > 0.0 || fighting {
                sp *= 0.35
            } else if self.p.power > 0.15 {
                sp *= 0.6
            }
            let (vx, vy) = self.skid((c.mx * k * sp, c.my * k * sp), dt);
            let (dx, dy) = (vx * dt, vy * dt);
            if !fighting && (self.p.charge <= 0.0 && self.p.power <= 0.15 || c.aim.is_none()) {
                self.p.dir = Dir::of(c.mx, c.my)
            }
            let air = self.p.z > 0.0;
            // a door that won't open stops you like the wall it's in
            let locked = self.locked_ahead(self.p.x + dx, self.p.y + dy);
            if let Some(why) = &locked {
                if self.warp_cool <= 0.0 {
                    self.toast(why.clone());
                    self.sfx("locked")
                }
                self.warp_cool = self.warp_cool.max(0.6)
            }
            let dy = if locked.is_some() { 0.0 } else { dy };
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
            if (self.p.walk / 22.0) as i32 != before && !air && self.p.swim {
                self.sfx("swim");
                self.ev.push(Ev::Fx("ripple", m, self.p.x, self.p.y))
            }
        }
        let (tx, ty) = self.p.tile();
        if self.p.z == 0.0 {
            self.p.swim = self.wet_at(m, tx, ty) && !self.obj(m, tx, ty).is_some();
        }
        if self.warp_cool <= 0.0 {
            if m == MapId::Farm {
                if self.coop > 0 && (tx, ty) == COOP_DOOR {
                    let e = interior_entry(MapId::Coop);
                    self.sfx("door");
                    return self.warp(MapId::Coop, e.0, e.1);
                }
                let (x, y, w, h) = CELLAR_PLOT;
                if self.cellar && ty == y + h - 1 && (x..x + w).contains(&tx) {
                    let e = interior_entry(MapId::Cellar);
                    self.sfx("door");
                    return self.warp(MapId::Cellar, e.0 + tx - x, e.1);
                }
                if let Some(to) = self.through_plot(tx, ty) {
                    let e = interior_entry(to);
                    self.sfx("door");
                    return self.warp(to, e.0, e.1);
                }
                if self.barn > 0 && at_barn_door(tx, ty) {
                    let e = interior_entry(MapId::Barn);
                    self.sfx("door");
                    return self.warp(MapId::Barn, e.0, e.1);
                }
            }
            if let Some(w) = self.map(m).warp_at(tx, ty).cloned() {
                if !w.to.outdoor() || !m.outdoor() {
                    self.sfx("door")
                }
                // your own buildings stand where you put them
                let (x, y) = self.plot_step(m).unwrap_or((w.tx, w.ty));
                self.warp(w.to, x, y);
            }
        }
    }

    /// Slide around corners so that gamepad movement through doorways feels forgiving.
    pub(super) fn nudge(&mut self, m: MapId, dx: f32, dy: f32, step: f32, air: bool) {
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

    /// Why the door at the end of this step won't open, if there is one and it won't.
    fn locked_ahead(&self, x: f32, y: f32) -> Option<String> {
        let map = self.map(self.p.map);
        if !map.id.outdoor() || y >= self.p.y {
            return None;
        }
        let door = |x: f32| {
            let t = tile_at(x, y - 6.0);
            map.warp_at(t.0, t.1).filter(|w| !w.to.outdoor())
        };
        door(x - 5.0).or(door(x + 4.9)).and_then(|w| self.closed(w.to))
    }

    /// Shops keep hours; homes are open while someone is awake. What it says on a door that's shut.
    pub fn closed(&self, to: MapId) -> Option<String> {
        if self.back_soon(to) {
            return Some("There's a card on the door: 'Be right back.'".into());
        }
        match to {
            MapId::Crypt if !self.flag("vault_open") && self.p.count(it("vault_key")) == 0 => {
                return Some("THE QUILLS. The bronze door is locked.".into())
            }
            MapId::Wreck if !self.errand_done("testament") && self.errands.get("testament").is_none_or(|e| e.0 < 2) => {
                return Some("The tide is running in and out of the hole. You'd need a good reason to climb in.".into())
            }
            _ => {}
        }
        let h = self.hour();
        let (a, b) = match to {
            MapId::Store | MapId::Smithy | MapId::Carpenter | MapId::Ranch | MapId::Clinic => (8.0, 21.0),
            MapId::Museum => (8.0, 19.0),
            MapId::Manor | MapId::BeachHut | MapId::WitchHut | MapId::Hermitage => (7.0, 23.0),
            _ => return None,
        };
        if h >= a && h < b {
            return None;
        }
        let f = |x: f32| format!("{}{}", if x > 12.0 { x - 12.0 } else { x } as u32, if x >= 12.0 { "pm" } else { "am" });
        Some(format!("{} is open {} to {}.", to.title(), f(a), f(b)))
    }

    /// The button for what you are holding. Holding it down gathers strength for a wider stroke.
    pub(super) fn tick_use(&mut self, dt: f32, c: &Control) {
        let Some(s) = self.p.held().cloned() else {
            self.p.charge = 0.0;
            return;
        };
        let key = s.id.key();
        if let Some(b) = crate::arms::arm(key) {
            self.p.charge = 0.0;
            let queued = std::mem::take(&mut self.p.queued);
            let c = Control { use_pressed: c.use_pressed || queued, ..*c };
            return self.tick_weapon(dt, &c, s.id, b);
        }
        // pressed again before the last swing was over
        let queued = std::mem::take(&mut self.p.queued) && s.id.def().cat == Cat::Tool && key != "rod";
        let c = &Control { use_pressed: c.use_pressed || queued, ..*c };
        self.p.power = 0.0;
        let chargeable = matches!(key, "hoe" | "can") && self.p.tier(key) > 0;
        if chargeable {
            let going = c.mx.hypot(c.my) > 0.3 || c.quick;
            if c.use_pressed {
                self.p.armed = true;
                self.p.along = going
            }
            if self.p.armed && c.use_held && going && self.p.charge < 0.6 {
                self.p.along = true
            }
            if self.p.along {
                self.p.charge = 0.0;
                self.p.armed = c.use_held;
                self.p.along = c.use_held;
                if c.use_pressed || c.use_held && self.worth(key, self.work_tile(c.aim)) {
                    self.take_swing(c, s.id, 0)
                }
                return;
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
                self.take_swing(c, s.id, ch)
            }
            return;
        }
        self.p.charge = 0.0;
        if let Some(d) = crate::farm::plan_for(s.id) {
            if c.use_pressed {
                self.mark_out(d, self.plot_lay(d, c.aim));
            }
            return;
        }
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
            // held down, a tool goes on for as long as there is something for it to do
            || c.use_held && s.id.def().cat == Cat::Tool && self.worth(key, self.work_tile(c.aim))
            || c.use_held && (sown(s.id) || s.id.def().cat == Cat::Fertilizer)
        {
            if let Some(a) = c.aim {
                self.face_towards(a)
            }
            let t = self.work_tile(c.aim);
            if s.id.def().cat == Cat::Tool {
                self.swing(s.id, t, 0);
            } else {
                self.use_item(t, c.use_pressed);
            }
        }
    }
    fn take_swing(&mut self, c: &Control, tool: ItemId, charge: u8) {
        if let Some(a) = c.aim {
            self.face_towards(a)
        }
        let t = if charge > 0 { self.target_tile(c.aim) } else { self.work_tile(c.aim) };
        self.swing(tool, t, charge)
    }
}
