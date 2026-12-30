//! Shops, crafting, upgrades, requests, quests, museum, perks.
use crate::data::*;
use crate::map::MapId;
use crate::rng::Rng;
use crate::world::*;

pub struct Perk {
    pub id: &'static str,
    pub skill: usize,
    pub level: u32,
    pub cost: u32,
    pub name: &'static str,
    pub desc: &'static str,
}
macro_rules! pk {
    ($i:expr,$s:expr,$l:expr,$c:expr,$n:expr,$d:expr) => {
        Perk { id: $i, skill: $s, level: $l, cost: $c, name: $n, desc: $d }
    };
}
/// Bought with Essence at Vesper's shrine. Three tiers per skill.
pub const PERKS: [Perk; 27] = [
    pk!("green_thumb", 0, 2, 15, "Green Thumb", "+10% chance of gold quality crops"),
    pk!("tiller", 0, 5, 45, "Tiller", "Crops and fruit sell for 10% more"),
    pk!("bounty", 0, 8, 100, "Bounty", "20% chance of an extra crop"),
    pk!("shepherd", 1, 2, 15, "Shepherd", "Petting builds friendship twice as fast"),
    pk!("rancher", 1, 5, 45, "Rancher", "Animal goods sell for 20% more"),
    pk!("artisan", 1, 8, 100, "Quick Hands", "Machines work 20% faster"),
    pk!("fisher", 2, 2, 15, "Fishmonger", "Fish sell for 25% more"),
    pk!("steady", 2, 5, 45, "Steady Line", "Running fish take less line"),
    pk!("treasure", 2, 8, 100, "Lucky Hook", "More treasure while fishing"),
    pk!("prospector", 3, 2, 15, "Prospector", "+1 ore from every ore node"),
    pk!("spelunker", 3, 5, 45, "Spelunker", "Ladders appear more often"),
    pk!("smith", 3, 8, 100, "Metallurgist", "Bars sell for 30% more"),
    pk!("duelist", 4, 2, 15, "Duelist", "+5 sword damage"),
    pk!("ironhide", 4, 5, 45, "Ironhide", "+4 defence"),
    pk!("leech", 4, 8, 100, "Second Wind", "Recover 3 health per kill"),
    pk!("lumberjack", 5, 2, 15, "Lumberjack", "Stronger chops and +3 wood per tree"),
    pk!("keen", 5, 5, 45, "Keen Edge", "Critical hits three times as often"),
    pk!("dew", 5, 8, 100, "Deep Roots", "25% chance soil stays wet overnight"),
    pk!("gatherer", 6, 2, 15, "Gatherer", "25% chance to forage double"),
    pk!("swimmer", 6, 5, 45, "Strong Swimmer", "Swim much faster"),
    pk!("naturalist", 6, 8, 100, "Naturalist", "Forage is always gold quality"),
    pk!("gourmand", 7, 2, 15, "Gourmand", "Dishes restore 20% more"),
    pk!("connoisseur", 7, 5, 45, "Connoisseur", "Artisan goods and dishes sell for 20% more"),
    pk!("charming", 7, 8, 100, "Good Company", "Talking builds friendship faster"),
    pk!("essence1", 8, 2, 15, "Attuned", "+33% Essence"),
    pk!("agronomist", 8, 5, 45, "Old Wisdom", "Crops sometimes grow an extra day"),
    pk!("mender", 8, 8, 100, "Lampkeeper's Mercy", "Teaches the spell Mend"),
];

pub struct Offer {
    pub items: &'static [(&'static str, u32)],
    pub event: &'static str,
    pub needs: &'static str,
    pub flame: &'static str,
}
pub const OFFERS: [Offer; 4] = [
    Offer {
        items: &[("turnip", 5), ("cabbage", 1), ("morel", 1), ("wild_leek", 1)],
        event: "flame_root",
        needs: "vesper_met",
        flame: "root_flame",
    },
    Offer {
        items: &[("flounder", 1), ("coral", 1), ("melon", 1), ("iron_bar", 3)],
        event: "flame_tide",
        needs: "flame_root",
        flame: "tide_flame",
    },
    Offer {
        items: &[("pumpkin", 1), ("gold_bar", 3), ("ruby", 1), ("honey", 1)],
        event: "flame_ember",
        needs: "flame_tide",
        flame: "ember_flame",
    },
    Offer {
        items: &[("snowdrop", 1), ("frostkale", 1), ("diamond", 1), ("cloth", 1)],
        event: "flame_frost",
        needs: "flame_ember",
        flame: "frost_flame",
    },
];

