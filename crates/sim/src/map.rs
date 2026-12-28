//! Static maps: hand-placed outdoor areas built with small painting helpers, interiors parsed from text.
use crate::data::*;
use crate::rng::hash2;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

pub const TILE: f32 = 16.0;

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
}
use MapId::*;

pub const STATIC_MAPS: [MapId; 28] = [
    Farm, FarmHouse, Coop, Barn, Town, Forest, Beach, Mountain, Inn, InnUp, Store, Smithy, Carpenter, Clinic, Museum, Manor,
    Ranch, BeachHut, WitchHut, Hermitage, Void, Tearoom, School, Harbour, NetLoft, GableHouse, LampHouse, Bakery,
];

impl MapId {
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
        }
    }
    pub fn from_key(s: &str) -> Option<MapId> {
        STATIC_MAPS.iter().copied().chain([Mine]).find(|m| m.key() == s)
    }
    pub fn title(self) -> &'static str {
        match self {
            Farm => "Wickfield Farm",
            FarmHouse => "Farmhouse",
            Coop => "Coop",
            Barn => "Barn",
            Town => "Wickmere Village",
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
        }
    }
    pub fn outdoor(self) -> bool {
        matches!(self, Farm | Town | Forest | Beach | Mountain)
    }
}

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
}
impl G {
    pub fn solid(self) -> bool {
        matches!(self, G::Cliff | G::Wall | G::Void | G::CaveWall | G::Lava)
    }
}

#[derive(Clone, Debug)]
pub struct Prop {
    pub kind: String,
    /// Top-left tile of the footprint.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub solid: bool,
    pub var: u32,
}

impl Prop {
    /// Loose greenery: it can be dug, built and planted over.
    pub fn soft(&self) -> bool {
        matches!(self.kind.as_str(), "tallgrass" | "beachgrass" | "wildflowers" | "fern" | "shrooms")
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

#[derive(Clone, Debug)]
pub struct Warp {
    pub x: i32,
    pub y: i32,
    pub to: MapId,
    pub tx: i32,
    pub ty: i32,
}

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
    pub props: Vec<Prop>,
    pub spots: HashMap<String, (i32, i32)>,
    pub warps: Vec<Warp>,
    pub style: String,
    /// Mine biome 0..4, otherwise 0
    pub biome: u32,
}

/// Water everywhere, and trails out in the wilds, bend: long straight stretches become gentle S-bends that still start and end where they should.
fn wander(pts: &[(i32, i32)], g: G) -> Vec<(i32, i32)> {
    let mut v = vec![pts[0]];
    for k in pts.windows(2) {
        let ((ax, ay), (bx, by)) = (k[0], k[1]);
        let (dx, dy) = ((bx - ax) as f32, (by - ay) as f32);
        let len = (dx * dx + dy * dy).sqrt();
        if len >= 14.0 && matches!(g, G::Dirt | G::Cobble | G::Water) {
            let n = (len / 2.0) as i32;
            let waves = (len / 17.0).round().max(1.0);
            let amp = if g == G::Cobble { 1.15 } else { 1.7 };
            let side = if hash2(ax, by, 3) % 2 == 0 { 1.0 } else { -1.0 };
            for i in 1..n {
                let t = i as f32 / n as f32;
                let o = (t * TAU * waves / 2.0).sin() * (t * PI).sin().min(0.6) / 0.6 * amp * side;
                v.push(((ax as f32 + dx * t - dy / len * o).round() as i32, (ay as f32 + dy * t + dx / len * o).round() as i32));
            }
        }
        v.push((bx, by));
    }
    v
}

impl Map {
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
            props: vec![],
            spots: HashMap::new(),
            warps: vec![],
            style: String::new(),
            biome: 0,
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
    pub fn is_wild(&self, x: i32, y: i32) -> bool {
        self.inside(x, y) && self.wild[(y * self.w + x) as usize] && !self.is_solid(x, y)
    }
    pub fn warp_at(&self, x: i32, y: i32) -> Option<&Warp> {
        self.warps.iter().find(|w| w.x == x && w.y == y)
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, g: G) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, g);
            }
        }
    }
    pub fn blob(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, g: G) {
        for y in cy - ry - 1..=cy + ry + 1 {
            for x in cx - rx - 1..=cx + rx + 1 {
                let (dx, dy) = ((x - cx) as f32 / rx as f32, (y - cy) as f32 / ry as f32);
                let wob = (hash2(x / 2, y / 2, 7) % 100) as f32 / 500.0;
                if dx * dx + dy * dy <= 1.0 + wob - 0.1 {
                    self.set(x, y, g);
                }
            }
        }
    }
    /// Polyline of the given width.
    pub fn path(&mut self, pts: &[(i32, i32)], w: i32, g: G) {
        // roads on the farm and in the village run dead straight, which leaves square plots to build on
        let bent = if matches!(self.id, Farm | Town) && g != G::Water { pts.to_vec() } else { wander(pts, g) };
        let pts = &bent[..];
        for p in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (p[0], p[1]);
            let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
            for i in 0..=n {
                let x = x0 + (x1 - x0) * i / n;
                let y = y0 + (y1 - y0) * i / n;
                self.rect(x - (w - 1) / 2, y - (w - 1) / 2, w, w, g);
            }
        }
    }
    pub fn prop(&mut self, kind: &str, x: i32, y: i32, w: i32, h: i32, solid: bool) -> &mut Prop {
        if solid {
            for j in y..y + h {
                for i in x..x + w {
                    if self.inside(i, j) {
                        let k = (j * self.w + i) as usize;
                        self.solid[k] = true;
                        self.low[k] = kind.starts_with("rail");
                    }
                }
            }
        }
        let var = hash2(x, y, 99) % 1000;
        self.props.push(Prop { kind: kind.into(), x, y, w, h, solid, var });
        self.props.last_mut().unwrap()
    }
    /// Where the builders stand at each job.
    fn building_sites<'a>(&mut self, sites: impl Iterator<Item = &'a crate::works::Site>) {
        for s in sites {
            let (x, y) = s.sign;
            self.spot(&format!("work_{}_a", s.id), x - 1, y + 1);
            self.spot(&format!("work_{}_b", s.id), x + 1, y + 1);
        }
    }
    pub fn spot(&mut self, n: &str, x: i32, y: i32) {
        self.spots.insert(n.into(), (x, y));
    }
    /// Building with a door on the bottom row leading to an interior.
    fn building(&mut self, kind: &str, x: i32, y: i32, w: i32, h: i32, door: i32, to: MapId) {
        self.prop(kind, x, y, w, h, true);
        let (dx, dy) = (x + door, y + h - 1);
        let k = (dy * self.w + dx) as usize;
        self.solid[k] = false;
        let (ix, iy) = interior_entry(to);
        self.warps.push(Warp { x: dx, y: dy, to, tx: ix, ty: iy });
        self.spot(&format!("door_{}", to.key()), dx, dy + 1);
    }
    fn border(&mut self, kind: &str, thick: i32) {
        for y in 0..self.h {
            for x in 0..self.w {
                let d = x.min(y).min(self.w - 1 - x).min(self.h - 1 - y);
                let t = thick + (hash2(x / 3, y / 3, 5) % 2) as i32;
                if d < t && matches!(self.at(x, y), G::Grass | G::Meadow) && !self.is_solid(x, y) {
                    if (x + y * 2) % 3 != 0 || d == 0 {
                        self.prop(kind, x, y, 1, 1, true);
                    } else {
                        self.prop("bush", x, y, 1, 1, true);
                    }
                }
            }
        }
    }
    fn exit(&mut self, xs: std::ops::RangeInclusive<i32>, ys: std::ops::RangeInclusive<i32>, to: MapId, tx: i32, ty: i32) {
        let (x0, y0) = (*xs.start(), *ys.start());
        let horiz = xs.end() - xs.start() > ys.end() - ys.start();
        for y in ys {
            for x in xs.clone() {
                let (ax, ay) = if horiz { (tx + x - x0, ty) } else { (tx, ty + y - y0) };
                self.warps.push(Warp { x, y, to, tx: ax, ty: ay });
            }
        }
    }
    fn mark_wild(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for j in y..y + h {
            for i in x..x + w {
                if self.inside(i, j) {
                    let near_path =
                        (-1..=1).any(|a| (-1..=1).any(|b| matches!(self.at(i + a, j + b), G::Dirt | G::Cobble | G::Plank)));
                    let k = (j * self.w + i) as usize;
                    let ok = matches!(self.g[k], G::Grass | G::Meadow | G::Rock | G::Sand);
                    self.wild[k] = ok && !near_path && !self.solid[k];
                }
            }
        }
    }
    /// Place set dressing, but only where it blocks neither a road, a door nor a meeting place.
    fn dress(&mut self, kind: &str, x: i32, y: i32, w: i32, h: i32, solid: bool) -> bool {
        let gap = solid as i32;
        for ty in y - gap..y + h + gap {
            for tx in x - gap..x + w + gap {
                let own = tx >= x && ty >= y && tx < x + w && ty < y + h;
                if !self.inside(tx, ty) || own && self.is_solid(tx, ty) {
                    return false;
                }
                if own && !matches!(self.at(tx, ty), G::Grass | G::Meadow | G::Sand | G::Rock) {
                    return false;
                }
                if solid
                    && (matches!(self.at(tx, ty), G::Plank)
                        || self.warp_at(tx, ty).is_some()
                        || self.spots.values().any(|s| (s.0 - tx).abs() < 2 && (s.1 - ty).abs() < 2))
                {
                    return false;
                }
            }
        }
        if self.props.iter().any(|p| x < p.x + p.w && x + w > p.x && y < p.y + p.h && y + h > p.y) {
            return false;
        }
        self.prop(kind, x, y, w, h, solid);
        for ty in y..y + h {
            for tx in x..x + w {
                let k = (ty * self.w + tx) as usize;
                self.wild[k] = false
            }
        }
        true
    }
    /// Groves, shrubs and rocks in the empty parts. `kinds` are (name, width, solid, weight).
    fn landscape(&mut self, seed: u32, one_in: u32, kinds: &[(&str, i32, bool, u32)]) {
        let total: u32 = kinds.iter().map(|k| k.3).sum();
        for y in 2..self.h - 2 {
            for x in 2..self.w - 2 {
                // clumpy: some neighbourhoods are thick, others open
                let thick = hash2(x / 7, y / 6, seed) % 3;
                if hash2(x, y, seed + 1) % (one_in * (1 + thick * 2)) != 0 {
                    continue;
                }
                let mut r = hash2(x, y, seed + 2) % total;
                for k in kinds {
                    if r < k.3 {
                        self.dress(k.0, x, y, k.1, 1, k.2);
                        break;
                    }
                    r -= k.3
                }
            }
        }
    }
    /// Keep a clear radius around every named spot so villagers never get walled in.
    fn clear_spots(&mut self) {
        let s: Vec<_> = self.spots.values().copied().collect();
        for (sx, sy) in s {
            for y in sy - 2..=sy + 2 {
                for x in sx - 2..=sx + 2 {
                    if self.inside(x, y) {
                        let k = (y * self.w + x) as usize;
                        self.wild[k] = false;
                    }
                }
            }
        }
    }
}

