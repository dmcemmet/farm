//! Ladder Hill: the rows and the year's work on them, Clem doing whatever is left, and the wine.
use sim::data::*;
use sim::hill::*;
use sim::map::{hill::*, *};
use sim::works::*;
use sim::world::*;

/// The third spring, with the hill bought and the story so far already told.
fn bought() -> World {
    let mut w = World::new(4, "Robin", "Wickfield", Avatar::default());
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.day = 2 * 112 + 7;
    w.flags.extend(["hill_begun", "hill_cuttings"].map(String::from));
    w.stats.insert("hill_day".into(), w.day);
    w
}
fn tend(w: &mut World, i: usize) {
    let (x, y, n) = ROWS[i];
    w.p.stamina = w.p.max_stamina;
    w.p.map = MapId::Hill;
    (w.p.x, w.p.y) = ((x + n / 2) as f32 * TILE + 8.0, (y + 1) as f32 * TILE + 13.0);
    w.p.dir = Dir::Up;
    assert_eq!(w.row_at(MapId::Hill, x + n / 2, y), Some(i));
    w.interact((x + n / 2, y));
    w.ev.clear()
}
fn nights(w: &mut World, n: u32) {
    for _ in 0..n {
        w.end_day(false)
    }
}

#[test]
fn a_row_goes_from_brambles_to_grapes() {
    let mut w = bought();
    assert_eq!(w.chore(0), Some(Chore::Clear));
    tend(&mut w, 0);
    assert_eq!((w.rows_cleared(), w.chore(0)), (1, Some(Chore::Plant)));
    tend(&mut w, 0);
    assert_eq!((w.rows_planted(), w.chore(0), w.bears(0)), (1, None, false));
    // only so many cuttings to begin with
    for i in 1..4 {
        tend(&mut w, i);
        tend(&mut w, i)
    }
    assert_eq!((w.rows_cleared(), w.rows_planted()), (4, 3));
    while w.year() == 3 {
        nights(&mut w, 1)
    }
    assert!(w.bears(0));
    assert_eq!(w.chore(3), Some(Chore::Plant), "more cuttings by the next year");
    let mut done = vec![];
    while w.year() == 4 {
        if let Some(c) = w.chore(0) {
            tend(&mut w, 0);
            assert_ne!(w.chore(0), Some(c));
            done.push((w.season(), c))
        }
        nights(&mut w, 1)
    }
    assert_eq!(done, [(0, Chore::Tie), (2, Chore::Pick), (3, Chore::Prune)]);
    assert!(w.hill.wine.is_empty(), "there's nowhere to press it")
}

#[test]
fn left_to_herself_clem_manages() {
    let mut w = bought();
    w.finish_hill(3);
    w.hill.rows.iter_mut().take(3).for_each(|r| r.planted = Some(3));
    w.stats.insert("hill_day".into(), w.day);
    let gold = w.p.gold;
    while w.year() < 9 {
        nights(&mut w, 1)
    }
    assert_eq!(w.rows_planted(), 11, "every terrace, in the end");
    assert_eq!(w.p.gold, gold, "and it never costs you anything");
    let v = &w.hill.wine;
    assert_eq!(v.iter().map(|v| v.year).collect::<Vec<_>>(), [4, 5, 6, 7, 8]);
    assert!(v[0].stars.is_none() && v[1..].iter().all(|v| v.stars == Some(0) && v.bottles >= 3 && v.waiting));
}

#[test]
fn helping_makes_it_better() {
    let mut w = bought();
    w.finish_hill(7);
    w.hill.wine.push(Vintage { year: 2, bottles: 4, stars: None, waiting: false });
    while w.hill.wine.len() < 3 {
        for i in 0..11 {
            if w.chore(i).is_some() {
                tend(&mut w, i)
            }
        }
        nights(&mut w, 1)
    }
    let v = w.hill.wine.last().unwrap().clone();
    assert!(v.stars == Some(2) && v.bottles >= 10, "{v:?}");
    w.p.inv[20] = None;
}

#[test]
fn the_press_house_waits_to_be_asked_for() {
    let mut w = bought();
    let clem = npc_ix("clem").unwrap();
    nights(&mut w, 3);
    assert!(w.hill_work().is_none() && w.npc_hidden(clem));
    w.flags.insert("hill_press".into());
    nights(&mut w, 1);
    let s = w.hill_work().expect("a notice");
    assert!(w.quests.contains(&"work_press".to_string()));
    w.p.gold = s.gold as i64;
    for (i, n) in s.needs {
        w.p.inv[20] = Some(sim::Stack::new(it(i), *n));
        w.give_to_work(s.id);
        w.p.inv[20] = None
    }
    assert_eq!(w.stage(s.id), Stage::Raising);
    nights(&mut w, s.days + 1);
    assert!(w.stage(s.id) == Stage::Done && !w.npc_hidden(clem) && w.flag("built_press"));
}

#[test]
fn the_hill_joins_the_farm_to_the_ridge() {
    let at = |m: MapId, to: MapId| static_map(m).warps.iter().any(|e| e.to == to);
    assert!(at(MapId::Farm, MapId::Hill) && at(MapId::Hill, MapId::Farm));
    assert!(at(MapId::Mountain, MapId::Hill) && at(MapId::Hill, MapId::Mountain));
    // every row can be reached from the lane, and so can the goat
    let m = static_map(MapId::Hill);
    let start = resolve_spot("hill.lane").map(|s| (s.1, s.2)).unwrap();
    let mut seen = std::collections::HashSet::from([start]);
    let mut next = vec![start];
    while let Some((x, y)) = next.pop() {
        for t in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if (0..m.w).contains(&t.0) && (0..m.h).contains(&t.1) && !m.is_solid(t.0, t.1) && seen.insert(t) {
                next.push(t)
            }
        }
    }
    for (i, r) in ROWS.iter().enumerate() {
        assert!((r.0..r.0 + r.2).any(|x| seen.contains(&(x, r.1 + 1))), "row {i} is out of reach")
    }
    for g in GOAT {
        assert!(seen.contains(&g), "the goat is standing in something at {g:?}")
    }
}
