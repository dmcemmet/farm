//! Every floor of the mine can be finished on foot, however it was dug.
use sim::mine::{digger::*, *};
use sim::{data::*, map::*, world::*};

fn world(seed: u64, day: u32) -> World {
    let mut w = World::new(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), "Tester", "Farm", Default::default());
    w.outfit();
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.flags.extend(["mine_open", "got_sword", "fighting"].map(String::from));
    (w.scene, w.day) = (None, day);
    w
}
/// Steps from the way in, going round everything that can't be broken or taken away.
fn around(w: &World) -> Vec<i32> {
    let m = w.mine.as_ref().unwrap();
    let mut map = m.map.clone();
    for (p, o) in &w.objs[&MapId::Mine] {
        if matches!(o, Obj::Lift | Obj::Lever(_) | Obj::Fountain(_) | Obj::Cache(..) | Obj::Ladder) {
            map.solid[(p.1 * map.w + p.0) as usize] = true
        }
    }
    steps(&map, m.start)
}

#[test]
fn every_floor_can_be_finished() {
    let run = |seed: u64| {
        let mut n = 0;
        for floor in 1..=100 {
            let mut w = world(seed, seed as u32 * 7 % 300);
            w.enter_floor(floor);
            let at = format!("seed {seed}, floor {floor}");
            if w.mine.as_ref().is_none_or(|m| m.kind == FloorKind::Temple) {
                continue;
            }
            let d = around(&w);
            let m = w.mine.as_ref().unwrap();
            let by = |p: (i32, i32)| {
                [(0, 1), (1, 0), (0, -1), (-1, 0)].iter().any(|a| d[((p.1 + a.1) * m.map.w + p.0 + a.0) as usize] >= 0)
            };
            for (p, o) in &w.objs[&MapId::Mine] {
                assert!(by(*p), "{at}: no way to {o:?} at {p:?}")
            }
            for q in &m.mons {
                let t = tile_at(q.x, q.y - 2.0);
                assert!(d[(t.1 * m.map.w + t.0) as usize] >= 0, "{at}: no way to a {} at {t:?}", q.k().name)
            }
            // nothing that could be stood on is shut in behind a chest
            let firm = (0..m.map.w * m.map.h).filter(|i| firm(&m.map, i % m.map.w, i / m.map.w)).count();
            let open = d.iter().filter(|d| **d >= 0).count();
            let kept = w.objs[&MapId::Mine]
                .values()
                .filter(|o| matches!(o, Obj::Lift | Obj::Lever(_) | Obj::Fountain(_) | Obj::Cache(..) | Obj::Ladder))
                .count();
            assert_eq!(open + kept, firm, "{at}: part of it is shut off");
            // dig out everything there is, and there has to be a way on
            if floor < 100 && !matches!(m.kind, FloorKind::Lever | FloorKind::Lift | FloorKind::Treasure) {
                w.dig_out();
                assert!(w.objs[&MapId::Mine].values().any(|o| matches!(o, Obj::Ladder)), "{at}: dug out, and no ladder")
            }
            n += 1
        }
        n
    };
    let n: usize = std::thread::scope(|s| {
        let h: Vec<_> = (0..4u64).map(|k| s.spawn(move || (0..15).map(|i| run(1 + k * 15 + i)).sum::<usize>())).collect();
        h.into_iter().map(|h| h.join().unwrap()).sum()
    });
    assert!(n > 5900, "{n}")
}

#[test]
fn there_are_all_kinds() {
    let mut seen: std::collections::HashMap<&str, usize> = Default::default();
    let mut big = 0;
    for seed in 1..40u64 {
        for floor in [7, 27, 47, 67, 87] {
            let (m, start) = dug(seed * 7919, floor);
            let has = |g: G| m.g.contains(&g);
            for (k, g) in [("water", G::Water), ("lava", G::Lava), ("chasm", G::Chasm), ("bridge", G::Plank)] {
                *seen.entry(k).or_default() += has(g) as usize
            }
            big += (steps(&m, start).iter().max().unwrap() > &45) as usize;
            assert!(m.w >= 29 && m.h >= 22 && (floor < 20 || m.w >= 44 && m.h >= 34))
        }
    }
    for k in ["water", "lava", "chasm", "bridge"] {
        assert!(seen[k] > 15, "{k}: {seen:?}")
    }
    assert!(big > 120, "{big} of 195 take a while to cross")
}