fn interior_def(id: MapId) -> &'static InteriorDef {
    DATA.interiors.iter().find(|i| i.id == id.key()).unwrap_or_else(|| panic!("no interior {}", id.key()))
}
fn interior_door(id: MapId) -> (i32, i32) {
    let d = interior_def(id);
    for (y, r) in d.rows.iter().enumerate() {
        if let Some(x) = r.find('D') {
            return (x as i32, y as i32);
        }
    }
    (1, 1)
}
/// Where the player stands after entering.
pub fn interior_entry(id: MapId) -> (i32, i32) {
    let (x, y) = interior_door(id);
    (x, y - 1)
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
                _ => interior(id),
            },
        );
    }
    // Interior doors lead back to the tile below the matching outdoor door.
    let mut back: Vec<(MapId, MapId, i32, i32)> = vec![];
    for o in [Farm, Town, Forest, Beach, Mountain] {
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

fn interior(id: MapId) -> Map {
    let d = interior_def(id);
    let w = d.rows.iter().map(|r| r.len()).max().unwrap() as i32;
    let h = d.rows.len() as i32;
    let mut m = Map::blank(id, w, h, G::Void);
    m.style = d.style.clone();
    let at = |x: i32, y: i32| -> char {
        if x < 0 || y < 0 {
            return ' ';
        }
        d.rows.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)).map(|b| *b as char).unwrap_or(' ')
    };
    for y in 0..h {
        for x in 0..w {
            let c = at(x, y);
            // A wall tile with floor somewhere to the south reads as wall face; letters inside wall rows are hung on it.
            let wall_row = y <= 1
                || !matches!(c, '.' | '#' | 'D')
                    && matches!(at(x - 1, y), '#' | '_')
                    && matches!(at(x + 1, y), '#' | '_')
                    && at(x, y - 1) == '#';
            let mut g = match c {
                ' ' => G::Void,
                '#' => G::Wall,
                'r' => G::Rug,
                _ => G::Floor,
            };
            if wall_row && c != ' ' {
                g = G::Wall;
            }
            m.set(x, y, g);
            if let Some((_, kind, var, w, solid)) = d.uses.iter().find(|u| u.0 == c) {
                let chair = matches!(kind.as_str(), "armchair" | "rocker");
                let p = m.prop(kind, x, y, *w, 1, *solid && !chair);
                if let Some(v) = var {
                    p.var = *v
                }
                if !wall_row && at(x - 1, y) == 'r' && chair {
                    m.set(x, y, G::Rug)
                }
                continue;
            }
            let hang = |m: &mut Map, k: &str| {
                m.prop(k, x, y, 1, 1, true);
            };
            match c {
                'w' => hang(&mut m, "window"),
                'v' => hang(&mut m, "painting"),
                'o' if wall_row => {
                    m.prop("hearth", x, y, 2, 1, true);
                }
                '=' => {
                    m.prop("sill", x, y, 1, 1, false);
                }
                '_' if at(x - 1, y) != '_' && at(x, y - 1) == '_' => {
                    let mut tw = 1;
                    while at(x + tw, y) == '_' {
                        tw += 1
                    }
                    m.prop("doorway", x, y, tw, 1, false);
                }
                'D' if at(x - 1, y) != 'D' => {
                    m.prop("mat", x, y, 2, 1, false);
                }
                'h' if wall_row => hang(&mut m, "wallshelf"),
                'H' if wall_row => hang(&mut m, "bookcase"),
                'f' => hang(&mut m, "forge"),
                'x' if wall_row => hang(&mut m, "barrel"),
                'A' => hang(&mut m, "altar"),
                'k' if wall_row => hang(&mut m, "kitchen"),
                's' if wall_row => hang(&mut m, "stove"),
                'k' => hang(&mut m, "kitchen"),
                's' => hang(&mut m, "stove"),
                't' if at(x - 1, y) != 't' && at(x, y - 1) != 't' => {
                    let mut tw = 1;
                    while at(x + tw, y) == 't' {
                        tw += 1
                    }
                    let mut th = 1;
                    while at(x, y + th) == 't' {
                        th += 1
                    }
                    m.prop("table", x, y, tw, th, true);
                }
                'c' => {
                    m.prop("chair", x, y, 1, 1, false);
                }
                'h' => hang(&mut m, "shelf"),
                'H' => hang(&mut m, "bookcase"),
                'C' if at(x - 1, y) != 'C' => {
                    let mut tw = 1;
                    while at(x + tw, y) == 'C' {
                        tw += 1
                    }
                    m.prop("counter", x, y, tw, 1, true);
                }
                'p' => hang(&mut m, "plant"),
                'l' => hang(&mut m, "lamp"),
                'a' => hang(&mut m, "anvil"),
                'L' => hang(&mut m, "loomprop"),
                'm' => hang(&mut m, "case"),
                'i' => hang(&mut m, "roundbell"),
                'B' if at(x - 1, y) != 'B' => {
                    m.prop("buffet", x, y, 4, 1, true);
                }
                'Q' => hang(&mut m, "bottles"),
                'O' => hang(&mut m, "dartboard"),
                'M' => hang(&mut m, "bigfish"),
                'F' => {
                    m.prop("greathearth", x, y, 5, 2, true);
                }
                'K' => {
                    m.prop("kegs", x, y, 2, 1, true);
                }
                'P' => hang(&mut m, "innpost"),
                'W' => hang(&mut m, "coats"),
                'j' => {
                    m.set(x, y, G::Rug);
                    m.prop("inncat", x, y, 1, 1, false);
                }
                'e' => {
                    m.prop("armchair", x, y, 1, 1, false);
                }
                'S' | '^' => {
                    m.set(x, y, G::Plank);
                }
                '~' => {
                    m.set(x, y, G::Plank);
                }
                'x' => hang(&mut m, "barrel"),
                'g' => {
                    m.prop("trough", x, y, 1, 1, true);
                }
                'u' => hang(&mut m, "cauldron"),
                'y' => {
                    m.prop("cot", x, y, 1, 1, true);
                }
                'd' if at(x - 1, y) != 'd' => {
                    m.prop("desk", x, y, 2, 1, true);
                }
                'R' => hang(&mut m, "wardrobe"),
                _ => {}
            }
            if !matches!(c, '.' | '#' | ' ') && at(x - 1, y) == 'r' && d.spots.iter().any(|s| s.0 == c) {
                m.set(x, y, G::Rug);
            }
            if let Some((_, name, kind)) = d.spots.iter().find(|s| s.0 == c) {
                m.spot(name, x, y);
                match kind {
                    'c' => {
                        m.prop("chair", x, y, 1, 1, false);
                    }
                    'b' => {
                        m.prop("bed", x, y, 1, 2, true);
                    }
                    'B' => {
                        m.prop("bigbed", x, y, 2, 2, true);
                    }
                    _ => {}
                }
            }
        }
    }
    // no two quilts, plants or worktops in a row alike
    let shift = id.key().len() as u32;
    for p in m.props.iter_mut() {
        match p.kind.as_str() {
            "bed" => p.var = (p.x * 2 + p.y) as u32 / 3 + shift,
            "kitchen" => p.var = p.x as u32,
            "plant" => p.var = (p.x * 3 + p.y) as u32 / 2 + shift,
            _ => {}
        }
    }
    // a chair faces whatever it was pulled up to: 0 out into the room, 1 right, 2 left, 3 away
    let table = |x: i32, y: i32| matches!(at(x, y), 't' | 'C' | 'd');
    for p in m.props.iter_mut().filter(|p| p.kind == "chair") {
        p.var = if table(p.x + 1, p.y) {
            1
        } else if table(p.x - 1, p.y) {
            2
        } else if table(p.x, p.y + 1) {
            0
        } else if table(p.x, p.y - 1) {
            3
        } else {
            0
        };
    }
    if id == Inn {
        for p in m.props.iter_mut() {
            if p.kind == "armchair" {
                p.var = if p.x < 16 { 1 } else { 2 }
            }
            if p.kind == "table" {
                p.var = (p.x == crate::life::CARDS.0 && p.y == crate::life::CARDS.1) as u32
            }
        }
        for (n, x, y) in crate::life::SEATS {
            m.spot(&format!("seat_{n}"), x, y)
        }
        for (k, (x, y)) in crate::life::FLOOR.into_iter().enumerate() {
            m.spot(&format!("dance{k}"), x, y)
        }
        // where the regulars sit by day
        for (n, who) in [
            ("table1", "toby"),
            ("table2", "maren"),
            ("table2b", "wren"),
            ("table3", "emeric"),
            ("table4", "juniper"),
            ("table5", "sable"),
            ("table6", "bram"),
        ] {
            let q = crate::life::SEATS.iter().find(|q| q.0 == who).unwrap();
            m.spot(n, q.1, q.2)
        }
    }
    m
}

