//! The journal: everything you've said you would do, told the same way wherever it came from.
//!
//! A job that is finished counts at once, and the story moves on. What it pays waits in the journal until you collect it.
use crate::data::*;
use crate::errand::{errand, Errand, Step};
use crate::map::*;
use crate::town::OFFERS;
use crate::works::{site, Stage};
use crate::world::*;

/// Which part of the journal a job belongs in, in the order they are listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sort {
    Story,
    Town,
    Neighbour,
    Request,
    First,
}
/// One thing to do: what it is, whether it has been done, and how many of how many.
#[derive(Clone, Debug)]
pub struct Part {
    pub text: String,
    pub done: bool,
    pub of: Option<(u32, u32)>,
    pub item: Option<ItemId>,
}
/// A line in the journal, wherever it came from: the story, a neighbour's notice, or a card on the board.
#[derive(Clone, Debug)]
pub struct Job {
    pub id: String,
    pub sort: Sort,
    pub title: String,
    pub who: Option<usize>,
    /// What to do now, or, once it's over, what happened.
    pub text: String,
    pub parts: Vec<Part>,
    /// How many, out of how many.
    pub of: Option<(u32, u32)>,
    pub reward: Vec<(String, u32)>,
    /// Finished, and waiting to be collected.
    pub ready: bool,
    pub done: bool,
}

/// Longer stories whose steps are jobs of their own.
pub const PARTS: &[(&str, &[&str])] = &[
    ("varley", &["var_ask", "var_deed", "var_hat"]),
    ("vault", &["vault_key", "testament"]),
    ("temple", &["temple"]),
    ("hush", &["hush_way", "whispers"]),
    ("hunter", &["hunter"]),
    ("fen", &["fen_way", "fen_posts", "fen_boat"]),
    ("sluice", &["sluice_way"]),
];

pub fn quest(id: &str) -> Option<&'static QuestDef> {
    DATA.quests.iter().find(|q| q.id == id)
}
/// What a quest or a neighbour's job pays.
pub fn pay(id: &str) -> Vec<(String, u32)> {
    match id.strip_prefix("errand_") {
        Some(e) => errand(e).reward.clone(),
        None => quest(id)
            .map(|q| q.reward.split(',').filter_map(|p| p.split_once(':')).map(|(k, n)| (k.into(), n.parse().unwrap())).collect())
            .unwrap_or_default(),
    }
}
fn needed(k: &str) -> bool {
    k != "g" && it(k).def().cat == Cat::Quest
}
/// The longer story that a neighbour's job is part of.
fn part_of(e: &str) -> Option<&'static str> {
    PARTS.iter().find(|p| p.1.contains(&e)).map(|p| p.0)
}

