//! Torsten Vey stays at the inn until spring. By day he walks the Whisperwood, or goes down the mine on business of his
//! own, and he'll come down with anybody who can pay him. Morwen has the room next to his: three hundred years behind, and
//! in a hurry to catch up.
use crate::data::*;
use crate::hunter::{beside, Friend, HUNTER};
use crate::map::*;
use crate::mine::*;
use crate::npc::{astar, step_along, Npc};
use crate::rng::Rng;
use crate::world::*;

/// His chair at the inn: the last one in the corner, with nobody behind it.
pub const CORNER: (MapId, i32, i32) = (MapId::Inn, 32, 14);
/// Hers, across the corner of the table from him.
pub const CHAIR: (MapId, i32, i32) = (MapId::Inn, 31, 13);
/// What the files call Morwen once she is herself again.
pub const WARD: &str = "morwen";
const HERS: (MapId, i32, i32) = (MapId::InnUp, 22, 9);
/// Where she spends a wet day, or one when nobody is free to go out with her.
const WARM: (MapId, i32, i32) = (MapId::Inn, 16, 5);
/// The things in the town that she goes to look at: where she stands, where he does, and what she makes of it.
pub const SIGHTS: [((i32, i32), (i32, i32), &str); 6] = [
    ((47, 40), (45, 41), "You put a letter in the mouth, and it goes to somebody else's house. And nobody on the way reads it? ...Not even the king?"),
    ((57, 19), (59, 19), "It's a horse with no horse. Percival showed me. He went all the way to the corner. [happy]He FELL OFF! And he got back on!"),
    ((51, 30), (53, 31), "We had one of these. It's the same handle! I've been holding it for a while. I think that it remembers."),
    ((58, 52), (60, 53), "It's water, and it's only for looking at. Anybody can look. I've been here for an hour, and nobody's sent me in."),
    ((66, 42), (68, 42), "'Wanted: six turnips.' In my day, when they put up a notice, it was somebody's head."),
    ((46, 55), (48, 56), "They go up so that they can come down. There isn't any other reason. I've asked. I've been up four times."),
];
/// What she has to say for herself, one after another.
const WOKE: [&str; 20] = [
    "Good morning! I've said it to nineteen people. Every one of them said it BACK.",
    "I've learned eleven new words today. 'Zip' is the best one. Zip!",
    "There's a switch on the wall, and when I push it, it's day. I did it forty times. Dot's put a piece of tape over it.",
    "Mr Vey says that I'm to ask him before I touch anything with a wire. I've asked him about everything with a wire.",
    "I dreamed that I was under the floor. And then I woke up, and I said so, out loud, to the whole passage. It was four in the morning. They were very kind about it.",
    "Nobody here knows who my father was. I thought that I'd mind. I slept like a log.",
    "You can have soup on a Tuesday. You can have it again on a Wednesday! There isn't a rule.",
    "I asked Dot who rules the land now. She said, 'Oh, some people in an office.' She didn't know their names. Isn't that WONDERFUL?",
    "These are called pockets. They're in everything. I've got a spoon in this one, and a snail in this one.",
    "I still find feathers. There was one in my tea. I've kept it. It was a good wing, whatever else it was.",
    "Somebody told me a secret yesterday. I said, 'Are you sure?' And then I told them one of mine. So we're even.",
    "They take your picture, and it doesn't take three weeks, and you needn't sit with a dog. I miss the dog.",
    "I can't do bread. I can't do buttons. I can speak to a bishop in four languages. Have you got a bishop?",
    "Mr Vey walks behind me, in case of horses. There aren't any horses. There's his horse. She likes me.",
    "I keep the window open at night. You can hear a dog, and the sea, and Gus. I don't want any of them to stop.",
    "I'm sorry about the cellar. I do remember it. It's like remembering being very hungry, a long time ago.",
    "How are you? ...No. I mean it. I've got all day. I've got ALL day!",
    "I've seen the map. Somebody's moved the border. Somebody's moved the SEA.",
    "A boy in the square called me 'missus'. I've been 'Your Royal Highness', and I've been 'AAAAGH', and I like 'missus' best.",
    "Mr Vey says that we'll go in the spring. I said, 'Where?' He said, 'Anywhere you like.' I had to go and lie down.",
];
const ROOM: (MapId, i32, i32) = (MapId::InnUp, 26, 9);
const BOARD: (MapId, i32, i32) = (MapId::Town, 68, 42);
const GATE: (MapId, i32, i32) = (MapId::Mountain, 31, 14);
/// Where he stops on his way round the wood.
pub const WOODS: [(i32, i32); 6] = [(41, 31), (36, 31), (21, 34), (32, 17), (46, 36), (28, 24)];

