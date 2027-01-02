//! The lamplighter's round: every street lamp in the town, one at a time, by a man with a ladder.
use crate::data::*;
use crate::map::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// When he takes the ladder down off its hook.
pub const DUSK: f32 = 950.0;
/// How long he is up the ladder, in seconds.
const CLIMB: f32 = 1.8;
/// Minutes the whole round takes, from the first lamp to the last.
const ROUND: f32 = 245.0;
/// Before the lamps are mended he keeps one in this many going, with string.
const KEPT: usize = 5;
/// The one by the graveyard gate that he never lights.
pub const DEAD: (i32, i32) = (17, 24);

/// Silas's round of the street lamps.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lamps {
    /// The lamps burning tonight.
    pub lit: std::collections::BTreeSet<usize>,
    /// The evening those belong to.
    pub day: u32,
    /// Seconds he has been up the ladder at this lamp.
    #[serde(skip)]
    pub climb: f32,
    #[serde(skip)]
    last: f32,
}

/// Every street lamp, in the order of the round: from his own door to whichever is nearest next.
pub static ROUTE: LazyLock<Vec<(i32, i32)>> = LazyLock::new(|| {
    let m = static_map(MapId::Town);
    let mut left: Vec<(i32, i32)> = m.props.iter().filter(|p| p.kind == "lamppost").map(|p| (p.x, p.y)).collect();
    let mut at = m.spots["lodge"];
    let mut v = vec![];
    while let Some(k) = (0..left.len()).min_by_key(|k| (left[*k].0 - at.0).abs() + (left[*k].1 - at.1).abs()) {
        at = left.remove(k);
        v.push(at)
    }
    v
});
/// Where he stands the ladder: below the lamp, or whichever side of it is clear.
pub fn foot(k: usize) -> (i32, i32) {
    let m = static_map(MapId::Town);
    let (x, y) = ROUTE[k];
    [(0, 1), (-1, 0), (1, 0), (0, -1)]
        .map(|d| (x + d.0, y + d.1))
        .into_iter()
        .find(|p| !m.is_solid(p.0, p.1) && m.at(p.0, p.1) != G::Water)
        .unwrap_or((x, y + 1))
}

impl Lamps {
    /// As they were in a save, which goes on from this minute.
    pub(crate) fn at(self, min: f32) -> Lamps {
        Lamps { last: min, ..self }
    }
}

impl World {
    /// Whether he has this one on his round tonight.
    fn on_round(&self, k: usize) -> bool {
        if ROUTE[k] == DEAD {
            return self.flag("vault_done");
        }
        self.stage("lamps") == crate::works::Stage::Done || k % KEPT == 2
    }
    fn round(&self) -> Vec<usize> {
        (0..ROUTE.len()).filter(|k| self.on_round(*k)).collect()
    }
    /// Is the street lamp on this tile a working one, and is it burning?
    pub fn street_lamp(&self, x: i32, y: i32) -> (bool, bool) {
        let Some(k) = ROUTE.iter().position(|p| *p == (x, y)) else { return (true, true) };
        let works = self.on_round(k);
        (works, works && self.lamps.day == self.day && self.lamps.lit.contains(&k))
    }
    /// The next lamp on the round, if it is time and there are any left.
    pub(crate) fn next_lamp(&self, now: u32) -> Option<usize> {
        if (now as f32) < DUSK {
            return None;
        }
        let tonight = self.lamps.day == self.day;
        self.round().into_iter().find(|k| !(tonight && self.lamps.lit.contains(k)))
    }
    /// What would be burning by now, had everybody been watching: for when the clock jumps.
    pub(crate) fn light_up(&mut self) {
        if self.lamps.day != self.day {
            self.lamps.lit.clear();
            self.lamps.day = self.day
        }
        let all = self.round();
        let due = ((self.min - DUSK) / ROUND * all.len() as f32).clamp(0.0, all.len() as f32) as usize;
        self.lamps.lit.extend(&all[..due]);
        self.lamps.last = self.min
    }
    /// The one that he always does himself.
    pub(crate) fn last_of_round(&self) -> Option<usize> {
        self.round().last().copied()
    }
    /// Somebody else has lit this one. If he was on his way to it he goes on to the next.
    pub(crate) fn lit_by_hand(&mut self, k: usize) {
        self.lamps.lit.insert(k);
        if let Some(i) = npc_ix("silas").filter(|i| self.npcs[*i].goal == format!("town.lamp{k}")) {
            self.lamps.climb = 0.0;
            self.schedule_npc(i)
        }
    }
    /// Lights the lamp he is standing at, once he has been up it for long enough.
    pub(crate) fn tick_lamps(&mut self, dt: f32) {
        if self.lamps.day != self.day || (self.min - self.lamps.last).abs() > 30.0 {
            self.light_up()
        }
        self.lamps.last = self.min;
        let Some(i) = npc_ix("silas") else { return };
        let n = &self.npcs[i];
        let Some(k) = n.goal.strip_prefix("town.lamp").and_then(|k| k.parse::<usize>().ok()) else {
            self.lamps.climb = 0.0;
            return;
        };
        if !n.path.is_empty() || n.pause > 0.0 || n.map != MapId::Town {
            self.lamps.climb = 0.0;
            return;
        }
        self.lamps.climb += dt;
        if self.lamps.climb < CLIMB {
            return;
        }
        self.lamps.climb = 0.0;
        self.lamps.lit.insert(k);
        if self.p.map == MapId::Town && (self.p.x - n.x).hypot(self.p.y - n.y) < 130.0 {
            self.sfx("lamp")
        }
        self.schedule_npc(i)
    }
}
