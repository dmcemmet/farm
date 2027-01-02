//! Laying out the farm and the wild places: trees, rocks, forage.
use super::*;

/// What can be picked in the wild, season by season.
pub const FORAGE: [&[&str]; 4] = [
    &[
        "wild_leek",
        "dandelion",
        "violet",
        "fiddlehead",
        "morel",
        "primrose",
        "bluebell",
        "wild_strawberry",
        "honeyberry",
        "cowslip",
        "forget_me_not",
    ],
    &[
        "wild_grape",
        "sweet_pea",
        "spiceberry",
        "chanterelle",
        "field_poppy",
        "foxglove",
        "bilberry",
        "wild_cherry",
        "oxeye",
        "honeysuckle",
    ],
    &[
        "hazelnut",
        "blackberry",
        "elderberry",
        "red_cap",
        "chanterelle",
        "heather",
        "aster",
        "crab_apple",
        "rose_hip",
        "sloe",
        "meadow_saffron",
        "goldenrod",
    ],
    &[
        "winter_fern",
        "frost_berry",
        "snow_truffle",
        "crocus",
        "holly",
        "winter_aconite",
        "witch_hazel",
        "rowan_berry",
        "medlar",
        "coltsfoot",
        "winter_jasmine",
    ],
];
/// What the fen has to give, by season.
pub const FEN: [[&str; 3]; 4] = [
    ["reed", "bog_myrtle", "reed"],
    ["cloudberry", "bog_myrtle", "reed"],
    ["reed", "cloudberry", "bog_myrtle"],
    ["reed", "reed", "frost_moss"],
];
/// What the tide leaves on the beach, all year.
pub const SHORE: [&str; 5] = ["sea_shell", "coral", "sea_glass", "driftwood", "sea_shell"];

impl World {
    /// Is there a building of yours on this tile? Doors don't count.
    pub fn farm_building_blocks(&self, x: i32, y: i32) -> bool {
        use crate::player::*;
        let on = |a: (i32, i32, i32, i32)| (a.0..a.0 + a.2).contains(&x) && (a.1..a.1 + a.3).contains(&y);
        // the old coop and barn stand there from the start; only the doors depend on their being mended
        self.plot_blocks(x, y)
            || self.cellar && on(CELLAR_PLOT) && y == CELLAR_PLOT.1
            || on(COOP_PLOT) && !(self.coop > 0 && (x, y) == COOP_DOOR)
            || on(BARN_PLOT) && !(self.barn > 0 && at_barn_door(x, y))
    }

    /// First-day scatter of trees, stones, weeds and grass.
    pub fn populate(&mut self) {
        self.scatter(&[MapId::Farm, MapId::Forest, MapId::Town, MapId::Mountain, MapId::Hush, MapId::Fen, MapId::Hill]);
        // where Barnaby is waiting on the first morning
        if let Some(o) = self.objs.get_mut(&MapId::Farm) {
            o.retain(|p, _| !((36..=51).contains(&p.0) && (22..=25).contains(&p.1)))
        }
        let mut c: Vec<Option<Stack>> = vec![None; 36];
        c[0] = Some(Stack::new(it("wood"), 20));
        c[1] = Some(Stack::new(it("cabbage_seeds"), 2));
        c[2] = Some(Stack::new(it("torch"), 4));
        self.put(MapId::FarmHouse, 13, 8, Obj::Chest(c));
        for _ in 0..3 {
            self.spawn_forage()
        }
    }

