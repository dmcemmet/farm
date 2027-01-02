//! What other people left in the Underglow: packs, strongboxes and urns, and the weapons and charms inside them.
pub use crate::arms::*;
use crate::data::*;
use crate::map::*;
use crate::mine::*;
use crate::rng::Rng;
use crate::world::*;

/// Small things that help for as long as they are in the bag.
pub const CHARMS: [(&str, u32); 5] =
    [("canary_feather", 0), ("limpet_ring", 1), ("root_knot", 2), ("cinder_bead", 3), ("keepers_lens", 4)];

/// Things to wear that strongboxes hold, and where.
pub fn boxed() -> impl Iterator<Item = (&'static str, u32)> + Clone {
    crate::wear::WEAR.iter().filter(|w| w.by == crate::wear::By::Box).map(|w| (w.id, w.biome))
}

/// Seeds of what people grew here once and nobody does any more, one kind to each stretch of the mine.
pub const OLD_SEEDS: [&str; 5] = ["lampbean_seeds", "saltmelon_seeds", "kingroot_seeds", "cindercorn_seeds", "ancient_seed"];
/// What those seeds grow into, in the same order.
pub const OLD_CROPS: [&str; 5] = ["lampbean", "saltmelon", "kingroot", "cindercorn", "firstberry"];
/// How they were put away, and what was written on it. Read the first time you find each.
pub const LABELS: [&str; 5] = [
    "A twist of brown paper with beans in it.\n\n'For by the gate. They shine when they're ripe, so you can pick them after your shift. A. HOLT.'",
    "A tin, with the lid waxed shut. There are melon seeds inside.\n\n'Saved from the bottom garden. The tide had the rest. Plant them somewhere uphill.'",
    "A little cloth bag, tied up with root.\n\n'Grandad's. He said one of these fed eleven people and a dog. I think he'd had a drink.'",
    "A matchbox that rattles.\n\n'NOT MATCHES. DO NOT STRIKE. (Ask Reeve what happened to his eyebrows.)'",
    "A clay bead, sealed with lampkeepers' wax. There's one seed inside, and it's warm.\n\nA line runs round the outside in small, careful script. 'For whoever comes after us. It only ever wanted soil.'",
];

/// What the miners and the lampkeepers left behind, by stretch of the mine. A spade never turns these up.
pub const BELOW: [&[&str]; 5] = [
    &["lunch_tin", "brass_tally"],
    &["shift_whistle", "stone_snail"],
    &["canary_cage", "amber_gnat"],
    &["wick_shears"],
    &["keepers_seal"],
];

/// Kinds of thing to search.
pub const PACK: u8 = 0;
pub const BOX: u8 = 1;
pub const URN: u8 = 2;

/// Floors with a strongbox the first time you get there: every tenth, one early on, and more towards the end.
pub fn sure_box(floor: u32) -> bool {
    floor.is_multiple_of(10) || matches!(floor, 5 | 85 | 95)
}

impl World {
    pub fn charm(&self, id: &str) -> bool {
        self.p.inv.iter().flatten().any(|s| s.id.key() == id)
    }

    /// Where the floor's lootables go. A strongbox is certain the first time on some: see `sure_box`.
    pub(crate) fn hide_loot(&self, r: &mut Rng, floor: u32, kind: FloorKind) -> Vec<u8> {
        if kind == FloorKind::Boss {
            return vec![];
        }
        let mut v = vec![];
        if r.chance(0.55) {
            v.push(PACK)
        }
        if floor > 60 && r.chance(0.5) || r.chance(0.3) {
            v.push(URN)
        }
        if floor > 2 && r.chance(0.13) || sure_box(floor) && !self.flag(&format!("box{floor}")) {
            v.push(BOX)
        }
        v
    }

    fn found_before(&self, id: &str) -> bool {
        self.collection.get(id).copied().unwrap_or(0) > 0
    }