/// What he says when he isn't asked, one after another.
const STAY: [&str; 24] = [
    "There's a room here with a bed in it. I lay on it. I've been told that's the idea.",
    "I walked the wood last night. Nothing in it wanted to kill me. I didn't know what to do with my hands.",
    "She's asked me what a sandwich is for. I've eaten them for forty years. I didn't know what to say.",
    "The mare's in with Hollis's goats. She's teaching them to bite.",
    "I've guarded kings. They were less trouble. None of them ever wanted to see inside the toaster.",
    "People stop talking when I come in. Then they start again, about the weather. You've got a lot of weather here.",
    "Nobody's asked me to leave. I keep waiting for it. It's very tiring.",
    "There's a fox in your wood that isn't afraid of me. We've agreed not to mention it.",
    "The baker gave me a loaf, and then he ran. It was a good loaf.",
    "She told me how her day was. It took as long as the day.",
    "I don't mind them being afraid. It's when they're not that somebody gets hurt.",
    "Somebody's left a pair of socks outside my door. They fit. That's what worries me.",
    "I found a print by the pond. Three toes and a heel. It was a heron. I followed it all morning, to be sure.",
    "The old man on the mountain beats me at sitting. I've told him that I let him.",
    "Your mayor asks me every day if we're safe. I say yes. He writes it down.",
    "There's nothing in this wood older than that shrine. I said good morning to it. You should, too.",
    "A boy's asked me to teach him the sword. I showed him how to clean one. He hasn't been back.",
    "I had a bath on a Wednesday. Nobody had died. It felt like stealing.",
    "She isn't afraid of me. She's been worse than me. It's very restful.",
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
    /// Who has lately got out of his way, or said good morning to her.
    shy: Vec<(usize, f32)>,
}
impl Stay {
    fn at(to: (MapId, i32, i32)) -> Stay {
        let mut n = crate::npc::spawn_all().swap_remove(0);
        (n.map, n.x, n.y) = (to.0, to.1 as f32 * TILE + 8.0, to.2 as f32 * TILE + 13.0);
        Stay { n, to, shy: vec![] }
    }
}

/// In his chair.
pub fn seated(n: &Npc) -> bool {
    n.path.is_empty() && [CORNER, CHAIR].contains(&(n.map, n.tile().0, n.tile().1))
}

