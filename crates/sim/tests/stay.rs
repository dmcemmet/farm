//! Torsten at the inn until spring: his days, the neighbours, his price, and what he is like to have along.
use sim::stay::*;
use sim::{data::*, map::*, world::*};

fn world(seed: u64) -> World {
    let mut w = World::new(seed, "Tester", "Farm", Default::default());
    w.outfit();
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.flags.extend(["hunter_stays", "unsaid_done", "silver_given", "fighting", "arrived"].map(String::from));
    w.stats.insert("hunter_stay_day".into(), 1);
    w.stats.insert("hunter_stay_year".into(), 1);
    w.scene = None;
    w.weather = Weather::Sun;
    w.ev.clear();
    w
}
fn run(w: &mut World, secs: f32) {
    for _ in 0..(secs * 20.0) as u32 {
        w.tick(0.05, &Control::default())
    }
}
fn say(w: &mut World, pick: usize) {
    for _ in 0..4000 {
        let Some(s) = &w.scene else { return };
        if let Some(l) = &s.line {
            let k = if l.choices.is_empty() { 0 } else { pick };
            w.scene_advance(k)
        }
        w.tick(0.05, &Control::default())
    }
    panic!("it never ends")
}

#[test]
fn he_has_a_day_of_his_own() {
    let (mut seen, mut walked) = (std::collections::HashSet::new(), false);
    let mut hunts = 0;
    for day in 0..12 {
        let mut w = world(4);
        w.day = day;
        w.min = 400.0;
        (w.p.map, w.p.x, w.p.y) = (MapId::FarmHouse, 72.0, 90.0);
        w.freeze_time = true;
        run(&mut w, 0.1);
        assert!(w.lodger().is_none(), "he's in his room before eight");
        let mut woods = false;
        while w.min < 1500.0 {
            w.min += 10.0;
            run(&mut w, 2.0);
            let Some(n) = w.lodger() else { continue };
            seen.insert(n.map);
            walked |= n.moving;
            woods |= n.map == MapId::Forest;
            let t = n.tile();
            assert!(!static_map(n.map).is_solid(t.0, t.1), "day {day}, {}: he stands in something at {:?} {t:?}", w.min, n.map);
            if n.path.is_empty() && (1260.0..1440.0).contains(&w.min) {
                assert_eq!((n.map, t), (CORNER.0, (CORNER.1, CORNER.2)), "day {day}, {}", w.min)
            }
        }
        run(&mut w, 30.0);
        assert!(w.lodger().is_none(), "he sleeps");
        hunts += !woods as u32
    }
    assert!(walked && [MapId::Inn, MapId::Town, MapId::Forest].iter().all(|m| seen.contains(m)), "{seen:?}");
    assert!((1..8).contains(&hunts), "{hunts} days of 12 in the mine");
    // every place he stops at can be walked to from the last
    let w = world(4);
    for k in WOODS.windows(2) {
        assert!(w.find_path((MapId::Forest, k[0].0, k[0].1), (MapId::Forest, k[1].0, k[1].1)).is_some(), "{k:?}")
    }
}

#[test]
fn they_get_out_of_his_way() {
    let mut w = world(4);
    w.freeze_time = true;
    w.min = 1080.0;
    (w.p.map, w.p.x, w.p.y) = (MapId::Town, 60.0 * 16.0, 47.0 * 16.0);
    run(&mut w, 30.0);
    let n = w.lodger().unwrap();
    let (x, y, m) = (n.x, n.y, n.map);
    assert_eq!(m, MapId::Town);
    let put = |w: &mut World, who: &str| {
        let i = npc_ix(who).unwrap();
        w.npcs[i].path.clear();
        (w.npcs[i].map, w.npcs[i].x, w.npcs[i].y, w.npcs[i].pause) = (m, x - 20.0, y, 0.0);
        w.npcs[i].goal = "town.board".into();
        w.ev.clear();
        w.tick(0.05, &Control::default());
        let said = w.ev.iter().any(|e| matches!(e, Ev::Emote(k, '!') if *k == i));
        w.npcs[i].map = MapId::Void;
        said
    };
    assert!(put(&mut w, "mina"), "she'd rather he were over there");
    assert!(!put(&mut w, "dot"), "she's fed him");
}

