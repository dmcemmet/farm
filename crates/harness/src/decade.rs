//! Ten years of it: what the self-playing farmer does about the long game, and what a decade looked like afterwards.
//!
//! The day itself is played with buttons (`player.rs`). The long game is settled in the morning through the same calls
//! that the menus make, at the same prices. What they don't know how to do by hand is an hour's work a day at a flat
//! rate: some timber, some stone, one fish. So this measures the pace of the story and not anybody's income.
use crate::*;
use player::{live_with, Player};
use sim::works;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

/// What ten years of play turned out to have in them.
#[derive(Default)]
pub struct Notes {
    /// The day each scene was seen.
    pub saw: BTreeMap<String, u32>,
    /// Everything anybody said, and on how many days.
    pub said: BTreeMap<(String, String), BTreeSet<u32>>,
    /// Things brought about by the long game, with the day.
    pub done: Vec<(u32, String)>,
    /// Days that had a new scene, a new line or something finished in them.
    pub fresh: BTreeMap<u32, u32>,
    short: BTreeMap<String, u32>,
    year: Vec<String>,
    gold: i64,
}

impl Notes {
    pub fn heard(&mut self, day: u32, who: &str, text: &str) {
        let v = self.said.entry((who.into(), text.into())).or_default();
        if v.is_empty() {
            *self.fresh.entry(day).or_default() += 1
        }
        v.insert(day);
    }
    fn did(&mut self, day: u32, s: String) {
        self.done.push((day, s))
    }
    /// What a morning is spent on before the gate is opened.
    pub fn affairs(&mut self, w: &mut World) {
        let day = w.day;
        if w.scene.is_some() || w.p.map == MapId::Mine {
            return;
        }
        // an hour's work: timber, stone, and a line in the water
        let year = w.year();
        for (i, n) in [("wood", 24), ("stone", 12), ("fiber", 8), ("clay", 1), ("hardwood", (year > 1) as u32 * 2)] {
            self.put(w, i, n)
        }
        // and as far down the mine as somebody gets who goes most days, with what there is to bring up from there
        if day > 4 {
            w.deepest = w.deepest.max(((day - 4) / 2).min(99));
            let d = w.deepest;
            for (i, from) in [("copper_ore", 1), ("iron_ore", 21), ("silver_ore", 41), ("gold_ore", 61), ("glimmer_ore", 81)] {
                self.put(w, i, if d >= from { 3 } else { 0 })
            }
            self.put(w, if day % 3 == 0 { "quartz" } else { "coal" }, 1)
        }
        // what a job wants, and nobody has found in two weeks, can be had by asking about
        for (id, (k, _)) in w.errands.clone() {
            let since = *self.short.entry(format!("{id} {k}")).or_insert(day);
            if let (true, sim::errand::Step::Bring(i, n, _)) = (day > since + 14, &sim::errand::errand(&id).legs[k as usize].step)
            {
                self.put(w, i.key(), n.saturating_sub(w.p.count(*i)))
            }
        }
        let fish: Vec<_> = DATA.items.iter().filter(|d| d.cat == Cat::Fish).collect();
        let f = fish[(day as usize * 7 + w.seed as usize) % fish.len()].id.clone();
        self.put(w, &f, 1);
        if day % 5 == 2 {
            let old: Vec<_> = DATA.items.iter().filter(|d| d.cat == Cat::Artifact && !w.museum.contains(&d.id)).collect();
            if let Some(d) = old.get(day as usize % old.len().max(1)) {
                let k = d.id.clone();
                self.put(w, &k, 1)
            }
        }
        for (ore, bar) in [
            ("copper_ore", "copper_bar"),
            ("iron_ore", "iron_bar"),
            ("silver_ore", "silver_bar"),
            ("gold_ore", "gold_bar"),
            ("glimmer_ore", "glimmer_bar"),
        ] {
            while w.p.count(it(ore)) >= 5 {
                w.p.take(it(ore), 5);
                self.put(w, bar, 1)
            }
        }
        // the town and the farm
        for s in works::all() {
            if matches!(s.map, MapId::Farm | MapId::FarmHouse)
                && !w.works.contains_key(s.id)
                && w.stage(s.id) == works::Stage::Broken
            {
                w.look_at_work(s);
                w.ev.clear()
            }
            if w.works.contains_key(s.id) && w.stage(s.id) == works::Stage::Broken && w.p.gold > s.gold as i64 / 2 {
                w.give_to_work(s.id);
                if w.stage(s.id) == works::Stage::Raising {
                    self.did(day, format!("everything for {}", s.title))
                }
            }
            if w.stage(s.id) == works::Stage::Raising {
                w.help_with_work(s.id);
            }
        }
        for b in ["coop", "barn", "farmhouse", "cellar"] {
            if w.build_queue.is_none() && sim::town::build_cost(w, b).is_some_and(|c| w.p.gold > c.0 + 2000) && w.order_build(b) {
                self.did(day, format!("a bigger {b}"))
            }
        }
        for k in &sim::farm::ANIMALS {
            let have = w.animals.iter().filter(|a| a.kind == k.id).count();
            let home = if k.barn { w.barn } else { w.coop };
            if have < 2 && home > 0 && w.p.gold > k.price * 2 && w.buy_animal(k.id) {
                self.did(day, format!("a {}", k.name))
            }
        }
        for a in w.animals.iter_mut() {
            a.fed = true
        }
        for t in ["sword", "pick", "axe", "can", "hoe"] {
            let k = w.p.tier(t) as usize;
            if w.p.upgrading.is_none()
                && k < 5
                && w.p.count(it(t)) > 0
                && w.p.gold > sim::town::UPGRADES[k].2 * 5 / 4
                && w.p.count(it(sim::town::UPGRADES[k].0)) >= 5
                && w.order_upgrade(t)
            {
                self.did(day, format!("the {t} is made better"))
            }
        }
        // the best there is to wear
        let guard = |w: &World, slot| {
            w.p.worn
                .iter()
                .flatten()
                .filter_map(|i| sim::wear::wear(i.key()))
                .filter(|x| x.slot == slot)
                .map(|x| x.guard)
                .max()
                .unwrap_or(0)
        };
        for r in DATA.recipes.iter().filter(|r| r.forge) {
            let Some(x) = sim::wear::wear(r.out.key()) else { continue };
            if x.guard > guard(w, x.slot) && w.can_make(r) {
                w.make(r);
            }
        }
        for i in 0..w.p.inv.len() {
            let x = w.p.inv[i].as_ref().and_then(|s| sim::wear::wear(s.id.key()));
            if x.is_some_and(|x| x.guard > guard(w, x.slot)) {
                w.put_on(i);
            }
        }
        // the story of the four flames, and whoever has asked for something
        if let Some(i) = w.current_offer() {
            let o = &sim::town::OFFERS[i];
            let short: Vec<_> = o.items.iter().filter(|(k, n)| w.p.count(it(k)) < *n).copied().collect();
            let t = *self.short.entry(o.event.into()).or_insert(day);
            if !short.is_empty() && day > t + 21 {
                // somebody in town will have had one
                for (k, n) in &short {
                    self.done.push((day, format!("went round asking for {k}")));
                    self.put(w, k, *n)
                }
            }
            if o.items.iter().all(|(k, n)| w.p.count(it(k)) >= *n) {
                self.did(day, format!("the offering for {} after {} days", o.event, day - t));
                w.make_offering();
                return;
            }
        }
        for i in (0..w.requests.len()).rev() {
            let r = &w.requests[i];
            if w.p.count(r.item) > r.n {
                w.take_request(i);
                w.fill_request(i)
            }
        }
        while w.rank_claimed < w.rank() {
            w.claim_rank();
            self.did(day, format!("the town is rank {}", w.rank_claimed))
        }
        for i in 0..w.p.inv.len() {
            if w.p.inv[i].as_ref().is_some_and(|s| w.donatable(s)) {
                w.donate(i);
            }
        }
        while w.p.count(it("geode")) > 0 && w.p.gold > 500 && w.crack_geode() {}
        for (i, k) in sim::town::PERKS.iter().enumerate() {
            if !w.p.perk(k.id) && w.p.level(k.skill) >= k.level && w.p.essence >= k.cost {
                w.buy_perk(i);
            }
        }
        // dinner, if they know how
        if let Some(r) = DATA.recipes.iter().filter(|r| r.cooking && w.can_make(r)).max_by_key(|r| r.out.def().price) {
            w.make(r);
        }
        self.tidy(w);
        w.ev.clear();
    }
    fn put(&self, w: &mut World, k: &str, n: u32) {
        if n > 0 && w.p.count(it(k)) < 400 {
            w.p.give(Stack::new(it(k), n));
        }
    }
    /// A bag holds only so much. Two of anything is plenty, and the rest goes to market.
    fn tidy(&self, w: &mut World) {
        let wanted: Vec<&str> = w
            .current_offer()
            .into_iter()
            .flat_map(|i| sim::town::OFFERS[i].items.iter().map(|k| k.0))
            .chain(w.errands.iter().filter_map(|(id, (k, _))| match &sim::errand::errand(id).legs[*k as usize].step {
                sim::errand::Step::Bring(i, ..) => Some(i.key()),
                _ => None,
            }))
            .collect();
        let keep = |s: &Stack| {
            wanted.contains(&s.id.key())
                || matches!(s.id.def().cat, Cat::Tool | Cat::Quest | Cat::Seed)
                || ["wood", "stone", "fiber", "clay", "hardwood", "coal", "cloth"].contains(&s.id.key())
                || s.id.key().ends_with("_bar")
                || s.id.key().ends_with("_ore")
                || sim::wear::wear(s.id.key()).is_some()
        };
        for i in 0..w.p.inv.len() {
            let Some(s) = w.p.inv[i].clone() else { continue };
            if !keep(&s) && s.n > 4 {
                w.ship_slot(i, s.n - 4);
            }
        }
        let room = w.p.inv.iter().filter(|s| s.is_none()).count();
        if room < 5 {
            let mut v: Vec<(i32, usize)> =
                w.p.inv.iter().enumerate().filter_map(|(i, s)| s.as_ref().filter(|s| !keep(s)).map(|s| (s.price(), i))).collect();
            v.sort();
            for (_, i) in v.into_iter().take(8 - room) {
                let n = w.p.inv[i].as_ref().unwrap().n;
                if !w.ship_slot(i, n) {
                    w.p.inv[i] = None
                }
            }
        }
    }
    /// The fights that end a story are `harness fight`'s business: here they are only got through.
    pub fn bosses(w: &mut World) {
        let (x, y) = (w.p.x, w.p.y);
        let Some(m) = &mut w.mine else { return };
        if w.scene.is_none() && (m.floor == 100 || m.kind == sim::mine::FloorKind::Under) {
            for q in m.mons.iter_mut().filter(|q| !q.dead) {
                q.hp = q.hp.min(1);
                (q.x, q.y) = (x, y - 18.0)
            }
            w.p.health = w.p.max_health
        }
    }
    /// Writes up a day.
    pub fn night(&mut self, w: &World, day: u32) {
        for e in &w.seen_events {
            if !self.saw.contains_key(e) {
                self.saw.insert(e.clone(), day);
                *self.fresh.entry(day).or_default() += 50
            }
        }
        if day % 112 == 111 {
            self.year.push(format!(
                "year {}: gold {} ({:+}), rank {}, floor {}, museum {}/{}, friends {} (six hearts {}), animals {}, scenes {}/{}",
                day / 112 + 1,
                w.p.gold,
                w.p.gold - self.gold,
                w.rank(),
                w.deepest,
                w.museum.len(),
                World::museum_total(),
                w.npcs.iter().filter(|n| n.hearts() >= 2).count(),
                w.npcs.iter().filter(|n| n.hearts() >= 6).count(),
                w.animals.len(),
                w.seen_events.len(),
                DATA.events.len()
            ));
            self.gold = w.p.gold
        }
    }
    /// All of it, with the longest stretches in which nothing new happened.
    pub fn report(&self, w: &World) -> String {
        let mut o = self.year.join("\n") + "\n\nscenes by season\n";
        let days = w.day.max(1);
        for s in 0..=(days - 1) / 28 {
            let v: Vec<_> = self.saw.iter().filter(|e| e.1 / 28 == s).map(|e| format!("{} ({})", e.0, e.1 % 28 + 1)).collect();
            o += &format!("  y{} {:<6} {:>2}  {}\n", s / 4 + 1, sim::data::SEASONS[(s % 4) as usize], v.len(), v.join(", "))
        }
        let when: BTreeSet<u32> = self.saw.values().copied().collect();
        let mut gaps: Vec<(u32, u32)> = vec![];
        let mut last = 0;
        for d in when.iter().copied().chain([days]) {
            gaps.push((d - last, last));
            last = d
        }
        gaps.sort_by(|a, b| b.cmp(a));
        o += "\nlongest without a scene\n";
        for (n, d) in gaps.iter().take(12) {
            o += &format!("  {n} days from y{} {} {}\n", d / 112 + 1, sim::data::SEASONS[(d / 28 % 4) as usize], d % 28 + 1)
        }
        o += "\nnew lines heard, by year: ";
        for y in 0..=(days - 1) / 112 {
            let n: usize = self.said.values().filter(|v| v.first().is_some_and(|d| d / 112 == y)).count();
            let all: usize = self.said.values().flatten().filter(|d| **d / 112 == y).count();
            o += &format!(" y{} {n}/{all}", y + 1)
        }
        o += "\n\nsaid on the most days\n";
        let mut v: Vec<_> = self.said.iter().map(|(k, d)| (d.len(), k)).collect();
        v.sort_by(|a, b| b.cmp(a));
        for (n, (who, t)) in v.iter().take(30) {
            o += &format!("  {n:>3}x {who}: {}\n", t.chars().take(110).collect::<String>())
        }
        o += "\nlines by person: ";
        let mut by: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for ((who, _), d) in &self.said {
            let e = by.entry(who).or_default();
            e.0 += 1;
            e.1 += d.len()
        }
        for (who, (a, b)) in by {
            o += &format!("{who} {a}/{b}, ")
        }
        o += "\n\njobs still open:";
        for (id, (k, _)) in &w.errands {
            o += &format!(" {id} {}/{}", k + 1, sim::errand::errand(id).legs.len())
        }
        o += "\nquests still open: ";
        o += &w.quests.join(" ");
        o += "\n\nnever seen\n";
        for e in DATA.events.iter().filter(|e| !w.seen_events.contains(&e.id)) {
            o += &format!("  {} {}\n", e.id, e.conds.iter().map(|c| c.join(" ")).collect::<Vec<_>>().join("; "))
        }
        let never: Vec<&str> = DATA.items.iter().filter(|d| !w.collection.contains_key(&d.id)).map(|d| d.id.as_str()).collect();
        o += &format!("\nnever had ({} of {}): {}\n\nthe long game\n", never.len(), DATA.items.len(), never.join(" "));
        for (d, s) in &self.done {
            o += &format!("  y{} {} {}: {s}\n", d / 112 + 1, sim::data::SEASONS[(d / 28 % 4) as usize], d % 28 + 1)
        }
        o
    }
}

/// `harness decade [--years N] [--seed K] [--seeds N]`: each writes `out/decade/<seed>.txt` as it goes.
pub fn run(a: &[String]) -> usize {
    let num = |k: &str, d: u64| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)?.parse().ok()).unwrap_or(d);
    let (first, n, years) = (num("--seed", 1), num("--seeds", 1), num("--years", 10) as u32);
    let days = num("--days", 0) as u32 + if a.iter().any(|x| x == "--days") { 0 } else { years * 112 };
    std::fs::create_dir_all("out/decade").unwrap();
    std::thread::scope(|s| {
        let h: Vec<_> = (first..first + n)
            .map(|k| {
                s.spawn(move || {
                    let mut f = std::fs::File::create(format!("out/decade/{k}.txt")).unwrap();
                    let p: Player = live_with(k, days, |l| _ = writeln!(f, "{l}"));
                    let t = format!("{}\n\n{}", p.report(), p.long.as_ref().unwrap().report(&p.r.g.w));
                    writeln!(f, "\n{t}").unwrap();
                    println!("--- seed {k}\n{t}");
                    p.wrong.len()
                })
            })
            .collect();
        h.into_iter().map(|h| h.join().unwrap_or(1)).sum()
    })
}