fn farm() -> Map {
    let mut m = Map::blank(Farm, 80, 56, G::Grass);
    // the ponds keep to the corners, so that the ground on both sides of the lane is one open field
    m.blob(9, 47, 6, 5, G::Water);
    m.blob(72, 49, 4, 3, G::Water);
    m.path(&[(40, 19), (40, 27), (79, 27)], 3, G::Dirt);
    m.path(&[(39, 27), (39, 55)], 3, G::Dirt);
    m.path(&[(40, 22), (13, 22)], 2, G::Dirt);
    m.path(&[(13, 23), (13, 0)], 3, G::Dirt);
    m.path(&[(24, 22), (24, 15)], 2, G::Cobble);
    m.path(&[(57, 27), (57, 17)], 2, G::Dirt);
    m.path(&[(66, 27), (66, 17)], 2, G::Dirt);
    m.building("farmhouse", 36, 14, 9, 5, 4, FarmHouse);
    m.prop("vesper_shrine", 23, 12, 3, 2, true);
    m.prop("shipbin", 46, 18, 2, 1, true);
    m.prop("well", 32, 18, 2, 2, true);
    m.prop("flowerbed", 36, 19, 3, 1, false);
    m.prop("flowerbed", 42, 19, 3, 1, false);
    m.prop("sign", 76, 25, 1, 1, true);
    m.prop("sign", 36, 53, 1, 1, true);
    m.exit(79..=79, 26..=28, Town, 1, 42);
    m.exit(38..=40, 55..=55, Forest, 40, 1);
    m.exit(12..=14, 0..=0, Mountain, 1, 36);
    m.border("bigtree", 2);
    m.spot("shrine", 24, 15);
    m.spot("porch", 40, 20);
    m.spot("gate", 74, 27);
    m.building_sites(crate::works::FARM.iter().filter(|s| s.map == Farm));
    for (k, x, y, w) in [
        ("woodpile", 46, 15, 2),
        ("barrels", 35, 17, 1),
        ("hydrangea", 34, 15, 1),
        ("birdbath", 49, 20, 1),
        ("hydrangea", 46, 16, 1),
        ("planter", 38, 20, 1),
        ("planter", 42, 20, 1),
    ] {
        m.dress(k, x, y, w, 1, true);
    }
    m.landscape(451, 13, &[("wildflowers", 1, false, 12), ("tallgrass", 1, false, 10)]);
    m.mark_wild(3, 3, 74, 50);
    for y in 10..24 {
        for x in 20..72 {
            if x > 32 || y < 18 {
                let k = (y * m.w + x) as usize;
                m.wild[k] = false;
            }
        }
    }
    m.clear_spots();
    m
}

