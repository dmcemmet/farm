//! Torsten Vey stays at the inn until spring. By day he walks the Whisperwood, or goes down the mine on business of his
//! own, and he'll come down with anybody who can pay him.
use crate::data::*;
use crate::hunter::{beside, Friend, HUNTER};
use crate::map::*;
use crate::mine::*;
use crate::npc::{astar, step_along, Npc};
use crate::rng::Rng;
use crate::world::*;

/// His chair at the inn: the last one in the corner, with nobody behind it.
pub const CORNER: (MapId, i32, i32) = (MapId::Inn, 32, 14);
const ROOM: (MapId, i32, i32) = (MapId::InnUp, 26, 9);
const BOARD: (MapId, i32, i32) = (MapId::Town, 68, 42);
const GATE: (MapId, i32, i32) = (MapId::Mountain, 31, 14);
/// Where he stops on his way round the wood.
pub const WOODS: [(i32, i32); 6] = [(41, 31), (36, 31), (21, 34), (32, 17), (46, 36), (28, 24)];

/// What he says when he isn't asked, one after another.
const STAY: [&str; 20] = [
    "There's a room here with a bed in it. I lay on it. I've been told that's the idea.",
    "I walked the wood last night. Nothing in it wanted to kill me. I didn't know what to do with my hands.",
    "The mare's in with Hollis's goats. She's teaching them to bite.",
    "People stop talking when I come in. Then they start again, about the weather. You've got a lot of weather here.",
    "Nobody's asked me to leave. I keep waiting for it. It's very tiring.",
    "There's a fox in your wood that isn't afraid of me. We've agreed not to mention it.",
    "The baker gave me a loaf, and then he ran. It was a good loaf.",
    "I don't mind them being afraid. It's when they're not that somebody gets hurt.",
    "Somebody's left a pair of socks outside my door. They fit. That's what worries me.",
    "I found a print by the pond. Three toes and a heel. It was a heron. I followed it all morning, to be sure.",
    "The old man on the mountain beats me at sitting. I've told him that I let him.",
    "Your mayor asks me every day if we're safe. I say yes. He writes it down.",
    "There's nothing in this wood older than that shrine. I said good morning to it. You should, too.",
    "A boy's asked me to teach him the sword. I showed him how to clean one. He hasn't been back.",
    "I had a bath on a Wednesday. Nobody had died. It felt like stealing.",
    "I've been a whole week without blood on my coat. The doctor asked me if I was ill.",
    "Your mine's odd. Most holes get worse as you go down. That one gets sadder.",
    "I don't sit with my back to a door. Here they've moved the table for me. Nobody said anything about it.",
    "They've stopped counting my swords. Now they count my dumplings.",
    "When the thaw comes I'll be off. I say it out loud every morning. The mare's not convinced.",
];
/// Met by chance, a long way down.
const MET: [&str; 6] = [
    "Oh, it's you. I thought that you walked too softly for a skeleton.",
    "I'm not following you. I was here first. Mind the left one.",
    "Somebody in the town paid me for three of these. I've done five. I don't like leaving things half finished.",
    "You've got one behind you. ...No, you haven't. But you looked. Good.",
    "I come down here to think. It's quieter than the inn, apart from the screaming.",
    "Take what they drop. I've only got the one pocket.",
];
/// Hired, with a minute to spare.
const PAID: [&str; 6] = [
    "I'll keep them busy. You hit them. That's what you're here for.",
    "I could do it all myself. Then you'd pay me, and learn nothing, and I'd feel bad. So.",
    "When one draws back, you've got a breath and a half. Use the breath. Keep the half.",
    "You drop your shoulder before you swing. They can't read. But I can.",
    "Don't count them. Count the ways out.",
    "You're better than you were on Monday. I don't know about Monday. It just sounds well.",
];

/// What a friend is doing down here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// Under the Mausoleum, with Morwen.
    Under,
    Hired,
    /// On business of his own.
    Met,
}

/// How he is getting about while he lives here.
#[derive(Clone)]
pub struct Stay {
    pub n: Npc,
    to: (MapId, i32, i32),
    /// Who has lately got out of his way.
    shy: Vec<(usize, f32)>,
}

/// In his chair.
pub fn seated(n: &Npc) -> bool {
    n.path.is_empty() && (n.map, n.tile().0, n.tile().1) == CORNER
}

