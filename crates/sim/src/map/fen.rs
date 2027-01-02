//! Reedmere: a fen of black water between islands, a boardwalk, and a village of nine houses with only the roofs showing.
//! In winter it all freezes, and what the water kept apart can be walked to.
use super::*;

/// Across the way down from the Whisperwood, three tiles wide.
pub const HURDLE: (i32, i32) = (58, 46);
/// Where each of the nine houses stood: its roof, and the post with its name.
pub const HOUSES: [((i32, i32), (i32, i32)); 9] = [
    ((40, 17), (39, 20)),
    ((41, 9), (42, 12)),
    ((48, 9), (49, 12)),
    ((56, 15), (55, 18)),
    ((57, 22), (55, 24)),
    ((56, 29), (55, 30)),
    ((48, 38), (49, 34)),
    ((40, 39), (42, 34)),
    ((32, 29), (37, 30)),
];
/// The brick arch where the drains come out, in the bank under the wood.
pub const CULVERT: (i32, i32) = (21, 3);
/// Where somebody lives again, once there's a roof on.
pub const LIVED: [(usize, MapId); 2] = [(0, BlueDoor), (1, Withys)];
/// The hatch in the Oakes' kitchen wall.
pub const HATCH: usize = 2;
/// Hobb's bell, at the end of the boards.
pub const BELL: (i32, i32) = (36, 21);

