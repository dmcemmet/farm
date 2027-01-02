//! The Underglow: 100 generated floors, five biomes, monsters and combat.
use crate::data::*;
use crate::map::*;
use crate::rng::{hash2, Rng};
use crate::world::*;
use std::f32::consts::{PI, TAU};

pub mod digger;
mod fight;
pub(crate) mod floors;
mod minds;
pub mod sluice;
pub mod strzyga;
mod temple;
use floors::spawn;
pub use floors::TREASURE;

/// How a monster behaves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ai {
    Hop,
    Fly,
    Ambush,
    Shoot,
    Chase,
    Shade,
    /// In the water, and out of it only to bite.
    Lurk,
    Roll,
    Boss,
}

/// A kind of monster, as it is on the first floor it lives on.
pub struct MonKind {
    pub id: &'static str,
    pub name: &'static str,
    pub ai: Ai,
    pub hp: i32,
    pub dmg: i32,
    pub speed: f32,
    /// Combat experience for getting the better of it.
    pub xp: u32,
    pub loot: &'static str,
    /// The stretch of the mine it lives in. 9 never turns up by itself.
    pub biome: u32,
    pub col: (u32, u32),
}

impl MonKind {
    /// How much it can take, on a floor.
    pub fn life(&self, floor: u32) -> i32 {
        if self.ai == Ai::Boss {
            self.hp
        } else {
            self.hp + self.hp * ((floor - 1) % 20) as i32 / 30
        }
    }
    /// What a hit from one takes off you, with nothing on. They bite harder towards the bottom of each stretch, and the
    /// further down they live, the more they reckon with armour.
    pub fn bite(&self, floor: u32) -> i32 {
        let way = if self.ai == Ai::Boss { 0.5 } else { ((floor.max(1) - 1) % 20) as f32 / 19.0 };
        (self.dmg as f32 * (0.85 + way * 0.3) * [1.0, 1.05, 1.1, 1.15, 1.2][self.biome.min(4) as usize]).round() as i32
    }
}

macro_rules! mk {
    ($id:expr,$n:expr,$ai:ident,$hp:expr,$d:expr,$s:expr,$xp:expr,$l:expr,$b:expr,$c:expr) => {
        MonKind { id: $id, name: $n, ai: Ai::$ai, hp: $hp, dmg: $d, speed: $s, xp: $xp, loot: $l, biome: $b, col: $c }
    };
}

/// What lives in the drains is found nowhere else.
pub const DRAIN: u32 = 8;

/// Every monster. The columns are the fields of `MonKind`, in order, and the code goes by position.
pub const MONSTERS: [MonKind; 21] = [
    mk!("slime", "Moss Slime", Hop, 24, 8, 78.0, 4, "slime_goo", 0, (0x68c860, 0xc0ffb0)),
    mk!("bat", "Cave Bat", Fly, 18, 9, 62.0, 5, "bat_wing", 0, (0x6e5860, 0xb89a98)),
    mk!("clod", "Rock Clod", Ambush, 36, 10, 48.0, 7, "clod_core", 0, (0x9aa0ac, 0xf0a870)),
    mk!("tideslime", "Tide Slime", Hop, 72, 10, 86.0, 8, "slime_goo", 1, (0x4898d8, 0xb0e8ff)),
    mk!("crab", "Lantern Crab", Chase, 90, 12, 56.0, 10, "crab_shell", 1, (0xd06848, 0xffb090)),
    mk!("jelly", "Drift Jelly", Shoot, 64, 11, 26.0, 10, "slime_goo", 1, (0xd888c8, 0xffe0f8)),
    mk!("sporeling", "Sporeling", Shoot, 125, 13, 30.0, 13, "spore_cap", 2, (0xa04c5c, 0xf0dcc0)),
    mk!("rootling", "Rootling", Chase, 165, 15, 62.0, 14, "fiber", 2, (0x8a6840, 0x90c858)),
    mk!("deepclod", "Deep Clod", Ambush, 190, 16, 54.0, 15, "clod_core", 2, (0x7a7a90, 0xd0e0f8)),
    mk!("ember", "Ember Wisp", Shoot, 230, 15, 42.0, 18, "ember_ash", 3, (0xf06828, 0xffe060)),
    mk!("magslime", "Magma Slime", Hop, 290, 17, 96.0, 20, "slime_goo", 3, (0xd84020, 0xffb040)),
    mk!("cinderbat", "Cinder Bat", Fly, 220, 16, 78.0, 18, "bat_wing", 3, (0x8a3028, 0xff9040)),
    mk!("bonelamp", "Bonelamp", Chase, 400, 19, 66.0, 25, "bone_shard", 4, (0xece4d0, 0x58d8c8)),
    mk!("shade", "Gloamling", Shade, 340, 20, 84.0, 28, "gloam_wisp", 4, (0x4c4250, 0xf0c070)),
    mk!("ghostbat", "Pale Flit", Fly, 310, 18, 88.0, 24, "gloam_wisp", 4, (0xb8c0c8, 0xffffff)),
    mk!("gloam", "The Gloam", Boss, 4500, 15, 40.0, 500, "gloam_wisp", 9, (0x443844, 0xf0b058)),
    mk!("unsaid", "Morwen o' the Hush", Boss, 6000, 34, 58.0, 400, "", 9, (0x74604e, 0xc4ac8c)),
    mk!("silter", "Silter", Ambush, 200, 14, 50.0, 20, "clay", DRAIN, (0x5c5848, 0xd8c890)),
    mk!("snapper", "Drain Pike", Lurk, 230, 15, 46.0, 22, "pike", DRAIN, (0x6c8068, 0xe0d8a8)),
    mk!("rustball", "Rustball", Roll, 280, 16, 40.0, 22, "iron_ore", DRAIN, (0x98603c, 0xd8a070)),
    mk!("eel", "The Bellkeeper", Boss, 3000, 22, 92.0, 350, "", 9, (0x485448, 0xb8b088)),
];

