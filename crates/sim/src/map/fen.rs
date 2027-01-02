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
    ((48, 36), (49, 34)),
    ((40, 37), (42, 34)),
    ((32, 29), (37, 30)),
];
/// Hobb's bell, at the end of the boards.
pub const BELL: (i32, i32) = (36, 21);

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
    m.prop("fenbell", BELL.0, BELL.1, 2, 1, true);
    m.prop("steeple", 45, 22, 3, 2, true);
    for (k, ((x, y), (px, py))) in HOUSES.into_iter().enumerate() {
        m.prop("sunkroof", x, y, 4, 2, true).var = k as u32;
        m.prop("namepost", px, py, 1, 1, true).var = k as u32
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
