//! The whole mutable game state plus the top-level tick.
use crate::data::*;
use crate::map::*;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::TAU;

pub mod avatar;
mod drops;
mod moment;
mod pack;
mod player;
pub use avatar::*;
pub use drops::*;
pub use pack::*;
pub use player::*;

/// Real seconds per in-game minute (Stardew's pace: 10 minutes every 7 seconds).
pub const SEC_PER_MIN: f32 = 0.7;

/// Six in the morning, in minutes since midnight.
pub const DAY_START: f32 = 360.0;

/// Two at night. Anybody still up falls asleep where they stand.
pub const DAY_END: f32 = 1560.0;

/// A plant in a bed. `farm::grow` takes it through a day.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Crop {
    pub item: ItemId,
    /// Its place in `CropDef::stages`; past the last one it is ripe.
    pub stage: u8,
    /// Days in this stage, or since it was last picked.
    pub day: u8,
    /// Picked, and bearing again before long.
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

/// A bed that has been dug.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Soil {
    pub water: bool,
    pub fert: Option<ItemId>,
    pub crop: Option<Crop>,
    /// How far the grass has taken it back since anything grew here, up to `crate::farm::WILD`.
    #[serde(default)]
    pub wild: u8,
}

/// Kinds of rock, by the number in `Obj::Rock`.
pub const ROCKS: [&str; 10] =
    ["stone", "copper_ore", "iron_ore", "silver_ore", "gold_ore", "glimmer_ore", "gem", "coal", "geode", "boulder"];
/// Fruit trees, by their number in `Obj::Tree` less 10, and the season they bear in.
pub const FRUIT_TREES: [(&str, usize); 6] = [("apple", 2), ("cherry", 0), ("peach", 1), ("orange", 1), ("plum", 2), ("pear", 0)];

/// Something on a tile that can be got rid of: what grows wild, and what the player puts down. What is always there is
/// a `map::Prop`.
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
    /// Something that grew or fell there by itself and is in the way.
    pub fn debris(&self) -> bool {
        matches!(self, Obj::Tree { kind: 0..=9, .. } | Obj::Rock { .. } | Obj::Twig | Obj::Stump { .. } | Obj::BigStump { .. })
    }
    pub fn solid(&self) -> bool {
        match self {
            Obj::Weed(_) | Obj::Grass(_) | Obj::Forage(_) | Obj::Dig | Obj::Ladder => false,
            Obj::Tree { stage, .. } => *stage > 0,
            Obj::Deco(i) => !i.key().ends_with("_path") && !matches!(i.key(), "garden_bench" | "rose_arch"),
            Obj::Machine { id, .. } => !id.key().starts_with("sprinkler"),
            _ => true,
        }
    }
    /// Can be hopped over.
    pub fn low(&self) -> bool {
        match self {
            Obj::Twig | Obj::Rock { .. } | Obj::Crate(_) => true,
            Obj::Deco(i) => matches!(i.key(), "fence" | "white_fence" | "torch" | "flower_pot" | "flower_trough" | "pinwheel"),
            Obj::Tree { stage, .. } => *stage < 3,
            _ => false,
        }
    }
}

