//! The whole mutable game state plus the top-level tick.
use crate::data::*;
use crate::map::*;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::TAU;
use std::sync::Arc;

/// Real seconds per in-game minute (Stardew's pace: 10 minutes every 7 seconds).
pub const SEC_PER_MIN: f32 = 0.7;
pub const DAY_START: f32 = 360.0;
pub const DAY_END: f32 = 1560.0;
pub const INV_SIZE: usize = 36;
pub const HOTBAR: usize = 12;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Stack {
    pub id: ItemId,
    pub n: u32,
    /// 0 normal, 1 silver, 2 gold, 3 lucent
    #[serde(default)]
    pub q: u8,
    /// For preserves: what it was made from.
    #[serde(default)]
    pub of: Option<ItemId>,
}
impl Stack {
    pub fn new(id: ItemId, n: u32) -> Self {
        Stack { id, n, q: 0, of: None }
    }
    pub fn name(&self) -> String {
        match self.of {
            Some(o) => format!("{} {}", o.def().name, self.id.def().name),
            None => self.id.def().name.clone(),
        }
    }
    pub fn price(&self) -> i32 {
        let mut p = self.id.def().price;
        if let Some(o) = self.of {
            let b = o.def().price;
            p = match self.id.key() {
                "jam" => b * 2 + 50,
                "wine" => b * 3,
                "juice" => b * 9 / 4,
                "honey" => 110 + b * 2,
                _ => p,
            };
        }
        p * [4, 5, 6, 8][self.q.min(3) as usize] / 4
    }
    pub fn energy(&self) -> i32 {
        self.id.def().energy * [10, 14, 18, 26][self.q.min(3) as usize] / 10
    }
    pub fn max(&self) -> u32 {
        if self.id.def().cat == Cat::Tool {
            1
        } else {
            999
        }
    }
    pub fn same(&self, o: &Stack) -> bool {
        self.id == o.id && self.q == o.q && self.of == o.of
    }
    pub fn giftable(&self) -> bool {
        !matches!(self.id.def().cat, Cat::Tool | Cat::Quest | Cat::Machine | Cat::Seed | Cat::Sapling)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Crop {
    pub item: ItemId,
    pub stage: u8,
    pub day: u8,
    #[serde(default)]
    pub regrowing: bool,
    #[serde(default)]
    pub dead: bool,
}
impl Crop {
    pub fn def(&self) -> &'static CropDef {
        &DATA.crops[crop_by_item(self.item).unwrap()]
    }
    pub fn ripe(&self) -> bool {
        !self.dead && self.stage as usize >= self.def().stages.len() && !self.regrowing
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Soil {
    pub water: bool,
    pub fert: Option<ItemId>,
    pub crop: Option<Crop>,
}

pub const ROCKS: [&str; 10] =
    ["stone", "copper_ore", "iron_ore", "silver_ore", "gold_ore", "glimmer_ore", "gem", "coal", "geode", "boulder"];
pub const FRUIT_TREES: [(&str, usize); 6] = [("apple", 2), ("cherry", 0), ("peach", 1), ("orange", 1), ("plum", 2), ("pear", 0)];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Obj {
    /// kind 0 oak, 1 pine, 2 birch, 3 maple, 4 willow, 5 poplar, 6 spruce, 7 hawthorn, 8 chestnut, 9 copper beech, 10+ fruit tree. stage 0..=4 (4 = grown)
    Tree {
        kind: u8,
        stage: u8,
        hp: i32,
        fruit: u8,
        age: u32,
    },
    Stump {
        hp: i32,
    },
    /// Old-growth stump, needs a copper axe, gives hardwood.
    BigStump {
        hp: i32,
    },
    Rock {
        kind: u8,
        hp: i32,
    },
    Weed(u8),
    Twig,
    Grass(u8),
    Forage(ItemId),
    Dig,
    Machine {
        id: ItemId,
        input: Option<Stack>,
        out: Option<Stack>,
        left: f32,
    },
    Chest(Vec<Option<Stack>>),
    Deco(ItemId),
    Crate(u8),
    Ladder,
    Lever(bool),
    Treasure(Stack),
    Fountain(bool),
    /** A pack, strongbox or urn; has it been searched? */
    Cache(u8, bool),
    Lift,
}
impl Obj {
    /// Something the player set down, rather than something that grew or fell there.
    pub fn placed(&self) -> bool {
        matches!(self, Obj::Chest(_) | Obj::Machine { .. } | Obj::Deco(_))
    }
    pub fn solid(&self) -> bool {
        match self {
            Obj::Weed(_) | Obj::Grass(_) | Obj::Forage(_) | Obj::Dig | Obj::Ladder => false,
            Obj::Tree { stage, .. } => *stage > 0,
            Obj::Deco(i) => !matches!(i.key(), "stone_path" | "wood_path" | "garden_bench"),
            Obj::Machine { id, .. } => !id.key().starts_with("sprinkler"),
            _ => true,
        }
    }
    /// Can be hopped over.
    pub fn low(&self) -> bool {
        match self {
            Obj::Twig | Obj::Rock { .. } | Obj::Crate(_) => true,
            Obj::Deco(i) => matches!(i.key(), "fence" | "torch" | "flower_pot"),
            Obj::Tree { stage, .. } => *stage < 3,
            _ => false,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Dir {
    #[default]
    Down,
    Up,
    Left,
    Right,
}
impl Dir {
    pub fn v(self) -> (i32, i32) {
        match self {
            Dir::Down => (0, 1),
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    pub fn of(dx: f32, dy: f32) -> Dir {
        if dx.abs() > dy.abs() {
            if dx < 0.0 {
                Dir::Left
            } else {
                Dir::Right
            }
        } else if dy < 0.0 {
            Dir::Up
        } else {
            Dir::Down
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Weather {
    Sun,
    Rain,
    Storm,
    Snow,
    Wind,
}

/// Appearance choices from the character creator.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Avatar {
    pub skin: u8,
    pub hair: u8,
    pub haircol: u8,
    pub eye: u8,
    pub top: u8,
    pub topcol: u8,
    pub bottom: u8,
    pub acc: u8,
}
impl Default for Avatar {
    fn default() -> Self {
        Avatar { skin: 1, hair: 3, haircol: 2, eye: 0, top: 0, topcol: 1, bottom: 0, acc: 0 }
    }
}
pub const HAIRS: [&str; 12] =
    ["short", "bob", "long", "ponytail", "bun", "curly", "spiky", "swept", "braid", "wavy", "pigtails", "afro"];
pub const TOPS: [&str; 6] = ["overalls", "vest", "dress", "coat", "sweater", "shirt"];
pub const ACCS: [&str; 8] = ["none", "glasses", "freckles", "earrings", "flower", "headband", "hat_straw", "beard"];
pub const SKINS: [u32; 7] = [0xf8dcc4, 0xf0c49c, 0xd8a074, 0xb87c50, 0x8c5836, 0x64402a, 0xf0d0e0];
pub const HAIRCOLS: [u32; 12] =
    [0x2a2430, 0x4e3224, 0x8a4e2a, 0xb8482a, 0xe08838, 0xf0c860, 0xf0ece8, 0x8a92a8, 0xd86a90, 0x7a58c0, 0x4a80c8, 0x4a9a78];
pub const EYECOLS: [u32; 6] = [0x5a3a24, 0x3f8a5a, 0x3a70b8, 0x8a8a98, 0xb87a28, 0x8a50b0];
pub const CLOTHCOLS: [u32; 10] =
    [0x3e64a8, 0xc84a3c, 0x4a8a4a, 0xe0a030, 0x7a4a9a, 0x3a8a90, 0xd0688a, 0x4a4a58, 0xe8e0d0, 0x8a5a38];
pub const BOTTOMCOLS: [u32; 6] = [0x4a4a68, 0x6a4a34, 0x3a5a48, 0x2a2a34, 0x8a7a5a, 0x7a3a3a];
impl Avatar {
    pub fn look(&self) -> Look {
        let p = |a: &[u32], i: u8| a[i as usize % a.len()];
        let acc = ACCS[self.acc as usize % ACCS.len()];
        Look {
            skin: p(&SKINS, self.skin),
            hair: HAIRS[self.hair as usize % HAIRS.len()].into(),
            haircol: p(&HAIRCOLS, self.haircol),
            eye: p(&EYECOLS, self.eye),
            top: TOPS[self.top as usize % TOPS.len()].into(),
            topcol: p(&CLOTHCOLS, self.topcol),
            under: 0xf4ecdc,
            bottom: p(&BOTTOMCOLS, self.bottom),
            acc: if acc == "none" { vec![] } else { vec![acc.into()] },
            build: "adult".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ActKind {
    Swing(ItemId),
    Eat(ItemId),
    Hold(ItemId),
    Spell,
    Pet,
    Sleep,
}
#[derive(Clone, Debug)]
pub struct Action {
    pub kind: ActKind,
    pub t: f32,
    pub dur: f32,
    pub done: bool,
    pub target: (i32, i32),
    pub charge: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Buff {
    pub kind: String,
    pub amount: i32,
    pub left: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub farm: String,
    pub avatar: Avatar,
    pub map: MapId,
    pub x: f32,
    pub y: f32,
    pub dir: Dir,
    pub stamina: f32,
    pub max_stamina: f32,
    pub health: f32,
    pub max_health: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub essence: u32,
    pub gold: i64,
    pub inv: Vec<Option<Stack>>,
    pub sel: usize,
    pub xp: [u32; 9],
    pub perks: BTreeSet<String>,
    pub spells: Vec<String>,
    /// hoe, can, axe, pick, sword, rod : tier 0..=5
    pub tiers: BTreeMap<String, u8>,
    pub upgrading: Option<(String, u32)>,
    pub buffs: Vec<Buff>,
    pub house: u8,
    pub spouse: Option<usize>,
    #[serde(skip)]
    pub z: f32,
    #[serde(skip)]
    pub vz: f32,
    #[serde(skip)]
    pub moving: bool,
    #[serde(skip)]
    pub swim: bool,
    #[serde(skip)]
    pub walk: f32,
    #[serde(skip)]
    pub act: Option<Action>,
    #[serde(skip)]
    pub charge: f32,
    #[serde(skip)]
    pub hurt: f32,
    #[serde(skip)]
    pub cool: f32,
    #[serde(skip)]
    pub armed: bool,
    /// Sitting down; where they stood before.
    #[serde(skip)]
    pub seat: Option<(f32, f32)>,
    #[serde(skip)]
    pub rest: f32,
    #[serde(skip)]
    pub dance: f32,
}

pub const XP_TABLE: [u32; 10] = [100, 380, 770, 1300, 2150, 3300, 4800, 6900, 10000, 15000];
impl Player {
    pub fn level(&self, skill: usize) -> u32 {
        XP_TABLE.iter().filter(|x| self.xp[skill] >= **x).count() as u32
    }
    pub fn perk(&self, id: &str) -> bool {
        self.perks.contains(id)
    }
    pub fn tier(&self, tool: &str) -> u8 {
        *self.tiers.get(tool).unwrap_or(&0)
    }
    pub fn held(&self) -> Option<&Stack> {
        self.inv[self.sel].as_ref()
    }
    pub fn tile(&self) -> (i32, i32) {
        tile_at(self.x, self.y - 2.0)
    }
    pub fn count(&self, id: ItemId) -> u32 {
        self.inv.iter().flatten().filter(|s| s.id == id).map(|s| s.n).sum()
    }
    pub fn buff(&self, k: &str) -> i32 {
        self.buffs.iter().filter(|b| b.kind == k).map(|b| b.amount).sum()
    }
    /// Add to the inventory; returns what did not fit.
    pub fn give(&mut self, mut s: Stack) -> u32 {
        add_to(&mut self.inv, &mut s);
        s.n
    }
    pub fn has_room(&self, s: &Stack) -> bool {
        let mut c = self.inv.clone();
        let mut s = s.clone();
        add_to(&mut c, &mut s);
        s.n == 0
    }
    pub fn take(&mut self, id: ItemId, mut n: u32) -> bool {
        if self.count(id) < n {
            return false;
        }
        // lowest quality first
        for q in 0..4 {
            for slot in self.inv.iter_mut() {
                if n == 0 {
                    return true;
                }
                if let Some(s) = slot {
                    if s.id == id && s.q == q {
                        let k = s.n.min(n);
                        s.n -= k;
                        n -= k;
                        if s.n == 0 {
                            *slot = None
                        }
                    }
                }
            }
        }
        true
    }
    pub fn take_held(&mut self, n: u32) -> Option<Stack> {
        let s = self.inv[self.sel].as_mut()?;
        let mut out = s.clone();
        out.n = n.min(s.n);
        s.n -= out.n;
        if s.n == 0 {
            self.inv[self.sel] = None
        }
        Some(out)
    }
}
pub fn add_to(inv: &mut [Option<Stack>], s: &mut Stack) {
    for slot in inv.iter_mut().flatten() {
        if slot.same(s) {
            let k = (slot.max() - slot.n.min(slot.max())).min(s.n);
            slot.n += k;
            s.n -= k;
        }
    }
    for slot in inv.iter_mut() {
        if s.n > 0 && slot.is_none() {
            let k = s.n.min(s.max());
            *slot = Some(Stack { n: k, ..s.clone() });
            s.n -= k;
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub npc: usize,
    pub item: ItemId,
    pub n: u32,
    pub gold: i64,
    pub renown: u32,
    pub until: u32,
    pub text: String,
}

/// Things the presentation layer reacts to. Drained every frame.
#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Sfx(&'static str),
    Toast(String),
    Got(Stack),
    Level(usize, u32),
    Fx(&'static str, MapId, f32, f32),
    Num(MapId, f32, f32, i32, bool),
    Shake(f32),
    Flash(f32),
    Say { npc: usize, mood: String, text: String },
    Note(String),
    Open(Ui),
    Warp,
    Emote(usize, char),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ui {
    Shop(String),
    Chest(MapId, i32, i32),
    Cook,
    Board,
    /// A job in the village, by its id.
    Works(String),
    Ship,
    Museum,
    Perks,
    Shrine,
    Lift,
    Sleep,
    Festival,
    Smith,
    Build,
    Ranch,
    DaySummary,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Summary {
    pub lines: Vec<(String, u32, i64)>,
    pub total: i64,
    pub renown: u32,
    pub notes: Vec<String>,
    pub passed_out: bool,
}

/// One frame of player intent, already device-independent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Control {
    pub mx: f32,
    pub my: f32,
    pub walk: bool,
    /// Use the held item: edge and level.
    pub use_pressed: bool,
    pub use_held: bool,
    pub interact: bool,
    pub jump: bool,
    /// Pointer position in world pixels when a pointer is driving.
    pub aim: Option<(f32, f32)>,
    pub spell: Option<usize>,
}

#[derive(Serialize, Deserialize)]
pub struct World {
    pub version: u32,
    pub seed: u64,
    pub rng: Rng,
    /// Minutes since midnight, 360..1560
    pub min: f32,
    /// Days since the start, 0-based. 28 days per season, 4 seasons per year.
    pub day: u32,
    pub weather: Weather,
    pub tomorrow: Weather,
    pub p: Player,
    pub soil: BTreeMap<(i32, i32), Soil>,
    pub objs: BTreeMap<MapId, BTreeMap<(i32, i32), Obj>>,
    pub npcs: Vec<crate::npc::Npc>,
    pub animals: Vec<crate::farm::Animal>,
    pub coop: u8,
    pub barn: u8,
    pub hay: u32,
    pub ship: Vec<Stack>,
    pub renown: u32,
    pub rank_claimed: u32,
    pub requests: Vec<Request>,
    pub flags: BTreeSet<String>,
    pub stats: BTreeMap<String, u32>,
    pub quests: Vec<String>,
    pub quests_done: BTreeSet<String>,
    pub seen_events: BTreeSet<String>,
    pub museum: BTreeSet<String>,
    pub collection: BTreeMap<String, u32>,
    pub deepest: u32,
    pub fest_done: Option<String>,
    pub build_queue: Option<(String, u32)>,
    #[serde(default)]
    pub works: BTreeMap<String, crate::works::Work>,
    pub last_summary: Summary,
    #[serde(skip)]
    pub ev: Vec<Ev>,
    #[serde(skip)]
    pub mine: Option<Box<crate::mine::Mine>>,
    #[serde(skip)]
    pub fishing: Option<crate::fishing::Fishing>,
    #[serde(skip)]
    pub scene: Option<crate::event::Scene>,
    #[serde(skip)]
    pub fest: Option<crate::festival::Fest>,
    /// Which lines have been said, and on what day.
    #[serde(default)]
    pub heard: BTreeMap<u32, u32>,
    /// Neighbours' jobs in hand: which step, and the count it started from.
    #[serde(default)]
    pub errands: BTreeMap<String, (u32, u32)>,
    #[serde(skip)]
    pub chat: Option<crate::tale::Chat>,
    #[serde(skip)]
    pub bubbles: Vec<crate::tale::Bubble>,
    /// A conversation being overheard: which, who, the next line, and how long until it.
    #[serde(skip)]
    pub banter: Option<(usize, Vec<usize>, usize, f32)>,
    #[serde(skip)]
    pub chatter: f32,
    #[serde(skip)]
    pub greeted: BTreeSet<(usize, usize)>,
    /// Seconds left of a toast at the inn, and until the next.
    #[serde(skip)]
    pub cheer: f32,
    #[serde(skip)]
    pub cheer_in: f32,
    #[serde(skip)]
    pub shadows: Vec<crate::fishing::Shadow>,
    #[serde(skip)]
    pub shadow_map: Option<MapId>,
    #[serde(skip)]
    pub acc_min: f32,
    #[serde(skip)]
    pub freeze_time: bool,
    #[serde(skip)]
    pub warp_cool: f32,
}

impl World {
    pub fn new(seed: u64, name: &str, farm: &str, avatar: Avatar) -> World {
        let mut inv: Vec<Option<Stack>> = vec![None; INV_SIZE];
        for (i, t) in ["hoe", "can", "axe", "pick", "scythe", "sword", "rod"].iter().enumerate() {
            inv[i] = Some(Stack::new(it(t), 1));
        }
        inv[7] = Some(Stack::new(it("turnip_seeds"), 15));
        inv[8] = Some(Stack::new(it("bread"), 3));
        let mut w = World {
            version: 6,
            seed,
            rng: Rng::new(seed),
            min: DAY_START,
            day: 0,
            weather: Weather::Sun,
            tomorrow: Weather::Sun,
            p: Player {
                name: name.into(),
                farm: farm.into(),
                avatar,
                map: MapId::FarmHouse,
                x: 4.5 * TILE,
                y: 5.8 * TILE,
                dir: Dir::Down,
                stamina: 100.0,
                max_stamina: 100.0,
                health: 100.0,
                max_health: 100.0,
                mana: 4.0,
                max_mana: 4.0,
                essence: 0,
                gold: 500,
                inv,
                sel: 0,
                xp: [0; 9],
                perks: BTreeSet::new(),
                spells: vec![],
                tiers: BTreeMap::new(),
                upgrading: None,
                buffs: vec![],
                house: 0,
                spouse: None,
                z: 0.0,
                vz: 0.0,
                moving: false,
                swim: false,
                walk: 0.0,
                act: None,
                charge: 0.0,
                hurt: 0.0,
                cool: 0.0,
                seat: None,
                rest: 0.0,
                dance: 0.0,
                armed: false,
            },
            soil: BTreeMap::new(),
            objs: BTreeMap::new(),
            npcs: crate::npc::spawn_all(),
            animals: vec![],
            coop: 0,
            barn: 0,
            hay: 0,
            ship: vec![],
            renown: 0,
            rank_claimed: 1,
            requests: vec![],
            flags: BTreeSet::new(),
            stats: BTreeMap::new(),
            quests: vec![],
            quests_done: BTreeSet::new(),
            seen_events: BTreeSet::new(),
            museum: BTreeSet::new(),
            collection: BTreeMap::new(),
            deepest: 0,
            fest_done: None,
            works: BTreeMap::new(),
            build_queue: None,
            last_summary: Summary::default(),
            ev: vec![],
            mine: None,
            fishing: None,
            scene: None,
            fest: None,
            heard: BTreeMap::new(),
            errands: BTreeMap::new(),
            chat: None,
            bubbles: vec![],
            banter: None,
            chatter: 4.0,
            greeted: BTreeSet::new(),
            cheer: 0.0,
            cheer_in: 9.0,
            shadows: vec![],
            shadow_map: None,
            acc_min: 0.0,
            freeze_time: false,
            warp_cool: 0.0,
        };
        w.populate();
        for q in ["start_till", "start_plant", "start_talk", "start_board"] {
            w.quests.push(q.into());
        }
        w.start_day();
        w
    }

    // ---- calendar ----
    pub fn season(&self) -> usize {
        (self.day / 28 % 4) as usize
    }
    pub fn dom(&self) -> u32 {
        self.day % 28 + 1
    }
    pub fn year(&self) -> u32 {
        self.day / 112 + 1
    }
    pub fn weekday(&self) -> usize {
        (self.day % 7) as usize
    }
    pub fn hour(&self) -> f32 {
        self.min / 60.0
    }
    /// When the sun comes up and goes down today. The longest day falls in the middle of summer, the shortest in the middle of winter.
    pub fn sun(&self) -> (f32, f32) {
        let k = ((self.day % 112) as f32 - 41.5) / 112.0 * TAU;
        (6.0 - 1.0 * k.cos(), 19.0 + 1.6 * k.cos())
    }
    /// Dark enough outside for lamps.
    pub fn is_dark(&self) -> bool {
        let (up, down) = self.sun();
        self.hour() > down - 0.9 || self.hour() < up + 0.5
    }
    /// The weather to be seen: a story scene can bring its own.
    pub fn sky(&self) -> Weather {
        self.scene.as_ref().and_then(|s| s.sky).unwrap_or(self.weather)
    }
    pub fn raining(&self) -> bool {
        matches!(self.sky(), Weather::Rain | Weather::Storm)
    }
    pub fn clock(&self) -> String {
        let m = (self.min as u32 / 10) * 10;
        let h = m / 60 % 24;
        let (h12, ap) = (if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "am" } else { "pm" });
        format!("{}:{:02} {}", h12, m % 60, ap)
    }
    pub fn luck(&self) -> f32 {
        let mut r = Rng::mix(&[self.seed, self.day as u64, 77]);
        (r.f() * 2.0 - 1.0) * 0.1 + self.p.buff("luck") as f32 * 0.05
    }

    // ---- helpers ----
    pub fn map(&self, id: MapId) -> &Map {
        if id == MapId::Mine {
            if let Some(m) = &self.mine {
                return &m.map;
            }
        }
        static_map(id)
    }
    pub fn obj(&self, m: MapId, x: i32, y: i32) -> Option<&Obj> {
        self.objs.get(&m)?.get(&(x, y))
    }
    pub fn obj_mut(&mut self, m: MapId, x: i32, y: i32) -> Option<&mut Obj> {
        self.objs.get_mut(&m)?.get_mut(&(x, y))
    }
    pub fn put(&mut self, m: MapId, x: i32, y: i32, o: Obj) {
        self.objs.entry(m).or_default().insert((x, y), o);
    }
    pub fn remove(&mut self, m: MapId, x: i32, y: i32) -> Option<Obj> {
        self.objs.get_mut(&m)?.remove(&(x, y))
    }
    pub fn flag(&self, f: &str) -> bool {
        self.flags.contains(f)
    }
    pub fn stat(&self, k: &str) -> u32 {
        *self.stats.get(k).unwrap_or(&0)
    }
    pub fn count(&mut self, k: &str, n: u32) {
        *self.stats.entry(k.into()).or_default() += n;
    }
    pub fn sfx(&mut self, s: &'static str) {
        self.ev.push(Ev::Sfx(s));
    }
    pub fn toast(&mut self, s: impl Into<String>) {
        self.ev.push(Ev::Toast(s.into()));
    }
    pub fn fx(&mut self, k: &'static str, tx: i32, ty: i32) {
        self.ev.push(Ev::Fx(k, self.p.map, tx as f32 * TILE + 8.0, ty as f32 * TILE + 8.0));
    }

    /// Give the player an item with toast, collection log and overflow handling.
    pub fn give(&mut self, s: Stack) {
        if s.n == 0 {
            return;
        }
        *self.collection.entry(s.id.key().into()).or_default() += s.n;
        let left = self.p.give(s.clone());
        self.ev.push(Ev::Got(s.clone()));
        if left > 0 {
            // Never lose items: the overflow is posted to the shipping bin.
            self.ship.push(Stack { n: left, ..s });
            self.toast("Bag full! The rest went to your shipping bin.");
        }
    }
    pub fn xp(&mut self, skill: usize, n: u32) {
        let a = self.p.level(skill);
        self.p.xp[skill] += n;
        // Doing things well leaves Essence behind (Mistria's perk currency).
        let e = &mut self.stats.entry("xp_total".into()).or_default();
        let before = **e / 25;
        **e += n;
        let gain = **e / 25 - before;
        let gain = if self.p.perk("essence1") { gain + gain / 3 } else { gain };
        self.p.essence += gain;
        let b = self.p.level(skill);
        if b > a {
            self.ev.push(Ev::Level(skill, b));
            self.ev.push(Ev::Sfx("levelup"));
        }
    }
    pub fn add_renown(&mut self, n: u32) {
        let a = self.rank();
        self.renown += n;
        if self.rank() > a {
            self.toast(format!(
                "Wickmere is now a Rank {} town: {}! Claim your reward by the board.",
                self.rank(),
                RANKS[self.rank() as usize - 1].0
            ));
            self.sfx("fanfare");
        }
    }
    pub fn rank(&self) -> u32 {
        RANKS.iter().filter(|r| self.renown >= r.1).count() as u32
    }
    pub fn tile_blocked(&self, m: MapId, tx: i32, ty: i32, air: bool) -> bool {
        let map = self.map(m);
        if !map.inside(tx, ty) {
            return true;
        }
        if map.is_solid(tx, ty) {
            return !(air && map.low[(ty * map.w + tx) as usize]);
        }
        if m == MapId::Town && (self.work_sign(m, tx, ty) || map.warp_at(tx, ty).is_some_and(|w| self.shut(w.to))) {
            return true;
        }
        if let Some(o) = self.obj(m, tx, ty) {
            if o.solid() && !(air && o.low()) {
                return true;
            }
        }
        if m == MapId::Farm {
            if self.farm_building_blocks(tx, ty) {
                return true;
            }
            if let Some(Soil { crop: Some(c), .. }) = self.soil.get(&(tx, ty)) {
                if c.def().form == "trellis" && c.stage > 0 && !air {
                    return true;
                }
            }
        }
        false
    }
    pub fn box_blocked(&self, m: MapId, x: f32, y: f32, air: bool) -> bool {
        for (dx, dy) in [(-5.0, -6.0), (4.9, -6.0), (-5.0, -0.1), (4.9, -0.1)] {
            let (tx, ty) = tile_at(x + dx, y + dy);
            if self.tile_blocked(m, tx, ty, air) {
                return true;
            }
        }
        false
    }

    // ---- main tick ----
    pub fn tick(&mut self, dt: f32, c: &Control) {
        let dt = dt.min(0.1);
        if self.scene.is_some() {
            self.tick_scene(dt);
            return;
        }
        self.warp_cool = (self.warp_cool - dt).max(0.0);
        if !self.freeze_time && self.fest.as_ref().is_none_or(|f| f.active.is_none()) {
            self.pass_time(dt / SEC_PER_MIN);
            if self.scene.is_some() {
                return;
            }
        }
        self.tick_player(dt, c);
        self.tick_fishing(dt, c);
        self.tick_npcs(dt);
        self.tick_life(dt);
        self.tick_banter(dt);
        self.tick_errands();
        self.tick_animals(dt);
        self.tick_mine(dt);
        self.tick_fest(dt);
        self.tick_shadows(dt);
        if self.p.health <= 0.0 || self.min >= DAY_END {
            self.end_day(true);
        }
    }

    pub fn pass_time(&mut self, minutes: f32) {
        self.min += minutes;
        self.acc_min += minutes;
        for b in &mut self.p.buffs {
            b.left -= minutes;
        }
        self.p.buffs.retain(|b| b.left > 0.0);
        for m in self.objs.values_mut() {
            for o in m.values_mut() {
                if let Obj::Machine { input, left, .. } = o {
                    if input.is_some() && *left > 0.0 {
                        *left -= minutes
                    }
                }
            }
        }
        if self.acc_min >= 10.0 {
            self.acc_min -= 10.0;
            self.schedule_npcs();
            // it may open, or wind down, while you stand there; never mid-contest
            if self.fest.as_ref().is_none_or(|f| f.active.is_none()) {
                self.check_festival_entry()
            }
            self.check_events();
            if (self.min as u32) / 10 == 1090 / 10 && self.inn_party() && self.p.map != MapId::Inn {
                self.toast("It's Friday. The whole village is off to the inn.");
            }
            if (self.min as u32) / 10 == 1440 / 10 {
                self.toast("It's midnight. You should get some sleep soon.");
            }
        }
    }

    /// Move the player between maps.
    pub fn warp(&mut self, m: MapId, tx: i32, ty: i32) {
        let old = self.p.map;
        self.p.map = m;
        self.p.x = tx as f32 * TILE + 8.0;
        self.p.y = ty as f32 * TILE + 13.0;
        self.p.act = None;
        (self.p.seat, self.p.dance, self.cheer_in) = (None, 0.0, 9.0);
        self.bubbles.clear();
        self.banter = None;
        self.p.z = 0.0;
        self.p.vz = 0.0;
        self.fishing = None;
        self.warp_cool = 0.4;
        self.p.swim = self.map(m).at(tx, ty) == G::Water;
        self.ev.push(Ev::Warp);
        if old == MapId::Mine && m != MapId::Mine {
            self.mine = None;
            self.objs.remove(&MapId::Mine);
        }
        self.check_festival_entry();
        if self.scene.is_none() {
            self.check_events();
        }
    }

    pub fn save(&self) -> Result<String, String> {
        ron::to_string(self).map_err(|e| e.to_string())
    }
    pub fn load(s: &str) -> Result<World, String> {
        let mut w: World = ron::from_str(s).map_err(|e| e.to_string())?;
        // Villagers added by later versions of the game get appended.
        let fresh = crate::npc::spawn_all();
        for n in fresh.into_iter().skip(w.npcs.len()) {
            w.npcs.push(n);
        }
        // Villages that never fell down: only the two new plots are still to come.
        if w.version < 4 {
            w.settle_into_new_maps()
        }
        if w.version < 3 {
            w.finish_works(&["bakery", "bandstand"])
        }
        // The inside of the farmhouse was never out of order in older saves.
        if w.version < 5 {
            w.finish_home()
        }
        if w.version < 6 {
            w.settle_farm()
        }
        w.version = 6;
        if w.p.map == MapId::Mine {
            w.p.map = MapId::FarmHouse;
            w.p.x = 4.5 * TILE;
            w.p.y = 5.8 * TILE;
        }
        // back to where the hour finds them, remembering who has been spoken to today
        let seen: Vec<_> = w.npcs.iter().map(|n| (n.talked, n.gifted)).collect();
        w.place_npcs_for_day();
        for (n, s) in w.npcs.iter_mut().zip(seen) {
            (n.talked, n.gifted) = s
        }
        Ok(w)
    }
    pub fn arc_map(m: Map) -> Arc<Map> {
        Arc::new(m)
    }
}

/// (name, renown needed, what changes)
pub const RANKS: [(&str, u32, &str); 10] = [
    ("Smoulder", 0, "A quiet place."),
    ("Spark", 60, "The mine gate can be opened."),
    ("Candle", 160, "Zephyrine's Saturday cart brings rarer stock."),
    ("Taper", 320, "Mina stocks better compost and saplings."),
    ("Lamp", 540, "Emeric can work gold. Silver bars for sale."),
    ("Lantern", 820, "Bram offers the finest upgrades."),
    ("Hearth", 1180, "Requests pay a quarter more."),
    ("Beacon", 1620, "Emeric can work glimmerite."),
    ("Lighthouse", 2150, "Everything ships for 5% more."),
    ("Daybreak", 2800, "Wickmere, as it was meant to be."),
];
