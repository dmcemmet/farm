//! Weapons: how each kind is swung, and what each one does besides.
use crate::world::World;

/// How a weapon is used. The numbers for each are in `Style::moves`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Knife,
    Sword,
    Heavy,
    Spear,
    Staff,
}
/// What a style's blows have in common.
pub struct Moves {
    /// How hard each blow in a row lands. The last one is the finisher.
    pub row: &'static [f32],
    /// Half the width of the sweep, in radians.
    pub wide: f32,
    /// How far each blow carries you forward, in pixels.
    pub step: f32,
    /// When the blow lands, as a part of the swing.
    pub lands: f32,
    /// Seconds of holding before a charged blow is ready.
    pub charge: f32,
    /// How hard a charged blow lands.
    pub big: f32,
    /// Seconds a finisher leaves a monster reeling.
    pub reel: f32,
}
impl Style {
    /// How this style fights: its row of blows, how wide they go, and what a charged one is worth.
    pub fn moves(self) -> &'static Moves {
        match self {
            Style::Knife => {
                &Moves { row: &[1.0, 1.0, 1.3], wide: 0.75, step: 5.0, lands: 0.3, charge: 0.45, big: 3.2, reel: 0.15 }
            }
            Style::Sword => {
                &Moves { row: &[1.0, 1.0, 1.5], wide: 1.3, step: 6.0, lands: 0.35, charge: 0.55, big: 2.4, reel: 0.4 }
            }
            Style::Heavy => &Moves { row: &[1.0, 1.3], wide: 1.45, step: 5.0, lands: 0.5, charge: 0.75, big: 2.0, reel: 0.6 },
            Style::Spear => {
                &Moves { row: &[1.0, 1.0, 1.4], wide: 0.4, step: 3.0, lands: 0.35, charge: 0.6, big: 2.4, reel: 0.35 }
            }
            Style::Staff => &Moves { row: &[1.0], wide: 0.0, step: 0.0, lands: 0.4, charge: 0.9, big: 1.6, reel: 0.0 },
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Style::Knife => "knife",
            Style::Sword => "sword",
            Style::Heavy => "heavy weapon",
            Style::Spear => "spear",
            Style::Staff => "staff",
        }
    }
    /// What holding the button does.
    pub fn charged(self) -> &'static str {
        match self {
            Style::Knife => "Hold: dash through them, untouched",
            Style::Sword => "Hold: spin and hit all round",
            Style::Heavy => "Hold: slam the ground and stun",
            Style::Spear => "Hold: run through a whole line",
            Style::Staff => "Hold: its strongest spell",
        }
    }
}

/// The thing a weapon does that others don't.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Knack {
    None,
    /// Always tells on a monster that is about to strike, or reeling.
    Keen,
    /// Leaves them reeling for twice as long.
    Stun,
    /// Sends shots back.
    Parry,
    /// A slam pulls them in.
    Drag,
    /// Half as much again against one in mid leap or lunge.
    Brace,
    /// Slows them.
    Thorn,
    Chill,
    /// Gives back health.
    Sap,
    /// Goes on hurting.
    Burn,
    Spore,
    /// Jumps to another monster.
    Spark,
    /// Doubly bright to Gloamlings, and charged blows fly.
    Light,
    /// A slam silences every shot in the air, and stuns further.
    Hush,
    /// Finds its own way.
    Seek,
}
impl Knack {
    pub fn about(self) -> &'static str {
        match self {
            Knack::None => "",
            Knack::Keen => "Always telling against a monster about to strike",
            Knack::Stun => "Leaves them reeling for longer",
            Knack::Parry => "Knocks shots back where they came from",
            Knack::Drag => "A slam drags them in",
            Knack::Brace => "Hits harder when they leap at you",
            Knack::Thorn => "Roots catch at them and slow them",
            Knack::Chill => "The cold slows them",
            Knack::Sap => "Each blow gives you back a little health",
            Knack::Burn => "Sets them alight",
            Knack::Spore => "Leaves spores that go on hurting",
            Knack::Spark => "A spark jumps to the next one",
            Knack::Light => "Gloamlings can't bear its light",
            Knack::Hush => "A slam hushes every shot in the air",
            Knack::Seek => "Its stars find their own way",
        }
    }
    pub fn magic(self) -> bool {
        matches!(
            self,
            Knack::Chill | Knack::Burn | Knack::Spore | Knack::Spark | Knack::Light | Knack::Hush | Knack::Seek | Knack::Thorn
        )
    }
}