/// The harbour town: a grid of straight streets between the river and the sea. The square and its fountain sit in
/// the middle, the quay runs down the east side, and the Long Lantern stands by itself out on Lantern Head.
fn town() -> Map {
    let mut m = Map::blank(Town, 120, 90, G::Grass);
    m.path(&[(38, 0), (37, 14), (36, 30), (36, 56), (33, 72), (34, 89)], 5, G::Water);
    // the sea: a sandy shore, then the harbour wall, then the headland
    // the coast below the quay sits ten tiles further south than the coast above it
    let u = |y: i32| if y < 54 { y } else { (y - 10).max(53) };
    for gy in 0..90 {
        let y = u(gy);
        let wob = ((y as f32 * 0.31).sin() * 1.6 + (y as f32 * 0.13).cos() * 1.4) as i32;
        let x0 = if y < 30 {
            105 + wob - (y - 22).max(0)
        } else if y < 56 {
            93
        } else {
            95 + wob - (y - 68).max(0) / 2
        };
        for x in x0..120 {
            m.set(x, gy, G::Water)
        }
    }
    m.blob(97, 70, 10, 6, G::Grass);
    m.blob(104, 78, 12, 9, G::Grass);
    let land = m.clone();
    for y in 0..90 {
        for x in 86..120 {
            let wet = |k: i32| {
                (-k..=k).any(|a| {
                    (-k..=k).any(|b| a * a + b * b <= k * k + 1 && x + a < 120 && y + b < 90 && land.at(x + a, y + b) == G::Water)
                })
            };
            if land.at(x, y) == G::Grass && wet(2) && !(30..66).contains(&y) {
                m.set(x, y, if !(30..=87).contains(&y) { G::Sand } else { G::Rock })
            }
        }
    }
    // streets
    m.path(&[(0, 43), (90, 43)], 3, G::Cobble);
    m.path(&[(70, 43), (70, 0)], 3, G::Cobble);
    m.path(&[(58, 43), (58, 89)], 3, G::Cobble);
    m.path(&[(43, 22), (90, 22), (90, 74)], 3, G::Cobble);
    m.path(&[(43, 74), (98, 74), (98, 80), (105, 80)], 3, G::Cobble);
    m.rect(88, 30, 5, 36, G::Cobble);
    m.rect(67, 49, 22, 4, G::Cobble);
    // the square: seventeen tiles each way, with the fountain in the exact middle
    m.rect(50, 41, 17, 17, G::Cobble);
    m.prop("plaza", 50, 41, 17, 17, false);
    // the playground, on sand
    m.rect(42, 51, 7, 5, G::Sand);
    m.rect(47, 49, 3, 2, G::Sand);
    // the rose garden
    m.rect(77, 53, 2, 8, G::Dirt);
    m.rect(72, 57, 12, 2, G::Dirt);
    m.rect(76, 56, 4, 4, G::Dirt);
    m.blob(106, 80, 8, 4, G::Cobble);
    for (x, y0, y1) in [
        (49, 18, 22),
        (63, 18, 22),
        (78, 18, 22),
        (90, 18, 22),
        (46, 39, 43),
        (58, 38, 43),
        (76, 39, 43),
        (86, 39, 43),
        (47, 70, 74),
        (65, 70, 74),
        (77, 70, 74),
        (98, 71, 74),
    ] {
        m.path(&[(x, y0), (x, y1)], 2, G::Cobble)
    }
    m.path(&[(16, 35), (16, 42)], 2, G::Dirt);
    m.path(&[(22, 45), (22, 57), (14, 57), (14, 55)], 2, G::Dirt);
    m.path(&[(65, 28), (69, 28)], 2, G::Dirt);
    m.path(&[(72, 30), (76, 30)], 2, G::Cobble);
    for y in 42..=44 {
        for x in 33..=39 {
            m.set(x, y, G::Plank)
        }
    }
    m.rect(93, 35, 13, 3, G::Plank);
    m.rect(93, 47, 15, 3, G::Plank);

    m.building("manor", 43, 13, 13, 5, 6, Manor);
    m.building("school", 59, 13, 9, 5, 4, School);
    m.building("museum", 74, 13, 10, 5, 4, Museum);
    m.building("gablehouse", 87, 14, 7, 4, 3, GableHouse);
    m.building("store", 42, 34, 9, 5, 4, Store);
    m.building("inn", 53, 32, 11, 6, 5, Inn);
    m.building("tearoom", 73, 34, 8, 5, 3, Tearoom);
    m.building("harbour", 82, 34, 9, 5, 4, Harbour);
    m.building("netloft", 44, 66, 7, 4, 3, NetLoft);
    m.building("clinic", 62, 66, 7, 4, 3, Clinic);
    m.building("smithy", 73, 65, 9, 5, 4, Smithy);
    m.building("lamphouse", 95, 67, 7, 4, 3, LampHouse);
    m.building("carpenter", 12, 30, 9, 5, 4, Carpenter);
    m.building("ranch", 10, 50, 9, 5, 4, Ranch);
    m.building("bakery", 73, 26, 8, 4, 3, Bakery);
    m.prop("bandstand", 51, 77, 5, 3, true);
    m.prop("lantern_tower", 104, 74, 5, 3, true);
    m.prop("fountain", 57, 49, 3, 2, true);
    m.prop("board", 65, 40, 2, 1, true);
    m.prop("board", 85, 47, 2, 1, true);
    m.prop("board_chest", 68, 40, 1, 1, true);
    m.prop("memorial", 65, 26, 2, 1, true);
    for (x, y) in [(53, 47), (62, 47), (53, 54), (62, 54), (112, 80), (51, 26), (73, 56), (81, 56), (46, 47)] {
        m.prop("bench", x, y, 2, 1, false);
    }
    m.prop("swing", 42, 52, 3, 1, true);
    m.prop("slide", 46, 54, 2, 1, true);
    for (i, x) in [69, 73, 77, 81].iter().enumerate() {
        m.prop("stall", *x, 47, 3, 1, true).var = i as u32;
    }
    // the working harbour
    m.prop("ship", 95, 39, 8, 3, true);
    m.prop("rowboat", 95, 51, 2, 1, true);
    m.prop("rowboat", 102, 45, 2, 1, true);
    m.prop("boat", 103, 51, 4, 2, true);
    m.prop("crane", 91, 40, 1, 1, true);
    for y in [33, 46, 51, 56, 61] {
        m.prop("bollard", 92, y, 1, 1, true);
    }
    for (x, y) in [(94, 35), (105, 35), (94, 47), (107, 47)] {
        m.prop("lamppost", x, y, 1, 1, true);
    }
    for (k, x, y, w) in [
        ("crates", 88, 46, 2),
        ("barrels", 91, 63, 1),
        ("lobsterpots", 89, 63, 2),
        ("nets", 88, 32, 2),
        ("anchor", 92, 30, 1),
        ("barrels", 92, 38, 1),
        ("lobsterpots", 97, 37, 2),
        ("crates", 103, 49, 2),
    ] {
        m.prop(k, x, y, w, 1, true);
    }
    for (x, y) in [(118, 77), (116, 85), (110, 88), (101, 88), (118, 70), (112, 66), (103, 58), (108, 10), (112, 20), (109, 27)] {
        if m.at(x, y) == G::Water {
            m.prop("searock", x, y, 1, 1, true);
        }
    }

    for (x, y) in [
        (12, 41),
        (26, 41),
        (41, 41),
        (72, 41),
        (81, 41),
        (51, 46),
        (65, 46),
        (51, 56),
        (65, 56),
        (60, 63),
        (56, 83),
        (60, 84),
        (75, 53),
        (80, 53),
        (72, 32),
        (68, 10),
        (72, 5),
        (45, 20),
        (57, 20),
        (72, 20),
        (85, 20),
        (88, 27),
        (92, 43),
        (92, 54),
        (92, 64),
        (54, 72),
        (70, 72),
        (84, 72),
        (92, 72),
        (100, 78),
        (112, 84),
        (20, 47),
    ] {
        m.prop("lamppost", x, y, 1, 1, true);
    }
    for (x, y) in [
        (43, 18),
        (46, 18),
        (52, 18),
        (54, 18),
        (60, 18),
        (75, 18),
        (82, 18),
        (42, 39),
        (49, 39),
        (54, 38),
        (61, 38),
        (73, 39),
        (79, 39),
        (83, 39),
        (62, 70),
        (67, 70),
    ] {
        m.prop("flowerbed", x, y, 2, 1, false);
    }
    for x in 44..52 {
        for y in 26..30 {
            if (x + y) % 2 == 0 && x != 48 {
                m.prop("flowers", x, y, 1, 1, false);
            }
        }
    }
    // ranch pasture
    for x in 6..=24 {
        m.prop("rail", x, 61, 1, 1, !(13..=15).contains(&x));
        m.prop("rail", x, 73, 1, 1, true);
    }
    for y in 62..73 {
        m.prop("railv", 6, y, 1, 1, true);
        m.prop("railv", 24, y, 1, 1, true);
    }
    for (i, (x, y)) in [(10, 65), (19, 67), (13, 70), (21, 64)].iter().enumerate() {
        m.prop("pasture_animal", *x, *y, 1, 1, false).var = i as u32;
    }
    for (x, y) in [
        (5, 8),
        (9, 14),
        (24, 10),
        (27, 24),
        (8, 26),
        (28, 34),
        (6, 36),
        (28, 50),
        (30, 70),
        (44, 82),
        (66, 86),
        (72, 82),
        (78, 86),
        (86, 80),
        (84, 9),
        (97, 12),
        (96, 25),
        (42, 8),
        (60, 8),
        (78, 6),
        (16, 20),
    ] {
        m.prop("oaktree", x, y, 1, 1, true);
    }
    m.exit(0..=0, 42..=44, Farm, 78, 26);
    m.exit(57..=59, 89..=89, Beach, 30, 1);
    m.exit(69..=71, 0..=0, Mountain, 30, 46);
    m.border("bigtree", 2);
    for (n, x, y) in [
        ("square", 58, 46),
        ("lantern", 106, 80),
        ("headland", 111, 82),
        ("bridge", 36, 43),
        ("riverbank", 41, 47),
        ("bench1", 53, 47),
        ("bench2", 63, 47),
        ("board", 66, 42),
        ("fountain", 55, 50),
        ("garden", 48, 28),
        ("memorial", 65, 28),
        ("playground", 45, 52),
        ("pasture", 14, 65),
        ("quay", 90, 45),
        ("jetty", 104, 48),
        ("mooring", 98, 36),
        ("lane", 84, 22),
        ("green", 54, 82),
        ("shore", 98, 20),
    ] {
        m.spot(n, x, y)
    }
    for (i, x) in [70, 74, 78, 82].iter().enumerate() {
        m.spot(&format!("market{}", i + 1), *x, 49)
    }
    // where a notice goes up for each job in the village, and where the builders stand
    m.building_sites(crate::works::SITES.iter());
    ring(&mut m, 58, 50, 6.0, 4.6);
    m.mark_wild(3, 3, 112, 84);
    // keep the town, the ranch and the headland tidy
    for y in 0..90 {
        for x in 0..120 {
            if x >= 92 && y > 28
                || (41..=92).contains(&x) && (11..=76).contains(&y)
                || (45..=67).contains(&x) && (76..=87).contains(&y)
                || (6..=25).contains(&x) && (46..=74).contains(&y)
            {
                let k = (y * m.w + x) as usize;
                m.wild[k] = false
            }
        }
    }
    for (k, x, y, w, s) in [
        ("planter", 51, 38, 1, true),
        ("planter", 64, 38, 1, true),
        ("barrels", 52, 38, 1, true),
        ("planter", 41, 39, 1, true),
        ("planter", 81, 39, 1, true),
        ("hedge", 73, 18, 1, true),
        ("hedge", 84, 18, 1, true),
        ("birdbath", 86, 25, 1, true),
        ("woodpile", 21, 34, 2, true),
        ("woodpile", 10, 35, 2, true),
        ("log", 21, 37, 2, true),
        ("haybale", 20, 53, 1, true),
        ("haybale", 21, 55, 1, true),
        ("haybale", 8, 55, 1, true),
        ("cart", 25, 55, 2, true),
        ("barrels", 83, 69, 1, true),
        ("crates", 82, 70, 2, true),
        ("laundry", 52, 68, 3, true),
        ("nets", 42, 70, 2, true),
        ("vegbed", 64, 78, 3, false),
        ("vegbed", 64, 80, 3, false),
        ("vegbed", 68, 78, 3, false),
        ("vegbed", 68, 80, 3, false),
        ("scarecrow_prop", 72, 79, 1, true),
        ("vegbed", 12, 46, 3, false),
        ("vegbed", 83, 27, 3, false),
        ("vegbed", 83, 29, 3, false),
        ("planter", 61, 69, 1, true),
        ("planter", 69, 69, 1, true),
        ("hydrangea", 60, 68, 1, true),
        ("hydrangea", 70, 67, 1, true),
        ("hydrangea", 41, 16, 1, true),
        ("hydrangea", 57, 16, 1, true),
        ("hydrangea", 85, 16, 1, true),
        ("hydrangea", 95, 17, 1, true),
        ("birdbath", 62, 26, 1, true),
        ("telescope", 101, 83, 1, true),
        ("campfire", 100, 24, 1, true),
        ("driftwood", 101, 27, 2, true),
        ("rowboat", 102, 16, 2, true),
        ("umbrella", 103, 9, 1, true),
    ] {
        m.dress(k, x, y, w, 1, s);
    }
    let mut line = |k: &str, xs: std::ops::RangeInclusive<i32>, y: i32| {
        for x in xs {
            let near = |a: i32, b: i32, d: i32| (a - x).abs() <= d && (b - y).abs() <= d;
            let taken = m.is_solid(x, y) || m.at(x, y) != G::Grass || m.props.iter().any(|p| p.covers(x, y));
            // leave doors, the builders' standing places and their notices alone
            if taken
                || m.warps.iter().any(|w| near(w.x, w.y, 1))
                || m.spots.iter().any(|(n, s)| near(s.0, s.1, if n.starts_with("work_") { 1 } else { 0 }))
            {
                continue;
            }
            m.prop(k, x, y, 1, 1, true);
        }
    };
    // front gardens on the north street, the main street and the south street
    line("hedge", 43..=46, 20);
    line("hedge", 53..=56, 20);
    line("picket", 59..=61, 20);
    line("picket", 65..=68, 20);
    line("hedge", 74..=76, 20);
    line("hedge", 80..=83, 20);
    line("railing", 87..=88, 20);
    line("railing", 92..=94, 20);
    line("picket", 42..=44, 40);
    line("picket", 73..=74, 40);
    line("picket", 83..=84, 40);
    line("picket", 43..=45, 72);
    line("picket", 49..=51, 72);
    line("hedge", 61..=63, 72);
    line("hedge", 67..=69, 72);
    // low hedges round the square, open where the streets come in
    line("hedge", 50..=55, 58);
    line("hedge", 61..=66, 58);
    for y in (46..=48).chain(51..=57) {
        line("hedge", 49..=49, y)
    }
    for y in 53..=57 {
        line("hedge", 67..=67, y)
    }
    // the rose garden, hedged, with a gate on the market side
    line("hedge", 69..=74, 54);
    line("hedge", 81..=86, 54);
    line("hedge", 69..=86, 61);
    for y in 55..=60 {
        line("hedge", 69..=69, y);
        line("hedge", 86..=86, y)
    }
    // the kitchen garden behind the store, and the playground
    line("hedge", 43..=46, 25);
    line("hedge", 49..=53, 25);
    line("picket", 43..=53, 31);
    line("picket", 41..=48, 58);
    line("railing", 63..=64, 27);
    line("railing", 67..=68, 27);
    for (k, x, y, w, h, s) in [
        ("flowerbed", 71, 55, 3, 1, false),
        ("flowerbed", 82, 55, 3, 1, false),
        ("flowerbed", 71, 60, 3, 1, false),
        ("flowerbed", 82, 60, 3, 1, false),
        ("topiary", 75, 55, 1, 1, true),
        ("topiary", 80, 55, 1, 1, true),
        ("topiary", 75, 60, 1, 1, true),
        ("topiary", 80, 60, 1, 1, true),
        ("birdbath", 77, 57, 2, 1, true),
        // the square's own furniture, the same on both sides
        ("topiary", 56, 57, 1, 1, true),
        ("topiary", 60, 57, 1, 1, true),
        ("bin", 55, 47, 1, 1, true),
        ("bin", 61, 47, 1, 1, true),
        ("planter", 52, 46, 1, 1, true),
        ("planter", 64, 46, 1, 1, true),
        ("cafe", 54, 39, 2, 1, true),
        ("cafe", 61, 39, 2, 1, true),
        ("fingerpost", 48, 45, 1, 1, true),
        ("postbox", 45, 40, 1, 1, true),
        ("bin", 71, 40, 1, 1, true),
        ("bin", 85, 40, 1, 1, true),
        ("bicycle", 57, 18, 2, 1, true),
        ("bin", 73, 20, 1, 1, true),
        ("pump", 51, 29, 1, 1, true),
        ("bin", 60, 72, 1, 1, true),
        ("postbox", 71, 72, 1, 1, true),
        ("bin", 87, 63, 1, 1, true),
        ("bin", 45, 47, 1, 1, true),
        ("topiary", 64, 25, 1, 1, true),
        ("topiary", 67, 25, 1, 1, true),
    ] {
        m.prop(k, x, y, w, h, s);
    }
    m.landscape(
        411,
        9,
        &[
            ("oaktree", 1, true, 10),
            ("birchtree", 1, true, 6),
            ("mapletree", 1, true, 5),
            ("bush", 1, true, 6),
            ("hydrangea", 1, true, 4),
            ("rocks", 1, true, 3),
            ("log", 2, true, 1),
            ("wildflowers", 1, false, 16),
            ("tallgrass", 1, false, 16),
            ("fern", 1, false, 5),
        ],
    );
    // no saplings pushing up beside the square, the quay or the tower
    let stray = |p: &Prop| {
        (p.kind == "bush" || p.kind == "hydrangea") && (68..=87).contains(&p.x) && (53..=66).contains(&p.y)
            || p.kind.ends_with("tree")
                && p.kind != "bigtree"
                && ((41..=87).contains(&p.x) && (38..=66).contains(&p.y)
                    || (100..=116).contains(&p.x) && (70..=87).contains(&p.y)
                    || (7..=23).contains(&p.x) && (60..=74).contains(&p.y)
                    || (47..=57).contains(&p.x) && (72..=84).contains(&p.y))
    };
    for p in m.props.iter().filter(|p| stray(p)) {
        m.solid[(p.y * m.w + p.x) as usize] = false
    }
    m.props.retain(|p| !stray(p));
    // clipped hedges join up with their neighbours
    let hedges: std::collections::HashSet<(i32, i32)> =
        m.props.iter().filter(|p| p.kind == "hedge").map(|p| (p.x, p.y)).collect();
    for p in m.props.iter_mut().filter(|p| p.kind == "hedge") {
        let at = |a: i32, b: i32| hedges.contains(&(p.x + a, p.y + b)) as u32;
        p.var = at(-1, 0) | at(1, 0) << 1 | at(0, -1) << 2 | at(0, 1) << 3 | (p.var % 16) << 4;
    }
    m.clear_spots();
    m
}

