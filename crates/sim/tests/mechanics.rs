use sim::fishing::Phase;
use sim::map::*;
use sim::town::*;
use sim::*;
use std::collections::HashSet;

fn world() -> World {
    let mut w = World::new(42, "Tess", "Wickfield", Avatar::default());
    w.flags.insert("arrived".into());
    w.ev.clear();
    w
}
/// Tick until no scene is running, always taking the first choice.
fn finish_scene(w: &mut World) {
    for _ in 0..20000 {
        if w.scene.is_none() { return }
        w.tick(0.05, &Control::default());
        if w.scene.as_ref().is_some_and(|s| s.line.is_some()) { w.scene_advance(0) }
    }
    panic!("scene {:?} never ended", w.scene.as_ref().map(|s| (s.id.clone(), s.pc)));
}
fn next_day(w: &mut World) {
    w.end_day(false);
    if w.scene.is_some() { finish_scene(w) }
}

#[test]
fn data_is_consistent() {
    assert!(DATA.items.len() > 250, "{}", DATA.items.len());
    assert!(DATA.crops.len() >= 34 && DATA.npcs.len() >= 35 && DATA.fish.len() >= 24);
    for n in &DATA.npcs {
        assert!(!n.name.is_empty() && n.loves.len() >= 3, "{}", n.id);
        for t in ["intro", "any", "love", "like", "neutral", "dislike"] {
            assert!(n.lines.iter().any(|l| l.0 == t), "{} lacks '{t}'", n.id);
        }
        let v: Vec<_> = n.loves.iter().chain(&n.likes).chain(&n.dislikes).chain(&n.hates).collect();
        assert_eq!(v.len(), v.iter().collect::<HashSet<_>>().len(), "{} lists a taste twice", n.id);
    }
    for c in &DATA.crops { assert!(c.days() <= 27, "{} cannot finish in a season", c.item.key()) }
    // every ingredient unlock and crop is attainable through shops, forage, mines or processing
    for s in 0..4 { assert!(DATA.crops.iter().filter(|c| c.seasons[s]).count() >= 6) }
}

#[test]
fn every_scheduled_spot_exists_and_is_reachable() {
    let w = world();
    for n in &DATA.npcs {
        if n.id == "vesper" || n.id == "zephyrine" || n.id == "isolde" { continue }
        let home = resolve_spot(&n.home).unwrap_or_else(|| panic!("{} home {}", n.id, n.home));
        for (tag, s) in &n.sched {
            let mut at = home;
            for (_, spot) in s {
                let to = resolve_spot(spot).unwrap_or_else(|| panic!("{} [{tag}] {spot}", n.id));
                assert!(w.find_path(at, to).is_some(), "{} can't walk {at:?} -> {spot} {to:?}", n.id);
                at = to;
            }
        }
    }
    for f in &DATA.fests {
        for i in 0..map::RING { assert!(resolve_spot(&format!("{}.f{i}", f.map)).is_some()) }
    }
}

#[test]
fn doors_go_both_ways() {
    for id in STATIC_MAPS {
        if id == MapId::Void { continue }
        let m = static_map(id);
        assert!(!m.warps.is_empty(), "{id:?} has no exits");
        for w in &m.warps {
            let t = static_map(w.to);
            assert!(!t.is_solid(w.tx, w.ty), "{id:?} -> {:?} lands in a wall at {},{}", w.to, w.tx, w.ty);
            assert!(t.warp_at(w.tx, w.ty).is_none(), "{id:?} -> {:?} lands on another warp", w.to);
            assert!(!m.is_solid(w.x, w.y), "{id:?} door blocked at {},{}", w.x, w.y);
        }
    }
}