/// The way somebody faces.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize, Default)]
pub enum Dir {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

impl Dir {
    /// A step that way, in tiles.
    pub fn v(self) -> (i32, i32) {
        match self {
            Dir::Down => (0, 1),
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    /// The way that is nearest to going by this much.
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

/// What it is like out.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Weather {
    Sun,
    Rain,
    Storm,
    Snow,
    Wind,
    /// A scorching day, in summer: working outside wears you out.
    Heat,
}

/// What a scorching day does to the price of every job outside.
pub const HEAT: f32 = 1.5;

/// A card on the board in the square: somebody wants something, and pays for it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub npc: usize,
    pub item: ItemId,
    pub n: u32,
    pub gold: i64,
    pub renown: u32,
    /// The last day it can be taken or, once it has been, brought.
    pub until: u32,
    /// How many days there are to do it in, once it has been taken.
    #[serde(default)]
    pub days: u32,
    /// The day it was first thought of.
    #[serde(default)]
    pub born: u32,
    pub text: String,
    /// The player has said they'll see to it.
    #[serde(default)]
    pub taken: bool,
}

/// Things the presentation layer reacts to. Drained every frame.
#[derive(Clone, Debug, PartialEq)]
pub enum Ev {
    Sfx(&'static str),
    Toast(String),
    /// A job is done, and whether its pay is waiting in the journal.
    Finished(String, bool),
    /// There is something new on somebody's page.
    Learned(usize),
    Got(Stack),
    Level(usize, u32),
    Fx(&'static str, MapId, f32, f32),
    Num(MapId, f32, f32, i32, bool),
    /// Bits of a monster, in its colour, and how many.
    Bits(f32, f32, u32, u8),
    /// A spark from one monster to another.
    Arc((f32, f32), (f32, f32)),
    Shake(f32),
    Flash(f32),
    Say {
        npc: usize,
        mood: String,
        text: String,
    },
    Note(String),
    /// A line from somebody who is only passing through.
    Guest(&'static str, String),
    Open(Ui),
    Warp,
    Emote(usize, char),
}

/// Something the rules want opened. Which page that is, `game::menus` decides.
#[derive(Clone, Debug, PartialEq)]
pub enum Ui {
    Shop(String),
    Chest(MapId, i32, i32),
    Cook,
    /// The anvil on your own farm.
    Forge,
    Wardrobe,
    Radio,
    /// The mailbox on the farm.
    Mail,
    /// The post office counter.
    Cards,
    Calendar,
    Board,
    /// A job in the town, by its id.
    Works(String),
    Ship,
    /// The museum's page, open at the room that this set is in.
    Museum(usize),
    Perks,
    Shrine,
    Lift,
    Sleep,
    Festival,
    Smith,
    Build,
    /// Moving the furniture about, in your own house.
    Arrange,
    Ranch,
    DaySummary,
}

/// What the page after a night's sleep says.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Summary {
    /// What was sold: what it was, how many, and for how much.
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
    pub interact_held: bool,
    pub jump: bool,
    /// Pointer position in world pixels when a pointer is driving.
    pub aim: Option<(f32, f32)>,
    pub spell: Option<usize>,
    /// The pointer is going from tile to tile: work at once, and don't gather strength for a wide stroke.
    pub quick: bool,
}

/// Everything there is to know about a game. What is marked `#[serde(skip)]` is lost when it is saved, unless
/// `world/moment.rs` keeps it.
#[derive(Serialize, Deserialize)]
pub struct World {
    /// What the save looked like when it was written: see `VERSION`.
    pub version: u32,
    pub seed: u64,
    /// The dice. Anything that only shows, or that must not depend on what went before, throws dice of its own with
    /// `Rng::mix`.
    pub rng: Rng,
    /// Minutes since midnight, 360..1560
    pub min: f32,
    /// Days since the start, 0-based. 28 days per season, 4 seasons per year.
    pub day: u32,
    pub weather: Weather,
    pub tomorrow: Weather,
    /// The street lamps, and which of them are burning.
    #[serde(default)]
    pub lamps: crate::lamps::Lamps,
    #[serde(default)]
    pub post: crate::post::Post,
    /// Recipes learned from somebody or off a card.
    #[serde(default)]
    pub known: BTreeSet<String>,
    pub p: Player,
    /// The beds where you are: the farm's, or the greenhouse's while you're in it.
    pub soil: BTreeMap<(i32, i32), Soil>,
    /// The beds you aren't near: see `World::mind_beds`.
    #[serde(default)]
    pub beds: BTreeMap<(i32, i32), Soil>,
    /// It's the greenhouse's beds that are in `soil`.
    #[serde(default)]
    pub in_glass: bool,
    /// Buildings of your own, by what they are.
    #[serde(default)]
    pub plots: BTreeMap<String, crate::farm::Plot>,
    /// What stands on each map, by tile.
    pub objs: BTreeMap<MapId, BTreeMap<(i32, i32), Obj>>,
    pub npcs: Vec<crate::npc::Npc>,
    pub animals: Vec<crate::farm::Animal>,
    /// How big the coop is, from 0, which is a ruin, to 3. The barn is the same.
    pub coop: u8,
    pub barn: u8,
    pub hay: u32,
    /// What is in the shipping bin.
    pub ship: Vec<Stack>,
    pub renown: u32,
    /// The last rank whose present you have collected.
    pub rank_claimed: u32,
    pub requests: Vec<Request>,
    /// Cards that came down with nobody taking them, until they are tried again.
    #[serde(default)]
    pub shelf: Vec<Request>,
    /// When each of the neighbours' notices last went up.
    #[serde(default)]
    pub pins: BTreeMap<String, u32>,
    /// Things that have happened, by name. Most come from scenes.
    pub flags: BTreeSet<String>,
    /// Numbers by name: how many of this you've done, and the day you last did that. See `World::count`.
    pub stats: BTreeMap<String, u32>,
    pub quests: Vec<String>,
    pub quests_done: BTreeSet<String>,
    /// What has been written down about people, and whose page has something new on it.
    #[serde(default)]
    pub noted: BTreeSet<String>,
    #[serde(default)]
    pub fresh: BTreeSet<usize>,
    /// Finished jobs whose pay hasn't been collected yet.
    #[serde(default)]
    pub rewards: Vec<String>,
    /// The job being followed, which shows on the screen and the map.
    #[serde(default)]
    pub follow: Option<String>,
    pub seen_events: BTreeSet<String>,
    pub museum: BTreeSet<String>,
    /// Everything you have ever had, and how many.
    pub collection: BTreeMap<String, u32>,
    /// The deepest floor you have been on.
    pub deepest: u32,
    /// The festival whose contest you've been in today.
    pub fest_done: Option<String>,
    /// What Bram is building for you, and the day it will be ready.
    pub build_queue: Option<(String, u32)>,
    /// There's a cellar under the house.
    #[serde(default)]
    pub cellar: bool,
    #[serde(default)]
    pub works: BTreeMap<String, crate::works::Work>,
    pub last_summary: Summary,
    /// How much of Reedmere stands, worked out from `works`: see `reed.rs`.
    #[serde(skip)]
    pub reed: u8,
    /// The vines on Ladder Hill, and the wine from them.
    #[serde(default)]
    pub hill: crate::hill::Hill,
    /// What has happened since anybody last asked, for the screen and the speakers.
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
    /// Where the farm's old paths have been taken up.
    #[serde(default)]
    pub lifted: BTreeSet<(i32, i32)>,
    /// Your own house and what's in it.
    #[serde(default)]
    pub home: crate::home::Home,
    /// The house as it stands, once it isn't as it was found; and how often it has changed.
    #[serde(skip)]
    pub rooms: Option<Box<Map>>,
    #[serde(skip)]
    pub home_stamp: u32,
    /// Cut in the ice on the fen today; the night closes them.
    #[serde(default)]
    pub holes: BTreeSet<(i32, i32)>,
    /// Where the farm's own flowers and shrubs have been cleared.
    #[serde(default)]
    pub cleared: BTreeSet<(i32, i32)>,
    /// Words and letters that were still to be shown: who says it, if anybody, in what mood, and what.
    #[serde(default)]
    pub unread: Vec<(Option<String>, String, String)>,
    /// What lies about waiting to be picked up.
    #[serde(default)]
    pub drops: Vec<Drop>,
    /// You are standing over something you have no room for, and have been told.
    #[serde(skip)]
    pub full: bool,
    /// The piece of path being broken up, and the blows it has had.
    #[serde(skip)]
    pub breaking: ((i32, i32), i32),
    /// Blows that have marked a tree or a rock without bringing it down.
    #[serde(skip)]
    pub dents: BTreeMap<(MapId, i32, i32), u8>,
    /// The last thing you struck, and how many times running.
    #[serde(skip)]
    pub rhythm: ((i32, i32), u8),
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
    /// Seconds until somebody may be overheard again.
    #[serde(skip)]
    pub chatter: f32,
    /// Who has said good morning to whom today.
    #[serde(skip)]
    pub greeted: BTreeSet<(usize, usize)>,
    /// Seconds left of a toast at the inn, and until the next.
    #[serde(skip)]
    pub cheer: f32,
    #[serde(skip)]
    pub cheer_in: f32,
    #[serde(skip)]
    pub shadows: Vec<crate::fishing::Shadow>,
    /// The insects where you are.
    #[serde(skip)]
    pub swarm: crate::bugs::Swarm,
    /// The map those fish are for.
    #[serde(skip)]
    pub shadow_map: Option<MapId>,
    /// Minutes since people's days were last looked at.
    #[serde(skip)]
    pub acc_min: f32,
    /// The clock stands still, as in a practice.
    #[serde(skip)]
    pub freeze_time: bool,
    /// Torsten, while he lives at the inn.
    #[serde(skip)]
    pub lodger: Option<crate::stay::Stay>,
    /// And Morwen, in the next room.
    #[serde(skip)]
    pub ward: Option<crate::stay::Stay>,
    /// Seconds until a doorway works again, so that you don't go straight back.
    #[serde(skip)]
    pub warp_cool: f32,
}

/// What saves look like now. `World::load` brings older ones up to date.
const VERSION: u32 = 17;

/// Minutes since midnight as a clock shows them.
pub fn time(m: u32) -> String {
    let h = m / 60 % 24;
    format!("{}:{:02} {}", (h + 11) % 12 + 1, m % 60, if h < 12 { "am" } else { "pm" })
}

impl World {
    /// A new game, on the first morning.
    pub fn new(seed: u64, name: &str, farm: &str, avatar: Avatar) -> World {
        let mut inv: Vec<Option<Stack>> = vec![None; INV_SIZE];
        for (i, t) in ["hoe", "can", "axe", "pick", "scythe"].iter().enumerate() {
            inv[i] = Some(Stack::new(it(t), 1));
        }
        inv[5] = Some(Stack::new(it("turnip_seeds"), 15));
        let mut w = World {
            version: VERSION,
            seed,
            rng: Rng::new(seed),
            min: DAY_START,
            day: 0,
            weather: Weather::Sun,
            tomorrow: Weather::Sun,
            post: Default::default(),
            known: BTreeSet::new(),
            p: Player {
                name: name.into(),
                farm: farm.into(),
                avatar,
                map: MapId::FarmHouse,
                x: 4.5 * TILE,
                y: 5.8 * TILE,
                dir: Dir::Down,
                stamina: 100.0,
                water: crate::player::CAN[0],
                max_stamina: 100.0,
                health: 100.0,
                max_health: 100.0,
                mana: 4.0,
                max_mana: 4.0,
                essence: 0,
                gold: 500,
                inv,
                sel: 0,
                worn: [None; 3],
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
                glide: (0.0, 0.0),
                walk: 0.0,
                act: None,
                charge: 0.0,
                hurt: 0.0,
                cool: 0.0,
                seat: None,
                rest: 0.0,
                dance: 0.0,
                armed: false,
                power: 0.0,
                row: 0,
                follow: 0.0,
                queued: false,
                leap: false,
                kick: (0.0, 0.0),
                safe: 0.0,
                stoop: 0.0,
                stoop_at: ((0, 0), None),
                along: false,
            },
            soil: BTreeMap::new(),
            beds: BTreeMap::new(),
            in_glass: false,
            plots: BTreeMap::new(),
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
            shelf: vec![],
            pins: Default::default(),
            flags: BTreeSet::new(),
            stats: BTreeMap::new(),
            quests: vec![],
            quests_done: BTreeSet::new(),
            noted: BTreeSet::new(),
            fresh: BTreeSet::new(),
            rewards: vec![],
            follow: None,
            seen_events: BTreeSet::new(),
            museum: BTreeSet::new(),
            collection: BTreeMap::new(),
            deepest: 0,
            fest_done: None,
            works: BTreeMap::new(),
            reed: 0,
            hill: Default::default(),
            build_queue: None,
            cellar: false,
            last_summary: Summary::default(),
            ev: vec![],
            mine: None,
            fishing: None,
            scene: None,
            fest: None,
            heard: BTreeMap::new(),
            lifted: BTreeSet::new(),
            home: Default::default(),
            rooms: None,
            home_stamp: 0,
            holes: BTreeSet::new(),
            cleared: BTreeSet::new(),
            unread: vec![],
            lamps: Default::default(),
            drops: vec![],
            full: false,
            breaking: ((0, 0), 0),
            dents: BTreeMap::new(),
            rhythm: ((0, 0), 0),
            errands: BTreeMap::new(),
            chat: None,
            bubbles: vec![],
            banter: None,
            chatter: 4.0,
            greeted: BTreeSet::new(),
            cheer: 0.0,
            cheer_in: 9.0,
            lodger: None,
            ward: None,
            shadows: vec![],
            swarm: Default::default(),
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

    /// Everything a week or two of asking about would bring: the kit most tests and pictures start from.
    pub fn outfit(&mut self) {
        self.p.inv = vec![None; INV_SIZE];
        for (i, t) in ["hoe", "can", "axe", "pick", "scythe", "sword", "rod"].iter().enumerate() {
            self.p.inv[i] = Some(Stack::new(it(t), 1));
        }
        self.p.inv[7] = Some(Stack::new(it("turnip_seeds"), 15));
        self.p.inv[8] = Some(Stack::new(it("bread"), 3));
        self.flags.extend(crate::lessons::LOANS.map(|l| l.2.to_string()))
    }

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

    /// Is it scorching out here? Under a roof, or under the ground, it isn't.
    pub fn scorching(&self) -> bool {
        self.sky() == Weather::Heat && self.p.map.outdoor() && (8.0..20.0).contains(&self.hour())
    }

    pub fn raining(&self) -> bool {
        matches!(self.sky(), Weather::Rain | Weather::Storm)
    }

    pub fn clock(&self) -> String {
        time((self.min as u32 / 10) * 10)
    }

    pub fn luck(&self) -> f32 {
        let mut r = Rng::mix(&[self.seed, self.day as u64, 77]);
        (r.f() * 2.0 - 1.0) * 0.1 + self.p.buff("luck") as f32 * 0.05
    }

    /// A map as it is now. Most never change; the mine, your house and the drained fen do.
    pub fn map(&self, id: MapId) -> &Map {
        if id == MapId::Mine {
            if let Some(m) = &self.mine {
                return &m.map;
            }
        }
        if id == MapId::FarmHouse {
            if let Some(m) = &self.rooms {
                return m;
            }
        }
        if id == MapId::Fen && self.flag("fen_low") {
            return low_fen(self.reed);
        }
        static_map(id)
    }

    /// The map as it looks now: the farm without the paths that have been taken up.
    pub fn ground(&self, id: MapId) -> std::borrow::Cow<'_, Map> {
        let m = self.map(id);
        if id != MapId::Farm || self.lifted.is_empty() {
            return std::borrow::Cow::Borrowed(m);
        }
        let mut m = m.clone();
        for &(x, y) in &self.lifted {
            m.set(x, y, G::Grass)
        }
        std::borrow::Cow::Owned(m)
    }

    /// One of the farm's own paths, still in place.
    pub fn path_at(&self, x: i32, y: i32) -> bool {
        matches!(static_map(MapId::Farm).at(x, y), G::Dirt | G::Cobble) && !self.lifted.contains(&(x, y))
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
        self.dents.remove(&(m, x, y));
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

    /// Back into the bag, without a word.
    pub fn put_back(&mut self, s: Stack) {
        let left = self.p.give(s.clone());
        if left > 0 {
            self.ship.push(Stack { n: left, ..s })
        }
    }

    /// Experience in a skill, and the essence that comes with it.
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

    /// The town thinks better of you, and may go up a rank.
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

    /// Is there something in the way on this tile? `air` is for somebody in the middle of a jump.
    pub fn tile_blocked(&self, m: MapId, tx: i32, ty: i32, air: bool) -> bool {
        let map = self.map(m);
        if !map.inside(tx, ty) {
            return true;
        }
        if map.is_deep(tx, ty) && self.obj(m, tx, ty).is_none() && !self.frozen(m) {
            return true;
        }
        if map.is_solid(tx, ty) && !(m == MapId::Farm && self.cleared.contains(&(tx, ty))) {
            return !(air && map.low[(ty * map.w + tx) as usize]);
        }
        if self.hurdle_shut(m, tx, ty) || m == MapId::Fen && !air && self.holes.contains(&(tx, ty)) {
            return true;
        }
        if self.camp_blocks(m, (tx, ty)) {
            return true;
        }
        if m == MapId::Forest && !self.flag("hush_open") && (2..=3).contains(&tx) && (29..=31).contains(&ty) {
            return true;
        }
        if m == MapId::Fen && self.work_sign(m, tx, ty) {
            return true;
        }
        if m == MapId::Town && (self.work_sign(m, tx, ty) || map.warp_at(tx, ty).is_some_and(|w| self.shut(w.to))) {
            return true;
        }
        if self.pegged_out(m).any(|p| p.solid && p.covers(tx, ty)) {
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

    /// The same for the feet of somebody standing at this point, in pixels.
    pub fn box_blocked(&self, m: MapId, x: f32, y: f32, air: bool) -> bool {
        for (dx, dy) in [(-5.0, -6.0), (4.9, -6.0), (-5.0, -0.1), (4.9, -0.1)] {
            let (tx, ty) = tile_at(x + dx, y + dy);
            if self.tile_blocked(m, tx, ty, air) {
                return true;
            }
        }
        false
    }

    /// Moves the whole world on by `dt` seconds. Everything else that is called `tick_` is called from here.
    pub fn tick(&mut self, dt: f32, c: &Control) {
        let dt = dt.min(0.1);
        if self.scene.is_some() {
            self.tick_scene(dt);
            return;
        }
        if self.chat.is_none() && (self.min * 2.0) as u32 != ((self.min - dt / SEC_PER_MIN) * 2.0) as u32 {
            self.note_down()
        }
        self.warp_cool = (self.warp_cool - dt).max(0.0);
        if !self.freeze_time && !self.is_under() && self.fest.as_ref().is_none_or(|f| f.active.is_none()) {
            self.pass_time(dt / SEC_PER_MIN);
            if self.scene.is_some() {
                return;
            }
        }
        // when a blow tells, the fight holds still for an instant; what you press meanwhile is kept
        let held = self.mine.as_mut().is_some_and(|m| {
            m.stop -= dt;
            m.stop > 0.0
        });
        if held {
            self.p.queued |= c.use_pressed;
            self.p.leap |= c.jump
        } else {
            self.tick_player(dt, c);
        }
        self.mind_beds();
        self.tick_fishing(dt, c);
        self.tick_npcs(dt);
        self.tick_lodger(dt);
        self.tick_life(dt);
        self.tick_lamps(dt);
        self.tick_post();
        self.tick_supper();
        self.tick_date();
        self.tick_anniversary();
        self.tick_banter(dt);
        self.tick_errands();
        self.tick_animals(dt);
        if !held {
            self.tick_mine(dt);
        }
        self.tick_fest(dt);
        self.tick_shadows(dt);
        self.tick_bugs(dt);
        self.tick_drops(dt);
        if self.p.health <= 0.0 || self.min >= DAY_END {
            self.end_day(true);
        }
    }

    /// Moves the clock on. People and festivals are looked at every ten minutes of it.
    pub fn pass_time(&mut self, minutes: f32) {
        self.min += minutes;
        self.acc_min += minutes;
        for b in &mut self.p.buffs {
            b.left -= minutes;
        }
        self.p.buffs.retain(|b| b.left > 0.0);
        self.run_machines(minutes);
        if self.acc_min >= 10.0 {
            self.acc_min -= 10.0;
            self.schedule_npcs();
            // it may open, or wind down, while you stand there; never mid-contest
            if self.fest.as_ref().is_none_or(|f| f.active.is_none()) {
                self.check_festival_entry()
            }
            self.check_events();
            if (self.min as u32) / 10 == 1090 / 10 && self.inn_party() && self.p.map != MapId::Inn {
                self.toast("It's Friday. The whole town is off to the inn.");
            }
            if (self.min as u32) / 10 == 1440 / 10 {
                self.toast("It's midnight. You should get some sleep soon.");
            }
        }
    }

    fn run_machines(&mut self, minutes: f32) {
        for (id, m) in &mut self.objs {
            // it's cool and even under the house, and a keg likes that
            let pace = World::pace_of(*id);
            for o in m.values_mut() {
                if let Obj::Machine { id, input, left, .. } = o {
                    if input.is_some() && *left > 0.0 && id.key() != "cask" {
                        *left -= minutes * pace
                    }
                }
            }
        }
    }
    /// Sit and wait until so late. What you ate beforehand keeps.
    pub(crate) fn wait_until(&mut self, min: f32) {
        if self.min < min {
            self.run_machines(min - self.min);
            self.min = min;
            self.schedule_npcs()
        }
    }

    /// Move the player between maps.
    pub fn warp(&mut self, m: MapId, tx: i32, ty: i32) {
        let old = self.p.map;
        if old == MapId::Mine && m != old {
            self.sweep(48.0)
        }
        self.p.map = m;
        self.mind_beds();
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
        self.p.swim = self.wet_at(m, tx, ty);
        self.p.glide = (0.0, 0.0);
        self.ev.push(Ev::Warp);
        if old == MapId::Mine && m != MapId::Mine {
            self.mine = None;
            self.objs.remove(&MapId::Mine);
            self.drops.retain(|d| d.map != MapId::Mine);
        }
        self.check_festival_entry();
        if self.scene.is_none() {
            self.check_events();
        }
    }

    pub fn save(&self) -> Result<String, String> {
        Ok(ron::to_string(self).map_err(|e| e.to_string())? + &self.moment()?)
    }

    /// Reads a save, from this version or any before it, and brings it up to date.
    pub fn load(s: &str) -> Result<World, String> {
        let (s, moment) = World::parted(s);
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
        // Everybody used to start with these.
        if w.version < 7 {
            w.flags.extend(crate::lessons::LOANS.map(|l| l.2.to_string()))
        }
        if w.version < 8 {
            w.settle_square()
        }
        if w.version < 9 {
            w.settle_rooms()
        }
        if w.version < 10 {
            // the graveyard went over the river, and the river went down to the sea
            w.settle_into_new_maps();
            w.settle_wilds(&[MapId::Beach, MapId::Forest, MapId::Mountain])
        }
        if w.version < 11 {
            w.settle_into_new_maps();
            w.settle_trees();
            w.scatter(&[MapId::Hush]);
            // what was heard before there was a page for it
            w.note_down();
            w.fresh.clear();
            w.ev.clear();
            w.pin_notices()
        }
        if w.version < 12 {
            w.clear_boards()
        }
        if w.version < 13 {
            w.scatter(&[MapId::Fen]);
            w.clear_ways()
        }
        if w.version < 14 {
            w.clear_drain()
        }
        w.reed = w.reed_step();
        w.settle_home();
        if w.version < 15 {
            // the farmhouse has furniture that can be moved now, and Reedmere has been laid out afresh
            w.settle_house();
            w.settle_wilds(&[MapId::Fen])
        }
        if w.version < 16 {
            w.scatter(&[MapId::Hill])
        }
        // the museum has five rooms now, where it had one
        if w.version < 17 && w.p.map == MapId::Museum {
            let (x, y) = interior_entry(MapId::Museum);
            (w.p.x, w.p.y) = (x as f32 * TILE + 8.0, y as f32 * TILE + 13.0)
        }
        w.p.avatar.settle();
        w.version = w.version.max(VERSION);
        // back to where the hour finds them, remembering who has been spoken to today
        let seen: Vec<_> = w.npcs.iter().map(|n| (n.talked, n.gifted)).collect();
        let lamps = w.lamps.clone();
        w.place_npcs_for_day();
        for (n, s) in w.npcs.iter_mut().zip(seen) {
            (n.talked, n.gifted) = s
        }
        w.place_animals();
        // and on with whatever was going on
        let on = moment.is_some_and(|m| w.resume(m));
        if on {
            w.lamps = lamps.at(w.min)
        }
        if w.p.map == MapId::Mine && w.mine.is_none() || w.p.map == MapId::Void && !on {
            w.p.map = MapId::FarmHouse;
            w.p.x = 4.5 * TILE;
            w.p.y = 5.8 * TILE;
        }
        if w.mine.is_none() {
            w.objs.remove(&MapId::Mine);
            w.drops.retain(|d| d.map != MapId::Mine)
        }
        Ok(w)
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