/// How many people a festival has room for.
pub const RING: usize = 40;
/// Festival standing spots, `f0` upwards.
fn ring(m: &mut Map, cx: i32, cy: i32, rx: f32, ry: f32) {
    // two loose rings, spaced evenly along the ground so nobody stands on anybody's toes
    let at = |t: f32| (t.cos() * rx, t.sin() * ry);
    let mut len = vec![0.0f32];
    for i in 1..=360 {
        let (a, b) = (at((i as f32 - 1.0).to_radians()), at((i as f32).to_radians()));
        len.push(len[i - 1] + (a.0 - b.0).hypot(a.1 - b.1))
    }
    let mut used: Vec<(i32, i32)> = vec![];
    for i in 0..RING {
        let want = i as f32 / RING as f32 * len[360];
        let a = (len.iter().position(|l| *l >= want).unwrap_or(0) as f32).to_radians();
        let mut k = if i % 2 == 0 { 1.0 } else { 1.4 };
        let p = loop {
            let p = (cx + (a.cos() * rx * k).round() as i32, cy + (a.sin() * ry * k).round() as i32);
            let open = !m.is_solid(p.0, p.1)
                && m.inside(p.0, p.1)
                && (-1..=1).all(|a| (-1..=1).all(|b| m.at(p.0 + a, p.1 + b) != G::Water));
            let crowded = used.iter().any(|u| (u.0 - p.0).abs() + (u.1 - p.1).abs() <= 1);
            if open && !crowded || open && k > 2.4 && !used.contains(&p) || k > 4.0 {
                break p;
            }
            k += 0.1;
        };
        used.push(p);
        m.spot(&format!("f{i}"), p.0, p.1);
    }
}

