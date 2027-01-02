//! Torsten Vey, who finds old things and stops them, and what was under the Mausoleum.
use crate::errand::{errand, Step};
use crate::map::*;
use crate::mine::{strzyga, FloorKind, Mine, MONSTERS};
use crate::world::*;

/// What the files call him.
pub const HUNTER: &str = "torsten";
/// The job in `errands.txt` that his story hangs on.
pub const TALE: &str = "hunter";
/// Nowhere near the floors that anybody digs.
pub const UNDER: u32 = 101;
/// His fire in the Whisperwood, the mare, and where he sits.
pub const FIRE: (i32, i32) = (36, 29);
pub const MARE: (i32, i32) = (32, 27);
pub const CAMP: (i32, i32) = (35, 29);
/// By the hole in the floor, behind the wall with holes in it.
pub const STAIR: (i32, i32) = (4, 5);
/// The corner of the hole in the floor beside it, three squares by two, with the steps in it.
pub const HOLE: (i32, i32) = (1, 4);

/// The bowls in the cellar, where they filled them themselves.
pub const BOWLS: [(i32, i32); 6] = [(11, 5), (18, 5), (5, 11), (25, 11), (11, 16), (19, 16)];
/// The combat level he asks for, and how much harm a weapon has to do in a second: a gold sword in that hand, or as good.
pub const SEASONED: u32 = 6;
pub const KEEN: f32 = 115.0;
/// How much of a blow has to stop at what you are wearing: a set of silver, or as good.
pub const CLAD: i32 = 20;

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
    /// How long he keeps the silver sword in his hand, after the last thing worth drawing it for.
    pub out: f32,
    pub part: crate::stay::Part,
    /// How many he has finished off on this floor, and how many he means to.
    pub fell: u32,
    pub may: u32,
    /// Until he can get in the way of something again.
    pub guard: f32,
    pub path: Vec<(i32, i32)>,
    pub think: f32,
}

/// Seconds from the end of a fight until he puts his sword away.
pub const OUT: f32 = 2.0;

/// Two tiles of the square that turn up missing one morning.
pub const SQUARE_HOLE: (i32, i32) = (57, 54);

