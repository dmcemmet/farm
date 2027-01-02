//! Mending Wickmere: one job at a time, the town puts itself back together, and people come home to it.
use crate::data::*;
use crate::map::*;
use crate::world::*;
use serde::{Deserialize, Serialize};

/// Something broken that the town could mend, or an empty plot it could build on.
pub struct Site {
    pub id: &'static str,
    pub map: MapId,
    /// The part of the town's artwork this job changes.
    pub prop: &'static str,
    pub title: &'static str,
    /// Said on the notice at the site.
    pub plea: &'static str,
    /// Once finished, in the morning's news.
    pub news: &'static str,
    /// Nobody can go in until it is done.
    pub shut: Option<MapId>,
    /// There is nothing on the plot yet, not even a ruin.
    pub fresh: bool,
    /// The notice post in the town.
    pub sign: (i32, i32),
    pub needs: &'static [(&'static str, u32)],
    pub gold: u32,
    /// Days of building.
    pub days: u32,
    pub rank: u32,
    pub renown: u32,
    /// Who moves in.
    pub folk: &'static [&'static str],
}

/// In the order the town gets round to them.
pub const SITES: [Site; 10] = [
    Site { id: "lamps", map: MapId::Town, prop: "lamppost", title: "Lamps in the Lanes", sign: (56, 40), shut: None, fresh: false, needs: &[("wood", 30), ("stone", 20), ("fiber", 10)], gold: 0, days: 1, rank: 1, renown: 20, folk: &[],
        plea: "Every street lamp in Wickmere is dark. New posts, new wicks, and we could walk home without tripping over Pim.", news: "The street lamps are mended. Wickmere will be lit tonight." },
    Site { id: "fountain", map: MapId::Town, prop: "fountain", title: "The Dry Fountain", sign: (62, 51), shut: None, fresh: false, needs: &[("stone", 40), ("clay", 5)], gold: 200, days: 2, rank: 1, renown: 25, folk: &[],
        plea: "The basin cracked the winter the Lantern went out, and it hasn't held water since.", news: "There's water in the fountain. You can hear it from the bridge." },
    Site { id: "tearoom", map: MapId::Town, prop: "tearoom", title: "The Dog-Eared Page", sign: (52, 39), shut: Some(MapId::Tearoom), fresh: false, needs: &[("wood", 80), ("stone", 30), ("fiber", 20)], gold: 600, days: 3, rank: 2, renown: 40, folk: &["wren"],
        plea: "Wren Halloway's bookshop, until the roof came in on it. Wren is waiting in the city with nine crates of books. Mend it, and there'll be tea.", news: "The tea room is mended, and Wren Halloway has come home." },
    Site { id: "school", map: MapId::Town, prop: "school", title: "The Schoolhouse", sign: (66, 18), shut: Some(MapId::School), fresh: false, needs: &[("wood", 90), ("stone", 60), ("copper_bar", 3)], gold: 1000, days: 3, rank: 2, renown: 40, folk: &["percival"],
        plea: "Shut since the slates came off. Percival Thorne has been teaching up the coast, and he'll come back if there's a room to do it in.", news: "The school bell rang this morning. Percival Thorne has come back to teach." },
    Site { id: "netloft", map: MapId::Town, prop: "netloft", title: "The Net Loft", sign: (49, 70), shut: Some(MapId::NetLoft), fresh: false, needs: &[("wood", 120), ("fiber", 60), ("clay", 10)], gold: 1500, days: 3, rank: 3, renown: 50, folk: &["bettany", "cass", "finn"],
        plea: "The Rudds have been in two rooms over the smokehouse ever since the floor went. They'd like to come home, if it had one.", news: "The Rudds are home: Bettany, Cass and Finn are in the Net Loft." },
    Site { id: "museum", map: MapId::Town, prop: "museum", title: "The Museum Roof", sign: (80, 18), shut: None, fresh: false, needs: &[("stone", 100), ("copper_bar", 5), ("quartz", 2)], gold: 1500, days: 2, rank: 3, renown: 50, folk: &[],
        plea: "It rains on the Bronze Age. Juniper has moved the pottery twice, and the buckets are full.", news: "The museum roof is sound. Juniper has retired the buckets." },
    Site { id: "harbour", map: MapId::Town, prop: "harbour", title: "The Chandlery", sign: (88, 39), shut: None, fresh: false, needs: &[("wood", 150), ("iron_bar", 5), ("cloth", 1)], gold: 3000, days: 3, rank: 4, renown: 60, folk: &[],
        plea: "Storm damage, thirty winters' worth. A sound chandlery would bring ships, and ships pay better.", news: "The chandlery is mended. Ottilie says your goods will fetch 5% more up the coast." },
    Site { id: "gablehouse", map: MapId::Town, prop: "gablehouse", title: "Gable House", sign: (92, 18), shut: Some(MapId::GableHouse), fresh: false, needs: &[("wood", 150), ("stone", 120), ("iron_bar", 3), ("quartz", 3)], gold: 4000, days: 4, rank: 5, renown: 60, folk: &["ambrose", "sunniva"],
        plea: "The Linds locked it the year the clocks stopped agreeing. They've had two rooms on the coast road ever since, and every spring they ask if it's still standing.", news: "Gable House has its windows back, and the Linds have come home." },
    Site { id: "bakery", map: MapId::Town, prop: "bakery", title: "A Bakery of Their Own", sign: (79, 30), shut: Some(MapId::Bakery), fresh: true, needs: &[("stone", 150), ("clay", 20), ("hardwood", 15), ("flour", 5)], gold: 8000, days: 5, rank: 6, renown: 80, folk: &["nell"],
        plea: "Toby has drawn an oven on every napkin in the inn. Here's the plot. It'd be the first new house in thirty years.", news: "The bakery is open! Toby has moved in, with a miller called Nell." },
    Site { id: "bandstand", map: MapId::Town, prop: "bandstand", title: "The Bandstand", sign: (56, 80), shut: None, fresh: true, needs: &[("hardwood", 30), ("gold_bar", 2), ("cloth", 2)], gold: 10000, days: 4, rank: 7, renown: 100, folk: &[],
        plea: "Not because anything's broken. Because there are enough of us now to need one.", news: "The bandstand is up on the green. Caspian has already scratched his name on it." },
];
/// What the storms left of the farm. These are the player's own: open from the first day, in any order.
pub const FARM: [Site; 6] = [
    Site { id: "roof", map: MapId::Farm, prop: "farmhouse", title: "The Farmhouse Roof", sign: (44, 19), shut: None, fresh: false, needs: &[("wood", 50), ("stone", 20), ("fiber", 15)], gold: 0, days: 1, rank: 1, renown: 10, folk: &[],
        plea: "Odile put a tarpaulin over the worst of it and called it ventilation. You'd sleep better under slates.", news: "The farmhouse roof is mended. You slept properly for once: maximum stamina +10." },
    Site { id: "floor", map: MapId::FarmHouse, prop: "floor", title: "The Rotten Floor", sign: (9, 6), shut: None, fresh: false, needs: &[("wood", 80), ("stone", 15)], gold: 0, days: 1, rank: 1, renown: 10, folk: &[],
        plea: "The boards by the door went soft years ago. Odile knew where to step. You found out where not to.", news: "The farmhouse floor is sound. You got to bed without falling through anything: maximum health +10." },
    Site { id: "windows", map: MapId::FarmHouse, prop: "window", title: "Boarded Windows", sign: (9, 1), shut: None, fresh: false, needs: &[("wood", 40), ("quartz", 3), ("cloth", 1)], gold: 1000, days: 1, rank: 1, renown: 15, folk: &[],
        plea: "A storm had the glass, and Odile had the boards. New panes and a bit of curtain, and there'd be morning in here again.", news: "There's glass in the farmhouse windows, and morning coming through it: maximum stamina +10." },
    Site { id: "hearth", map: MapId::FarmHouse, prop: "hearth", title: "The Cold Hearth", sign: (5, 1), shut: None, fresh: false, needs: &[("stone", 120), ("clay", 10), ("iron_bar", 3)], gold: 2500, days: 2, rank: 1, renown: 20, folk: &[],
        plea: "Half the chimney is in the fireplace. The jackdaws were very comfortable. Sweep it, line it, and the house would have a heart again.", news: "The farmhouse hearth is lit. The whole house smells of woodsmoke and toast: maximum health and stamina +10." },
    Site { id: "coop", map: MapId::Farm, prop: "coop", title: "The Old Coop", sign: (57, 17), shut: None, fresh: false, needs: &[("wood", 200), ("stone", 60)], gold: 3000, days: 2, rank: 1, renown: 15, folk: &[],
        plea: "Odile's hens lived better than she did, once. The floor's sound. The rest is mostly nettles.", news: "The coop is standing again, with room for chickens, ducks and rabbits." },
    Site { id: "barn", map: MapId::Farm, prop: "barn", title: "The Old Barn", sign: (66, 17), shut: None, fresh: false, needs: &[("wood", 250), ("stone", 100), ("copper_bar", 5)], gold: 5000, days: 3, rank: 1, renown: 20, folk: &[],
        plea: "The frame has stood two hundred years and can stand two hundred more, if somebody keeps the rain off it.", news: "The barn is standing again, with room for cows, sheep and friends." },
];
/// Days between one job finishing and the next being pinned up.
pub const REST: u32 = 3;

