//! Fighting, from the player's side: blows in a row, charged blows, and leaping clear.
use super::*;
use crate::arms::*;
use crate::mine::{Blow, Bolt};
use std::f32::consts::{PI, TAU};

/// Seconds after a blow in which the next still follows on from it.
const FOLLOW: f32 = 0.42;
/// How quickly a shove wears off. A shove of `v` carries `v / DRAG` pixels.
const DRAG: f32 = 10.0;

impl World {
    /// Being thrown about: lunges, leaps and knocks.
    pub(super) fn tick_kick(&mut self, dt: f32) {
        let (vx, vy) = self.p.kick;
        if vx.abs() + vy.abs() < 4.0 {
            self.p.kick = (0.0, 0.0);
            return;
        }
        let air = self.p.z > 0.0;
        let k = (1.0 - (-DRAG * dt).exp()) / DRAG;
        // short steps, so as not to pass through anything
        let n = ((vx.abs().max(vy.abs()) * k) / 3.0).ceil().max(1.0);
        for _ in 0..n as i32 {
            let (nx, ny) = (self.p.x + vx * k / n, self.p.y + vy * k / n);
            let dry = |w: &World, x: f32, y: f32| {
                let t = tile_at(x, y - 2.0);
                w.map(w.p.map).at(t.0, t.1) != G::Water && w.map(w.p.map).warp_at(t.0, t.1).is_none()
            };
            if !self.box_blocked(self.p.map, nx, self.p.y, air) && dry(self, nx, self.p.y) {
                self.p.x = nx
            }
            if !self.box_blocked(self.p.map, self.p.x, ny, air) && dry(self, self.p.x, ny) {
                self.p.y = ny
            }
        }
        let f = (-DRAG * dt).exp();
        self.p.kick = (vx * f, vy * f)
    }

    /// A jump in the mine with a direction to it goes further, and nothing touches you at the start of it.
    pub(super) fn leap(&mut self, c: &Control) {
        let l = (c.mx * c.mx + c.my * c.my).sqrt();
        if self.p.map == MapId::Mine && l > 0.15 && self.p.cool <= 0.0 {
            self.p.kick = (c.mx / l * 330.0, c.my / l * 330.0);
            self.p.safe = 0.32;
            self.p.cool = if self.trick(crate::wear::Trick::Spring) { 0.45 } else { 0.75 };
            self.sfx("whoosh");
            self.ev.push(Ev::Fx("dust", self.p.map, self.p.x, self.p.y))
        }
    }

    /// The use button with a weapon in hand: press for a blow, hold and let go for a charged one.
    pub(super) fn tick_weapon(&mut self, dt: f32, c: &Control, id: ItemId, b: &'static Blade) {
        if c.use_pressed {
            self.p.power = 0.0;
            return self.strike(c, id, b, false);
        }
        let ready = b.style.moves().charge;
        if c.use_held {
            let a = self.p.power;
            self.p.power += dt;
            if a < ready && self.p.power >= ready {
                self.sfx("ready");
                self.ev.push(Ev::Fx("ready", self.p.map, self.p.x, self.p.y - 10.0))
            }
        } else if std::mem::take(&mut self.p.power) >= ready {
            self.strike(c, id, b, true)
        }
    }

