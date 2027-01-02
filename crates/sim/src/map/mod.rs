//! Static maps: hand-placed outdoor areas built with small painting helpers, interiors parsed from text.
use crate::data::*;
use crate::rng::hash2;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;
/// Pixels to a tile. Positions of people are in pixels, and everything that stands still is in tiles.
pub const TILE: f32 = 16.0;

/// A place. Saves store the name, so the order doesn't matter.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum MapId {
    Farm,
    FarmHouse,
    Coop,
    Barn,
    Town,
    Forest,
    Beach,
    Mountain,
    Inn,
    InnUp,
    Store,
    Smithy,
    Carpenter,
    Clinic,
    Museum,
    Manor,
    Ranch,
    BeachHut,
    WitchHut,
    Hermitage,
    Void,
    Mine,
    Tearoom,
    School,
    Harbour,
    NetLoft,
    GableHouse,
    LampHouse,
    Bakery,
    PostOffice,
    /// In the city, where the story begins. Nobody ever goes back.
    LostOffice,
    /// The rocks east of the beach, and the ship on them.
    Cove,
    /// Her after cabin.
    Wreck,
    /// Under the graveyard.
    Crypt,
    /// The lamplighter's.
    Lodge,
    Florist,
    Tent,
    Hush,
    Listening,
    /// South of the Whisperwood: the fen, and the nine houses under it.
    Fen,
    /// Hobb and Liss Sallow's, on legs.
    Stilts,
    BlueDoor,
    Withys,
    /// Under your own house, once Bram has dug it.
    Cellar,
    /// What you've had built on the farm: see `farm::plots`.
    Greenhouse,
    Storehouse,
    Workshed,
    /// North of the farm: terraces, and what's left of a vineyard.
    Hill,
    PressHouse,
}

use MapId::*;

pub mod fen;
pub mod hill;
mod interior;
mod outdoors;
mod paint;
use interior::*;
pub use interior::{farmhouse_shell, interior_entry};
pub use outdoors::RING;
use outdoors::*;

/// Every place that is always the same. The mine isn't here: its floors are dug as you go.
pub const STATIC_MAPS: [MapId; 48] = [
    Farm, FarmHouse, Coop, Barn, Town, Forest, Beach, Mountain, Inn, InnUp, Store, Smithy, Carpenter, Clinic, Museum, Manor,
    Ranch, BeachHut, WitchHut, Hermitage, Void, Tearoom, School, Harbour, NetLoft, GableHouse, LampHouse, Bakery, PostOffice,
    LostOffice, Cove, Wreck, Crypt, Lodge, Florist, Tent, Hush, Listening, Fen, Stilts, BlueDoor, Withys, Cellar, Greenhouse,
    Storehouse, Workshed, Hill, PressHouse,
];