impl World {
    pub fn staying(&self) -> bool {
        self.flag("hunter_stays")
    }
    pub fn hired(&self) -> bool {
        self.staying() && self.stat("hunter_hired") == self.day + 1
    }
    /// For a day. The deeper you have been, the worse the things he expects to meet.
    pub fn hire_price(&self) -> i64 {
        500 + 60 * self.deepest.min(100) as i64
    }
    pub(crate) fn hire(&mut self) -> bool {
        let g = self.hire_price();
        if self.p.gold < g {
            return false;
        }
        self.p.gold -= g;
        self.stats.insert("hunter_hired".into(), self.day + 1);
        self.sfx("coin");
        true
    }
    /// One day in three he has something to see to in the mine.
    fn hunts_today(&self) -> bool {
        Rng::mix(&[self.seed, self.day as u64, 91]).below(3) == 0
    }
    /// Where he means to be, and whether there is no seeing him once he's there.
    fn post(&self) -> ((MapId, i32, i32), bool) {
        let m = self.min;
        if self.hired() || m < 1050.0 && m >= 570.0 && self.hunts_today() {
            return (GATE, true);
        }
        match m {
            m if !(480.0..1470.0).contains(&m) => (ROOM, true),
            m if m < 570.0 => (CORNER, false),
            m if m < 1050.0 => {
                let (x, y) = WOODS[((m as usize - 570) / 50 + self.day as usize) % WOODS.len()];
                ((MapId::Forest, x, y), false)
            }
            m if m < 1140.0 => (BOARD, false),
            _ => (CORNER, false),
        }
    }
    /// Him, if he is staying and can be seen.
    pub fn lodger(&self) -> Option<&Npc> {
        let s = self.lodger.as_ref().filter(|_| self.staying())?;
        let (to, gone) = self.post();
        (!(gone && s.n.path.is_empty() && s.to == to)).then_some(&s.n)
    }
    pub(crate) fn tick_lodger(&mut self, dt: f32) {
        if !self.staying() {
            return self.lodger = None;
        }
        let (to, _) = self.post();
        let mut s = match self.lodger.take() {
            Some(s) => s,
            None => {
                let mut n = crate::npc::spawn_all().swap_remove(0);
                (n.map, n.x, n.y) = (to.0, to.1 as f32 * TILE + 8.0, to.2 as f32 * TILE + 13.0);
                Stay { n, to, shy: vec![] }
            }
        };
        if s.to != to {
            s.to = to;
            let t = s.n.tile();
            match self.find_path((s.n.map, t.0, t.1), to) {
                Some(p) => s.n.path = p,
                None => {
                    s.n.path.clear();
                    (s.n.map, s.n.x, s.n.y) = (to.0, to.1 as f32 * TILE + 8.0, to.2 as f32 * TILE + 13.0)
                }
            }
        }
        s.n.moving = false;
        let (dx, dy) = (self.p.x - s.n.x, self.p.y - s.n.y);
        let here = s.n.map == self.p.map;
        if here && dx * dx + dy * dy < 30.0 * 30.0 {
            // he waits to hear what you want
            s.n.dir = if seated(&s.n) { Dir::Left } else { Dir::of(dx, dy) }
        } else {
            step_along(&mut s.n, 44.0 * dt);
            if seated(&s.n) {
                s.n.dir = Dir::Left
            }
        }
        s.shy.retain_mut(|k| {
            k.1 -= dt;
            k.1 > 0.0
        });
        if here && self.scene.is_none() {
            self.make_way(&mut s)
        }
        self.lodger = Some(s)
    }
    /// Nobody minds him being here. All the same, they would rather he were over there.
    fn make_way(&mut self, s: &mut Stay) {
        for i in 0..self.npcs.len() {
            let n = &self.npcs[i];
            let (dx, dy) = (n.x - s.n.x, n.y - s.n.y);
            let calm =
                matches!(DATA.npcs[i].id.as_str(), "dot" | "alder" | "sable" | "gideon" | "poppy" | "pim" | "finn" | "greta");
            if calm || n.map != s.n.map || n.moving || dx * dx + dy * dy > 38.0 * 38.0 || s.shy.iter().any(|k| k.0 == i) {
                continue;
            }
            if self.npc_hidden(i) || self.asleep(i) || self.private(i) {
                continue;
            }
            s.shy.push((i, 25.0));
            self.ev.push(Ev::Emote(i, '!'));
            let (m, t) = (n.map, n.tile());
            let at = self.seat_at(m, t.0, t.1).is_some();
            let far = |p: &(i32, i32)| {
                let (x, y) = (p.0 as f32 * TILE + 8.0 - s.n.x, p.1 as f32 * TILE + 13.0 - s.n.y);
                x * x + y * y
            };
            let to = [(2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (-1, 1), (1, -1), (-1, -1)]
                .iter()
                .map(|d| (t.0 + d.0, t.1 + d.1))
                .filter(|p| !self.tile_blocked(m, p.0, p.1, false) && static_map(m).warp_at(p.0, p.1).is_none())
                .filter(|p| !self.npcs.iter().any(|o| o.map == m && o.tile() == *p))
                .max_by(|a, b| far(a).total_cmp(&far(b)))
                .filter(|p| !at && self.npcs[i].path.is_empty() && far(p) > dx * dx + dy * dy);
            let way =
                to.and_then(|to| astar(static_map(m), &|x, y| self.tile_blocked(m, x, y, false), t, to)).filter(|p| p.len() < 5);
            let n = &mut self.npcs[i];
            match way {
                Some(p) => {
                    n.path = p.into_iter().skip(1).map(|p| (m, p.0, p.1)).collect();
                    n.stroll = 1
                }
                None => {
                    n.dir = Dir::of(-dx, -dy);
                    n.pause = 1.2
                }
            }
        }
    }
    /// Spoken to while he lives here.
    pub(crate) fn meet_lodger(&mut self) {
        let evening = self.p.map == MapId::Inn && self.hour() >= 19.0;
        if self.p.map == MapId::Inn && self.flag("unsaid_done") && !self.flag("silver_given") {
            return self.start_event("hunter_sword");
        }
        let days = (self.day + 1).saturating_sub(self.stat("hunter_stay_day"));
        for (k, d) in [2, 7, 16, 28].into_iter().enumerate() {
            let id = format!("hunter_talk{}", k + 1);
            if evening && days >= d && !self.seen_events.contains(&id) && self.stat("hunter_talked") != self.day + 1 {
                self.stats.insert("hunter_talked".into(), self.day + 1);
                return self.start_event(&id);
            }
        }
        if self.hired() {
            return self.ev.push(Ev::Guest(HUNTER, "I'm coming. I walk slowly until there's a reason not to.".into()));
        }
        self.count("hunter_said", 1);
        self.start_event("hunter_hire")
    }
    /// What he has on his mind just now.
    pub(crate) fn remark(&self) -> &'static str {
        STAY[self.stat("hunter_said") as usize % STAY.len()]
    }
    /// Every night: once the winter's over, he packs.
    pub(crate) fn hunter_night(&mut self) {
        self.lodger = None;
        if !self.staying() || self.season() != 0 || self.year() <= self.stat("hunter_stay_year") {
            return;
        }
        if self.seen_events.contains("hunter_goes") {
            // he said it all once before
            self.flags.remove("hunter_stays");
            self.flags.insert("hunter_done".into());
        } else {
            self.flags.insert("hunter_packs".into());
        }
    }