#[test]
fn he_has_a_price() {
    let mut w = world(4);
    assert!(w.hire_price() == 500);
    w.deepest = 50;
    let g = w.hire_price();
    w.deepest = 100;
    assert!(g >= 3000 && w.hire_price() > g * 3 / 2);
    w.min = 1200.0;
    w.freeze_time = true;
    (w.p.map, w.p.x, w.p.y) = (CORNER.0, CORNER.1 as f32 * 16.0 + 24.0, CORNER.2 as f32 * 16.0 + 13.0);
    run(&mut w, 0.2);
    for (gold, pick, hired) in [(100, 0, false), (90000, 1, false), (90000, 0, true)] {
        w.p.gold = gold;
        w.interact((CORNER.1, CORNER.2));
        let text = w.scene.as_ref().map(|s| s.id.clone());
        assert_eq!(text.as_deref(), Some("hunter_hire"));
        w.tick(0.05, &Control::default());
        let l = w.scene.as_ref().unwrap().line.clone().unwrap();
        assert!(!l.text.contains('{') && l.choices[0].0.contains(&w.hire_price().to_string()), "{l:?}");
        say(&mut w, pick);
        assert_eq!((w.hired(), w.p.gold), (hired, if hired { gold - w.hire_price() } else { gold }));
        assert_eq!(w.p.map, MapId::Inn)
    }
    // he comes along on every floor but the last, and it's only for the day
    for (f, comes) in [(12, true), (13, true), (100, false)] {
        w.enter_floor(f);
        assert_eq!(w.mine.as_ref().unwrap().friend.is_some(), comes, "floor {f}")
    }
    w.enter_floor(14);
    let kept = World::load(&w.save().unwrap()).unwrap();
    assert!(kept.mine.as_ref().is_some_and(|m| m.friend.is_some()), "he's still there after a save");
    w.p.map = MapId::FarmHouse;
    w.end_day(false);
    assert!(!w.hired())
}

/// Floors with him along, and somebody who does nothing at all or a fair share of it.
fn along(floor: u32, seed: u64, hired: bool) -> (usize, usize, f32, f32) {
    let mut w = world(seed);
    w.freeze_time = true;
    w.deepest = floor;
    w.p.xp[S_COMBAT] = 3300;
    if hired {
        w.stats.insert("hunter_hired".into(), w.day + 1);
    }
    w.enter_floor(floor);
    let all = w.mine.as_ref().unwrap().mons.len();
    let mut lost = 0.0;
    let mut stuck = 0.0f32;
    for _ in 0..60 * 30 {
        // you stand about in the middle of them
        let was = w.p.health;
        w.tick(1.0 / 30.0, &Control::default());
        lost += (was - w.p.health).max(0.0);
        w.p.health = w.p.max_health;
        if let Some(f) = w.mine.as_ref().and_then(|m| m.friend.as_ref()) {
            let t = tile_at(f.x, f.y - 2.0);
            if w.mine.as_ref().unwrap().map.is_solid(t.0, t.1) {
                stuck += 1.0 / 30.0
            }
        }
    }
    (all, w.mine.as_ref().unwrap().mons.iter().filter(|m| !m.dead).count(), lost, stuck)
}

