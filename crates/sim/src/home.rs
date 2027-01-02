//! Your own house: what stands in it, where you put it, and what's on the walls and the floors.
//!
//! The building itself (walls, windows, doors, chimney and the fitted kitchen) is a plan in `data/interiors.txt`, one
//! for each of Bram's extensions. Everything else is a [`Piece`], and [`Home::furnish`] stands the pieces in the plan
//! as ordinary props, so that the rest of the game needn't know that they can be moved.
use crate::map::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Where a piece may go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lies {
    /// On the boards, and you walk round it.
    Floor,
    /// Flat: furniture and people go on top of it.
    Flat,
    /// Hung on a wall, over the boards.
    Wall,
}

/// A piece of furniture, or something for the wall.
pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    /// What the rest of the game knows it as.
    pub prop: &'static str,
    pub lies: Lies,
    pub w: i32,
    pub h: i32,
    pub price: i64,
    /// How many ways it can be turned, or made up.
    pub turns: u8,
    /// Comes in every set, rather than by itself.
    pub suited: bool,
}
impl Kind {
    /// How many tiles it takes up, turned this way.
    pub fn size(&self, turn: u8) -> (i32, i32) {
        if self.lies == Lies::Flat && turn % 2 == 1 {
            (self.h, self.w)
        } else {
            (self.w, self.h)
        }
    }
}

macro_rules! kinds {
    ($($id:literal $name:literal $prop:literal $lies:ident $w:literal $h:literal $price:literal $turns:literal $suited:literal;)*) => {
        /// The catalogue, in the order it is shown.
        pub const KINDS: &[Kind] = &[$(Kind {
            id: $id, name: $name, prop: $prop, lies: Lies::$lies, w: $w, h: $h, price: $price, turns: $turns, suited: $suited,
        }),*];
    };
}
kinds! {
    "bed" "Double Bed" "bigbed" Floor 2 2 1600 4 true;
    "cot" "Single Bed" "bed" Floor 1 2 1000 4 true;
    "nightstand" "Nightstand" "nightstand" Floor 1 1 350 1 true;
    "wardrobe" "Wardrobe" "wardrobe" Floor 1 1 1200 1 true;
    "drawers" "Chest of Drawers" "drawers" Floor 1 1 700 3 true;
    "table" "Dining Table" "table" Floor 2 2 900 4 true;
    "small" "Side Table" "sidetable" Floor 1 1 350 3 true;
    "chair" "Chair" "chair" Floor 1 1 250 4 true;
    "armchair" "Armchair" "armchair" Floor 1 1 600 3 true;
    "sofa" "Sofa" "sofa" Floor 2 1 1100 1 true;
    "bookcase" "Bookcase" "bookcase" Floor 1 1 800 4 true;
    "dresser" "Dresser" "dresser" Floor 2 1 1200 1 true;
    "desk" "Writing Desk" "desk" Floor 2 1 1000 1 true;
    "lamp" "Standing Lamp" "lamp" Floor 1 1 500 1 true;
    "plant" "Potted Plant" "plant" Floor 1 1 200 6 true;
    "rug" "Large Rug" "rug" Flat 4 2 700 2 true;
    "mat" "Small Rug" "rug" Flat 2 2 400 2 true;
    "runner" "Runner" "rug" Flat 4 1 450 2 true;
    "shelf" "Wall Shelf" "wallshelf" Wall 1 1 300 3 true;
    "mirror" "Mirror" "mirror" Wall 1 1 400 1 true;
    "picture" "Picture" "painting" Wall 1 1 450 6 true;
    "clock" "Wall Clock" "wallclock" Wall 1 1 500 1 true;
    "sconce" "Wall Lamp" "sconce" Wall 1 1 350 1 true;
    "hanging" "Wall Hanging" "tapestry" Wall 1 1 600 3 true;
    "calendar" "Calendar" "calendar" Wall 1 1 100 1 false;
    "radio" "Radio" "radio" Floor 1 1 800 1 false;
    "logs" "Log Basket" "logs" Floor 1 1 150 1 false;
    "box" "Blanket Chest" "chestbox" Floor 1 1 400 1 false;
    "gclock" "Grandfather Clock" "gclock" Floor 1 1 2500 1 false;
    "tank" "Fish Tank" "fishtank" Floor 2 1 3000 1 false;
    "piano" "Upright Piano" "piano" Floor 2 1 8000 1 false;
    "tub" "Copper Bath" "bathtub" Floor 2 1 4000 1 false;
    "globe" "Globe" "globe" Floor 1 1 1800 1 false;
    "easel" "Easel" "easel" Floor 1 1 900 4 false;
    "basket" "Cat Basket" "catbasket" Floor 1 1 1200 1 false;
    "scope" "Telescope" "parlourscope" Floor 1 1 5000 1 false;
    // whoever you marry brings one thing with them; Bram doesn't sell these
    "of_maren" "Maren's Ship Model" "shipmodel" Floor 1 1 0 1 false;
    "of_rowan" "Rowan's Carvings" "carving" Floor 1 1 0 1 false;
    "of_sable" "Sable's Star Chart" "starchart" Wall 1 1 0 1 false;
    "of_toby" "Toby's Dough Table" "dough" Floor 2 1 0 1 false;
    "of_juniper" "Juniper's Specimens" "specimens" Wall 2 1 0 1 false;
    "of_caspian" "Caspian's Lute" "lute" Floor 1 1 0 1 false;
    "of_linnea" "Linnea's Cabinet" "cabinet" Floor 1 1 0 1 false;
    "of_emeric" "Emeric's Anvil" "anvil" Floor 1 1 0 1 false;
}
pub fn kind(id: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.id == id)
}

