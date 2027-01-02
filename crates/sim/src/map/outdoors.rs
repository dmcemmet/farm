//! The hand-placed outdoor maps.
use super::*;

/// Wickfield Farm, with open ground on both sides of the lane.
pub(super) fn farm() -> Map {
    let mut m = Map::blank(Farm, 80, 56, G::Grass);
    // the ponds keep to the corners, so that the ground on both sides of the lane is one open field
    m.blob(9, 47, 6, 5, G::Water);
    m.blob(72, 49, 4, 3, G::Water);
    // a cart track to the town and one to the woods; the rest are footpaths. The player can lift any of them
    m.path(&[(40, 19), (40, 27)], 1, G::Dirt);
    m.path(&[(39, 27), (79, 27)], 2, G::Dirt);
    m.path(&[(39, 27), (39, 55)], 2, G::Dirt);
    // as wide as the gates where they leave
    for v in [[(76, 27), (79, 27)], [(39, 53), (39, 55)], [(13, 2), (13, 0)]] {
        m.path(&v, 3, G::Dirt)
    }
    m.path(&[(40, 22), (13, 22)], 1, G::Dirt);
    m.path(&[(13, 23), (13, 0)], 2, G::Dirt);
    m.path(&[(24, 22), (24, 15)], 1, G::Cobble);
    m.path(&[(57, 27), (57, 17)], 1, G::Dirt);
    m.path(&[(66, 27), (66, 17)], 1, G::Dirt);
    m.building("farmhouse", 36, 14, 9, 5, 4, FarmHouse);
    m.prop("vesper_shrine", 23, 12, 3, 2, true);
    m.prop("shipbin", 46, 18, 2, 1, true);
    m.prop("mailbox", 42, 21, 1, 1, true);
    m.prop("well", 32, 18, 2, 2, true);
    m.prop("flowerbed", 36, 19, 3, 1, false);
    m.prop("flowerbed", 42, 19, 3, 1, false);
    m.prop("sign", 76, 25, 1, 1, true);
    m.prop("sign", 36, 53, 1, 1, true);
    m.exit(79..=79, 26..=28, Town, 1, 42);
    m.exit(38..=40, 55..=55, Forest, 40, 1);
    m.exit(12..=14, 0..=0, Hill, 40, 52);
    m.border("bigtree", "bush", 2);
    m.spot("shrine", 24, 15);
    m.spot("porch", 40, 20);
    m.spot("gate", 74, 27);
    m.spot("mailbox", 43, 22);
    m.building_sites(crate::works::FARM.iter().filter(|s| s.map == Farm));
    for (k, x, y, w) in [
        ("woodpile", 46, 15, 2),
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
    m.sound(1, &[]);
    m.clear_spots();
    m
}

/// The harbour town: a grid of straight streets between the river and the sea. The square and its fountain sit in
/// the middle, the quay runs down the east side, and the Long Lantern stands by itself out on Lantern Head.
pub(super) fn town() -> Map {
    let mut m = Map::blank(Town, 120, 90, G::Grass);
    m.path(&[(41, 0), (37, 14), (36, 30), (36, 56), (33, 72), (34, 89)], 5, G::Water);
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
    // and the pavement in front of the terrace and the inn, which carries it on to the river
    m.rect(38, 39, 27, 3, G::Cobble);
    m.rect(53, 38, 11, 1, G::Cobble);
    // the playground, on sand
    m.rect(42, 51, 7, 5, G::Sand);
    m.rect(47, 49, 3, 2, G::Sand);
    // the rose garden
    m.rect(77, 53, 2, 8, G::Dirt);
    m.rect(72, 57, 12, 2, G::Dirt);
    m.rect(76, 56, 4, 4, G::Dirt);
    m.blob(106, 80, 8, 4, G::Cobble);
    for (x, y0, y1) in
        [(49, 18, 22), (63, 18, 22), (78, 18, 22), (90, 18, 22), (86, 39, 43), (47, 70, 74), (77, 70, 74), (98, 71, 74)]
    {
        m.path(&[(x, y0), (x, y1)], 2, G::Cobble)
    }
    // the flower shop, between the rose garden and the street
    m.path(&[(61, 62), (71, 62)], 2, G::Cobble);
    m.rect(59, 62, 3, 2, G::Cobble);
    // the duck pond, the doctor's herb garden and the bowls court
    m.blob(78, 35, 3, 2, G::Water);
    m.rect(65, 67, 1, 6, G::Dirt);
    m.rect(62, 69, 7, 1, G::Dirt);
    m.rect(84, 67, 4, 3, G::Sand);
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
    m.second_leaf(79, 17);
    m.building("gablehouse", 87, 14, 7, 4, 3, GableHouse);
    // the terrace: four houses wall to wall
    m.building("store", 38, 34, 4, 5, 1, Store);
    m.building("clinic", 42, 34, 3, 5, 1, Clinic);
    m.building("postoffice", 45, 34, 3, 5, 1, PostOffice);
    m.building("tearoom", 48, 34, 4, 5, 2, Tearoom);
    m.building("inn", 53, 32, 11, 6, 5, Inn);
    m.building("harbour", 82, 34, 9, 5, 4, Harbour);
    m.building("netloft", 44, 66, 7, 4, 3, NetLoft);
    m.building("smithy", 73, 65, 9, 5, 4, Smithy);
    m.building("lamphouse", 95, 67, 7, 4, 3, LampHouse);
    m.building("lodge", 52, 66, 5, 4, 2, Lodge);
    m.building("carpenter", 12, 30, 9, 5, 4, Carpenter);
    m.building("ranch", 10, 50, 9, 5, 4, Ranch);
    m.building("bakery", 73, 26, 8, 4, 3, Bakery);
    m.building("florist", 66, 58, 6, 4, 2, Florist);
    // brambles, until somebody clears them and camps there
    m.building("tent", 41, 59, 4, 3, 1, Tent);
    m.prop("camp_fire", 46, 62, 1, 1, true);
    m.prop("camp_seat", 48, 62, 1, 1, true);
    m.prop("camp_line", 47, 59, 3, 1, true);
    m.prop("bandstand", 51, 77, 5, 3, true);
    m.prop("lantern_tower", 104, 74, 5, 3, true);
    m.prop("fountain", 57, 49, 3, 2, true);
    m.prop("squarehole", 57, 54, 2, 1, false);
    m.prop("holesign", 57, 54, 1, 1, false);
    m.prop("board", 65, 40, 2, 1, true);
    m.prop("board", 85, 47, 2, 1, true);
    m.prop("board_chest", 68, 40, 1, 1, true);
    m.prop("memorial", 65, 26, 2, 1, true);
    for (x, y) in [
        (53, 47),
        (62, 47),
        (53, 54),
        (62, 54),
        (112, 80),
        (51, 26),
        (73, 56),
        (81, 56),
        (46, 47),
        (44, 39),
        (74, 38),
        (79, 38),
        (63, 65),
        (85, 65),
    ] {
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
        ("barrels", 92, 38, 1),
        ("lobsterpots", 97, 37, 2),
        ("crates", 103, 49, 2),
    ] {
        m.prop(k, x, y, w, 1, true);
    }
    m.prop("anchor", 91, 30, 2, 1, true).var = 1;
    for (x, y, v) in [
        (118, 77, 0),
        (116, 85, 4),
        (110, 88, 1),
        (101, 88, 5),
        (118, 70, 2),
        (112, 66, 4),
        (103, 58, 3),
        (108, 10, 5),
        (112, 20, 0),
        (109, 27, 1),
    ] {
        if m.at(x, y) == G::Water {
            m.prop("searock", x, y, 1, 1, true).var = v;
        }
    }

    for (x, y) in [
        (12, 41),
        (26, 41),
        (41, 41),
        (48, 41),
        (72, 41),
        (81, 41),
        (51, 46),
        (65, 46),
        (51, 56),
        (65, 56),
        (60, 64),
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
        (51, 72),
        (70, 72),
        (87, 72),
        (92, 72),
        (100, 78),
        (112, 84),
        (20, 47),
        (17, 24),
    ] {
        m.prop("lamppost", x, y, 1, 1, true);
    }
    for (x, y) in [(43, 18), (46, 18), (52, 18), (54, 18), (60, 18), (75, 18), (82, 18), (54, 38), (61, 38), (83, 39)] {
        m.prop("flowerbed", x, y, 2, 1, false);
    }
    for x in 44..52 {
        for y in 26..30 {
            if (x + y) % 2 == 0 && x != 48 {
                m.prop("flowers", x, y, 1, 1, false);
            }
        }
    }
    // ranch pasture, fenced all round, with a way in at the top
    let post = |x: i32, y: i32| {
        (6..=24).contains(&x) && (61..=73).contains(&y) && (x == 6 || x == 24 || y == 73 || y == 61 && !(13..=15).contains(&x))
    };
    for y in 61..=73 {
        for x in 6..=24 {
            if post(x, y) {
                let ties = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().enumerate();
                m.prop("rail", x, y, 1, 1, true).var = ties.map(|(n, d)| (post(x + d.0, y + d.1) as u32) << n).sum()
            }
        }
    }
    for (i, (x, y)) in [(10, 65), (19, 67), (13, 70), (21, 64)].iter().enumerate() {
        m.prop("pasture_animal", *x, *y, 1, 1, false).var = i as u32;
    }
    for (x, y) in [
        (5, 8),
        (25, 9),
        (27, 24),
        (7, 27),
        (28, 34),
        (6, 36),
        (28, 50),
        (30, 70),
        (44, 82),
        (66, 86),
        (71, 83),
        (84, 9),
        (97, 12),
        (96, 25),
        (42, 8),
        (60, 8),
        (78, 6),
        (26, 17),
        (73, 35),
        (83, 63),
    ] {
        m.prop("oaktree", x, y, 1, 1, true);
    }
    // across the river and up the hill behind the workshop, where it is quiet
    m.graveyard(6, 13);
    m.spot("deadlamp", 17, 25);
    m.spot("gate", 16, 27);
    m.spot("gate2", 20, 27);
    m.path(&[(13, 23), (13, 26), (24, 26), (24, 41)], 2, G::Dirt);
    // the old orchard, between the lower street and the sea
    for (i, x) in (75..=87).step_by(4).enumerate() {
        for (j, y) in [79, 82, 85].into_iter().enumerate() {
            if (i + j * 2) % 7 != 5 {
                m.prop("appletree", x, y, 1, 1, true).var = (i * 3 + j) as u32
            }
        }
    }
    m.exit(0..=0, 42..=44, Farm, 78, 26);
    m.exit(57..=59, 89..=89, Beach, 30, 1);
    m.exit(69..=71, 0..=0, Mountain, 30, 46);
    m.border("bigtree", "bush", 2);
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
        ("graves", 13, 20),
        ("lodge", 54, 71),
        ("pond", 76, 38),
        ("herbs", 65, 68),
        ("bowls", 86, 69),
        ("shore", 98, 20),
        ("roses", 78, 56),
        ("camp", 47, 62),
    ] {
        m.spot(n, x, y)
    }
    for (i, x) in [70, 74, 78, 82].iter().enumerate() {
        m.spot(&format!("market{}", i + 1), *x, 49)
    }
    // on the step of every door, for whoever has a letter to put through it
    for w in m.warps.clone() {
        if !w.to.outdoor() {
            m.spot(&format!("at_{}", w.to.key()), w.x, w.y + 1)
        }
    }
    // where a notice goes up for each job in the town, and where the builders stand
    m.building_sites(crate::works::SITES.iter());
    ring(&mut m, 58, 50, 6.0, 4.6);
    m.mark_wild(3, 3, 112, 84);
    // keep the town, the ranch and the headland tidy
    for y in 0..90 {
        for x in 0..120 {
            if x >= 92 && y > 28
                || (41..=92).contains(&x) && (11..=76).contains(&y)
                || (45..=67).contains(&x) && (76..=87).contains(&y)
                || (72..=90).contains(&x) && (76..=88).contains(&y)
                || (4..=26).contains(&x) && (11..=27).contains(&y)
                || (6..=25).contains(&x) && (46..=74).contains(&y)
            {
                let k = (y * m.w + x) as usize;
                m.wild[k] = false
            }
        }
    }
    for (k, x, y, w, s) in [
        ("planter", 64, 38, 1, true),
        ("planter", 41, 39, 1, true),
        ("planter", 48, 39, 1, true),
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
        ("laundry", 40, 68, 3, true),
        ("nets", 42, 70, 2, true),
        ("vegbed", 64, 78, 3, false),
        ("vegbed", 64, 80, 3, false),
        ("vegbed", 68, 78, 3, false),
        ("vegbed", 68, 80, 3, false),
        ("scarecrow_prop", 72, 79, 1, true),
        ("vegbed", 12, 46, 3, false),
        ("vegbed", 83, 27, 3, false),
        ("vegbed", 83, 29, 3, false),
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
    // the lawn under the oak, between the ridge road and the chandlery
    line("hedge", 72..=75, 40);
    line("hedge", 78..=80, 40);
    line("picket", 83..=84, 40);
    line("picket", 43..=45, 72);
    line("picket", 49..=51, 72);
    line("hedge", 61..=64, 72);
    line("hedge", 66..=69, 72);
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
        ("postbox", 47, 39, 1, 1, true),
        ("bin", 71, 40, 1, 1, true),
        ("bin", 85, 40, 1, 1, true),
        ("bicycle", 57, 18, 2, 1, true),
        ("bin", 73, 20, 1, 1, true),
        ("pump", 51, 29, 1, 1, true),
        ("bin", 60, 72, 1, 1, true),
        ("postbox", 83, 71, 1, 1, true),
        ("bin", 87, 63, 1, 1, true),
        ("bin", 45, 47, 1, 1, true),
        ("herbbed", 62, 67, 3, 1, true),
        ("herbbed", 66, 67, 3, 1, true),
        ("herbbed", 62, 71, 3, 1, true),
        ("herbbed", 66, 71, 3, 1, true),
        ("hives", 67, 65, 2, 1, true),
        ("sundial", 65, 66, 1, 1, true),
        ("boules", 85, 68, 2, 1, false),
        ("duckling", 77, 35, 1, 1, false),
        ("duckling", 79, 35, 1, 1, false),
        ("topiary", 64, 25, 1, 1, true),
        ("topiary", 67, 25, 1, 1, true),
    ] {
        m.prop(k, x, y, w, h, s);
    }
    for (i, p) in m.props.iter_mut().filter(|p| matches!(p.kind.as_str(), "herbbed" | "duckling")).enumerate() {
        p.var = i as u32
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
    // no saplings pushing up beside the square, the quay or the tower, nor among the graves
    let stray = |p: &Prop| {
        (p.kind == "bush" || p.kind == "hydrangea") && (68..=87).contains(&p.x) && (53..=66).contains(&p.y)
            || p.kind.ends_with("tree") && p.kind != "appletree" && (73..=92).contains(&p.x) && p.y > 75
            || p.kind.ends_with("tree") && (5..=22).contains(&p.x) && (12..=27).contains(&p.y)
            || p.kind.ends_with("tree")
                && p.kind != "bigtree"
                && ((41..=87).contains(&p.x) && (38..=66).contains(&p.y)
                    || (60..=71).contains(&p.x) && (64..=72).contains(&p.y)
                    || (100..=116).contains(&p.x) && (70..=87).contains(&p.y)
                    || (7..=23).contains(&p.x) && (60..=74).contains(&p.y)
                    || (47..=57).contains(&p.x) && (72..=84).contains(&p.y))
    };
    for p in m.props.iter().filter(|p| stray(p) && p.y < m.h) {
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
    m.sound(1, &[]);
    m.clear_spots();
    m
}

/// How many people a festival has room for.
pub const RING: usize = 40;

/// Festival standing spots, `f0` upwards.
pub(super) fn ring(m: &mut Map, cx: i32, cy: i32, rx: f32, ry: f32) {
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

/// The Whisperwood.
pub(super) fn forest() -> Map {
    let mut m = Map::blank(Forest, 64, 56, G::Grass);
    m.blob(18, 43, 11, 7, G::Water);
    // the stream rises here, in a pool under the trees, and never leaves the wood
    m.blob(55, 9, 4, 3, G::Water);
    m.path(&[(41, 0), (41, 28), (46, 37), (50, 41), (63, 41)], 3, G::Dirt);
    m.path(&[(55, 10), (55, 16), (57, 26), (55, 33)], 4, G::Water);
    m.rect(54, 32, 4, 14, G::Water);
    m.path(&[(55, 45), (50, 48), (40, 48), (28, 45)], 4, G::Water);
    m.path(&[(41, 20), (32, 18), (32, 14)], 2, G::Dirt);
    // bridge over the stream
    m.rect(53, 40, 6, 3, G::Plank);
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
        (50, 52),
        (36, 52),
        (55, 51),
        (58, 34),
        (6, 18),
        (6, 36),
        (38, 8),
    ] {
        m.prop("ancienttree", x, y, 2, 1, true);
    }
    // no road goes to the cottage: a thicket stands all round it, and the one way through is marked with toadstools
    m.thicket(&[(26, 8), (25, 20), (26, 31), (18, 33), (13, 36), (3, 36)]);
    m.thicket(&[(3, 21), (14, 20), (19, 23), (19, 29)]);
    for (x, y) in TRAIL {
        m.prop("toadstool", x, y, 1, 1, false);
    }
    // the end of an old road, behind the cottage, with thorns grown right across it
    m.path(&[(0, 30), (10, 30)], 3, G::Dirt);
    m.rect(0, 29, 3, 3, G::Dirt);
    m.prop("briar", 2, 29, 2, 3, false);
    // somewhere for a man with a horse to stop
    let (f, h) = (crate::hunter::FIRE, crate::hunter::MARE);
    m.prop("hunterfire", f.0, f.1, 1, 1, false);
    m.prop("mare", h.0, h.1, 2, 1, false);
    m.exit(0..=0, 29..=31, Hush, 44, 20);
    // an old way down to the fen, and a hurdle across it that somebody tied shut from the far side
    m.path(&[(60, 42), (59, 45), (59, 55)], 3, G::Dirt);
    m.thicket(&[(57, 46), (57, 54)]);
    let (x, y) = fen::HURDLE;
    m.prop("hurdle", x, y, 3, 1, false);
    m.exit(58..=60, 55..=55, Fen, 14, 1);
    m.exit(40..=42, 0..=0, Farm, 38, 54);
    m.exit(63..=63, 40..=42, Beach, 1, 14);
    m.border("bigtree", "bush", 3);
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
    // nothing grows over the trail, or in a gap in the thicket that nobody can get into
    for t in TRAIL.windows(2) {
        for i in 0..=20 {
            let at = |a: i32, b: i32| (a as f32 + (b - a) as f32 * i as f32 / 20.0).round() as i32;
            let (x, y) = (at(t[0].0, t[1].0), at(t[0].1, t[1].1));
            for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let k = ((y + b) * m.w + x + a) as usize;
                m.wild[k] = false
            }
        }
    }
    m.tame_pockets(TRAIL[0]);
    m.sound(1, &[]);
    m.clear_spots();
    m
}

/// The way to the cottage in the Whisperwood, for those who look down.
pub(super) const TRAIL: [(i32, i32); 10] =
    [(30, 7), (27, 5), (23, 6), (20, 9), (22, 13), (21, 17), (22, 22), (22, 27), (18, 30), (13, 30)];

/// East of the beach: a spit of black rocks running out to sea, below the lighthouse, and the ship that came ashore on it.
pub(super) fn cove() -> Map {
    let mut m = Map::blank(Cove, 52, 40, G::Sand);
    for x in 0..52 {
        let wob = ((x as f32 * 0.31).sin() * 1.5 + (x as f32 * 0.12).cos() * 2.0) as i32;
        for y in 0..(11 + wob).max(14 - x / 3) {
            m.set(x, y, G::Rock)
        }
        // the town's bay on the north side, and the open sea on the others
        let bay = 6 + wob / 2 + (x - 40).max(0) / 2 + (5 - x / 3).max(0);
        for y in 0..bay {
            m.set(x, y, G::Water)
        }
        let sea = if x < 20 { 24 + wob } else { 24 + wob - (x - 20) / 4 };
        for y in if x > 47 { 0 } else { sea }..m.h {
            m.set(x, y, G::Water)
        }
    }
    m.blob(41, 13, 5, 4, G::Rock);
    m.blob(12, 21, 3, 2, G::Water);
    m.blob(33, 15, 2, 1, G::Water);
    // the reef she struck, and the bank she lies on
    m.blob(26, 27, 10, 3, G::Sand);
    m.blob(40, 26, 3, 2, G::Rock);
    m.path(&[(0, 18), (9, 18)], 3, G::Dirt);
    m.building("hulk", 20, 23, 11, 4, 3, Wreck);
    for (x, y, v) in [
        (38, 30, 0),
        (42, 33, 4),
        (34, 34, 1),
        (46, 28, 5),
        (28, 36, 3),
        (16, 32, 2),
        (6, 30, 4),
        (48, 35, 0),
        (22, 35, 5),
        (7, 2, 1),
        (19, 3, 4),
        (31, 2, 0),
        (40, 4, 2),
        (47, 9, 5),
        (50, 16, 3),
    ] {
        if m.at(x, y) == G::Water {
            m.prop("searock", x, y, 1, 1, true).var = v;
        }
    }
    for (x, y) in [(14, 29), (33, 31), (9, 34), (37, 36)] {
        m.prop("kelp", x, y, 2, 1, false);
    }
    m.prop("cairn", 37, 13, 1, 1, true);
    for (x, y) in [(31, 11), (18, 11), (42, 15), (8, 12), (13, 10), (24, 8), (28, 8), (36, 9)] {
        m.prop("boulder", x, y, 2, 1, true);
    }
    for (k, x, y, w) in
        [("driftwood", 8, 14, 2), ("driftwood", 34, 20, 2), ("barrels", 17, 24, 1), ("crates", 32, 24, 2), ("anchor", 17, 20, 2)]
    {
        m.dress(k, x, y, w, 1, true);
    }
    m.exit(0..=0, 17..=19, Beach, 62, 10);
    m.border("palm", "palmbush", 1);
    m.spot("hulk", 23, 28);
    m.spot("pools", 14, 18);
    m.spot("cairn", 37, 15);
    m.landscape(461, 13, &[("beachgrass", 1, false, 10), ("driftwood", 2, true, 2), ("rocks", 1, true, 5)]);
    m.mark_wild(2, 11, 42, 14);
    m.sound(1, &[]);
    m.clear_spots();
    m
}

/// Lampwater Beach.
pub(super) fn beach() -> Map {
    let mut m = Map::blank(Beach, 64, 44, G::Sand);
    m.rect(0, 0, 64, 6, G::Grass);
    for x in 0..64 {
        let top = 5 + (hash2(x / 4, 0, 4) % 3) as i32;
        for y in 0..top {
            m.set(x, y, G::Grass);
        }
        // past the town there is only the bay under the lighthouse
        for y in 0..((x - 50) / 2).clamp(0, 5) + (hash2(x / 3, 1, 4) % 2) as i32 {
            if x > 50 {
                m.set(x, y, G::Water)
            }
        }
        let sea = 22 + ((x as f32 * 0.2).sin() * 2.0) as i32 + ((x as f32 * 0.07).cos() * 2.0) as i32;
        for y in sea..m.h {
            m.set(x, y, G::Water);
        }
    }
    m.blob(50, 16, 3, 2, G::Water);
    // an islet with a wreck on it, and a sandbar: a shoal runs out to each
    m.blob(14, 32, 6, 3, G::Sand);
    m.blob(13, 31, 3, 1, G::Grass);
    m.blob(52, 31, 5, 2, G::Sand);
    m.path(&[(31, 0), (31, 10)], 3, G::Dirt);
    // the river comes out to the sea here, past the road to the woods
    m.path(&[(7, 0), (7, 12), (8, 24)], 5, G::Water);
    m.path(&[(0, 15), (4, 15)], 3, G::Dirt);
    m.rect(3, 14, 10, 3, G::Plank);
    m.rect(32, 19, 3, 18, G::Plank);
    m.rect(29, 34, 9, 3, G::Plank);
    m.building("beachhut", 17, 6, 8, 4, 4, BeachHut);
    m.prop("boat", 35, 12, 4, 2, true);
    m.prop("crates", 25, 9, 2, 1, true);
    m.prop("umbrella", 42, 13, 1, 1, true);
    m.prop("umbrella", 12, 18, 1, 1, true);
    m.prop("rowboat", 38, 30, 2, 1, true);
    for (x, y) in [(2, 8), (28, 7), (46, 7), (56, 9), (60, 18), (13, 10), (38, 8)] {
        m.prop("palm", x, y, 1, 1, true);
    }
    for (x, y, v) in
        [(4, 27, 0), (22, 27, 1), (24, 36, 4), (43, 27, 3), (60, 27, 2), (45, 36, 5), (4, 38, 3), (61, 37, 4), (30, 41, 0)]
    {
        m.prop("searock", x, y, 1, 1, true).var = v;
    }
    m.prop("wreck", 14, 33, 4, 1, true);
    m.prop("anchor", 27, 10, 2, 1, true).var = 0;
    m.prop("palm", 11, 31, 1, 1, true);
    m.prop("palm", 54, 30, 1, 1, true);
    m.prop("driftwood", 49, 32, 2, 1, true);
    m.prop("rowboat", 26, 31, 2, 1, true);
    for (x, y) in [(27, 28), (40, 34), (39, 25)] {
        m.prop("buoy", x, y, 1, 1, true);
    }
    for (x, y) in [(8, 26), (19, 36), (29, 38), (46, 31), (47, 25), (58, 34), (38, 38), (57, 25), (1, 33)] {
        m.prop("kelp", x, y, 2, 1, false);
    }
    m.exit(30..=32, 0..=0, Town, 57, 88);
    m.exit(0..=0, 14..=16, Forest, 62, 40);
    m.exit(63..=63, 10..=12, Cove, 1, 17);
    m.border("palm", "palmbush", 1);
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
    ] {
        m.dress(k, x, y, w, 1, true);
    }
    m.landscape(
        431,
        16,
        &[("beachgrass", 1, false, 16), ("driftwood", 2, true, 2), ("rocks", 1, true, 3), ("wildflowers", 1, false, 4)],
    );
    m.mark_wild(2, 7, 60, 14);
    m.mark_wild(8, 28, 13, 8);
    m.mark_wild(46, 28, 12, 6);
    m.sound(2, &[&[(14, 23), (13, 29)], &[(52, 20), (51, 30)]]);
    m.clear_spots();
    m
}

