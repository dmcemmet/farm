//! The small necessities: a wash in the morning, a bath before bed, a bite at noon, and the door with the heart cut in it.
use crate::data::*;
use crate::map::*;
use crate::rng::Rng;
use crate::world::*;

/// Who keeps which shop, and when the counter is open.
pub struct Trade {
    pub map: MapId,
    /// Any one of these will do.
    pub keepers: &'static [&'static str],
    pub from: u32,
    pub to: u32,
    /// The weekday they take off, Monday being 0.
    pub off: Option<usize>,
}
const fn t(map: MapId, keepers: &'static [&'static str], from: u32, to: u32, off: Option<usize>) -> Trade {
    Trade { map, keepers, from, to, off }
}
/// The shops: who serves there, from when till when, and the weekday they close, with Monday as 0.
pub const TRADES: [Trade; 12] = [
    t(MapId::Store, &["mina"], 540, 1020, Some(2)),
    t(MapId::Inn, &["dot", "gus", "toby"], 540, 1380, None),
    t(MapId::Smithy, &["emeric"], 540, 1020, None),
    t(MapId::Carpenter, &["bram"], 540, 1020, Some(6)),
    t(MapId::Ranch, &["hollis"], 540, 1020, None),
    t(MapId::Clinic, &["linnea"], 540, 1020, None),
    t(MapId::Museum, &["juniper"], 540, 1020, Some(6)),
    t(MapId::Tearoom, &["wren"], 540, 1020, Some(0)),
    t(MapId::Harbour, &["ottilie"], 540, 1020, Some(6)),
    t(MapId::Bakery, &["toby"], 540, 1020, None),
    t(MapId::Florist, &["magnus"], 540, 1020, Some(6)),
    t(MapId::PostOffice, &["rufus"], 600, 1020, Some(6)),
];
pub fn trade(m: MapId) -> Option<&'static Trade> {
    TRADES.iter().find(|t| t.map == m)
}

fn room(m: &str, r: &str) -> Option<String> {
    let s = format!("{m}.{r}");
    resolve_spot(&s).map(|_| s)
}

impl World {
    /// Something that can't wait, in place of whatever the timetable says.
    pub(crate) fn habit(&self, i: usize, now: u32, goal: &str) -> Option<String> {
        let d = &DATA.npcs[i];
        let home = d.home.split('.').next().unwrap();
        // where the day's work is, or home
        let here = goal.split('.').next().unwrap();
        let within = |a: u32, n: u32| (a..a + n).contains(&now);
        let roll = |k: u64| Rng::mix(&[self.seed, self.day as u64, k]);
        // the household takes turns
        let turn = DATA.npcs[..i].iter().filter(|n| n.home.split('.').next() == Some(home)).count() as u32;
        let shop = TRADES
            .iter()
            .find(|t| t.keepers[0] == d.id && t.map.key() == here && t.map != MapId::Inn && (t.from..t.to).contains(&now));
        if let Some(t) = shop {
            // nobody walks out on a customer
            if self.p.map == t.map {
                return None;
            }
            let mut r = roll(i as u64 * 7 + 1);
            let (noon, wc) = (730 + r.below(60) as u32, [620, 870][r.below(2)] + r.below(80) as u32);
            if r.below(100) < 80 && within(noon, 30) {
                if let Some(s) = room(here, "table").or_else(|| room(here, "table1")).or_else(|| room(here, "reading")) {
                    return Some(s);
                }
            }
            return if r.below(100) < 70 && within(wc, 15) { room(here, "wc") } else { None };
        }
        if here != home {
            return None;
        }
        let s = self.sched_for(i);
        let up = if s[0].1.starts_with(&format!("{home}.")) && s.get(1).is_none_or(|e| e.0 > 410 + turn * 20) {
            s[0].0.max(390) + turn * 20
        } else {
            s[0].0.saturating_sub(40)
        };
        if within(up, 15) {
            return room(home, "wash");
        }
        // a bath every other evening, as soon as they are in for the night
        let soak = |from: u32| {
            let inside = (if d.id == "silas" { 1300 } else { 1080 }..1560)
                .step_by(10)
                .find(|t| self.timetable(i, *t).is_some_and(|g| g.starts_with(&format!("{home}."))));
            inside.is_some_and(|t| (if t >= 1380 { t + 5 } else { t + 15 + turn * 35 }..).take(30).any(|t| t == from))
        };
        // anybody who is off before sunrise washes when they come in
        let odd = (self.day + i as u32) % 2 == 1;
        if now >= 1080 && odd && up < 360 && soak(now) {
            return room(home, "wash");
        }
        if now >= 1080 && !odd && soak(now) {
            return room(home, "bath");
        }
        let mut r = roll(d.home.len() as u64 * 31 + d.home.as_bytes()[0] as u64);
        let (a, b) = (600 + r.below(60) as u32 + turn * 17, 1110 + r.below(50) as u32 + turn * 17);
        if within(a, 12) || within(b, 12) {
            return room(home, "wc");
        }
        None
    }
    /// Whoever keeps this shop has shut the door for a few minutes, and means to come back.
    pub fn back_soon(&self, m: MapId) -> bool {
        let Some(t) = trade(m).filter(|t| t.map != MapId::Inn) else { return false };
        let now = self.min as u32;
        if self.p.map == m || !(t.from..t.to).contains(&now) || t.off == Some(self.weekday()) {
            return false;
        }
        let Some(i) = npc_ix(t.keepers[0]).filter(|i| !self.npc_hidden(*i) && self.p.spouse != Some(*i)) else { return false };
        self.timetable(i, now).is_some_and(|g| self.habit(i, now, &g).is_some()) && self.festival_today().is_none()
    }
    /// Behind a door, or a curtain, where nobody looks.
    pub fn private(&self, i: usize) -> bool {
        matches!(self.doing(i), Some((crate::life::Doing::Privy | crate::life::Doing::Bathe, _)))
    }
    /// Is there anybody in this stall, or behind this curtain?
    pub fn occupied(&self, m: MapId, x: i32, y: i32) -> bool {
        (0..self.npcs.len()).any(|i| {
            let n = &self.npcs[i];
            n.map == m && (n.tile().0 - x).abs() <= 1 && (n.tile().1 - y).abs() <= 1 && self.private(i)
        })
    }
}
