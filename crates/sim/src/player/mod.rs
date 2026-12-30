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

pub const REACH: f32 = 30.0;

pub const COOP_DOOR: (i32, i32) = (57, 16);

/// The left leaf; the right one is a tile further on.
pub const BARN_DOOR: (i32, i32) = (66, 16);

pub fn at_barn_door(x: i32, y: i32) -> bool {
    y == BARN_DOOR.1 && (0..2).contains(&(x - BARN_DOOR.0))
}

/// x, y, width, height
pub const COOP_PLOT: (i32, i32, i32, i32) = (55, 13, 6, 4);

pub const BARN_PLOT: (i32, i32, i32, i32) = (63, 12, 8, 5);

/// How many tiles away things can be put down with a pointer.
pub const PLACE_REACH: i32 = 4;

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

    /// Whether what you hold is something to put down on the ground.
    pub fn placing(&self) -> bool {
        self.p
            .held()
            .is_some_and(|s| matches!(s.id.def().cat, Cat::Seed | Cat::Sapling | Cat::Fertilizer | Cat::Machine | Cat::Decor))
    }
    /// Where it would go: anywhere the pointer is within `PLACE_REACH` tiles, or the nearest tile that is.
    pub fn place_tile(&self, aim: Option<(f32, f32)>) -> (i32, i32) {
        let Some((ax, ay)) = aim.filter(|_| self.placing()) else { return self.target_tile(aim) };
        let ((px, py), t) = (self.p.tile(), tile_at(ax, ay));
        (px + (t.0 - px).clamp(-PLACE_REACH, PLACE_REACH), py + (t.1 - py).clamp(-PLACE_REACH, PLACE_REACH))
    }

    pub(crate) fn tick_player(&mut self, dt: f32, c: &Control) {
        self.p.hurt = (self.p.hurt - dt).max(0.0);
        self.p.cool = (self.p.cool - dt).max(0.0);
        self.p.safe = (self.p.safe - dt).max(0.0);
        self.p.follow = (self.p.follow - dt).max(0.0);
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
                let wet = self.map(self.p.map).at(tx, ty) == G::Water;
                self.ev.push(Ev::Fx(if wet { "splash" } else { "dust" }, self.p.map, self.p.x, self.p.y));
                self.sfx(if wet { "splash" } else { "land" });
            }
        }
        if self.fishing.is_some() {
            return;
        }
        let fighting = matches!(self.p.act, Some(Action { kind: ActKind::Strike(..), .. }));
        let work = self.p.act.as_ref().is_some_and(|a| matches!(a.kind, ActKind::Swing(_)) && a.done);
        if (fighting || work) && c.use_pressed {
            self.p.queued = true
        }
        // walking off cuts the end of a swing short
        if work && self.p.act.as_ref().is_some_and(|a| a.t > a.dur * 0.75 && a.hold <= 0.0) && c.mx.hypot(c.my) > 0.3 {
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
            self.interact(self.target_tile(c.aim));
            return;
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
            if self.p.stamina <= 0.0 {
                sp *= 0.6
            }
            let fighting = self.p.act.is_some();
            if self.p.charge > 0.0 || fighting {
                sp *= 0.35
            } else if self.p.power > 0.15 {
                sp *= 0.6
            }
            let (dx, dy) = (c.mx * k * sp * dt, c.my * k * sp * dt);
            if !fighting && (self.p.charge <= 0.0 && self.p.power <= 0.15 || c.aim.is_none()) {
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
            if (self.p.walk / 22.0) as i32 != before && !air && self.p.swim {
                self.sfx("swim");
                self.ev.push(Ev::Fx("ripple", m, self.p.x, self.p.y))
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
                if self.barn > 0 && at_barn_door(tx, ty) {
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

    /// Shops keep hours; homes are open while someone is awake.
    pub(super) fn can_enter(&mut self, to: MapId) -> bool {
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
            // holding on is no use with an empty can
            || c.use_held && s.id.def().cat == Cat::Tool && !(key == "can" && self.p.water == 0)
            || c.use_held && matches!(s.id.def().cat, Cat::Seed | Cat::Fertilizer)
        {
            if let Some(a) = c.aim {
                self.face_towards(a)
            }
            let t = self.place_tile(c.aim);
            if s.id.def().cat == Cat::Tool {
                self.swing(s.id, t, 0);
            } else {
                self.use_item(t, c.use_pressed);
            }
        }
    }
}
