//! Rooms, read from the floor plans in `data/interiors.txt`.
use super::*;

pub(super) fn interior_def(id: MapId) -> &'static InteriorDef {
    plan(id.key())
}
fn plan(key: &str) -> &'static InteriorDef {
    DATA.interiors.iter().find(|i| i.id == key).unwrap_or_else(|| panic!("no interior {key}"))
}

/// The way out of a room, in its plan.
pub(super) fn interior_door(id: MapId) -> (i32, i32) {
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
    if id == Cellar {
        let (x, y) = crate::player::CELLAR_STEPS;
        return (x, y + 1);
    }
    let (x, y) = interior_door(id);
    (x, y - 1)
}

/// The farmhouse with nothing in it but what's built in, as it is after this many of Bram's extensions.
pub fn farmhouse_shell(level: u8) -> Map {
    interior_from(FarmHouse, plan(["farmhouse", "farmhouse_1", "farmhouse_2"][level.min(2) as usize]))
}

pub(super) fn interior(id: MapId) -> Map {
    interior_from(id, interior_def(id))
}

/// The greenhouse: four beds round a pool, and pots wherever there's a wall to stand them against.
fn fit_glass(m: &mut Map) {
    for (x0, y0) in [(4, 6), (19, 6), (4, 12), (19, 12)] {
        for (x, y) in (x0..x0 + 9).flat_map(|x| (y0..y0 + 4).map(move |y| (x, y))) {
            m.set(x, y, G::Dirt)
        }
    }
    m.prop("lilypool", 14, 10, 4, 2, true);
    for (i, x) in [4, 10, 19, 25].into_iter().enumerate() {
        m.prop("potstand", x, 4, 3, 1, true).var = i as u32
    }
    for x in [7, 22] {
        m.prop("pottingbench", x, 4, 2, 1, true);
    }
    for (i, (x, y)) in [(2, 4), (29, 4), (13, 6), (18, 6), (13, 15), (18, 15), (2, 16), (29, 16)].into_iter().enumerate() {
        m.prop("lemontree", x, y, 1, 1, true).var = i as u32
    }
    for (i, x) in [3, 13, 15, 16, 18, 28].into_iter().enumerate() {
        m.prop("hangbasket", x, 3, 1, 1, false).var = i as u32
    }
}

/// The museum's cases, one to each set. `var` is which.
fn fit_museum(m: &mut Map) {
    for (k, s) in crate::museum::SETS.iter().enumerate() {
        m.prop("exhibit", s.at.0, s.at.1, crate::museum::CASE, 1, true).var = k as u32
    }
}

/// Turns a plan into a map: floors and walls first, then the furniture each letter stands for.
fn interior_from(id: MapId, d: &InteriorDef) -> Map {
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
    if id == Greenhouse {
        fit_glass(&mut m)
    }
    if id == Museum {
        fit_museum(&mut m)
    }
    m
}
