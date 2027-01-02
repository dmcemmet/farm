//! A save holds everything: whatever is going on goes on from there.
use sim::data::*;
use sim::map::*;
use sim::world::*;

fn world() -> World {
    let mut w = World::new(5, "Robin", "Wickfield", Avatar::default());
    w.flags.insert("arrived".into());
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.finish_works(&[]);
    w.set_date(1, 0, 9);
    w.weather = Weather::Sun;
    w.min = 660.0;
    w.schedule_npcs();
    w
}
fn run(w: &mut World, secs: f32) {
    for _ in 0..(secs * 60.0) as u32 {
        w.tick(1.0 / 60.0, &Control::default())
    }
}
/// Save and load, and check that nothing changed on the way.
fn again(w: &World) -> World {
    let s = w.save().unwrap();
    let l = World::load(&s).unwrap();
    assert!(l.save().unwrap() == s, "a save changes when loaded");
    l
}

#[test]
fn a_scene_goes_on_from_the_same_line() {
    let mut w = world();
    w.start_event("varley_comes");
    for _ in 0..4 {
        run(&mut w, 12.0);
        w.scene_advance(0)
    }
    run(&mut w, 12.0);
    let l = again(&w);
    let (a, b) = (w.scene.as_ref().unwrap(), l.scene.as_ref().unwrap());
    assert!(a.line.is_some() && a.line == b.line && a.pc == b.pc && a.actors.len() == b.actors.len());
    // and through to the end, with everything it leaves behind
    let end = |mut w: World| {
        for _ in 0..400 {
            if w.scene.is_none() {
                break;
            }
            run(&mut w, 1.0);
            w.scene_advance(0)
        }
        assert!(w.scene.is_none(), "it never ends");
        (w.flags, w.stats, w.quests)
    };
    assert!(end(w) == end(l));
}

#[test]
fn a_talk_goes_on_from_the_same_line() {
    let mut w = world();
    let i = npc_ix("maren").unwrap();
    w.npcs[i].met = true;
    for _ in 0..5 {
        w.talk(i);
        if w.chat.is_some() {
            break;
        }
    }
    assert!(w.chat.as_ref().is_some_and(|c| c.line.is_some()), "she says nothing");
    let mut l = again(&w);
    assert_eq!(l.heard, w.heard);
    for _ in 0..30 {
        let line = |w: &World| w.chat.as_ref().and_then(|c| c.line.clone());
        assert_eq!(line(&w), line(&l));
        w.chat_advance(0);
        l.chat_advance(0)
    }
    assert!(w.npcs[i].points == l.npcs[i].points && w.flags == l.flags);
}

#[test]
fn a_floor_of_the_mine_is_as_you_left_it() {
    let mut w = world();
    w.p.map = MapId::Mountain;
    w.enter_floor(7);
    run(&mut w, 3.0);
    let gone = *w.objs[&MapId::Mine].keys().next().unwrap();
    w.remove(MapId::Mine, gone.0, gone.1);
    let l = again(&w);
    let (a, b) = (w.mine.as_ref().unwrap(), l.mine.as_ref().unwrap());
    assert_eq!((l.p.map, l.p.tile(), b.floor), (MapId::Mine, w.p.tile(), 7));
    assert!(!a.mons.is_empty() && a.mons.len() == b.mons.len());
    assert!((0..a.map.h).all(|y| (0..a.map.w).all(|x| a.map.at(x, y) == b.map.at(x, y))), "another floor");
    assert!(!l.objs[&MapId::Mine].contains_key(&gone));
}

#[test]
fn a_contest_at_a_festival_goes_on() {
    let mut w = world();
    let f = DATA.fests.iter().find(|f| f.kind == "hunt").unwrap();
    w.set_date(1, f.season as u32, f.day);
    w.p.map = MapId::from_key(&f.map).unwrap();
    w.min = f.from as f32 + 5.0;
    w.pass_time(10.0);
    w.fest_start(None);
    w.fest_score(3);
    let l = again(&w);
    let (a, b) = (w.fest.unwrap(), l.fest.unwrap());
    assert!(b.score == 3 && a.active == b.active && a.items == b.items && !b.items.is_empty());
}