#[test]
fn a_leap_and_a_fall() {
    // find a crack one or two across with ground on both sides
    let mut w = world(5, 3);
    let (floor, (x, y), n) = (6..60)
        .flat_map(|f| (0..3).map(move |d| (f, d)))
        .find_map(|(f, day)| {
            w.day = day;
            w.enter_floor(f);
            let m = w.mine.as_ref()?;
            let ok = m.kind == FloorKind::Normal && f % 5 < 3 && f % 5 > 0;
            let g = |x: i32, y: i32| m.map.at(x, y);
            let all = (1..m.map.w - 6).flat_map(|x| (1..m.map.h).map(move |y| (x, y)));
            let free = |x: i32, y: i32| g(x, y) == G::CaveFloor && w.obj(MapId::Mine, x, y).is_none();
            let edge = |x: i32, y: i32| {
                (1..=3).find(|n| (1..=*n).all(|k| g(x + k, y) == G::Chasm) && free(x + n + 1, y) && free(x + n + 2, y))
            };
            all.filter(|(x, y)| ok && free(*x, *y) && free(*x - 1, *y)).find_map(|(x, y)| edge(x, y).map(|n| (f, (x, y), n)))
        })
        .expect("a crack");
    w.enter_floor(floor);
    w.mine.as_mut().unwrap().mons.clear();
    w.ev.clear();
    w.warp_cool = 0.0;
    let put = |w: &mut World| {
        (w.p.x, w.p.y, w.p.z, w.p.vz, w.p.kick, w.p.cool) =
            (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 11.0, 0.0, 0.0, (0.0, 0.0), 0.0)
    };
    let right = |jump: bool| Control { mx: 1.0, jump, ..Default::default() };
    // nobody walks off the edge by mistake
    put(&mut w);
    for _ in 0..60 {
        w.tick(1.0 / 60.0, &right(false))
    }
    assert!(w.p.tile() == (x, y) && w.mine.as_ref().unwrap().floor == floor, "{:?}", w.p.tile());
    // a running jump clears it
    put(&mut w);
    w.tick(1.0 / 60.0, &right(true));
    for _ in 0..40 {
        w.tick(1.0 / 60.0, &right(false))
    }
    assert!(w.p.tile().0 > x + n && w.mine.as_ref().unwrap().floor == floor, "{n} across, from {x} to {:?}", w.p.tile());
    // and a hop on the spot ends further down
    (w.p.x, w.p.z, w.p.vz) = ((x + 1) as f32 * 16.0 + 8.0, 4.0, 0.0);
    let health = w.p.health;
    for _ in 0..30 {
        w.tick(1.0 / 60.0, &Control::default())
    }
    let now = w.mine.as_ref().unwrap().floor;
    assert!(now > floor && now <= (floor / 5 + 1) * 5, "{now} after {floor}");
    assert!(w.p.health < health && w.p.health >= 1.0)
}

#[test]
fn the_first_floors_are_small() {
    // ground to cross, averaged over a few days, for the floors above each of these
    let size = |from: u32, to: u32| {
        let (mut all, mut n) = (0, 0);
        for day in 0..12 {
            for f in (from..to).filter(|f| f % 5 != 0) {
                let mut w = world(3, day);
                w.enter_floor(f);
                let m = w.mine.as_ref().unwrap();
                if matches!(m.kind, sim::mine::FloorKind::Normal | sim::mine::FloorKind::Lever) {
                    all += m.map.g.iter().filter(|g| **g == G::CaveFloor).count();
                    n += 1
                }
            }
        }
        all / n
    };
    let (a, b, c) = (size(3, 7), size(11, 15), size(21, 30));
    println!("open ground: {a} on floors 3 to 6, {b} on 11 to 14, {c} past 20");
    assert!(a * 2 < c + c / 5 && a < b && b < c);
}