fn forest() -> Map {
    let mut m = Map::blank(Forest, 64, 56, G::Grass);
    m.blob(18, 43, 11, 7, G::Water);
    m.path(&[(56, 0), (55, 14), (57, 26), (54, 34)], 4, G::Water);
    m.path(&[(54, 34), (40, 47), (28, 45)], 3, G::Water);
    m.path(&[(41, 0), (41, 28), (46, 37), (54, 39), (63, 41)], 3, G::Dirt);
    m.path(&[(41, 20), (32, 18), (32, 14)], 2, G::Dirt);
    m.path(&[(32, 18), (12, 29)], 2, G::Dirt);
    m.path(&[(14, 28), (20, 33)], 2, G::Dirt);
    // bridge over the stream
    for y in 36..=44 {
        for x in 44..=54 {
            if m.at(x, y) == G::Water && (39..=41).contains(&y) && x >= 46 {
                m.set(x, y, G::Plank);
            }
        }
    }
    m.building("witchhut", 8, 24, 7, 4, 3, WitchHut);
    m.prop("flame_shrine", 31, 11, 3, 2, true);
    for (x, y) in [(28, 13), (36, 13), (28, 9), (36, 9)] {
        m.prop("standing_stone", x, y, 1, 1, true);
    }
    m.prop("bench", 40, 32, 2, 1, false);
    m.prop("old_stump", 45, 33, 2, 1, true);
    for (x, y) in [(16, 27), (6, 30), (24, 22), (37, 24), (46, 26), (49, 12)] {
        m.prop("mushring", x, y, 1, 1, false);
    }
    for i in 0..10 {
        let (x, y) = (10 + (hash2(i, 1, 3) % 16) as i32, 38 + (hash2(i, 2, 3) % 10) as i32);
        if m.at(x, y) == G::Water {
            m.prop("lilypad", x, y, 1, 1, false);
        }
    }
    for (x, y) in [
        (22, 6),
        (12, 10),
        (18, 16),
        (48, 8),
        (48, 20),
        (28, 26),
        (34, 38),
        (30, 34),
        (24, 30),
        (50, 48),
        (36, 51),
        (60, 50),
        (58, 34),
        (6, 18),
        (6, 36),
        (38, 8),
    ] {
        m.prop("ancienttree", x, y, 2, 1, true);
    }
    m.exit(40..=42, 0..=0, Farm, 38, 54);
    m.exit(63..=63, 40..=42, Beach, 1, 14);
    m.border("bigtree", 3);
    m.spot("shrine", 32, 15);
    m.spot("clearing", 41, 30);
    m.spot("stump", 46, 35);
    m.spot("pond", 20, 34);
    ring(&mut m, 41, 31, 6.0, 4.0);
    m.landscape(
        421,
        7,
        &[
            ("birchtree", 1, true, 4),
            ("bush", 1, true, 5),
            ("rocks", 1, true, 4),
            ("log", 2, true, 4),
            ("fern", 1, false, 22),
            ("tallgrass", 1, false, 12),
            ("wildflowers", 1, false, 10),
            ("shrooms", 1, false, 8),
        ],
    );
    m.mark_wild(4, 4, 56, 48);
    m.clear_spots();
    m
}

