//! Practice: any part of the mine, or any of its fights, straight from the title, with the right things in the bag.
//! Nothing that comes of it is kept.
use crate::arms::{From, Style, BLADES};
use crate::data::*;
use crate::map::MapId;
use crate::world::*;

/// What a practice is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    /// A floor as it comes, with rocks, ore and whatever lives there.
    Dig(u32),
    /// A floor with a crowd on it.
    Crowd(u32),
    Temple,
    Gloam,
    Morwen,
}
use What::*;
/// The practices on the title page.
pub const DRILLS: [(&str, What); 13] = [
    ("Morwen o' the Hush", Morwen),
    ("The Gloam", Gloam),
    ("The temple in the mine", Temple),
    ("Mining: Upper Hollows", Dig(4)),
    ("Mining: Tidal Caves", Dig(24)),
    ("Mining: Deeproot", Dig(44)),
    ("Mining: Cinderways", Dig(64)),
    ("Mining: Lantern Ruins", Dig(84)),
    ("Monsters: Upper Hollows", Crowd(8)),
    ("Monsters: Tidal Caves", Crowd(28)),
    ("Monsters: Deeproot", Crowd(48)),
    ("Monsters: Cinderways", Crowd(68)),
    ("Monsters: Lantern Ruins", Crowd(88)),
];
/// What is in the bag: what somebody would have who has only just got that far, or the best there is.
pub const KITS: [(&str, &str); 2] = [
    ("Just enough", "The tools, weapons and skill of somebody who has only just got this far."),
    ("The best", "The best tools and weapons there are, and every skill at its highest."),
];

/// A world set up for a practice: the `k`th of `DRILLS` with the `kit`th of `KITS`. It is never saved.
pub fn drill(k: usize, kit: usize, seed: u64) -> World {
    let what = DRILLS[k].1;
    let mut w = World::new(seed, "Robin", "Wickfield", Avatar::default());
    w.outfit();
    w.flags.extend(["arrived", "vesper_met", "mine_open", "lantern_lit"].map(String::from));
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.day = 2 * 112 + 9;
    w.min = 9.0 * 60.0;
    w.freeze_time = true;
    w.deepest = 100;
    let land = match what {
        Dig(f) | Crowd(f) => crate::mine::biome(f),
        Temple => 3,
        Gloam => 4,
        // he asks for a gold sword and the sixth level, so that is what just enough is
        Morwen => 3,
    };
    let best = kit == 1;
    let (tier, level) = if best { (5, 10) } else { (land as u8, [1, 3, 5, 6, 8][land as usize]) };
    for t in ["hoe", "can", "axe", "pick", "scythe", "sword", "rod"] {
        w.p.tiers.insert(t.into(), tier);
    }
    for x in &mut w.p.xp {
        *x = XP_TABLE[level - 1]
    }
    if best {
        w.p.max_health = 160.0
    } else {
        w.p.max_health = 100.0 + land as f32 * 5.0
    }
    w.p.health = w.p.max_health;
    let arms = |s: Style| {
        let of = BLADES
            .iter()
            .filter(|b| b.style == s && if best { b.biome == 4 } else { b.biome <= land && b.from != From::Torsten });
        of.max_by_key(|b| b.biome).map(|b| b.id)
    };
    let mut bag = vec![("sword", 1), ("pick", 1)];
    bag.extend(
        [Style::Sword, Style::Heavy, Style::Spear, Style::Knife, Style::Staff].into_iter().filter_map(arms).map(|a| (a, 1)),
    );
    bag.extend([(if best { "starlit_supper" } else { "mushroom_risotto" }, 8), ("bread", 10), ("torch", 20)]);
    if best {
        bag.extend([("iron_buckler", 1), ("whetstone", 1), ("keepers_lens", 1)])
    }
    w.p.inv = vec![None; INV_SIZE];
    for (i, (id, n)) in bag.into_iter().enumerate() {
        w.p.inv[i] = Some(Stack::new(it(id), n))
    }
    w.p.sel = 0;
    for (i, (slot, _)) in crate::wear::SLOTS.iter().enumerate() {
        let of =
            crate::wear::WEAR.iter().filter(|x| x.slot == *slot && (best || x.biome == land && x.by == crate::wear::By::Anvil));
        w.p.worn[i] = of.max_by_key(|x| x.guard).map(|x| it(x.id))
    }
    match what {
        Dig(f) => w.enter_floor(f),
        Crowd(f) => {
            w.enter_floor(f);
            let mut r = crate::rng::Rng::new(seed);
            w.set_monsters(5, &mut r)
        }
        Temple => {
            let f = w.temple_floor();
            w.enter_floor(f)
        }
        Gloam => w.enter_floor(100),
        Morwen => {
            w.flags.extend(["hush_open", "hush_done", "hunter_here", "hunter_draught"].map(String::from));
            w.errands.insert(crate::hunter::TALE.into(), (8, 0));
            w.p.map = MapId::Listening;
            w.go_under()
        }
    }
    w.ev.clear();
    w
}