impl World {
    /// The silver sword is in his hand, and so it isn't on his back.
    pub fn sword_out(&self) -> bool {
        match &self.scene {
            Some(s) => s.duel.armed,
            None => self.mine.as_ref().and_then(|m| m.friend.as_ref()).is_some_and(|f| f.out > 0.0),
        }
    }
    /// Which step of his story is in hand.
    pub fn hunter_leg(&self) -> Option<usize> {
        self.errands.get(TALE).map(|e| e.0 as usize)
    }
    fn camped(&self) -> bool {
        self.flag("hunter_here")
            || !self.staying() && self.flag("hunter_done") && self.season() == 2 && (8..=14).contains(&self.dom())
    }
    fn stair_leg(&self) -> bool {
        self.hunter_leg().is_some_and(|k| k + 1 == errand(TALE).legs.len())
    }
    /// Where he is to be found, if he is here at all.
    pub fn guest(&self) -> Option<(MapId, (i32, i32), Dir)> {
        if let Some(n) = self.lodger() {
            return Some((n.map, n.tile(), n.dir));
        }
        if !self.camped() {
            return None;
        }
        if self.stair_leg() && self.hour() >= 20.0 {
            return Some((MapId::Listening, STAIR, Dir::Down));
        }
        Some((MapId::Forest, CAMP, Dir::Right))
    }
    /// Right where you are pointing, and not only next to it.
    pub(crate) fn guest_at(&self, t: (i32, i32)) -> bool {
        let Some(h) = self.guest().filter(|g| g.0 == self.p.map).map(|g| g.1) else { return false };
        let far = |a: (i32, i32)| (a.0 - t.0).pow(2) + (a.1 - t.1).pow(2);
        self.ward().is_none_or(|n| far(h) < far(n.tile())) && far(h) <= 2
    }
    pub fn guest_near(&self, t: (i32, i32)) -> bool {
        self.guest().is_some_and(|(m, at, _)| m == self.p.map && (at.0 - t.0).abs() <= 1 && (at.1 - t.1).abs() <= 1)
    }
    /// His fire and his horse are only there when he is, and the signs only while somebody is looking for them.
    pub fn unseen(&self, kind: &str, var: u32) -> bool {
        match kind {
            "hunterfire" | "mare" => !self.camped(),
            // the floor is whole until he has lifted it
            "stairdown" => {
                let now = self.scene.as_ref().is_some_and(|s| s.id == "hunter_down");
                !now && !self.seen_events.contains("hunter_down") && !self.flag("unsaid_done")
            }
            "quietsign" => self.hunter_leg() != Some(2) || self.flag(&format!("sign{var}")),
            "briar" => self.flag("hush_open"),
            "lastrack" => !self.flag("hill_found"),
            "squarehole" => !self.flag("hole_dug") || self.flag("hole_sign"),
            "holesign" => !self.flag("hole_sign"),
            _ => false,
        }
    }
    /// Things that are only there for part of a story, and get in the way while they are.
    pub(crate) fn camp_blocks(&self, m: MapId, t: (i32, i32)) -> bool {
        let in_hole = (HOLE.0..HOLE.0 + 3).contains(&t.0) && (HOLE.1..HOLE.1 + 2).contains(&t.1);
        if m == MapId::Listening && in_hole {
            return !self.unseen("stairdown", 0);
        }
        if m == MapId::Town && t.1 == SQUARE_HOLE.1 && (t.0 == SQUARE_HOLE.0 || t.0 == SQUARE_HOLE.0 + 1) {
            return !self.unseen("squarehole", 0) || t == SQUARE_HOLE && !self.unseen("holesign", 0);
        }
        m == MapId::Forest && self.camped() && (t == FIRE || t.1 == MARE.1 && (MARE.0..MARE.0 + 2).contains(&t.0))
    }
    pub(crate) fn pitch_camp(&mut self) {
        for (x, y) in [FIRE, CAMP, MARE, (MARE.0 + 1, MARE.1)] {
            self.remove(MapId::Forest, x, y);
        }
    }
    /// What talking to him does, which depends on how far his story has got.
    pub(crate) fn meet_guest(&mut self) {
        let Some((m, ..)) = self.guest() else { return };
        if self.staying() {
            return self.meet_lodger();
        }
        if m == MapId::Listening {
            if let Some(why) = self.not_yet() {
                return self.ev.push(Ev::Guest(HUNTER, why.into()));
            }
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
        if let Some(why) = self.not_yet().filter(|_| self.stair_leg()) {
            return self.ev.push(Ev::Guest(HUNTER, why.into()));
        }
        // whoever said no to his sword can think again, and so can anybody who was here before he thought of it
        if self.flag("unsaid_done") && !self.flag("silver_given") {
            return self.start_event("hunter_sword");
        }
        let v: &[&str] = if self.flag("hunter_done") { &BACK } else { &IDLE };
        let n = self.stat("hunter_said");
        self.count("hunter_said", 1);
        self.ev.push(Ev::Guest(HUNTER, v[n as usize % v.len()].into()))
    }
    /// Looks at one of the three things that are wrong outside the Mausoleum.
    pub(crate) fn read_sign(&mut self, k: u32) {
        if self.unseen("quietsign", k) {
            return;
        }
        self.flags.insert(format!("sign{k}"));
        self.count("signs_read", 1);
        self.sfx("page");
        self.ev.push(Ev::Note(SIGNS[k as usize % 3].into()))
    }
    /// The most that anything in the bag can do in a second.
    pub(crate) fn best_blade(&self) -> f32 {
        let v = self.p.inv.iter().flatten().filter(|s| crate::arms::is_weapon(s.id.key()));
        v.map(|s| self.blade_damage(s.id.key()) as f32 / crate::arms::blade(s.id.key()).map_or(crate::arms::PLAIN.dur, |b| b.dur))
            .fold(0.0, f32::max)
    }
    /// Why he won't take you down there yet.
    pub fn not_yet(&self) -> Option<&'static str> {
        let blade = self.best_blade();
        if blade <= 0.0 {
            Some("Your hands are empty. I'm good, but I'm not that good. Bring something with an edge on it.")
        } else if self.p.level(crate::data::S_COMBAT) < SEASONED {
            Some("No. I've seen how you hold that. She'd have your head off before you'd lifted it. Go down the mine until you've fought your way to combat level 6. I'll wait.")
        } else if blade < KEEN {
            Some("Your arm's good enough. That thing in your hand isn't. She's got skin like a boot. Get Greta to make you a gold sword, or find something that's as good.")
        } else if self.p.guard() < CLAD {
            Some("You can't go down there in a shirt. I've seen what's left of a shirt. Put on silver, head to foot, or something that's as good.")
        } else {
            None
        }
    }
    /// Down the forty-one steps.
    pub(crate) fn go_under(&mut self) {
        if let Some(why) = self.not_yet() {
            return self.ev.push(Ev::Guest(HUNTER, why.into()));
        }
        // she isn't all there before midnight; and then the night lasts for as long as it takes
        self.wait_until(1440.0);
        let (map, start) = undercroft();
        let mut r = self.rng;
        let kind = MONSTERS.iter().position(|m| m.id == "unsaid").unwrap();
        let mut m = crate::mine::floors::spawn(kind, (15, 8), UNDER, &mut r);
        // as long a fight for somebody with a gold sword as for one who has been to the bottom
        m.hp = ((self.best_blade() * 34.0) as i32).clamp(4000, 12000);
        m.max = m.hp;
        (m.t, m.len) = (strzyga::WAKE, strzyga::WAKE);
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
            spared: false,
        }));
        self.warp(MapId::Mine, start.0, start.1);
        self.warp_cool = 0.8;
        self.p.dir = Dir::Left;
        self.sfx("descend")
    }
    pub fn is_under(&self) -> bool {
        self.mine.as_ref().is_some_and(|m| m.kind == FloorKind::Under)
    }
    /// What the three things that he and Sable can make are worth.
    pub(crate) fn readied(&self, what: &str) -> bool {
        self.is_under() && self.flag(what)
    }
    /// Moves Torsten in the cellar, where he fights beside you. In the mine he is `tick_hand`'s.
    pub(crate) fn tick_friend(&mut self, dt: f32) {
        if self.readied("hunter_draught") {
            self.p.health = (self.p.health + 1.6 * dt).min(self.p.max_health)
        }
        if self.mine.as_ref().and_then(|m| m.friend.as_ref()).is_some_and(|f| f.part != crate::stay::Part::Under) {
            return self.tick_hand(dt);
        }
        let (px, py) = (self.p.x, self.p.y);
        let Some(mine) = &mut self.mine else { return };
        let Some(f) = &mut mine.friend else { return };
        let Some((i, m)) = mine.mons.iter().enumerate().find(|(_, m)| m.there() && m.k().id == "unsaid") else {
            f.moving = false;
            f.out -= dt;
            return;
        };
        f.out = OUT;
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
            let hit = (m.max / 130).max(1).min(m.hp - 1);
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

/// Torsten, a couple of steps from where you come in.
pub(crate) fn beside(start: (i32, i32)) -> Friend {
    Friend {
        x: start.0 as f32 * TILE + 32.0,
        y: start.1 as f32 * TILE + 12.0,
        dir: Dir::Left,
        walk: 0.0,
        moving: false,
        next: 3.0,
        swing: 0.0,
        out: 0.0,
        part: crate::stay::Part::Under,
        fell: 0,
        may: 0,
        guard: 0.0,
        path: vec![],
        think: 0.0,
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
    // the steps come down through the rock, in a corner of their own on the right
    let start = (24, 10);
    m.rect(26, 8, 4, 4, G::CaveFloor);
    for x in 27..29 {
        m.warps.push(Warp { x, y: 8, to: MapId::Listening, tx: 4, ty: 6 })
    }
    m.prop("stairup", 27, 8, 2, 1, false);
    for (k, (x, y)) in [(8, 8), (22, 8), (8, 14), (22, 14)].into_iter().enumerate() {
        m.prop("column", x, y, 1, 1, true).var = (k == 3) as u32
    }
    for (k, (x, y)) in BOWLS.into_iter().enumerate() {
        m.prop("whisperbowl", x, y, 1, 1, true).var = 4 + k as u32
    }
    (m, start)
}