    /// Harness helper: every kind of lootable set out round the player, shut and searched, and the new blades in the bag.
    pub fn set_loot_for_show(&mut self) {
        let (x, y) = self.p.tile();
        let floor: Vec<(i32, i32)> = (0..60)
            .map(|i| (x - 5 + i % 10, y + 1 + i / 10))
            .filter(|p| self.map(MapId::Mine).at(p.0, p.1) == G::CaveFloor)
            .take(24)
            .collect();
        for (i, p) in floor.into_iter().enumerate() {
            self.remove(MapId::Mine, p.0, p.1);
            if i % 2 == 0 && i < 12 {
                self.put(MapId::Mine, p.0, p.1, Obj::Cache((i / 2 % 3) as u8, i >= 6))
            }
        }
        if let Some(m) = &mut self.mine {
            m.mons.clear()
        }
        for (i, b) in BLADES.iter().step_by(2).take(10).enumerate() {
            self.p.inv[i + 1] = Some(Stack::new(it(b.id), 1))
        }
        self.p.inv[0] = Some(Stack::new(it("limpet_ring"), 1));
        self.p.inv[11] = Some(Stack::new(it("keepers_lens"), 1));
        self.p.sel = 10;
    }

    /// Sometimes there are old seeds as well, likelier until you've found the ones that belong to this stretch.
    pub(crate) fn old_seeds(&mut self, x: i32, y: i32, odds: f32) {
        let Some(floor) = self.mine.as_ref().map(|m| m.floor) else { return };
        // the drains were the harbour's
        let b = if self.in_drains() { 1 } else { biome(floor) as usize };
        let mut r = Rng::mix(&[self.seed, self.day as u64, floor as u64, x as u64, y as u64, 29]);
        let new = !self.flag(&format!("oldseed{b}"));
        if !r.chance(if new { odds * 2.5 } else { odds }) {
            return;
        }
        let n = if b == 4 || r.chance(0.5) { 1 } else { 2 };
        self.drop_at(x, y, Stack::new(it(OLD_SEEDS[b]), n));
        if new {
            self.flags.insert(format!("oldseed{b}"));
            self.ev.push(Ev::Note(LABELS[b].into()))
        }
    }