    /// Where a blow goes: at the pointer, or else ahead, bent towards a monster that is nearly there.
    fn sight(&mut self, c: &Control, b: &Blade) -> (f32, f32) {
        let me = (self.p.x, self.p.y - 6.0);
        if let Some(a) = c.aim {
            self.face_towards(a);
            let (dx, dy) = (a.0 - me.0, a.1 - me.1);
            let l = (dx * dx + dy * dy).sqrt();
            if l > 6.0 {
                return (dx / l, dy / l);
            }
        }
        let still = c.mx.abs() + c.my.abs() < 0.15;
        let (vx, vy) = self.p.dir.v();
        let (mut ax, mut ay) = (vx as f32, vy as f32);
        if !still {
            let l = (c.mx * c.mx + c.my * c.my).sqrt();
            (ax, ay) = (c.mx / l, c.my / l);
            self.p.dir = Dir::of(ax, ay)
        }
        let far = if b.style == Style::Staff { b.reach } else { b.reach + 16.0 };
        let near = self.mine.as_ref().filter(|_| self.p.map == MapId::Mine).and_then(|m| {
            m.mons
                .iter()
                .filter(|m| m.there())
                .map(|m| (m.x - me.0, m.y - 6.0 - me.1))
                .map(|d| (d, (d.0 * d.0 + d.1 * d.1).sqrt().max(0.1)))
                // standing still you turn to face them; on the move, only a little
                .filter(|(d, l)| *l < far && (d.0 * ax + d.1 * ay) / l > if still { -1.1 } else { 0.5 })
                .min_by(|a, b| a.1.total_cmp(&b.1))
        });
        if let Some((d, l)) = near {
            (ax, ay) = (d.0 / l, d.1 / l);
            self.p.dir = Dir::of(ax, ay)
        }
        (ax, ay)
    }

    /// Starts a blow: the next in the row, or a charged one if `big`.
    fn strike(&mut self, c: &Control, id: ItemId, b: &'static Blade, big: bool) {
        let m = b.style.moves();
        let step = if big || self.p.follow <= 0.0 { 0 } else { (self.p.row + 1) % m.row.len() as u8 };
        let aim = self.sight(c, b);
        let dur = b.dur
            * match (big, b.style) {
                (true, Style::Heavy) => 1.1,
                (true, Style::Knife) => 1.8,
                (true, _) => 1.5,
                // a finisher takes a moment longer
                _ if step as usize + 1 == m.row.len() && step > 0 => 1.2,
                _ => 1.0,
            };
        self.p.row = step;
        self.p.follow = if big { 0.0 } else { dur + FOLLOW };
        self.p.queued = false;
        let go = if big && b.style == Style::Knife {
            self.p.safe = 0.34;
            62.0
        } else {
            m.step
        };
        self.p.kick = (aim.0 * go * DRAG, aim.1 * go * DRAG);
        self.sfx(match b.style {
            Style::Knife => "swish",
            Style::Sword | Style::Spear if !big => "swing",
            Style::Staff => "conjure",
            _ => "heave",
        });
        let target = self.target_tile(c.aim);
        self.p.act = Some(Action { target, aim, from: self.p.dir, ..Action::new(ActKind::Strike(id, step, big), dur) });
    }