    /// Whether he happens to be on this floor today.
    pub fn met_on(&self, floor: u32, kind: FloorKind) -> bool {
        self.staying()
            && !self.hired()
            && kind == FloorKind::Normal
            && floor > 5
            && (570.0..1050.0).contains(&self.min)
            && self.hunts_today()
            && Rng::mix(&[self.seed, self.day as u64, floor as u64, 92]).chance(0.3)
    }
    /// The floor is ready: is there anybody on it besides you?
    pub(crate) fn find_company(&mut self) {
        let Some(m) = &self.mine else { return };
        let (floor, kind, start) = (m.floor, m.kind, m.start);
        let part = match kind {
            FloorKind::Under => return,
            FloorKind::Boss if self.hired() => {
                return self.toast("Torsten stays on the stairs. 'This one's yours. It always was.'");
            }
            _ if self.hired() => Part::Hired,
            _ if self.met_on(floor, kind) => Part::Met,
            _ => return,
        };
        // at your side, or in the thick of it
        let me = self.p.tile();
        let from = match part {
            Part::Met => m
                .mons
                .iter()
                .filter(|m| !m.dead)
                .map(|m| tile_at(m.x, m.y))
                .max_by_key(|t| (t.0 - start.0).abs() + (t.1 - start.1).abs())
                .unwrap_or(me),
            _ => me,
        };
        let spots = (-3..=3).flat_map(|y| (-3..=3).map(move |x| (from.0 + x, from.1 + y))).filter(|t| *t != from && *t != me);
        let free = spots.filter(|t| !self.tile_blocked(MapId::Mine, t.0, t.1, false));
        let Some(at) = free.min_by_key(|t| (t.0 - from.0).abs() + (t.1 - from.1).abs()) else { return };
        let all = m.mons.iter().filter(|m| !m.dead).count() as u32;
        let f = Friend {
            x: at.0 as f32 * TILE + 8.0,
            y: at.1 as f32 * TILE + 12.0,
            part,
            // there is always more left for you than he takes
            may: if part == Part::Met { all.div_ceil(3) } else { all / 3 },
            next: 0.8,
            ..beside(start)
        };
        if let Some(m) = &mut self.mine {
            m.friend = Some(f)
        }
        if part == Part::Met {
            self.toast("Somebody's fighting down here.");
            self.count("hunter_met", 1)
        }
    }
    /// Close enough to talk to down here, with nothing else going on.
    pub fn friend_near(&self, t: (i32, i32)) -> bool {
        let Some(m) = self.mine.as_ref().filter(|_| self.p.map == MapId::Mine) else { return false };
        let close = |x: f32, y: f32| (x - self.p.x).powi(2) + (y - self.p.y).powi(2);
        m.friend.as_ref().is_some_and(|f| {
            let at = tile_at(f.x, f.y);
            f.part != Part::Under && (at.0 - t.0).abs() <= 1 && (at.1 - t.1).abs() <= 1
        }) && !m.mons.iter().any(|m| m.there() && m.state != HID && close(m.x, m.y) < 90.0 * 90.0)
    }
    pub(crate) fn meet_friend(&mut self) {
        let Some(f) = self.mine.as_ref().and_then(|m| m.friend.as_ref()) else { return };
        let v = if f.part == Part::Met { MET } else { PAID };
        let n = self.stat("hunter_below");
        self.count("hunter_below", 1);
        self.ev.push(Ev::Guest(HUNTER, v[n as usize % v.len()].into()))
    }