/// The sets Bram makes. Every piece in `KINDS` that is `suited` comes in all of them.
pub struct Suite {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// Of the price in `KINDS`, in hundredths.
    pub price: i64,
    /// What has to happen before he'll make it.
    pub wait: &'static str,
}
/// The sets furniture is made in. Saves go by position, so new ones are added to the end.
pub const SUITES: [Suite; 5] = [
    Suite { id: "cottage", name: "Cottage", about: "Oak and brick-red wool, like Odile's.", price: 100, wait: "" },
    Suite { id: "meadow", name: "Meadow", about: "Pale birch with flowers painted on it, and sage green.", price: 130, wait: "" },
    Suite {
        id: "harbour",
        name: "Harbour",
        about: "Whitewashed boards, rope and sea-blue stripes.",
        price: 170,
        wait: "Bram will make these when the town has reached the rank of Taper.",
    },
    Suite {
        id: "manor",
        name: "Manor",
        about: "Dark walnut, bottle-green velvet and a little gilt.",
        price: 320,
        wait: "Bram will take this on from the second year, for the bigger house.",
    },
    Suite {
        id: "fenland",
        name: "Fenland",
        about: "Woven reed and black bog oak, the way they made it in Reedmere.",
        price: 220,
        wait: "Nobody has made these since Reedmere went under.",
    },
];

/// Papers and paints for the walls: (id, name, price for the pattern).
pub const PAPERS: [(&str, &str, i64); 10] = [
    ("sprig", "Straw Sprig", 0),
    ("lime", "Limewash", 300),
    ("stripe", "Sage Stripe", 500),
    ("rose", "Climbing Roses", 800),
    ("sea", "Gull and Wave", 900),
    ("boards", "White Boards", 1000),
    ("damask", "Green Damask", 2400),
    ("moth", "Moths by Night", 2000),
    ("brick", "Bare Brick", 1200),
    ("reed", "Reed Matting", 1500),
];
/// Floors, the same.
pub const FLOORS: [(&str, &str, i64); 8] = [
    ("oak", "Oak Boards", 0),
    ("pale", "Scrubbed Birch", 600),
    ("walnut", "Dark Walnut", 1600),
    ("parquet", "Parquet", 2800),
    ("check", "Chequered Tile", 1800),
    ("brickf", "Brick Floor", 1000),
    ("slate", "Slate Flags", 1400),
    ("sisal", "Plaited Rush", 1200),
];
/// The outside of the house: the roof, the walls and the woodwork.
pub const ROOFS: [(&str, i64); 6] = [
    ("Brick Red", 0),
    ("Slate Grey", 2500),
    ("Moss Green", 2500),
    ("Sea Blue", 3000),
    ("Straw Thatch", 4000),
    ("Chestnut", 3000),
];
/// Colours for the outside walls, and their price.
pub const WALLS: [(&str, i64); 5] = [("Cream", 0), ("White", 1500), ("Sage", 1800), ("Rose", 1800), ("Bare Timber", 2200)];
/// Colours for the woodwork outside, and their price.
pub const TRIMS: [(&str, i64); 5] = [("Teal", 0), ("Barn Red", 800), ("Mustard", 800), ("Forest Green", 800), ("Black", 1000)];

