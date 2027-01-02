//! Deterministic simulation of *Lanterns of Wickmere*.
//!
//! No rendering, audio, wall-clock or OS access happens here: given the same seed and the same
//! sequence of [`world::Control`] values the result is bit-for-bit identical.
/// A plain enum that can be looked up by the names its variants have in the data files.
macro_rules! named { ($(#[$doc:meta])* $e:ident: $($v:ident),* $(,)?) => {
    $(#[$doc])*
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
    pub enum $e { $($v),* }
    impl $e {
        pub fn named(s: &str) -> Option<$e> { [$(($e::$v, stringify!($v))),*].into_iter().find(|v| v.1.eq_ignore_ascii_case(s)).map(|v| v.0) }
    }
} }
pub(crate) use named;

pub mod arms;
pub mod bugs;
pub mod courting;
pub mod data;
pub mod drill;
pub mod duel;
pub mod errand;
pub mod evenings;
pub mod event;
pub mod everlight;
pub mod farm;
pub mod fen;
pub mod festival;
pub mod fishing;
pub mod habits;
pub mod hill;
pub mod home;
pub mod hunter;
pub mod hush;
pub mod known;
pub mod lamps;
pub mod lang;
pub mod lessons;
pub mod life;
pub mod loot;
pub mod map;
pub mod mine;
pub mod museum;
pub mod npc;
pub mod orders;
pub mod player;
pub mod post;
pub mod quests;
pub mod radio;
pub mod reed;
pub mod reel;
pub mod rng;
pub mod stay;
pub mod tale;
pub mod town;
pub mod wear;
pub mod works;
pub mod world;

pub use data::{find, it, Cat, ItemId, DATA};
pub use map::{static_map, Map, MapId, G, TILE};
pub use world::*;