    /// Trees, stones, weeds and grass over the wild parts of these areas.
    pub fn scatter(&mut self, areas: &[MapId]) {
        let mut r = Rng::mix(&[self.seed, 1]);
        for (id, tree, rock, weed, twig, grass, big) in [
            (MapId::Farm, 0.055, 0.05, 0.09, 0.04, 0.05, 0.004),
            (MapId::Forest, 0.10, 0.008, 0.03, 0.02, 0.05, 0.012),
            (MapId::Hush, 0.05, 0.004, 0.01, 0.01, 0.04, 0.0),
            (MapId::Fen, 0.05, 0.0, 0.02, 0.02, 0.06, 0.0),
            (MapId::Town, 0.035, 0.0, 0.01, 0.006, 0.03, 0.0),
            (MapId::Mountain, 0.05, 0.05, 0.01, 0.01, 0.02, 0.0),
            (MapId::Hill, 0.06, 0.02, 0.01, 0.01, 0.05, 0.0),
        ] {
            if !areas.contains(&id) {
                continue;
            }
            let map = static_map(id);
            for y in 0..map.h {
                for x in 0..map.w {
                    if !map.is_wild(x, y) {
                        continue;
                    }
                    let g = map.at(x, y);
                    let mut f = r.f();
                    // a first plot by the lane, with nothing heavier on it than weeds
                    if id == MapId::Farm && FIRST_PLOT.0.contains(&x) && FIRST_PLOT.1.contains(&y) {
                        f = 0.105 + f * 0.6
                    }
                    let grassy = matches!(g, G::Grass | G::Meadow) && (id != MapId::Town || map.verdant(x, y));
                    let mut lim = 0.0;
                    let mut hit = |p: f32| {
                        lim += p;
                        f < lim
                    };
                    let near_tree =
                        (-1..=1).any(|a| (-1..=1).any(|b| matches!(self.obj(id, x + a, y + b), Some(Obj::Tree { .. }))));
                    // the fen has few places to stand, so nothing grows up in front of what there is to see there
                    let hides = id == MapId::Fen
                        && map.props.iter().any(|p| p.solid && (1..6).contains(&(y - p.y)) && (-2..p.w + 2).contains(&(x - p.x)));
                    let o = if grassy && !near_tree && map.verdant(x, y) && !hides && hit(tree) {
                        let roll = r.below(5) as u32;
                        let kind = wild_tree(map, x, y, roll);
                        Obj::Tree { kind, stage: if r.chance(0.85) { 4 } else { r.range(1, 3) as u8 }, hp: 14, fruit: 0, age: 0 }
                    } else if hit(rock) || g == G::Rock && r.chance(0.12) {
                        Obj::Rock { kind: if id == MapId::Farm && r.chance(0.03) { 9 } else { 0 }, hp: 2 }
                    } else if grassy && hit(weed) {
                        Obj::Weed(r.below(3) as u8)
                    } else if grassy && hit(twig) {
                        Obj::Twig
                    } else if grassy && hit(grass) {
                        Obj::Grass(r.below(3) as u8)
                    } else if grassy && hit(big) {
                        Obj::BigStump { hp: 16 }
                    } else {
                        continue;
                    };
                    let o = if let Obj::Rock { kind: 9, .. } = o { Obj::Rock { kind: 9, hp: 12 } } else { o };
                    if !map.reading(x, y) {
                        self.put(id, x, y, o)
                    }
                }
            }
        }
    }
    /// Stones that had settled in front of a notice board, in towns from before anybody noticed.
    pub(crate) fn clear_boards(&mut self) {
        for (id, o) in self.objs.iter_mut().filter(|o| o.0.outdoor()) {
            o.retain(|p, o| o.placed() || !static_map(*id).reading(p.0, p.1))
        }
    }

    /// The drain in the bank was behind a willow, for some.
    pub(crate) fn clear_drain(&mut self) {
        let map = static_map(MapId::Fen);
        if let Some(o) = self.objs.get_mut(&MapId::Fen) {
            o.retain(|p, _| !map.is_solid(p.0, p.1))
        }
    }

    /// What had grown where there's a road now.
    pub(crate) fn clear_ways(&mut self) {
        let map = static_map(MapId::Forest);
        if let Some(o) = self.objs.get_mut(&MapId::Forest) {
            o.retain(|p, o| o.placed() || map.at(p.0, p.1) != G::Dirt && !map.is_solid(p.0, p.1))
        }
        // nobody is left standing on the far side of a hurdle that hasn't been untied
        let (hx, hy) = fen::HURDLE;
        let (x, y) = self.p.tile();
        if self.p.map == MapId::Forest && y >= hy - 1 && (hx - 5..hx + 8).contains(&x) {
            (self.p.x, self.p.y) = ((hx + 1) as f32 * TILE + 8.0, (hy - 2) as f32 * TILE + 12.0)
        }
    }