/// The size of the house and its colours, in one number for whoever draws it.
pub fn house_look(level: u8, o: [u8; 3]) -> u32 {
    level as u32 | (o[0] as u32) << 2 | (o[1] as u32) << 5 | (o[2] as u32) << 8
}

/// A piece of furniture where you have put it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub kind: String,
    /// Its place in `SUITES`.
    #[serde(default)]
    pub suite: u8,
    pub x: i32,
    pub y: i32,
    /// Which way round it is, or which picture is in the frame.
    #[serde(default)]
    pub turn: u8,
}
impl Piece {
    fn new(kind: &str, x: i32, y: i32, turn: u8) -> Piece {
        Piece { kind: kind.into(), suite: 0, x, y, turn }
    }
    pub fn def(&self) -> &'static Kind {
        kind(&self.kind).unwrap_or(&KINDS[0])
    }
    pub fn size(&self) -> (i32, i32) {
        self.def().size(self.turn)
    }
    pub fn tiles(&self) -> impl Iterator<Item = (i32, i32)> {
        let ((w, h), x, y) = (self.size(), self.x, self.y);
        (0..h).flat_map(move |b| (0..w).map(move |a| (x + a, y + b)))
    }
    pub fn covers(&self, t: (i32, i32)) -> bool {
        self.tiles().any(|q| q == t)
    }
    /// How a piece is called in the store: what it is, and of which set.
    pub fn key(&self) -> Owned {
        (self.kind.clone(), self.suite)
    }
    /// What the prop is told about how it's turned or made up.
    fn var(&self) -> u32 {
        self.turn as u32 % self.def().turns.max(1) as u32
    }
}
/// A kind of furniture and the set it comes from.
pub type Owned = (String, u8);

/// A room: what's on its walls and its floor.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Decor {
    pub room: u8,
    pub paper: u8,
    pub floor: u8,
}

/// The rooms, as (x, y, w, h) with their walls: the kitchen, the bedroom, and what Bram adds.
pub const ROOMS: [(&str, (i32, i32, i32, i32)); 4] =
    [("Kitchen", (0, 0, 16, 11)), ("Bedroom", (16, 0, 10, 8)), ("Sitting Room", (26, 0, 13, 8)), ("Long Room", (16, 8, 23, 10))];
pub fn room_of(x: i32, y: i32) -> usize {
    ROOMS.iter().position(|(_, r)| x >= r.0 && y >= r.1 && x < r.0 + r.2 && y < r.1 + r.3).unwrap_or(0)
}

/// Your house: what is in it, and how it is done up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub pieces: Vec<Piece>,
    /// Bought or taken up, and waiting to be put somewhere.
    pub store: Vec<(Owned, u32)>,
    pub decor: [Decor; 4],
    /// The set the kitchen, the chimney and the curtains belong to.
    pub fitted: u8,
    /// Patterns and colours paid for: "paper:3", "floor:2", "fitted:1", "roof:1", "walls:2", "trim:4".
    pub paid: BTreeSet<String>,
    /// The outside: roof, walls, woodwork.
    pub outside: [u8; 3],
}
impl Default for Home {
    /// As Odile left it.
    fn default() -> Home {
        let p = Piece::new;
        Home {
            pieces: vec![
                p("rug", 4, 4, 0),
                p("rug", 19, 5, 0),
                p("calendar", 3, 1, 0),
                p("clock", 8, 1, 0),
                p("logs", 2, 2, 0),
                p("radio", 7, 2, 0),
                p("armchair", 3, 3, 1),
                p("armchair", 8, 3, 2),
                p("chair", 9, 4, 1),
                p("chair", 9, 5, 1),
                p("table", 10, 4, 0),
                p("chair", 12, 4, 2),
                p("chair", 12, 5, 2),
                p("plant", 1, 8, 2),
                p("plant", 14, 8, 1),
                p("bed", 17, 2, 1),
                p("nightstand", 19, 2, 0),
                p("drawers", 21, 2, 1),
                p("wardrobe", 23, 2, 0),
                p("plant", 16, 7, 0),
                p("box", 24, 7, 0),
            ],
            store: vec![],
            decor: std::array::from_fn(|i| Decor { room: i as u8, ..Default::default() }),
            fitted: 0,
            paid: BTreeSet::new(),
            outside: [0; 3],
        }
    }
}

