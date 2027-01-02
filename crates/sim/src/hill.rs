//! Ladder Hill: eleven rows of vines, the year's work on them, and the wine. Whatever the player doesn't get round to
//! Clem Thrupp does, once she lives there, and it costs nothing: helping only makes more of it, and better.
use crate::map::hill::{GOAT, ROWS};
use crate::map::*;
use crate::works::{Site, Stage};
use crate::world::*;
use crate::{data::*, Stack};
use serde::{Deserialize, Serialize};

/// How many rows' worth of cuttings there are to begin with, and how many more each winter's pruning makes.
const CUTTINGS: u32 = 3;
const MORE: u32 = 4;
/// The grapes are ripe from this day of fall. Clem starts on them a week later.
pub const RIPE: u32 = 15;
const TIRING: f32 = 12.0;

/// The one thing on the hill that the town mends. It works like the sites in `works.rs`.
pub const PRESS: [Site; 1] = [Site {
    id: "press",
    map: MapId::Hill,
    prop: "presshouse",
    title: "The Press House",
    sign: (20, 43),
    shut: Some(MapId::PressHouse),
    fresh: false,
    needs: &[("wood", 200), ("stone", 200), ("clay", 30), ("iron_bar", 5)],
    gold: 15000,
    days: 5,
    rank: 1,
    renown: 80,
    folk: &["clem"],
    plea: "It's in the deed: 'One press house, sound.' The walls are. Clem Thrupp says that she'd leave the bank for a roof, and that she's never said that out loud before.",
    news: "The press house has a roof on it, and somebody has moved in: Clem Thrupp, with one suitcase and eleven books about wine.",
}];

/// One row of vines. Years are counted from 1, so 0 means never.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Row {
    /// The brambles are out of it.
    pub cleared: bool,
    /// The year it was planted.
    pub planted: Option<u32>,
    /// The last year each job was done: pruned in winter, tied in spring, picked in fall.
    pub pruned: u32,
    pub tied: u32,
    pub picked: u32,
}
/// A year's wine.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Vintage {
    pub year: u32,
    pub bottles: u32,
    /// None for the first try, which was vinegar.
    pub stars: Option<u8>,
    /// Your share is still standing by the rack.
    pub waiting: bool,
}
/// The vineyard: eleven rows, and the wine made from them so far.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Hill {
    pub rows: [Row; 11],
    pub wine: Vec<Vintage>,
    /// Jobs you've done yourself since the last wine was made.
    pub helped: u32,
}

/// What a row wants doing, each in its own season.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Chore {
    Clear,
    Plant,
    Prune,
    Tie,
    Pick,
}
impl Chore {
    pub fn hint(self) -> &'static str {
        match self {
            Chore::Clear => "Clear the Brambles",
            Chore::Plant => "Plant the Vines",
            Chore::Prune => "Prune",
            Chore::Tie => "Tie Them In",
            Chore::Pick => "Pick Grapes",
        }
    }
}

