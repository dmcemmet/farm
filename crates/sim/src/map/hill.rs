//! Ladder Hill: the slope north of the farm, cut into terraces, with a flight of steps straight up the middle of it. The
//! lane from the farm to the ridge runs along the foot.
use super::*;

/// Where each row of vines starts and how long it is, in the order that they're put right: from the lane upwards.
pub const ROWS: [(i32, i32, i32); 11] = [
    (34, 39, 15),
    (34, 43, 15),
    (33, 33, 18),
    (8, 33, 18),
    (33, 27, 17),
    (9, 27, 17),
    (33, 21, 15),
    (11, 21, 15),
    (33, 15, 13),
    (13, 15, 13),
    (39, 8, 9),
];
/// The foot of each terrace wall, and how far it runs to the left and to the right.
const WALLS: [(i32, i32, i32); 5] = [(10, 9, 49), (17, 7, 51), (23, 5, 53), (29, 3, 54), (35, 2, 55)];
/// The steps.
const LADDER: i32 = 28;
/// Where the goat likes to be, hour by hour.
pub const GOAT: [(i32, i32); 7] = [(31, 12), (24, 36), (45, 19), (20, 25), (36, 30), (22, 44), (27, 6)];

/// Ladder Hill: terraces one above another, with the steps up the middle.
pub(super) fn hill() -> Map {
    let mut m = Map::blank(Hill, 58, 54, G::Grass);
    m.path(&[(41, 53), (41, 46), (57, 46)], 3, G::Dirt);
    m.path(&[(41, 46), (14, 46), (14, 43)], 2, G::Dirt);
    // as wide as the steps and dead in line with them; between one flight and the next it may lean a little
    m.rect(LADDER, 7, 3, 40, G::Dirt);
    for (i, y) in [13, 20, 26, 32, 39].into_iter().enumerate() {
        m.rect(LADDER + [0, 2][i % 2], y, 1, 1, G::Grass);
    }
    m.path(&[(29, 7), (23, 7)], 2, G::Dirt);
    for (i, (y, a, b)) in WALLS.into_iter().enumerate() {
        for (x0, x1) in [(a, LADDER), (LADDER + 3, b)] {
            let mut x = x0;
            let mut k = i as i32;
            while x < x1 {
                // pieces of different lengths, so that no two stretches are the same
                let w = [7, 5, 8, 6][k as usize % 4].min(x1 - x);
                let w = if x1 - x - w < 3 { x1 - x } else { w };
                m.prop("terrace", x, y, w, 1, true).var = w as u32;
                x += w;
                k += 1
            }
        }
        m.prop("ladder", LADDER, y, 3, 1, false);
        m.rect(LADDER, y, 3, 1, G::Dirt);
    }
    for (i, (x, y, w)) in ROWS.into_iter().enumerate() {
        m.prop("vines", x, y, w, 1, true).var = i as u32;
        m.spot(&format!("row{}", i + 1), x + w / 2, y + 1);
    }
    m.building("presshouse", 8, 38, 10, 5, 6, PressHouse);
    m.prop("oldvine", 32, 7, 4, 1, true);
    m.prop("stonehut", 20, 4, 3, 2, true);
    m.prop("bench", 25, 5, 2, 1, true);
    m.prop("well", 21, 40, 2, 2, true);
    m.prop("sign", 44, 44, 1, 1, true);
    for (k, x, y, w) in [("barrels", 6, 43, 1), ("crates", 18, 43, 2), ("woodpile", 4, 41, 2)] {
        m.dress(k, x, y, w, 1, true);
    }
    m.exit(40..=42, 53..=53, Farm, 12, 1);
    m.exit(57..=57, 45..=47, Mountain, 1, 36);
    m.border("bigtree", "bush", 2);
    for (n, x, y) in [
        ("lane", 43, 46),
        ("press", 16, 44),
        ("yard", 22, 43),
        ("ladder", 29, 37),
        ("middle", 29, 25),
        ("top", 26, 7),
        ("oldvine", 34, 9),
        ("hut", 21, 7),
        ("well", 23, 42),
        ("table_a", 24, 44),
        ("table_b", 27, 44),
    ] {
        m.spot(n, x, y)
    }
    m.landscape(
        471,
        12,
        &[("wildflowers", 1, false, 16), ("tallgrass", 1, false, 12), ("fern", 1, false, 4), ("rocks", 1, true, 4)],
    );
    m.mark_wild(2, 2, 54, 50);
    // the terraces are kept for the vines
    for (y, a, b) in WALLS {
        for j in y - 1..y + 6 {
            for i in a..b {
                let k = (j.min(m.h - 1) * m.w + i) as usize;
                m.wild[k] = false
            }
        }
    }
    for (x, y, w) in ROWS {
        for (i, j) in (x - 2..x + w + 2).flat_map(|i| (y - 2..y + 4).map(move |j| (i, j))) {
            let k = (j * m.w + i) as usize;
            m.wild[k] = false
        }
    }
    m.sound(1, &[]);
    m.clear_spots();
    m
}