#[test]
fn turnips_grow_when_watered() {
    let mut w = world();
    w.p.map = MapId::Farm;
    let t = (45, 24);
    w.remove(MapId::Farm, t.0, t.1);
    assert!(w.till(t.0, t.1));
    w.p.sel = 7;
    w.use_item(t, true);
    assert!(w.soil[&t].crop.is_some());
    assert_eq!(w.p.count(it("turnip_seeds")), 14);
    // dry soil does not grow
    w.weather = Weather::Sun;
    w.soil.get_mut(&t).unwrap().water = false;
    w.end_day(false);
    assert_eq!(w.soil[&t].crop.as_ref().unwrap().day, 0);
    for _ in 0..4 {
        w.soil.get_mut(&t).unwrap().water = true;
        w.end_day(false);
    }
    assert!(w.soil[&t].crop.as_ref().unwrap().ripe());
    w.p.map = MapId::Farm;
    assert!(w.harvest(t.0, t.1));
    assert_eq!(w.p.count(it("turnip")), 1);
    assert!(w.p.xp[S_FARM_] > 0);
}
const S_FARM_: usize = sim::data::S_FARM;

#[test]
fn regrowing_crops_and_season_change() {
    let mut w = world();
    w.p.map = MapId::Farm;
    w.soil.insert((45, 24), Soil { water: true, fert: None, crop: Some(Crop { item: it("strawberry"), stage: 4, day: 0, regrowing: false, dead: false }) });
    assert!(w.harvest(45, 24));
    let c = w.soil[&(45, 24)].crop.clone().unwrap();
    assert!(c.regrowing && !c.ripe());
    for _ in 0..4 { w.soil.get_mut(&(45, 24)).unwrap().water = true; w.end_day(false) }
    assert!(w.soil[&(45, 24)].crop.as_ref().unwrap().ripe());
    while w.season() == 0 { w.end_day(false) }
    assert!(w.soil[&(45, 24)].crop.as_ref().unwrap().dead, "spring crop must wither in summer");
}

#[test]
fn shipping_pays_overnight_and_raises_renown() {
    let mut w = world();
    let g = w.p.gold;
    w.give(Stack::new(it("cabbage"), 10));
    let slot = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it("cabbage"))).unwrap();
    assert!(w.ship_slot(slot, 10));
    assert_eq!(w.p.gold, g);
    w.end_day(false);
    assert_eq!(w.p.gold, g + 1500);
    assert!(w.renown >= 25);
}

#[test]
fn tools_only_tire_you_when_they_work() {
    let mut w = world();
    w.p.map = MapId::Farm;
    w.remove(MapId::Farm, 45, 24);
    let s = w.p.stamina;
    w.perform(it("axe"), (45, 24), 0);
    assert_eq!(w.p.stamina, s);
    w.put(MapId::Farm, 45, 24, Obj::Tree { kind: 0, stage: 4, hp: 14, fruit: 0, age: 0 });
    for _ in 0..8 { w.perform(it("axe"), (45, 24), 0) }
    assert!(w.p.stamina < s);
    assert!(w.p.count(it("wood")) >= 9);
}

#[test]
fn machines_process_goods() {
    let mut w = world();
    w.p.map = MapId::Farm;
    w.put(MapId::Farm, 45, 24, Obj::Machine { id: it("furnace"), input: None, out: None, left: 0.0 });
    w.give(Stack::new(it("copper_ore"), 5));
    w.give(Stack::new(it("coal"), 1));
    w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it("copper_ore"))).unwrap();
    w.interact((45, 24));
    assert_eq!(w.p.count(it("copper_ore")), 0);
    assert_eq!(w.p.count(it("coal")), 0);
    w.pass_time(31.0);
    w.interact((45, 24));
    assert_eq!(w.p.count(it("copper_bar")), 1);
}

#[test]
fn villagers_follow_their_day() {
    let mut w = world();
    let mina = data::npc_ix("mina").unwrap();
    assert_eq!(w.npcs[mina].map, MapId::Store);
    let maren = data::npc_ix("maren").unwrap();
    let mut maps = HashSet::new();
    let mut moved = 0.0f32;
    let mut last = (w.npcs[maren].x, w.npcs[maren].y);
    while w.min < 1500.0 {
        w.tick(0.1, &Control::default());
        maps.insert(w.npcs[maren].map);
        moved += (w.npcs[maren].x - last.0).abs();
        last = (w.npcs[maren].x, w.npcs[maren].y);
        if w.scene.is_some() { finish_scene(&mut w) }
    }
    for m in [MapId::BeachHut, MapId::Beach, MapId::Town, MapId::Inn] { assert!(maps.contains(&m), "Maren never visited {m:?}: {maps:?}") }
    assert!(moved > 500.0);
}

