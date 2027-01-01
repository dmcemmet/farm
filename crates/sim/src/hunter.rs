//! Torsten Vey, who finds old things and stops them, and what was under the Mausoleum.
use crate::errand::{errand, Step};
use crate::map::*;
use crate::mine::{FloorKind, Mine, MONSTERS};
use crate::world::*;

pub const HUNTER: &str = "torsten";
pub const TALE: &str = "hunter";
/// Nowhere near the floors that anybody digs.
pub const UNDER: u32 = 101;
/// His fire in the Whisperwood, the mare, and where he sits.
pub const FIRE: (i32, i32) = (36, 29);
pub const MARE: (i32, i32) = (32, 27);
pub const CAMP: (i32, i32) = (35, 29);
/// By the hole in the floor, behind the wall with holes in it.
pub const STAIR: (i32, i32) = (4, 5);

/// What has gone quiet outside: by the door, by the broken walk, and by the water.
pub const SIGNS: [&str; 3] = [
    "There are forty snails on the wall beside the door. They've all turned round. Every one of them is going the other way.",
    "Somebody carved a woman on this column, with a hand behind her ear. The moss hasn't moved for a hundred years. But the hand's flat now, and it's over the ear.",
    "You drop a pebble into the pool. There are rings on the water, one inside another. There isn't any splash.",
];
const IDLE: [&str; 7] = [
    "Hm.",
    "Don't give her an apple. ...You've given her an apple.",
    "I don't sleep much. I kneel. People think that I'm praying. I'm generally thinking about soup.",
    "Somebody asked me to look at a monster in the mill pond. It was a boot. I charged half.",
    "A boy asked me how many I'd killed. I told him how many I hadn't had to. He was very disappointed.",
    "The woman at the inn gave me a hot bath. She took the water out afterwards and showed it to people.",
    "I've been chased out of better towns than this one. Nobody's ever brought me a pie before.",
];
const BACK: [&str; 4] = [
    "You're still standing like a farmer. Good.",
    "Everywhere else it's the season for ghosts. Here it's the season for jam.",
    "I'm only passing. I passed yesterday, as well.",
    "Sable's read me the new chapter. She's put the mare in it. She's put me in a footnote.",
];

/// Somebody who fights beside you.
#[derive(Clone, Debug)]
pub struct Friend {
    pub x: f32,
    pub y: f32,
    pub dir: Dir,
    pub walk: f32,
    pub moving: bool,
    /// Seconds until the next go at it, and what is left of this one.
    pub next: f32,
    pub swing: f32,
}