/// From each door to the boards, as rectangles of path: x, y, x, y.
const LANES: [&[(i32, i32, i32, i32)]; 9] = [
    &[(40, 19, 42, 19)],
    &[(42, 11, 43, 11), (43, 12, 44, 12)],
    &[(49, 11, 50, 11), (50, 12, 51, 12)],
    &[(56, 17, 58, 17)],
    &[(56, 24, 59, 24)],
    &[(56, 31, 58, 31)],
    &[(49, 40, 53, 40), (53, 35, 53, 40)],
    &[(41, 41, 45, 41), (45, 35, 45, 41)],
    &[(33, 31, 37, 31)],
];
type Piece = (&'static str, i32, i32, i32, bool);
/// What stands about in front of each house once there's somebody in it.
const YARDS: [&[Piece]; 9] = [
    &[("eeltrap", 44, 18, 1, true), ("flowerbed", 43, 20, 2, false)],
    &[("flowerbed", 40, 11, 2, false), ("laundry", 45, 10, 3, true)],
    &[("vegbed", 52, 9, 3, false), ("barrels", 47, 11, 1, true)],
    &[("laundry", 57, 19, 3, true), ("flowerbed", 59, 17, 2, false)],
    &[("planter", 61, 23, 1, true), ("flowerbed", 57, 25, 3, false)],
    &[("flowerbed", 59, 31, 2, false), ("birdbath", 60, 28, 1, true)],
    &[("flowerbed", 47, 41, 2, false), ("flowerbed", 50, 41, 2, false), ("hydrangea", 47, 38, 1, true)],
    &[("woodpile", 38, 41, 2, true), ("vegbed", 42, 43, 3, false)],
    &[("flowerbed", 31, 32, 2, false), ("flowerbed", 34, 32, 2, false)],
];
/// And what's for everybody.
const GREEN: [Piece; 7] = [
    ("bench", 48, 17, 2, false),
    ("bench", 42, 25, 2, false),
    ("oaktree", 51, 25, 1, true),
    ("birchtree", 52, 18, 1, true),
    ("flowerbed", 49, 21, 1, false),
    ("flowerbed", 48, 25, 2, false),
    ("vegbed", 46, 36, 3, false),
];
/// On grass, out of everybody's way, or not at all.
fn plant(m: &mut Map, kind: &str, x: i32, y: i32, w: i32, solid: bool) {
    let free = |x: i32, y: i32| {
        m.at(x, y) == G::Grass
            && !m.is_solid(x, y)
            && !m.props.iter().any(|p| (p.x..p.x + p.w).contains(&x) && p.y == y && !p.soft())
    };
    if (x..x + w).all(|x| free(x, y)) && !m.spots.values().any(|s| s.1 == y && (x..x + w).contains(&s.0)) {
        m.props.retain(|p| !(p.soft() && p.y == y && (x..x + w).contains(&p.x)));
        m.prop(kind, x, y, w, 1, solid);
    }
}

/// A walk two planks wide, which turns into a path as soon as there's ground to put your feet on.
fn boards(m: &mut Map, pts: &[(i32, i32)]) {
    for p in pts.windows(2) {
        let n = (p[1].0 - p[0].0).abs().max((p[1].1 - p[0].1).abs()).max(1);
        for i in 0..=n {
            let (x, y) = (p[0].0 + (p[1].0 - p[0].0) * i / n, p[0].1 + (p[1].1 - p[0].1) * i / n);
            for (x, y) in [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] {
                match m.at(x, y) {
                    G::Water => m.set(x, y, G::Plank),
                    G::Grass => m.set(x, y, G::Dirt),
                    _ => {}
                }
            }
        }
    }
}

/// The fen as it is before the water drops. `low_fen` is what comes after.
pub(super) fn fen() -> Map {
    let mut m = Map::blank(Fen, 66, 50, G::Water);
    // what stands out of the water: the landing under the wood, the Sallows' ground, and the peat diggings
    m.blob(15, 3, 11, 5, G::Grass);
    m.rect(0, 0, 30, 2, G::Grass);
    m.blob(15, 23, 11, 6, G::Grass);
    m.blob(15, 41, 12, 6, G::Grass);
    m.blob(22, 38, 6, 3, G::Grass);
    // and what can only be got to over the ice
    for (x, y, rx, ry) in [(33, 5, 4, 3), (61, 6, 5, 4), (59, 42, 6, 4), (34, 44, 4, 3), (2, 32, 4, 3)] {
        m.blob(x, y, rx, ry, G::Grass)
    }
    m.path(&[(15, 0), (15, 7)], 3, G::Dirt);
    boards(&mut m, &[(15, 28), (15, 38)]);
    boards(&mut m, &[(15, 7), (15, 19)]);
    m.path(&[(15, 18), (15, 28)], 2, G::Dirt);
    // the Sallows have a deck to work on, and a stage to tie a punt to
    m.rect(5, 21, 9, 3, G::Plank);
    m.rect(2, 22, 3, 2, G::Plank);
    boards(&mut m, &[(15, 23), (36, 23)]);
    // the village went all the way round its own green, and so do the boards
    m.rect(36, 21, 4, 5, G::Plank);
    for p in
        [&[(38, 23), (38, 13)][..], &[(38, 13), (54, 13)], &[(54, 13), (54, 33)], &[(54, 33), (38, 33)], &[(38, 33), (38, 23)]]
    {
        boards(&mut m, p)
    }
    m.building("stilthouse", 6, 17, 7, 4, 3, Stilts);
    m.prop("culvert", CULVERT.0, CULVERT.1, 3, 2, true);
    m.prop("fenbell", BELL.0, BELL.1, 2, 1, true);
    m.prop("steeple", 45, 22, 3, 2, true);
    for (k, ((x, y), (px, py))) in HOUSES.into_iter().enumerate() {
        m.prop("sunkroof", x, y, 4, 2, true).var = k as u32;
        m.prop("namepost", px, py, 1, 1, true).var = k as u32
    }
    for (k, to) in LIVED {
        let ((x, y), _) = HOUSES[k];
        let (tx, ty) = interior_entry(to);
        for x in [x + 1, x + 2] {
            m.warps.push(Warp { x, y: y + 1, to, tx, ty })
        }
        m.spot(&format!("door_{}", to.key()), x + 1, y + 2)
    }
    m.prop("punt", 2, 24, 3, 1, true);
    m.prop("eeltrap", 12, 22, 1, 1, true);
    m.prop("eeltrap", 5, 22, 1, 1, true).var = 1;
    m.prop("reedstack", 20, 20, 2, 1, true);
    for (x, y) in [(10, 39), (18, 43), (12, 44)] {
        m.prop("peatstack", x, y, 2, 1, true);
    }
    for (x, y) in [(13, 40), (20, 39)] {
        m.prop("peatcut", x, y, 3, 2, true);
    }
    for (x, y) in [(23, 3), (6, 4), (22, 26), (24, 41), (6, 42), (62, 5), (57, 43), (33, 4)] {
        m.prop("deadtree", x, y, 1, 1, true);
    }
    for i in 0..26 {
        let (x, y) = (2 + (hash2(i, 1, 61) % 62) as i32, 8 + (hash2(i, 2, 61) % 40) as i32);
        if (-1..=1).all(|d| m.at(x + d, y) == G::Water && !m.is_solid(x + d, y)) {
            m.prop("lilypad", x, y, 1, 1, false);
        }
    }
    // reeds grow along every bank, and a little way out, but never over the boards
    for y in 1..m.h - 1 {
        for x in 1..m.w - 1 {
            let round = |g: fn(G) -> bool, n: i32| (-n..=n).any(|a| (-n..=n).any(|b| g(m.at(x + a, y + b))));
            let clump = hash2(x / 3, y / 2, 62) % 3 != 0;
            let bank = round(|g| matches!(g, G::Grass), 1) && !round(|g| matches!(g, G::Plank | G::Dirt), 1);
            if m.at(x, y) == G::Water && !m.is_solid(x, y) && bank && clump && hash2(x, y, 63) % 4 != 0 {
                m.prop("bulrush", x, y, 1, 1, false);
            }
        }
    }
    m.exit(14..=16, 0..=0, Forest, 58, 53);
    m.spot("landing", 15, 5);
    m.spot("deck", 10, 22);
    m.spot("stage", 4, 23);
    m.spot("bell", 37, 23);
    m.spot("green", 38, 25);
    m.spot("roofs", 54, 21);
    m.spot("peat", 16, 41);
    m.spot("north", 45, 14);
    m.spot("south", 46, 33);
    m.spot("corner", 52, 13);
    m.spot("reeds", 19, 23);
    m.landscape(
        911,
        6,
        &[
            ("bush", 1, true, 2),
            ("log", 2, true, 2),
            ("fern", 1, false, 10),
            ("tallgrass", 1, false, 26),
            ("wildflowers", 1, false, 6),
            ("shrooms", 1, false, 4),
        ],
    );
    m.mark_wild(2, 2, 62, 46);
    m.sound(1, &[]);
    m.clear_spots();
    m
}

/// The same place on the morning after: a yard less water, and everything that was standing in it.
pub(super) fn low() -> Map {
    let mut m = fen();
    m.root_trees();
    m.style = "low".into();
    let keep: Vec<G> = m.g.clone();
    let was = |x: i32, y: i32| keep.get((y * m.w + x) as usize).copied().unwrap_or(G::Water);
    let mut mud = vec![];
    for y in 1..m.h - 1 {
        for x in 1..m.w - 1 {
            if was(x, y) != G::Water {
                continue;
            }
            // the green and the gardens round it, a beck through the middle of them, and a rim to every bank
            let wob = (hash2(x / 3, y / 3, 64) % 100) as f32 / 100.0 * 0.16;
            let far = ((x as f32 - 48.5) / 15.0).powi(2) + ((y as f32 - 25.0) / 19.0).powi(2);
            let beck = {
                // it goes round the Teals' by the south, and never under anybody's floor
                let at = 30.0 + ((x as f32) * 0.35).sin() * 1.4 + (x as f32 - 48.0).max(0.0) * 0.5;
                (y as f32 - at).abs() < 1.1 && x > 41
            };
            let pond = ((x as f32 - 43.5) / 2.6).powi(2) + ((y as f32 - 29.5) / 2.0).powi(2) < 1.0;
            let bank = (-1..=1).any(|a| (-1..=1).any(|b| was(x + a, y + b) == G::Grass));
            let yard = HOUSES.iter().any(|((a, b), _)| (a - 2..a + 6).contains(&x) && (b - 1..b + 5).contains(&y));
            if far + wob < 1.0 && !beck && !pond || bank || yard {
                mud.push((x, y))
            }
        }
    }
    for (x, y) in mud {
        m.set(x, y, G::Sand)
    }
    // what used to be too deep to wade is a front garden now
    m.sound(1, &[]);
    let dry = |m: &Map, x: i32, y: i32| m.at(x, y) == G::Sand;
    let gone: Vec<(i32, i32)> = m.props.iter().filter(|p| p.kind == "lilypad" && dry(&m, p.x, p.y)).map(|p| (p.x, p.y)).collect();
    m.props.retain(|p| p.kind != "lilypad" || !gone.contains(&(p.x, p.y)));
    for p in &mut m.props {
        match p.kind.as_str() {
            "sunkroof" => p.kind = "mudhouse".into(),
            "steeple" => p.kind = "mudchapel".into(),
            _ => {}
        }
    }
    for (k, x, y, w, solid) in [
        ("mudpump", 50, 20, 1, true),
        ("mudfence", 44, 19, 2, true),
        ("mudfence", 52, 11, 2, true),
        ("mudfence", 59, 26, 2, true),
        ("mudfence", 45, 35, 2, true),
        ("mudfence", 36, 32, 2, true),
        ("mudcart", 50, 26, 2, true),
        ("weedheap", 46, 15, 1, false),
        ("weedheap", 42, 27, 1, false),
        ("weedheap", 51, 31, 1, false),
        ("weedheap", 58, 20, 1, false),
        ("weedheap", 47, 27, 1, false),
        ("weedheap", 52, 16, 1, false),
    ] {
        if (x..x + w).all(|x| dry(&m, x, y) && !m.is_solid(x, y)) {
            m.prop(k, x, y, w, 1, solid);
        }
    }
    m
}

/// And with so much of it put back: see `World::reed_step`.
pub(super) fn mended(step: u8) -> Map {
    use crate::reed::DOES;
    let mut m = low();
    let (done, busy) = ((step / 2) as usize, step % 2 == 1);
    if done == 0 {
        return m;
    }
    // the mud turns into a green, except where the beck still comes and goes
    let old = m.g.clone();
    let wet = |x: i32, y: i32| {
        (-1..=1).any(|a| (-1..=1).any(|b| old.get(((y + b) * m.w + x + a) as usize).is_some_and(|g| *g == G::Water)))
    };
    let green: Vec<(i32, i32)> = (1..m.h - 1)
        .flat_map(|y| (1..m.w - 1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let yard = HOUSES.iter().any(|((a, b), _)| (a - 1..a + 5).contains(&x) && (b - 1..b + 4).contains(&y));
            m.at(x, y) == G::Sand && (x > 30 && !wet(x, y) || yard)
        })
        .collect();
    for (x, y) in green {
        m.set(x, y, G::Grass)
    }
    let (w, solid) = (m.w, &mut m.solid);
    m.props.retain(|p| {
        let gone = matches!(p.kind.as_str(), "weedheap" | "mudcart");
        if gone && p.solid {
            (p.x..p.x + p.w).for_each(|x| solid[(p.y * w + x) as usize] = false)
        }
        !gone
    });
    let house = |p: &Prop| HOUSES.iter().position(|h| h.0 == (p.x, p.y));
    for p in &mut m.props {
        let job = match p.kind.as_str() {
            "mudhouse" => house(p).and_then(|k| DOES.iter().position(|d| d.contains(&k))),
            "mudchapel" => Some(3),
            "mudpump" | "mudfence" => {
                p.kind = p.kind.replace("mud", "reed");
                None
            }
            _ => None,
        };
        let Some(job) = job else { continue };
        if job < done {
            p.kind = p.kind.replace("mud", "reed")
        } else if job == done && busy {
            p.kind = p.kind.replace("mud", "raise")
        }
    }
    let home = |k: usize| DOES[..done].iter().any(|d| d.contains(&k));
    // a path to every door that opens, and whatever they've each put out in front of it
    for (k, tiles) in LANES.iter().enumerate().filter(|(k, _)| home(*k)) {
        for (x0, y0, x1, y1) in *tiles {
            for (x, y) in (*y0..=*y1).flat_map(|y| (*x0..=*x1).map(move |x| (x, y))) {
                if matches!(m.at(x, y), G::Grass | G::Sand) {
                    m.set(x, y, G::Dirt)
                }
            }
        }
        for &(kind, x, y, w, solid) in YARDS[k] {
            plant(&mut m, kind, x, y, w, solid)
        }
    }
    // the green itself: somewhere to sit, two trees to sit under, and the water's edge growing back
    for (kind, x, y, w, solid) in GREEN {
        plant(&mut m, kind, x, y, w, solid)
    }
    for y in 15..46 {
        for x in 31..m.w - 1 {
            let bank = (-1..=1).any(|a| m.at(x + a, y) == G::Sand || m.at(x, y + a) == G::Sand);
            let boards = (-1..=1).any(|a| (-1..=1).any(|b| matches!(m.at(x + a, y + b), G::Plank | G::Dirt)));
            if m.at(x, y) == G::Water && bank && !boards && !m.is_solid(x, y) && hash2(x / 2, y / 2, 65) % 5 < 2 {
                m.prop("bulrush", x, y, 1, 1, false)
            } else if m.at(x, y) == G::Water && hash2(x, y, 66) % 17 == 0 && !m.is_solid(x, y) {
                m.prop("lilypad", x, y, 1, 1, false)
            } else {
                continue;
            };
        }
    }
    let w = m.w;
    for (k, _) in LIVED {
        let (x, y) = HOUSES[k].0;
        if DOES[..done].iter().any(|d| d.contains(&k)) {
            for x in [x + 1, x + 2] {
                m.solid[((y + 1) * w + x) as usize] = false
            }
        }
    }
    m
}