/// How a weapon is come by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum From {
    /// Yours from the start.
    Start,
    /// Strongboxes in its stretch of the mine.
    Box,
    /// Emeric makes it, for this much, once you've been to this floor.
    Smith(i64, u32),
    /// The end of the mine.
    Gloam,
    /// You make it yourself, at an anvil.
    Anvil,
    /// Torsten's, until he gives it away.
    Torsten,
}

/// The plain sword is the only weapon that Emeric can improve; the others are as they were made.
pub struct Blade {
    pub id: &'static str,
    pub style: Style,
    pub dmg: i32,
    /// Seconds a swing takes.
    pub dur: f32,
    /// How far it gets from the middle of you.
    pub reach: f32,
    pub crit: f32,
    pub push: f32,
    pub knack: Knack,
    /// The stretch of the mine it belongs to.
    pub biome: u32,
    pub from: From,
}
macro_rules! bl {
    ($i:expr,$s:ident,$d:expr,$t:expr,$r:expr,$c:expr,$p:expr,$k:ident,$b:expr,$f:expr) => {
        Blade { id: $i, style: Style::$s, dmg: $d, dur: $t, reach: $r, crit: $c, push: $p, knack: Knack::$k, biome: $b, from: $f }
    };
}
/// The sword you start with. Its damage goes by the metal: see `SWORD`.
pub const PLAIN: Blade = bl!("sword", Sword, 7, 0.30, 34.0, 0.05, 1.0, None, 0, From::Start);
/// Damage of the plain sword in each metal.
pub const SWORD: [i32; 6] = [7, 14, 23, 36, 54, 82];
/// Every weapon but the plain sword. The columns are the fields of `Blade`, in order.
pub const BLADES: [Blade; 28] = [
    bl!("copper_broadsword", Sword, 18, 0.38, 38.0, 0.05, 1.4, None, 0, From::Anvil),
    bl!("iron_broadsword", Sword, 30, 0.38, 38.0, 0.05, 1.4, None, 1, From::Anvil),
    bl!("silver_broadsword", Sword, 46, 0.38, 39.0, 0.06, 1.4, None, 2, From::Anvil),
    bl!("gold_broadsword", Sword, 68, 0.38, 39.0, 0.06, 1.4, None, 3, From::Anvil),
    bl!("glimmer_broadsword", Sword, 104, 0.38, 40.0, 0.07, 1.4, None, 4, From::Anvil),
    bl!("canary_knife", Knife, 8, 0.20, 28.0, 0.18, 0.5, Keen, 0, From::Box),
    bl!("pit_hammer", Heavy, 25, 0.62, 36.0, 0.05, 1.9, Stun, 0, From::Box),
    bl!("glow_wand", Staff, 14, 0.50, 120.0, 0.06, 0.6, Light, 0, From::Box),
    bl!("tally_pike", Spear, 14, 0.38, 48.0, 0.07, 1.0, Brace, 0, From::Smith(900, 5)),
    bl!("wreck_cutlass", Sword, 22, 0.30, 34.0, 0.09, 1.0, Parry, 1, From::Box),
    bl!("kedge_anchor", Heavy, 48, 0.66, 40.0, 0.05, 2.0, Drag, 1, From::Box),
    bl!("tide_caller", Staff, 27, 0.50, 125.0, 0.06, 1.6, Chill, 1, From::Box),
    bl!("eel_spear", Spear, 23, 0.38, 48.0, 0.07, 0.8, Spark, 1, From::Smith(3200, 25)),
    bl!("thornblade", Sword, 34, 0.30, 35.0, 0.10, 0.9, Thorn, 2, From::Box),
    bl!("root_maul", Heavy, 76, 0.64, 39.0, 0.05, 2.0, Sap, 2, From::Box),
    bl!("spore_sickle", Knife, 26, 0.21, 29.0, 0.12, 0.5, Spore, 2, From::Box),
    bl!("briar_staff", Staff, 45, 0.52, 125.0, 0.06, 0.6, Thorn, 2, From::Box),
    bl!("antler_lance", Spear, 38, 0.38, 50.0, 0.09, 1.1, Brace, 2, From::Smith(7500, 45)),
    bl!("ember_brand", Sword, 48, 0.30, 35.0, 0.10, 1.0, Burn, 3, From::Box),
    bl!("slag_cleaver", Heavy, 104, 0.64, 40.0, 0.06, 2.0, Burn, 3, From::Box),
    bl!("kiln_rod", Staff, 57, 0.56, 125.0, 0.06, 0.8, Burn, 3, From::Box),
    bl!("cinder_fork", Spear, 50, 0.38, 50.0, 0.08, 1.0, Burn, 3, From::Smith(15000, 65)),
    bl!("night_glass", Knife, 54, 0.20, 29.0, 0.24, 0.5, Keen, 4, From::Box),
    bl!("hush_bell", Heavy, 215, 0.66, 40.0, 0.06, 2.0, Hush, 4, From::Box),
    bl!("star_sextant", Staff, 100, 0.50, 135.0, 0.08, 0.6, Seek, 4, From::Box),
    bl!("keepers_glaive", Spear, 84, 0.40, 54.0, 0.10, 1.3, Light, 4, From::Box),
    bl!("first_light", Sword, 84, 0.29, 38.0, 0.12, 1.1, Light, 4, From::Gloam),
    bl!("old_silver", Sword, 98, 0.28, 39.0, 0.16, 1.1, Keen, 4, From::Torsten),
];
/// A weapon other than the plain sword.
pub fn blade(id: &str) -> Option<&'static Blade> {
    BLADES.iter().find(|b| b.id == id)
}
/// Any weapon at all.
pub fn arm(id: &str) -> Option<&'static Blade> {
    if id == "sword" {
        Some(&PLAIN)
    } else {
        blade(id)
    }
}
pub fn is_weapon(id: &str) -> bool {
    arm(id).is_some()
}
impl Blade {
    /// Damage a second on one monster that stands still for it, `dmg` a blow. For comparing weapons.
    pub fn rate(&self, dmg: f32) -> f32 {
        let row = self.style.moves().row;
        dmg * row.iter().sum::<f32>() / row.len() as f32 * (1.0 + self.crit * 1.5) / self.dur
    }
}