impl World {
    /// Which step of his story is in hand.
    pub fn hunter_leg(&self) -> Option<usize> {
        self.errands.get(TALE).map(|e| e.0 as usize)
    }
    fn camped(&self) -> bool {
        self.flag("hunter_here") || self.flag("hunter_done") && self.season() == 2 && (8..=14).contains(&self.dom())
    }
    fn stair_leg(&self) -> bool {
        self.hunter_leg().is_some_and(|k| k + 1 == errand(TALE).legs.len())
    }
    /// Where he is to be found, if he is here at all.
    pub fn guest(&self) -> Option<(MapId, (i32, i32), Dir)> {
        if !self.camped() {
            return None;
        }
        if self.stair_leg() && self.hour() >= 20.0 {
            return Some((MapId::Listening, STAIR, Dir::Down));
        }
        Some((MapId::Forest, CAMP, Dir::Right))
    }
    pub fn guest_near(&self, t: (i32, i32)) -> bool {
        self.guest().is_some_and(|(m, at, _)| m == self.p.map && (at.0 - t.0).abs() <= 1 && (at.1 - t.1).abs() <= 1)
    }
    /// His fire and his horse are only there when he is, and the signs only while somebody is looking for them.
    pub fn unseen(&self, kind: &str, var: u32) -> bool {
        match kind {
            "hunterfire" | "mare" => !self.camped(),
            "quietsign" => self.hunter_leg() != Some(2) || self.flag(&format!("sign{var}")),
            "briar" => self.flag("hush_open"),
            _ => false,
        }
    }
    pub(crate) fn camp_blocks(&self, m: MapId, t: (i32, i32)) -> bool {
        m == MapId::Forest && self.camped() && (t == FIRE || t.1 == MARE.1 && (MARE.0..MARE.0 + 2).contains(&t.0))
    }
    pub(crate) fn pitch_camp(&mut self) {
        for (x, y) in [FIRE, CAMP, MARE, (MARE.0 + 1, MARE.1)] {
            self.remove(MapId::Forest, x, y);
        }
    }
    pub(crate) fn meet_guest(&mut self) {
        let Some((m, ..)) = self.guest() else { return };
        if m == MapId::Listening {
            if !self.seen_events.contains("hunter_down") {
                return self.start_event("hunter_down");
            }
            return self.go_under();
        }
        if let Some(Step::Flag(f)) = self.hunter_leg().map(|k| &errand(TALE).legs[k].step) {
            if matches!(f.as_str(), "hunter_asked" | "hunter_named") {
                return self.start_event(if f == "hunter_asked" { "hunter_fire" } else { "hunter_name" });
            }
        }
        let v: &[&str] = if self.flag("hunter_done") { &BACK } else { &IDLE };
        let n = self.stat("hunter_said");
        self.count("hunter_said", 1);
        self.ev.push(Ev::Guest(HUNTER, v[n as usize % v.len()].into()))
    }
    pub(crate) fn read_sign(&mut self, k: u32) {
        if self.unseen("quietsign", k) {
            return;
        }
        self.flags.insert(format!("sign{k}"));
        self.count("signs_read", 1);
        self.sfx("page");
        self.ev.push(Ev::Note(SIGNS[k as usize % 3].into()))
    }
    /// The hardest that anything in the bag can hit.
    fn best_blade(&self) -> Option<i32> {
        let v = self.p.inv.iter().flatten().filter(|s| crate::arms::is_weapon(s.id.key()));
        v.map(|s| self.blade_damage(s.id.key())).max()
    }
    /// Down the forty-one steps.
    pub(crate) fn go_under(&mut self) {
        let Some(best) = self.best_blade() else {
            self.ev.push(Ev::Guest(
                HUNTER,
                "Your hands are empty. I'm good, but I'm not that good. Bring something with an edge on it.".into(),
            ));
            return;
        };
        let (map, start) = undercroft();
        let mut r = self.rng;
        let kind = MONSTERS.iter().position(|m| m.id == "unsaid").unwrap();
        let mut m = crate::mine::floors::spawn(kind, (15, 8), UNDER, &mut r);
        // as long a fight for a farmer with a plain sword as for one who has been to the bottom
        m.hp = (best * 20).clamp(480, 3200);
        m.max = m.hp;
        m.t = 2.0;
        self.drops.retain(|d| d.map != MapId::Mine);
        self.objs.insert(MapId::Mine, Default::default());
        self.mine = Some(Box::new(Mine {
            floor: UNDER,
            map,
            mons: vec![m],
            shots: vec![],
            bolts: vec![],
            count: 0,
            stop: 0.0,
            kind: FloorKind::Under,
            ladder: true,
            start,
            friend: Some(beside(start)),
        }));
        self.warp(MapId::Mine, start.0, start.1);
        self.warp_cool = 0.8;
        self.p.dir = Dir::Up;
        self.sfx("descend")
    }
    /// What the three things that he and Sable can make are worth.
    pub(crate) fn readied(&self, what: &str) -> bool {
        self.mine.as_ref().is_some_and(|m| m.kind == FloorKind::Under) && self.flag(what)
    }
    pub(crate) fn tick_friend(&mut self, dt: f32) {
        if self.readied("hunter_draught") {
            self.p.health = (self.p.health + 1.6 * dt).min(self.p.max_health)
        }
        let (px, py) = (self.p.x, self.p.y);
        let Some(mine) = &mut self.mine else { return };
        let Some(f) = &mut mine.friend else { return };
        let Some((i, m)) = mine.mons.iter().enumerate().find(|(_, m)| m.there() && m.k().id == "unsaid") else {
            f.moving = false;
            return;
        };
        let (bx, by) = (m.x, m.y);
        f.next -= dt;
        f.swing = (f.swing - dt).max(0.0);
        // across from you, out of the way until he sees his moment
        let (ax, ay) = (bx - px, by - py);
        let l = (ax * ax + ay * ay).sqrt().max(1.0);
        let far = if f.next < 0.6 || f.swing > 0.0 { 22.0 } else { 62.0 };
        let (gx, gy) = (bx + ax / l * far, by + ay / l * far * 0.8);
        let (dx, dy) = (gx - f.x, gy - f.y);
        let d = (dx * dx + dy * dy).sqrt();
        f.moving = d > 4.0 && f.swing <= 0.0;
        if f.moving {
            let v = if far < 30.0 { 130.0 } else { 80.0 } * dt;
            let (x, y) = (f.x + dx / d * v.min(d), f.y + dy / d * v.min(d));
            let open = |x: f32, y: f32| !mine.map.is_solid((x / TILE) as i32, (y / TILE) as i32);
            if open(x, f.y) {
                f.x = x
            }
            if open(f.x, y) {
                f.y = y
            }
            f.walk += v
        }
        let (dx, dy) = (bx - f.x, by - f.y);
        f.dir = match (dx.abs() > dy.abs(), dx > 0.0, dy > 0.0) {
            (true, true, _) => Dir::Right,
            (true, ..) => Dir::Left,
            (_, _, true) => Dir::Down,
            _ => Dir::Up,
        };
        if f.next <= 0.0 && dx * dx + dy * dy < 44.0 * 44.0 {
            (f.next, f.swing) = (3.4, 0.3);
            let hit = (m.max / 36).max(1).min(m.hp - 1);
            self.sfx("hit");
            self.ev.push(Ev::Fx("hit", MapId::Mine, bx, by - 14.0));
            // the last of it is yours
            if hit > 0 {
                self.hurt_mon(i, hit, false, (0.0, 0.0))
            }
        } else if f.next <= -2.0 {
            f.next = 1.0
        }
    }
}

