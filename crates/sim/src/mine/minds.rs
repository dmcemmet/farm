//! What the monsters do. Every attack is announced first, and followed by a moment when they can be hit freely.
use super::*;
use crate::wear::Trick;

/// What one monster wants to happen, beyond moving itself.
#[derive(Default)]
pub(super) struct Out {
    pub shots: Vec<Shot>,
    /// Something to see, and how far round her the floor shook.
    pub fx: Vec<(&'static str, f32, f32)>,
    pub thump: Option<f32>,
    spawn: bool,
    pub sfx: Option<&'static str>,
}
impl Out {
    pub fn shot(&mut self, m: &Mon, a: f32, speed: f32, life: f32) {
        let up = if m.k().ai == Ai::Boss { 14.0 } else { 8.0 };
        let (vx, vy) = (a.cos() * speed, a.sin() * speed);
        self.shots.push(Shot { x: m.x, y: m.y - up, vx, vy, life, dmg: m.k().dmg, col: m.k().col.1 })
    }
    pub fn ring(&mut self, m: &Mon, n: usize, turn: f32, speed: f32, life: f32) {
        for j in 0..n {
            self.shot(m, (j as f32 + turn) / n as f32 * TAU, speed, life)
        }
    }
}

/// One step of a monster's mind; how fast it means to go. `d` is the way to the player. `free` says that there is room
/// for one more to attack.
fn think(m: &mut Mon, d: (f32, f32), wet: bool, free: bool, r: &mut Rng, out: &mut Out) -> (f32, f32) {
    let k = m.k();
    let dist = (d.0 * d.0 + d.1 * d.1).sqrt().max(0.1);
    let u = (d.0 / dist, d.1 / dist);
    let at = d.1.atan2(d.0);
    let s = k.speed;
    let done = m.t <= 0.0;
    let dash = |m: &mut Mon, v: f32, t: f32| {
        (m.vx, m.vy) = (u.0 * v, u.1 * v);
        m.go(STRIKE, t)
    };
    match k.ai {
        Ai::Hop => match m.state {
            ROAM if done && dist < 90.0 && free => {
                m.what = (k.id == "tideslime") as u8;
                m.go(WIND, 0.4)
            }
            ROAM if done => {
                // a small hop, nearer if it has seen you
                let a = if dist < 150.0 { at + (r.f() - 0.5) } else { r.f() * TAU };
                (m.vx, m.vy) = (a.cos() * 34.0, a.sin() * 34.0);
                m.what = 9;
                m.go(STRIKE, 0.35)
            }
            WIND if done => {
                // it jumps to where you are, and not further
                dash(m, (dist / 0.45).clamp(50.0, s * 1.7), 0.45);
                out.sfx = Some("hop")
            }
            STRIKE => {
                m.z = (m.part() * PI).sin() * if m.what == 9 { 5.0 } else { 13.0 };
                if done {
                    m.z = 0.0;
                    match m.what {
                        9 => m.go(ROAM, 0.25 + r.f() * 0.5),
                        1 => {
                            m.what = 0;
                            m.go(WIND, 0.18)
                        }
                        _ => {
                            if k.id == "magslime" {
                                out.ring(m, 5, r.f(), 58.0, 1.1)
                            }
                            m.go(REST, 0.6)
                        }
                    }
                } else {
                    return (m.vx, m.vy);
                }
            }
            REST if done => m.go(ROAM, 0.4 + r.f() * 0.7),
            _ => {}
        },
        Ai::Fly => {
            let hover = 14.0 + (m.anim * 5.0).sin() * 3.0;
            let round = |m: &mut Mon, near: f32| {
                let pull = if dist > near { 0.6 } else { -0.4 };
                let side = if m.kind.is_multiple_of(2) { 1.0 } else { -1.0 };
                let t = if dist > 170.0 {
                    (0.0, 0.0)
                } else {
                    ((-u.1 * side * 0.8 + u.0 * pull) * s, (u.0 * side * 0.8 + u.1 * pull) * s)
                };
                m.vx += (t.0 - m.vx) * 0.07;
                m.vy += (t.1 - m.vy) * 0.07;
                (m.vx, m.vy)
            };
            match m.state {
                ROAM => {
                    m.z = hover;
                    if done && dist < 110.0 && free {
                        m.what = (k.id == "ghostbat") as u8;
                        m.go(WIND, 0.5);
                        out.sfx = Some("screech")
                    }
                    return round(m, 60.0);
                }
                WIND => {
                    m.z = 14.0 + m.part() * 8.0;
                    if done {
                        dash(m, s * 2.7, 0.5)
                    }
                    return (-u.0 * 16.0, -u.1 * 16.0);
                }
                STRIKE => {
                    m.z = 22.0 - (m.part() * PI).sin() * 20.0;
                    if k.id == "cinderbat" && (m.t * 8.0) as i32 != ((m.t + 1.0 / 60.0) * 8.0) as i32 {
                        // it leaves fire behind it
                        out.shot(m, 0.0, 0.0, 1.1)
                    }
                    if done {
                        if m.what > 0 {
                            m.what -= 1;
                            m.go(WIND, 0.3)
                        } else {
                            m.go(REST, 0.8)
                        }
                    }
                    return (m.vx, m.vy);
                }
                _ => {
                    m.z = 6.0 + m.part() * 8.0;
                    if done {
                        m.go(ROAM, 0.8 + r.f())
                    }
                    m.vx *= 0.94;
                    m.vy *= 0.94;
                    return (m.vx * 0.5, m.vy * 0.5);
                }
            }
        }
        Ai::Ambush | Ai::Chase => match m.state {
            HID => {
                if dist < 32.0 {
                    m.go(ROAM, 0.35);
                    out.sfx = Some("rockbreak")
                }
            }
            ROAM => {
                m.z = if k.ai == Ai::Ambush { (m.anim * 9.0).sin().abs() * 3.0 } else { 0.0 };
                if dist > 170.0 {
                    if k.ai == Ai::Ambush {
                        m.z = 0.0;
                        m.go(HID, 1.0)
                    }
                    return (0.0, 0.0);
                }
                if done && dist < 48.0 && free {
                    m.z = 0.0;
                    m.what = (k.id == "bonelamp") as u8;
                    m.go(WIND, if k.ai == Ai::Ambush { 0.55 } else { 0.45 })
                } else if done && k.id == "bonelamp" && dist > 80.0 && r.chance(0.012) {
                    out.shot(m, at, 88.0, 2.2);
                    out.sfx = Some("shoot")
                } else if dist > 20.0 {
                    return (u.0 * s, u.1 * s);
                }
            }
            WIND => {
                if done {
                    dash(m, s * 3.1, if k.ai == Ai::Ambush { 0.42 } else { 0.32 });
                    out.sfx = Some("whoosh")
                }
                // it draws back before it comes
                return (-u.0 * 12.0, -u.1 * 12.0);
            }
            STRIKE => {
                if done {
                    if k.id == "deepclod" {
                        out.ring(m, 6, 0.0, 70.0, 0.8);
                        out.sfx = Some("rockbreak")
                    }
                    if m.what > 0 {
                        m.what -= 1;
                        m.go(WIND, 0.28)
                    } else {
                        m.go(REST, 0.85)
                    }
                }
                return (m.vx, m.vy);
            }
            _ if done => m.go(ROAM, 0.5 + r.f() * 0.6),
            _ => {}
        },
        Ai::Shoot => {
            if k.id != "sporeling" {
                m.z = 8.0 + (m.anim * 3.0).sin() * 3.0
            }
            match m.state {
                WIND => {
                    if done {
                        out.sfx = Some("shoot");
                        match k.id {
                            "jelly" => out.shot(m, at, 84.0, 2.4),
                            "sporeling" => (-1..=1).for_each(|j| out.shot(m, at + j as f32 * 0.38, 74.0, 2.2)),
                            _ => {
                                // a quick pair
                                out.shot(m, at, 118.0, 1.9);
                                if m.what == 0 {
                                    m.what = 1;
                                    m.go(WIND, 0.2);
                                    return (0.0, 0.0);
                                }
                            }
                        }
                        m.what = 0;
                        m.go(REST, 0.6)
                    }
                    return (0.0, 0.0);
                }
                REST => {
                    if done {
                        m.go(ROAM, 0.9 + r.f() * 0.9)
                    }
                    return (0.0, 0.0);
                }
                _ => {}
            }
            if done && dist < 150.0 && free {
                m.go(WIND, 0.55);
                out.sfx = Some("gather")
            } else if dist < 56.0 {
                return (-u.0 * s, -u.1 * s);
            } else if dist > 95.0 && dist < 180.0 {
                return (u.0 * s, u.1 * s);
            }
        }
        Ai::Shade => {
            m.z = 4.0 + (m.anim * 2.5).sin() * 2.0;
            match m.state {
                GONE if done => {
                    // beside you, or behind
                    let a = r.f() * TAU;
                    m.x += d.0 + a.cos() * 52.0;
                    m.y += d.1 + a.sin() * 44.0;
                    m.go(WIND, 0.6);
                    out.sfx = Some("gather")
                }
                ROAM if done && dist < 120.0 && free => m.go(GONE, 0.8),
                ROAM => return (u.0 * 22.0, u.1 * 22.0),
                WIND if done => {
                    dash(m, s * 2.6, 0.42);
                    out.sfx = Some("whoosh")
                }
                STRIKE => {
                    if done {
                        m.go(REST, 1.0)
                    }
                    return (m.vx, m.vy);
                }
                REST if done => m.go(ROAM, 0.7 + r.f() * 0.8),
                _ => {}
            }
        }
        Ai::Lurk => return sluice::lurk(m, d, wet, free, r, out),
        Ai::Roll => return sluice::roll(m, d, free, r, out),
        Ai::Boss if k.id == "eel" => return sluice::hunt(m, d, r, out),
        Ai::Boss if k.id == "unsaid" => return strzyga::hunt(m, d, r, out),
        Ai::Boss => {
            m.z = 6.0 + (m.anim * 2.0).sin() * 3.0;
            let rage = m.hp * 2 < m.max;
            match m.state {
                WIND => {
                    if !done {
                        return (0.0, 0.0);
                    }
                    match m.what {
                        // rings of light, with gaps to stand in
                        0 => {
                            out.sfx = Some("shoot");
                            out.ring(m, if rage { 14 } else { 10 }, r.f(), 62.0, 3.2);
                            if rage && r.chance(0.5) {
                                m.go(WIND, 0.45)
                            } else {
                                m.go(REST, 1.0)
                            }
                        }
                        // a fan at you
                        1 => {
                            out.sfx = Some("shoot");
                            let n = if rage { 3 } else { 2 };
                            (-n..=n).for_each(|j| out.shot(m, at + j as f32 * 0.2, 96.0, 2.4));
                            m.go(REST, 0.8)
                        }
                        2 | 3 => {
                            dash(m, 210.0, 0.6);
                            out.sfx = Some("whoosh")
                        }
                        _ => {
                            out.spawn = true;
                            m.go(REST, 1.4)
                        }
                    }
                }
                STRIKE => {
                    if done {
                        // when it is angry it comes a second time
                        if rage && m.what == 2 {
                            m.what = 3;
                            m.go(WIND, 0.4)
                        } else {
                            m.go(REST, 1.5)
                        }
                    }
                    return (m.vx, m.vy);
                }
                REST => {
                    if done {
                        m.go(ROAM, if rage { 0.5 } else { 1.0 })
                    }
                    return (0.0, 0.0);
                }
                _ => {
                    if done {
                        m.what = r.pick(&[0, 0, 1, 1, 2, 2, 4]);
                        m.go(WIND, if m.what == 2 { 0.8 } else { 0.7 });
                        out.sfx = Some("gather")
                    }
                    return (u.0 * 24.0, u.1 * 24.0);
                }
            }
        }
    }
    (0.0, 0.0)
}

impl World {
    /// Moves everything on this floor: what you have thrown, whoever is with you, and every monster. What they do to
    /// you is gathered up and dealt out at the end.
    pub(crate) fn tick_mine(&mut self, dt: f32) {
        if self.p.map != MapId::Mine {
            return;
        }
        self.tick_bolts(dt);
        self.tick_friend(dt);
        self.tick_drains(dt);
        let Some(mut mine) = self.mine.take() else { return };
        let (px, py, pz) = (self.p.x, self.p.y, self.p.z);
        let mut hits: Vec<(i32, (f32, f32))> = vec![];
        let (glass, hush) = (self.p.has_trick(Trick::Glass), self.p.has_trick(Trick::Hush));
        let mut pricked = vec![];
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
        // they take turns, more or less, so that there is always a way through
        let mut busy = mine.mons.iter().filter(|m| !m.dead && matches!(m.state, WIND | STRIKE) && m.what != 9).count();
        let room = 2 + (floor > 50) as usize;
        let spots: Vec<(f32, f32, bool)> =
            mine.mons.iter().map(|m| (m.x, m.y, m.there() && m.state != HID && m.k().ai != Ai::Boss)).collect();
        for (i, m) in mine.mons.iter_mut().enumerate() {
            m.flash = (m.flash - dt).max(0.0);
            if m.dead {
                continue;
            }
            let k = m.k();
            let fly = matches!(k.ai, Ai::Fly | Ai::Shade | Ai::Boss)
                || k.ai == Ai::Shoot && k.id != "sporeling"
                || k.ai == Ai::Lurk && matches!(m.state, STRIKE | REST);
            m.slow = (m.slow - dt).max(0.0);
            let own = if m.slow > 0.0 { dt * 0.5 } else { dt };
            m.anim += own;
            let (dx, dy) = (px - m.x, py - m.y);
            let mut mv = (0.0, 0.0);
            if m.reel > 0.0 {
                m.reel -= dt;
                m.z = (m.z - 60.0 * dt).max(if fly { 3.0 } else { 0.0 })
            } else {
                let was = m.state;
                m.t -= if hush && was == ROAM && k.ai != Ai::Boss { own * 0.6 } else { own };
                let mut out = Out::default();
                let wet = mine.map.at((m.x / TILE) as i32, (m.y / TILE) as i32) == G::Water;
                if wet && k.ai == Ai::Ambush {
                    // silt lies at the bottom, and comes back when the water goes
                    m.go(HID, 1.0);
                    m.flash = 0.0;
                    continue;
                }
                mv = think(m, (dx, dy), wet, busy < room, &mut self.rng, &mut out);
                busy += (m.state == WIND && was != WIND) as usize;
                for s in &mut out.shots {
                    s.dmg = k.bite(floor) * if k.id == "unsaid" { 7 } else { 10 } / 10
                }
                for (f, x, y) in out.fx.drain(..) {
                    self.ev.push(Ev::Fx(f, MapId::Mine, x, y))
                }
                if let Some(far) = out.thump {
                    // jump, or be somewhere else
                    self.ev.push(Ev::Shake(0.7));
                    if dx * dx + dy * dy < far * far && pz < 6.0 {
                        hits.push((k.bite(floor), (m.x, m.y)))
                    }
                }
                mine.shots.append(&mut out.shots);
                if out.spawn {
                    spawns.push((m.x, m.y))
                }
                if let Some(s) = out.sfx {
                    if (dx * dx + dy * dy) < 190.0 * 190.0 {
                        self.ev.push(Ev::Sfx(s))
                    }
                }
            }
            // they don't stand in one another
            if spots[i].2 && m.state != STRIKE {
                for (j, o) in spots.iter().enumerate() {
                    let (dx, dy) = (m.x - o.0, m.y - o.1);
                    let l = (dx * dx + dy * dy).sqrt();
                    if j != i && o.2 && l < 25.0 {
                        let (ux, uy) = if l < 0.5 { (if j < i { 1.0 } else { -1.0 }, 0.0) } else { (dx / l, dy / l) };
                        (mv.0, mv.1) = (mv.0 + ux * 45.0, mv.1 + uy * 45.0)
                    }
                }
            }
            let k_own = own / dt.max(1e-6);
            let (mx, my) = (mv.0 * k_own + m.kick.0, mv.1 * k_own + m.kick.1);
            let f = (-9.0 * dt).exp();
            m.kick = (m.kick.0 * f, m.kick.1 * f);
            let (nx, ny) = (m.x + mx * dt, m.y + my * dt);
            if fly {
                m.x = nx.clamp(20.0, mine.map.w as f32 * TILE - 20.0);
                m.y = ny.clamp(30.0, mine.map.h as f32 * TILE - 20.0);
            } else {
                let stop = |w: &World, x: f32, y: f32| {
                    if k.ai == Ai::Lurk {
                        mine.map.at((x / TILE) as i32, (y / TILE) as i32) != G::Water
                    } else {
                        block(w, &mine.map, x, y)
                    }
                };
                if !stop(self, nx, m.y) {
                    m.x = nx
                } else {
                    (m.vx, m.kick.0) = (-m.vx * 0.5, -m.kick.0 * 0.5)
                }
                if !stop(self, m.x, ny) {
                    m.y = ny
                } else {
                    (m.vy, m.kick.1) = (-m.vy * 0.5, -m.kick.1 * 0.5)
                }
            }
            let r = match k.ai {
                // her arms are as long as she is
                Ai::Boss if k.id == "unsaid" && m.state == STRIKE && m.what == strzyga::CLAWS => 32.0,
                Ai::Boss => 20.0,
                _ if m.state == STRIKE => 11.0,
                _ => 9.0,
            };
            let harm = m.reel <= 0.0
                && !matches!(m.state, REST | HID | GONE)
                && (k.id != "eel" || m.state == STRIKE && m.what == 0)
                && (k.ai != Ai::Lurk || m.state == STRIKE && m.what != 9)
                && (k.id != "unsaid" || m.state == STRIKE && m.what == strzyga::CLAWS);
            let high = m.z > 12.0 && k.ai != Ai::Boss;
            let (dx, dy) = (px - m.x, py - m.y);
            // hopping over a ground monster avoids the hit, and so does one passing over your head
            if harm && !high && dx * dx + dy * dy < r * r && (pz < 6.0 || fly) {
                if self.p.hurt <= 0.0 && self.p.safe <= 0.0 {
                    pricked.push(i)
                }
                hits.push((k.bite(floor), (m.x, m.y)))
            }
        }
        for s in &mut mine.shots {
            s.life -= dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            if mine.map.stops((s.x / TILE) as i32, (s.y / TILE) as i32) {
                s.life = 0.0
            }
            let clear = self.p.hurt > 0.0 || self.p.safe > 0.0 || pz >= 8.0;
            if (s.x - px).abs() < 7.0 && (s.y - (py - 9.0)).abs() < 10.0 && !clear {
                hits.push((if glass { (s.dmg + 1) / 2 } else { s.dmg }, (s.x, s.y)));
                s.life = 0.0;
            }
        }
        mine.shots.retain(|s| s.life > 0.0);
        let pricked: Vec<(f32, f32)> = pricked.into_iter().map(|i| (mine.mons[i].x, mine.mons[i].y)).collect();
        mine.mons.retain(|m| !m.dead || m.flash > 0.0);
        for (x, y) in spawns {
            if mine.mons.iter().filter(|m| !m.dead).count() < 4 {
                let mut r = self.rng;
                mine.mons.push(spawn(13, ((x / TILE) as i32, (y / TILE) as i32 + 1), 81, &mut r));
                self.rng.next();
            }
        }
        self.mine = Some(mine);
        for (d, f) in hits {
            self.hurt_player(d, f)
        }
        if self.p.has_trick(Trick::Thorns) {
            for (x, y) in pricked {
                let at = self.mine.as_ref().and_then(|m| m.mons.iter().position(|m| m.there() && (m.x, m.y) == (x, y)));
                if let Some(i) = at {
                    self.hurt_mon(i, 12 + self.p.level(S_COMBAT) as i32 * 7, false, (0.0, 0.0))
                }
            }
        }
        if self.p.has_trick(Trick::Mend) {
            self.p.health = (self.p.health + dt * 0.35).min(self.p.max_health)
        }
        if self.charm("root_knot") {
            self.p.health = (self.p.health + dt * 0.35).min(self.p.max_health)
        }
    }
}
