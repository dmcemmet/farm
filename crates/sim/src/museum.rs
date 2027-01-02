//! What the museum collects, in sets, and what Juniper gives for a finished one. `data/museum.txt`.
//!
//! Everything given stands in its own place in the building: see `fit_museum` in `map/interior.rs`. Nothing here is ever asked for,
//! and nothing runs out of time.
use crate::data::*;
use crate::world::*;
use std::sync::LazyLock;

/// The museum's rooms: what the files call them, their headings, and what Juniper gives when every set in one is finished.
pub const WINGS: [(&str, &str, &str, u32); 5] = [
    ("relics", "Relics", "moth_statue", 1),
    ("stones", "Stones", "garden_fountain", 1),
    ("fish", "Fish", "sprinkler2", 4),
    ("flora", "Plants", "sprinkler3", 2),
    ("insects", "Insects", "starlight_jelly", 5),
];
/// How many tiles wide a set's case is.
pub const CASE: i32 = 6;
/// What a finished set is worth to the town.
pub const SET_RENOWN: u32 = 15;

/// A set of things that belong together, and the case they stand in.
pub struct Set {
    pub id: String,
    /// Its place in `WINGS`.
    pub wing: usize,
    pub name: String,
    /// The left end of its case, in the museum.
    pub at: (i32, i32),
    pub items: Vec<ItemId>,
    /// An item and how many, or `g` and how much.
    pub reward: (String, u32),
    /// What Juniper says when the last of it is in place, and the same in Polish.
    pub said: (String, String),
}

/// Every set, in the order of the file.
pub static SETS: LazyLock<Vec<Set>> = LazyLock::new(|| {
    let mut v: Vec<Set> = vec![];
    for l in script(include_str!("../data/museum.txt")) {
        if let Some(s) = l.strip_prefix("- ") {
            let (e, p) = s.split_once(" = ").unwrap_or_else(|| panic!("museum: {l}"));
            v.last_mut().unwrap().said = (e.into(), p.into());
            continue;
        }
        let f: Vec<&str> = l.split('|').collect();
        let (x, y) = f[3].split_once(',').unwrap();
        let (r, n) = f[5].split_once(':').unwrap();
        if r != "g" {
            it(r);
        }
        v.push(Set {
            id: f[0].into(),
            wing: WINGS.iter().position(|w| w.0 == f[1]).unwrap_or_else(|| panic!("museum: no wing {}", f[1])),
            name: f[2].into(),
            at: (x.parse().unwrap(), y.parse().unwrap()),
            items: f[4].split(',').map(it).collect(),
            reward: (r.into(), n.parse().unwrap()),
            said: Default::default(),
        })
    }
    v
});

/// The set that a thing belongs to, and its place in it.
pub fn place_of(id: ItemId) -> Option<(usize, usize)> {
    SETS.iter().enumerate().find_map(|(k, s)| s.items.iter().position(|i| *i == id).map(|n| (k, n)))
}

impl World {
    /// The museum has a place for this, and nothing in it yet.
    pub fn donatable(&self, s: &Stack) -> bool {
        place_of(s.id).is_some() && !self.museum.contains(s.id.key())
    }
    pub fn museum_total() -> usize {
        SETS.iter().map(|s| s.items.len()).sum()
    }
    /// How many things of a wing are on display, and how many there are.
    pub fn wing_count(&self, wing: usize) -> (usize, usize) {
        let all = SETS.iter().filter(|s| s.wing == wing).flat_map(|s| &s.items);
        (all.clone().filter(|i| self.museum.contains(i.key())).count(), all.count())
    }
    /// What is in a set's case, a bit to each thing.
    pub fn on_show(&self, set: usize) -> u32 {
        SETS[set].items.iter().enumerate().map(|(k, i)| (self.museum.contains(i.key()) as u32) << k).sum()
    }
    pub fn set_done(&self, set: usize) -> bool {
        SETS[set].items.iter().all(|i| self.museum.contains(i.key()))
    }
    /// Gives the museum what is in this slot, if it hasn't got one.
    pub fn donate(&mut self, slot: usize) -> bool {
        let Some(s) = self.p.inv[slot].clone() else { return false };
        if !self.donatable(&s) {
            self.sfx("deny");
            return false;
        }
        self.p.take(s.id, 1);
        self.museum.insert(s.id.key().into());
        self.xp(S_ARCH, if s.id.def().cat == Cat::Artifact { 40 } else { 12 });
        self.add_renown(6);
        self.add_points(npc_ix("juniper").unwrap(), 6);
        self.sfx("donate");
        self.settle_sets();
        self.check_quests();
        true
    }
    /// Juniper pays for every set that is finished and hasn't been paid for, and for every wing.
    pub fn settle_sets(&mut self) {
        for (k, s) in SETS.iter().enumerate() {
            if self.set_done(k) && self.flags.insert(format!("set_{}", s.id)) {
                let got = self.museum_gift(&s.reward.0, s.reward.1);
                self.add_renown(SET_RENOWN);
                self.sfx("fanfare");
                self.ev.push(Ev::Note(format!("'{}' is finished.\n\n{}\n\nFrom Juniper: {got}.", s.name, s.said.0)))
            }
        }
        for (k, (id, name, gift, n)) in WINGS.iter().enumerate() {
            if SETS.iter().enumerate().all(|(i, s)| s.wing != k || self.set_done(i)) && self.flags.insert(format!("wing_{id}")) {
                let got = self.museum_gift(gift, *n);
                self.ev.push(Ev::Note(format!(
                    "{name}: there isn't an empty place left in the whole room.\n\nJuniper has to sit down for a minute.\n\nFrom Juniper: {got}."
                )))
            }
        }
    }
    fn museum_gift(&mut self, what: &str, n: u32) -> String {
        if what == "g" {
            self.p.gold += n as i64;
            return format!("{n}g");
        }
        self.give(Stack::new(it(what), n));
        format!("{} x{n}", it(what).def().name)
    }
}