    /// The moment a blow arrives.
    pub(super) fn strike_lands(&mut self, a: &Action) {
        let ActKind::Strike(id, step, big) = a.kind else { return };
        let Some(b) = arm(id.key()) else { return };
        let (tx, ty) = a.target;
        if b.style != Style::Staff && matches!(self.obj(self.p.map, tx, ty), Some(Obj::Weed(_) | Obj::Crate(_))) {
            self.cut(tx, ty);
        }
        if self.p.map != MapId::Mine || self.mine.is_none() {
            return;
        }
        let m = b.style.moves();
        let last = step as usize + 1 == m.row.len() && step > 0;
        let k = if big { m.big } else { m.row[step as usize] };
        let base = self.blade_damage(id.key()) as f32 * k;
        let me = (self.p.x, self.p.y - 6.0);
        let push = b.push
            * if big {
                1.6
            } else if last {
                1.3
            } else {
                0.7
            };
        let reel = if big {
            match b.style {
                Style::Heavy => 1.1,
                Style::Staff => 0.3,
                _ => 0.5,
            }
        } else if last {
            m.reel
        } else if b.style == Style::Heavy {
            0.3
        } else {
            0.0
        };
        let reel = reel * if b.knack == Knack::Stun { 2.0 } else { 1.0 };
        let blow = Blow {
            dmg: base,
            push: (0.0, 0.0),
            reel,
            knack: b.knack,
            crit: self.blade_crit(b),
            breaks: big || b.style == Style::Heavy,
            quiet: false,
        };
        if b.style == Style::Staff {
            return self.spell_from(b, me, a.aim, blow, push, big);
        }
        // who is in the way of it
        let reach = b.reach + if big && b.style != Style::Knife { 10.0 } else { 0.0 };
        let round = big && matches!(b.style, Style::Sword | Style::Heavy);
        let line = big && matches!(b.style, Style::Spear | Style::Knife);
        let wide = if round { PI } else { m.wide };
        let hit: Vec<(usize, (f32, f32))> = self
            .mine
            .as_ref()
            .unwrap()
            .mons
            .iter()
            .enumerate()
            .filter(|(_, m)| m.there())
            .filter_map(|(i, m)| {
                let (dx, dy) = (m.x - me.0, m.y - 6.0 - me.1);
                let l = (dx * dx + dy * dy).sqrt().max(0.1);
                let along = dx * a.aim.0 + dy * a.aim.1;
                let off = (dx * a.aim.1 - dy * a.aim.0).abs();
                let r = m.girth();
                let ok = if line {
                    // a dash has gone most of its way by now, and those it passed count too
                    let (near, far) = if b.style == Style::Knife { (-46.0, 34.0) } else { (-10.0, reach + 14.0) };
                    along > near && along < far + r && off < 12.0 + r
                } else {
                    // what is all but on top of you is always hit
                    l < reach + r - 6.0 && (l < 11.0 + r || (along / l).clamp(-1.0, 1.0).acos() < wide + (r / l).min(0.6))
                };
                ok.then_some((i, (dx / l, dy / l)))
            })
            .collect();
        for (i, (ux, uy)) in &hit {
            let pull = if big && b.knack == Knack::Drag { -0.9 } else { 1.0 };
            self.blow(*i, Blow { push: (ux * push * pull, uy * push * pull), ..blow })
        }
        if !hit.is_empty() {
            if b.knack == Knack::Sap {
                self.p.health = (self.p.health + 1.0 + big as i32 as f32).min(self.p.max_health)
            }
            // the world holds its breath for a moment when a blow tells
            if let Some(m) = &mut self.mine {
                m.stop = if big || b.style == Style::Heavy {
                    0.09
                } else if last {
                    0.07
                } else {
                    0.035
                }
            }
        }
        if big && b.style == Style::Heavy {
            self.ev.push(Ev::Shake(0.4));
            self.sfx("slam");
            let (x, y) = (self.p.x + a.aim.0 * 12.0, self.p.y + a.aim.1 * 8.0);
            self.ev.push(Ev::Fx(if b.knack == Knack::Hush { "hush" } else { "slam" }, MapId::Mine, x, y));
        } else if last && b.style == Style::Heavy {
            self.ev.push(Ev::Shake(0.2))
        }
        // shots can be swatted, and some weapons do better than that
        let mut back = vec![];
        if let Some(m) = &mut self.mine {
            let far = if big && b.knack == Knack::Hush { 400.0 } else { reach };
            m.shots.retain(|s| {
                let (dx, dy) = (s.x - me.0, s.y - me.1);
                let l = (dx * dx + dy * dy).sqrt().max(0.1);
                let on = l < far && (l < 14.0 || far > 300.0 || ((dx * a.aim.0 + dy * a.aim.1) / l).acos() < wide.max(0.8));
                if on {
                    back.push((s.x, s.y))
                }
                !on
            })
        }
        if !back.is_empty() {
            self.sfx("clank");
        }
        for (x, y) in back {
            self.ev.push(Ev::Fx("spark", MapId::Mine, x, y));
            if b.knack == Knack::Parry {
                self.throw(b, (x, y), a.aim, 190.0, Blow { dmg: base * 1.5, ..blow }, false)
            }
        }
        if b.knack == Knack::Light {
            let beam = Blow { dmg: base * 0.6, reel: 0.2, ..blow };
            if big {
                let n = if b.style == Style::Sword { 8 } else { 1 };
                for i in 0..n {
                    let t = i as f32 / n as f32 * TAU;
                    let v = (a.aim.0 * t.cos() - a.aim.1 * t.sin(), a.aim.0 * t.sin() + a.aim.1 * t.cos());
                    self.throw(b, me, v, 210.0, beam, true)
                }
                self.one_volley(n)
            } else if last && b.style == Style::Sword {
                self.throw(b, me, a.aim, 210.0, beam, true)
            }
        }
    }