/// Hollow Ridge, with the gate to the mine.
pub(super) fn mountain() -> Map {
    let mut m = Map::blank(Mountain, 64, 48, G::Grass);
    m.rect(0, 0, 64, 12, G::Cliff);
    m.blob(33, 13, 12, 4, G::Rock);
    m.blob(44, 30, 9, 6, G::Rock);
    m.blob(52, 14, 6, 4, G::Rock);
    m.blob(12, 13, 9, 4, G::Rock);
    m.rect(0, 0, 64, 9, G::Cliff);
    // lower ledge
    for x in 0..27 {
        for y in 28..31 {
            m.set(x, y, G::Cliff);
        }
    }
    for x in 52..64 {
        for y in 22..25 {
            m.set(x, y, G::Cliff);
        }
    }
    // the springs, their stream, the fall over the ledge, and away down to the town
    m.blob(17, 25, 5, 2, G::Water);
    m.rect(15, 25, 4, 8, G::Water);
    m.blob(17, 33, 4, 2, G::Water);
    m.rect(15, 33, 4, 7, G::Water);
    m.path(&[(16, 40), (11, 43), (3, 47)], 4, G::Water);
    m.prop("waterfall", 15, 27, 4, 4, false);
    m.path(&[(31, 47), (31, 20), (33, 11)], 3, G::Dirt);
    m.path(&[(0, 37), (31, 37)], 3, G::Dirt);
    m.rect(14, 36, 6, 3, G::Plank);
    m.path(&[(31, 24), (26, 20), (12, 20), (9, 18)], 2, G::Dirt);
    m.path(&[(31, 22), (51, 16)], 2, G::Dirt);
    m.prop("mine_gate", 32, 8, 3, 2, true);
    m.prop("quietbell", 35, 10, 1, 1, false);
    m.spot("mine_door", 33, 10);
    m.building("hermitage", 6, 13, 6, 4, 3, Hermitage);
    m.prop("telescope", 53, 14, 1, 1, true);
    // the workings: tramway round to the cart, winding frame, and what the shift left out
    m.prop("tramway", 27, 10, 7, 4, false);
    m.prop("minecart", 28, 12, 2, 1, true);
    m.prop("spoil", 24, 10, 3, 1, true);
    m.prop("orebay", 29, 10, 2, 1, true);
    m.prop("pickrack", 35, 10, 2, 1, true);
    m.prop("headframe", 38, 10, 3, 2, true);
    m.prop("barrels", 42, 11, 1, 1, true);
    m.prop("woodpile", 43, 11, 2, 1, true);
    m.prop("campfire", 43, 14, 1, 1, true);
    m.prop("board", 24, 13, 2, 1, true);
    for (x, y) in [
        (22, 18),
        (10, 23),
        (4, 24),
        (40, 18),
        (46, 20),
        (58, 30),
        (56, 38),
        (38, 40),
        (12, 41),
        (20, 43),
        (5, 33),
        (24, 33),
        (60, 18),
    ] {
        m.prop("pinetree", x, y, 1, 1, true);
    }
    for (x, y) in [(40, 26), (50, 28), (48, 34), (36, 17), (56, 12)] {
        m.prop("boulder", x, y, 2, 1, true);
    }
    m.exit(30..=32, 47..=47, Town, 69, 1);
    m.exit(0..=0, 36..=38, Hill, 56, 45);
    m.border("pinetree", "bush", 2);
    m.spot("overlook", 14, 14);
    m.spot("springs", 21, 22);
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
    m.sound(1, &[]);
    m.clear_spots();
    m
}
/// Past the thorns behind the cottage: the clearing that the Whisperwood is named after, and what is left in it.
pub(super) fn hush() -> Map {
    let mut m = Map::blank(Hush, 46, 40, G::Grass);
    // the road that people walked when they had something to say, and the floor they waited on
    m.path(&[(45, 21), (34, 21), (27, 23), (21, 22)], 3, G::Dirt);
    m.blob(20, 20, 9, 4, G::Cobble);
    m.path(&[(20, 21), (20, 14)], 4, G::Cobble);
    for (x, y, w, h) in [(13, 19, 2, 2), (26, 20, 2, 2), (17, 22, 2, 1), (23, 17, 1, 2), (24, 22, 2, 1), (15, 21, 1, 1)] {
        m.rect(x, y, w, h, G::Grass)
    }
    m.blob(33, 31, 5, 3, G::Water);
    for (x, y) in [(30, 31), (34, 30), (36, 32), (32, 32)] {
        m.prop("lilypad", x, y, 1, 1, false);
    }
    m.building("listening", 15, 9, 11, 5, 5, Listening);
    // columns that used to hold up a walk round the court, and people made of stone with a hand behind one ear
    for (k, (x, y)) in [(11, 17), (29, 17), (10, 21), (30, 24), (13, 25), (26, 26)].into_iter().enumerate() {
        m.prop("column", x, y, 1, 1, true).var = (k % 3 != 0) as u32
    }
    for (x, y) in [(17, 15), (23, 15)] {
        m.prop("harker", x, y, 1, 1, true).var = (x > 20) as u32
    }
    m.prop("drum", 31, 18, 2, 1, true);
    m.prop("drum", 8, 24, 2, 1, true);
    for (x, y) in [(16, 25), (22, 26)] {
        m.prop("waitseat", x, y, 2, 1, true);
    }
    for (x, y) in
        [(6, 8), (11, 6), (28, 5), (34, 10), (39, 14), (6, 17), (5, 30), (14, 33), (24, 33), (40, 27), (38, 35), (36, 5)]
    {
        m.prop("ancienttree", x, y, 2, 1, true);
    }
    for (x, y) in [(12, 29), (30, 13), (20, 29), (8, 12)] {
        m.prop("mushring", x, y, 1, 1, false);
    }
    m.exit(45..=45, 20..=22, Forest, 1, 29);
    m.border("bigtree", "bush", 3);
    for (k, (x, y)) in [(18, 14), (30, 18), (29, 30)].into_iter().enumerate() {
        m.prop("quietsign", x, y, 1, 1, false).var = k as u32
    }
    m.spot("court", 20, 17);
    m.spot("pool", 28, 30);
    m.landscape(
        733,
        6,
        &[
            ("birchtree", 1, true, 2),
            ("bush", 1, true, 4),
            ("rocks", 1, true, 3),
            ("log", 2, true, 2),
            ("fern", 1, false, 26),
            ("tallgrass", 1, false, 12),
            ("wildflowers", 1, false, 18),
            ("shrooms", 1, false, 8),
        ],
    );
    m.mark_wild(4, 4, 38, 32);
    // the way up to the door stays open, and the stone people can be seen
    for y in 9..19 {
        for x in 13..29 {
            m.wild[(y * m.w + x) as usize] = false
        }
    }
    m.tame_pockets((20, 17));
    m.sound(1, &[]);
    m.clear_spots();
    m
}
