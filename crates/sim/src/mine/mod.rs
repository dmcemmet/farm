//! The Underglow: 100 generated floors, five biomes, monsters and combat.
use crate::data::*;
use crate::map::*;
use crate::rng::{hash2, Rng};
use crate::world::*;
use std::f32::consts::{PI, TAU};

mod fight;
mod floors;
use floors::spawn;
pub use floors::TREASURE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ai {
    Hop,
    Fly,
    Ambush,
    Shoot,
    Chase,
    Shade,
    Boss,
}

pub struct MonKind {
    pub id: &'static str,
    pub name: &'static str,
    pub ai: Ai,
    pub hp: i32,
    pub dmg: i32,
    pub speed: f32,
    pub xp: u32,
    pub loot: &'static str,
    pub biome: u32,
    pub col: (u32, u32),
}

macro_rules! mk {
    ($id:expr,$n:expr,$ai:ident,$hp:expr,$d:expr,$s:expr,$xp:expr,$l:expr,$b:expr,$c:expr) => {
        MonKind { id: $id, name: $n, ai: Ai::$ai, hp: $hp, dmg: $d, speed: $s, xp: $xp, loot: $l, biome: $b, col: $c }
    };
}

pub const MONSTERS: [MonKind; 16] = [
    mk!("slime", "Moss Slime", Hop, 18, 6, 78.0, 4, "slime_goo", 0, (0x68c860, 0xc0ffb0)),
    mk!("bat", "Cave Bat", Fly, 14, 7, 62.0, 5, "bat_wing", 0, (0x6e5860, 0xb89a98)),
    mk!("clod", "Rock Clod", Ambush, 28, 8, 48.0, 7, "clod_core", 0, (0x9aa0ac, 0xf0a870)),
    mk!("tideslime", "Tide Slime", Hop, 42, 11, 86.0, 8, "slime_goo", 1, (0x4898d8, 0xb0e8ff)),
    mk!("crab", "Lantern Crab", Chase, 55, 13, 56.0, 10, "crab_shell", 1, (0xd06848, 0xffb090)),
    mk!("jelly", "Drift Jelly", Shoot, 38, 12, 26.0, 10, "slime_goo", 1, (0xd888c8, 0xffe0f8)),
    mk!("sporeling", "Sporeling", Shoot, 70, 15, 30.0, 13, "spore_cap", 2, (0xa04c5c, 0xf0dcc0)),
    mk!("rootling", "Rootling", Chase, 95, 17, 62.0, 14, "fiber", 2, (0x8a6840, 0x90c858)),
    mk!("deepclod", "Deep Clod", Ambush, 110, 19, 54.0, 15, "clod_core", 2, (0x7a7a90, 0xd0e0f8)),
    mk!("ember", "Ember Wisp", Shoot, 110, 21, 42.0, 18, "ember_ash", 3, (0xf06828, 0xffe060)),
    mk!("magslime", "Magma Slime", Hop, 150, 24, 96.0, 20, "slime_goo", 3, (0xd84020, 0xffb040)),
    mk!("cinderbat", "Cinder Bat", Fly, 105, 22, 78.0, 18, "bat_wing", 3, (0x8a3028, 0xff9040)),
    mk!("bonelamp", "Bonelamp", Chase, 190, 27, 66.0, 25, "bone_shard", 4, (0xece4d0, 0x58d8c8)),
    mk!("shade", "Gloamling", Shade, 160, 29, 84.0, 28, "gloam_wisp", 4, (0x4c4250, 0xf0c070)),
    mk!("ghostbat", "Pale Flit", Fly, 140, 26, 88.0, 24, "gloam_wisp", 4, (0xb8c0c8, 0xffffff)),
    mk!("gloam", "The Gloam", Boss, 1400, 30, 40.0, 500, "gloam_wisp", 9, (0x443844, 0xf0b058)),
];

#[derive(Clone, Debug)]
pub struct Mon {
    pub kind: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max: i32,
    pub t: f32,
    pub state: u8,
    pub flash: f32,
    pub z: f32,
    pub anim: f32,
    pub dead: bool,
}

impl Mon {
    pub fn k(&self) -> &'static MonKind {
        &MONSTERS[self.kind]
    }
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub dmg: i32,
    pub col: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorKind {
    Normal,
    Lift,
    Arena,
    Lever,
    Treasure,
    Fountain,
    Boss,
}

pub struct Mine {
    pub floor: u32,
    pub map: Map,
    pub mons: Vec<Mon>,
    pub shots: Vec<Shot>,
    pub kind: FloorKind,
    pub ladder: bool,
    pub start: (i32, i32),
}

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