pub const UPGRADES: [(&str, u32, i64); 5] =
    [("copper_bar", 5, 1500), ("iron_bar", 5, 4000), ("silver_bar", 5, 8000), ("gold_bar", 5, 16000), ("glimmer_bar", 5, 30000)];

/// What Bram asks for the next size up. The first coop and barn are mended, not bought: see `works::FARM`.
pub fn build_cost(w: &World, what: &str) -> Option<(i64, Vec<(&'static str, u32)>, u32)> {
    let r = w.rank();
    Some(
        match (
            what,
            match what {
                "coop" => w.coop,
                "barn" => w.barn,
                _ => w.p.house,
            },
        ) {
            ("coop", 1) => (9000, vec![("wood", 300), ("stone", 120)], 2),
            ("coop", 2) if r >= 6 => (18000, vec![("hardwood", 30), ("stone", 200)], 2),
            ("barn", 1) => (12000, vec![("wood", 350), ("stone", 150)], 2),
            ("barn", 2) if r >= 6 => (24000, vec![("hardwood", 40), ("stone", 250)], 2),
            ("farmhouse", 0) if w.stage("roof") == crate::works::Stage::Done => (8000, vec![("wood", 300)], 3),
            ("farmhouse", 1) if r >= 6 => (30000, vec![("hardwood", 60), ("stone", 200)], 3),
            _ => return None,
        },
    )
}

/// What Zephyrine may have on the cart, besides the pendant.
pub const MARKET: [(&str, i64); 17] = [
    ("starfruit_seeds", 330),
    ("mana_drop", 1200),
    ("stamina_fruit", 2500),
    ("heart_crystal", 2500),
    ("geode", 150),
    ("ruby", 700),
    ("moonstone", 1100),
    ("truffle", 1200),
    ("golden_egg", 1200),
    ("diamond", 2000),
    ("moth_dust", 150),
    ("coral", 200),
    ("cloth", 1100),
    ("hardwood", 60),
    ("silver_locket", 900),
    ("starlight_jelly", 900),
    ("heat_scroll", 1500),
];

/// Waiting by the board at each town rank, with 250g for every rank.
pub const RANK_GIFTS: [(&str, u32); 10] = [
    ("bread", 1),
    ("speed_gro", 10),
    ("sprinkler", 3),
    ("stamina_fruit", 1),
    ("gold_bar", 3),
    ("heart_crystal", 1),
    ("sprinkler2", 3),
    ("mana_drop", 2),
    ("sprinkler3", 2),
    ("starlight_jelly", 5),
];

/// (things given, what Juniper gives back, how many). With none of something, it is 1500g.
pub const MUSEUM_GIFTS: [(usize, &str, u32); 6] = [
    (5, "geode", 3),
    (10, "", 0),
    (15, "stamina_fruit", 1),
    (20, "sprinkler2", 2),
    (30, "heart_crystal", 1),
    (40, "moth_statue", 1),
];

/// What can be inside a geode. The deeper you have been, the further down this list it may be.
pub const GEODE: [&str; 16] = [
    "quartz",
    "copper_ore",
    "coal",
    "amethyst",
    "topaz",
    "clay",
    "iron_ore",
    "aquamarine",
    "jade",
    "silver_ore",
    "old_coin",
    "emerald",
    "ruby",
    "gold_ore",
    "diamond",
    "moonstone",
];

impl World {
    // ---- shops ----
    pub fn shop_stock(&self, shop: &str) -> Vec<(Stack, i64)> {
        let mut v: Vec<(Stack, i64)> = vec![];
        let mut add = |id: &str, p: i64| v.push((Stack::new(it(id), 1), p));
        let rank = self.rank();
        match shop {
            "store" => {
                for c in &DATA.crops {
                    if c.seasons[self.season()] && c.seed_price > 0 && c.item.key() != "starfruit" {
                        add(c.seeds.key(), c.seed_price as i64)
                    }
                }
                add("fertilizer", 60);
                add("speed_gro", 80);
                add("bait", 6);
                add("flour", 90);
                add("sugar", 90);
                add("hay", 40);
                if self.npcs.iter().zip(&DATA.npcs).any(|(n, d)| d.romance && n.hearts() >= 6) {
                    add("bouquet", 250)
                }
                if rank >= 4 {
                    add("fertilizer2", 180);
                    for (f, _) in FRUIT_TREES {
                        add(&format!("{f}_sapling"), it(&format!("{f}_sapling")).def().price as i64 * 4)
                    }
                }
            }
            "inn" => {
                for (i, p) in [
                    ("bread", 110),
                    ("hot_cocoa", 200),
                    ("salad", 190),
                    ("turnip_soup", 180),
                    ("grilled_fish", 220),
                    ("omelette", 260),
                ] {
                    add(i, p)
                }
                let mut r = Rng::mix(&[self.seed, self.day as u64, 31]);
                let special: Vec<&Recipe> = DATA
                    .recipes
                    .iter()
                    .filter(|r| r.cooking && r.out.def().price > 170 && r.out.key() != "starlit_supper")
                    .collect();
                let s = special[r.below(special.len())];
                add(s.out.key(), s.out.def().price as i64 * 2);
            }
            "clinic" => {
                for (i, p) in [("berry_tea", 320), ("honey", 260), ("elderberry", 120), ("garlic", 130)] {
                    add(i, p)
                }
            }
            "tearoom" => {
                for (i, p) in [
                    ("berry_tea", 300),
                    ("hot_cocoa", 200),
                    ("fruit_tart", 480),
                    ("strawberry_cake", 620),
                    ("honey", 260),
                    ("jam", 380),
                ] {
                    add(i, p)
                }
            }
            "harbour" => {
                for (i, p) in [
                    ("bait", 5),
                    ("sea_glass", 90),
                    ("coral", 220),
                    ("glass_float", 420),
                    ("driftwood", 40),
                    ("clay", 30),
                    ("cloth", 1050),
                ] {
                    add(i, p)
                }
                // the morning's catch, whatever is in season
                let mut r = Rng::mix(&[self.seed, self.day as u64, 53]);
                let sea: Vec<_> = DATA
                    .fish
                    .iter()
                    .filter(|f| f.seasons[self.season()] && f.difficulty < 60 && f.places.iter().any(|p| p == "sea"))
                    .collect();
                if !sea.is_empty() {
                    let f = sea[r.below(sea.len())];
                    add(f.item.key(), f.item.def().price as i64 * 2)
                }
            }
            "bakery" => {
                for (i, p) in [("bread", 90), ("flour", 70), ("sugar", 80), ("fruit_tart", 440)] {
                    add(i, p)
                }
                // one pie a day, whichever Toby woke up thinking about
                let pie = Rng::mix(&[self.seed, self.day as u64, 67]).pick(&[
                    "rhubarb_pie",
                    "apple_pie",
                    "pumpkin_pie",
                    "strawberry_cake",
                ]);
                add(pie, it(pie).def().price as i64 * 3 / 2);
            }
            "smith" => {
                for (i, p) in [("copper_ore", 45), ("iron_ore", 90), ("coal", 80)] {
                    add(i, p)
                }
                if rank >= 5 {
                    add("silver_bar", 700)
                }
                // he has to have heard what is down there first
                for b in &crate::arms::BLADES {
                    if let crate::arms::From::Smith(g, floor) = b.from {
                        if self.deepest >= floor {
                            add(b.id, g)
                        }
                    }
                }
            }
            "ranch" => {
                add("hay", 30);
                add("heart_treat", 1200)
            }
            "market" => {
                add("moth_pendant", 5000);
                let mut r = Rng::mix(&[self.seed, (self.day / 7) as u64, 41]);
                let n = if rank >= 3 { 7 } else { 4 };
                let mut p = MARKET.to_vec();
                for _ in 0..n {
                    let k = p.swap_remove(r.below(p.len()));
                    add(k.0, k.1)
                }
            }
            _ => {}
        }
        v.extend(self.cards(shop));
        v
    }
    pub fn buy(&mut self, s: &Stack, price: i64, n: u32) -> bool {
        let cost = price * n as i64;
        let st = Stack { n, ..s.clone() };
        if let (Some(dish), "recipe_card") = (s.of, s.id.key()) {
            if self.known.contains(dish.key()) || self.p.gold < price {
                self.sfx("deny");
                return false;
            }
            self.p.gold -= price;
            self.learn(dish);
            self.count("bought", 1);
            return true;
        }
        if self.p.gold < cost {
            self.toast("You can't afford that.");
            self.sfx("deny");
            return false;
        }
        if !self.p.has_room(&st) {
            self.toast("Your bag is full.");
            self.sfx("deny");
            return false;
        }
        self.p.gold -= cost;
        *self.collection.entry(s.id.key().into()).or_default() += n;
        self.p.give(st);
        self.count("bought", n);
        self.sfx("coin");
        true
    }
    /// Put `n` of an inventory slot into the shipping bin.
    pub fn ship_slot(&mut self, slot: usize, n: u32) -> bool {
        let Some(s) = self.p.inv[slot].as_mut() else { return false };
        if s.price() <= 0 || matches!(s.id.def().cat, Cat::Tool | Cat::Quest) {
            self.sfx("deny");
            return false;
        }
        let k = n.min(s.n);
        let out = Stack { n: k, ..s.clone() };
        s.n -= k;
        if s.n == 0 {
            self.p.inv[slot] = None
        }
        add_to_ship(&mut self.ship, out);
        self.sfx("ship");
        true
    }
    pub fn buy_animal(&mut self, kind: &str) -> bool {
        let k = crate::farm::animal_kind(kind);
        let lv = if k.barn { self.barn } else { self.coop };
        if lv == 0 {
            self.toast(format!("Mend the old {} on your farm first.", if k.barn { "barn" } else { "coop" }));
            return false;
        }
        if self.animals_in(k.barn) >= crate::farm::COOP_CAP[lv as usize] {
            self.toast("There's no more room for animals.");
            return false;
        }
        if self.p.gold < k.price {
            self.toast("You can't afford that.");
            self.sfx("deny");
            return false;
        }
        self.p.gold -= k.price;
        let n = k.coats.len() - 2;
        let c = self.rng.below(n) as u8;
        self.add_animal(kind, c);
        let nm = self.animals.last().unwrap().name.clone();
        self.toast(format!("{nm} the {} is on the way home!", k.name.to_lowercase()));
        self.sfx("coin");
        self.count("animals", 1);
        self.check_quests();
        true
    }
    pub fn order_build(&mut self, what: &str) -> bool {
        let Some((g, m, d)) = build_cost(self, what) else { return false };
        if self.build_queue.is_some() {
            self.toast("Bram is already busy with a job for you.");
            return false;
        }
        if self.p.gold < g || m.iter().any(|(i, n)| self.p.count(it(i)) < *n) {
            self.toast("You don't have everything Bram needs.");
            self.sfx("deny");
            return false;
        }
        self.p.gold -= g;
        for (i, n) in m {
            self.p.take(it(i), n);
        }
        self.build_queue = Some((what.into(), self.day + d));
        self.toast(format!("Bram will be done in {d} days."));
        self.sfx("coin");
        true
    }
    pub fn order_upgrade(&mut self, tool: &str) -> bool {
        let t = self.p.tier(tool) as usize;
        if t >= 5 {
            return false;
        }
        if t == 3 && self.rank() < 5 || t == 4 && self.rank() < 8 {
            self.toast("Emeric can't work that metal yet. Wickmere needs to grow.");
            return false;
        }
        if self.p.upgrading.is_some() {
            self.toast("Emeric is already working on a tool for you.");
            return false;
        }
        let (b, n, g) = UPGRADES[t];
        if self.p.gold < g || self.p.count(it(b)) < n {
            self.toast("You're short of bars or gold.");
            self.sfx("deny");
            return false;
        }
        if !self.p.take(it(tool), 1) {
            self.toast("You need to bring the tool with you.");
            return false;
        }
        self.p.gold -= g;
        self.p.take(it(b), n);
        self.p.upgrading = Some((tool.into(), self.day + 1));
        self.toast("It'll be by your door in the morning.");
        self.sfx("clang");
        true
    }
    pub fn crack_geode(&mut self) -> bool {
        if self.p.gold < 25 || !self.p.take(it("geode"), 1) {
            self.sfx("deny");
            return false;
        }
        self.p.gold -= 25;
        let deep = (self.deepest / 20).min(4) as usize;
        let i = GEODE[self.rng.below(7 + deep * 2 + if deep == 4 { 1 } else { 0 })];
        let n = if i.ends_with("ore") || i == "coal" { 4 } else { 1 };
        self.give(Stack::new(it(i), n));
        self.sfx("rockbreak");
        true
    }

    // ---- crafting ----
    pub fn unlocked(&self, r: &Recipe) -> bool {
        match r.unlock {
            Unlock::Start => true,
            Unlock::Skill(s, l) => self.p.level(s) >= l,
            Unlock::Heart(..) | Unlock::Card(..) => self.known.contains(r.out.key()),
            Unlock::Rank(k) => self.rank() >= k,
        }
    }
    pub fn unlock_text(&self, r: &Recipe) -> String {
        match r.unlock {
            Unlock::Start => String::new(),
            Unlock::Skill(s, l) => format!("{} level {}", SKILLS[s], l),
            Unlock::Heart(n, h) if self.npcs[n].hearts() >= h => format!("a word with {}", DATA.npcs[n].first),
            Unlock::Card(ref s, _) => format!("a recipe card from {}", shop_name(s)),
            Unlock::Heart(n, h) => format!("{} hearts with {}", h, DATA.npcs[n].first),
            Unlock::Rank(k) => format!("Town Rank {k}"),
        }
    }
    pub fn have(&self, i: &Ingr) -> (u32, u32) {
        match i {
            Ingr::Item(id, n) => (self.p.count(*id), *n),
            Ingr::AnyFish(n) => (self.count_cat(Cat::Fish), *n),
            Ingr::AnyFruit(n) => (self.count_cat(Cat::Fruit), *n),
        }
    }
    fn count_cat(&self, c: Cat) -> u32 {
        self.p.inv.iter().flatten().filter(|s| s.id.def().cat == c).map(|s| s.n).sum()
    }
    pub fn can_make(&self, r: &Recipe) -> bool {
        self.unlocked(r)
            && r.needs.iter().all(|i| {
                let (h, n) = self.have(i);
                h >= n
            })
    }
    pub fn make(&mut self, r: &Recipe) -> bool {
        if !self.can_make(r) {
            self.sfx("deny");
            return false;
        }
        let out = Stack::new(r.out, r.n);
        if !self.p.has_room(&out) {
            self.toast("Your bag is full.");
            return false;
        }
        for i in &r.needs {
            match i {
                Ingr::Item(id, n) => {
                    self.p.take(*id, *n);
                }
                Ingr::AnyFish(n) => self.take_cat(Cat::Fish, *n),
                Ingr::AnyFruit(n) => self.take_cat(Cat::Fruit, *n),
            }
        }
        if r.cooking {
            let q = if self.rng.chance(self.p.level(S_COOK) as f32 * 0.04) {
                2
            } else if self.rng.chance(self.p.level(S_COOK) as f32 * 0.08) {
                1
            } else {
                0
            };
            self.give(Stack { q, ..out });
            self.xp(S_COOK, 12 + r.out.def().price as u32 / 20);
            self.count("cook", 1);
            self.sfx("sizzle");
        } else {
            self.give(out);
            self.xp(S_WOOD, 2);
            self.count("craft", 1);
            self.sfx("craft");
        }
        self.check_quests();
        true
    }
    fn take_cat(&mut self, c: Cat, mut n: u32) {
        // use up the cheapest first
        while n > 0 {
            let Some(id) = self.p.inv.iter().flatten().filter(|s| s.id.def().cat == c).min_by_key(|s| s.price()).map(|s| s.id)
            else {
                return;
            };
            self.p.take(id, 1);
            n -= 1;
        }
    }

    // ---- perks ----
    pub fn buy_perk(&mut self, ix: usize) -> bool {
        let k = &PERKS[ix];
        if self.p.perk(k.id) || self.p.level(k.skill) < k.level || self.p.essence < k.cost {
            self.sfx("deny");
            return false;
        }
        self.p.essence -= k.cost;
        self.p.perks.insert(k.id.into());
        if k.id == "mender" {
            self.p.spells.push("mend".into())
        }
        self.sfx("magic");
        self.toast(format!("Learned {}!", k.name));
        true
    }

    // ---- shrine ----
    pub fn current_offer(&self) -> Option<usize> {
        (0..4).find(|i| !self.flag(OFFERS[*i].event)).filter(|i| self.flag(OFFERS[*i].needs))
    }
    pub fn make_offering(&mut self) -> bool {
        let Some(i) = self.current_offer() else { return false };
        let o = &OFFERS[i];
        if o.items.iter().any(|(k, n)| self.p.count(it(k)) < *n) {
            self.sfx("deny");
            return false;
        }
        for (k, n) in o.items {
            self.p.take(it(k), *n);
        }
        self.p.give(Stack::new(it(o.flame), 1));
        self.start_event(o.event);
        true
    }

    // ---- museum ----
    pub fn donatable(&self, s: &Stack) -> bool {
        matches!(s.id.def().cat, Cat::Artifact | Cat::Gem | Cat::Fish | Cat::Mineral) && !self.museum.contains(s.id.key())
    }
    pub fn museum_total() -> usize {
        DATA.items.iter().filter(|d| matches!(d.cat, Cat::Artifact | Cat::Gem | Cat::Fish | Cat::Mineral)).count()
    }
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
        let n = self.museum.len();
        for (k, r, c) in MUSEUM_GIFTS {
            if n == k {
                if c > 0 {
                    self.give(Stack::new(it(r), c))
                } else {
                    self.p.gold += 1500;
                    self.toast("Juniper found funding: +1500g")
                }
            }
        }
        self.check_quests();
        true
    }

    // ---- requests & quests ----
    pub fn roll_requests(&mut self) {
        let day = self.day;
        self.requests.retain(|r| r.until >= day);
        let mut r = Rng::mix(&[self.seed, day as u64, 51]);
        let want = if day == 0 {
            2
        } else if self.requests.len() < 3 && r.chance(0.65) {
            1
        } else {
            0
        };
        let season = self.season();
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
                    !matches!(DATA.npcs[*i].id.as_str(), "vesper" | "isolde" | "zephyrine" | "varley")
                        && !self.not_arrived(&DATA.npcs[*i].id)
                })
                .filter(|i| !self.requests.iter().any(|q| q.npc == *i))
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
                until: day + 3 + r.below(3) as u32,
                text: text.into(),
                taken: false,
            });
        }
    }
    /// Say yes to a card, with or without the goods in the bag. It goes into the journal.
    pub fn take_request(&mut self, i: usize) {
        let Some(r) = self.requests.get_mut(i).filter(|r| !r.taken) else { return };
        r.taken = true;
        let t = format!("Taken down: {}", r.item.def().name);
        self.toast(t);
        self.sfx("quest")
    }
    pub fn fill_request(&mut self, i: usize) {
        let r = self.requests.remove(i);
        self.p.take(r.item, r.n);
        self.p.gold += r.gold;
        self.add_renown(r.renown);
        self.add_points(r.npc, 30);
        self.count("requests", 1);
        self.sfx("quest");
        self.say(
            r.npc,
            &format!("[happy]My {}! You're a marvel, @. Here, {}g, as promised.", r.item.def().name.to_lowercase(), r.gold),
        );
        self.check_quests();
    }

    pub fn claim_rank(&mut self) {
        if self.rank_claimed >= self.rank() {
            let next = RANKS
                .get(self.rank() as usize)
                .map(|r| format!("Next reward at {} renown (now {}).", r.1, self.renown))
                .unwrap_or("Wickmere has reached its brightest.".into());
            return self.toast(next);
        }
        self.rank_claimed += 1;
        let (i, n) = RANK_GIFTS[self.rank_claimed as usize - 1];
        self.give(Stack::new(it(i), n));
        self.p.gold += 250 * self.rank_claimed as i64;
        self.sfx("fanfare");
    }

    /// (current, needed) for a quest.
    pub fn quest_progress(&self, q: &QuestDef) -> (u32, u32) {
        let (k, v) = (&q.goal.0, &q.goal.1);
        if k == "work" {
            return self.work_progress(v);
        }
        if k == "flag" {
            return (self.flag(v) as u32, 1);
        }
        let need: u32 = v.parse().unwrap_or(1);
        let have = match k.as_str() {
            "rank" => self.rank(),
            "floor" => self.deepest,
            "museum" => self.museum.len() as u32,
            "friends" => self.npcs.iter().filter(|n| n.hearts() >= 4).count() as u32,
            k => self.stat(k),
        };
        (have.min(need), need)
    }
    pub fn add_quest(&mut self, id: &str) {
        if self.quiet_quest(id) {
            let t = &DATA.quests.iter().find(|q| q.id == id).unwrap_or_else(|| panic!("quest {id}")).title;
            self.toast(format!("New quest: {t}"));
            self.sfx("quest");
        }
    }
    pub fn check_quests(&mut self) {
        // tutorials open up as the days go by
        if self.flag("got_rod") {
            self.quiet_quest("start_fish");
        } else if self.day >= 1 {
            self.quiet_quest("start_rod");
        }
        if self.day >= 3 {
            for q in ["start_museum", "start_cook", "start_friends"] {
                self.quiet_quest(q);
            }
        }
        if self.day >= 6 {
            self.quiet_quest("start_animal");
        }
        if self.flag("mine_open") {
            for q in ["start_smelt", "start_upgrade"] {
                self.quiet_quest(q);
            }
        }
        for id in self.quests.clone() {
            let q = DATA.quests.iter().find(|q| q.id == id).unwrap();
            let (h, n) = self.quest_progress(q);
            if h < n {
                continue;
            }
            self.quests.retain(|x| *x != id);
            self.quests_done.insert(id.clone());
            self.toast(format!("Quest complete: {}!", q.title));
            self.sfx("quest");
            self.add_renown(20);
            for p in q.reward.split(',') {
                let (k, v) = p.split_once(':').unwrap();
                let v: u32 = v.parse().unwrap();
                if k == "g" {
                    self.p.gold += v as i64;
                    self.toast(format!("+{v}g"))
                } else {
                    self.give(Stack::new(it(k), v))
                }
            }
        }
    }
    /// Add a quest to the journal without a word. False if it was there already.
    fn quiet_quest(&mut self, id: &str) -> bool {
        let new = !self.quests.iter().any(|q| q == id) && !self.quests_done.contains(id);
        if new {
            self.quests.push(id.into())
        }
        new
    }

    /// Debug/harness helper: jump to a date.
    pub fn set_date(&mut self, year: u32, season: u32, dom: u32) {
        self.day = (year - 1) * 112 + season * 28 + dom - 1;
        self.tomorrow = if season == 3 { Weather::Snow } else { Weather::Sun };
        self.weather = Weather::Sun;
        self.min = DAY_START;
        self.start_day();
    }
    pub fn near_market(&self) -> bool {
        self.p.map == MapId::Town && self.weekday() == 5
    }
}

/// What's painted over the door.
pub fn shop_name(id: &str) -> &'static str {
    match id {
        "store" => "Mina's General Store",
        "inn" => "The Inn",
        "clinic" => "Clinic",
        "smith" => "Emeric's Smithy",
        "ranch" => "Hollis's Ranch",
        "tearoom" => "The Dog-Eared Page",
        "harbour" => "Crane's Chandlery",
        _ => "Zephyrine's Cart",
    }
}

fn add_to_ship(v: &mut Vec<Stack>, s: Stack) {
    if let Some(e) = v.iter_mut().find(|e| e.same(&s)) {
        e.n += s.n
    } else {
        v.push(s)
    }
}