    /// Saves from before the town grew: clear what grew where streets and houses now are, move anything the
    /// player had set down there to open ground, and step them out of any wall.
    pub(crate) fn settle_into_new_maps(&mut self) {
        let map = static_map(MapId::Town);
        let old = self.objs.remove(&MapId::Town).unwrap_or_default();
        let kept: Vec<_> = old.into_iter().filter(|(_, o)| o.placed()).collect();
        self.scatter(&[MapId::Town]);
        for ((x, y), o) in kept {
            let free = |w: &World, x: i32, y: i32| {
                map.inside(x, y)
                    && !map.is_solid(x, y)
                    && matches!(map.at(x, y), G::Grass | G::Sand)
                    && map.spots.values().all(|s| (s.0 - x).abs() + (s.1 - y).abs() > 2)
                    && !w.obj(MapId::Town, x, y).is_some_and(Obj::placed)
            };
            let spot = nearest((x, y), 0..80, |x, y| free(self, x, y));
            let (x, y) = spot.unwrap_or((x, y));
            self.put(MapId::Town, x, y, o);
        }
        let farm = static_map(MapId::Farm);
        if let Some(o) = self.objs.get_mut(&MapId::Farm) {
            o.retain(|p, o| {
                farm.at(p.0, p.1) != G::Dirt
                    || self.lifted.contains(p)
                    || !matches!(
                        o,
                        Obj::Tree { kind: 0..=9, .. }
                            | Obj::Rock { .. }
                            | Obj::Weed(_)
                            | Obj::Twig
                            | Obj::Grass(_)
                            | Obj::Stump { .. }
                            | Obj::BigStump { .. }
                    )
            })
        }
        // older farms had open ground where the ruins of the coop and barn stand now
        for (lv, a) in [(self.coop, crate::player::COOP_PLOT), (self.barn, crate::player::BARN_PLOT)] {
            if lv > 0 {
                continue;
            }
            for (x, y) in (a.0..a.0 + a.2).flat_map(|x| (a.1..a.1 + a.3).map(move |y| (x, y))) {
                if let Some(c) = self.soil.remove(&(x, y)).and_then(|s| s.crop) {
                    self.give(Stack::new(c.def().seeds, 1));
                }
                let Some(o) = self.objs.get_mut(&MapId::Farm).and_then(|o| o.remove(&(x, y))) else { continue };
                if matches!(
                    o,
                    Obj::Tree { kind: 0..=9, .. }
                        | Obj::Rock { .. }
                        | Obj::Weed(_)
                        | Obj::Grass(_)
                        | Obj::Forage(_)
                        | Obj::Dig
                        | Obj::Twig
                        | Obj::Stump { .. }
                        | Obj::BigStump { .. }
                ) {
                    continue;
                }
                let free = |w: &World, x: i32, y: i32| {
                    farm.inside(x, y)
                        && farm.at(x, y) == G::Grass
                        && !w.tile_blocked(MapId::Farm, x, y, false)
                        && w.obj(MapId::Farm, x, y).is_none()
                        && !w.soil.contains_key(&(x, y))
                };
                let to = nearest((x, y), 0..60, |x, y| free(self, x, y));
                if let Some((x, y)) = to {
                    self.put(MapId::Farm, x, y, o)
                }
            }
        }
        if self.p.map == MapId::Town {
            (self.p.x, self.p.y) = (58.0 * TILE + 8.0, 45.0 * TILE + 12.0)
        }
    }

