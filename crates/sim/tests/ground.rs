//! Where you can and can't go, and work that has been done already.
use sim::world::*;
use sim::*;

fn at(m: MapId, x: i32, y: i32, hour: f32) -> World {
    let mut w = World::new(3, "Robin", "Wickfield", Avatar::default());
    w.scene = None;
    w.freeze_time = true;
    w.min = hour * 60.0;
    w.warp(m, x, y);
    w.scene = None;
    w.ev.clear();
    w
}
fn walk(w: &mut World, mx: f32, my: f32, n: usize) {
    for _ in 0..n {
        w.tick(1.0 / 60.0, &Control { mx, my, ..Default::default() });
        w.scene = None
    }
}

#[test]
fn a_shut_door_stops_you_on_the_step() {
    let (x, y) = static_map(MapId::Town).spots["door_store"];
    let mut w = at(MapId::Town, x, y, 6.5);
    let mut top = f32::MAX;
    for _ in 0..90 {
        walk(&mut w, 0.0, -1.0, 1);
        top = top.min(w.p.y)
    }
    assert_eq!(w.p.map, MapId::Town);
    assert!(top >= y as f32 * 16.0, "went into the doorway: {top}");
    assert!((w.p.y - top).abs() < 0.01, "was put back");
    w.min = 11.0 * 60.0;
    walk(&mut w, 0.0, -1.0, 90);
    assert_eq!(w.p.map, MapId::Store)
}

#[test]
fn you_wade_and_never_swim() {
    for m in [MapId::Beach, MapId::Town, MapId::Forest, MapId::Farm, MapId::Mountain] {
        let map = static_map(m);
        let deep = (0..map.h).flat_map(|y| (0..map.w).map(move |x| (x, y))).filter(|t| map.is_deep(t.0, t.1)).count();
        assert!(deep > 4, "{m:?} has no deep water")
    }
    let mut w = at(MapId::Beach, 28, 20, 11.0);
    walk(&mut w, 0.0, 1.0, 400);
    let t = w.p.tile();
    assert!(w.p.swim && !static_map(MapId::Beach).is_deep(t.0, t.1), "{t:?}");
    // and not by jumping either
    for _ in 0..8 {
        w.tick(1.0 / 60.0, &Control { my: 1.0, jump: true, ..Default::default() });
        walk(&mut w, 0.0, 1.0, 40)
    }
    let t = w.p.tile();
    assert!(!static_map(MapId::Beach).is_deep(t.0, t.1), "jumped in at {t:?}")
}

#[test]
fn done_soil_is_left_alone() {
    let mut w = at(MapId::Farm, 50, 34, 11.0);
    w.objs.clear();
    w.p.dir = Dir::Right;
    w.soil.insert((51, 34), Soil { water: true, ..Default::default() });
    for (tool, dry) in [("hoe", false), ("can", false), ("can", true)] {
        w.p.inv[0] = Some(Stack::new(sim::data::it(tool), 1));
        w.p.sel = 0;
        w.p.water = 9;
        w.soil.get_mut(&(51, 34)).unwrap().water = !dry;
        w.p.act = None;
        w.tick(1.0 / 60.0, &Control { use_pressed: true, use_held: true, ..Default::default() });
        assert_eq!(w.p.act.is_some(), dry, "{tool} dry={dry}");
        w.p.act = None
    }
}

/// A bridge has water under it and a road at both ends, and street lamps stand in streets.
#[test]
fn bridges_lead_somewhere() {
    for id in [MapId::Town, MapId::Forest, MapId::Mountain, MapId::Farm] {
        let m = static_map(id);
        let mut seen = std::collections::HashSet::new();
        for y in 0..m.h {
            for x in 0..m.w {
                if m.at(x, y) != G::Plank || !seen.insert((x, y)) {
                    continue;
                }
                let (mut todo, mut all) = (vec![(x, y)], vec![]);
                while let Some(t) = todo.pop() {
                    all.push(t);
                    for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let n = (t.0 + d.0, t.1 + d.1);
                        if m.at(n.0, n.1) == G::Plank && seen.insert(n) {
                            todo.push(n)
                        }
                    }
                }
                let (l, r) = (all.iter().map(|t| t.0).min().unwrap(), all.iter().map(|t| t.0).max().unwrap());
                let road = |x: i32| all.iter().any(|t| matches!(m.at(x, t.1), G::Dirt | G::Cobble | G::Sand));
                let wet = |d: i32| all.iter().any(|t| m.at(t.0, t.1 + d) == G::Water);
                // a jetty is allowed to stop
                assert!(road(l - 1) || road(r + 1), "{id:?}: nothing leads to the boards at {x},{y}");
                assert!(wet(1) || wet(-1), "{id:?}: dry boards at {x},{y}");
                if id != MapId::Town {
                    assert!(road(l - 1) && road(r + 1), "{id:?}: the bridge at {x},{y} ends in the grass")
                }
            }
        }
    }
    for id in sim::map::STATIC_MAPS {
        assert!(id == MapId::Town || static_map(id).props.iter().all(|p| p.kind != "lamppost"), "{id:?} has street lamps");
    }
}

/// Whatever can be read, opened or sat on has somewhere to stand in front of it.
#[test]
fn everything_useful_can_be_reached() {
    use sim::world::*;
    let mut w = World::new(1, "a", "b", Avatar::default());
    // some of it only over the ice
    w.day = 90;
    let mut bad = vec![];
    for m in sim::map::STATIC_MAPS {
        for p in &w.map(m).props {
            // the packet ship is for looking at from the quay
            if sim::player::prop_hint(&p.kind).is_none() || p.kind == "ship" {
                continue;
            }
            let near =
                |x: i32, y: i32| [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|d| !w.tile_blocked(m, x + d.0, y + d.1, false));
            let (x0, y0) = (p.x - 6, p.y - 8);
            let any = (0..16 * 16).map(|k| (x0 + k % 16, y0 + k / 16)).any(|(x, y)| p.covers(x, y) && near(x, y));
            if !any {
                bad.push(format!("{} on {} at {},{}", p.kind, m.key(), p.x, p.y))
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Trees grow out of soil, with soil all round them. Palms may have sand.
#[test]
fn trees_have_somewhere_to_root() {
    use sim::world::*;
    let mut w = World::new(1, "a", "b", Avatar::default());
    for _ in 0..12 {
        w.end_day(false)
    }
    let mut bad = vec![];
    for id in sim::map::STATIC_MAPS.into_iter().filter(|m| m.outdoor()) {
        let m = static_map(id);
        for p in m.props.iter().filter(|p| m.inside(p.x, p.y)) {
            let ok = match p.kind.as_str() {
                "palm" => matches!(m.at(p.x, p.y), G::Sand | G::Grass),
                k if k.ends_with("tree") => m.verdant(p.x, p.y),
                _ => true,
            };
            if !ok {
                bad.push(format!("{} on {id:?} at {},{} in {:?}", p.kind, p.x, p.y, m.at(p.x, p.y)))
            }
        }
        for ((x, y), o) in w.objs.get(&id).into_iter().flatten() {
            if matches!(o, Obj::Tree { .. }) && !m.verdant(*x, *y) {
                bad.push(format!("a wild tree on {id:?} at {x},{y}"))
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