impl MapId {
    /// What the data files call it, as in `town.square`.
    pub fn key(self) -> &'static str {
        match self {
            Farm => "farm",
            FarmHouse => "farmhouse",
            Coop => "coop",
            Barn => "barn",
            Town => "town",
            Forest => "forest",
            Beach => "beach",
            Mountain => "mountain",
            Inn => "inn",
            InnUp => "inn_up",
            Store => "store",
            Smithy => "smithy",
            Carpenter => "carpenter",
            Clinic => "clinic",
            Museum => "museum",
            Manor => "manor",
            Ranch => "ranch",
            BeachHut => "beachhut",
            WitchHut => "witchhut",
            Hermitage => "hermitage",
            Void => "void",
            Mine => "mine",
            Tearoom => "tearoom",
            School => "school",
            Harbour => "harbour",
            NetLoft => "netloft",
            GableHouse => "gablehouse",
            LampHouse => "lamphouse",
            Bakery => "bakery",
            PostOffice => "postoffice",
            LostOffice => "lostoffice",
            Cove => "cove",
            Wreck => "wreck",
            Crypt => "crypt",
            Lodge => "lodge",
            Florist => "florist",
            Tent => "tent",
            Hush => "hush",
            Listening => "listening",
            Fen => "fen",
            Stilts => "stilts",
            BlueDoor => "bluedoor",
            Withys => "withys",
            Cellar => "cellar",
            Greenhouse => "greenhouse",
            Storehouse => "storehouse",
            Workshed => "workshed",
            Hill => "hill",
            PressHouse => "presshouse",
        }
    }
    pub fn from_key(s: &str) -> Option<MapId> {
        STATIC_MAPS.iter().copied().chain([Mine]).find(|m| m.key() == s)
    }
    /// What the player sees.
    pub fn title(self) -> &'static str {
        match self {
            Farm => "Wickfield Farm",
            FarmHouse => "Farmhouse",
            Coop => "Coop",
            Barn => "Barn",
            Town => "Wickmere Town",
            Forest => "The Whisperwood",
            Beach => "Lampwater Beach",
            Mountain => "Hollow Ridge",
            Inn => "The Lantern Rest",
            InnUp => "Upstairs at the Inn",
            Store => "Penhallow's General",
            Smithy => "Stone & Stone, Smiths",
            Carpenter => "Ashby Carpentry",
            Clinic => "Wickmere Clinic",
            Museum => "Wickmere Museum",
            Manor => "The Quills' House",
            Ranch => "Marsh Ranch",
            BeachHut => "Boatwright's Hut",
            WitchHut => "Sable's Cottage",
            Hermitage => "The Hermitage",
            Void => "Elsewhere",
            Mine => "The Underglow",
            Tearoom => "The Dog-Eared Page",
            School => "Wickmere School",
            Harbour => "Crane's Chandlery",
            NetLoft => "The Net Loft",
            GableHouse => "Gable House",
            LampHouse => "The Lamp House",
            Bakery => "Fennick & Fell, Bakers",
            PostOffice => "The Post Office",
            LostOffice => "The Lost Property Office",
            Cove => "The Teeth",
            Wreck => "Aboard the Wreck",
            Crypt => "The Quill Vault",
            Lodge => "Garrow's Lodge",
            Florist => "In Season, Flowers",
            Tent => "Gideon's Tent",
            Hush => "The Hush",
            Listening => "The Mausoleum",
            Fen => "Reedmere",
            Stilts => "The Sallows' House",
            BlueDoor => "The Blue Door",
            Withys => "The Withys' House",
            Cellar => "The Cellar",
            Greenhouse => "The Greenhouse",
            Storehouse => "The Storehouse",
            Workshed => "The Workshed",
            Hill => "Ladder Hill",
            PressHouse => "The Press House",
        }
    }
    /// Where something happens: `in the Whisperwood`.
    pub fn whereabouts(self) -> String {
        match self {
            Forest => "in the Whisperwood".into(),
            Beach => "on Lampwater Beach".into(),
            Mountain => "on Hollow Ridge".into(),
            Cove => "at the Teeth".into(),
            Hush => "in the Hush".into(),
            Fen => "in Reedmere".into(),
            Hill => "on Ladder Hill".into(),
            m => format!("in {}", m.title()),
        }
    }
    /// Whether water on this tile belongs to the sea, and not to the river or a pond.
    pub fn sea(self, x: i32, y: i32) -> bool {
        match self {
            Town => x > 80 || x > 64 && y > 76,
            Beach => x > 11 || y > 21,
            Cove => true,
            _ => false,
        }
    }
    pub fn outdoor(self) -> bool {
        matches!(self, Farm | Town | Forest | Beach | Mountain | Cove | Hush | Fen | Hill)
    }
}

/// What the ground is made of.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum G {
    Grass,
    Meadow,
    Dirt,
    Cobble,
    Sand,
    Water,
    Rock,
    Cliff,
    Plank,
    Floor,
    Rug,
    Wall,
    Void,
    CaveFloor,
    CaveWall,
    Lava,
    /// Nothing at all, a long way down.
    Chasm,
}

impl G {
    pub fn solid(self) -> bool {
        matches!(self, G::Cliff | G::Wall | G::Void | G::CaveWall | G::Lava | G::Chasm)
    }
}

/// A piece of scenery. The rules know it by its name, and so does the code that draws it.
#[derive(Clone, Debug)]
pub struct Prop {
    pub kind: String,
    /// Top-left tile of the footprint.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// You can't walk through it.
    pub solid: bool,
    /// Which one of its kind: usually a version of the drawing, and sometimes which post or which wheel it is.
    pub var: u32,
    /// The set a piece of your own furniture belongs to, by its place in `home::SUITES`. Everything else is 0.
    pub suite: u8,
}