impl Home {
    /// The whole house as a map: the plan, with everything stood in it.
    pub fn furnish(&self, level: u8) -> Map {
        let mut m = farmhouse_shell(level);
        for p in m.props.iter_mut().filter(|p| matches!(p.kind.as_str(), "window" | "hearth" | "kitchen" | "stove")) {
            p.suite = self.fitted
        }
        // the rugs first: everything else goes on top of them
        let (flat, rest): (Vec<_>, Vec<_>) = self.pieces.iter().partition(|p| p.def().lies == Lies::Flat);
        for p in flat.into_iter().chain(rest) {
            let (k, (w, h)) = (p.def(), p.size());
            let sat = matches!(k.prop, "chair" | "armchair" | "sofa");
            let q = m.prop(k.prop, p.x, p.y, w, h, k.lies != Lies::Flat && !sat);
            (q.var, q.suite) = (p.var(), p.suite);
        }
        if let Some(b) = self.pieces.iter().find(|p| matches!(p.def().prop, "bigbed" | "bed")) {
            m.spots.insert("bed".into(), (b.x, b.y));
        }
        m.decor = self.decor.to_vec();
        m
    }
    /// Puts a piece away in the cupboard.
    pub(crate) fn stow(&mut self, k: Owned) {
        match self.store.iter_mut().find(|s| s.0 == k) {
            Some(s) => s.1 += 1,
            None => self.store.push((k, 1)),
        }
        // in the order of the catalogue
        let at = |k: &Owned| (k.1, KINDS.iter().position(|q| q.id == k.0));
        self.store.sort_by_key(|s| at(&s.0))
    }
    fn unstow(&mut self, k: &Owned) -> bool {
        let Some(i) = self.store.iter().position(|s| &s.0 == k) else { return false };
        self.store[i].1 -= 1;
        if self.store[i].1 == 0 {
            self.store.remove(i);
        }
        true
    }
    /// What lies uppermost on a tile: furniture before the rug under it.
    pub fn at(&self, t: (i32, i32)) -> Option<usize> {
        let on = |flat: bool| self.pieces.iter().position(|p| (p.def().lies == Lies::Flat) == flat && p.covers(t));
        on(false).or_else(|| on(true))
    }
    fn owns(&self, what: &str, k: u8) -> bool {
        k == 0 || self.paid.contains(&format!("{what}:{k}"))
    }
}

/// Why a piece can't go somewhere.
pub const NO_ROOM: &str = "There's no room for it there.";
/// Two of the reasons a piece can't go somewhere, kept here so that tests can ask for them by name.
pub const NO_WALL: &str = "That has to hang on a wall.";
pub const NO_WAY: &str = "That would be in the way. You'd have to climb over it.";