#[test]
fn neighbours_and_animals_are_where_they_were() {
    let mut w = world();
    w.coop = 1;
    w.barn = 1;
    w.add_animal("duck", 1);
    w.add_animal("cow", 2);
    w.p.map = MapId::Town;
    run(&mut w, 20.0);
    let l = again(&w);
    assert!(w.npcs.iter().any(|n| !n.path.is_empty()), "nobody is on their way anywhere");
    assert!(w.npcs.iter().zip(&l.npcs).all(|(a, b)| (a.map, a.x, a.y, &a.path) == (b.map, b.x, b.y, &b.path)));
    assert!(w.animals.iter().zip(&l.animals).all(|(a, b)| (a.map, a.x, a.y) == (b.map, b.x, b.y)));
}

#[test]
fn a_save_without_its_moment_still_opens() {
    let mut w = world();
    w.start_event("varley_comes");
    run(&mut w, 5.0);
    w.quests.push("first".into());
    let s = w.save().unwrap();
    let cut = s.find("\n---moment").unwrap();
    // from before there was one; damaged; and from another version of the game
    let old = World::load(&s[..cut]).unwrap();
    assert!(old.scene.is_none() && old.quests == w.quests);
    for bad in [s[..s.len() - 40].to_string(), s.replacen("---moment ", "---moment 9", 1)] {
        let l = World::load(&bad).unwrap();
        assert!(l.scene.is_none() && l.quests == w.quests);
        assert!(!l.seen_events.contains("varley_comes"), "the scene would never be seen");
    }
    // the mine is left by the way you came in
    let mut w = world();
    w.p.map = MapId::Mountain;
    w.enter_floor(7);
    let s = w.save().unwrap();
    let l = World::load(&s[..s.find("\n---moment").unwrap()]).unwrap();
    assert!(l.p.map == MapId::FarmHouse && l.mine.is_none() && !l.objs.contains_key(&MapId::Mine));
}

#[test]
fn saving_is_quick() {
    let mut w = world();
    for x in 30..70 {
        for y in 22..45 {
            w.soil.insert((x, y), Soil { water: true, ..Default::default() });
        }
    }
    // the best of five, since whatever else the machine is doing isn't the save's fault
    let once = || {
        let t = std::time::Instant::now();
        let s = w.save().unwrap();
        (t.elapsed(), s.len() / 1024)
    };
    let (took, size) = (0..5).map(|_| once()).min().unwrap();
    println!("{size} kB in {took:?}");
    // it happens in the middle of play, so it has to fit inside a frame with room to spare
    assert!(took.as_millis() < if cfg!(debug_assertions) { 200 } else { 10 }, "{took:?}")
}

#[test]
fn no_street_lamp_is_lit_or_put_out_by_loading() {
    let mut w = world();
    w.p.map = MapId::Town;
    w.min = sim::lamps::DUSK - 5.0;
    for _ in 0..8 {
        run(&mut w, 15.0);
        let mut l = again(&w);
        assert_eq!(w.lamps.lit, l.lamps.lit);
        run(&mut l, 0.1);
        assert!(l.lamps.lit.len() <= w.lamps.lit.len() + 1, "{:?} then {:?}", w.lamps.lit, l.lamps.lit)
    }
    assert!(!w.lamps.lit.is_empty(), "it never got dark")
}