    /// Saves from before the terrace went up on the square: nothing of the player's, nor the player, is left inside a
    /// house, in the new pond or on a doorstep, and nothing grows through the new paving.
    pub(crate) fn settle_square(&mut self) {
        let id = MapId::Town;
        let map = static_map(id);
        let wall = |x: i32, y: i32| map.is_solid(x, y) || map.at(x, y) == G::Water;
        let door = |x: i32, y: i32| map.warps.iter().any(|w| (w.x - x).abs() <= 1 && (0..=2).contains(&(y - w.y)));
        let mut stuck: Vec<_> = self
            .objs
            .get(&id)
            .into_iter()
            .flatten()
            .filter(|(p, o)| wall(p.0, p.1) || door(p.0, p.1) || !o.placed() && map.at(p.0, p.1) == G::Cobble)
            .map(|(p, _)| *p)
            .collect();
        stuck.sort();
        for (x, y) in stuck {
            let Some(o) = self.objs.get_mut(&id).and_then(|o| o.remove(&(x, y))) else { continue };
            if !o.placed() {
                continue;
            }
            let to = nearest((x, y), 1..60, |x, y| {
                matches!(map.at(x, y), G::Grass | G::Sand)
                    && !map.is_solid(x, y)
                    && self.obj(id, x, y).is_none()
                    && map.spots.values().all(|s| (s.0 - x).abs() + (s.1 - y).abs() > 1)
            });
            if let Some((x, y)) = to {
                self.put(id, x, y, o)
            }
        }
        let (x, y) = ((self.p.x / TILE) as i32, (self.p.y / TILE) as i32);
        if self.p.map == id && wall(x, y) {
            let to = nearest((x, y), 1..60, |x, y| map.at(x, y) == G::Cobble && !self.tile_blocked(id, x, y, false));
            if let Some((x, y)) = to {
                (self.p.x, self.p.y) = (x as f32 * TILE + 8.0, y as f32 * TILE + 12.0)
            }
        }
    }

    /// Saves from before the shops were laid out afresh and the beach grew its islets: whatever was put down in them
    /// moves to the nearest open floor, clear of the doors, and nobody wakes up inside a wall.
    pub(crate) fn settle_rooms(&mut self) {
        let rooms = |id: &MapId| !(id.outdoor() && *id != MapId::Beach || matches!(id, MapId::Void | MapId::FarmHouse));
        self.settle(STATIC_MAPS.into_iter().filter(rooms))
    }
    /// The same for the country round about, when the roads and the river have moved.
    pub(crate) fn settle_wilds(&mut self, maps: &[MapId]) {
        for &id in maps.iter().filter(|m| **m != MapId::Beach) {
            let map = static_map(id);
            if let Some(o) = self.objs.get_mut(&id) {
                o.retain(|p, o| o.placed() || map.wild[(p.1 * map.w + p.0) as usize])
            }
        }
        self.settle(maps.iter().copied())
    }
    /// Trees that had come up in the edge of a rock or a beach are gone; whoever planted one keeps it.
    pub(crate) fn settle_trees(&mut self) {
        for id in [MapId::Town, MapId::Forest, MapId::Mountain] {
            let map = static_map(id);
            if let Some(o) = self.objs.get_mut(&id) {
                o.retain(|p, o| !matches!(o, Obj::Tree { kind: 0..=9, .. }) || map.verdant(p.0, p.1))
            }
        }
    }
    /// Moves whatever stands where a map no longer lets it, as when a new version has changed the map.
    fn settle(&mut self, maps: impl Iterator<Item = MapId>) {
        for id in maps {
            let map = static_map(id);
            let door = |x: i32, y: i32| map.warps.iter().any(|w| (w.x - x).abs() <= 1 && (w.y - y).abs() <= 2);
            let bad = |x: i32, y: i32| !map.inside(x, y) || map.is_solid(x, y) || map.at(x, y) == G::Water || door(x, y);
            // a passage has something on both sides of it, and must stay one
            let tight = |x: i32, y: i32| {
                map.is_solid(x - 1, y) && map.is_solid(x + 1, y) || map.is_solid(x, y - 1) && map.is_solid(x, y + 1)
            };
            let mut stuck: Vec<_> = self.objs.get(&id).into_iter().flatten().map(|(p, _)| *p).collect();
            stuck.retain(|p| bad(p.0, p.1) || !id.outdoor() && tight(p.0, p.1));
            stuck.sort();
            for (x, y) in stuck {
                let Some(o) = self.objs.get_mut(&id).and_then(|o| o.remove(&(x, y))) else { continue };
                if !o.placed() {
                    continue;
                }
                let to = nearest((x, y), 1..60, |x, y| {
                    !bad(x, y)
                        && !tight(x, y)
                        && self.obj(id, x, y).is_none()
                        && map.spots.values().all(|s| (s.0 - x).abs() + (s.1 - y).abs() > 1)
                });
                // a room full to the brim keeps it all the same, wherever it can still be reached
                let to = to.or_else(|| nearest((x, y), 1..60, |x, y| !bad(x, y) && self.obj(id, x, y).is_none()));
                let (x, y) = to.unwrap_or((x, y));
                self.put(id, x, y, o)
            }
            let (x, y) = ((self.p.x / TILE) as i32, (self.p.y / TILE) as i32);
            if self.p.map == id && (!map.inside(x, y) || map.is_solid(x, y)) {
                let (x, y) = if id.outdoor() { map.spots["sand"] } else { interior_entry(id) };
                (self.p.x, self.p.y) = (x as f32 * TILE + 8.0, y as f32 * TILE + 12.0)
            }
        }
    }