impl World {
    /// The house has changed: stand everything in its place again.
    pub fn refit(&mut self) {
        self.rooms = Some(Box::new(self.home.furnish(self.p.house)));
        // the map keeps its doors, which are added to the plans afterwards
        if let Some(m) = &mut self.rooms {
            m.warps = static_map(MapId::FarmHouse).warps.clone()
        }
        self.home_stamp = self.home_stamp.wrapping_add(1)
    }
    /// Can this piece go here? Everything already in the house counts, so take it up first.
    pub fn fits(&self, p: &Piece) -> Result<(), &'static str> {
        let (k, m) = (p.def(), self.map(MapId::FarmHouse));
        let face = |x: i32, y: i32| m.at(x, y) == G::Wall && matches!(m.at(x, y + 1), G::Floor | G::Rug);
        let door = |x: i32, y: i32| m.warps.iter().any(|w| w.x == x && (w.y - y).abs() <= 1);
        let gap = |x: i32, y: i32| m.props.iter().any(|q| matches!(q.kind.as_str(), "sill" | "doorway") && q.covers(x, y));
        let taken = |x: i32, y: i32| {
            m.props.iter().any(|q| q.covers(x, y) && !matches!(q.kind.as_str(), "mat" | "rug") && !(k.lies == Lies::Flat))
                || k.lies == Lies::Flat && m.props.iter().any(|q| q.kind == "rug" && q.covers(x, y))
        };
        let hole =
            |x: i32, y: i32| self.stage("floor") != crate::works::Stage::Done && (8..=9).contains(&x) && (6..=7).contains(&y);
        for (x, y) in p.tiles() {
            match k.lies {
                Lies::Wall => {
                    // the two rows of a wall: the upper one is its top
                    if !face(x, y) || gap(x, y) {
                        return Err(NO_WALL);
                    }
                    if taken(x, y) {
                        return Err(NO_ROOM);
                    }
                }
                _ => {
                    if m.at(x, y).solid() || gap(x, y) || taken(x, y) || door(x, y) && k.lies == Lies::Floor || hole(x, y) {
                        return Err(NO_ROOM);
                    }
                    let here = self.p.map == MapId::FarmHouse;
                    if k.lies == Lies::Floor
                        && (self.obj(MapId::FarmHouse, x, y).is_some()
                            || here && self.p.seat.is_none() && self.p.tile() == (x, y)
                            || here && self.npcs.iter().any(|n| n.map == MapId::FarmHouse && n.tile() == (x, y)))
                    {
                        return Err(NO_ROOM);
                    }
                }
            }
        }
        let solid = k.lies == Lies::Floor && !matches!(k.prop, "chair" | "armchair" | "sofa");
        if solid && !self.open_with(p) {
            return Err(NO_WAY);
        }
        Ok(())
    }
    /// With this piece where it's meant to go, can you still get from the door to everything that matters?
    fn open_with(&self, p: &Piece) -> bool {
        let m = self.map(MapId::FarmHouse);
        let shut = |t: (i32, i32)| {
            m.is_solid(t.0, t.1) || p.covers(t) || self.obj(MapId::FarmHouse, t.0, t.1).is_some_and(|o| o.solid())
        };
        let Some(w) = m.warps.first() else { return true };
        let mut seen = vec![false; (m.w * m.h) as usize];
        let mut todo = vec![(w.x, w.y - 1), (w.x + 1, w.y - 1)];
        todo.retain(|t| !shut(*t));
        while let Some((x, y)) = todo.pop() {
            let i = (y * m.w + x) as usize;
            if seen[i] {
                continue;
            }
            seen[i] = true;
            for t in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if m.inside(t.0, t.1) && !shut(t) && !seen[(t.1 * m.w + t.0) as usize] {
                    todo.push(t)
                }
            }
        }
        let been = |x: i32, y: i32| m.inside(x, y) && seen[(y * m.w + x) as usize];
        let by = |x: i32, y: i32| been(x - 1, y) || been(x + 1, y) || been(x, y - 1) || been(x, y + 1);
        // where somebody stands to cook, and both sides of every doorway
        if m.spots.get("kitchen").is_some_and(|s| !been(s.0, s.1)) {
            return false;
        }
        if m.props.iter().any(|q| matches!(q.kind.as_str(), "sill" | "doorway") && !been(q.x, q.y)) {
            return false;
        }
        let used =
            |q: &Prop| matches!(q.kind.as_str(), "bigbed" | "bed" | "wardrobe" | "radio" | "hearth" | "bookcase" | "calendar");
        let near = |x: i32, y: i32, w: i32, h: i32| (0..h).any(|b| (0..w).any(|a| by(x + a, y + b)));
        m.props.iter().filter(|q| used(q)).all(|q| near(q.x, q.y, q.w, q.h))
            && (!matches!(p.def().prop, "bigbed" | "bed" | "wardrobe" | "radio" | "bookcase") || {
                let (w, h) = p.size();
                near(p.x, p.y, w, h)
            })
            && self.objs.get(&MapId::FarmHouse).is_none_or(|o| o.keys().all(|t| by(t.0, t.1)))
            && (self.p.map != MapId::FarmHouse || self.p.seat.is_some() || been(self.p.tile().0, self.p.tile().1))
    }
    /// Take a piece up, to move it or put it away.
    pub fn lift_piece(&mut self, i: usize) -> Option<Piece> {
        if i >= self.home.pieces.len() {
            return None;
        }
        let p = self.home.pieces.remove(i);
        self.refit();
        Some(p)
    }
    pub fn set_piece(&mut self, p: Piece) -> Result<(), &'static str> {
        self.fits(&p)?;
        self.home.pieces.push(p);
        self.refit();
        Ok(())
    }
    /// Back to where it came from, whatever is in the way now.
    pub fn return_piece(&mut self, p: Piece) {
        self.home.pieces.push(p);
        self.refit()
    }
    /// The last bed in the house stays in it.
    pub fn may_stow(&self, p: &Piece) -> bool {
        let bed = |p: &Piece| matches!(p.def().prop, "bigbed" | "bed");
        !bed(p) || self.home.pieces.iter().any(bed)
    }
    pub fn stow_piece(&mut self, p: Piece) {
        self.home.stow(p.key())
    }
    pub fn take_stored(&mut self, k: &Owned, x: i32, y: i32) -> Option<Piece> {
        self.home.unstow(k).then(|| Piece { kind: k.0.clone(), suite: k.1, x, y, turn: 0 })
    }

    /// Will Bram make this set yet?
    pub fn suite_open(&self, s: usize) -> bool {
        match SUITES[s].id {
            "harbour" => self.rank() >= 4,
            "manor" => self.year() >= 2 && self.p.house >= 1,
            "fenland" => self.reed >= 2,
            _ => true,
        }
    }
    pub fn piece_price(&self, k: &Kind, suite: usize) -> i64 {
        if k.suited {
            k.price * SUITES[suite].price / 100
        } else {
            k.price
        }
    }
    /// Buys a piece of furniture. It goes to the cupboard until you put it somewhere.
    pub fn buy_piece(&mut self, k: &'static Kind, suite: usize) -> bool {
        let g = self.piece_price(k, suite);
        if !self.suite_open(suite) || self.p.gold < g {
            self.sfx("deny");
            return false;
        }
        self.p.gold -= g;
        self.home.stow((k.id.into(), if k.suited { suite as u8 } else { 0 }));
        self.count("furniture", 1);
        self.sfx("buy");
        true
    }
    /// What a pattern or a colour costs, if it has to be paid for.
    pub fn look_price(&self, what: &str, k: usize) -> i64 {
        if self.home.owns(what, k as u8) {
            return 0;
        }
        match what {
            "paper" => PAPERS[k].2,
            "floor" => FLOORS[k].2,
            "roof" => ROOFS[k].1,
            "walls" => WALLS[k].1,
            "trim" => TRIMS[k].1,
            _ => 1500 * SUITES[k].price / 100,
        }
    }
    /// Pay for a pattern once, and it can be used as often as you like.
    pub fn buy_look(&mut self, what: &str, k: usize) -> bool {
        let g = self.look_price(what, k);
        if self.p.gold < g {
            self.sfx("deny");
            return false;
        }
        if g > 0 {
            self.p.gold -= g;
            self.home.paid.insert(format!("{what}:{k}"));
            self.sfx("buy")
        }
        true
    }
    /// Change something about the house that has been paid for.
    pub fn redecorate(&mut self, what: &str, room: usize, k: usize) {
        if !self.home.owns(what, k as u8) {
            return;
        }
        let k = k as u8;
        match what {
            "paper" => self.home.decor[room].paper = k,
            "floor" => self.home.decor[room].floor = k,
            "roof" => self.home.outside[0] = k,
            "walls" => self.home.outside[1] = k,
            "trim" => self.home.outside[2] = k,
            _ => self.home.fitted = k,
        }
        self.sfx("place");
        self.refit()
    }
    /// The rooms there are so far.
    pub fn room_count(&self) -> usize {
        2 + self.p.house.min(2) as usize
    }
    /// Where you get up in the morning: beside your bed.
    pub fn bedside(&self) -> (i32, i32) {
        let m = self.map(MapId::FarmHouse);
        let Some(b) = self.home.pieces.iter().find(|p| matches!(p.def().prop, "bigbed" | "bed")) else { return (4, 5) };
        let (w, h) = b.size();
        let free = |x: i32, y: i32| {
            m.inside(x, y)
                && !self.tile_blocked(MapId::FarmHouse, x, y, false)
                && m.prop_near(x, y).is_none_or(|p| p.kind == "rug")
        };
        let round = (0..h).rev().flat_map(|k| [(b.x + w, b.y + k), (b.x - 1, b.y + k)]).chain((0..w).map(|k| (b.x + k, b.y + h)));
        round.into_iter().find(|t| free(t.0, t.1)).or_else(|| nearest((b.x, b.y), 1..30, free)).unwrap_or((4, 5))
    }
    /// The places to either side of your table, and one more beside the first.
    pub fn table_places(&self) -> [(i32, i32); 3] {
        let Some(t) = self.home.pieces.iter().find(|p| p.def().prop == "table") else { return [(9, 5), (12, 5), (9, 4)] };
        let m = self.map(MapId::FarmHouse);
        let open = |x: i32, y: i32| m.inside(x, y) && !self.tile_blocked(MapId::FarmHouse, x, y, false);
        let at = |x: i32, y: i32| if open(x, y) { (x, y) } else { nearest((x, y), 1..8, open).unwrap_or((x, y)) };
        [at(t.x - 1, t.y + 1), at(t.x + 2, t.y + 1), at(t.x - 1, t.y)]
    }
    /// A script says where somebody stands in this house, but the house may have been rearranged since.
    pub(crate) fn clear_spot(&self, x: f32, y: f32) -> (f32, f32) {
        let t = tile_at(x, y);
        let m = self.map(MapId::FarmHouse);
        if self.p.map != MapId::FarmHouse || !m.inside(t.0, t.1) || m.at(t.0, t.1).solid() {
            return (x, y);
        }
        let chair = |p: &Prop| matches!(p.kind.as_str(), "chair" | "armchair" | "sofa");
        let open = |a: i32, b: i32| m.inside(a, b) && !self.tile_blocked(MapId::FarmHouse, a, b, false);
        if open(t.0, t.1) || m.prop_near(t.0, t.1).is_some_and(chair) {
            return (x, y);
        }
        nearest(t, 1..10, open).map_or((x, y), |q| (q.0 as f32 * TILE + 8.0, q.1 as f32 * TILE + 13.0))
    }
    /// A house from a save: nothing may stand where something was put down before.
    pub(crate) fn settle_home(&mut self) {
        self.home.pieces.retain(|p| kind(&p.kind).is_some());
        self.home.store.retain(|s| kind(&s.0 .0).is_some());
        for p in self.home.pieces.iter_mut() {
            p.suite = p.suite.min(SUITES.len() as u8 - 1)
        }
        for d in self.home.decor.iter_mut() {
            (d.paper, d.floor) = (d.paper.min(PAPERS.len() as u8 - 1), d.floor.min(FLOORS.len() as u8 - 1))
        }
        self.home.fitted = self.home.fitted.min(SUITES.len() as u8 - 1);
        self.refit()
    }
    /// The kinds on sale in a set, or the ones that come by themselves.
    pub fn catalogue(suited: bool) -> impl Iterator<Item = &'static Kind> {
        KINDS.iter().filter(move |k| k.suited == suited && k.price > 0)
    }
    /// How many of each thing stands or waits in the house.
    pub fn pieces_owned(&self) -> BTreeMap<Owned, u32> {
        let mut o: BTreeMap<Owned, u32> = self.home.store.iter().cloned().collect();
        for p in &self.home.pieces {
            *o.entry(p.key()).or_default() += 1
        }
        o
    }
}
