//! The board in the square: who wants what fetched, and for how long the card stays up.
//!
//! A card can be taken for two days. If nobody takes it, it comes down, and goes up again some days later.
use crate::data::*;
use crate::mine::{MONSTERS, RARE};
use crate::rng::Rng;
use crate::world::*;

/// How many days a card stays on a board for somebody to take.
pub const UP: u32 = 2;
/// How many days it is before a notice nobody took is tried again.
pub const REST: u32 = 5;
/// Cards from the town at large, besides the orders.
const CARDS: usize = 3;
/// The one who orders flowers, and nothing but flowers.
pub const FLORIST: &str = "magnus";
/// The one who pays for the odd bits of monsters.
pub const WANDERER: &str = "gideon";
fn orders(npc: usize) -> bool {
    matches!(DATA.npcs[npc].id.as_str(), FLORIST | WANDERER)
}

/// What grows wild in a season and would do in a vase.
pub fn wild_flowers(season: usize) -> Vec<ItemId> {
    crate::farm::FORAGE[season].iter().map(|i| it(i)).filter(|i| i.def().shape == "flower").collect()
}
/// What can be sown for a vase in a season.
pub fn grown_flowers(season: usize) -> Vec<&'static CropDef> {
    DATA.crops.iter().filter(|c| c.seasons[season] && c.form == "flower" && c.seed_price > 0).collect()
}

impl World {
    /// Every morning: what ran out comes off the board, what nobody took rests, and something new may go up.
    pub fn roll_requests(&mut self) {
        let (day, season) = (self.day, self.season());
        let mut r = Rng::mix(&[self.seed, day as u64, 51]);
        for mut q in std::mem::take(&mut self.requests) {
            if !q.taken && DATA.npcs[q.npc].id == FLORIST && q.born / 28 != day / 28 {
                // last season's flowers
            } else if q.until >= day {
                self.requests.push(q)
            } else if !q.taken {
                q.until = day + 2 + r.below(3) as u32;
                self.shelf.push(q)
            }
        }
        // what only a season can give isn't asked for in the next one
        self.shelf.retain(|q| q.until.max(day) / 28 == q.born / 28 || DATA.npcs[q.npc].id == WANDERER);
        let ordinary = |w: &World| w.requests.iter().filter(|q| !orders(q.npc)).count();
        while let Some(k) =
            self.shelf.iter().position(|q| q.until <= day && (orders(q.npc) || ordinary(self) < CARDS) && !self.npc_hidden(q.npc))
        {
            let mut q = self.shelf.remove(k);
            q.until = day + UP - 1;
            self.requests.push(q)
        }
        self.order_flowers(&mut r);
        self.order_parts(&mut r);
        let want = if day == 0 {
            2
        } else if ordinary(self) < CARDS && r.chance(0.65) {
            1
        } else {
            0
        };
        for _ in 0..want {
            let mut pool: Vec<(ItemId, u32)> = vec![(it("wood"), 15), (it("stone"), 15), (it("fiber"), 10)];
            for c in DATA.crops.iter().filter(|c| c.seasons[season] && c.days() <= 9 && c.seed_price > 0 && day % 28 >= 5) {
                pool.push((c.item, 3))
            }
            for f in DATA.fish.iter().filter(|f| f.seasons[season] && f.difficulty < 50 && !f.places.iter().any(|p| p == "mine"))
            {
                pool.push((f.item, 1))
            }
            let forage: &[&str] = [
                &["wild_leek", "dandelion", "violet", "primrose", "wild_strawberry"],
                &["wild_grape", "sweet_pea", "spiceberry", "bilberry", "field_poppy"],
                &["hazelnut", "blackberry", "elderberry", "rose_hip", "crab_apple"],
                &["winter_fern", "frost_berry", "crocus", "rowan_berry", "witch_hazel"],
            ][season];
            for f in forage {
                pool.push((it(f), 2))
            }
            if self.deepest > 5 {
                pool.push((it("copper_ore"), 8));
                pool.push((it("slime_goo"), 5))
            }
            if self.deepest > 22 {
                pool.push((it("iron_bar"), 1))
            }
            let (item, n) = r.pick(&pool);
            let npcs: Vec<usize> = (0..DATA.npcs.len())
                .filter(|i| {
                    !matches!(DATA.npcs[*i].id.as_str(), "vesper" | "isolde" | "zephyrine" | "varley" | FLORIST | WANDERER)
                        && !self.not_arrived(&DATA.npcs[*i].id)
                })
                .filter(|i| !self.requests.iter().chain(&self.shelf).any(|q| q.npc == *i))
                .collect();
            let npc = r.pick(&npcs);
            let mut gold = (item.def().price.max(4) as i64 * n as i64 * 5 / 2).max(80) + 40;
            if self.rank() >= 7 {
                gold = gold * 5 / 4
            }
            let said = [
                "It's for a surprise. Please don't ask.",
                "I'd get it myself, but my knees have resigned.",
                "Dinner depends on it. No pressure. Some pressure.",
                "You'd be doing me a real kindness.",
                "Good coin, and my undying gratitude.",
            ];
            let fresh: Vec<&str> = said.into_iter().filter(|s| !self.requests.iter().any(|q| q.text == *s)).collect();
            let text = r.pick(if fresh.is_empty() { &said[..] } else { &fresh });
            self.requests.push(Request {
                npc,
                item,
                n,
                gold,
                renown: 20,
                until: day + UP - 1,
                days: 3 + r.below(3) as u32,
                born: day,
                text: text.into(),
                taken: false,
            });
        }
    }