    /// Opens a pack, a strongbox or an urn. What's in it depends on the day and the place, and not on when you look.
    pub(crate) fn search(&mut self, x: i32, y: i32, kind: u8) {
        let Some(floor) = self.mine.as_ref().map(|m| m.floor) else { return };
        let b = biome(floor);
        self.put(MapId::Mine, x, y, Obj::Cache(kind, true));
        self.count("searched", 1);
        self.xp(S_ARCH, 6 + floor / 5);
        let mut r = Rng::mix(&[self.seed, self.day as u64, floor as u64, x as u64, y as u64, 23]);
        self.old_seeds(x, y, [0.1, 0.35, 0.16][kind.min(2) as usize]);
        // dice of its own, so that the rest of what's in here is what it always was
        let mut d = Rng::mix(&[self.seed, self.day as u64, floor as u64, x as u64, y as u64, 31]);
        let here = BELOW[if self.in_drains() { 1 } else { b as usize }];
        let new: Vec<&str> = here.iter().copied().filter(|i| !self.found_before(i)).collect();
        if d.chance(if new.is_empty() { 0.06 } else { 0.4 }) {
            self.drop_at(x, y, Stack::new(it(d.pick(if new.is_empty() { here } else { &new })), 1))
        }
        let ore = ["copper_ore", "iron_ore", "silver_ore", "gold_ore", "glimmer_ore"][b as usize];
        let bar = ["copper_bar", "iron_bar", "silver_bar", "gold_bar", "glimmer_bar"][b as usize];
        let gem: &[&str] = [
            &["quartz", "topaz", "amethyst"][..],
            &["aquamarine", "topaz", "jade"],
            &["emerald", "jade", "amethyst"],
            &["ruby", "emerald"],
            &["diamond", "moonstone"],
        ][b as usize];
        match kind {
            BOX => {
                let first = sure_box(floor) && self.flags.insert(format!("box{floor}"));
                // something nobody has found yet, from here or from the floors above
                let blades = BLADES.iter().filter(|k| k.from == From::Box).map(|k| (k.id, k.biome));
                let mut new: Vec<(&str, u32)> =
                    blades.clone().chain(CHARMS).chain(boxed()).filter(|k| k.1 <= b && !self.found_before(k.0)).collect();
                // the certain ones always hold a weapon while there is one from here still to find
                if first {
                    let sure: Vec<_> = blades.filter(|k| k.1 == b && !self.found_before(k.0)).collect();
                    if !sure.is_empty() {
                        new = sure
                    }
                }
                let new: Vec<&str> = new.into_iter().map(|k| k.0).collect();
                self.sfx("fanfare");
                if !new.is_empty() && (first || r.chance(0.5)) {
                    let here: Vec<&str> = new
                        .iter()
                        .copied()
                        .filter(|n| {
                            BLADES.iter().any(|k| k.id == *n && k.biome == b)
                                || CHARMS.into_iter().chain(boxed()).any(|k| k == (*n, b))
                        })
                        .collect();
                    let id = if here.is_empty() { r.pick(&new) } else { r.pick(&here) };
                    self.give(Stack::new(it(id), 1));
                    self.ev.push(Ev::Flash(0.25));
                    return self.toast(format!("{}! {}", it(id).def().name, it(id).def().desc));
                }
                self.p.gold += (60 + floor * 14) as i64;
                self.toast(format!("+{}g", 60 + floor * 14));
                self.drop_at(x, y, Stack::new(it(bar), 2));
                self.drop_at(x, y, Stack::new(it(r.pick(gem)), 1));
            }
            URN => {
                self.sfx("rockbreak");
                match r.below(10) {
                    0..=3 => self.drop_at(x, y, Stack::new(it(r.pick(gem)), 1)),
                    4..=6 => self.drop_at(x, y, Stack::new(it("old_coin"), 1)),
                    7 => self.drop_at(
                        x,
                        y,
                        Stack::new(it(r.pick(&["bone_flute", "clay_doll", "carved_tablet", "miners_lamp"])), 1),
                    ),
                    _ => self.toast("Dust, and a very surprised beetle."),
                }
            }
            _ => {
                self.sfx("rustle");
                let (i, n) = r.pick(&[
                    (ore, 4u32),
                    ("coal", 5),
                    ("torch", 4),
                    ("miners_lunch", 1),
                    ("bread", 2),
                    ("geode", 1),
                    ("berry_tea", 1),
                    ("rusted_key", 1),
                    (ore, 6),
                ]);
                self.drop_at(x, y, Stack::new(it(i), n));
                // the seventeen, and the ones before them
                if self.stat("searched") % 4 == 1 {
                    self.ev.push(Ev::Note(NOTES[(self.stat("searched") / 4) as usize % NOTES.len()].into()))
                }
            }
        }
        self.check_quests();
    }
}

/// Scraps found in old packs. They come round in order, so that none are missed.
pub const NOTES: [&str; 10] = [
    "A shift list, in pencil.\n\n'Holt. Marl. Reeve's lad. Stone, T. (late).' Beside the last name, somebody else has written: 'He brought buns.'",
    "The back of an envelope.\n\n'If the canary stops, we stop. If the canary is only asleep, we have a sit-down and call it stopping.'",
    "A folded letter, never posted.\n\n'Dear Greta. The new lamp works. I can see my own feet, and I must say that they've aged.'",
    "A page torn from a tally book.\n\n'Day 9. Heard singing under the Tidal floor. Day 10. Peter says it's the water. Day 11. The water knows the second verse.'",
    "A child's drawing of a man with a hammer and a very large smile.\n\nOn the back: 'For your lunch box so you remmember where home is.'",
    "A neat, tired hand.\n\n'The roots have come down as far as the forty-fifth. They go round our timbers. They don't break them. I think that they're holding them up.'",
    "Scorched at the edges.\n\n'Too hot to work past noon. Found a kettle down here that isn't ours, still warm. Left it a biscuit.'",
    "A card with a pressed flower stuck to it.\n\n'H. - Up on the ridge there's a whole bank of these. When this shift's done I'll show you. - A.'",
    "A lampkeeper's note, on thick paper.\n\n'Oil every fourth lamp only. The dark at the bottom does not mind the light. It minds being stared at.'",
    "One line, pressed hard into the page.\n\n'If you're reading this, then somebody came back down. Good. Go up again. Have your tea.'",
];