impl Prop {
    /// Loose greenery: it can be dug, built and planted over.
    pub fn soft(&self) -> bool {
        matches!(self.kind.as_str(), "tallgrass" | "beachgrass" | "wildflowers" | "fern" | "shrooms")
    }
    /// Greenery of any kind short of a tree: on the farm, any tool with an edge clears it.
    pub fn plant(&self) -> bool {
        self.soft() || matches!(self.kind.as_str(), "bush" | "hydrangea" | "flowerbed")
    }
    pub fn covers(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// The tile (or pixel's tile) a point stands on.
pub fn tile_at(x: f32, y: f32) -> (i32, i32) {
    ((x / TILE).floor() as i32, (y / TILE).floor() as i32)
}

/// The first tile that will do, looking outward from `at` one ring at a time.
pub fn nearest(at: (i32, i32), rings: std::ops::Range<i32>, will_do: impl Fn(i32, i32) -> bool) -> Option<(i32, i32)> {
    rings.into_iter().find_map(|d| {
        (-d..=d)
            .flat_map(|a| (-d..=d).map(move |b| (a, b)))
            .filter(|(a, b)| a.abs().max(b.abs()) == d)
            .map(|(a, b)| (at.0 + a, at.1 + b))
            .find(|t| will_do(t.0, t.1))
    })
}

/// Stepping on this tile takes you to that one.
#[derive(Clone, Debug)]
pub struct Warp {
    pub x: i32,
    pub y: i32,
    pub to: MapId,
    pub tx: i32,
    pub ty: i32,
}

/// A place, with its ground tile by tile, row after row.
#[derive(Clone)]
pub struct Map {
    pub id: MapId,
    pub w: i32,
    pub h: i32,
    pub g: Vec<G>,
    pub solid: Vec<bool>,
    /// Solid but short enough to hop over.
    pub low: Vec<bool>,
    /// Tiles where wild objects (trees, forage, debris) may appear.
    pub wild: Vec<bool>,
    /// Water over your head: nobody goes in there. Empty where all of it can be waded.
    pub deep: Vec<bool>,
    pub props: Vec<Prop>,
    /// Places with a name, for people's days and for scenes.
    pub spots: HashMap<String, (i32, i32)>,
    pub warps: Vec<Warp>,
    /// How the walls and the floor are done indoors.
    pub style: String,
    /// Mine biome 0..4, otherwise 0
    pub biome: u32,
    /// What you chose for the walls and the floors of your own house, room by room.
    pub decor: Vec<crate::home::Decor>,
}

impl Map {
    /// Where somebody stands to read a notice board.
    pub fn reading(&self, x: i32, y: i32) -> bool {
        self.props.iter().any(|p| p.kind == "board" && (p.x..p.x + p.w).contains(&x) && (p.y + p.h..p.y + p.h + 2).contains(&y))
    }
    /// Something in the air stops here; over water and holes it flies on.
    pub fn stops(&self, x: i32, y: i32) -> bool {
        self.is_solid(x, y) && !matches!(self.at(x, y), G::Lava | G::Chasm)
    }
    /// Nothing but one sort of ground.
    pub fn blank(id: MapId, w: i32, h: i32, g: G) -> Map {
        let n = (w * h) as usize;
        Map {
            id,
            w,
            h,
            g: vec![g; n],
            solid: vec![false; n],
            low: vec![false; n],
            wild: vec![false; n],
            deep: vec![],
            props: vec![],
            spots: HashMap::new(),
            warps: vec![],
            style: String::new(),
            biome: 0,
            decor: vec![],
        }
    }

    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    pub fn at(&self, x: i32, y: i32) -> G {
        if self.inside(x, y) {
            self.g[(y * self.w + x) as usize]
        } else {
            G::Void
        }
    }

    pub fn set(&mut self, x: i32, y: i32, g: G) {
        if self.inside(x, y) {
            let i = (y * self.w + x) as usize;
            self.g[i] = g;
        }
    }

    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        !self.inside(x, y) || self.solid[(y * self.w + x) as usize] || self.at(x, y).solid()
    }

    pub fn is_deep(&self, x: i32, y: i32) -> bool {
        self.inside(x, y) && self.deep.get((y * self.w + x) as usize) == Some(&true)
    }

    pub fn is_wild(&self, x: i32, y: i32) -> bool {
        self.inside(x, y) && self.wild[(y * self.w + x) as usize] && !self.is_solid(x, y)
    }

    /// Soil here and no rock, sand or water touching it: somewhere a plant would grow.
    pub fn verdant(&self, x: i32, y: i32) -> bool {
        matches!(self.at(x, y), G::Grass | G::Meadow)
            && (-1..=1).all(|a| (-1..=1).all(|b| !matches!(self.at(x + a, y + b), G::Rock | G::Sand | G::Water | G::Cliff)))
    }

    /// Whatever stands on a tile.
    pub fn prop_near(&self, x: i32, y: i32) -> Option<&Prop> {
        self.props.iter().find(|p| p.covers(x, y))
    }

    pub fn warp_at(&self, x: i32, y: i32) -> Option<&Warp> {
        self.warps.iter().find(|w| w.x == x && w.y == y)
    }
}

static MAPS: LazyLock<HashMap<MapId, Map>> = LazyLock::new(|| {
    let mut m: HashMap<MapId, Map> = HashMap::new();
    for id in STATIC_MAPS {
        m.insert(
            id,
            match id {
                Farm => farm(),
                Town => town(),
                Forest => forest(),
                Beach => beach(),
                Mountain => mountain(),
                Cove => cove(),
                Hush => hush(),
                Fen => fen::fen(),
                Hill => hill::hill(),
                FarmHouse => crate::home::Home::default().furnish(0),
                _ => interior(id),
            },
        );
        if id.outdoor() {
            m.get_mut(&id).unwrap().root_trees()
        }
    }
    // Interior doors lead back to the tile below the matching outdoor door.
    let mut back: Vec<(MapId, MapId, i32, i32)> = vec![];
    for o in [Farm, Town, Forest, Beach, Mountain, Cove, Hush, Fen, Hill] {
        for w in &m[&o].warps {
            if !w.to.outdoor() {
                back.push((w.to, o, w.x, w.y + 1));
            }
        }
    }
    // The coop and barn are built during play; their outer doors are handled by the player code.
    back.push((Coop, Farm, crate::player::COOP_DOOR.0, crate::player::COOP_DOOR.1 + 1));
    back.push((Barn, Farm, crate::player::BARN_DOOR.0, crate::player::BARN_DOOR.1 + 1));
    for (inside, out, x, y) in back {
        let (dx, dy) = interior_door(inside);
        let map = m.get_mut(&inside).unwrap();
        for i in 0..2 {
            map.warps.push(Warp { x: dx + i, y: dy, to: out, tx: x, ty: y });
        }
    }
    // these stand wherever you've put them: `World::plot_step` knows where
    for id in [Greenhouse, Storehouse, Workshed] {
        let (dx, dy) = interior_door(id);
        for i in 0..2 {
            m.get_mut(&id).unwrap().warps.push(Warp { x: dx + i, y: dy, to: Farm, tx: 40, ty: 20 })
        }
    }
    // and the cellar has steps up to the hatch beside the farmhouse
    let (x, y) = crate::player::CELLAR_STEPS;
    let cellar = m.get_mut(&Cellar).unwrap();
    cellar.prop("cellarsteps", x, y, 2, 1, false);
    for i in 0..2 {
        let (a, b, ..) = crate::player::CELLAR_PLOT;
        // the steps go up through the wall, so there's a way into it
        cellar.set(x + i, y, G::Floor);
        cellar.warps.push(Warp { x: x + i, y, to: Farm, tx: a + i, ty: b + 2 })
    }
    let (x, y) = crate::hunter::HOLE;
    m.get_mut(&Listening).unwrap().prop("stairdown", x, y, 3, 2, false);
    // Caspian's rented room hangs off the inn.
    let (dx, dy) = interior_door(InnUp);
    let up = m.get_mut(&InnUp).unwrap();
    for i in 0..2 {
        up.warps.push(Warp { x: dx + i, y: dy, to: Inn, tx: 35, ty: 3 });
    }
    let (ex, ey) = interior_entry(InnUp);
    let inn = m.get_mut(&Inn).unwrap();
    inn.prop("stairs", 35, 2, 1, 1, false);
    inn.warps.push(Warp { x: 35, y: 2, to: InnUp, tx: ex, ty: ey });
    m
});

pub fn static_map(id: MapId) -> &'static Map {
    MAPS.get(&id).unwrap_or(&MAPS[&Void])
}

/// Reedmere once the gate is shut: the same ground, and a yard less water on it.
pub fn low_fen(step: u8) -> &'static Map {
    static LOW: [std::sync::OnceLock<Map>; 13] = [const { std::sync::OnceLock::new() }; 13];
    let k = step.min(12);
    LOW[k as usize].get_or_init(|| if k < 2 { fen::low() } else { fen::mended(k) })
}

/// Position of a `map.spot` reference.
pub fn resolve_spot(s: &str) -> Option<(MapId, i32, i32)> {
    // "+1" is one step to the right of the spot, for whoever came along
    let (s, k) = match s.split_once('+') {
        Some((s, k)) => (s, k.parse::<i32>().ok()?),
        None => (s, 0),
    };
    let (m, p) = s.split_once('.')?;
    let id = if p == "room_caspian" { InnUp } else { MapId::from_key(m)? };
    // the lamps are numbered by the round that is made of them
    if let Some(k) = p.strip_prefix("lamp").filter(|_| id == Town).and_then(|k| k.parse::<usize>().ok()) {
        let (x, y) = crate::lamps::foot(k);
        return Some((id, x, y));
    }
    let (x, y) = *static_map(id).spots.get(p)?;
    Some((id, x + k, y))
}