/// A monster on this floor.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Mon {
    /// Its place in `MONSTERS`.
    pub kind: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max: i32,
    /// Seconds left of what it is doing.
    pub t: f32,
    /// `ROAM`, `WIND`, `STRIKE`, `REST`, `HID` or `GONE`.
    pub state: u8,
    /// Seconds left of showing white, where it has been hit.
    pub flash: f32,
    /// How far off the ground.
    pub z: f32,
    pub anim: f32,
    pub dead: bool,
    /// How long the present state lasts altogether; `t` is what is left of it.
    pub len: f32,
    /// Which attack is coming, or how many are left of it.
    pub what: u8,
    /// Being shoved, in pixels a second.
    pub kick: (f32, f32),
    /// Seconds of reeling left.
    pub reel: f32,
    /// Seconds left of being slowed.
    pub slow: f32,
    /// It is the cold that slows it, and not roots.
    pub cold: bool,
    /// Seconds left, damage each half second, and whether it is spores and not fire.
    pub burn: (f32, i32, bool),
    /// The last flying thing that went through it.
    pub by: u32,
    /// How many more times it will do what it's doing.
    #[serde(default)]
    pub more: u8,
    /// The temper it was last seen in, what it had when it sat down to eat, and seconds until it is hungry again.
    #[serde(default)]
    pub mood: u8,
    #[serde(default)]
    pub held: i32,
    #[serde(default)]
    pub fed: f32,
    /// Where it belongs, and seconds until the thing that hurts it most can be done again.
    #[serde(default)]
    pub home: (f32, f32),
    #[serde(default)]
    pub cool: f32,
}

/// What a monster is doing.
pub const ROAM: u8 = 0;
/// About to strike. The time to hit it, or to get out of the way.
pub const WIND: u8 = 1;
/// Striking. This is when touching it hurts most.
pub const STRIKE: u8 = 2;
/// Getting its breath back. It does no harm.
pub const REST: u8 = 3;
/// Pretending to be a rock.
pub const HID: u8 = 4;
/// Nowhere at all.
pub const GONE: u8 = 5;