    /// He picks the one you haven't got to yet, wears it down and leaves you the end of it, unless it is his turn. And he
    /// gets in the way of whatever is about to hit you.
    pub(crate) fn tick_hand(&mut self, dt: f32) {
        let Some(mut f) = self.mine.as_mut().and_then(|m| m.friend.take()) else { return };
        let (px, py) = (self.p.x, self.p.y);
        f.next -= dt;
        f.guard -= dt;
        f.think -= dt;
        f.swing = (f.swing - dt).max(0.0);
        let d2 = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2);
        let me = (f.x, f.y);
        let mons = &self.mine.as_ref().unwrap().mons;
        let up = |m: &Mon| m.there() && m.state != HID && m.k().ai != Ai::Boss;
        let live = mons.iter().filter(|m| !m.dead).count();
        // the last one standing is yours, and so is anything he has had his share of
        let mine_to_take = f.fell < f.may && live > 1;
        let low = |m: &Mon| m.hp * 10 <= m.max * 3;
        // something is about to land on you
        let danger = (0..mons.len())
            .filter(|i| up(&mons[*i]) && mons[*i].state == WIND && d2((mons[*i].x, mons[*i].y), (px, py)) < 56.0 * 56.0)
            .find(|i| f.guard <= 0.0 && f.part == Part::Hired && d2((mons[*i].x, mons[*i].y), me) < 130.0 * 130.0);
        let yours = (0..mons.len())
            .filter(|i| up(&mons[*i]))
            .min_by(|a, b| d2((mons[*a].x, mons[*a].y), (px, py)).total_cmp(&d2((mons[*b].x, mons[*b].y), (px, py))))
            .filter(|i| d2((mons[*i].x, mons[*i].y), (px, py)) < 60.0 * 60.0);
        let reach = if f.part == Part::Hired { 170.0 } else { 260.0 };
        let of = if f.part == Part::Hired { (px, py) } else { me };
        let pick = danger.or_else(|| {
            (0..mons.len())
                .filter(|i| up(&mons[*i]) && d2((mons[*i].x, mons[*i].y), of) < reach * reach)
                .filter(|i| mine_to_take || !low(&mons[*i]))
                .min_by(|a, b| {
                    let far = |i: usize| d2((mons[i].x, mons[i].y), me) + if yours == Some(i) { 1e6 } else { 0.0 };
                    far(*a).total_cmp(&far(*b))
                })
        });
        let (goal, pace) = match pick {
            Some(i) => {
                let m = &mons[i];
                // in for the blow and out again, and never between you and it
                let (ax, ay) = (m.x - px, m.y - py);
                let l = (ax * ax + ay * ay).sqrt().max(1.0);
                let far = m.girth() + if danger.is_some() || f.next < 0.5 || f.swing > 0.0 { 12.0 } else { 34.0 };
                ((m.x + ax / l * far, m.y + ay / l * far * 0.8), if danger.is_some() { 260.0 } else { 105.0 })
            }
            None if f.part == Part::Hired => {
                let l = d2(me, (px, py)).sqrt();
                if l < 40.0 {
                    (me, 0.0)
                } else {
                    ((px, py), if l > 110.0 { 150.0 } else { 90.0 })
                }
            }
            None => (me, 0.0),
        };
        self.friend_goes(&mut f, goal, pace * dt);
        let Some(i) = pick else {
            if let Some(m) = &mut self.mine {
                m.friend = Some(f)
            }
            return;
        };
        let m = &self.mine.as_ref().unwrap().mons[i];
        let (dx, dy, close) = (m.x - f.x, m.y - f.y, m.girth() + 24.0);
        f.dir = Dir::of(dx, dy);
        if dx * dx + dy * dy < close * close && (danger.is_some() || f.next <= 0.0) {
            (f.next, f.swing) = (1.5, 0.3);
            let (x, y) = (m.x, m.y - 10.0);
            let keep = if mine_to_take { 0 } else { m.max * 3 / 10 };
            let hit = (m.max / 7).max(1).min(m.hp - keep);
            self.sfx(if danger.is_some() { "clink" } else { "hit" });
            self.ev.push(Ev::Fx("hit", MapId::Mine, x, y));
            if danger.is_some() {
                // turned aside
                f.guard = 6.0;
                let m = &mut self.mine.as_mut().unwrap().mons[i];
                (m.state, m.t, m.reel) = (REST, 0.9, 0.9)
            }
            if hit > 0 {
                let l = (dx * dx + dy * dy).sqrt().max(1.0);
                self.hurt_mon(i, hit, false, (dx / l, dy / l));
                if self.mine.as_ref().is_some_and(|m| m.mons.get(i).is_none_or(|m| m.dead)) {
                    f.fell += 1
                }
            }
        }
        if let Some(m) = &mut self.mine {
            m.friend = Some(f)
        }
    }
    /// A step towards there, round whatever is in the way.
    fn friend_goes(&self, f: &mut Friend, to: (f32, f32), step: f32) {
        let shut = |x: f32, y: f32| {
            let t = tile_at(x, y - 2.0);
            self.tile_blocked(MapId::Mine, t.0, t.1, false)
        };
        let clear = |to: (f32, f32)| {
            let (dx, dy) = (to.0 - f.x, to.1 - f.y);
            let n = (dx.abs().max(dy.abs()) / 6.0).ceil().max(1.0);
            (1..=n as i32).all(|k| !shut(f.x + dx * k as f32 / n, f.y + dy * k as f32 / n))
        };
        let mut to = to;
        if step > 0.0 && !clear(to) {
            if f.think <= 0.0 || f.path.is_empty() {
                f.think = 0.5;
                let (a, mut b) = (tile_at(f.x, f.y - 2.0), tile_at(to.0, to.1 - 2.0));
                if self.tile_blocked(MapId::Mine, b.0, b.1, false) {
                    // as near as there is room
                    let all = (-2..=2).flat_map(|y| (-2..=2).map(move |x| (b.0 + x, b.1 + y)));
                    let free = all.filter(|t| !self.tile_blocked(MapId::Mine, t.0, t.1, false));
                    b = free.min_by_key(|t| (t.0 - b.0).abs() + (t.1 - b.1).abs()).unwrap_or(a)
                }
                let map = self.map(MapId::Mine);
                let way = astar(map, &|x, y| self.tile_blocked(MapId::Mine, x, y, false), a, b).unwrap_or_default();
                f.path = way.into_iter().filter(|t| *t != a).collect()
            }
            let Some(t) = f.path.first().copied() else { return f.moving = false };
            to = (t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 12.0);
            if (to.0 - f.x).abs() + (to.1 - f.y).abs() < 3.0 {
                f.path.remove(0);
            }
        } else {
            f.path.clear()
        }
        let (dx, dy) = (to.0 - f.x, to.1 - f.y);
        let d = (dx * dx + dy * dy).sqrt();
        f.moving = step > 0.0 && d > 2.0;
        if f.moving {
            let v = step.min(d);
            f.x += dx / d * v;
            f.y += dy / d * v;
            f.walk += v;
            f.dir = Dir::of(dx, dy)
        }
    }
}
