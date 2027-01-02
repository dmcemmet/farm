//! Small jobs the neighbours pin up, each one growing out of somebody's own story. `data/errands.txt`.
//!
//! A card stays up for two days. One that nobody takes goes up again later; a job in hand waits until it is done. Nothing is ever lost.
use crate::data::*;
use crate::map::*;
use crate::orders::{REST, UP};
use crate::tale::*;
use crate::world::*;
use std::sync::LazyLock;

/// What one leg of a job asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// So many of a thing, to somebody.
    Bring(ItemId, u32, usize),
    Talk(usize),
    /// Get to a place, `map.spot`.
    Go(String),
    /// A number in `World::stats` has to go up by this much from where it was when the leg began.
    Count(String, u32),
    /// Something that a scene sees to.
    Flag(String),
}
/// One part of a job, with what the journal says and what is said when it's done.
pub struct Leg {
    pub step: Step,
    pub journal: String,
    pub beats: Vec<Beat>,
}
/// A neighbour's job from `errands.txt`.
pub struct Errand {
    pub id: String,
    pub giver: usize,
    /// Which of `BOARDS` it is pinned to, or `-` if a scene hands it out.
    pub board: String,
    /// What has to have happened before it goes up.
    pub needs: Vec<String>,
    pub title: String,
    pub notice: String,
    pub reward: Vec<(String, u32)>,
    pub legs: Vec<Leg>,
}

/// The notice boards: what the files call them, and their headings.
pub const BOARDS: [(&str, &str); 4] = [
    ("town", "Town Notices"),
    ("harbour", "Harbour Notices"),
    ("inn", "Pinned Up at the Inn"),
    ("mine", "Notices at the Mine Gate"),
];
/// Cards on one board at a time.
pub const PINS: usize = 3;

/// Every job in `errands.txt`, in the order of the file.
pub static ERRANDS: LazyLock<Vec<Errand>> = LazyLock::new(|| {
    let mut v: Vec<Errand> = vec![];
    let who = |n: &str| npc_ix(n).unwrap_or_else(|| panic!("errands: nobody called {n}"));
    let many = |s: &str| {
        let (a, b) = s.split_once(':').unwrap_or((s, "1"));
        (a.to_string(), b.parse::<u32>().unwrap_or_else(|_| panic!("errands: {s}")))
    };
    for l in crate::data::script(include_str!("../data/errands.txt")) {
        if let Some(h) = l.strip_prefix('[') {
            let (id, rest) = h.split_once("] ").unwrap();
            let p: Vec<&str> = rest.split(" | ").collect();
            let (g, b) = p[0].split_once(' ').unwrap();
            assert!(b == "-" || BOARDS.iter().any(|x| x.0 == b), "errands: no board {b}");
            v.push(Errand {
                id: id.into(),
                giver: who(g),
                board: b.into(),
                needs: p[1].split_whitespace().map(|s| s.into()).collect(),
                title: p[2].into(),
                notice: String::new(),
                reward: p[3].split(',').map(many).collect(),
                legs: vec![],
            });
            continue;
        }
        let e = v.last_mut().unwrap();
        if let Some(t) = l.strip_prefix("notice: ") {
            e.notice = t.into()
        } else if let Some(t) = l.strip_prefix("> ") {
            let (a, journal) = t.split_once(" :: ").unwrap_or_else(|| panic!("errands: {l}"));
            let w: Vec<&str> = a.split_whitespace().collect();
            let step = match w[0] {
                "bring" => {
                    let (i, n) = many(w[1]);
                    Step::Bring(it(&i), n, who(w[2]))
                }
                "talk" => Step::Talk(who(w[1])),
                "go" => {
                    assert!(resolve_spot(w[1]).is_some(), "errands: {l}");
                    Step::Go(w[1].into())
                }
                "count" => Step::Count(w[1].into(), w[2].parse().unwrap()),
                "flag" => Step::Flag(w[1].into()),
                x => panic!("errands: unknown step {x}"),
            };
            e.legs.push(Leg { step, journal: journal.into(), beats: vec![] });
        } else {
            assert!(l.starts_with("- ") || l.starts_with("* "), "errands: {l}");
            e.legs.last_mut().unwrap().beats.extend(said(l));
        }
    }
    v
});
pub fn errand(id: &str) -> &'static Errand {
    ERRANDS.iter().find(|e| e.id == id).unwrap_or_else(|| panic!("errand {id}"))
}