impl World {
    /// The press house's notice, while it's wanted.
    pub fn hill_work(&self) -> Option<&'static Site> {
        PRESS.iter().find(|s| self.works.get(s.id).is_some_and(|w| !w.done))
    }
    /// Where the goat is. She wanders between the terraces by day, and sleeps in the lee of the press house.
    pub fn goat(&self, m: MapId) -> Option<(i32, i32)> {
        if m != MapId::Hill || self.scene.as_ref().is_some_and(|s| s.id.starts_with("hill_") || s.id == "built_press") {
            return None;
        }
        let h = self.min as u32 / 60;
        let k = if (7..20).contains(&h) && !self.raining() { (h / 2 * 3 + self.day) as usize % GOAT.len() } else { 5 };
        Some(GOAT[k])
    }
    /// Bailiff, the goat.
    pub(crate) fn stroke_goat(&mut self) {
        self.sfx("baa");
        self.toast(if !self.seen_events.contains("hill_goat") {
            "A brown goat, with a collar and no name on it. She looks at you as if you were late."
        } else {
            [
                "Bailiff leans on you, hard, and looks the other way.",
                "Bailiff has found something in your pocket. It was a button.",
                "Bailiff lets you scratch one horn. Then the other one, so that it's fair.",
            ][self.min as usize / 7 % 3]
        })
    }
    /// Which row of vines is at this tile.
    pub fn row_at(&self, m: MapId, x: i32, y: i32) -> Option<usize> {
        let on = |r: &(i32, i32, i32)| y == r.1 && (r.0..r.0 + r.2).contains(&x);
        (m == MapId::Hill).then(|| ROWS.iter().position(on)).flatten()
    }
    pub fn rows_cleared(&self) -> u32 {
        self.hill.rows.iter().filter(|r| r.cleared).count() as u32
    }
    pub fn rows_planted(&self) -> u32 {
        self.hill.rows.iter().filter(|r| r.planted.is_some()).count() as u32
    }
    /// Old enough to bear: in its second year.
    pub fn bears(&self, i: usize) -> bool {
        self.hill.rows[i].planted.is_some_and(|y| y < self.year())
    }
    fn cuttings(&self) -> u32 {
        CUTTINGS + MORE * self.year().saturating_sub(self.stat("hill_day") / 112 + 1)
    }
    /// What there is to be done to a row today.
    pub fn chore(&self, i: usize) -> Option<Chore> {
        if !self.flag("hill_begun") {
            return None;
        }
        let (r, y) = (&self.hill.rows[i], self.year());
        if !r.cleared {
            return Some(Chore::Clear);
        }
        if r.planted.is_none() {
            return (self.flag("hill_cuttings") && self.season() != 3 && self.rows_planted() < self.cuttings())
                .then_some(Chore::Plant);
        }
        match self.season() {
            0 if r.tied < y && self.bears(i) => Some(Chore::Tie),
            2 if r.picked < y && self.bears(i) && self.dom() >= RIPE => Some(Chore::Pick),
            3 if r.pruned < y => Some(Chore::Prune),
            _ => None,
        }
    }
    /// How a row looks: what it is, and whether it has been looked after.
    pub fn row_look(&self, i: usize) -> (u32, bool) {
        let r = &self.hill.rows[i];
        let y = self.year();
        let stage = match r.planted {
            _ if !r.cleared => 0,
            None => 1,
            Some(_) if !self.bears(i) => 2,
            Some(_) if self.season() == 2 && self.dom() >= 8 && r.picked < y => 4,
            Some(_) => 3,
        };
        (stage, if self.season() == 3 { r.pruned >= y } else { r.tied >= y })
    }
    fn did(&mut self, i: usize, c: Chore) {
        let y = self.year();
        let r = &mut self.hill.rows[i];
        match c {
            Chore::Clear => r.cleared = true,
            Chore::Plant => r.planted = Some(y),
            Chore::Prune => r.pruned = y,
            Chore::Tie => r.tied = y,
            Chore::Pick => r.picked = y,
        }
    }
    /// Does what this row is waiting for, or says why there is nothing to do.
    pub(crate) fn tend_row(&mut self, i: usize) {
        let Some(c) = self.chore(i) else {
            let r = &self.hill.rows[i];
            return self.toast(if !r.cleared {
                "Brambles, taller than you are. Somebody put those posts in, once, in a dead straight line."
            } else if r.planted.is_none() {
                if !self.flag("hill_cuttings") {
                    "Posts, and wire, and bare ground. All it wants now is something to put in it."
                } else if self.season() == 3 {
                    "The ground's like iron. Spring will do."
                } else {
                    "There are no cuttings left for this row. There'll be more once the others have been pruned."
                }
            } else if !self.bears(i) {
                "They're as thick as a pencil. Next year there'll be something to do."
            } else {
                match self.season() {
                    0 => "Tied in, all along the wire. It looks like a page of sums.",
                    1 => "There's nothing to do but watch. It's harder than it sounds.",
                    2 if r.picked >= self.year() => "Picked clean. A wasp is checking.",
                    2 => "Green, and hard, and sour enough to shut one eye. They want another week or two.",
                    _ => "Cut back to two buds each. It looks cruel, and it's the kindest thing you can do.",
                }
            });
        };
        if self.p.stamina < TIRING {
            self.sfx("deny");
            return self.toast("You're too tired. The row will still be here tomorrow.");
        }
        self.p.stamina -= TIRING;
        self.pass_time(20.0);
        self.xp(S_FARM, 20);
        self.did(i, c);
        self.count("vine_jobs", 1);
        let (x, y, w) = ROWS[i];
        for k in (x..x + w).step_by(3) {
            self.fx("leaf", k, y)
        }
        let age = self.hill.rows[i].planted.map_or(0, |y| self.year() - y);
        let (sound, text, gift) = match c {
            Chore::Clear => (
                "chop",
                "You cut, and pull, and swear a little. There's a row of posts under there, and every one of them is sound.",
                Some(("fiber", 12)),
            ),
            Chore::Plant => ("plant", "A stick in the ground, and a stake to lean it on. You do that a great many times.", None),
            Chore::Prune => {
                ("rustle", "Everything goes but two buds. You've an armful of sticks for the stove.", Some(("wood", 4)))
            }
            Chore::Tie => ("rustle", "You bend each of them down to the wire, slowly, and tie it with a twist of raffia.", None),
            Chore::Pick => (
                "rustle",
                "Basket after basket. The best bunch of every vine is for whoever picks it. That's the rule.",
                Some(("grape", 2 + age.min(4))),
            ),
        };
        if c != Chore::Clear && c != Chore::Plant {
            self.hill.helped += 1
        }
        self.sfx(sound);
        if let Some((k, n)) = gift {
            let (px, py) = self.p.tile();
            self.drop_at(px, py, Stack::new(it(k), n))
        }
        self.toast(text)
    }

    /// Night on the hill: what Clem got round to, and the wine, on the last night of fall.
    pub(crate) fn hill_overnight(&mut self) {
        if !self.flag("hill_begun") {
            return;
        }
        if self.flag("hill_press") && !self.works.contains_key("press") {
            self.offer_work(&PRESS[0]);
            self.last_summary.notes.push("A notice has gone up on Ladder Hill: The Press House.".into())
        }
        if let Some(s) = self.hill_work() {
            if self.works[s.id].ready.is_some_and(|d| self.day >= d) {
                self.work_done(s)
            }
        }
        // it's the morning after already
        if self.stage("press") == Stage::Done {
            let late = match self.season() {
                2 => self.dom() > RIPE + 7,
                _ => self.dom() > 10,
            };
            let jobs: Vec<(usize, Chore)> = (0..11).filter_map(|i| Some((i, self.chore(i)?))).collect();
            let due = |c: Chore| match c {
                // these wait for you for a good while, since there's pleasure in them
                Chore::Clear => self.dom() == 14,
                Chore::Plant => self.dom() == 21,
                _ => late,
            };
            if let Some((i, c)) = jobs.into_iter().find(|j| due(j.1)) {
                self.did(i, c)
            }
        }
        if self.season() == 3 && self.dom() == 1 {
            self.make_wine()
        }
    }
    /// The first of winter: everything that was picked last fall is in the barrel.
    fn make_wine(&mut self) {
        let y = self.year();
        let rows = self.hill.rows.iter().filter(|r| r.planted.is_some_and(|p| p < y)).count() as u32;
        let helped = std::mem::take(&mut self.hill.helped);
        if rows == 0 || self.stage("press") != Stage::Done || self.hill.wine.iter().any(|v| v.year == y) {
            return;
        }
        for r in &mut self.hill.rows {
            if r.planted.is_some_and(|p| p < y) {
                r.picked = y
            }
        }
        let first = self.hill.wine.is_empty();
        let share = helped as f32 / (rows * 3) as f32;
        self.hill.wine.push(Vintage {
            year: y,
            bottles: if first { 4 } else { 2 + rows / 2 + (helped / 3).min(8) },
            stars: (!first).then_some(if share > 0.6 { 2 } else { (share > 0.2) as u8 }),
            waiting: true,
        });
        self.last_summary.notes.push("There's wine in the press house on Ladder Hill. Your share's by the rack.".into())
    }
    /// The rack with a bottle for every year: take what's yours, or read the labels.
    pub(crate) fn read_rack(&mut self) {
        if let Some(k) = self.hill.wine.iter().position(|v| v.waiting) {
            let v = self.hill.wine[k].clone();
            let s = Stack {
                q: v.stars.unwrap_or(0),
                ..Stack::new(it(if v.stars.is_some() { "hill_wine" } else { "hill_vinegar" }), v.bottles)
            };
            if !self.p.has_room(&s) {
                return self.toast("Your bag is full.");
            }
            self.hill.wine[k].waiting = false;
            self.sfx("pickup");
            self.give(s);
            return self.toast(format!("Your share of year {}: {} bottles.", v.year, v.bottles));
        }
        let Some(v) = self.hill.wine.last() else {
            return self.toast("A rack with twelve holes in it, and nothing in any of them. Somebody has dusted it.");
        };
        let what = match v.stars {
            None => "'Well, we know what it ISN'T,' it says on the label.",
            Some(0) => "'Honest,' it says on the label.",
            Some(1) => "'Rather good,' it says on the label, and then, smaller: 'Don't tell it.'",
            _ => "'THIS ONE,' it says on the label, underlined twice.",
        };
        let name = match () {
            _ if v.stars.is_none() => "",
            _ if self.flag("wine_steps") => "Sixty-Six",
            _ if self.flag("wine_bailiff") => "Bailiff",
            _ if self.flag("wine_claimed") => "CLAIMED",
            _ => "",
        };
        let (name, what) = (crate::lang::tr(name), crate::lang::tr(what));
        let t = if name.is_empty() { format!("Year {}. {what}", v.year) } else { format!("{name}, year {}. {what}", v.year) };
        self.ev.push(Ev::Note(t))
    }
    /// Everything planted and grown, and a few years in the rack, for pictures and tests.
    pub fn finish_hill(&mut self, rows: usize) {
        let y = self.year();
        self.flags.insert("hill_begun".into());
        self.stats.insert("hill_day".into(), y.saturating_sub(4) * 112 + 10);
        self.flags.extend(["hill_cuttings", "hill_press", "hill_found", "hill_shared"].map(String::from));
        for r in self.hill.rows.iter_mut().take(rows) {
            *r = Row { cleared: true, planted: Some(y.saturating_sub(2)), pruned: y, tied: y, picked: 0 }
        }
        for e in DATA.events.iter().filter(|e| e.id.starts_with("hill_")) {
            self.seen_events.insert(e.id.clone());
        }
        self.works.insert("press".into(), crate::works::Work { done: true, ..Default::default() });
        self.flags.insert("built_press".into());
        self.seen_events.insert("built_press".into());
    }
}
