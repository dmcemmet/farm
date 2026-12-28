//! Blows given and taken, and how the monsters move.
use super::*;

impl World {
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