#[test]
fn he_is_good_and_he_leaves_you_plenty() {
    let (mut all, mut left, mut with, mut without, mut wall) = (0, 0, 0.0, 0.0, 0.0f32);
    // enough floors that one where nobody happens to come near doesn't settle it
    let floors = [8, 12, 27, 33, 47, 52, 68, 73, 86, 93];
    let runs: Vec<_> = std::thread::scope(|s| {
        let one = |f: u32, k: u64| (f, along(f, k, true), along(f, k, false).2);
        let h: Vec<_> = (0..4u64)
            .map(|t| s.spawn(move || floors.iter().enumerate().map(|(k, f)| one(*f, k as u64 * 4 + t + 2)).collect::<Vec<_>>()))
            .collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    for (f, (a, l, hurt, stuck), alone) in runs {
        assert!(l >= a - a / 3, "floor {f}: {l} left of {a}");
        all += a;
        left += l;
        with += hurt;
        wall = wall.max(stuck);
        without += alone
    }
    println!("{left} of {all} left, {with:.0} health lost with him and {without:.0} without");
    assert!(left < all, "he never finished anything: {left} of {all}");
    assert!(with < without * 0.75, "{with} health lost with him, {without} without");
    assert!(wall < 0.2, "{wall} seconds inside a wall")
}

#[test]
fn he_is_met_down_there_now_and_then() {
    let (mut met, mut n) = (0, 0);
    for day in 0..40 {
        let mut w = world(6);
        w.day = day;
        w.min = 800.0;
        for f in [7, 11, 16, 23, 34, 58] {
            n += 1;
            w.enter_floor(f);
            let m = w.mine.as_ref().unwrap();
            let Some(fr) = &m.friend else { continue };
            assert!(fr.part == Part::Met && w.met_on(f, m.kind));
            met += 1;
            // when it's quiet he has something to say
            let at = tile_at(fr.x, fr.y);
            w.mine.as_mut().unwrap().mons.clear();
            (w.p.x, w.p.y) = (fr_x(at) + 14.0, at.1 as f32 * 16.0 + 12.0);
            w.ev.clear();
            assert!(w.friend_near(at));
            w.interact(at);
            assert!(w.ev.iter().any(|e| matches!(e, Ev::Guest(..))))
        }
    }
    assert!(met * 50 > n && met * 5 < n, "{met} times in {n}");
    fn fr_x(t: (i32, i32)) -> f32 {
        t.0 as f32 * 16.0
    }
}

#[test]
fn his_evenings() {
    let mut w = world(4);
    w.seen_events.retain(|e| !e.starts_with("hunter_talk"));
    w.freeze_time = true;
    for (day, talk) in [(0, None), (3, Some(1)), (3, None), (9, Some(2)), (20, Some(3)), (21, None), (40, Some(4)), (41, None)] {
        w.day = day;
        w.min = 1200.0;
        w.lodger = None;
        (w.p.map, w.p.x, w.p.y) = (CORNER.0, CORNER.1 as f32 * 16.0 + 24.0, CORNER.2 as f32 * 16.0 + 13.0);
        run(&mut w, 0.2);
        w.interact((CORNER.1, CORNER.2));
        let id = w.scene.as_ref().unwrap().id.clone();
        assert_eq!(id, talk.map_or("hunter_hire".into(), |k: u32| format!("hunter_talk{k}")), "day {day}");
        say(&mut w, 1)
    }
}

#[test]
fn he_draws_for_a_fight_and_puts_it_away() {
    let mut w = world(3);
    w.freeze_time = true;
    w.deepest = 12;
    w.stats.insert("hunter_hired".into(), w.day + 1);
    w.enter_floor(12);
    assert!(!w.sword_out(), "there is nothing to draw it for yet");
    let m = w.mine.as_mut().unwrap();
    let f = m.friend.as_ref().unwrap();
    (m.mons[0].x, m.mons[0].y) = (f.x, f.y + 30.0);
    let mut out = 0;
    for _ in 0..60 * 30 {
        w.p.health = w.p.max_health;
        w.tick(1.0 / 30.0, &Control::default());
        let swings = w.mine.as_ref().and_then(|m| m.friend.as_ref()).is_some_and(|f| f.swing > 0.0);
        assert!(!swings || w.sword_out(), "he hits with what is in his hand");
        out += w.sword_out() as u32
    }
    assert!(out > 0);
    w.mine.as_mut().unwrap().mons.clear();
    run(&mut w, 3.0);
    assert!(!w.sword_out())
}

#[test]
fn she_has_a_day_too() {
    let mut saw = std::collections::HashSet::new();
    let mut greeted = 0;
    for day in 0..14 {
        let mut w = world(4);
        w.day = day;
        w.min = 400.0;
        (w.p.map, w.p.x, w.p.y) = (MapId::Town, 50.0 * 16.0, 46.0 * 16.0);
        w.freeze_time = true;
        run(&mut w, 0.1);
        assert!(w.ward().is_none(), "she's asleep");
        while w.min < 1420.0 {
            w.pass_time(10.0);
            run(&mut w, 5.0);
            greeted += w.ev.drain(..).filter(|e| matches!(e, Ev::Emote(_, '♥'))).count();
            let Some(n) = w.ward() else { continue };
            let t = n.tile();
            assert!(!static_map(n.map).is_solid(t.0, t.1), "day {day}, {}: she stands in something at {:?} {t:?}", w.min, n.map);
            if n.map == MapId::Town && n.path.is_empty() {
                saw.extend(SIGHTS.iter().position(|k| k.0 == t))
            }
            if n.path.is_empty() && (1260.0..1420.0).contains(&w.min) {
                assert_eq!((n.map, t), (CHAIR.0, (CHAIR.1, CHAIR.2)), "day {day}, {}", w.min)
            }
        }
    }
    assert_eq!(saw.len(), SIGHTS.len(), "{saw:?}");
    assert!(greeted > 8, "{greeted} good mornings")
}

#[test]
fn what_she_says() {
    let mut w = world(4);
    w.freeze_time = true;
    // by each thing that she looks at, once, and then whatever comes into her head
    for (k, (at, _, line)) in SIGHTS.iter().enumerate() {
        for said in [true, false] {
            w.min = 600.0;
            (w.p.map, w.p.x, w.p.y) = (MapId::Town, at.0 as f32 * 16.0 + 24.0, at.1 as f32 * 16.0 + 13.0);
            w.ward = None;
            run(&mut w, 0.1);
            let s = w.ward.as_mut().unwrap();
            (s.n.map, s.n.x, s.n.y) = (MapId::Town, at.0 as f32 * 16.0 + 8.0, at.1 as f32 * 16.0 + 13.0);
            s.n.path.clear();
            w.ev.clear();
            w.interact(*at);
            let heard = w.ev.iter().any(|e| matches!(e, Ev::Guest(WARD, t) if t == line));
            assert_eq!(heard, said, "sight {k}")
        }
    }
    // and five evenings of her own
    w.seen_events.retain(|e| !e.starts_with("morwen_talk"));
    for (day, talk) in [(1, Some(1)), (1, None), (5, Some(2)), (10, Some(3)), (15, Some(4)), (23, Some(5)), (24, None)] {
        w.day = day;
        w.min = 1200.0;
        w.ward = None;
        (w.p.map, w.p.x, w.p.y) = (CHAIR.0, CHAIR.1 as f32 * 16.0 - 8.0, CHAIR.2 as f32 * 16.0 + 13.0);
        run(&mut w, 0.2);
        w.interact((CHAIR.1, CHAIR.2));
        assert_eq!(w.scene.as_ref().map(|s| s.id.clone()), talk.map(|k| format!("morwen_talk{k}")), "day {day}");
        say(&mut w, 1)
    }
}