impl Errand {
    /// Who this step is with.
    pub fn with(&self, k: usize) -> Option<usize> {
        match self.legs.get(k)?.step {
            Step::Bring(_, _, n) | Step::Talk(n) => Some(n),
            Step::Count(..) => Some(self.giver),
            Step::Go(_) | Step::Flag(_) => None,
        }
    }
}

impl World {
    pub fn errand_done(&self, id: &str) -> bool {
        self.quests_done.contains(&format!("errand_{id}"))
    }
    /// Could this card be on its board today?
    pub fn errand_open(&self, e: &Errand) -> bool {
        !self.errand_done(&e.id)
            && !self.errands.contains_key(&e.id)
            && (0..e.legs.len()).filter_map(|k| e.with(k)).chain([e.giver]).all(|i| !self.npc_hidden(i))
            && e.needs.iter().all(|n| match n.split_once(':') {
                Some(("ch", k)) => self.tales_heard(e.giver) >= k.parse().unwrap(),
                Some(("day", d)) => self.day >= d.parse().unwrap(),
                _ => self.tag(None, n),
            })
    }
    /// What is pinned to a board today.
    pub fn pinned(&self, board: &str) -> Vec<&'static Errand> {
        ERRANDS.iter().filter(|e| e.board == board && self.up(e) && self.errand_open(e)).collect()
    }
    fn up(&self, e: &Errand) -> bool {
        self.pins.get(&e.id).is_some_and(|d| d + UP > self.day)
    }
    /// Is this the last day that a notice can be taken?
    pub fn last_day(&self, e: &Errand) -> bool {
        self.pins.get(&e.id).is_some_and(|d| d + UP == self.day + 1)
    }
    /// Every morning: fill the gaps on each board, first with what has never been up, then with what has been down the longest.
    pub fn pin_notices(&mut self) {
        for (board, _) in BOARDS {
            let room = PINS.saturating_sub(self.pinned(board).len());
            let mut v: Vec<(u32, &Errand)> = ERRANDS
                .iter()
                .filter(|e| e.board == board && !self.up(e) && self.errand_open(e))
                .map(|e| (self.pins.get(&e.id).map_or(0, |d| d + 1), e))
                .filter(|(d, _)| *d == 0 || d - 1 + UP + REST <= self.day)
                .collect();
            v.sort_by_key(|x| x.0);
            for (_, e) in v.into_iter().take(room) {
                self.pins.insert(e.id.clone(), self.day);
            }
        }
    }
    /// The board the player is standing at.
    pub fn board_here(&self) -> &'static str {
        match self.p.map {
            MapId::Inn => "inn",
            MapId::Mountain => "mine",
            MapId::Town if self.p.tile().0 > 76 => "harbour",
            _ => "town",
        }
    }
    /// Takes a card down off its board. False if it isn't to be had just now.
    pub fn take_errand(&mut self, id: &str) -> bool {
        if !self.errand_open(errand(id)) {
            return false;
        }
        self.begin_leg(id, 0);
        self.toast(format!("Taken down: {}", errand(id).title));
        self.sfx("quest");
        true
    }
    /// A job that comes out of a scene, and isn't pinned up anywhere.
    pub(crate) fn hand_errand(&mut self, id: &str) {
        if !self.errands.contains_key(id) && !self.errand_done(id) {
            self.begin_leg(id, 0);
            self.toast(errand(id).legs[0].journal.clone());
            self.sfx("quest")
        }
    }
    fn begin_leg(&mut self, id: &str, k: usize) {
        let base = match &errand(id).legs[k].step {
            Step::Count(s, _) => self.stat(s),
            _ => 0,
        };
        self.errands.insert(id.into(), (k as u32, base));
    }
    /// How far along the step in hand is.
    pub fn leg_progress(&self, id: &str) -> (u32, u32) {
        let Some(&(k, base)) = self.errands.get(id) else { return (0, 1) };
        match &errand(id).legs[k as usize].step {
            Step::Bring(i, n, _) => (self.p.count(*i).min(*n), *n),
            Step::Count(s, n) => (self.stat(s).saturating_sub(base).min(*n), *n),
            _ => (0, 1),
        }
    }
    /// A job that this neighbour is waiting to hear about, and that is ready to be told.
    pub fn errand_with(&self, i: usize) -> Option<&str> {
        self.errands
            .iter()
            .find(|(id, v)| {
                let e = errand(id);
                e.with(v.0 as usize) == Some(i)
                    && match e.legs[v.0 as usize].step {
                        Step::Talk(_) => true,
                        _ => {
                            let (h, n) = self.leg_progress(id);
                            h >= n
                        }
                    }
            })
            .map(|x| x.0.as_str())
    }
    /// Opens the conversation that belongs to the leg you are on.
    pub(crate) fn start_leg_chat(&mut self, id: &str) {
        let (e, k) = (errand(id), self.errands[id].0 as usize);
        self.chat = Some(Chat {
            npc: e.with(k).unwrap_or(e.giver),
            tale: None,
            errand: Some(id.into()),
            beats: e.legs[k].beats.clone().into(),
            line: None,
            replies: vec![],
        });
        self.chat_on();
    }
    /// The step has been told to the end.
    pub(crate) fn finish_leg(&mut self, id: &str) {
        let (e, Some(&(k, _))) = (errand(id), self.errands.get(id)) else { return };
        if let Step::Bring(i, n, _) = e.legs[k as usize].step {
            self.p.take(i, n);
        }
        // Emeric hands over the wheel, and Greta the key
        match (id, k) {
            ("sluice_way", 1) => self.give(Stack::new(it("sluice_wheel"), 1)),
            // Nettie has mended it
            ("net", 3) => self.give(Stack::new(it("net"), 1)),
            ("sluice_way", 2) => _ = self.flags.insert("sluice_open".into()),
            _ => {}
        }
        if let Some(i) = e.with(k as usize) {
            self.add_points(i, 15);
            self.npcs[i].met = true
        }
        if k as usize + 1 < e.legs.len() {
            self.begin_leg(id, k as usize + 1);
            self.toast(e.legs[k as usize + 1].journal.clone());
            return self.sfx("quest");
        }
        self.errands.remove(id);
        self.quests_done.insert(format!("errand_{id}"));
        self.flags.insert(format!("did_{id}"));
        self.add_points(e.giver, 40);
        self.add_renown(15);
        self.count("errands", 1);
        self.earned(&format!("errand_{id}"), &e.title)
    }
    /// Places to be looked at count as soon as you are standing in them.
    pub(crate) fn tick_errands(&mut self) {
        if self.errands.is_empty() || self.chat.is_some() || self.scene.is_some() || self.fest.is_some() || self.fishing.is_some()
        {
            return;
        }
        let (m, t) = (self.p.map, self.p.tile());
        let here = self.errands.iter().find(|(id, v)| matches!(&errand(id).legs[v.0 as usize].step, Step::Go(s) if resolve_spot(s).is_some_and(|(a, x, y)| a == m && (x - t.0).abs() <= 2 && (y - t.1).abs() <= 2))).map(|x| x.0.clone());
        if let Some(id) = here {
            return self.start_leg_chat(&id);
        }
        let over = |id: &str, k: u32| matches!(&errand(id).legs[k as usize].step, Step::Flag(f) if self.flag(f));
        if let Some(id) = self.errands.iter().find(|(id, v)| over(id, v.0)).map(|x| x.0.clone()) {
            self.finish_leg(&id)
        }
    }
}