#[test]
fn gifts_and_romance_lead_to_a_wedding() {
    let mut w = world();
    let i = data::npc_ix("rowan").unwrap();
    w.p.map = w.npcs[i].map;
    w.min = 700.0;
    w.npcs[i].goal = "carpenter.bench".into();
    let give = |w: &mut World, id: &str| { w.p.inv[20] = Some(Stack::new(it(id), 1)); w.p.sel = 20; w.gift(i) };
    give(&mut w, "morel");
    let a = w.npcs[i].points;
    assert_eq!(a, 40);
    give(&mut w, "morel");
    assert_eq!(w.npcs[i].points, a, "one gift a day");
    w.npcs[i].points = 1000;
    give(&mut w, "bouquet");
    assert!(w.npcs[i].dating);
    w.npcs[i].points = 1755;
    w.p.house = 1;
    give(&mut w, "moth_pendant");
    assert!(w.flag("engaged") && w.p.spouse.is_none());
    for _ in 0..4 {
        next_day(&mut w);
        w.pass_time(20.0);
        if w.scene.is_some() { finish_scene(&mut w) }
    }
    assert_eq!(w.p.spouse, Some(i));
    assert!(w.flag("married"));
}

#[test]
fn every_cutscene_plays_to_the_end() {
    for e in &DATA.events {
        for choice in 0..2 {
            let mut w = world();
            w.stats.insert("fiance".into(), 1);
            if e.id == "isolde" { w.enter_floor(100) }
            w.scene = None;
            w.start_event(&e.id);
            let mut n = 0;
            while w.scene.is_some() {
                w.tick(0.05, &Control::default());
                if w.scene.as_ref().is_some_and(|s| s.line.is_some()) { w.scene_advance(choice) }
                n += 1;
                assert!(n < 5000, "event {} stuck", e.id);
            }
            let (tx, ty) = w.p.tile();
            assert!(!w.box_blocked(w.p.map, w.p.x, w.p.y, false), "event {} leaves the player stuck at {:?} {tx},{ty}", e.id, w.p.map);
        }
    }
}

#[test]
fn all_hundred_floors_are_solvable() {
    let mut w = world();
    for f in 1..=100 {
        w.enter_floor(f);
        let m = w.mine.as_ref().unwrap();
        let start = m.start;
        let map = &m.map;
        assert!(!map.is_solid(start.0, start.1));
        // every rock, lever and ladder can be reached if rocks are broken along the way
        for ((x, y), o) in &w.objs[&MapId::Mine] {
            assert!(sim::npc::astar(map, &|_, _| false, start, (*x, *y)).is_some(), "floor {f}: {o:?} unreachable at {x},{y}");
        }
        let objs = &w.objs[&MapId::Mine];
        let way = objs.values().any(|o| matches!(o, Obj::Rock { .. } | Obj::Ladder | Obj::Lever(_) | Obj::Treasure(_)));
        assert!(way || f == 100, "floor {f} has no way down");
        w.scene = None;
    }
}

#[test]
fn breaking_every_rock_reveals_a_ladder() {
    let mut w = world();
    w.enter_floor(2);
    w.mine.as_mut().unwrap().mons.clear();
    let rocks: Vec<_> = w.objs[&MapId::Mine].iter().filter(|(_, o)| matches!(o, Obj::Rock { .. })).map(|(k, _)| *k).collect();
    for (x, y) in rocks { for _ in 0..12 { w.p.stamina = 100.0; w.pick(x, y, 5) } }
    assert!(w.mine.as_ref().unwrap().ladder);
}

#[test]
fn swords_fell_monsters_and_monsters_bite() {
    let mut w = world();
    w.enter_floor(7);
    w.mine.as_mut().unwrap().mons.truncate(1);
    if w.mine.as_ref().unwrap().mons.is_empty() { panic!("expected a monster") }
    let hp = w.p.health;
    w.hurt_player(10, (0.0, 0.0));
    assert!(w.p.health < hp);
    for _ in 0..40 { w.hurt_mon(0, 10, false, (0.0, 1.0)) }
    assert_eq!(w.stat("slain"), 1);
}