impl World {
    /// Added to every blow by skill, food, perks and charms, for a swing as long as the plain sword's.
    fn might(&self) -> i32 {
        self.p.level(crate::data::S_COMBAT) as i32
            + self.p.buff("attack")
            + if self.p.perk("duelist") { 5 } else { 0 }
            + if self.charm("cinder_bead") { 6 } else { 0 }
            + if self.charm("whetstone") { 4 } else { 0 }
    }
    pub fn sword_damage(&self, tier: u8) -> i32 {
        SWORD[tier.min(5) as usize] + self.might()
    }
    /// What a held weapon does before luck comes into it. Slow ones get more out of being strong, and quick ones less,
    /// so that it comes to the same in the end.
    pub fn blade_damage(&self, id: &str) -> i32 {
        match blade(id) {
            Some(b) => b.dmg + (self.might() as f32 * b.dur / PLAIN.dur).round() as i32,
            None => self.sword_damage(self.p.tier("sword")),
        }
    }
    pub fn blade_crit(&self, b: &Blade) -> f32 {
        b.crit * if self.p.perk("keen") { 3.0 } else { 1.0 }
            + if self.charm("keepers_lens") { 0.08 } else { 0.0 }
            + if self.charm("heron_medal") { 0.06 } else { 0.0 }
            + if self.p.has_trick(crate::wear::Trick::Eye) { 0.1 } else { 0.0 }
    }
}