impl Mon {
    pub fn k(&self) -> &'static MonKind {
        &MONSTERS[self.kind]
    }
    /// It can be hit.
    pub fn there(&self) -> bool {
        !self.dead && self.state != GONE
    }
    /// Near enough, or angry enough, to be what this is all about.
    pub fn looms(&self, p: (f32, f32)) -> bool {
        let near = (self.x - p.0).abs() < 190.0 && (self.y - p.1).abs() < 170.0;
        self.k().ai == Ai::Boss && !self.dead && (near || self.k().id != "eel")
    }
    /// How big it is, from the middle, in pixels.
    pub fn girth(&self) -> f32 {
        if self.fed > 0.0 && self.k().id == "eel" {
            30.0
        } else if self.k().ai == Ai::Boss {
            18.0
        } else {
            6.0
        }
    }
    /// How far along it is with what it's doing, 0 to 1.
    pub fn part(&self) -> f32 {
        (1.0 - self.t / self.len.max(0.01)).clamp(0.0, 1.0)
    }
    /// Its shell is up, and only something heavy gets through.
    pub fn guarded(&self) -> bool {
        self.k().id == "crab" && self.state == ROAM && self.reel <= 0.0
    }
    fn go(&mut self, state: u8, t: f32) {
        (self.state, self.t, self.len) = (state, t, t)
    }
}

/// One blow, however it is delivered.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub dmg: f32,
    pub push: (f32, f32),
    pub reel: f32,
    pub knack: crate::arms::Knack,
    pub crit: f32,
    /// Gets through a shell.
    pub breaks: bool,
    /// It came of another blow, so it sets off nothing more.
    pub quiet: bool,
}
/// Something of yours in the air.
#[derive(Clone, Debug)]
pub struct Bolt {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub blow: Blow,
    /// Goes through monsters.
    pub through: bool,
    pub big: bool,
    /// How wide it bursts when it hits something.
    pub burst: f32,
    pub id: u32,
}

/// Something a monster has thrown. What you throw is a `Bolt`.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub dmg: i32,
    pub col: u32,
}

/// What sort of floor it is, and so what has to be done to get off it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum FloorKind {
    Normal,
    /// Every fifth floor. The lift stops here from now on.
    Lift,
    /// The way down opens once nothing is left alive.
    Arena,
    /// The way down is sealed until the lever is pulled. On every twentieth floor that costs something: see `seal_cost`.
    Lever,
    Treasure,
    Fountain,
    Boss,
    /// The one that was built, and not dug.
    Temple,
    /// The cellar of the Mausoleum.
    Under,
    /// The drains between the mine and the fen.
    Sluice,
}

/// The floor you are on. Only one exists at a time.
pub struct Mine {
    pub floor: u32,
    pub map: Map,
    pub mons: Vec<Mon>,
    pub shots: Vec<Shot>,
    pub bolts: Vec<Bolt>,
    /// Bolts so far.
    pub count: u32,
    /// A held breath, when a blow tells.
    pub stop: f32,
    pub kind: FloorKind,
    /// The way down has been found.
    pub ladder: bool,
    /// Where you came in.
    pub start: (i32, i32),
    /// Torsten, if he is with you.
    pub friend: Option<crate::hunter::Friend>,
    /// The lamp in the breastplate has done what it can on this floor.
    pub spared: bool,
}

/// The five stretches of the mine, twenty floors each.
pub const BIOMES: [&str; 5] = ["Upper Hollows", "Tidal Caves", "Deeproot", "Cinderways", "Lantern Ruins"];

pub fn biome(floor: u32) -> u32 {
    ((floor.max(1) - 1) / 20).min(4)
}

/// Offerings that break the seal on floors 20, 40, 60 and 80.
pub fn seal_cost(floor: u32) -> Option<[(&'static str, u32); 2]> {
    Some(match floor {
        20 => [("copper_bar", 3), ("quartz", 2)],
        40 => [("iron_bar", 4), ("aquamarine", 1)],
        60 => [("silver_bar", 4), ("emerald", 1)],
        80 => [("gold_bar", 4), ("ruby", 1)],
        _ => return None,
    })
}
/// What one in a good many of them has about it, by what the rest leave behind.
pub const RARE: [(&str, &str); 8] = [
    ("slime_goo", "slime_pearl"),
    ("bat_wing", "echo_bone"),
    ("clod_core", "clod_eye"),
    ("crab_shell", "blue_claw"),
    ("spore_cap", "queen_spore"),
    ("ember_ash", "ember_heart"),
    ("bone_shard", "gold_tooth"),
    ("gloam_wisp", "gloam_eye"),
];
/// How often, and how often when somebody has asked for one.
pub const RARELY: (f32, f32) = (0.03, 0.15);