    /// Things the player has set down that now stand in a wall, a pond or a new piece of furniture move to the nearest
    /// open tile; plain growth there goes, and a crop comes back as its seed.
    pub(crate) fn settle_farm(&mut self) {
        for id in [MapId::Farm, MapId::FarmHouse] {
            let map = static_map(id);
            let cleared = self.cleared.clone();
            let bad = |x: i32, y: i32| {
                !map.inside(x, y)
                    || map.is_solid(x, y) && !(id == MapId::Farm && cleared.contains(&(x, y)))
                    || map.at(x, y) == G::Water
            };
            let mut stuck: Vec<_> = self.objs.get(&id).into_iter().flatten().map(|(p, _)| *p).filter(|p| bad(p.0, p.1)).collect();
            stuck.sort();
            for (x, y) in stuck {
                let Some(o) = self.objs.get_mut(&id).and_then(|o| o.remove(&(x, y))) else { continue };
                if !o.placed() {
                    continue;
                }
                let to = nearest((x, y), 1..60, |x, y| {
                    !bad(x, y) && self.obj(id, x, y).is_none() && !(id == MapId::Farm && self.soil.contains_key(&(x, y)))
                });
                if let Some((x, y)) = to {
                    self.put(id, x, y, o)
                }
            }
        }
        let farm = static_map(MapId::Farm);
        let mut lost: Vec<_> = self
            .soil
            .keys()
            .filter(|p| farm.is_solid(p.0, p.1) && !self.cleared.contains(p) || farm.at(p.0, p.1) == G::Water)
            .copied()
            .collect();
        lost.sort();
        for p in lost {
            if let Some(c) = self.soil.remove(&p).and_then(|s| s.crop) {
                self.give(Stack::new(c.def().seeds, 1))
            }
        }
        if self.p.map == MapId::FarmHouse {
            (self.p.x, self.p.y) = (8.5 * TILE, 5.8 * TILE)
        }
    }

    /// What stands in the farmhouse where a piece of furniture is now moves to the nearest open floor.
    pub(crate) fn settle_house(&mut self) {
        let id = MapId::FarmHouse;
        let map = self.map(id).clone();
        let bad = |x: i32, y: i32| !map.inside(x, y) || map.is_solid(x, y) || map.warps.iter().any(|w| w.x == x && w.y - y <= 1);
        let mut stuck: Vec<_> = self.objs.get(&id).into_iter().flatten().map(|(p, _)| *p).filter(|p| bad(p.0, p.1)).collect();
        stuck.sort();
        for p in stuck {
            let to = nearest(p, 1..60, |x, y| !bad(x, y) && self.obj(id, x, y).is_none());
            if let (Some(to), Some(o)) = (to, self.objs.get_mut(&id).and_then(|o| o.remove(&p))) {
                self.put(id, to.0, to.1, o)
            }
        }
        if self.p.map == id && bad(self.p.tile().0, self.p.tile().1) {
            let (x, y) = self.bedside();
            (self.p.x, self.p.y) = (x as f32 * TILE + 8.0, y as f32 * TILE + 13.0)
        }
    }