fn beach() -> Map {
    let mut m = Map::blank(Beach, 64, 44, G::Sand);
    m.rect(0, 0, 64, 6, G::Grass);
    for x in 0..64 {
        let top = 5 + (hash2(x / 4, 0, 4) % 3) as i32;
        for y in 0..top {
            m.set(x, y, G::Grass);
        }
        let sea = 22 + ((x as f32 * 0.2).sin() * 2.0) as i32 + ((x as f32 * 0.07).cos() * 2.0) as i32;
        for y in sea..44 {
            m.set(x, y, G::Water);
        }
    }
    m.blob(50, 16, 3, 2, G::Water);
    m.path(&[(31, 0), (31, 10)], 3, G::Dirt);
    m.path(&[(0, 15), (6, 15)], 3, G::Dirt);
    m.rect(32, 19, 3, 18, G::Plank);
    m.rect(29, 34, 9, 3, G::Plank);
    m.building("beachhut", 17, 6, 8, 4, 4, BeachHut);
    m.prop("boat", 35, 12, 4, 2, true);
    m.prop("crates", 25, 9, 2, 1, true);
    m.prop("umbrella", 42, 13, 1, 1, true);
    m.prop("umbrella", 12, 18, 1, 1, true);
    m.prop("rowboat", 38, 30, 2, 1, true);
    for (x, y) in [(6, 8), (28, 7), (46, 7), (56, 9), (60, 14), (10, 11), (38, 8)] {
        m.prop("palm", x, y, 1, 1, true);
    }
    for (x, y) in [(5, 28), (14, 32), (50, 30), (58, 27), (44, 36)] {
        m.prop("searock", x, y, 1, 1, true);
    }
    for (x, y) in [(31, 21), (35, 21), (29, 33), (37, 33)] {
        m.prop("lamppost", x, y, 1, 1, true);
    }
    m.exit(30..=32, 0..=0, Town, 57, 88);
    m.exit(0..=0, 14..=16, Forest, 62, 40);
    m.border("palmbush", 1);
    m.spot("pier", 33, 33);
    m.spot("sand", 40, 16);
    m.spot("tidepool", 46, 17);
    m.spot("boat", 34, 14);
    ring(&mut m, 41, 14, 6.0, 4.0);
    for (k, x, y, w) in [
        ("nets", 26, 7, 2),
        ("barrels", 16, 10, 1),
        ("campfire", 42, 17, 1),
        ("log", 39, 18, 2),
        ("log", 44, 18, 2),
        ("driftwood", 8, 19, 2),
        ("driftwood", 54, 19, 2),
        ("anchor", 28, 11, 1),
    ] {
        m.dress(k, x, y, w, 1, true);
    }
    m.landscape(
        431,
        16,
        &[("beachgrass", 1, false, 16), ("driftwood", 2, true, 2), ("rocks", 1, true, 3), ("wildflowers", 1, false, 4)],
    );
    m.mark_wild(2, 7, 60, 14);
    m.clear_spots();
    m
}

