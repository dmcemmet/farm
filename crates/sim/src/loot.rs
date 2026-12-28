//! What other people left in the Underglow: packs, strongboxes and urns, and the blades and charms inside them.
use crate::data::*;
use crate::map::*;
use crate::mine::*;
use crate::rng::Rng;
use crate::world::*;

/// A weapon found below. The plain sword is the only one Emeric can improve; these are as they were made.
pub struct Blade {
    pub id: &'static str,
    pub dmg: i32,
    /** Seconds a swing takes. */
    pub dur: f32,
    pub reach: f32,
    pub crit: f32,
    pub push: f32,
    pub biome: u32,
}
macro_rules! bl {
    ($i:expr,$d:expr,$t:expr,$r:expr,$c:expr,$p:expr,$b:expr) => {
        Blade { id: $i, dmg: $d, dur: $t, reach: $r, crit: $c, push: $p, biome: $b }
    };
}
/// One quick and one heavy for each stretch of the mine.
pub const BLADES: [Blade; 10] = [
    bl!("canary_knife", 9, 0.19, 16.0, 0.18, 0.6, 0),
    bl!("pit_hammer", 19, 0.46, 22.0, 0.04, 1.9, 0),
    bl!("wreck_cutlass", 20, 0.25, 20.0, 0.09, 1.0, 1),
    bl!("kedge_anchor", 40, 0.52, 25.0, 0.04, 2.2, 1),
    bl!("thornblade", 31, 0.24, 20.0, 0.10, 0.9, 2),
    bl!("root_maul", 60, 0.50, 25.0, 0.05, 2.1, 2),
    bl!("ember_brand", 48, 0.26, 21.0, 0.10, 1.0, 3),
    bl!("slag_cleaver", 88, 0.50, 26.0, 0.06, 2.0, 3),
    bl!("night_glass", 56, 0.17, 17.0, 0.24, 0.6, 4),
    bl!("keepers_glaive", 96, 0.33, 28.0, 0.10, 1.4, 4),
];
pub fn blade(id: &str) -> Option<&'static Blade> {
    BLADES.iter().find(|b| b.id == id)
}
pub fn is_weapon(id: &str) -> bool {
    id == "sword" || blade(id).is_some()
}
/// Small things that help for as long as they are in the bag.
pub const CHARMS: [(&str, u32); 5] =
    [("canary_feather", 0), ("limpet_ring", 1), ("root_knot", 2), ("cinder_bead", 3), ("keepers_lens", 4)];

/// Kinds of thing to search.
pub const PACK: u8 = 0;
pub const BOX: u8 = 1;
pub const URN: u8 = 2;

impl World {
    pub fn charm(&self, id: &str) -> bool {
        self.p.inv.iter().flatten().any(|s| s.id.key() == id)
    }

    /// Where the floor's lootables go. One strongbox is certain the first time you reach every tenth floor.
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
        if floor > 2 && r.chance(0.13) || floor % 10 == 0 && !self.flag(&format!("box{floor}")) {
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
        for (i, b) in BLADES.iter().enumerate() {
            self.p.inv[i + 1] = Some(Stack::new(it(b.id), 1))
        }
        self.p.inv[0] = Some(Stack::new(it("limpet_ring"), 1));
        self.p.inv[11] = Some(Stack::new(it("keepers_lens"), 1));
        self.p.sel = 10;
    }

    pub(crate) fn search(&mut self, x: i32, y: i32, kind: u8) {
        let Some(floor) = self.mine.as_ref().map(|m| m.floor) else { return };
        let b = biome(floor);
        self.put(MapId::Mine, x, y, Obj::Cache(kind, true));
        self.count("searched", 1);
        self.xp(S_ARCH, 6 + floor / 5);
        let mut r = Rng::mix(&[self.seed, self.day as u64, floor as u64, x as u64, y as u64, 23]);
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
                let first = floor % 10 == 0 && self.flags.insert(format!("box{floor}"));
                // something nobody has found yet, from here or from the floors above
                let new: Vec<&str> = BLADES
                    .iter()
                    .map(|k| (k.id, k.biome))
                    .chain(CHARMS)
                    .filter(|k| k.1 <= b && !self.found_before(k.0))
                    .map(|k| k.0)
                    .collect();
                self.sfx("fanfare");
                if !new.is_empty() && (first || r.chance(0.5)) {
                    let here: Vec<&str> = new
                        .iter()
                        .copied()
                        .filter(|n| {
                            BLADES.iter().any(|k| k.id == *n && k.biome == b) || CHARMS.iter().any(|k| k.0 == *n && k.1 == b)
                        })
                        .collect();
                    let id = if here.is_empty() { *r.pick(&new) } else { *r.pick(&here) };
                    self.give(Stack::new(it(id), 1));
                    self.ev.push(Ev::Flash(0.25));
                    return self.toast(format!("{}! {}", it(id).def().name, it(id).def().desc));
                }
                self.p.gold += (60 + floor * 14) as i64;
                self.toast(format!("+{}g", 60 + floor * 14));
                self.give(Stack::new(it(bar), 2));
                self.give(Stack::new(it(r.pick(gem)), 1));
            }
            URN => {
                self.sfx("rockbreak");
                match r.below(10) {
                    0..=3 => self.give(Stack::new(it(r.pick(gem)), 1)),
                    4..=6 => self.give(Stack::new(it("old_coin"), 1)),
                    7 => self.give(Stack::new(it(r.pick(&["bone_flute", "clay_doll", "carved_tablet", "miners_lamp"])), 1)),
                    _ => self.toast("Dust, and a very surprised beetle."),
                }
            }
            _ => {
                self.sfx("rustle");
                let (i, n) = *r.pick(&[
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
                self.give(Stack::new(it(i), n));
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