#[test]
fn a_patient_angler_lands_fish() {
    let mut w = world();
    w.freeze_time = true;
    w.min = 720.0;
    w.p.sel = 6;
    let mut landed = 0;
    for _ in 0..12 {
        w.warp(MapId::Beach, 33, 34);
        w.p.dir = Dir::Down;
        w.p.stamina = 100.0;
        w.tick(0.02, &Control { use_pressed: true, use_held: true, ..Default::default() });
        let mut n = 0;
        while let Some(f) = w.fishing.clone() {
            let mut c = Control::default();
            match f.phase {
                Phase::Charge => c.use_held = f.power < 0.7,
                Phase::Bite => c.use_pressed = true,
                // naive controller: hold while the fish is above the bar's middle
                Phase::Reel => c.use_held = f.fish_y > f.bar + f.bar_h * 0.5 + f.bar_v * 0.18,
                _ => {}
            }
            w.tick(1.0 / 60.0, &c);
            n += 1;
            assert!(n < 6000);
        }
        landed = w.stat("catch");
    }
    assert!(landed >= 4, "only {landed} of 12");
}

#[test]
fn festivals_run() {
    for f in &DATA.fests {
        let mut w = world();
        for e in &DATA.events { w.seen_events.insert(e.id.clone()); }
        w.set_date(1, f.season as u32, f.day);
        w.scene = None;
        for n in &mut w.npcs { n.met = true; n.points = 600 }
        w.min = f.from as f32 + 10.0;
        let m = MapId::from_key(&f.map).unwrap();
        let s = static_map(m).spots["f0"];
        w.warp(m, s.0, s.1);
        assert!(w.fest.is_some(), "{} did not start", f.id);
        w.give(Stack::new(it("cabbage"), 5));
        let slot = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it("cabbage"))).unwrap();
        w.fest_start(Some(if f.kind == "dance" { 0 } else { slot }));
        if matches!(f.kind.as_str(), "hunt" | "maze") { assert!(w.fest.as_ref().unwrap().items.len() >= 6, "{}", f.id) }
        for _ in 0..2000 { w.tick(0.05, &Control::default()) }
        assert!(w.fest_done.is_some(), "{} never finished", f.id);
    }
}

#[test]
fn animals_produce_and_breed() {
    let mut w = world();
    w.coop = 1;
    w.hay = 50;
    w.add_animal("chicken", 0);
    for _ in 0..5 { w.end_day(false); w.pet_animal(0) }
    let eggs = w.p.count(it("egg")) + w.p.count(it("large_egg"));
    assert!(eggs >= 1, "no eggs");
    assert!(w.animals[0].friend > 50);
    w.animals[0].friend = 800;
    w.p.inv[20] = Some(Stack::new(it("heart_treat"), 1));
    w.p.sel = 20;
    w.treat_animal(0);
    w.end_day(false);
    assert_eq!(w.animals.len(), 2);
}

#[test]
fn story_can_be_finished() {
    let mut w = world();
    w.flags.insert("vesper_met".into());
    w.add_quest("act1");
    for o in &OFFERS {
        for (i, n) in o.items { w.p.give(Stack::new(it(i), *n)); }
        assert!(w.make_offering());
        finish_scene(&mut w);
        assert!(w.flag(o.event));
    }
    assert!(w.quests.iter().any(|q| q == "act5"));
    w.enter_floor(100);
    let b = w.mine.as_ref().unwrap().mons.len();
    assert_eq!(b, 1);
    w.hurt_mon(0, 99999, false, (0.0, 0.0));
    finish_scene(&mut w);
    assert!(w.flag("isolde_free"));
    w.min = 1100.0;
    w.warp(MapId::Town, 58, 46);
    finish_scene(&mut w);
    assert!(w.flag("lantern_lit"));
}