/// How far along it is.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Stage {
    Broken,
    Raising,
    Done,
}

/// What has been done about a site so far.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Work {
    /// Handed over so far, one entry for each thing needed and the gold last.
    pub given: Vec<u32>,
    /// The morning it will be finished, once building has begun.
    pub ready: Option<u32>,
    /// The last day the player lent a hand.
    pub helped: Option<u32>,
    pub done: bool,
}

pub fn all() -> impl Iterator<Item = &'static Site> {
    SITES.iter().chain(&FARM).chain(&crate::reed::REED).chain(&crate::hill::PRESS)
}
pub fn site(id: &str) -> Option<&'static Site> {
    all().find(|s| s.id == id)
}
/// The job that changes this part of a map's artwork.
pub fn site_of(m: MapId, prop: &str) -> Option<&'static Site> {
    all().find(|s| s.map == m && s.prop == prop)
}

impl Site {
    /// Stood empty for years, rather than lived in and leaking.
    pub fn ruin(&self) -> bool {
        self.shut.is_some() || matches!(self.id, "coop" | "barn")
    }
    /// The tiles it stands on.
    fn covers(&self, x: i32, y: i32) -> bool {
        let on = |a: (i32, i32, i32, i32)| x >= a.0 && x < a.0 + a.2 && y >= a.1 && y < a.1 + a.3;
        match self.id {
            "floor" => on((9, 5, 2, 2)),
            "coop" => on(crate::player::COOP_PLOT),
            "barn" => on(crate::player::BARN_PLOT),
            _ => static_map(self.map).props.iter().any(|p| p.kind == self.prop && on((p.x, p.y, p.w, p.h))),
        }
    }
}

