//! What you wear against blows: something for the head, the body and the feet. Plain pieces are made at an anvil, one set
//! for each metal. The ones with a trick to them have to be found, or are given.
use crate::map::MapId;
use crate::world::*;

/// Where it is worn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Head,
    Body,
    Feet,
}
pub const SLOTS: [(Slot, &str); 3] = [(Slot::Head, "Head"), (Slot::Body, "Body"), (Slot::Feet, "Feet")];

/// What it does for you, besides stopping blows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trick {
    None,
    /// Your light reaches further down there.
    Lamp,
    /// Shots do half as much.
    Glass,
    /// You are quicker on your feet down there.
    Swift,
    /// Whatever touches you is hurt by it.
    Thorns,
    /// Ready to leap again sooner.
    Spring,
    /// Once on each floor, the blow that would finish you doesn't.
    Spare,
    /// More of your blows tell.
    Eye,
    /// They take longer to make up their minds.
    Hush,
    /// Wounds close by themselves down there, slowly.
    Mend,
    /// They leave something behind more often.
    Trophy,
    /// Fast and steady on the ice.
    Skate,
}
impl Trick {
    /// The same, for the player to read.
    pub fn about(self) -> &'static str {
        match self {
            Trick::None => "",
            Trick::Lamp => "Your light reaches further in the mine",
            Trick::Glass => "Shots hurt half as much",
            Trick::Swift => "You move faster in the mine",
            Trick::Thorns => "Whatever touches you gets hurt",
            Trick::Spring => "You can leap again sooner",
            Trick::Spare => "Once a floor, the blow that would finish you doesn't",
            Trick::Eye => "More of your blows tell",
            Trick::Hush => "Monsters take longer to attack",
            Trick::Mend => "Wounds close slowly in the mine",
            Trick::Trophy => "Monsters leave something behind more often",
            Trick::Skate => "You skate over ice, fast, and turn when you want to",
        }
    }
}

/// How a piece is come by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Anvil,
    /// Strongboxes in its stretch of the mine.
    Box,
    /// Somebody gives it to you.
    Gift,
}
/// Something to wear against what lives in the mine. It never shows on the farmer you see walking about.
pub struct Wear {
    pub id: &'static str,
    pub slot: Slot,
    /// Out of every hundred points of harm, how many it takes for you.
    pub guard: i32,
    pub trick: Trick,
    /// The stretch of the mine that it is meant for.
    pub biome: u32,
    pub by: By,
}
macro_rules! we {
    ($i:expr,$s:ident,$g:expr,$t:ident,$b:expr,$f:ident) => {
        Wear { id: $i, slot: Slot::$s, guard: $g, trick: Trick::$t, biome: $b, by: By::$f }
    };
}
/// All of it. The columns are the fields of `Wear`, in order.
pub const WEAR: [Wear; 25] = [
    we!("copper_helm", Head, 3, None, 0, Anvil),
    we!("copper_mail", Body, 5, None, 0, Anvil),
    we!("copper_boots", Feet, 2, None, 0, Anvil),
    we!("iron_helm", Head, 4, None, 1, Anvil),
    we!("iron_mail", Body, 8, None, 1, Anvil),
    we!("iron_boots", Feet, 3, None, 1, Anvil),
    we!("silver_helm", Head, 6, None, 2, Anvil),
    we!("silver_mail", Body, 11, None, 2, Anvil),
    we!("silver_boots", Feet, 4, None, 2, Anvil),
    we!("gold_helm", Head, 7, None, 3, Anvil),
    we!("gold_mail", Body, 14, None, 3, Anvil),
    we!("gold_boots", Feet, 5, None, 3, Anvil),
    we!("glimmer_helm", Head, 9, None, 4, Anvil),
    we!("glimmer_mail", Body, 17, None, 4, Anvil),
    we!("glimmer_boots", Feet, 6, None, 4, Anvil),
    we!("canary_cap", Head, 4, Lamp, 0, Box),
    we!("bell_helm", Head, 7, Glass, 1, Box),
    we!("bark_mail", Body, 13, Thorns, 2, Box),
    we!("cinder_boots", Feet, 6, Spring, 3, Box),
    we!("lantern_mail", Body, 20, Spare, 4, Box),
    we!("pale_hood", Head, 10, Eye, 4, Box),
    we!("moss_slippers", Feet, 5, Hush, 2, Gift),
    we!("trophy_helm", Head, 7, Trophy, 2, Gift),
    we!("keepers_mantle", Body, 16, Mend, 3, Gift),
    we!("bone_skates", Feet, 3, Skate, 0, Gift),
];
pub fn wear(id: &str) -> Option<&'static Wear> {
    WEAR.iter().find(|w| w.id == id)
}

impl Player {
    pub fn worn(&self) -> impl Iterator<Item = &'static Wear> + '_ {
        self.worn.iter().flatten().filter_map(|i| wear(i.key()))
    }
    /// Out of every hundred points of harm, how many don't get through.
    pub fn guard(&self) -> i32 {
        self.worn().map(|w| w.guard).sum()
    }
    pub fn has_trick(&self, t: Trick) -> bool {
        self.worn().any(|w| w.trick == t)
    }
}

impl World {
    /// Put on what is in this pocket of the bag. What was there before goes back into the same pocket.
    pub fn put_on(&mut self, at: usize) -> bool {
        let Some(w) = self.p.inv.get(at).cloned().flatten().and_then(|s| wear(s.id.key()).map(|w| (w, s.id))) else {
            return false;
        };
        let was = self.p.worn[w.0.slot as usize].replace(w.1);
        self.p.inv[at] = was.map(|i| Stack::new(i, 1));
        self.sfx("clank");
        true
    }
    /// Off again, if there is anywhere to put it.
    pub fn take_off(&mut self, slot: Slot) -> bool {
        let Some(i) = self.p.worn[slot as usize] else { return false };
        let s = Stack::new(i, 1);
        if !self.p.has_room(&s) {
            self.toast("Your bag is full.");
            return false;
        }
        self.p.worn[slot as usize] = None;
        self.p.give(s);
        self.sfx("pickup");
        true
    }
    /// A trick only counts where there is something to use it on.
    pub fn trick(&self, t: Trick) -> bool {
        self.p.map == MapId::Mine && self.p.has_trick(t)
    }
}