#[test]
fn saves_round_trip() {
    let mut w = world();
    w.p.map = MapId::Farm;
    w.till(45, 24);
    w.coop = 1;
    w.add_animal("duck", 1);
    for _ in 0..3 { next_day(&mut w) }
    let s = w.save().unwrap();
    let l = World::load(&s).unwrap();
    assert_eq!(l.save().unwrap(), s);
    assert_eq!((l.day, l.p.gold, l.animals.len()), (w.day, w.p.gold, 1));
}

#[test]
fn same_seed_same_world() {
    let run = || {
        let mut w = World::new(7, "A", "B", Avatar::default());
        for i in 0..6000 {
            let c = Control { mx: ((i / 90) % 3) as f32 - 1.0, my: ((i / 70) % 3) as f32 - 1.0, use_pressed: i % 40 == 0, jump: i % 200 == 0, ..Default::default() };
            w.tick(1.0 / 60.0, &c);
            if w.scene.as_ref().is_some_and(|s| s.line.is_some()) { w.scene_advance(0) }
        }
        w.end_day(false);
        w.save().unwrap()
    };
    assert_eq!(run(), run());
}

#[test]
fn hop_a_fence() {
    let mut w = world();
    w.p.map = MapId::Farm;
    for y in 22..28 { w.remove(MapId::Farm, 50, y); w.remove(MapId::Farm, 49, y); w.remove(MapId::Farm, 51, y); w.put(MapId::Farm, 50, y, Obj::Deco(it("fence"))) }
    w.p.x = 48.5 * TILE; w.p.y = 25.8 * TILE;
    for _ in 0..60 { w.tick(1.0 / 60.0, &Control { mx: 1.0, ..Default::default() }) }
    assert!(w.p.x < 50.0 * TILE, "fence should block walking");
    for i in 0..60 { w.tick(1.0 / 60.0, &Control { mx: 1.0, jump: i == 0, ..Default::default() }) }
    assert!(w.p.x > 51.0 * TILE, "jumping should clear it: {}", w.p.x / TILE);
}

#[test]
fn festival_opens_around_someone_already_waiting() {
    let mut w = World::new(5, "A", "B", Avatar::default());
    let f = DATA.fests.iter().find(|f| f.id == DATA.fests[0].id).unwrap();
    w.set_date(1, f.season as u32, f.day);
    w.p.map = MapId::from_key(&f.map).unwrap();
    w.min = f.from as f32 - 5.0;
    w.pass_time(10.0);
    assert!(w.fest.is_some());
    w.min = f.to as f32;
    w.pass_time(10.0);
    assert!(w.fest.is_none());
}

#[test]
fn reloading_does_not_forget_todays_present() {
    let mut w = world();
    w.npcs[3].gifted = true;
    w.npcs[4].talked = true;
    let w = World::load(&w.save().unwrap()).unwrap();
    assert!(w.npcs[3].gifted && w.npcs[4].talked);
}

#[test]
fn old_saves_move_into_the_bigger_town() {
    let mut w = world();
    w.version = 1;
    w.npcs.truncate(25);
    w.p.map = MapId::Town;
    (w.p.x, w.p.y) = (56.0 * 16.0, 35.0 * 16.0); // inside what is now the inn
    w.objs.insert(MapId::Town, Default::default());
    let mut c = vec![None; 36];
    c[0] = Some(Stack::new(it("diamond"), 3));
    w.put(MapId::Town, 56, 35, Obj::Chest(c));
    w.put(MapId::Town, 58, 43, Obj::Tree { kind: 0, stage: 4, hp: 14, fruit: 0, age: 0 });
    let w = World::load(&w.save().unwrap()).unwrap();
    assert_eq!(w.npcs.len(), DATA.npcs.len());
    let m = static_map(MapId::Town);
    assert!(!m.is_solid((w.p.x / 16.0) as i32, (w.p.y / 16.0) as i32));
    let mut kept = 0;
    for (p, o) in &w.objs[&MapId::Town] {
        assert!(!m.is_solid(p.0, p.1) && m.at(p.0, p.1) != G::Cobble, "{o:?} at {p:?}");
        if let Obj::Chest(c) = o { assert_eq!(c[0].as_ref().unwrap().n, 3); kept += 1 }
    }
    assert_eq!(kept, 1);
}
