//! Blows given and taken.
use super::*;
use crate::arms::Knack;
use crate::wear::Trick;

impl World {
    /// The lamp spell: hurts everything near you, and what lives in the dark twice as much.
    pub(crate) fn lamp_burst(&mut self) {
        self.ev.push(Ev::Flash(0.35));
        let (px, py) = (self.p.x, self.p.y);
        let d = 40 + self.p.level(S_COMBAT) as i32 * 20;
        for i in 0..self.mine.as_ref().map_or(0, |m| m.mons.len()) {
            let m = &self.mine.as_ref().unwrap().mons[i];
            let (dx, dy) = (m.x - px, m.y - py);
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            if m.there() && l < 80.0 {
                let k = if matches!(m.k().ai, Ai::Shade | Ai::Boss) { 2 } else { 1 };
                self.hurt_mon(i, d * k, false, (dx / l, dy / l));
            }
        }
    }

    /// A blow lands on one monster, with luck, armour and whatever else the weapon does.
    pub(crate) fn blow(&mut self, i: usize, b: Blow) {
        let Some(m) = self.mine.as_ref().and_then(|m| m.mons.get(i)).filter(|m| m.there()) else { return };
        let (x, y, kind) = (m.x, m.y - 6.0, m.k());
        let (state, reeling, guarded, braced) = (m.state, m.reel > 0.0, m.guarded(), !strzyga::open(m));
        let mut d = b.dmg * (0.85 + self.rng.f() * 0.3);
        let sure = b.knack == Knack::Keen && (state == WIND || reeling);
        let crit = sure || self.rng.chance(b.crit);
        if crit {
            d *= 2.5
        }
        if reeling {
            d *= 1.25
        }
        if b.knack == Knack::Brace && state == STRIKE {
            d *= 1.5
        }
        if b.knack == Knack::Light && kind.ai == Ai::Shade {
            d *= 2.0
        }
        if guarded && !b.breaks {
            // most of it goes into the shell
            self.sfx("clank");
            self.ev.push(Ev::Fx("spark", MapId::Mine, x, y));
            return self.hurt_mon(i, (d * 0.25).round().max(1.0) as i32, false, (b.push.0 * 0.4, b.push.1 * 0.4));
        }
        if kind.id == "unsaid" {
            if self.readied("hunter_oil") {
                d *= 1.3
            }
            if braced {
                // her arms are in front of her, and the feathers on them are like slates
                d *= 0.4;
                self.sfx("clank");
                self.ev.push(Ev::Fx("spark", MapId::Mine, x, y - 14.0))
            }
        }
        let d = d.round().max(1.0) as i32;
        self.sfx(if crit { "crit" } else { "hit" });
        self.ev.push(Ev::Bits(x, y, kind.col.0, if crit { 7 } else { 3 }));
        self.ev.push(Ev::Fx(if crit { "crit" } else { "hit" }, MapId::Mine, x, y));
        self.hurt_mon(i, d, crit, b.push);
        let Some(m) = self.mine.as_mut().and_then(|m| m.mons.get_mut(i)).filter(|m| m.there()) else { return };
        if b.reel > 0.0 {
            let boss = kind.ai == Ai::Boss;
            m.reel = m.reel.max(if boss { b.reel * 0.2 } else { b.reel });
            // it loses its place
            if m.state == WIND && !boss {
                m.go(REST, 0.3)
            }
        }
        if b.quiet {
            return;
        }
        match b.knack {
            Knack::Burn => m.burn = (3.0, (b.dmg * 0.12).ceil() as i32, false),
            Knack::Spore => m.burn = (4.0, (b.dmg * 0.4).ceil() as i32, true),
            Knack::Chill | Knack::Thorn => (m.slow, m.cold) = (2.2, b.knack == Knack::Chill),
            Knack::Spark => {
                let from = (m.x, m.y);
                let next = self.mine.as_ref().and_then(|m| {
                    let far = |o: &Mon| (o.x - from.0).powi(2) + (o.y - from.1).powi(2);
                    let near = m.mons.iter().enumerate().filter(|(j, o)| *j != i && o.there() && far(o) < 70.0 * 70.0);
                    near.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(j, o)| (j, (o.x, o.y - 6.0)))
                });
                if let Some((j, to)) = next {
                    self.ev.push(Ev::Arc((x, y), to));
                    self.sfx("zap");
                    self.blow(j, Blow { dmg: b.dmg * 0.5, push: (0.0, 0.0), reel: 0.0, crit: 0.0, quiet: true, ..b })
                }
            }
            _ => {}
        }
    }

    /// Everyone within `r`.
    pub(crate) fn burst(&mut self, at: (f32, f32), r: f32, b: Blow, push: f32) {
        for i in 0..self.mine.as_ref().map_or(0, |m| m.mons.len()) {
            let Some(m) = self.mine.as_ref().and_then(|m| m.mons.get(i)) else { return };
            let (dx, dy) = (m.x - at.0, m.y - 6.0 - at.1);
            let l = (dx * dx + dy * dy).sqrt().max(0.1);
            if l < r + m.girth() {
                self.blow(i, Blow { push: (dx / l * push, dy / l * push), ..b })
            }
        }
    }

    /// Takes `d` off a monster and shoves it along `push`. Sees to what happens if that was the end of it.
    pub fn hurt_mon(&mut self, i: usize, d: i32, crit: bool, push: (f32, f32)) {
        let Some(mine) = &mut self.mine else { return };
        let floor = mine.floor;
        let m = &mut mine.mons[i];
        if m.dead {
            return;
        }
        if m.state == HID {
            m.go(ROAM, 0.5)
        }
        m.hp -= d;
        m.flash = 0.18;
        let kb = match m.k().ai {
            Ai::Boss => 16.0,
            Ai::Ambush | Ai::Chase => 120.0,
            Ai::Fly => 210.0,
            _ => 170.0,
        };
        if push != (0.0, 0.0) {
            m.kick = (push.0 * kb, push.1 * kb)
        }
        let (x, y, k) = (m.x, m.y, m.k());
        self.ev.push(Ev::Num(MapId::Mine, x, y - 18.0, d, crit));
        let m = &mut self.mine.as_mut().unwrap().mons[i];
        if m.hp > 0 {
            return;
        }
        if k.id == "eel" {
            self.xp(S_COMBAT, k.xp);
            self.ev.push(Ev::Shake(1.0));
            if let Some(m) = &mut self.mine {
                m.mons.retain(|m| m.k().id != "eel");
                m.shots.clear();
                m.bolts.clear()
            }
            return self.eel_goes(x, y);
        }
        m.dead = true;
        self.ev.push(Ev::Fx("poof", MapId::Mine, x, y - 6.0));
        self.ev.push(Ev::Bits(x, y - 6.0, k.col.0, 12));
        self.sfx("monsterdie");
        self.xp(S_COMBAT, k.xp);
        self.count("slain", 1);
        if self.mine.as_ref().is_some_and(|m| m.kind == FloorKind::Temple) {
            self.count("temple_slain", 1)
        }
        *self.stats.entry(format!("slain_{}", k.id)).or_default() += 1;
        let luck = self.luck();
        if !k.loot.is_empty() && self.rng.chance(0.55 + luck + if self.p.has_trick(Trick::Trophy) { 0.25 } else { 0.0 }) {
            let n = self.rng.range(1, 2) as u32;
            self.drop_px(x, y, Stack::new(it(k.loot), n))
        }
        if let Some((_, part)) = RARE.iter().find(|r| r.0 == k.loot) {
            let asked = self.requests.iter().any(|q| q.taken && q.item.key() == *part && self.p.count(q.item) < q.n);
            // dice of its own, so that the fight goes on as it would have
            let n = self.stats.values().map(|n| *n as u64).sum::<u64>();
            if Rng::mix(&[self.seed, self.day as u64, n, 0x2a7e]).chance(if asked { RARELY.1 } else { RARELY.0 }) {
                self.drop_px(x, y, Stack::new(it(part), 1))
            }
        }
        if self.rng.chance(0.012) {
            self.drop_px(x, y, Stack::new(it("mana_drop"), 1))
        }
        if self.rng.chance(0.006) {
            self.drop_px(x, y, Stack::new(it("heart_crystal"), 1))
        }
        if floor >= 60 && self.rng.chance(0.02) {
            self.drop_px(x, y, Stack::new(it("moth_dust"), 2))
        }
        if self.p.perk("leech") {
            self.p.health = (self.p.health + 3.0).min(self.p.max_health)
        }
        if k.ai == Ai::Boss {
            self.ev.push(Ev::Shake(1.0));
            self.ev.push(Ev::Flash(1.0));
            if let Some(m) = &mut self.mine {
                m.mons.clear();
                m.shots.clear();
                m.bolts.clear()
            }
            if k.id == "unsaid" {
                self.start_event("unsaid_end")
            } else if self.flag("flame_frost") {
                self.give(Stack::new(it("first_light"), 1));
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

    /// Takes `d` off the player, less what armour and skill stop. Does nothing just after another blow.
    pub fn hurt_player(&mut self, d: i32, from: (f32, f32)) {
        if self.p.hurt > 0.0 || self.p.safe > 0.0 {
            return;
        }
        let def = self.p.buff("defence")
            + self.p.level(S_COMBAT) as i32 / 2
            + if self.p.perk("ironhide") { 4 } else { 0 }
            + if self.charm("limpet_ring") { 3 } else { 0 }
            + if self.charm("iron_buckler") { 4 } else { 0 };
        // no armour is proof against her
        let least = if self.mine.as_ref().is_some_and(|m| m.kind == FloorKind::Under) { d / 2 } else { 1 };
        let d = ((d - def).max(1) as f32 * (1.0 - self.p.guard() as f32 / 100.0)).round() as i32;
        let d = d.max(least);
        let d = if self.readied("hunter_ward") { (d as f32 * 0.6).ceil() as i32 } else { d };
        self.p.health -= d as f32;
        if self.p.health <= 0.0 && self.p.has_trick(Trick::Spare) {
            if let Some(m) = self.mine.as_mut().filter(|m| !m.spared) {
                m.spared = true;
                (self.p.health, self.p.safe) = (1.0, 1.6);
                self.ev.push(Ev::Flash(0.5));
                self.sfx("magic");
                self.toast("The lamp in your chest flares. Not yet.")
            }
        }
        self.p.hurt = 0.9;
        self.p.act = None;
        (self.p.power, self.p.follow, self.p.queued) = (0.0, 0.0, false);
        self.ev.push(Ev::Num(self.p.map, self.p.x, self.p.y - 24.0, -d, false));
        self.ev.push(Ev::Shake(0.25));
        self.sfx("hurt");
        let (dx, dy) = (self.p.x - from.0, self.p.y - from.1);
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        self.p.kick = (dx / l * 150.0, dy / l * 150.0)
    }

    /// What the player has thrown, and what is still burning.
    pub(super) fn tick_bolts(&mut self, dt: f32) {
        let Some(mine) = &mut self.mine else { return };
        let mut sting = vec![];
        for (i, m) in mine.mons.iter_mut().enumerate() {
            if m.burn.0 > 0.0 && !m.dead {
                let a = (m.burn.0 * 2.0).ceil();
                m.burn.0 -= dt;
                if (m.burn.0 * 2.0).ceil() < a {
                    sting.push((i, m.burn.1))
                }
            }
        }
        let mut bolts = std::mem::take(&mut mine.bolts);
        for (i, d) in sting {
            if self.mine.as_ref().is_some_and(|m| i < m.mons.len()) {
                self.hurt_mon(i, d, false, (0.0, 0.0))
            }
        }
        for b in &mut bolts {
            b.life -= dt;
            let Some(mine) = &mut self.mine else { return };
            if b.blow.knack == Knack::Seek {
                let far = |m: &&Mon| (m.x - b.x).powi(2) + (m.y - 6.0 - b.y).powi(2);
                let near = mine.mons.iter().filter(|m| m.there() && m.state != HID).min_by(|a, c| far(a).total_cmp(&far(c)));
                if let Some(m) = near.filter(|m| far(m) < 110.0 * 110.0) {
                    let (dx, dy) = (m.x - b.x, m.y - 6.0 - b.y);
                    let l = (dx * dx + dy * dy).sqrt().max(0.1);
                    let v = (b.vx * b.vx + b.vy * b.vy).sqrt();
                    let k = (dt * 7.0).min(1.0);
                    let (vx, vy) = (b.vx + (dx / l * v - b.vx) * k, b.vy + (dy / l * v - b.vy) * k);
                    let n = (vx * vx + vy * vy).sqrt().max(0.1);
                    (b.vx, b.vy) = (vx / n * v, vy / n * v)
                }
            }
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            let wall = mine.map.stops((b.x / TILE).floor() as i32, ((b.y + 6.0) / TILE).floor() as i32);
            let r = if b.big { 11.0 } else { 6.0 };
            let mut hit = vec![];
            for (i, m) in mine.mons.iter_mut().enumerate() {
                let g = r + m.girth();
                if m.there() && m.by != b.id && (m.x - b.x).powi(2) + (m.y - 6.0 - b.y).powi(2) < g * g {
                    hit.push(i);
                    m.by = b.id;
                    if !b.through {
                        break;
                    }
                }
            }
            let spent = wall || !b.through && !hit.is_empty();
            if spent && b.burst > 0.0 {
                self.sfx("flame");
                self.ev.push(Ev::Fx(if b.big { "blast" } else { "puff" }, MapId::Mine, b.x, b.y));
                self.burst((b.x, b.y), b.burst, b.blow, 0.8)
            } else {
                for i in hit {
                    self.blow(i, b.blow)
                }
                if spent {
                    self.ev.push(Ev::Fx("spark", MapId::Mine, b.x, b.y))
                }
            }
            if spent {
                b.life = 0.0
            }
        }
        bolts.retain(|b| b.life > 0.0);
        if let Some(m) = &mut self.mine {
            // the end of it all may have come in the middle of this
            if !m.mons.is_empty() || m.kind != FloorKind::Boss {
                bolts.append(&mut m.bolts);
                m.bolts = bolts
            }
        }
    }
}