impl World {
    /// Put a finished job's pay by, and say so.
    pub(crate) fn earned(&mut self, id: &str, title: &str) {
        // a story never waits for somebody to open the journal: what it needs is handed over at once
        let (keys, rest): (Vec<_>, Vec<_>) = pay(id).into_iter().partition(|p| needed(&p.0));
        for (k, n) in keys {
            self.give(Stack::new(it(&k), n))
        }
        if !rest.is_empty() {
            self.rewards.push(id.into())
        }
        self.ev.push(Ev::Finished(title.into(), !rest.is_empty()));
        self.sfx("fanfare")
    }
    /// Collect what a finished job pays. False if there is nothing waiting.
    pub fn collect(&mut self, id: &str) -> bool {
        let Some(k) = self.rewards.iter().position(|r| r == id) else { return false };
        self.rewards.remove(k);
        for (k, n) in pay(id).into_iter().filter(|p| !needed(&p.0)) {
            if k == "g" {
                self.p.gold += n as i64;
                self.toast(format!("+{n}g"))
            } else {
                self.give(Stack::new(it(&k), n))
            }
        }
        self.sfx("coin");
        true
    }
    /// A neighbour's notice as the journal shows it.
    fn errand_job(&self, e: &Errand) -> Job {
        let at = self.errands.get(&e.id).map(|v| v.0 as usize);
        let past = at.unwrap_or(e.legs.len());
        let mut parts: Vec<Part> =
            e.legs[..past].iter().map(|l| Part { text: l.journal.clone(), done: true, of: None, item: None }).collect();
        let mut of = None;
        if let Some(l) = at.and_then(|k| e.legs.get(k)) {
            of = matches!(l.step, Step::Bring(..) | Step::Count(..)).then(|| self.leg_progress(&e.id));
            let item = if let Step::Bring(i, ..) = l.step { Some(i) } else { None };
            parts.push(Part { text: l.journal.clone(), done: false, of, item })
        }
        let id = format!("errand_{}", e.id);
        Job {
            sort: if part_of(&e.id).is_some() { Sort::Story } else { Sort::Neighbour },
            title: e.title.clone(),
            who: Some(e.giver),
            text: e.notice.clone(),
            parts,
            of,
            reward: e.reward.clone(),
            ready: self.rewards.contains(&id),
            done: at.is_none(),
            id,
        }
    }
    /// One of `quests.txt` as the journal shows it.
    fn quest_job(&self, q: &QuestDef) -> Job {
        let done = self.quests_done.contains(&q.id);
        let mut parts = vec![];
        let need = |text: &str, item: Option<ItemId>, have: u32, n: u32| Part {
            text: text.into(),
            done: have >= n,
            of: Some((have.min(n), n)),
            item,
        };
        let mut of = Some(self.quest_progress(q)).filter(|p| p.1 > 1);
        if !done {
            if let Some(o) = OFFERS.iter().find(|o| q.goal.1 == o.event) {
                for (k, n) in o.items {
                    parts.push(need(&it(k).def().name, Some(it(k)), self.p.count(it(k)), *n))
                }
                of = None
            }
            if let Some(s) = q.id.strip_prefix("work_").and_then(site) {
                match self.stage(s.id) {
                    Stage::Broken => {
                        for (k, (i, n)) in World::work_needs(s).into_iter().enumerate() {
                            let name = i.map_or("Gold".to_string(), |i| i.def().name.clone());
                            parts.push(need(&name, i, self.work_given(s, k), n))
                        }
                    }
                    _ => parts.push(Part { text: "The builders are at work.".into(), done: false, of: None, item: None }),
                }
            }
        }
        for e in PARTS.iter().filter(|p| p.0 == q.id).flat_map(|p| p.1) {
            let j = self.errand_job(errand(e));
            if self.errand_done(e) {
                parts.push(Part { text: j.title, done: true, of: None, item: None })
            } else if self.errands.contains_key(*e) {
                parts.extend(j.parts.into_iter().filter(|p| !p.done))
            }
        }
        Job {
            id: q.id.clone(),
            sort: match q.kind.as_str() {
                "story" | "tale" => Sort::Story,
                "town" => Sort::Town,
                _ => Sort::First,
            },
            title: q.title.clone(),
            who: None,
            text: if done && !q.told.is_empty() { q.told.clone() } else { q.desc.clone() },
            parts,
            of,
            reward: pay(&q.id),
            ready: self.rewards.contains(&q.id),
            done,
        }
    }
    /// The journal's line with this id, which begins with `errand_` or `request_` unless it is from `quests.txt`.
    pub fn job(&self, id: &str) -> Option<Job> {
        if let Some(e) = id.strip_prefix("errand_") {
            return (self.errands.contains_key(e) || self.errand_done(e)).then(|| self.errand_job(errand(e)));
        }
        if let Some(n) = id.strip_prefix("request_") {
            return self.jobs().into_iter().find(|j| j.id == format!("request_{n}"));
        }
        quest(id).filter(|q| self.quests.contains(&q.id) || self.quests_done.contains(&q.id)).map(|q| self.quest_job(q))
    }
    /// Everything in hand: first what is waiting to be collected, then by kind.
    pub fn jobs(&self) -> Vec<Job> {
        let mut v: Vec<Job> = self.rewards.iter().filter_map(|id| self.job(id)).collect();
        v.extend(DATA.quests.iter().filter(|q| self.quests.contains(&q.id)).map(|q| self.quest_job(q)));
        // a step of a longer story is told there
        let apart = |e: &str| part_of(e).is_none_or(|q| !self.quests.iter().any(|x| x == q));
        v.extend(self.errands.keys().filter(|e| apart(e)).map(|e| self.errand_job(errand(e))));
        v.extend(self.requests.iter().filter(|r| r.taken).map(|r| Job {
            id: format!("request_{}", DATA.npcs[r.npc].id),
            sort: Sort::Request,
            title: r.item.def().name.clone(),
            who: Some(r.npc),
            text: r.text.clone(),
            parts: vec![
                Part {
                    text: r.item.def().name.clone(),
                    done: self.p.count(r.item) >= r.n,
                    of: Some((self.p.count(r.item).min(r.n), r.n)),
                    item: Some(r.item),
                },
                Part { text: format!("Take it to {}.", DATA.npcs[r.npc].first), done: false, of: None, item: None },
                Part { text: format!("Until {}.", date(r.until)), done: false, of: None, item: None },
            ],
            of: Some((self.p.count(r.item).min(r.n), r.n)),
            reward: vec![("g".into(), r.gold as u32)],
            ready: false,
            done: false,
        }));
        v.sort_by_key(|j| (!j.ready, j.sort));
        v
    }
    /// Everything finished and collected: the stories in the order they're told, and then the rest.
    pub fn finished(&self, stories: bool) -> Vec<Job> {
        let over = |id: &String| self.quests_done.contains(id) && !self.rewards.contains(id);
        let mut v: Vec<Job> =
            DATA.quests.iter().filter(|q| q.story == stories && over(&q.id)).map(|q| self.quest_job(q)).collect();
        v.extend(
            crate::errand::ERRANDS
                .iter()
                .filter(|e| part_of(&e.id).is_none() && !stories && over(&format!("errand_{}", e.id)))
                .map(|e| self.errand_job(e)),
        );
        v
    }
    /// Where to go for a job, as a place out of doors: to whom, to the shrine, or to the building site.
    pub fn job_at(&self, id: &str) -> Option<(MapId, f32, f32)> {
        let tile = |m: MapId, x: i32, y: i32| Some((m, x as f32 * TILE + 8.0, y as f32 * TILE + 8.0));
        let leg = |e: &str| {
            let (e, k) = (errand(e), self.errands.get(e)?.0 as usize);
            match &e.legs[k].step {
                Step::Go(s) => resolve_spot(s).and_then(|(m, x, y)| tile(m, x, y)),
                _ => e.with(k).map(|i| (self.npcs[i].map, self.npcs[i].x, self.npcs[i].y)),
            }
        };
        let at = if let Some(e) = id.strip_prefix("errand_") {
            leg(e)
        } else if let Some(n) = id.strip_prefix("request_") {
            npc_ix(n).map(|i| (self.npcs[i].map, self.npcs[i].x, self.npcs[i].y))
        } else if let Some(s) = id.strip_prefix("work_").and_then(site) {
            tile(s.map, s.sign.0, s.sign.1)
        } else if let Some(p) = PARTS.iter().find(|p| p.0 == id) {
            p.1.iter().find(|e| self.errands.contains_key(**e)).and_then(|e| leg(e))
        } else {
            match id {
                "act1" | "act2" | "act3" | "act4" => resolve_spot("forest.shrine").and_then(|(m, x, y)| tile(m, x, y)),
                "act5" => resolve_spot("mountain.mine_door").and_then(|(m, x, y)| tile(m, x, y)),
                "start_rod" => npc_ix("maren").map(|i| (self.npcs[i].map, self.npcs[i].x, self.npcs[i].y)),
                _ => None,
            }
        }?;
        at_the_door(at)
    }
}

/// Somebody indoors is behind a door, and that is what a map can show.
pub fn at_the_door(mut at: (MapId, f32, f32)) -> Option<(MapId, f32, f32)> {
    for _ in 0..3 {
        if at.0.outdoor() {
            break;
        }
        let w = static_map(at.0).warps.iter().min_by_key(|w| !w.to.outdoor())?;
        at = (w.to, w.tx as f32 * TILE + 8.0, w.ty as f32 * TILE + 8.0)
    }
    Some(at)
}

pub fn date(d: u32) -> String {
    format!("{} {}", SEASONS[(d / 28 % 4) as usize], d % 28 + 1)
}