    /// A night's wild things. Each place gets a few, until it holds as many as it may.
    pub(super) fn spawn_forage(&mut self) {
        let s = self.season();
        for (id, n, cap) in [
            (MapId::Forest, 6, 18),
            (MapId::Hush, 3, 9),
            (MapId::Fen, 4, 11),
            (MapId::Town, 3, 7),
            (MapId::Mountain, 3, 9),
            (MapId::Hill, 2, 6),
            (MapId::Beach, 3, 8),
            (MapId::Cove, 2, 6),
            (MapId::Farm, 1, 4),
        ] {
            let have =
                self.objs.get(&id).map(|o| o.values().filter(|v| matches!(v, Obj::Forage(_) | Obj::Dig)).count()).unwrap_or(0);
            if have >= cap {
                continue;
            }
            let map = static_map(id);
            for _ in 0..n {
                for _ in 0..40 {
                    let (x, y) = (self.rng.below(map.w as usize) as i32, self.rng.below(map.h as usize) as i32);
                    if !map.is_wild(x, y) || self.obj(id, x, y).is_some() || self.soil.contains_key(&(x, y)) && id == MapId::Farm
                    {
                        continue;
                    }
                    // plants want soil, all round
                    if !matches!(id, MapId::Beach | MapId::Cove) && !map.verdant(x, y) {
                        continue;
                    }
                    let o = if self.rng.chance(if id == MapId::Fen { 0.3 } else { 0.18 }) {
                        Obj::Dig
                    } else if matches!(id, MapId::Beach | MapId::Cove) {
                        Obj::Forage(it(self.rng.pick(&SHORE)))
                    } else if id == MapId::Fen {
                        Obj::Forage(it(self.rng.pick(&FEN[s])))
                    } else {
                        Obj::Forage(it(self.rng.pick(FORAGE[s])))
                    };
                    self.put(id, x, y, o);
                    break;
                }
            }
        }
    }
}

/// Pines and spruces: green all winter, and they drop cones.
pub fn evergreen(kind: u8) -> bool {
    matches!(kind, 1 | 6)
}

/// What grows wild at a spot. Trees of a kind stand together, willows keep to the water and conifers to the heights.
pub fn wild_tree(map: &Map, x: i32, y: i32, roll: u32) -> u8 {
    let h = |a: i32, b: i32, s: u32| crate::rng::hash2(a, b, s);
    let wet = (-3..=3).any(|b| (-3..=3).any(|a| map.at(x + a, y + b) == G::Water));
    if wet && h(x, y, 311) % 5 < 3 {
        return 4;
    }
    if map.id == MapId::Fen {
        return [4, 2, 2, 4][h(x / 6, y / 6, 312) as usize % 4];
    }
    if map.id == MapId::Mountain {
        return [1, 6, 1, 6, 5][(h(x / 7, y / 7, 312) as usize + (h(x, y, 313) % 4 == 0) as usize) % 5];
    }
    let stand = [0, 3, 8, 2, 7, 1, 9, 5, 6, 0, 2][h(x / 9, y / 8, 314) as usize % 11];
    if h(x, y, 315) % 5 < 2 {
        stand
    } else {
        [0, 2, 3, 1, 7, 8, 5, 6, 0, 3][(roll + h(x, y, 316)) as usize % 10]
    }
}

/// The clearest ground on the farm on the first morning.
pub const FIRST_PLOT: (std::ops::RangeInclusive<i32>, std::ops::RangeInclusive<i32>) = (42..=57, 30..=39);