    /// Magnus sells what is in season and nothing else, so he asks for that: one week out of the hedges, the next out of a field.
    fn order_flowers(&mut self, r: &mut Rng) {
        let Some(i) = npc_ix(FLORIST).filter(|i| self.npcs[*i].met) else { return };
        // a card that nobody took doesn't stop him from asking for something else meanwhile
        if self.requests.iter().any(|q| q.npc == i) || self.shelf.iter().filter(|q| q.npc == i).count() > 1 || !r.chance(0.5) {
            return;
        }
        let (season, left) = (self.season(), 27 - self.day % 28);
        let wild = self.stat("flower_orders") % 2 == 0;
        let (item, n, days, said) =
            if wild && left >= 3 {
                let item = r.pick(&wild_flowers(season));
                (item, 2 + r.below(3) as u32, 5, [
                "They're growing all over, and they're better than anything I could order. Only leave some for next year.",
                "A christening on Sunday. The grandmother asked for whatever was by the road on the day that she was born.",
                "Somebody asked me for a bunch like the one that their dad used to pick. So it can't come out of a garden.",
            ])
            } else {
                // there has to be time for a seed to come up
                let v: Vec<_> = grown_flowers(season).into_iter().filter(|c| c.days() + 2 <= left).collect();
                if v.is_empty() {
                    return;
                }
                let c = r.pick(&v);
                (
                    c.item,
                    2 + r.below(3) as u32,
                    c.days() + 4,
                    [
                        "Mine came up with one leaf between them. If you've got the ground for it, I've got the vase.",
                        "For the window. I'd like people to walk past and remember what month it is.",
                        "There's time to grow them, if you start this week. I've never minded waiting for a flower.",
                    ],
                )
            };
        self.stats.insert("flower_orders".into(), self.stat("flower_orders") + 1);
        self.requests.push(Request {
            npc: i,
            item,
            n,
            gold: (item.def().price as i64 * n as i64 * 3).max(120) + 60,
            renown: 20,
            until: self.day + UP - 1,
            days: days.min(left),
            born: self.day,
            text: r.pick(&said).into(),
            taken: false,
        })
    }
    /// Gideon can draw anything from one good piece of it, so long as somebody else goes down and gets the piece.
    fn order_parts(&mut self, r: &mut Rng) {
        let Some(i) = npc_ix(WANDERER).filter(|i| self.npcs[*i].met && !self.npc_hidden(*i)) else { return };
        if self.requests.iter().chain(&self.shelf).any(|q| q.npc == i) || !r.chance(0.35) {
            return;
        }
        // only what lives as far down as the player has been
        let met = |loot: &str| {
            MONSTERS
                .iter()
                .any(|m| m.loot == loot && m.biome * 20 + 5 <= self.deepest && self.stat(&format!("slain_{}", m.id)) > 0)
        };
        let v: Vec<_> = RARE.iter().filter(|p| met(p.0)).map(|p| p.1).collect();
        if v.is_empty() {
            return;
        }
        let item = it(r.pick(&v));
        let said = [
            "I've drawn everything round the edges of it. There's a hole in the middle of the page, and it's this shape.",
            "One in thirty has one, and the other twenty-nine look at you as if you were mad. Don't get bitten for it.",
            "Any condition. I can draw it clean from a dirty one. Wrap it in something that you don't like.",
        ];
        self.requests.push(Request {
            npc: i,
            item,
            n: 1,
            gold: item.def().price as i64 * 4 + 200,
            renown: 25,
            until: self.day + UP - 1,
            days: 9,
            born: self.day,
            text: r.pick(&said).into(),
            taken: false,
        })
    }
}