/// How much more of a beating monsters take when there are two of you, so that he is a help and no more than that.
pub const BRACED: f32 = 1.12;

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
    /// Pays Torsten for a day. False if you can't.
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
            // somebody has to go round with her
            m if m < 720.0 && self.out_today() => {
                let (_, (x, y), _) = SIGHTS[self.sight_of_day()];
                ((MapId::Town, x, y), false)
            }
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
    /// Dry enough to go and look at things.
    fn out_today(&self) -> bool {
        matches!(self.weather, Weather::Sun | Weather::Wind | Weather::Heat | Weather::Snow)
    }
    fn sight_of_day(&self) -> usize {
        (self.day as usize * 3 + ((self.min - 570.0).max(0.0) / 60.0) as usize) % SIGHTS.len()
    }
    /// The same for her.
    fn her_post(&self) -> ((MapId, i32, i32), bool) {
        let alone = self.hired() || self.hunts_today();
        match self.min {
            m if !(500.0..1430.0).contains(&m) => (HERS, true),
            m if m < 570.0 => (CHAIR, false),
            m if m < 720.0 && !alone && self.out_today() => {
                let ((x, y), ..) = SIGHTS[self.sight_of_day()];
                ((MapId::Town, x, y), false)
            }
            // the children look after her, of an afternoon
            m if (900.0..1050.0).contains(&m) && self.out_today() => {
                let ((x, y), ..) = SIGHTS[5];
                ((MapId::Town, x, y), false)
            }
            m if m < 1140.0 => (WARM, false),
            _ => (CHAIR, false),
        }
    }
    /// Her, if she can be seen.
    pub fn ward(&self) -> Option<&Npc> {
        let s = self.ward.as_ref().filter(|_| self.staying())?;
        let (to, gone) = self.her_post();
        (!(gone && s.n.path.is_empty() && s.to == to)).then_some(&s.n)
    }
    pub fn ward_near(&self, t: (i32, i32)) -> bool {
        self.ward().is_some_and(|n| n.map == self.p.map && (n.tile().0 - t.0).abs() <= 1 && (n.tile().1 - t.1).abs() <= 1)
    }
    /// One of them goes about the day.
    fn walk_lodger(&mut self, s: &mut Stay, to: (MapId, i32, i32), sits: Dir, dt: f32) {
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
        let near = if s.n.map == self.p.map { dx.hypot(dy) } else { 999.0 };
        if near < 30.0 {
            // waiting to hear what you want
            s.n.dir = Dir::of(dx, dy)
        } else {
            step_along(&mut s.n, 44.0 * dt)
        }
        if seated(&s.n) {
            s.n.dir = sits
        } else if s.n.path.is_empty() && near > 30.0 && SIGHTS.iter().any(|k| MapId::Town == s.n.map && k.0 == s.n.tile()) {
            // everything worth looking at is in front of her
            s.n.dir = Dir::Up
        }
        s.shy.retain_mut(|k| {
            k.1 -= dt;
            k.1 > 0.0
        })
    }
    /// Takes the two of them through their day.
    pub(crate) fn tick_lodger(&mut self, dt: f32) {
        if !self.staying() {
            (self.lodger, self.ward) = (None, None);
            return;
        }
        let (to, hers) = (self.post().0, self.her_post().0);
        let mut s = self.lodger.take().unwrap_or_else(|| Stay::at(to));
        self.walk_lodger(&mut s, to, Dir::Left, dt);
        if s.n.map == self.p.map && self.scene.is_none() {
            self.make_way(&mut s)
        }
        self.lodger = Some(s);
        let mut s = self.ward.take().unwrap_or_else(|| Stay::at(hers));
        self.walk_lodger(&mut s, hers, Dir::Down, dt);
        if s.n.map == self.p.map && self.scene.is_none() {
            self.greet(&mut s)
        }
        self.ward = Some(s)
    }
    /// Everybody has a good morning for her. They stop, and they turn round, and she says it back.
    fn greet(&mut self, s: &mut Stay) {
        for i in 0..self.npcs.len() {
            let n = &self.npcs[i];
            let (dx, dy) = (s.n.x - n.x, s.n.y - n.y);
            if n.map != s.n.map || dx * dx + dy * dy > 40.0 * 40.0 || s.shy.iter().any(|k| k.0 == i) {
                continue;
            }
            if self.npc_hidden(i) || self.asleep(i) || self.private(i) {
                continue;
            }
            let t = n.tile();
            let at = self.seat_at(n.map, t.0, t.1).is_some();
            s.shy.push((i, 60.0));
            self.ev.push(Ev::Emote(i, '♥'));
            if !at {
                let n = &mut self.npcs[i];
                n.dir = Dir::of(dx, dy);
                n.pause = n.pause.max(1.6)
            }
            if s.n.path.is_empty() && !seated(&s.n) {
                s.n.dir = Dir::of(-dx, -dy)
            }
        }
    }
    /// She has something to say, and she means to say it.
    pub(crate) fn meet_ward(&mut self) {
        let Some(n) = self.ward() else { return };
        let (map, t) = (n.map, n.tile());
        let days = (self.day + 1).saturating_sub(self.stat("hunter_stay_day"));
        for (k, d) in [1, 4, 9, 14, 22].into_iter().enumerate() {
            let id = format!("morwen_talk{}", k + 1);
            let evening = map == MapId::Inn && self.hour() >= 19.0;
            if evening && days >= d && !self.seen_events.contains(&id) && self.stat("morwen_talked") != self.day + 1 {
                self.stats.insert("morwen_talked".into(), self.day + 1);
                return self.start_event(&id);
            }
        }
        let here = SIGHTS.iter().position(|k| map == MapId::Town && k.0 == t);
        if let Some(k) = here.filter(|k| self.flags.insert(format!("morwen_saw{k}"))) {
            return self.ev.push(Ev::Guest(WARD, SIGHTS[k].2.into()));
        }
        let n = self.stat("morwen_said");
        self.count("morwen_said", 1);
        self.ev.push(Ev::Guest(WARD, WOKE[n as usize % WOKE.len()].into()))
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
        (self.lodger, self.ward) = (None, None);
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
    pub fn find_company(&mut self) {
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
            m.friend = Some(f);
            if part == Part::Hired {
                // two of you, and they know it; a floor that is come back to is as it was
                for o in &mut m.mons {
                    let max = (o.k().life(floor) as f32 * BRACED) as i32;
                    if o.max < max {
                        (o.hp, o.max) = (o.hp * max / o.max.max(1), max)
                    }
                }
            }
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
        // he draws when there is something near enough to be worth it
        f.out -= dt;
        if f.swing > 0.0 || mons.iter().any(|m| up(m) && d2((m.x, m.y), me) < 110.0 * 110.0) {
            f.out = crate::hunter::OUT
        }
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
                f.guard = 9.0;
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