    fn throw(&mut self, b: &Blade, at: (f32, f32), v: (f32, f32), speed: f32, blow: Blow, through: bool) {
        let push = (v.0 * b.push * 0.7, v.1 * b.push * 0.7);
        if let Some(m) = &mut self.mine {
            m.count += 1;
            m.bolts.push(Bolt {
                x: at.0 + v.0 * 10.0,
                y: at.1 + v.1 * 10.0,
                vx: v.0 * speed,
                vy: v.1 * speed,
                life: b.reach / speed * if b.style == Style::Staff { 1.0 } else { 2.2 },
                blow: Blow { push, ..blow },
                through,
                big: through,
                burst: 0.0,
                id: m.count,
            })
        }
    }

    /// What a staff does: a bolt for a press, and something of its own for a charge.
    fn spell_from(&mut self, b: &Blade, me: (f32, f32), aim: (f32, f32), blow: Blow, push: f32, big: bool) {
        let turn = |t: f32| (aim.0 * t.cos() - aim.1 * t.sin(), aim.0 * t.sin() + aim.1 * t.cos());
        let at = (me.0, me.1 - 4.0);
        if !big {
            self.throw(b, at, aim, if b.knack == Knack::Seek { 150.0 } else { 185.0 }, blow, false);
            if b.knack == Knack::Burn {
                self.last_bolt(|q| q.burst = 18.0)
            }
            return;
        }
        self.ev.push(Ev::Shake(0.2));
        match b.knack {
            // a wave, rolling through everything
            Knack::Chill => {
                self.sfx("splash");
                for i in -2..=2 {
                    self.throw(b, at, turn(i as f32 * 0.22), 150.0, blow, true)
                }
                self.one_volley(5)
            }
            // one great ball that bursts
            Knack::Burn => {
                self.sfx("flame");
                self.throw(b, at, aim, 130.0, Blow { dmg: blow.dmg * 1.3, reel: 0.7, ..blow }, false);
                self.last_bolt(|q| (q.burst, q.big) = (46.0, true))
            }
            Knack::Seek => {
                for i in 0..6 {
                    self.throw(b, at, turn(i as f32 / 6.0 * TAU), 120.0, Blow { dmg: blow.dmg * 0.55, ..blow }, false);
                    self.last_bolt(|q| q.life = 1.6)
                }
            }
            // the rest go off all round you
            _ => {
                let (r, reel, name) = if b.knack == Knack::Thorn { (92.0, 1.4, "briar") } else { (82.0, 0.7, "flare") };
                self.sfx(if b.knack == Knack::Thorn { "slam" } else { "flame" });
                self.ev.push(Ev::Fx(name, MapId::Mine, self.p.x, self.p.y));
                self.burst(me, r, Blow { reel, ..blow }, push)
            }
        }
    }
    /// The last `n` count as one thing, so that nobody is hit by more than one of them.
    fn one_volley(&mut self, n: usize) {
        if let Some(m) = &mut self.mine {
            let id = m.count;
            m.bolts.iter_mut().rev().take(n).for_each(|b| b.id = id)
        }
    }
    fn last_bolt(&mut self, f: impl FnOnce(&mut Bolt)) {
        if let Some(b) = self.mine.as_mut().and_then(|m| m.bolts.last_mut()) {
            f(b)
        }
    }
}