pub(crate) fn beside(start: (i32, i32)) -> Friend {
    Friend {
        x: start.0 as f32 * TILE + 32.0,
        y: start.1 as f32 * TILE + 12.0,
        dir: Dir::Up,
        walk: 0.0,
        moving: false,
        next: 3.0,
        swing: 0.0,
    }
}

/// Under the Listener's seat: a round room, and every bowl that the Listeners filled themselves.
pub(crate) fn undercroft() -> (Map, (i32, i32)) {
    let mut m = Map::blank(MapId::Mine, 31, 22, G::CaveWall);
    m.biome = 3;
    m.style = "temple".into();
    for y in 4..19 {
        let in_by = ((y as f32 - 11.0).abs() * 0.42 - 0.6).max(0.0).powi(2) as i32;
        m.rect(4 + in_by, y, 23 - in_by * 2, 1, G::CaveFloor)
    }
    let start = (15, 17);
    m.rect(15, 19, 1, 1, G::CaveFloor);
    m.warps.push(Warp { x: 15, y: 19, to: MapId::Listening, tx: 5, ty: 6 });
    m.prop("mineexit", 15, 19, 1, 1, false);
    for (k, (x, y)) in [(8, 8), (22, 8), (8, 14), (22, 14)].into_iter().enumerate() {
        m.prop("column", x, y, 1, 1, true).var = (k == 3) as u32
    }
    for (k, (x, y)) in [(11, 5), (18, 5), (5, 11), (25, 11), (11, 16), (19, 16)].into_iter().enumerate() {
        m.prop("whisperbowl", x, y, 1, 1, true).var = 4 + k as u32
    }
    (m, start)
}
