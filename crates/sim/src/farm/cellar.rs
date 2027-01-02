//! The cellar under the farmhouse, and the casks in it: what you leave there gets better, slowly.
use super::*;
use crate::player::{CELLAR_PLOT, CELLAR_STEPS};

/// Nights in the cask before it's silver, then from silver to gold, and from gold to lucent.
pub const AGE: [u32; 3] = [7, 14, 28];
/// How many of one thing go in a cask.
pub const CASKFUL: u32 = 6;
/// What's worth leaving.
pub const AGES: [&str; 6] = ["wine", "hill_wine", "juice", "cheese", "goat_cheese", "dandelion_wine"];
/// The casks Bram leaves behind him.
const FIRST: [(i32, i32); 4] = [(9, 2), (10, 2), (13, 2), (14, 2)];

/// What Bram asks for digging it: gold, goods and days.
pub fn cost() -> (i64, Vec<(&'static str, u32)>, u32) {
    (12000, vec![("stone", 200), ("wood", 150), ("iron_bar", 4)], 3)
}

const DAY: f32 = 1440.0;

impl World {
    /// Something of the player's own stands where the hatch would go.
    pub fn hatch_in_way(&self) -> bool {
        let (x, y, w, h) = CELLAR_PLOT;
        (0..h).any(|b| (0..w).any(|a| self.obj(MapId::Farm, x + a, y + b).is_some_and(|o| o.placed())))
    }
    /// Bram has finished: the hatch is up, and there are casks standing ready.
    pub fn dig_cellar(&mut self) {
        let (x, y, w, h) = CELLAR_PLOT;
        for (a, b) in (0..h).flat_map(|b| (0..w).map(move |a| (x + a, y + b))) {
            if let Some(c) = self.soil.remove(&(a, b)).and_then(|s| s.crop) {
                self.give(Stack::new(c.def().seeds, 1))
            }
            if let Some(o) = self.objs.get_mut(&MapId::Farm).and_then(|o| o.remove(&(a, b))) {
                if o.placed() {
                    // put down there while he was digging: it goes to the foot of the steps
                    let t = (0..40)
                        .map(|k| (CELLAR_STEPS.0 - 3 + k % 8, CELLAR_STEPS.1 + 3 + k / 8))
                        .find(|t| self.obj(MapId::Cellar, t.0, t.1).is_none());
                    if let Some(t) = t {
                        self.put(MapId::Cellar, t.0, t.1, o)
                    }
                }
            }
        }
        self.cellar = true;
        for (x, y) in FIRST {
            self.put(MapId::Cellar, x, y, Obj::Machine { id: it("cask"), input: None, out: None, left: 0.0 })
        }
    }

    /// What's in a cask is `input` as it went in, `out` as it is by now if it has gained anything, and `left` until it
    /// gains again.
    pub(super) fn work_cask(&mut self, x: i32, y: i32) {
        let m = self.p.map;
        let Some(Obj::Machine { id, input, out, left }) = self.obj(m, x, y).cloned() else { return };
        if let Some(o) = out {
            if !self.p.has_room(&o) {
                return self.toast("Your bag is full.");
            }
            self.put(m, x, y, Obj::Machine { id, input: None, out: None, left: 0.0 });
            self.count("aged", o.n);
            self.xp(S_COOK, 8 * o.q as u32);
            self.give(o);
            return self.sfx("pickup");
        }
        if let Some(s) = input {
            let n = (left / DAY).ceil().max(1.0) as u32;
            let what = crate::lang::tr(["silver", "gold", "lucent"][s.q.min(2) as usize]);
            return self.toast(if n == 1 {
                format!("It'll be {what} by tomorrow.")
            } else {
                format!("It'll be {what} in {n} days.")
            });
        }
        let Some(h) = self.p.held().cloned().filter(|h| AGES.contains(&h.id.key())) else {
            return self.toast(machine_help("cask"));
        };
        if h.q >= 3 {
            return self.toast("It can't get any better than it is.");
        }
        let n = h.n.min(CASKFUL);
        self.p.take_held(n);
        let left = AGE[h.q as usize] as f32 * DAY;
        self.put(m, x, y, Obj::Machine { id, input: Some(Stack { n, ..h }), out: None, left });
        self.sfx("place");
        self.fx("puff", x, y)
    }

    /// A night in the cellar. Each step up in quality takes longer than the last.
    pub(super) fn age_casks(&mut self) {
        for o in self.objs.get_mut(&MapId::Cellar).into_iter().flat_map(|o| o.values_mut()) {
            let Obj::Machine { id, input: Some(s), out, left } = o else { continue };
            if id.key() != "cask" || *left <= 0.0 {
                continue;
            }
            *left -= DAY;
            if *left <= 0.0 {
                let q = out.as_ref().map_or(s.q, |o| o.q) + 1;
                *out = Some(Stack { q, ..s.clone() });
                *left = if q < 3 { AGE[q as usize] as f32 * DAY } else { 0.0 }
            }
        }
    }
}