/// From before there was a fen: two neighbours fewer, and the old wood across the new path.
#[test]
fn a_save_from_before_the_fen() {
    let mut w = world();
    w.version = 12;
    w.npcs.truncate(41);
    w.objs.remove(&MapId::Fen);
    let on = (59, 50);
    w.objs.get_mut(&MapId::Forest).unwrap().insert(on, Obj::Twig);
    w.objs.get_mut(&MapId::Forest).unwrap().insert((58, 51), Obj::Twig);
    let points: Vec<i32> = w.npcs.iter().map(|n| n.points).collect();
    w.p.map = MapId::Forest;
    (w.p.x, w.p.y) = (59.0 * 16.0 + 8.0, 50.0 * 16.0 + 12.0);
    let l = World::load(&w.save().unwrap()).unwrap();
    let wood = static_map(MapId::Forest);
    let home = sim::npc::astar(wood, &|x, y| l.tile_blocked(MapId::Forest, x, y, false), l.p.tile(), (41, 30));
    assert!(l.p.map == MapId::Forest && home.is_some(), "shut in behind the hurdle at {:?}", l.p.tile());
    assert_eq!(l.npcs.len(), DATA.npcs.len());
    assert!(l.npcs.iter().zip(&points).all(|(n, p)| n.points == *p));
    assert!(l.obj(MapId::Forest, on.0, on.1).is_none() && l.obj(MapId::Forest, 58, 51).is_none());
    assert!(l.objs.get(&MapId::Fen).is_some_and(|o| !o.is_empty()));
    again(&l);
}

/// From 0.8: Reedmere has had its boat, nobody knows about the drains, and there's a willow where the grating is.
#[test]
fn a_save_from_before_the_drains() {
    let mut w = world();
    let (x, y) = sim::map::fen::CULVERT;
    let trunk = (0..2).flat_map(|a| (0..2).map(move |b| (x + a, y + b)));
    for p in trunk.clone() {
        w.objs.entry(MapId::Fen).or_default().insert(p, Obj::Tree { kind: 4, stage: 4, hp: 14, fruit: 0, age: 0 });
    }
    w.version = 13;
    w.flags.extend(["fen_open", "fen_done"].map(String::from));
    for m in [MapId::Fen, MapId::Farm] {
        w.p.map = m;
        let l = World::load(&w.save().unwrap()).unwrap();
        assert!(trunk.clone().all(|p| !static_map(MapId::Fen).is_solid(p.0, p.1) || l.obj(MapId::Fen, p.0, p.1).is_none()));
        assert!(!l.in_drains() && !l.flag("fen_low"));
        again(&l);
    }
    // and one that was written after the water went
    w.flags.extend(["sluice_open", "sluice_shut", "fen_low"].map(String::from));
    w.p.map = MapId::Fen;
    let l = World::load(&w.save().unwrap()).unwrap();
    assert_eq!(l.map(MapId::Fen).style, "low");
    again(&l);
}

#[test]
fn a_save_from_before_the_furniture() {
    for level in 0..3 {
        let mut w = world();
        w.p.house = level;
        // chests on every bit of floor there was, and more of them all over Reedmere
        for (id, step) in [(MapId::FarmHouse, 2), (MapId::Fen, 5)] {
            let (mw, mh) = (w.map(id).w, w.map(id).h);
            for (x, y) in (1..mh - 1).step_by(step).flat_map(|y| (1..mw - 1).step_by(step).map(move |x| (x, y))) {
                let wall = id == MapId::FarmHouse && w.map(id).at(x, y).solid();
                if !wall {
                    w.objs.entry(id).or_default().insert((x, y), Obj::Chest(vec![None; 4]));
                }
            }
        }
        let count = |w: &World, id| w.objs[&id].values().filter(|o| o.placed()).count();
        let had = [MapId::FarmHouse, MapId::Fen].map(|m| count(&w, m));
        w.version = 14;
        let l = World::load(&w.save().unwrap()).unwrap();
        assert_eq!(had, [MapId::FarmHouse, MapId::Fen].map(|m| count(&l, m)), "house {level}: something was lost");
        for id in [MapId::FarmHouse, MapId::Fen] {
            for (x, y) in l.objs[&id].iter().filter(|o| o.1.placed()).map(|o| *o.0) {
                assert!(!l.map(id).is_solid(x, y), "{id:?} {x},{y}: a chest in the furniture");
            }
        }
    }
}