fn mountain() -> Map {
    let mut m = Map::blank(Mountain, 64, 48, G::Grass);
    m.rect(0, 0, 64, 12, G::Cliff);
    m.blob(33, 13, 12, 4, G::Rock);
    m.blob(44, 30, 9, 6, G::Rock);
    m.blob(52, 14, 6, 4, G::Rock);
    m.blob(12, 13, 9, 4, G::Rock);
    m.rect(0, 0, 64, 9, G::Cliff);
    // lower ledge
    for x in 0..24 {
        for y in 28..31 {
            m.set(x, y, G::Cliff);
        }
    }
    for x in 52..64 {
        for y in 22..25 {
            m.set(x, y, G::Cliff);
        }
    }
    m.blob(17, 21, 5, 2, G::Water);
    m.path(&[(31, 47), (31, 20), (33, 11)], 3, G::Dirt);
    m.path(&[(0, 37), (31, 37)], 3, G::Dirt);
    m.path(&[(31, 24), (24, 25), (12, 25), (9, 18)], 2, G::Dirt);
    m.path(&[(31, 22), (51, 16)], 2, G::Dirt);
    m.prop("mine_gate", 32, 8, 3, 2, true);
    m.spot("mine_door", 33, 10);
    m.building("hermitage", 6, 13, 6, 4, 3, Hermitage);
    m.prop("telescope", 53, 14, 1, 1, true);
    m.prop("crates", 38, 11, 2, 1, true);
    m.prop("minecart", 28, 12, 2, 1, true);
    m.prop("board", 24, 13, 2, 1, true);
    for (x, y) in [(36, 13), (29, 18), (34, 26), (34, 38), (24, 35)] {
        m.prop("lamppost", x, y, 1, 1, true);
    }
    for (x, y) in [
        (22, 18),
        (12, 24),
        (4, 24),
        (40, 18),
        (46, 20),
        (58, 30),
        (56, 38),
        (38, 40),
        (12, 41),
        (20, 43),
        (6, 34),
        (24, 32),
        (60, 18),
    ] {
        m.prop("pinetree", x, y, 1, 1, true);
    }
    for (x, y) in [(40, 26), (50, 28), (48, 34), (36, 17), (56, 12)] {
        m.prop("boulder", x, y, 2, 1, true);
    }
    m.exit(30..=32, 47..=47, Town, 69, 1);
    m.exit(0..=0, 36..=38, Farm, 12, 1);
    m.border("pinetree", 2);
    m.spot("overlook", 14, 14);
    m.spot("springs", 21, 24);
    m.spot("quarry", 43, 30);
    m.spot("telescope", 52, 16);
    m.spot("mine_gate", 31, 14);
    m.landscape(
        441,
        11,
        &[
            ("rocks", 1, true, 10),
            ("bush", 1, true, 3),
            ("log", 2, true, 2),
            ("fern", 1, false, 6),
            ("tallgrass", 1, false, 14),
            ("wildflowers", 1, false, 8),
        ],
    );
    m.mark_wild(3, 9, 58, 36);
    m.clear_spots();
    m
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
    let (x, y) = *static_map(id).spots.get(p)?;
    Some((id, x + k, y))
}
