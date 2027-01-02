//! Reedmere put back, a house at a time: six jobs, one after another, paid for by whoever has done well out of Wickmere.
use crate::map::*;
use crate::works::{Site, Stage};
use crate::world::*;

/// One notice board does for all of them, by the pump.
pub const SIGN: (i32, i32) = (52, 21);
const fn job(
    id: &'static str,
    title: &'static str,
    needs: &'static [(&'static str, u32)],
    gold: u32,
    days: u32,
    folk: &'static [&'static str],
    plea: &'static str,
    news: &'static str,
) -> Site {
    Site {
        id,
        map: MapId::Fen,
        prop: id,
        title,
        sign: SIGN,
        shut: None,
        fresh: false,
        needs,
        gold,
        days,
        rank: 1,
        renown: 80,
        folk,
        plea,
        news,
    }
}
/// In the order they're done.
pub const REED: [Site; 6] = [
    job("reed_green", "A Green Again", &[("wood", 100), ("fiber", 150), ("clay", 40)], 6000, 3, &[],
        "Thirty years of mud, a yard deep in places. Ditches to dig, and grass to sow. There used to be a green here, and geese on it.",
        "There's grass in Reedmere. Hobb has asked people to keep off it, and then walked across it twice."),
    job("reed_blue", "The Blue Door", &[("wood", 200), ("stone", 80), ("clay", 30), ("iron_bar", 5)], 12000, 4, &["wil"],
        "The Sallows' own house. It wants a floor, a roof and a chimney. The door only wants paint. Hobb says that it's for Wil, if he'll have it.",
        "The Sallows' house is mended, and there's a coal barge tied up at the stage. Wil Sallow has come home."),
    job("reed_withy", "Five Hooks in a Row", &[("wood", 200), ("fiber", 200), ("cloth", 6)], 16000, 4, &["joan"],
        "The Withys' place. There are five hooks by the door, and one of them still has a cup on it. Joan has written from Saltreach to ask if it's true.",
        "The Withys' house has its roof on, and somebody is singing in it. Joan Withy is back."),
    job("reed_chapel", "A Bell Off a Cow", &[("stone", 250), ("hardwood", 20), ("copper_bar", 10)], 20000, 4, &[],
        "The chapel is sound, for a building that had pike in it. It wants a floor, and a beam that'll hold a proper bell.",
        "The chapel bell is hung. You could hear it from your gate this morning, if the wind was right."),
    job("reed_oake", "The Best Cook in Reedmere", &[("stone", 150), ("clay", 60), ("iron_bar", 10)], 25000, 4, &[],
        "The Oakes' kitchen had the biggest oven in the fen. Their daughter cooks on a ferry now. She says that she'll come and look, and she isn't promising anything.",
        "There's smoke from the Oakes' chimney. On Sundays there's a plate at the hatch for anybody who knocks."),
    job("reed_rest", "Five More Lamps", &[("hardwood", 60), ("stone", 300), ("cloth", 10), ("gold_bar", 5)], 60000, 6, &[],
        "Dunnock, Lamb, Teal, Coote, Bridger and Hazel. That's six, Hobb, and he says he knows. The Hazels want one house with two front doors.",
        "Every house in Reedmere has somebody in it. Hobb has counted them three times."),
];
/// What can be seen from outside, by house.
pub const AT_HOME: [&str; 9] = [
    "The door's blue again. There's a coal scuttle on the step, scrubbed white.",
    "There's a piano going in there, and somebody singing over the top of it.",
    "",
    "Six pairs of boots on the step, all sizes. The smallest are on the wrong feet, and there's nobody in them.",
    "There's a new clock in the window. It's right.",
    "A cradle in the window, with a cat in it.",
    "'I can SEE you, dear! I'll be out when I've got my hair on!' You could hear it from the landing.",
    "The boards up to this door are dead level. There's a spirit level on the sill, in case anybody asks.",
    "Two front doors, side by side. There's one path up to them, and it forks in the last yard.",
];
/// Which houses each job sees to, as they're numbered in `fen::HOUSES`.
pub const DOES: [&[usize]; 6] = [&[], &[0], &[1], &[], &[2], &[3, 4, 5, 6, 7, 8]];

impl World {
    /// How far along it all is: two for each job that's finished, and one more with the builders in.
    pub(crate) fn reed_step(&self) -> u8 {
        let done = REED.iter().take_while(|s| self.stage(s.id) == Stage::Done).count();
        (done * 2 + REED.get(done).is_some_and(|s| self.stage(s.id) == Stage::Raising) as usize) as u8
    }
    /// Everything in Reedmere standing and everybody home, for pictures and tests.
    pub fn finish_reed(&mut self) {
        self.flags.extend(
            ["fen_open", "fen_done", "fen_lit", "sluice_shut", "fen_low", "fen_seen", "reed_dry", "reed_begun"].map(String::from),
        );
        for s in &REED {
            self.works.insert(s.id.into(), crate::works::Work { done: true, ..Default::default() });
            self.flags.insert(format!("built_{}", s.id));
            self.seen_events.insert(format!("built_{}", s.id));
        }
        self.reed = self.reed_step()
    }
    /// The job that's pinned up by the pump, or being done.
    pub fn reed_work(&self) -> Option<&'static Site> {
        REED.iter().find(|s| self.works.get(s.id).is_some_and(|w| !w.done))
    }
    /// Morning. The ground has to dry out first; then one job follows another, like the town's.
    pub(crate) fn reed_overnight(&mut self) {
        if self.flag("fen_seen") && !self.flag("reed_dry") {
            self.count("reed_wait", 1);
            if self.stat("reed_wait") >= 8 {
                self.flags.insert("reed_dry".into());
            }
        }
        if !self.flag("reed_begun") {
            return;
        }
        if let Some(s) = self.reed_work() {
            if self.works[s.id].ready.is_some_and(|d| self.day >= d) {
                self.work_done(s);
                self.stats.insert("reed_day".into(), self.day);
            }
        } else if self.day >= self.stat("reed_day") + crate::works::REST {
            if let Some(s) = REED.iter().find(|s| self.stage(s.id) != Stage::Done) {
                self.offer_work(s);
                self.last_summary.notes.push(format!("A notice has gone up in Reedmere: {}.", s.title));
            }
        }
        self.reed = self.reed_step()
    }
    /// The Oakes' hatch: a plate of something, on a Sunday.
    pub(crate) fn knock_at_the_hatch(&mut self) {
        if self.weekday() != 6 {
            return self.toast("There's a card in the hatch. 'SUNDAYS. Bring your own fork.'");
        }
        if self.stat("hatch_day") == self.day + 1 {
            return self.toast("'You've HAD yours,' says somebody behind the hatch.");
        }
        let k = ["pumpkin_soup", "yam_roast", "strawberry_cake", "turnip_soup"][(self.day / 7) as usize % 4];
        self.stats.insert("hatch_day".into(), self.day + 1);
        self.sfx("door");
        self.give(crate::Stack::new(crate::data::it(k), 1));
        self.toast("The hatch goes up, a plate comes out, and the hatch goes down.")
    }
}
