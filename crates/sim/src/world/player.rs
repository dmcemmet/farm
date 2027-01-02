//! The player: health, skills and belongings.
use super::*;

/// What your hands are busy with.
#[derive(Clone, Debug, PartialEq)]
pub enum ActKind {
    Swing(ItemId),
    /// A blow with a weapon: which in the row, and whether it was charged.
    Strike(ItemId, u8, bool),
    Eat(ItemId),
    Hold(ItemId),
    Spell,
    Pet,
    Sleep,
}

/// Something that takes a moment and can't be broken off.
#[derive(Clone, Debug)]
pub struct Action {
    pub kind: ActKind,
    /// Seconds since it began, out of `dur`.
    pub t: f32,
    pub dur: f32,
    /// It has had its effect. The rest is only the arm coming back.
    pub done: bool,
    pub target: (i32, i32),
    /// How wide a stroke; or, for food, how good it was.
    pub charge: u8,
    /// Where a blow goes, and which way you faced to give it.
    pub aim: (f32, f32),
    pub from: Dir,
    /// Seconds a blow still stands where it struck, and what it struck.
    pub hold: f32,
    pub bit: Bite,
}

/// What a tool met.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bite {
    /// Air, or nothing it does anything to.
    #[default]
    Miss,
    /// It went in.
    In,
    /// It sprang back: too hard for this metal.
    Off,
}

impl Action {
    /// How far through it you can already walk off: field work flows from one tile into the next.
    pub fn free(&self) -> f32 {
        match &self.kind {
            ActKind::Swing(t) if matches!(t.key(), "hoe" | "can" | "scythe") => 0.62,
            _ => 0.75,
        }
    }
    /// An action that hasn't begun to tell yet.
    pub fn new(kind: ActKind, dur: f32) -> Action {
        Action {
            kind,
            t: 0.0,
            dur,
            done: false,
            target: (0, 0),
            charge: 0,
            aim: (0.0, 1.0),
            from: Dir::Down,
            hold: 0.0,
            bit: Bite::Miss,
        }
    }
}

/// Something you ate that is still doing you good.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Buff {
    pub kind: String,
    pub amount: i32,
    /// Minutes left, by the clock in the game.
    pub left: f32,
}

/// You, with all you carry.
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
    /// How many more tiles the can will water.
    #[serde(default = "brim")]
    pub water: u8,
    pub max_stamina: f32,
    pub health: f32,
    pub max_health: f32,
    pub mana: f32,
    pub max_mana: f32,
    /// What perks are paid for with.
    pub essence: u32,
    pub gold: i64,
    pub inv: Vec<Option<Stack>>,
    /// The slot in your hand.
    pub sel: usize,
    /// On the head, on the body and on the feet.
    #[serde(default)]
    pub worn: [Option<ItemId>; 3],
    /// In the order of `SKILLS`.
    pub xp: [u32; 9],
    pub perks: BTreeSet<String>,
    pub spells: Vec<String>,
    /// hoe, can, axe, pick, sword, rod : tier 0..=5
    pub tiers: BTreeMap<String, u8>,
    /// A tool that is with Emeric, and the day it comes back.
    pub upgrading: Option<(String, u32)>,
    pub buffs: Vec<Buff>,
    /// How many times the house has been made bigger.
    pub house: u8,
    /// Whoever you are married to, by their place in `DATA.npcs`.
    pub spouse: Option<usize>,
    /// How far off the ground, and how fast that is changing.
    #[serde(skip)]
    pub z: f32,
    #[serde(skip)]
    pub vz: f32,
    #[serde(skip)]
    pub moving: bool,
    #[serde(skip)]
    pub swim: bool,
    /// How you are moving over the ice, whatever your feet say.
    #[serde(skip)]
    pub glide: (f32, f32),
    /// How far through a step, for the drawing.
    #[serde(skip)]
    pub walk: f32,
    #[serde(skip)]
    pub act: Option<Action>,
    /// How long a tool has been held back for a wider stroke.
    #[serde(skip)]
    pub charge: f32,
    /// Seconds left before anything can hurt you again.
    #[serde(skip)]
    pub hurt: f32,
    /// Seconds until you can leap aside again.
    #[serde(skip)]
    pub cool: f32,
    /// The button went down with this tool in hand, so letting go of it means a stroke.
    #[serde(skip)]
    pub armed: bool,
    /// Seconds a blow has been held back for.
    #[serde(skip)]
    pub power: f32,
    /// The blow in the row, and the seconds left for the next to follow on.
    #[serde(skip)]
    pub row: u8,
    #[serde(skip)]
    pub follow: f32,
    /// Pressed again before the last blow was over.
    #[serde(skip)]
    pub queued: bool,
    /// Jump was pressed between two steps. It counts for the next one.
    #[serde(skip)]
    pub leap: bool,
    /// Being carried along, in pixels a second.
    #[serde(skip)]
    pub kick: (f32, f32),
    /// Seconds for which nothing can touch you.
    #[serde(skip)]
    pub safe: f32,
    /// Sitting down; where they stood before.
    #[serde(skip)]
    pub seat: Option<(f32, f32)>,
    /// Seconds sat down since it last did you any good.
    #[serde(skip)]
    pub rest: f32,
    /// Seconds of dancing left.
    #[serde(skip)]
    pub dance: f32,
    /// Stooping to a plant: seconds left of it, which tile, and what comes up. Nothing if something goes in.
    #[serde(skip)]
    pub stoop: f32,
    #[serde(skip)]
    pub stoop_at: ((i32, i32), Option<ItemId>),
    /// The tool was taken up on the move: work along, and don't stand and gather strength.
    #[serde(skip)]
    pub along: bool,
}

/// How long you bend over a plant.
pub const STOOP: f32 = 0.26;

/// Experience needed for each level, from the first.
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
    /// Takes `n` of something out of the bag, the worst of them first. False, and nothing taken, if there aren't
    /// enough.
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
    /// Takes up to `n` of what is in your hand.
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

/// What a new can holds.
fn brim() -> u8 {
    crate::player::CAN[0]
}
