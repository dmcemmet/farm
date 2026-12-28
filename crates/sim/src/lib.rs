//! Deterministic simulation of *Lanterns of Wickmere*.
//!
//! No rendering, audio, wall-clock or OS access happens here: given the same seed and the same
//! sequence of [`world::Control`] values the result is bit-for-bit identical.
pub mod data;
pub mod errand;
pub mod event;
pub mod farm;
pub mod festival;
pub mod fishing;
pub mod lang;
pub mod life;
pub mod loot;
pub mod map;
pub mod tale;
pub mod mine;
pub mod npc;
pub mod player;
pub mod rng;
pub mod town;
pub mod works;
pub mod world;

pub use data::{find, it, Cat, ItemId, DATA};
pub use map::{static_map, Map, MapId, G, TILE};
pub use world::*;