impl World {
    /// How far along a site is. The coop and the barn may have been mended before there was such a thing as a site.
    pub fn stage(&self, id: &str) -> Stage {
        if id == "coop" && self.coop > 0 || id == "barn" && self.barn > 0 {
            return Stage::Done;
        }
        match self.works.get(id) {
            Some(w) if w.done => Stage::Done,
            Some(w) if w.ready.is_some() => Stage::Raising,
            _ => Stage::Broken,
        }
    }
    /// How the thing drawn as this prop stands today. Anything that never needed mending is done.
    pub fn prop_stage(&self, m: MapId, prop: &str) -> Stage {
        // Bram's own jobs put up scaffolding too
        if m == MapId::Farm && self.build_queue.as_ref().is_some_and(|q| q.0 == prop) {
            return Stage::Raising;
        }
        site_of(m, prop).map_or(Stage::Done, |s| self.stage(s.id))
    }
    /// The house is still a ruin, or not there at all.
    pub fn shut(&self, m: MapId) -> bool {
        all().any(|s| s.shut == Some(m) && self.stage(s.id) != Stage::Done) || m == MapId::Tent && !self.camp()
    }
    /// Has somebody pitched a tent by the river? He comes over the hills in the second spring.
    pub fn camp(&self) -> bool {
        self.year() >= 2
    }
    /// Where the builders are: (the town's job, the farm's).
    pub(crate) fn building_at(&self) -> (Option<&'static Site>, Option<&'static Site>) {
        let up = |s: &&Site| self.stage(s.id) == Stage::Raising;
        (SITES.iter().find(up), FARM.iter().find(up))
    }
    /// The town's job in hand: pinned up and not finished.
    pub fn current_work(&self) -> Option<&'static Site> {
        SITES.iter().find(|s| self.works.get(s.id).is_some_and(|w| !w.done))
    }
    /// They don't live here yet.
    pub(crate) fn not_arrived(&self, npc: &str) -> bool {
        // he is somebody to be on terms with only once it is all over
        if npc == "varley" {
            return !self.flag("varley_named");
        }
        if npc == "gideon" {
            return !self.camp();
        }
        // the other side of the hurdle
        if matches!(npc, "hobb" | "liss") {
            return !self.flag("fen_open");
        }
        all().any(|s| s.folk.contains(&npc) && self.stage(s.id) != Stage::Done)
    }
    /// The job whose notice, boarded door or broken thing is at this tile.
    pub fn work_at(&self, m: MapId, x: i32, y: i32) -> Option<&'static Site> {
        if m == MapId::Fen {
            return self.reed_work().filter(|s| s.sign == (x, y));
        }
        if !matches!(m, MapId::Town | MapId::Farm | MapId::FarmHouse | MapId::Hill) {
            return None;
        }
        all().filter(|s| s.map == m && self.stage(s.id) != Stage::Done).find(|s| {
            matches!(m, MapId::Town | MapId::Hill) && self.works.contains_key(s.id) && s.sign == (x, y)
                || (m != MapId::Town || s.shut.is_some() || matches!(s.id, "fountain" | "bandstand")) && s.covers(x, y)
        })
    }
    pub fn work_sign(&self, m: MapId, x: i32, y: i32) -> bool {
        m == MapId::Fen && self.reed_work().is_some_and(|s| s.sign == (x, y))
            || m == MapId::Hill && self.hill_work().is_some_and(|s| s.sign == (x, y))
            || m == MapId::Town && SITES.iter().any(|s| s.sign == (x, y) && self.works.get(s.id).is_some_and(|w| !w.done))
    }
    /// Look over a site: the notice if there is one, otherwise what can be seen from outside.
    pub fn look_at_work(&mut self, s: &'static Site) {
        if matches!(s.map, MapId::Farm | MapId::FarmHouse) {
            if self.build_queue.as_ref().is_some_and(|q| q.0 == s.prop) {
                return self.toast("Bram's people are hard at it.");
            }
            if !self.works.contains_key(s.id) {
                self.offer_work(s)
            }
        }
        if self.works.contains_key(s.id) {
            return self.ev.push(Ev::Open(Ui::Works(s.id.into())));
        }
        self.toast(match s.id {
            "press" => "A long stone house with half a roof. Inside it there's something big, with a screw through it.",
            "fountain" => "Dry, and cracked right across. Pennies in the leaves.",
            "bakery" => "An empty plot. Somebody has paced it out with string, twice.",
            "bandstand" => "A level bit of green with nothing on it. People slow down here anyway.",
            _ => "Boarded up. Nobody has lived here for years.",
        });
    }
    /// (thing, how many are needed) with the gold as `None`, last.
    pub fn work_needs(s: &Site) -> Vec<(Option<ItemId>, u32)> {
        let mut v: Vec<_> = s.needs.iter().map(|(k, n)| (Some(it(k)), *n)).collect();
        if s.gold > 0 {
            v.push((None, s.gold))
        }
        v
    }
    pub fn work_given(&self, s: &Site, i: usize) -> u32 {
        self.works.get(s.id).and_then(|w| w.given.get(i)).copied().unwrap_or(0)
    }

    /// Hand over as much of everything needed as the player is carrying. True if anything changed hands.
    pub fn give_to_work(&mut self, id: &str) -> bool {
        let Some(s) = site(id) else { return false };
        if self.stage(id) != Stage::Broken || !self.works.contains_key(id) {
            return false;
        }
        let needs = World::work_needs(s);
        let mut any = false;
        let mut given: Vec<u32> = (0..needs.len()).map(|i| self.work_given(s, i)).collect();
        for (i, (item, n)) in needs.iter().enumerate() {
            let short = n - given[i].min(*n);
            let k = match item {
                Some(it) => {
                    let k = short.min(self.stock(*it));
                    if k > 0 {
                        self.spend(*it, k)
                    }
                    k
                }
                None => {
                    let k = (short as i64).min(self.p.gold.max(0));
                    self.p.gold -= k;
                    k as u32
                }
            };
            given[i] += k;
            any |= k > 0;
        }
        let full = needs.iter().zip(&given).all(|(n, g)| *g >= n.1);
        let day = self.day;
        let w = self.works.get_mut(id).unwrap();
        w.given = given;
        if full {
            w.ready = Some(day + s.days + 1)
        }
        self.reed = self.reed_step();
        if !any {
            self.sfx("deny");
            self.toast("You've nothing with you that they need.");
            return false;
        }
        self.sfx("place");
        if full {
            self.sfx("fanfare");
            self.toast("That's everything! The builders start in the morning.");
            self.add_renown(10);
        }
        true
    }
    /// A day's work on the site: once a day, for some stamina, and it's finished a day sooner.
    pub fn help_with_work(&mut self, id: &str) -> bool {
        let (day, tired) = (self.day, self.p.stamina < 25.0);
        let Some(w) = self.works.get_mut(id) else { return false };
        let Some(ready) = w.ready.filter(|_| !w.done) else { return false };
        if w.helped == Some(day) || ready <= day + 1 {
            return false;
        }
        if tired {
            self.sfx("deny");
            self.toast("You're too tired to swing a hammer.");
            return false;
        }
        w.helped = Some(day);
        w.ready = Some(ready - 1);
        self.p.stamina -= 25.0;
        self.pass_time(60.0);
        self.xp(S_WOOD, 25);
        self.sfx("chop");
        self.sfx("clang");
        self.sfx("place");
        for n in ["rowan", "jory", "bram"] {
            if let Some(i) = npc_ix(n) {
                self.add_points(i, 10)
            }
        }
        self.count("raised", 1);
        self.toast("An hour of hammering. They'll be done a day sooner.");
        true
    }

    /// Morning: finish what is due, and pin up the next job when the town is ready for it.
    pub(crate) fn works_overnight(&mut self) {
        for s in &FARM {
            if self.stage(s.id) != Stage::Raising || self.works[s.id].ready.is_none_or(|d| self.day < d) {
                continue;
            }
            self.finish_work(s.id);
            if matches!(s.id, "roof" | "windows" | "hearth") {
                self.p.max_stamina += 10.0;
                self.p.stamina += 10.0
            }
            if matches!(s.id, "floor" | "hearth") {
                self.p.max_health += 10.0;
                self.p.health += 10.0
            }
            self.add_renown(s.renown);
            self.last_summary.notes.push(s.news.into());
        }
        self.reed_overnight();
        self.hill_overnight();
        if !self.flag("works_begun") {
            return;
        }
        if let Some(s) = self.current_work() {
            if self.works[s.id].ready.is_some_and(|d| self.day >= d) {
                self.work_done(s);
                self.stats.insert("work_day".into(), self.day);
            }
            return;
        }
        if self.day < self.stat("work_day") + REST {
            return;
        }
        let Some(s) = SITES.iter().find(|s| self.stage(s.id) != Stage::Done) else { return };
        if self.rank() < s.rank {
            return;
        }
        self.offer_work(s);
        self.last_summary.notes.push(format!("A notice has gone up in the town: {}.", s.title));
    }
    pub(crate) fn work_done(&mut self, s: &'static Site) {
        self.finish_work(s.id);
        self.add_renown(s.renown);
        self.last_summary.notes.push(s.news.into())
    }
    pub(crate) fn offer_work(&mut self, s: &'static Site) {
        self.works.insert(s.id.into(), Work { given: vec![0; s.needs.len() + (s.gold > 0) as usize], ..Default::default() });
        self.add_quest(&format!("work_{}", s.id));
    }
    fn finish_work(&mut self, id: &str) {
        let w = self.works.entry(id.into()).or_default();
        w.done = true;
        match id {
            "coop" => self.coop = self.coop.max(1),
            "barn" => self.barn = self.barn.max(1),
            _ => {}
        }
        self.flags.insert(format!("built_{id}"));
    }
    /// Everything in the town standing, everybody moved in and the farmhouse snug, for old saves, pictures and tests.
    pub fn finish_works(&mut self, but: &[&str]) {
        self.flags.insert("works_begun".into());
        self.seen_events.insert("works_begin".into());
        for s in SITES.iter().chain(&FARM[..4]).filter(|s| !but.contains(&s.id)) {
            self.finish_work(s.id);
            self.seen_events.insert(format!("built_{}", s.id));
            self.quests.retain(|q| *q != format!("work_{}", s.id));
            self.quests_done.insert(format!("work_{}", s.id));
        }
    }
    pub(crate) fn finish_home(&mut self) {
        for id in ["floor", "windows", "hearth"] {
            self.finish_work(id);
            self.quests_done.insert(format!("work_{id}"));
        }
    }
    /// (handed over, needed), counting the finished job as the last step.
    pub(crate) fn work_progress(&self, id: &str) -> (u32, u32) {
        let Some(s) = site(id) else { return (0, 1) };
        let needs = World::work_needs(s);
        if self.stage(id) == Stage::Done {
            return (100, 100);
        }
        let part: f32 = needs.iter().enumerate().map(|(i, n)| self.work_given(s, i).min(n.1) as f32 / n.1 as f32).sum::<f32>()
            / needs.len() as f32;
        ((part * 99.0) as u32, 100)
    }
}
