//! The rules of the farm, one at a time: crops, tools, animals, machines, fishing, shops and the mine.
use sim::fishing::Phase;
use sim::map::*;
use sim::town::*;
use sim::*;
use std::collections::HashSet;

fn world() -> World {
    let mut w = World::new(42, "Tess", "Wickfield", Avatar::default());
    w.outfit();
    w.flags.insert("arrived".into());
    w.ev.clear();
    w
}
/// Tick until no scene is running, always taking the first choice.
fn finish_scene(w: &mut World) {
    for _ in 0..20000 {
        if w.scene.is_none() {
            return;
        }
        w.tick(0.05, &Control::default());
        if w.scene.as_ref().is_some_and(|s| s.line.is_some()) {
            w.scene_advance(0)
        }
    }
    panic!("scene {:?} never ended", w.scene.as_ref().map(|s| (s.id.clone(), s.pc)));
}
/// Walk over whatever has come loose.
fn collect(w: &mut World) {
    while let Some(d) = w.drops.iter().find(|d| d.map == w.p.map).cloned() {
        let n = w.drops.len();
        (w.p.x, w.p.y) = (d.x, d.y + 2.0);
        for _ in 0..60 {
            w.tick(1.0 / 60.0, &Control::default())
        }
        assert!(w.drops.len() < n, "{} stayed on the ground", d.what.id.key())
    }
}
fn next_day(w: &mut World) {
    w.end_day(false);
    if w.scene.is_some() {
        finish_scene(w)
    }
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
    for c in &DATA.crops {
        assert!(c.days() <= 27, "{} cannot finish in a season", c.item.key())
    }
    // every ingredient unlock and crop is attainable through shops, forage, mines or processing
    for s in 0..4 {
        assert!(DATA.crops.iter().filter(|c| c.seasons[s]).count() >= 6)
    }
}

#[test]
fn every_scheduled_spot_exists_and_is_reachable() {
    let mut w = world();
    w.finish_reed();
    let mut lost = vec![];
    for n in &DATA.npcs {
        if matches!(n.id.as_str(), "vesper" | "zephyrine" | "isolde" | "varley") {
            continue;
        }
        let home = resolve_spot(&n.home).unwrap_or_else(|| panic!("{} home {}", n.id, n.home));
        for (tag, s) in &n.sched {
            let mut at = home;
            for (_, spot) in s {
                let to = resolve_spot(spot).unwrap_or_else(|| panic!("{} [{tag}] {spot}", n.id));
                if w.find_path(at, to).is_none() {
                    lost.push(format!("{} can't walk {at:?} -> {spot} {to:?}", n.id))
                }
                at = to;
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
    for f in &DATA.fests {
        for i in 0..map::RING {
            assert!(resolve_spot(&format!("{}.f{i}", f.map)).is_some())
        }
    }
}

#[test]
fn doors_go_both_ways() {
    for id in STATIC_MAPS {
        if matches!(id, MapId::Void | MapId::LostOffice) {
            continue;
        }
        let m = static_map(id);
        assert!(!m.warps.is_empty(), "{id:?} has no exits");
        for w in &m.warps {
            let t = static_map(w.to);
            assert!(!t.is_solid(w.tx, w.ty), "{id:?} -> {:?} lands in a wall at {},{}", w.to, w.tx, w.ty);
            assert!(t.warp_at(w.tx, w.ty).is_none(), "{id:?} -> {:?} lands on another warp", w.to);
            // two of the doors in Reedmere are nailed up until the houses are mended
            let m = if matches!(w.to, MapId::BlueDoor | MapId::Withys) { map::low_fen(12) } else { m };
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
    collect(&mut w);
    assert_eq!(w.p.count(it("turnip")), 1);
    assert!(w.p.xp[S_FARM_] > 0);
}

#[test]
fn the_can_runs_dry_and_fills_at_water() {
    let mut w = world();
    w.weather = Weather::Sun;
    w.p.map = MapId::Farm;
    let (can, t) = (it("can"), (45, 24));
    w.remove(MapId::Farm, t.0, t.1);
    w.till(t.0, t.1);
    w.soil.get_mut(&t).unwrap().water = false;
    assert_eq!(w.p.water, w.can_holds());
    w.p.water = 1;
    w.perform(can, t, 0);
    assert!(w.soil[&t].water && w.p.water == 0);
    // watering what's already wet costs nothing, and an empty can does nothing
    w.soil.get_mut(&t).unwrap().water = false;
    w.swing(can, t, 0);
    assert!(w.p.act.is_none(), "poured from an empty can");
    w.perform(can, t, 0);
    assert!(!w.soil[&t].water);
    // the well fills it, whatever is in hand; the pond only with the can out
    let (well, pond) = ((32, 19), (9, 47));
    w.p.sel = 0;
    assert_eq!(w.hint(well).as_deref(), Some("Fill the Can"));
    assert_ne!(w.hint(pond).as_deref(), Some("Fill the Can"));
    w.interact(well);
    assert_eq!(w.p.water, w.can_holds());
    assert_eq!(w.hint(well).as_deref(), Some("Look"));
    w.p.water = 3;
    w.swing(can, pond, 0);
    assert_eq!(w.p.water, w.can_holds());
    // better metal holds more, and it comes back from the smith full
    w.p.upgrading = Some(("can".into(), w.day + 1));
    w.end_day(false);
    assert!(w.p.water == w.can_holds() && w.can_holds() > sim::player::CAN[0]);
}
const S_FARM_: usize = sim::data::S_FARM;

#[test]
fn regrowing_crops_and_season_change() {
    let mut w = world();
    w.p.map = MapId::Farm;
    w.soil.insert(
        (45, 24),
        Soil {
            water: true,
            fert: None,
            crop: Some(Crop { item: it("strawberry"), stage: 4, day: 0, regrowing: false, dead: false }),
            wild: 0,
        },
    );
    assert!(w.harvest(45, 24));
    let c = w.soil[&(45, 24)].crop.clone().unwrap();
    assert!(c.regrowing && !c.ripe());
    for _ in 0..4 {
        w.soil.get_mut(&(45, 24)).unwrap().water = true;
        w.end_day(false)
    }
    assert!(w.soil[&(45, 24)].crop.as_ref().unwrap().ripe());
    while w.season() == 0 {
        w.end_day(false)
    }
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
    for _ in 0..8 {
        w.perform(it("axe"), (45, 24), 0)
    }
    assert!(w.p.stamina < s);
    assert_eq!(w.p.count(it("wood")), 0);
    collect(&mut w);
    assert!(w.p.count(it("wood")) >= 9);
}

#[test]
fn what_comes_loose_waits_until_there_is_room() {
    let mut w = world();
    w.p.map = MapId::Farm;
    w.freeze_time = true;
    w.remove(MapId::Farm, 45, 24);
    w.put(MapId::Farm, 45, 24, Obj::Rock { kind: 0, hp: 1 });
    // a bag full of odds and ends
    for (i, s) in w.p.inv.iter_mut().enumerate() {
        *s = Some(Stack { q: 3, ..Stack::new(ItemId(i as u16), 1) })
    }
    (w.p.x, w.p.y) = (45.5 * 16.0, 25.6 * 16.0);
    w.pick(45, 24, 0, false);
    w.drops.truncate(1); // only ever room for one kind of thing
    let lying: u32 = w.drops.iter().map(|d| d.what.n).sum();
    assert!(lying >= 1);
    let stand = |w: &mut World| {
        let mut told = 0;
        for _ in 0..180 {
            w.tick(1.0 / 60.0, &Control::default());
            told += w.ev.drain(..).filter(|e| matches!(e, Ev::Toast(s) if s.contains("full"))).count()
        }
        told
    };
    let told = stand(&mut w);
    assert!(told <= 1, "said {told} times");
    assert_eq!(w.drops.iter().map(|d| d.what.n).sum::<u32>(), lying);
    assert!(w.ship.is_empty());
    // it is still there next time, and a place in the bag is enough
    let text = w.save().unwrap();
    let mut w = World::load(&text).unwrap();
    w.freeze_time = true;
    w.p.inv[20] = None;
    collect(&mut w);
    assert!(w.p.inv[20].is_some());
    assert_eq!(w.drops.len(), 0);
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
        if w.scene.is_some() {
            finish_scene(&mut w)
        }
    }
    for m in [MapId::BeachHut, MapId::Beach, MapId::Town, MapId::Inn] {
        assert!(maps.contains(&m), "Maren never visited {m:?}: {maps:?}")
    }
    assert!(moved > 500.0);
}

#[test]
fn gifts_and_romance_lead_to_a_wedding() {
    let mut w = world();
    let i = data::npc_ix("rowan").unwrap();
    w.p.map = w.npcs[i].map;
    w.min = 700.0;
    w.npcs[i].goal = "carpenter.bench".into();
    let give = |w: &mut World, id: &str| {
        w.p.inv[20] = Some(Stack::new(it(id), 1));
        w.p.sel = 20;
        w.gift(i)
    };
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
    // "In three days. I can't wait."
    while w.chat.is_some() {
        w.chat_advance(0)
    }
    for _ in 0..4 {
        next_day(&mut w);
        // not before seven
        w.min = 420.0;
        w.pass_time(20.0);
        if w.scene.is_some() {
            finish_scene(&mut w)
        }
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
            if e.id == "isolde" {
                w.enter_floor(100)
            }
            w.scene = None;
            w.start_event(&e.id);
            let mut n = 0;
            while w.scene.is_some() {
                w.tick(0.05, &Control::default());
                if w.scene.as_ref().is_some_and(|s| s.line.is_some()) {
                    w.scene_advance(choice)
                }
                n += 1;
                assert!(n < 5000, "event {} stuck", e.id);
            }
            let (tx, ty) = w.p.tile();
            assert!(
                !w.box_blocked(w.p.map, w.p.x, w.p.y, false),
                "event {} leaves the player stuck at {:?} {tx},{ty}",
                e.id,
                w.p.map
            );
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
    for (x, y) in rocks {
        for _ in 0..12 {
            w.p.stamina = 100.0;
            w.pick(x, y, 5, false)
        }
    }
    assert!(w.mine.as_ref().unwrap().ladder);
}

#[test]
fn swords_fell_monsters_and_monsters_bite() {
    let mut w = world();
    w.enter_floor(7);
    w.mine.as_mut().unwrap().mons.truncate(1);
    if w.mine.as_ref().unwrap().mons.is_empty() {
        panic!("expected a monster")
    }
    let hp = w.p.health;
    w.hurt_player(10, (0.0, 0.0));
    assert!(w.p.health < hp);
    for _ in 0..40 {
        w.hurt_mon(0, 10, false, (0.0, 1.0))
    }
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
                Phase::Reel => {
                    // reel while it rests, and lean against it when it runs
                    c.use_held = !f.ease();
                    let (x, y) = f.across();
                    (c.mx, c.my) = (x * f.against(), y * f.against())
                }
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
fn a_fish_is_played_not_dragged() {
    // how each way of going about it does against an easy fish and a hard one
    let fight = |difficulty: u32, how: &dyn Fn(&sim::fishing::Fishing, &mut Control)| {
        let fish = (0..DATA.fish.len()).min_by_key(|i| DATA.fish[*i].difficulty.abs_diff(difficulty)).unwrap();
        let (mut won, mut time, mut perfect) = (0, 0, 0);
        for seed in 0..40 {
            let mut w = World::new(seed, "A", "B", Avatar::default());
            w.outfit();
            w.scene = None;
            w.freeze_time = true;
            w.warp(MapId::Beach, 33, 34);
            w.p.dir = Dir::Down;
            w.begin_cast();
            let f = w.fishing.as_mut().unwrap();
            (f.phase, f.fish, f.t) = (Phase::Reel, fish, 0.0);
            f.cast = (f.from.0, f.from.1 + 60.0);
            for n in 0..6000 {
                let Some(f) = w.fishing.clone() else { break };
                if f.phase == Phase::Caught {
                    won += 1;
                    time += n;
                    perfect += f.perfect as u32;
                    break;
                }
                let mut c = Control::default();
                how(&f, &mut c);
                w.tick(1.0 / 60.0, &c)
            }
        }
        (won, time as f32 / 60.0 / (won as f32).max(1.0), perfect)
    };
    let hold = |_: &sim::fishing::Fishing, c: &mut Control| c.use_held = true;
    let ease = |f: &sim::fishing::Fishing, c: &mut Control| c.use_held = !f.ease();
    let play = |f: &sim::fishing::Fishing, c: &mut Control| {
        c.use_held = !f.ease();
        c.mx = f.against()
    };
    let v: Vec<_> = [15, 50, 90].iter().map(|d| (fight(*d, &hold), fight(*d, &ease), fight(*d, &play))).collect();
    println!("{v:?}");
    assert!(v[2].0 .0 < 8, "just holding on shouldn't land a hard fish: {v:?}");
    assert!(v[0].1 .0 > 36 && v[1].1 .0 > 28, "easing off is enough for most fish: {v:?}");
    assert!(v[2].2 .0 > 34, "a beginner who does it all right can land anything: {v:?}");
    assert!(v[2].2 .1 < v[2].1 .1 || v[2].1 .0 < v[2].2 .0, "leaning has to be worth it: {v:?}");
    assert!((2.0..9.0).contains(&v[0].2 .1) && v[2].2 .1 < 22.0, "too quick or too slow: {v:?}");
}

#[test]
fn festivals_run() {
    for f in &DATA.fests {
        let mut w = world();
        for e in &DATA.events {
            w.seen_events.insert(e.id.clone());
        }
        w.set_date(1, f.season as u32, f.day);
        w.scene = None;
        for n in &mut w.npcs {
            n.met = true;
            n.points = 600
        }
        w.min = f.from as f32 + 10.0;
        let m = MapId::from_key(&f.map).unwrap();
        let s = static_map(m).spots["f0"];
        w.warp(m, s.0, s.1);
        assert!(w.fest.is_some(), "{} did not start", f.id);
        w.give(Stack::new(it("cabbage"), 5));
        let slot = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it("cabbage"))).unwrap();
        w.fest_start(Some(if f.kind == "dance" { 0 } else { slot }));
        if matches!(f.kind.as_str(), "hunt" | "maze") {
            assert!(w.fest.as_ref().unwrap().items.len() >= 6, "{}", f.id)
        }
        for _ in 0..2000 {
            w.tick(0.05, &Control::default())
        }
        assert!(w.fest_done.is_some(), "{} never finished", f.id);
    }
}

#[test]
fn animals_produce_and_breed() {
    let mut w = world();
    w.coop = 1;
    w.hay = 50;
    w.add_animal("chicken", 0);
    for _ in 0..5 {
        w.end_day(false);
        w.pet_animal(0)
    }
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
        for (i, n) in o.items {
            w.p.give(Stack::new(it(i), *n));
        }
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
    for _ in 0..3 {
        next_day(&mut w)
    }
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
            let c = Control {
                mx: ((i / 90) % 3) as f32 - 1.0,
                my: ((i / 70) % 3) as f32 - 1.0,
                use_pressed: i % 40 == 0,
                jump: i % 200 == 0,
                ..Default::default()
            };
            w.tick(1.0 / 60.0, &c);
            if w.scene.as_ref().is_some_and(|s| s.line.is_some()) {
                w.scene_advance(0)
            }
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
    for y in 22..28 {
        w.remove(MapId::Farm, 50, y);
        w.remove(MapId::Farm, 49, y);
        w.remove(MapId::Farm, 51, y);
        w.put(MapId::Farm, 50, y, Obj::Deco(it("fence")))
    }
    w.p.x = 48.5 * TILE;
    w.p.y = 25.8 * TILE;
    for _ in 0..60 {
        w.tick(1.0 / 60.0, &Control { mx: 1.0, ..Default::default() })
    }
    assert!(w.p.x < 50.0 * TILE, "fence should block walking");
    for i in 0..60 {
        w.tick(1.0 / 60.0, &Control { mx: 1.0, jump: i == 0, ..Default::default() })
    }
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
        if let Obj::Chest(c) = o {
            assert_eq!(c[0].as_ref().unwrap().n, 3);
            kept += 1
        }
    }
    assert_eq!(kept, 1);
}

#[test]
fn nothing_is_walled_up_in_the_terrace() {
    let mut w = world();
    w.version = 7;
    w.p.map = MapId::Town;
    (w.p.x, w.p.y) = (43.5 * 16.0, 36.5 * 16.0); // grass once, and now the clinic
    let mut c = vec![None; 36];
    c[0] = Some(Stack::new(it("diamond"), 3));
    w.put(MapId::Town, 49, 36, Obj::Chest(c.clone()));
    w.put(MapId::Town, 46, 39, Obj::Chest(c.clone()));
    w.put(MapId::Town, 78, 35, Obj::Chest(c.clone())); // the pond
    w.put(MapId::Town, 64, 70, Obj::Chest(c));
    w.put(MapId::Town, 47, 40, Obj::Weed(0));
    let w = World::load(&w.save().unwrap()).unwrap();
    let m = static_map(MapId::Town);
    assert!(!m.is_solid((w.p.x / 16.0) as i32, (w.p.y / 16.0) as i32));
    assert!(w.find_path((MapId::Town, (w.p.x / 16.0) as i32, (w.p.y / 16.0) as i32), (MapId::Town, 58, 46)).is_some());
    let chests: Vec<_> = w.objs[&MapId::Town].iter().filter(|(_, o)| matches!(o, Obj::Chest(_))).map(|(p, _)| *p).collect();
    assert!(chests.len() == 4 && chests.iter().all(|p| !m.is_solid(p.0, p.1) && m.at(p.0, p.1) != G::Water), "{chests:?}");
    assert!(!chests.contains(&(46, 39)), "a chest is blocking the post office");
    assert!(w.obj(MapId::Town, 47, 40).is_none());
}

#[test]
fn nothing_is_lost_when_the_rooms_are_laid_out_afresh() {
    let mut w = world();
    w.version = 8;
    w.p.map = MapId::Store;
    (w.p.x, w.p.y) = (22.5 * 16.0, 4.5 * 16.0); // a bedroom once, and now outside the building
    let mut c = vec![None; 36];
    c[0] = Some(Stack::new(it("diamond"), 3));
    let put = [
        (MapId::Store, 24, 8),
        (MapId::Clinic, 6, 12), // the way through to the back
        (MapId::Coop, 3, 2),    // the nest boxes
        (MapId::Barn, 5, 3),
        (MapId::Smithy, 8, 5),
        (MapId::Beach, 40, 42), // past the new edge of the sea
        (MapId::Tearoom, 7, 22),
    ];
    for (m, x, y) in put {
        w.put(m, x, y, Obj::Chest(c.clone()))
    }
    let w = World::load(&w.save().unwrap()).unwrap();
    assert!(!static_map(MapId::Store).is_solid((w.p.x / 16.0) as i32, (w.p.y / 16.0) as i32));
    for (m, ..) in put {
        let map = static_map(m);
        let at: Vec<_> = w.objs[&m].iter().filter(|(_, o)| matches!(o, Obj::Chest(_))).map(|(p, _)| *p).collect();
        assert!(at.len() == 1 && map.inside(at[0].0, at[0].1) && !map.is_solid(at[0].0, at[0].1), "{m:?} {at:?}");
        let door = map.warps[0].clone();
        assert!((door.x - at[0].0).abs() + (door.y - at[0].1).abs() > 1, "{m:?} is blocked by {at:?}");
    }
}

#[test]
fn the_village_mends_itself_one_job_at_a_time() {
    use sim::works::*;
    let mut w = world();
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.flags.insert("works_begun".into());
    w.day = 5;
    let folk: Vec<usize> = SITES.iter().flat_map(|s| s.folk).map(|f| sim::data::npc_ix(f).unwrap()).collect();
    assert!(folk.len() >= 7 && folk.iter().all(|i| w.npc_hidden(*i)));
    let door = |m: MapId| static_map(MapId::Town).warps.iter().find(|k| k.to == m).map(|k| (k.x, k.y)).unwrap();
    for s in &SITES {
        // held back until the town has grown enough
        w.renown = RANKS[s.rank as usize - 1].1;
        for _ in 0..=REST {
            w.end_day(false)
        }
        assert_eq!(w.current_work().map(|k| k.id), Some(s.id));
        assert!(w.quests.contains(&format!("work_{}", s.id)));
        assert!(w.work_sign(MapId::Town, s.sign.0, s.sign.1) && w.tile_blocked(MapId::Town, s.sign.0, s.sign.1, false));
        if let Some(m) = s.shut {
            let d = door(m);
            assert!(w.shut(m) && w.tile_blocked(MapId::Town, d.0, d.1, false), "{} was open", s.id)
        }
        w.p.gold = 0;
        w.p.inv.iter_mut().for_each(|s| *s = None);
        assert!(!w.give_to_work(s.id), "took something from an empty bag");
        // half now, half later
        for (k, n) in s.needs {
            w.p.inv[20] = Some(Stack::new(it(k), n / 2));
            w.give_to_work(s.id);
        }
        assert_eq!(w.stage(s.id), Stage::Broken);
        w.p.gold = 50_000;
        for (k, n) in s.needs {
            w.p.inv[20] = Some(Stack::new(it(k), n + 7));
            w.give_to_work(s.id);
            assert_eq!(w.p.count(it(k)), 7 + n / 2, "{k} was not given back");
            w.p.inv[20] = None
        }
        assert_eq!(w.p.gold, 50_000 - s.gold as i64);
        assert_eq!(w.stage(s.id), Stage::Raising);
        let left = |w: &World| w.works[s.id].ready.unwrap() - w.day;
        let a = left(&w);
        w.p.stamina = 100.0;
        if a > 1 {
            assert!(w.help_with_work(s.id) && left(&w) == a - 1 && !w.help_with_work(s.id));
        }
        let mut nights = 0;
        while w.stage(s.id) != Stage::Done {
            w.end_day(false);
            nights += 1;
            assert!(nights <= s.days + 1)
        }
        if let Some(m) = s.shut {
            let d = door(m);
            assert!(!w.shut(m) && !w.tile_blocked(MapId::Town, d.0, d.1, false))
        }
        assert!(w.quests_done.contains(&format!("work_{}", s.id)), "{} never thanked anyone", s.id);
        for f in s.folk {
            let i = sim::data::npc_ix(f).unwrap();
            assert!(!w.npc_hidden(i) && w.npcs[i].map != MapId::Void, "{f} never came")
        }
        let w2 = World::load(&w.save().unwrap()).unwrap();
        assert_eq!(w2.stage(s.id), Stage::Done);
    }
    assert!(w.current_work().is_none());
}

#[test]
fn nobody_visits_a_ruin() {
    let mut w = world();
    for day in 0..28 {
        w.day = day;
        for h in 6..25 {
            w.min = h as f32 * 60.0;
            w.schedule_npcs();
            for (i, n) in w.npcs.iter().enumerate() {
                if w.npc_hidden(i) {
                    continue;
                }
                let m = MapId::from_key(n.goal.split('.').next().unwrap()).unwrap();
                assert!(!w.shut(m), "{} is off to {} on day {day}", DATA.npcs[i].id, n.goal);
            }
        }
    }
}

#[test]
fn builders_turn_up_for_work() {
    let mut w = world();
    for s in &sim::works::SITES {
        w.finish_works(&[s.id]);
        w.works.insert(s.id.into(), sim::works::Work { given: vec![], ready: Some(99), helped: None, done: false });
        w.day = 7;
        w.weather = Weather::Sun;
        w.min = 600.0;
        w.schedule_npcs();
        for n in ["rowan", "jory"] {
            let n = &w.npcs[sim::data::npc_ix(n).unwrap()];
            assert!(n.goal.starts_with("town.work_") && n.path.len() > 3, "{}: {} by {} steps", s.id, n.goal, n.path.len());
        }
        w.flags.remove(&format!("built_{}", s.id));
        w.place_npcs_for_day();
    }
}

#[test]
fn villages_from_older_saves_stay_standing() {
    let mut w = world();
    w.version = 2;
    let w = World::load(&w.save().unwrap()).unwrap();
    assert!(!w.shut(MapId::Tearoom) && !w.npc_hidden(sim::data::npc_ix("wren").unwrap()));
    assert!(w.shut(MapId::Bakery));
}

#[test]
fn the_farm_is_put_back_together_by_hand() {
    use sim::player::*;
    use sim::works::*;
    let mut w = World::new(9, "Tess", "Wickfield", Avatar::default());
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.ev.clear();
    let top = w.p.max_stamina;
    assert!(!w.order_build("coop") && !w.buy_animal("chicken") && w.tile_blocked(MapId::Farm, COOP_DOOR.0, COOP_DOOR.1, false));
    for s in &FARM {
        let at = match s.id {
            "coop" => COOP_DOOR,
            "barn" => BARN_DOOR,
            "roof" => (42, 18),
            _ => s.sign,
        };
        let found = w.work_at(s.map, at.0, at.1).unwrap();
        assert_eq!(found.id, s.id);
        w.look_at_work(found);
        assert!(w.quests.contains(&format!("work_{}", s.id)));
        w.p.gold = s.gold as i64;
        w.p.inv.iter_mut().for_each(|s| *s = None);
        for (i, (k, n)) in s.needs.iter().enumerate() {
            w.p.inv[20 + i] = Some(Stack::new(it(k), *n))
        }
        assert!(w.give_to_work(s.id) && w.prop_stage(s.map, s.prop) == Stage::Raising);
        w.day = w.day / 7 * 7;
        w.works.get_mut(s.id).unwrap().ready = Some(w.day + 2);
        w.weather = Weather::Sun;
        w.min = 600.0;
        w.schedule_npcs();
        let rowan = &w.npcs[sim::data::npc_ix("rowan").unwrap()];
        assert!(rowan.goal.starts_with("farm.work_") && rowan.path.len() > 3, "{} {}", rowan.goal, rowan.path.len());
        for _ in 0..2 {
            w.end_day(false)
        }
        assert_eq!(w.stage(s.id), Stage::Done);
        assert!(w.quests_done.contains(&format!("work_{}", s.id)));
    }
    assert!(w.coop == 1 && w.barn == 1 && w.p.max_stamina == top + 30.0);
    assert!(
        !w.tile_blocked(MapId::Farm, COOP_DOOR.0, COOP_DOOR.1, false)
            && !w.tile_blocked(MapId::Farm, BARN_DOOR.0, BARN_DOOR.1, false)
    );
    w.p.gold = 90_000;
    assert!(w.buy_animal("chicken") && build_cost_known(&w));
}
fn build_cost_known(w: &World) -> bool {
    ["coop", "barn", "farmhouse"].iter().all(|k| sim::town::build_cost(w, k).is_some())
}

#[test]
fn belongings_are_cleared_out_of_the_ruins_plots() {
    let mut w = world();
    w.version = 2;
    let chests =
        |w: &World| w.objs[&MapId::Farm].iter().filter(|(_, o)| matches!(o, Obj::Chest(_))).map(|(p, _)| *p).collect::<Vec<_>>();
    let before = chests(&w).len();
    for p in [(56, 14), (64, 13), (70, 16)] {
        w.put(MapId::Farm, p.0, p.1, Obj::Chest(vec![Some(Stack::new(it("wood"), 5))]))
    }
    let w = World::load(&w.save().unwrap()).unwrap();
    assert_eq!(chests(&w).len(), before + 3);
    assert!(chests(&w).iter().all(|p| !w.farm_building_blocks(p.0, p.1)));
}

#[test]
fn the_square_is_square_and_open_on_every_side() {
    let m = static_map(MapId::Town);
    let p = m.props.iter().find(|p| p.kind == "plaza").unwrap();
    let f = m.props.iter().find(|p| p.kind == "fountain").unwrap();
    assert_eq!(p.w, p.h);
    // to the nearest half tile
    assert!(
        ((p.x * 2 + p.w) - (f.x * 2 + f.w)).abs() <= 1 && ((p.y * 2 + p.h) - (f.y * 2 + f.h)).abs() <= 1,
        "the fountain is off centre"
    );
    for y in p.y..p.y + p.h {
        for x in p.x..p.x + p.w {
            assert_eq!(m.at(x, y), G::Cobble)
        }
    }
    let w = world();
    for to in [(3, 43), (58, 86), (70, 3), (90, 50), (45, 52), (78, 58)] {
        assert!(w.find_path((MapId::Town, 58, 46), (MapId::Town, to.0, to.1)).is_some(), "no way from the square to {to:?}");
    }
}

/// Follow every neighbour through whole weeks, step by step, and check that they really go where their day says.
#[test]
fn everyone_keeps_to_their_day_for_weeks_on_end() {
    let mut trouble: Vec<String> = vec![];
    for (year, season, dom, mended) in [(1, 0, 8, false), (1, 1, 15, true), (2, 2, 8, true), (3, 3, 15, true), (5, 0, 22, true)] {
        let mut w = world();
        for e in &DATA.events {
            w.seen_events.insert(e.id.clone());
        }
        for f in ["arrived", "vesper_met", "works_begun"] {
            w.flags.insert(f.into());
        }
        if mended {
            w.finish_works(&[]);
            for f in ["lantern_lit", "varley_here", "varley_over", "varley_named"] {
                w.flags.insert(f.into());
            }
        } else {
            w.flags.insert("varley_here".into());
        }
        w.set_date(year, season, dom);
        // nobody to stop and chat to: the player stays in bed
        w.p.map = MapId::FarmHouse;
        let n = w.npcs.len();
        let mut walked = vec![0.0f32; n];
        let mut seen: Vec<HashSet<String>> = vec![HashSet::new(); n];
        for _ in 0..7 {
            w.place_npcs_for_day();
            let day = w.day;
            let (mut goal, mut since, mut got): (Vec<String>, Vec<f32>, Vec<bool>) =
                (w.npcs.iter().map(|n| n.goal.clone()).collect(), vec![w.min; n], vec![false; n]);
            while w.day == day && w.min < 1545.0 {
                let before: Vec<_> = w.npcs.iter().map(|n| (n.map, n.x, n.y, n.walk)).collect();
                w.tick(0.1, &Control::default());
                w.ev.clear();
                w.chat = None;
                w.scene = None;
                for i in 0..n {
                    if w.npc_hidden(i) || w.npcs[i].map == MapId::Void {
                        continue;
                    }
                    let (p, id) = (&w.npcs[i], DATA.npcs[i].id.as_str());
                    walked[i] += p.walk - before[i].3;
                    let when = format!(
                        "{id} y{year} {} {:02}:{:02}",
                        sim::data::DAYS[w.weekday()],
                        w.min as u32 / 60,
                        w.min as u32 % 60
                    );
                    if p.goal != goal[i] {
                        if !got[i] && w.min - since[i] > 150.0 {
                            trouble.push(format!("{when}: had {} minutes and never reached {}", w.min - since[i], goal[i]))
                        }
                        (goal[i], since[i], got[i]) = (p.goal.clone(), w.min, false);
                    } else if p.map == before[i].0 && (p.x - before[i].1).abs() + (p.y - before[i].2).abs() > 18.0 {
                        trouble.push(format!("{when}: jumped across {:?}", p.map))
                    }
                    if let Some(t) = resolve_spot(&p.goal) {
                        let q = p.tile();
                        if p.path.is_empty() && (p.map, q.0, q.1) == t {
                            got[i] = true;
                            seen[i].insert(p.goal.clone());
                        }
                    }
                    let q = p.tile();
                    if static_map(p.map).is_solid(q.0, q.1)
                        && w.seat_at(p.map, q.0, q.1).is_none()
                        && !p.goal.contains("bed_")
                        && !p.goal.contains("room_")
                        && !p.moving
                        && p.path.is_empty()
                    {
                        let t = format!("{id}: standing in something at {:?} {q:?} for {}", p.map, p.goal);
                        if !trouble.contains(&t) {
                            trouble.push(t)
                        }
                    }
                }
                if trouble.len() > 40 {
                    panic!("{trouble:#?}")
                }
            }
            for i in 0..n {
                if !w.npc_hidden(i)
                    && !w.asleep(i)
                    && !matches!(DATA.npcs[i].id.as_str(), "vesper" | "zephyrine" | "isolde" | "varley")
                {
                    trouble.push(format!(
                        "{} y{year} {} is still up at quarter to two, at {:?} bound for {}",
                        DATA.npcs[i].id,
                        sim::data::DAYS[w.weekday()],
                        w.npcs[i].map,
                        w.npcs[i].goal
                    ))
                }
            }
            if w.day == day {
                w.end_day(false);
            }
        }
        for i in 0..n {
            if w.npc_hidden(i) || matches!(DATA.npcs[i].id.as_str(), "vesper" | "zephyrine" | "isolde" | "varley") {
                continue;
            }
            if walked[i] < 1500.0 || seen[i].len() < 4 {
                trouble.push(format!("{} y{year}: walked {} and saw {:?}", DATA.npcs[i].id, walked[i], seen[i]))
            }
        }
    }
    assert!(trouble.is_empty(), "{trouble:#?}");
}

/// Every card can be taken and seen through to the end, and leaving them all alone costs nothing.
#[test]
fn neighbours_jobs_can_all_be_finished() {
    use sim::errand::*;
    let mut w = world();
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.p.map = MapId::FarmHouse;
    let before: Vec<i32> = w.npcs.iter().map(|n| n.points).collect();
    assert!(ERRANDS.iter().all(|e| !w.errand_open(e)), "a card is up before anyone knows you");
    for _ in 0..12 {
        next_day(&mut w)
    }
    assert_eq!(before, w.npcs.iter().map(|n| n.points).collect::<Vec<_>>());
    for f in [
        "arrived",
        "vesper_met",
        "works_begun",
        "lantern_lit",
        "varley_here",
        "varley_over",
        "varley_named",
        "vault_done",
        "fen_open",
        "fen_done",
        "vinegar_sold",
    ] {
        w.flags.insert(f.into());
    }
    w.finish_works(&[]);
    w.finish_reed();
    w.finish_hill(7);
    w.day = 459; // a Friday in the fifth year, with everybody about
    for i in 0..w.npcs.len() {
        w.stats.insert(format!("tale_{i}"), 1);
    }
    w.pin_notices();
    // one each, those that belong to somebody's story, and Juniper's six long ones
    assert_eq!(ERRANDS.iter().filter(|e| e.board != "-").count(), DATA.npcs.len() + 6);
    assert_eq!(ERRANDS.iter().filter(|e| e.board == "-").count(), 14);
    for i in 0..DATA.npcs.len() {
        assert!(ERRANDS.iter().any(|e| e.giver == i), "{} asks for nothing", DATA.npcs[i].id)
    }
    for (b, _) in BOARDS {
        assert!(!w.pinned(b).is_empty() && w.pinned(b).len() <= PINS)
    }
    for e in ERRANDS.iter() {
        assert!(!e.notice.is_empty() && e.legs.len() >= 2 && e.title.len() <= 40, "{}", e.id);
        for (k, _) in &e.reward {
            if k != "g" {
                it(k);
            }
        }
        assert!(w.take_errand(&e.id), "{} isn't up", e.id);
        for k in 0..e.legs.len() {
            assert_eq!(w.errands[&e.id].0 as usize, k);
            w.p.inv = vec![None; 36];
            match &e.legs[k].step {
                Step::Bring(i, n, who) => {
                    assert!(w.errand_with(*who).is_none());
                    w.p.give(Stack::new(*i, *n));
                }
                Step::Count(s, n) => {
                    assert!(w.errand_with(e.giver).is_none());
                    *w.stats.entry(s.clone()).or_default() += n;
                }
                Step::Go(s) => {
                    let (m, x, y) = resolve_spot(s).unwrap();
                    w.p.map = m;
                    w.p.x = x as f32 * 16.0 + 8.0;
                    w.p.y = y as f32 * 16.0 + 12.0;
                }
                Step::Flag(f) => _ = w.flags.insert(f.clone()),
                Step::Talk(_) => {}
            }
            if let Some(i) = e.with(k) {
                w.min = 700.0;
                w.place_npcs_for_day();
                while w.private(i) {
                    w.min += 10.0;
                    w.place_npcs_for_day()
                }
                w.npcs[i].met = true;
                w.talk(i);
            } else {
                w.tick(0.05, &Control::default());
            }
            // something that happens in a scene is over as soon as it has
            if matches!(e.legs[k].step, Step::Flag(_)) {
                assert!(w.errands.get(&e.id).is_none_or(|s| s.0 as usize == k + 1), "{} step {k}", e.id);
                continue;
            }
            assert!(w.chat.as_ref().is_some_and(|c| c.errand.as_deref() == Some(&e.id)), "{} step {k}", e.id);
            for _ in 0..20 {
                if w.chat.is_some() {
                    w.chat_advance(0)
                }
            }
            w.p.map = MapId::FarmHouse;
        }
        assert!(w.errand_done(&e.id) && !w.errand_open(e));
    }
}

/// Packs, strongboxes and urns turn up all the way down, can be reached, and give up every blade and charm in time.
#[test]
fn the_mine_is_worth_searching() {
    use sim::loot::*;
    let mut w = world();
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.p.max_health = 9999.0;
    let (mut seen, mut boxes) = ([0; 3], 0);
    for round in 0..3 {
        for floor in 1..100 {
            w.day = 10 + round * 9;
            w.p.inv = vec![None; 36];
            w.enter_floor(floor);
            let here: Vec<((i32, i32), u8)> = w.objs[&MapId::Mine]
                .iter()
                .filter_map(|(p, o)| if let Obj::Cache(k, false) = o { Some((*p, *k)) } else { None })
                .collect();
            if round == 0 && sure_box(floor) && floor < 100 {
                assert!(here.iter().any(|h| h.1 == BOX), "no strongbox on floor {floor}")
            }
            for (p, k) in here {
                seen[k as usize] += 1;
                boxes += (k == BOX) as i32;
                assert!(!w.map(MapId::Mine).is_solid(p.0, p.1 + 1) && w.map(MapId::Mine).warp_at(p.0, p.1).is_none());
                (w.p.x, w.p.y, w.p.dir) = (p.0 as f32 * 16.0 + 8.0, (p.1 + 1) as f32 * 16.0 + 12.0, Dir::Up);
                w.p.inv = vec![None; 36];
                w.interact(p);
                assert!(matches!(w.obj(MapId::Mine, p.0, p.1), Some(Obj::Cache(_, true))), "floor {floor}: nothing happened");
                w.interact(p);
                assert!(w.hint(p).is_none());
            }
        }
    }
    assert!(seen.iter().all(|n| *n > 25) && boxes < 90, "{seen:?}");
    for id in BLADES.iter().filter(|b| b.from == From::Box).map(|b| b.id).chain(CHARMS.iter().map(|c| c.0)) {
        assert!(w.collection.contains_key(id), "nobody would ever find {id}")
    }
    // a charm works from the bag and nowhere else
    w.p.inv = vec![None; 36];
    let bare = w.blade_damage("ember_brand");
    w.p.give(Stack::new(it("cinder_bead"), 1));
    assert_eq!(w.blade_damage("ember_brand"), bare + 6);
}

#[test]
fn days_are_long_in_summer_and_short_in_winter() {
    let mut w = world();
    let len = |w: &mut World, day: u32| {
        w.day = day;
        let (up, down) = w.sun();
        down - up
    };
    let v: Vec<f32> = (0..112).map(|d| len(&mut w, d)).collect();
    let (long, short) =
        ((0..112).max_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap(), (0..112).min_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap());
    assert!((28..56).contains(&long) && short >= 84, "longest {long}, shortest {short}");
    assert!(v[long] - v[short] > 4.0 && v[short] > 9.0);
    for d in 0..112 {
        assert!((v[d] - v[(d + 1) % 112]).abs() < 0.2, "a jump on day {d}")
    }
    w.min = 19.0 * 60.0;
    w.day = 40;
    assert!(!w.is_dark(), "a summer evening is light");
    w.day = 98;
    assert!(w.is_dark(), "a winter one is not");
}

#[test]
fn every_sprinkler_waters_what_it_says() {
    for (k, n) in [
        ("sprinkler", 4),
        ("sprinkler_row", 6),
        ("sprinkler2", 8),
        ("sprinkler_feed", 8),
        ("sprinkler_spin", 12),
        ("sprinkler3", 24),
        ("sprinkler_tower", 60),
    ] {
        let mut w = world();
        let (cx, cy) = (40, 26);
        for x in cx - 6..=cx + 6 {
            for y in cy - 6..=cy + 6 {
                w.remove(MapId::Farm, x, y);
                w.soil.insert((x, y), Default::default());
            }
        }
        w.put(MapId::Farm, cx, cy, Obj::Machine { id: it(k), input: None, out: None, left: 0.0 });
        w.weather = Weather::Sun;
        w.tomorrow = Weather::Sun;
        assert_eq!(sim::farm::sprinkled(k, (cx, cy)).len(), n, "{k}");
        next_day(&mut w);
        if w.raining() {
            panic!("rain spoils the test")
        }
        for t in sim::farm::sprinkled(k, (cx, cy)) {
            if let Some(s) = w.soil.get(&t) {
                assert!(s.water, "{k} missed {t:?}");
                if k == "sprinkler_feed" {
                    assert!(s.fert.is_some())
                }
            }
        }
        assert!(!w.soil.get(&(cx + 6, cy + 6)).is_some_and(|s| s.water));
        assert!(DATA.recipes.iter().any(|r| r.out == it(k)), "nobody can make {k}");
    }
}

/// Going away for a year costs you nothing with anybody.
#[test]
fn silence_never_costs_a_friendship() {
    let mut w = world();
    for n in &mut w.npcs {
        n.points = 600
    }
    let before: Vec<_> = w.npcs.iter().map(|n| n.points).collect();
    for _ in 0..120 {
        next_day(&mut w)
    }
    for (i, n) in w.npcs.iter().enumerate() {
        assert!(n.points >= before[i], "{} cooled", DATA.npcs[i].id)
    }
}

/// The town's own story comes in order and never two scenes on one day, even for somebody who stayed away.
#[test]
fn the_long_story_keeps_its_order() {
    let arc: Vec<&str> = DATA.events.iter().filter(|e| e.conds.iter().any(|c| c[0] == "after")).map(|e| e.id.as_str()).collect();
    assert!(arc.len() >= 14, "{arc:?}");
    let mut w = world();
    w.day = 1200;
    w.flags.insert("lantern_lit".into());
    for f in ["vesper_met", "did_var_ask", "did_var_deed", "did_var_hat", "built_bakery"] {
        w.flags.insert(f.into());
    }
    let mut got = vec![];
    for _ in 0..260 {
        let was = got.len();
        for h in [9.5f32, 16.5, 19.0, 21.0] {
            for m in [MapId::Town, MapId::Inn, MapId::Farm, MapId::Forest, MapId::Store] {
                w.min = h * 60.0;
                w.p.map = m;
                let (x, y) = if m == MapId::Town { (56.5, 60.5) } else { (12.5, 12.5) };
                (w.p.x, w.p.y) = (x * 16.0, y * 16.0);
                w.check_events();
                if let Some(s) = &w.scene {
                    if arc.contains(&s.id.as_str()) {
                        got.push(s.id.clone())
                    }
                    finish_scene(&mut w)
                }
            }
        }
        assert!(got.len() - was <= 1, "two on one day: {got:?}");
        if got.len() == arc.len() {
            break;
        }
        next_day(&mut w);
    }
    let missed: Vec<_> = arc.iter().filter(|a| !got.iter().any(|g| g == *a)).collect();
    assert!(missed.is_empty(), "never seen: {missed:?}; got {got:?}");
    for (a, b) in [("election", "barnaby_steps_down"), ("rain_comes", "drought"), ("road_bends", "the_road")] {
        let at = |k: &str| got.iter().position(|g| g == k).unwrap();
        assert!(at(a) > at(b))
    }
    // the children board at school in the week, and come home for good at the end
    let pim = sim::data::npc_ix("pim").unwrap();
    w.day = 1200 / 7 * 7 + 1;
    assert!(!w.npc_hidden(pim), "Pim should be home again");
}

/// Down on a floor with one monster of a kind, `far` to the right of the player.
fn facing(kind: &str, far: f32, arm: &str) -> World {
    use sim::mine::MONSTERS;
    let mut w = world();
    w.freeze_time = true;
    let k = MONSTERS.iter().position(|m| m.id == kind).unwrap();
    w.enter_floor(MONSTERS[k].biome.min(4) * 20 + 3);
    w.objs.insert(MapId::Mine, Default::default());
    w.set_monsters(1, &mut sim::rng::Rng::new(5));
    let m = w.mine.as_mut().unwrap();
    m.map.props.clear();
    for y in 3..m.map.h - 2 {
        for x in 2..m.map.w - 2 {
            m.map.set(x, y, G::CaveFloor)
        }
    }
    let at = (m.map.w as f32 * 8.0, m.map.h as f32 * 8.0);
    (m.mons[0].kind, m.mons[0].hp, m.mons[0].max) = (k, 9999, 9999);
    (m.mons[0].x, m.mons[0].y, m.mons[0].state, m.mons[0].t) = (at.0 + far, at.1, sim::mine::ROAM, 99.0);
    if MONSTERS[k].ai == sim::mine::Ai::Lurk {
        // it wants a pool to come out of
        for y in -3..4 {
            for x in 1..9 {
                m.map.set((at.0 / 16.0) as i32 + x, (at.1 / 16.0) as i32 + y, G::Water)
            }
        }
        m.mons[0].home = (m.mons[0].x, m.mons[0].y)
    }
    (w.p.x, w.p.y, w.p.dir) = (at.0, at.1, Dir::Right);
    w.p.inv[0] = Some(Stack::new(it(arm), 1));
    w.p.sel = 0;
    w
}
fn strike(w: &mut World, hold: f32) {
    let mut c = Control { use_pressed: true, use_held: hold > 0.0, ..Default::default() };
    let n = (hold * 60.0) as i32;
    for i in 0..n + 60 {
        c.use_held = i < n;
        w.tick(1.0 / 60.0, &c);
        c.use_pressed = false
    }
}

#[test]
fn every_weapon_lands_and_a_charged_blow_lands_harder() {
    use sim::arms::*;
    for b in BLADES.iter().chain([&PLAIN]) {
        let far = if b.style == Style::Staff { 60.0 } else { 24.0 };
        let hurt = |hold: f32| {
            let mut all = 0;
            for luck in 0..12 {
                let mut w = facing("rootling", far, b.id);
                w.rng = sim::rng::Rng::new(luck);
                strike(&mut w, hold);
                let m = &w.mine.as_ref().unwrap().mons[0];
                all += m.max - m.hp;
                let mark = match b.knack {
                    Knack::Burn | Knack::Spore => m.burn.0 > 0.0,
                    Knack::Chill | Knack::Thorn => m.slow > 0.0,
                    _ => true,
                };
                assert!(mark, "{} left no mark", b.id)
            }
            all
        };
        let (one, big) = (hurt(0.0), hurt(b.dur + b.style.moves().charge + 0.25) - hurt(0.0));
        assert!(one > 0 && big > one, "{}: {one}, then {big} charged", b.id);
    }
}

#[test]
fn every_attack_is_announced_and_then_leaves_an_opening() {
    use sim::mine::*;
    for k in &MONSTERS {
        let mut w = facing(k.id, 44.0, "sword");
        if k.id == "eel" {
            // she won't come out of any pool but her own
            w.enter_drains();
            w.mine.as_mut().unwrap().mons.retain(|m| m.k().id == "eel");
            (w.p.x, w.p.y) = (50.0 * 16.0, 19.0 * 16.0)
        }
        w.mine.as_mut().unwrap().mons[0].t = 0.1;
        let (mut was, mut winding, mut struck, mut rested) = (ROAM, 0.0f32, 0, 0);
        for _ in 0..60 * 25 {
            w.p.health = 100.0;
            w.tick(1.0 / 60.0, &Control::default());
            let m = &w.mine.as_ref().unwrap().mons[0];
            if m.state == STRIKE && was != STRIKE && m.what != 9 {
                assert!(winding > 0.15, "{} struck without warning", k.id);
                struck += 1
            }
            // the last of them also fights from where it stands, with rings and fans of light
            struck += (k.ai == Ai::Boss && was == WIND && !matches!(m.state, WIND | STRIKE)) as i32;
            rested += (m.state == REST && was != REST) as i32;
            // a shadow that follows you about and stops is a warning as well
            winding = if matches!(m.state, WIND | GONE) { winding + 1.0 / 60.0 } else { 0.0 };
            was = m.state
        }
        assert!(rested > 2 && (struck > 2 || k.ai == Ai::Shoot), "{}: {struck} attacks, {rested} rests", k.id);
    }
}

#[test]
fn a_leap_carries_you_through_and_a_shell_wants_a_hammer() {
    let mut w = facing("rootling", 200.0, "sword");
    let x = w.p.x;
    w.tick(1.0 / 60.0, &Control { jump: true, mx: 1.0, ..Default::default() });
    let hp = w.p.health;
    w.hurt_player(20, (x + 10.0, w.p.y));
    assert_eq!(w.p.health, hp);
    for _ in 0..30 {
        w.tick(1.0 / 60.0, &Control { mx: 1.0, ..Default::default() })
    }
    assert!(w.p.x - x > 50.0, "leapt {}", w.p.x - x);
    w.hurt_player(20, (x + 10.0, w.p.y));
    assert!(w.p.health < hp);

    let through = |arm: &str| {
        let mut w = facing("crab", 24.0, arm);
        strike(&mut w, 0.0);
        let m = &w.mine.as_ref().unwrap().mons[0];
        (m.max - m.hp) as f32 / w.blade_damage(arm) as f32
    };
    assert!(through("wreck_cutlass") < 0.8 && through("pit_hammer") > 0.8);
}

#[test]
fn a_cutlass_sends_shots_back() {
    let mut w = facing("jelly", 60.0, "wreck_cutlass");
    let (x, y) = (w.p.x, w.p.y);
    w.mine.as_mut().unwrap().shots.push(sim::mine::Shot {
        x: x + 36.0,
        y: y - 8.0,
        vx: -60.0,
        vy: 0.0,
        life: 3.0,
        dmg: 9,
        col: 0,
    });
    let hp = w.p.health;
    strike(&mut w, 0.0);
    let m = &w.mine.as_ref().unwrap();
    assert!(m.shots.is_empty() && m.mons[0].hp < m.mons[0].max && w.p.health == hp);
}

#[test]
fn weapons_come_a_stretch_at_a_time() {
    use sim::arms::*;
    let mut w = world();
    let sold = |w: &World| w.shop_stock("smith").iter().filter(|s| is_weapon(s.0.id.key())).count();
    let mut was = 0;
    for floor in [1, 10, 30, 50, 70] {
        w.deepest = floor;
        let n = sold(&w);
        assert!(n == was + (floor > 1) as usize, "floor {floor}: {n}");
        was = n
    }
    // and each stretch's best one is well ahead of the last's
    let best = |b: u32| {
        BLADES
            .iter()
            .filter(|k| k.biome == b && !matches!(k.from, From::Gloam | From::Torsten))
            .map(|k| k.rate(k.dmg as f32))
            .fold(0.0, f32::max)
    };
    for b in 1..5 {
        assert!(best(b) > best(b - 1) * 1.2, "stretch {b}: {} after {}", best(b), best(b - 1));
    }
}

#[test]
fn everything_about_you_shows_and_older_saves_keep_their_looks() {
    use sim::world::avatar::*;
    for c in &CHOICES {
        let mut seen = std::collections::HashSet::new();
        for i in 0..c.range.len() {
            let mut a = Avatar::fresh();
            *(c.at)(&mut a) = i;
            seen.insert(format!("{:?}", a.look()));
        }
        assert_eq!(seen.len(), c.range.len() as usize, "two of {} look the same", c.name);
    }
    assert_eq!((Avatar::fresh().she(), Avatar::default().she()), (Some(true), None));
    // an avatar as version 0.1 wrote it, glasses and all
    let old = "(skin:4,hair:0,haircol:6,eye:2,top:3,topcol:8,bottom:5,acc:1)";
    let s = world().save().unwrap();
    let i = s.find("avatar:").unwrap() + 7;
    let j = i + s[i..].find(')').unwrap() + 1;
    let w = World::load(&format!("{}{old}{}", &s[..i], &s[j..])).unwrap();
    let l = w.p.avatar.look();
    assert!(l.has("glasses") && l.hair == "short" && l.top == "coat" && l.build == "adult", "{l:?}");
    let again = World::load(&w.save().unwrap()).unwrap();
    assert_eq!(again.p.avatar, w.p.avatar);
    // chance never leaves the lists
    let mut r = sim::rng::Rng::new(4);
    for _ in 0..300 {
        let mut a = Avatar::chance(|n| r.below(n));
        assert!(CHOICES.iter().all(|c| *(c.at)(&mut a) < c.range.len()));
    }
}

#[test]
fn a_pointer_places_things_further_off_than_a_hand_uses_tools() {
    let mut w = world();
    (w.p.map, w.p.x, w.p.y) = (MapId::Farm, 44.5 * 16.0, 26.5 * 16.0);
    let me = w.p.tile();
    let at = |x: i32, y: i32| Some(((me.0 + x) as f32 * 16.0 + 8.0, (me.1 + y) as f32 * 16.0 + 8.0));
    w.p.inv[0] = Some(Stack::new(it("turnip_seeds"), 5));
    w.p.sel = 0;
    let t = (me.0 + 3, me.1 + 2);
    assert_eq!(w.place_tile(at(3, 2)), t);
    assert_eq!(w.place_tile(at(9, 0)), (me.0 + 4, me.1), "no further than the arm goes");
    w.soil.insert(t, Default::default());
    w.tick(1.0 / 60.0, &Control { use_pressed: true, aim: at(3, 2), ..Default::default() });
    assert!(w.soil[&t].crop.is_some(), "not planted three tiles off");
    w.p.inv[0] = Some(Stack::new(it("hoe"), 1));
    assert!(!w.placing());
    assert_ne!(w.place_tile(at(3, 2)), t, "a hoe is only as long as it is");
}

#[test]
fn the_farm_paths_take_a_pickaxe_and_several_blows() {
    let mut w = world();
    w.warp(MapId::Farm, 40, 25);
    w.objs.remove(&MapId::Farm);
    assert!(w.path_at(40, 24) && !w.path_at(41, 24));
    // the hoe does nothing to it, charged or not
    w.p.dir = Dir::Up;
    w.perform(it("hoe"), (40, 24), 0);
    w.perform(it("hoe"), (40, 24), 2);
    assert!(w.path_at(40, 24) && w.soil.is_empty());
    let blow = |w: &mut World, t| w.perform(it("pick"), t, 0);
    for _ in 0..sim::player::TRACK - 1 {
        blow(&mut w, (40, 24));
        assert!(w.path_at(40, 24), "gone too soon");
    }
    // turning to another tile starts this one over
    blow(&mut w, (40, 23));
    blow(&mut w, (40, 24));
    assert!(w.path_at(40, 24) && w.path_at(40, 23));
    for _ in 1..sim::player::TRACK {
        blow(&mut w, (40, 24))
    }
    assert!(!w.path_at(40, 24) && w.path_at(40, 23), "one tile at a time");
    assert_eq!(w.ground(MapId::Farm).at(40, 24), G::Grass);
    // from then on it is a field like any other
    assert!(w.till(40, 24));
    blow(&mut w, (40, 24));
    assert!(w.soil.is_empty() && !w.path_at(40, 24));
    let back = World::load(&w.save().unwrap()).unwrap();
    assert_eq!(back.lifted, w.lifted);
}

#[test]
fn everything_that_grows_on_the_farm_can_be_cleared_and_tilled() {
    let mut w = world();
    w.warp(MapId::Farm, 45, 30);
    let farm = static_map(MapId::Farm);
    for o in [Obj::Weed(1), Obj::Grass(0)] {
        w.soil.clear();
        w.put(MapId::Farm, 46, 30, o);
        w.perform(it("hoe"), (46, 30), 0);
        assert!(w.obj(MapId::Farm, 46, 30).is_none() && w.soil.contains_key(&(46, 30)));
    }
    // and so does everything planted there, garden shrubs and the hedge round the edge included
    w.objs.remove(&MapId::Farm);
    let plants: Vec<_> = farm.props.iter().filter(|p| p.plant() && !w.farm_building_blocks(p.x, p.y)).collect();
    assert!(["bush", "hydrangea", "flowerbed", "wildflowers"].iter().all(|k| plants.iter().any(|p| p.kind == *k)));
    for (i, p) in plants.iter().enumerate() {
        let t = (p.x + p.w - 1, p.y);
        if w.cleared.contains(&t) {
            continue;
        }
        w.p.stamina = 100.0;
        w.perform(it(["hoe", "scythe", "axe"][i % 3]), t, 0);
        assert!(w.cleared.contains(&t) && !w.tile_blocked(MapId::Farm, t.0, t.1, false), "{} at {t:?}", p.kind);
        if farm.at(t.0, t.1) == G::Grass {
            assert!(w.soil.contains_key(&t) || w.till(t.0, t.1), "{} at {t:?} can't be tilled", p.kind)
        }
    }
    let t = (34, 15);
    let back = World::load(&w.save().unwrap()).unwrap();
    assert!(back.cleared == w.cleared && back.soil.contains_key(&t));
}

#[test]
fn barnaby_meets_you_on_clear_ground() {
    for seed in 0..40 {
        let w = World::new(seed, "Robin", "Wickfield", Default::default());
        for x in 36..=51 {
            assert!(!w.obj(MapId::Farm, x, 24).is_some_and(|o| o.solid()), "seed {seed}, {x}")
        }
    }
}

#[test]
fn a_birthday_card_goes_the_day_before_and_is_worth_less_than_a_present() {
    use sim::post::*;
    let mut w = world();
    let i = sim::data::npc_ix("dot").unwrap();
    let (s, d) = DATA.npcs[i].birthday;
    let day = s as u32 * 28 + d - 1 + 112;
    w.p.gold = 100;
    w.day = day - 1;
    assert!(!w.send_card(i, 0), "sent to a stranger");
    w.npcs[i].met = true;
    for wrong in [day - 2, day] {
        w.day = wrong;
        assert!(!w.send_card(i, 0), "sent on the wrong day")
    }
    w.day = day - 1;
    assert!(w.send_card(i, 2) && !w.send_card(i, 2));
    assert_eq!(w.p.gold, 100 - STAMP);
    let mut w = World::load(&w.save().unwrap()).unwrap();
    w.day = day;
    let before = w.npcs[i].points;
    w.morning_post();
    let card = w.npcs[i].points - before;
    assert_eq!(card, CARD);
    w.day += 1;
    w.morning_post();
    assert!(w.post.mail.iter().any(|m| m.from == i && m.id == "thanks" && !m.lines().is_empty()));
    assert!(w.card_to(i).is_none());
    // even something dull, on the day itself, is worth more
    let mut g = world();
    g.npcs[i].met = true;
    g.day = day;
    g.min = 720.0;
    g.p.inv[11] = Some(Stack::new(it("wood"), 1));
    g.p.sel = 11;
    let before = g.npcs[i].points;
    g.gift(i);
    assert!(g.npcs[i].points - before > card || g.taste(i, it("wood")) < 0);
    for t in [5, 20, 40] {
        assert!(t * 4 > CARD)
    }
}

#[test]
fn the_calendar_only_knows_what_you_know() {
    let mut w = world();
    let all = |w: &World| (0..4).flat_map(|s| (1..=28).map(move |d| (s, d))).map(|(s, d)| w.marks(s, d).len()).sum::<usize>();
    for n in &mut w.npcs {
        n.met = false
    }
    assert_eq!(all(&w), 0);
    let i = sim::data::npc_ix("dot").unwrap();
    w.npcs[i].met = true;
    w.hear_of("fair");
    assert_eq!(all(&w), 2);
}

#[test]
fn recipes_are_told_or_bought() {
    let mut w = world();
    let find = |k: &str| DATA.recipes.iter().find(|r| r.out.key() == k).unwrap();
    let (told, card) = (find("pickled_radish"), find("crab_jelly"));
    let e = sim::data::npc_ix("edda").unwrap();
    w.npcs[e].met = true;
    w.npcs[e].points = 1000;
    assert!(!w.unlocked(told) && !w.unlocked(card));
    for _ in 0..6 {
        w.min = 720.0;
        w.talk(e)
    }
    assert!(w.unlocked(told), "Edda never mentioned it");
    w.p.gold = 1000;
    let (s, price) = w.shop_stock("store").into_iter().find(|s| s.0.of == Some(it("crab_jelly"))).unwrap();
    assert!(w.buy(&s, price, 5));
    assert_eq!(w.p.gold, 1000 - price, "one card is enough");
    assert!(w.unlocked(card) && w.p.count(it("recipe_card")) == 0);
    assert!(w.shop_stock("store").iter().all(|s| s.0.of != Some(it("crab_jelly"))));
    // everyone who has something to teach has something to say about it
    for r in &DATA.recipes {
        if let sim::data::Unlock::Gift(n, k) = r.unlock {
            let l = format!("{} {}", DATA.npcs[n].id, k.key());
            assert!(sim::lessons::lesson(&l).is_some(), "{l} is handed over in silence")
        }
        if matches!(r.unlock, sim::data::Unlock::Heart(..)) {
            assert!(sim::lessons::lesson(r.out.key()).is_some(), "{} is handed over in silence", r.out.key())
        }
    }
}

#[test]
fn nothing_stands_in_a_doorway() {
    for d in &DATA.interiors {
        for (y, r) in d.rows.iter().enumerate() {
            let r: Vec<char> = r.chars().collect();
            for (x, _) in r.iter().enumerate().filter(|(_, c)| **c == '=') {
                for k in [x - 1, x + 1] {
                    assert!(
                        matches!(r[k], '.' | 'r') || d.spots.iter().any(|s| s.0 == r[k] && s.1 == "wc"),
                        "{:?}: {} is in the way at {k},{y}",
                        d.id,
                        r[k]
                    )
                }
            }
        }
        let last = d.rows.last().unwrap();
        assert!(last.chars().all(|c| matches!(c, '#' | 'D' | ' ')), "{:?} has no front wall", d.id)
    }
}

/// The postman comes to the farm in the morning, and is behind his counter by eleven.
#[test]
fn the_postman_does_his_round() {
    let mut w = world();
    let i = sim::data::npc_ix("rufus").unwrap();
    let mut seen = vec![];
    while w.min < 1140.0 {
        w.tick(0.1, &Control::default());
        let n = &w.npcs[i];
        if n.path.is_empty() && seen.last() != Some(&n.goal) {
            seen.push(n.goal.clone())
        }
    }
    for g in ["farm.mailbox", "postoffice.counter", "postoffice.table"] {
        assert!(seen.iter().any(|s| s == g), "never at {g}: {seen:?}")
    }
}

#[test]
fn the_rod_and_the_sword_come_later() {
    let mut w = World::new(3, "A", "B", Avatar::default());
    let has = |w: &World, k: &str| w.p.count(it(k)) > 0;
    assert!(["hoe", "can", "axe", "pick", "scythe"].iter().all(|k| has(&w, k)));
    assert!(!has(&w, "rod") && !has(&w, "sword"));
    let who = |id: &str| sim::data::npc_ix(id).unwrap();
    w.day = 1;
    w.min = 720.0;
    w.check_quests();
    assert!(w.quests.iter().any(|q| q == "start_rod") && !w.quests.iter().any(|q| q == "start_fish"));
    for id in ["maren", "greta"] {
        w.npcs[who(id)].map = MapId::Town;
        w.talk(who(id));
    }
    assert!(has(&w, "rod") && !has(&w, "sword"), "a rod from the first word, and no sword before there's a use for it");
    assert!(w.quests_done.contains("start_rod") && w.quests.iter().any(|q| q == "start_fish"));
    w.flags.insert("mine_open".into());
    w.enter_mine_gate();
    assert!(has(&w, "sword") && w.p.map != MapId::Mine);
    w.enter_mine_gate();
    assert_eq!(w.p.map, MapId::Mine);
    // a farm from before all this never hears of it
    let mut old = World::new(3, "A", "B", Avatar::default());
    old.version = 6;
    let old = World::load(&old.save().unwrap()).unwrap();
    assert!(old.flag("got_rod") && old.flag("got_sword"));
}

#[test]
fn every_third_blow_is_a_full_one() {
    let mut w = world();
    w.warp(MapId::Farm, 44, 24);
    w.p.dir = Dir::Right;
    w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it("pick"))).unwrap();
    w.put(MapId::Farm, 45, 24, Obj::Rock { kind: 0, hp: 40 });
    let hp = |w: &World| match w.obj(MapId::Farm, 45, 24) {
        Some(Obj::Rock { hp, .. }) => *hp,
        _ => 0,
    };
    let mut took = vec![];
    let mut time = vec![];
    for tier in [0, 0, 0, 0, 5] {
        w.p.tiers.insert("pick".into(), tier);
        let was = hp(&w);
        w.tick(1.0 / 60.0, &Control { use_pressed: true, use_held: true, ..Default::default() });
        let mut n = 0;
        while w.p.act.is_some() {
            w.tick(1.0 / 60.0, &Control::default());
            n += 1
        }
        took.push(was - hp(&w));
        time.push(n)
    }
    assert_eq!(took, [1, 1, 2, 1, 9]);
    assert!(time[4] < time[0], "good metal is quicker: {time:?}");
    assert_eq!(w.dents[&(MapId::Farm, 45, 24)], 5);
    w.remove(MapId::Farm, 45, 24);
    assert!(w.dents.is_empty())
}

#[test]
fn a_request_can_be_taken_before_the_goods_are_there() {
    let mut w = world();
    w.roll_requests();
    let (item, n, gold, before) = (w.requests[0].item, w.requests[0].n, w.requests[0].gold, w.p.gold);
    w.p.take(item, w.p.count(item));
    w.take_request(0);
    assert!(w.requests[0].taken && w.p.gold == before);
    w.give(Stack::new(item, n));
    w.fill_request(0);
    assert_eq!(w.p.gold, before + gold)
}

/// From the first handshake to the name on the stone: every scene follows from the last, and he comes back as a friend.
#[test]
fn the_matter_of_mr_varley_can_be_seen_through() {
    use sim::errand::*;
    let mut w = world();
    let ours = ["varley_comes", "varley_offer", "varley_night", "varley_vote", "varley_stone"];
    for e in DATA.events.iter().filter(|e| !ours.contains(&e.id.as_str())) {
        w.seen_events.insert(e.id.clone());
    }
    for f in ["arrived", "vesper_met", "works_begun"] {
        w.flags.insert(f.into());
    }
    while w.rank() < 3 {
        w.renown += 50
    }
    let v = sim::data::npc_ix("varley").unwrap();
    assert!(w.npc_hidden(v) && w.pegged_out(MapId::Town).next().is_none());
    let play = |w: &mut World, id: &str, map: MapId, hour: f32| {
        next_day(w);
        w.p.map = map;
        w.min = hour * 60.0;
        w.scene = None;
        w.check_events();
        assert_eq!(w.scene.as_ref().map(|s| s.id.clone()).as_deref(), Some(id), "on day {}", w.day);
        finish_scene(w);
    };
    let errand_through = |w: &mut World, id: &str| {
        let e = errand(id);
        assert!(!BOARDS.iter().any(|b| w.pinned(b.0).iter().any(|p| p.id == id)));
        for k in 0..e.legs.len() {
            assert_eq!(w.errands.get(id).map(|x| x.0 as usize), Some(k), "{id}");
            let i = e.with(k).unwrap();
            assert!(!w.npc_hidden(i), "{id} step {k} is with somebody who isn't here");
            w.p.map = MapId::FarmHouse;
            w.min = 700.0;
            w.place_npcs_for_day();
            while w.private(i) {
                w.min += 10.0;
                w.place_npcs_for_day()
            }
            w.npcs[i].met = true;
            w.talk(i);
            for _ in 0..30 {
                if w.chat.is_some() {
                    w.chat_advance(0)
                }
            }
        }
        assert!(w.errand_done(id) && w.flag(&format!("did_{id}")));
    };
    w.day = 20;
    play(&mut w, "varley_comes", MapId::Town, 11.0);
    assert!(!w.npc_hidden(v) && w.quests.contains(&"varley".to_string()));
    assert!(w.pegged_out(MapId::Town).count() > 8 && w.tile_blocked(MapId::Town, 94, 78, false));
    assert!(w.ready_tale(v).is_none());
    errand_through(&mut w, "var_ask");
    play(&mut w, "varley_offer", MapId::Farm, 9.0);
    errand_through(&mut w, "var_deed");
    w.day = w.day.max(30);
    play(&mut w, "varley_night", MapId::Town, 20.0);
    assert!(!w.flag("varley_lit") && w.tile_blocked(MapId::Town, 113, 79, false));
    errand_through(&mut w, "var_hat");
    w.day = w.day.max(34);
    play(&mut w, "varley_vote", MapId::Town, 18.0);
    assert!(w.quests_done.contains("varley") && w.pegged_out(MapId::Town).next().is_none());
    w.day = w.day.max(36);
    play(&mut w, "varley_stone", MapId::Town, 10.0);
    while w.weekday() != 4 {
        assert!(w.npc_hidden(v), "he only comes at weekends");
        next_day(&mut w)
    }
    assert!(!w.npc_hidden(v));
}

#[test]
fn an_empty_bed_goes_back_to_grass() {
    let bed = |season: u32, crop: bool| {
        let mut w = world();
        w.set_date(1, season, 1);
        w.p.map = MapId::Farm;
        w.objs.remove(&MapId::Farm);
        for (x, y) in (42..50).flat_map(|x| (30..36).map(move |y| (x, y))) {
            // few enough that no crow comes for them
            let crop = (crop && x < 44).then(|| Crop { item: it("turnip"), stage: 0, day: 0, regrowing: false, dead: false });
            w.soil.insert((x, y), Soil { crop, ..Default::default() });
        }
        w
    };
    // a little at a time: nothing is gone in the first days, some shows green, and in three weeks it is a meadow
    let mut w = bed(0, false);
    for _ in 0..3 {
        next_day(&mut w)
    }
    assert_eq!(w.soil.len(), 48);
    assert!(w.soil.values().any(|s| s.wild > 0) && w.soil.values().any(|s| s.wild == 0));
    // the edges go first
    let wild = |w: &World, edge: bool| {
        let v: Vec<f32> = w
            .soil
            .iter()
            .filter(|(k, _)| (k.0 == 42 || k.0 == 49 || k.1 == 30 || k.1 == 35) == edge)
            .map(|(_, s)| s.wild as f32)
            .collect();
        v.iter().sum::<f32>() / v.len() as f32
    };
    assert!(wild(&w, true) > wild(&w, false));
    // a hoe or a seed sees to it, and what is in the soil stays there
    let mut seen = w.soil.iter().filter(|s| s.1.wild > 0).map(|s| *s.0).collect::<Vec<_>>().into_iter();
    let (a, b) = (seen.next().unwrap(), seen.next().unwrap());
    w.p.map = MapId::Farm;
    w.soil.get_mut(&a).unwrap().fert = Some(it("fertilizer"));
    w.perform(it("hoe"), a, 0);
    assert!(w.soil[&a].wild == 0 && w.soil[&a].fert.is_some());
    w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id.key() == "turnip_seeds")).unwrap();
    w.use_item(b, true);
    assert!(w.soil[&b].wild == 0 && w.soil[&b].crop.is_some());
    for _ in 0..22 {
        next_day(&mut w)
    }
    assert!(w.soil.iter().filter(|s| s.1.crop.is_none()).count() < 6, "{} beds left", w.soil.len());
    assert!(w.soil.contains_key(&b), "the planted one is gone");
    // not where something grows, and not in winter
    for (season, crop) in [(0, true), (3, false)] {
        let mut w = bed(season, crop);
        for _ in 0..12 {
            next_day(&mut w)
        }
        let kept = w.soil.iter().filter(|s| s.1.wild == 0 && (season == 3 || s.0 .0 < 44)).count();
        assert_eq!(kept, if season == 3 { 48 } else { 12 }, "season {season}");
    }
}

fn scene_at(w: &mut World, id: &str, map: MapId, hour: f32) {
    w.p.map = map;
    w.min = hour * 60.0;
    w.scene = None;
    w.check_events();
    assert_eq!(w.scene.as_ref().map(|s| s.id.clone()).as_deref(), Some(id), "on day {}", w.day);
    finish_scene(w);
}
/// Say what there is to say to whoever this step is with.
fn hear(w: &mut World, id: &str) {
    let k = w.errands[id].0 as usize;
    if let Some(i) = sim::errand::errand(id).with(k) {
        while w.npc_hidden(i) {
            next_day(w);
            w.scene = None
        }
        w.p.map = MapId::FarmHouse;
        w.min = 700.0;
        w.place_npcs_for_day();
        while w.private(i) {
            w.min += 10.0;
            w.place_npcs_for_day()
        }
        w.npcs[i].met = true;
        w.talk(i)
    } else {
        w.tick(0.05, &Control::default())
    }
    assert!(w.chat.as_ref().is_some_and(|c| c.errand.as_deref() == Some(id)), "{id} step {k}");
    for _ in 0..30 {
        if w.chat.is_some() {
            w.chat_advance(0)
        }
    }
    assert_ne!(w.errands.get(id).map(|e| e.0 as usize), Some(k), "{id} is stuck at {k}");
}
fn stand_at(w: &mut World, spot: &str) {
    let (m, x, y) = resolve_spot(spot).unwrap();
    w.p.map = m;
    (w.p.x, w.p.y) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 12.0);
}
fn late(flags: &[&str]) -> World {
    let mut w = world();
    for e in &DATA.events {
        if !e.id.starts_with("vault_") && !e.id.starts_with("temple_") && !e.id.starts_with("hush_") && e.id != "wood_quiet" {
            w.seen_events.insert(e.id.clone());
        }
    }
    for f in ["arrived", "vesper_met", "works_begun", "mine_open", "got_sword"].iter().chain(flags) {
        w.flags.insert(f.to_string());
    }
    w.finish_works(&[]);
    w.day = 41;
    w
}

#[test]
fn what_silas_kept_in_the_lamp() {
    let mut w = late(&["varley_here", "varley_over", "varley_named"]);
    assert!(w.closed(MapId::Crypt).is_some() && w.closed(MapId::Wreck).is_some());
    assert!(!w.street_lamp(17, 24).1);
    scene_at(&mut w, "vault_light", MapId::Town, 20.0);
    hear(&mut w, "vault_key");
    stand_at(&mut w, "town.deadlamp");
    hear(&mut w, "vault_key");
    assert!(w.p.count(it("vault_key")) == 1 && w.closed(MapId::Crypt).is_none());
    scene_at(&mut w, "vault_open", MapId::Crypt, 11.0);
    assert!(w.p.count(it("testament")) == 1 && w.closed(MapId::Wreck).is_some());
    hear(&mut w, "testament");
    hear(&mut w, "testament");
    assert!(w.closed(MapId::Wreck).is_none());
    stand_at(&mut w, "wreck.chest");
    hear(&mut w, "testament");
    hear(&mut w, "testament");
    scene_at(&mut w, "vault_family", MapId::Town, 19.0);
    assert!(w.quests_done.contains("vault") && w.flag("vault_done"));
    w.min = 1290.0;
    w.place_npcs_for_day();
    assert!(w.street_lamp(17, 24).1, "it burns with the others now");
}

#[test]
fn the_temple_below() {
    let mut w = late(&[]);
    let f = w.temple_floor();
    w.enter_floor(f);
    assert!(w.flag("temple_seen") && w.mine.as_ref().is_some_and(|m| m.ladder && m.mons.len() >= 8));
    let tablets: Vec<(i32, i32)> = w.map(MapId::Mine).props.iter().filter(|p| p.kind == "tablet").map(|p| (p.x, p.y)).collect();
    w.interact(tablets[0]);
    assert_eq!(w.stat("temple_read"), 0, "nobody has asked for it yet");
    scene_at(&mut w, "temple_found", MapId::Mountain, 11.0);
    w.enter_floor(f);
    for t in &tablets {
        w.interact(*t);
        w.interact(*t)
    }
    assert_eq!(w.leg_progress("temple"), (3, 3));
    hear(&mut w, "temple");
    w.enter_floor(f);
    for i in 0..8 {
        w.hurt_mon(i, 9999, false, (0.0, 0.0))
    }
    hear(&mut w, "temple");
    w.enter_floor(f);
    w.interact((15, 7));
    assert!(w.bell_taken());
    hear(&mut w, "temple");
    scene_at(&mut w, "temple_bell", MapId::Mountain, 19.0);
    assert!(w.quests_done.contains("temple"));
    w.p.health = 50.0;
    w.p.map = MapId::Mountain;
    w.enter_mine_gate();
    assert!(w.p.health > 60.0, "the bell is warm");
}

#[test]
fn a_finished_job_waits_to_be_collected() {
    let mut w = World::new(7, "a", "b", Avatar::default());
    let (gold, id) = (w.p.gold, "start_talk".to_string());
    w.stats.insert("talk".into(), 5);
    w.check_quests();
    assert!(w.quests_done.contains(&id) && w.rewards.contains(&id) && w.p.gold == gold);
    assert!(w.ev.iter().any(|e| matches!(e, Ev::Finished(_, true))));
    assert!(w.jobs()[0].ready && w.finished(false).iter().all(|j| j.id != id));
    // it is still there tomorrow, and pays once
    let mut w = World::load(&w.save().unwrap()).unwrap();
    assert!(w.collect(&id) && !w.collect(&id));
    assert!(w.p.gold == gold + 300 && w.p.count(it("bread")) >= 3);
    assert!(w.finished(false).iter().any(|j| j.id == id));
}

#[test]
fn a_long_story_keeps_its_steps_together() {
    let mut w = World::new(7, "a", "b", Avatar::default());
    w.quests.push("varley".into());
    w.errands.insert("var_ask".into(), (0, 0));
    w.errands.insert("boat".into(), (0, 0));
    let v = w.jobs();
    assert!(v.iter().any(|j| j.id == "errand_boat") && v.iter().all(|j| j.id != "errand_var_ask"));
    assert!(v.iter().find(|j| j.id == "varley").unwrap().parts.iter().any(|p| !p.done));
    w.quests.clear();
    w.quests_done.insert("varley".into());
    let t = &w.finished(true)[0];
    assert!(t.text.contains("his father's watch") && w.jobs().iter().all(|j| j.id != "varley"));
    // every story has something to look back on, and every job can be shown on a map without trouble
    for q in &DATA.quests {
        assert_eq!(q.story, !q.told.is_empty(), "{}", q.id);
        w.job_at(&q.id);
    }
    for e in sim::errand::ERRANDS.iter() {
        for k in 0..e.legs.len() {
            w.errands.insert(e.id.clone(), (k as u32, 0));
            let at = w.job_at(&format!("errand_{}", e.id));
            assert!(at.is_none_or(|a| a.0.outdoor()), "{} {k} {at:?}", e.id)
        }
    }
}

#[test]
fn what_you_find_out_about_people_is_written_down() {
    let mut w = world();
    let (i, s) = (sim::data::npc_ix("maren").unwrap(), sim::data::npc_ix("silas").unwrap());
    (w.npcs[i].met, w.npcs[s].met) = (true, true);
    assert!(w.story_of(i).is_empty());
    w.stats.insert(format!("tale_{i}"), 2);
    let told = |w: &mut World| {
        for _ in 0..120 {
            w.tick(0.05, &Control::default());
        }
        let n = w.ev.iter().filter(|e| matches!(e, Ev::Learned(_))).count();
        w.ev.clear();
        n
    };
    // said once, however much there is, until the page has been read
    assert_eq!((told(&mut w), told(&mut w), w.story_of(i).len()), (1, 0, 2));
    // out of order: what happened to Silas before he has told you anything
    w.flags.insert("vault_done".into());
    assert!(told(&mut w) == 1 && w.story_of(s).len() == 1 && w.story_of(s)[0].contains("Margery Quill"));
    // everybody has a line for each of their ten chapters, and whatever can come first says who it is about
    for (k, n) in DATA.npcs.iter().enumerate() {
        let v: Vec<_> = sim::known::KNOWN.iter().filter(|f| f.who == k).collect();
        for c in 1..=10 {
            assert!(v.iter().any(|f| f.id == format!("{}.{c}", n.id)), "{} {c}", n.id);
        }
        assert!(
            v[0].text.contains(n.first.split(' ').next_back().unwrap()) || v[0].text.contains("red hair"),
            "{}: {}",
            n.id,
            v[0].text
        );
    }
}

#[test]
fn a_notice_is_up_for_two_days_and_comes_back() {
    let mut w = World::new(11, "T", "F", Avatar::default());
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    for f in ["arrived", "vesper_met", "works_begun", "lantern_lit"] {
        w.flags.insert(f.into());
    }
    w.finish_works(&[]);
    w.set_date(1, 1, 3);
    for i in 0..w.npcs.len() {
        w.npcs[i].met = true;
        w.stats.insert(format!("tale_{i}"), 1);
    }
    w.pins.clear();
    w.pin_notices();
    let first: Vec<_> = w.pinned("town").iter().map(|e| e.id.clone()).collect();
    assert_eq!(first.len(), sim::errand::PINS);
    let (taken, left) = (first[0].clone(), first[1].clone());
    w.take_errand(&taken);
    let up = |w: &World, id: &str| w.pinned("town").iter().any(|e| e.id == id);
    next_day(&mut w);
    assert!(up(&w, &left), "gone after one night");
    next_day(&mut w);
    assert!(!up(&w, &left), "still up on the third day");
    assert!(w.errands.contains_key(&taken), "what you have taken is yours to finish");
    let back = (0..40).find(|_| {
        next_day(&mut w);
        up(&w, &left)
    });
    assert!(back.is_some_and(|d| d >= 2), "never pinned up again: {back:?}");
}

#[test]
fn the_florist_wants_only_what_is_in_season() {
    let mut w = World::new(12, "T", "F", Avatar::default());
    w.flags.insert("arrived".into());
    let m = sim::data::npc_ix("magnus").unwrap();
    for n in &mut w.npcs {
        n.met = true;
    }
    for season in 0..4 {
        w.requests.clear();
        w.set_date(1, season, 2);
        let (wild, grown) = (sim::orders::wild_flowers(season as usize), sim::orders::grown_flowers(season as usize));
        assert!(wild.len() >= 4 && grown.len() >= 4, "season {season}: {} wild, {} grown", wild.len(), grown.len());
        let (mut seen, mut a, mut b) = (0, 0, 0);
        for _ in 0..24 {
            next_day(&mut w);
            for q in w.requests.iter().filter(|q| q.npc == m) {
                let g = grown.iter().any(|c| c.item == q.item);
                assert!(g || wild.contains(&q.item), "{} in season {season}", q.item.def().name);
                seen += 1;
                a += g as i32;
                b += !g as i32
            }
        }
        assert!(seen > 6 && a > 0 && b > 0, "season {season}: {a} grown, {b} wild")
    }
}

#[test]
fn the_tent_comes_in_the_second_year() {
    let mut w = World::new(13, "T", "F", Avatar::default());
    w.flags.insert("arrived".into());
    let t = sim::data::npc_ix("gideon").unwrap();
    w.set_date(1, 3, 27);
    assert!(w.npc_hidden(t) && !w.camp() && w.shut(MapId::Tent));
    w.set_date(2, 0, 1);
    assert!(!w.npc_hidden(t) && w.camp() && !w.shut(MapId::Tent));
    // he asks for what you could have met, and never for what is deeper than you have been
    w.npcs[t].met = true;
    w.deepest = 12;
    w.stats.insert("slain_slime".into(), 3);
    let mut n = 0;
    for _ in 0..40 {
        next_day(&mut w);
        for q in w.requests.iter().filter(|q| q.npc == t) {
            assert_eq!(q.item, it("slime_pearl"));
            n += 1
        }
    }
    assert!(n > 2)
}

#[test]
fn a_scorching_day_wears_you_out_but_not_down_the_mine() {
    let cost = |sky: Weather, map: MapId| {
        let mut w = world();
        w.set_date(1, 1, 9);
        w.weather = sky;
        w.min = 12.0 * 60.0;
        w.p.map = map;
        if map == MapId::Mine {
            w.enter_floor(3)
        }
        let (x, y) = (w.p.tile().0 + 1, w.p.tile().1);
        w.put(map, x, y, Obj::Rock { kind: 0, hp: 9 });
        let was = w.p.stamina;
        w.perform(it("pick"), (x, y), 0);
        was - w.p.stamina
    };
    let (sun, hot) = (cost(Weather::Sun, MapId::Farm), cost(Weather::Heat, MapId::Farm));
    assert!(sun > 0.0 && (hot / sun - HEAT).abs() < 0.01, "{sun} on a fine day, {hot} on a hot one");
    assert_eq!(cost(Weather::Sun, MapId::Mine), cost(Weather::Heat, MapId::Mine));
    // they come every summer, and only then
    let mut w = world();
    let mut n = [0; 4];
    for _ in 0..112 {
        w.end_day(false);
        w.scene = None;
        n[w.season()] += (w.weather == Weather::Heat) as i32
    }
    assert!(n[1] >= 2 && n[0] + n[2] + n[3] == 0, "{n:?}")
}

#[test]
fn what_the_wood_was_keeping() {
    let mut w = late(&[]);
    let thorns = |w: &World| w.tile_blocked(MapId::Forest, 2, 30, false);
    assert!(thorns(&w), "nobody gets past a hedge like that");
    // not in the first year, whatever the season
    w.p.map = MapId::Forest;
    w.set_date(1, 3, 20);
    w.min = 11.0 * 60.0;
    w.tick(0.05, &Control::default());
    assert!(w.scene.is_none() && !w.errands.contains_key("hush_way"));
    w.set_date(2, 2, 5);
    scene_at(&mut w, "wood_quiet", MapId::Forest, 11.0);
    for _ in 0..3 {
        hear(&mut w, "hush_way")
    }
    assert!(w.errand_done("hush_way") && thorns(&w));
    scene_at(&mut w, "hush_opens", MapId::Forest, 11.0);
    assert!(!thorns(&w) && w.flag("hush_open"));
    let (wood, clearing) = (sim::map::static_map(MapId::Forest), sim::map::static_map(MapId::Hush));
    let on_foot =
        |w: &World, m: &sim::map::Map, a, b| sim::npc::astar(m, &|x, y| w.tile_blocked(m.id, x, y, false), a, b).is_some();
    assert!(on_foot(&w, wood, (41, 30), (1, 30)) && on_foot(&w, clearing, (44, 21), (20, 14)));
    scene_at(&mut w, "hush_found", MapId::Hush, 12.0);
    w.p.map = MapId::Listening;
    let bowls: Vec<(i32, i32)> =
        w.map(MapId::Listening).props.iter().filter(|p| p.kind == "whisperbowl").map(|p| (p.x, p.y)).collect();
    assert_eq!(bowls.len(), 4);
    w.ev.clear();
    w.interact(bowls[3]);
    assert!(!w.flag("odile_heard"), "that one keeps its lid on for now");
    for b in &bowls[..3] {
        w.interact(*b);
        w.interact(*b)
    }
    assert_eq!(w.leg_progress("whispers"), (3, 3));
    for _ in 0..6 {
        hear(&mut w, "whispers")
    }
    assert!(w.errand_done("whispers"));
    scene_at(&mut w, "hush_hat", MapId::Listening, 15.0);
    assert!(w.flag("hush_done") && w.quests_done.contains("hush"));
    // the last bowl first says what it has for you, and from then on it takes a little off your hands each day
    w.p.map = MapId::Listening;
    w.ev.clear();
    w.interact(bowls[3]);
    assert!(w.ev.iter().any(|e| matches!(e, Ev::Note(s) if s.contains(&w.p.name))));
    w.p.stamina = 10.0;
    w.interact(bowls[3]);
    assert!(w.p.stamina > 40.0);
    w.p.stamina = 10.0;
    w.interact(bowls[3]);
    assert!(w.p.stamina < 11.0, "once a day");
}

#[test]
fn the_man_with_two_swords() {
    let mut w = late(&["hush_open", "hush_done"]);
    w.seen_events.retain(|e| !e.starts_with("hunter_") && e != "unsaid_end");
    w.seen_events.insert("hush_found".into());
    w.set_date(2, 2, 2);
    w.stats.insert("hush_day".into(), w.day);
    (w.p.map, w.min) = (MapId::Farm, 9.0 * 60.0);
    w.day += 20;
    w.check_events();
    assert!(w.scene.as_ref().is_none_or(|s| s.id != "hunter_comes"), "three weeks, and not a day less");
    w.scene = None;
    assert!(w.guest().is_none());
    w.day += 1;
    w.weather = Weather::Sun;
    scene_at(&mut w, "hunter_comes", MapId::Farm, 9.0);
    assert!(w.guest().is_some_and(|g| g.0 == MapId::Forest) && w.errands.contains_key("hunter"));
    hear(&mut w, "hunter");
    let call = |w: &mut World, id: &str| {
        let (m, at, _) = w.guest().unwrap();
        w.p.map = m;
        (w.p.x, w.p.y) = ((at.0 + 1) as f32 * 16.0 + 8.0, at.1 as f32 * 16.0 + 13.0);
        w.interact(at);
        assert_eq!(w.scene.as_ref().map(|s| s.id.as_str()), Some(id), "step {:?}", w.hunter_leg());
        finish_scene(w);
        w.p.map = MapId::FarmHouse;
        w.tick(0.05, &Control::default());
        w.scene = None
    };
    call(&mut w, "hunter_fire");
    assert_eq!(w.hunter_leg(), Some(2));
    w.p.map = MapId::Hush;
    let signs: Vec<_> =
        sim::map::static_map(MapId::Hush).props.iter().filter(|p| p.kind == "quietsign").map(|p| (p.x, p.y)).collect();
    assert_eq!(signs.len(), 3);
    for s in &signs {
        w.interact(*s);
        w.interact(*s)
    }
    assert_eq!(w.stat("signs_read"), 3, "each of them only once");
    hear(&mut w, "hunter");
    assert_eq!(w.hunter_leg(), Some(3));
    call(&mut w, "hunter_name");
    hear(&mut w, "hunter");
    for (k, n) in [("silver_bar", 1), ("bat_wing", 3)] {
        w.give(Stack::new(it(k), n));
        hear(&mut w, "hunter")
    }
    assert_eq!(w.hunter_leg(), Some(7));
    scene_at(&mut w, "hunter_brew", MapId::Forest, 20.0);
    assert_eq!(["hunter_oil", "hunter_ward", "hunter_draught"].iter().filter(|f| w.flag(f)).count(), 1, "one pot, one thing");
    w.p.map = MapId::FarmHouse;
    w.tick(0.05, &Control::default());
    assert_eq!(w.hunter_leg(), Some(8));
    // by day he is at his fire, and after eight at the top of the stair
    w.min = 12.0 * 60.0;
    assert!(w.guest().unwrap().0 == MapId::Forest);
    w.give(Stack::new(it("sword"), 1));
    w.p.xp[sim::data::S_COMBAT] = 3300;
    w.p.tiers.insert("sword".into(), 3);
    w.p.worn = ["silver_helm", "silver_mail", "silver_boots"].map(|i| Some(it(i)));
    scene_at(&mut w, "hunter_down", MapId::Listening, 20.5);
    assert!(w.p.map == MapId::Mine && w.mine.as_ref().is_some_and(|m| m.friend.is_some()), "{:?}", w.p.map);
    // a save made down there comes back to the same room
    let mut again = World::load(&w.save().unwrap()).unwrap();
    again.tick(0.05, &Control::default());
    assert_eq!(again.mine.as_ref().map(|m| m.kind), Some(sim::mine::FloorKind::Under));
    // losing isn't the end of it: he is there the next night
    w.p.map = MapId::FarmHouse;
    w.mine = None;
    w.day += 1;
    w.min = 21.0 * 60.0;
    let (m, at, _) = w.guest().unwrap();
    assert_eq!(m, MapId::Listening);
    w.p.map = m;
    (w.p.x, w.p.y) = ((at.0 + 1) as f32 * 16.0 + 8.0, at.1 as f32 * 16.0 + 13.0);
    w.interact(at);
    assert!(w.p.map == MapId::Mine && w.scene.is_none(), "no speech the second time");
    // it is midnight down there for as long as it takes
    assert_eq!(w.min, 1440.0);
    let day = w.day;
    // he does a good part of it himself, but he leaves the last of it to you
    let full = w.mine.as_ref().unwrap().mons[0].hp;
    for _ in 0..1200 {
        w.p.health = w.p.max_health;
        w.tick(0.05, &Control::default())
    }
    let left = w.mine.as_ref().unwrap().mons[0].hp;
    assert!(left < full && left > 0, "{left} of {full}");
    assert_eq!(w.min, 1440.0);
    w.mine.as_mut().unwrap().mons[0].hp = 1;
    for _ in 0..4000 {
        if w.scene.is_some() {
            break;
        }
        w.p.health = w.p.max_health;
        let (x, y) = w.mine.as_ref().map(|m| (m.mons[0].x, m.mons[0].y)).unwrap();
        (w.p.x, w.p.y) = (x, y + 20.0);
        w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it("sword"))).unwrap();
        w.tick(0.05, &Control { use_pressed: true, aim: Some((x, y)), ..Default::default() })
    }
    assert_eq!(w.scene.as_ref().map(|s| s.id.as_str()), Some("unsaid_end"));
    finish_scene(&mut w);
    // it took all night, so the day is over, and everybody has gone to bed
    assert!(w.p.map == MapId::FarmHouse && w.flag("unsaid_done") && w.mine.is_none());
    assert!(w.day == day + 1 && w.min < 400.0, "day {} {}", w.day, w.min);
    assert!(w.p.stamina >= w.p.max_stamina, "a night's rest like any other");
    // his old sword beats anything else there is, and saying no to it isn't the end of it
    let silver = |w: &World| w.p.inv.iter().flatten().filter(|s| s.id == it("old_silver")).count();
    assert_eq!(silver(&w), 1);
    let rate = |b: &sim::arms::Blade, d: i32| b.rate(d as f32);
    let old = sim::arms::blade("old_silver").unwrap();
    for b in sim::arms::BLADES.iter().filter(|b| b.id != old.id) {
        assert!(rate(old, old.dmg) > rate(b, b.dmg), "{} is better than the silver sword", b.id)
    }
    assert!(rate(old, old.dmg) > rate(&sim::arms::PLAIN, sim::arms::SWORD[5]));
    w.p.inv.iter_mut().for_each(|s| {
        if s.as_ref().is_some_and(|s| s.id == it("old_silver")) {
            *s = None
        }
    });
    w.flags.remove("silver_given");
    w.scene = None;
    w.min = 12.0 * 60.0;
    for (pick, has) in [(1, 0), (0, 1)] {
        let (m, at, _) = w.guest().unwrap();
        (w.p.map, w.p.x, w.p.y) = (m, (at.0 + 1) as f32 * 16.0 + 8.0, at.1 as f32 * 16.0 + 13.0);
        w.interact(at);
        assert_eq!(w.scene.as_ref().map(|s| s.id.as_str()), Some("hunter_sword"));
        for _ in 0..20000 {
            let Some(s) = &w.scene else { break };
            if let Some(l) = &s.line {
                let k = if l.choices.is_empty() { 0 } else { pick };
                w.scene_advance(k)
            }
            w.tick(0.05, &Control::default())
        }
        assert!(w.scene.is_none() && silver(&w) == has, "answer {pick}")
    }
    w.tick(0.05, &Control::default());
    w.scene = None;
    // he means to go, and he stays until the thaw
    scene_at(&mut w, "hunter_stays", MapId::Farm, 9.0);
    assert!(w.staying() && !w.seen_events.contains("hunter_goes"));
    w.scene = None;
    w.set_date(w.year() + 1, 0, 1);
    w.end_day(false);
    assert!(w.flag("hunter_packs"));
    scene_at(&mut w, "hunter_goes", MapId::Farm, 9.0);
    assert!(
        w.p.inv.iter().flatten().any(|s| s.id == it("heron_medal")) && w.quests_done.contains("hunter") && w.guest().is_none()
    );
    w.set_date(3, 2, 10);
    assert!(w.guest().is_some(), "he passes through every fall");
}

#[test]
fn every_scene_can_be_put_on_by_itself() {
    for e in &DATA.events {
        sim::reel::title(&e.id);
        assert!(sim::reel::PARTS.contains(&sim::reel::part(e)));
        let mut w = sim::reel::stage(&e.id);
        assert!(w.scene.as_ref().is_some_and(|s| s.id == e.id), "{}", e.id);
        finish_scene(&mut w)
    }
}

#[test]
fn what_the_fen_was_covering() {
    use sim::map::fen::{BELL, HOUSES, HURDLE};
    let mut w = late(&["hush_open", "hush_done"]);
    w.seen_events.retain(|e| !e.starts_with("fen_"));
    let (wood, water) = (sim::map::static_map(MapId::Forest), sim::map::static_map(MapId::Fen));
    let on_foot =
        |w: &World, m: &sim::map::Map, a, b| sim::npc::astar(m, &|x, y| w.tile_blocked(m.id, x, y, false), a, b).is_some();
    let below = (HURDLE.0 + 1, wood.h - 2);
    assert!(!on_foot(&w, wood, (41, 30), below), "there's a way round the hurdle");
    assert!(["hobb", "liss"].iter().all(|n| w.npc_hidden(DATA.npcs.iter().position(|d| d.id == *n).unwrap())));
    // not before the first fall
    w.set_date(1, 1, 5);
    (w.p.map, w.min) = (MapId::Forest, 19.0 * 60.0);
    w.check_events();
    assert!(w.scene.as_ref().is_none_or(|s| s.id != "fen_bell"));
    w.set_date(2, 1, 5);
    scene_at(&mut w, "fen_bell", MapId::Forest, 19.0);
    for _ in 0..3 {
        hear(&mut w, "fen_way")
    }
    assert!(w.errand_done("fen_way") && !on_foot(&w, wood, (41, 30), below));
    scene_at(&mut w, "fen_opens", MapId::Forest, 18.0);
    assert!(w.flag("fen_open") && on_foot(&w, wood, (41, 30), below));
    assert!(on_foot(&w, water, (15, 2), (BELL.0, BELL.1 + 2)), "the boards lead to the bell");
    // the bell isn't yours to ring, and a post read before anybody has asked isn't counted
    w.p.map = MapId::Fen;
    w.interact(BELL);
    assert!(!w.flag("fen_done"));
    scene_at(&mut w, "fen_found", MapId::Fen, 12.0);
    w.p.map = MapId::Fen;
    w.ev.clear();
    for (_, p) in HOUSES {
        w.interact(p);
        w.interact(p)
    }
    assert!(w.ev.iter().filter(|e| matches!(e, Ev::Note(_))).count() >= 9);
    w.tick(0.05, &Control::default());
    for _ in 0..4 {
        hear(&mut w, "fen_posts")
    }
    assert!(w.errand_done("fen_posts"));
    // the rest has to wait for the ice
    w.set_date(2, 2, 20);
    (w.p.map, w.min, w.scene) = (MapId::Fen, 12.0 * 60.0, None);
    w.check_events();
    assert!(w.scene.is_none());
    w.set_date(2, 3, 5);
    scene_at(&mut w, "fen_ice", MapId::Fen, 12.0);
    for _ in 0..4 {
        if w.errands.contains_key("fen_boat") {
            if w.errands["fen_boat"].0 == 2 {
                w.p.give(Stack::new(it("hardwood"), 6));
            }
            hear(&mut w, "fen_boat")
        }
    }
    assert!(w.errand_done("fen_boat"));
    let day = w.day;
    scene_at(&mut w, "fen_lamps", MapId::Fen, 19.0);
    assert!(w.flag("fen_done") && w.flag("fen_lit") && w.quests_done.contains("fen") && w.day - day <= 1);
    assert!(w.p.inv.iter().flatten().any(|s| s.id == it("bone_skates")) || w.p.worn.contains(&Some(it("bone_skates"))));
}

#[test]
fn the_fen_freezes() {
    use sim::map::G;
    let mut w = world();
    w.flags.insert("fen_open".into());
    let m = sim::map::static_map(MapId::Fen);
    let at = (24, 17);
    assert_eq!(m.at(at.0, at.1), G::Water);
    let stand = |w: &mut World| {
        w.p.map = MapId::Fen;
        (w.p.x, w.p.y) = (at.0 as f32 * 16.0 + 8.0, at.1 as f32 * 16.0 + 12.0);
        (w.p.stamina, w.scene) = (100.0, None);
    };
    w.set_date(1, 2, 10);
    assert!(w.wet_at(MapId::Fen, at.0, at.1) && !w.ice_at(MapId::Fen, at.0, at.1));
    w.set_date(1, 3, 10);
    assert!(w.ice_at(MapId::Fen, at.0, at.1) && !w.tile_blocked(MapId::Fen, at.0, at.1, false));
    // every sunken roof can be walked to over it, and every island
    let mut dry = std::collections::BTreeSet::from([at]);
    let mut todo = vec![at];
    while let Some((x, y)) = todo.pop() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if m.inside(n.0, n.1) && !w.tile_blocked(MapId::Fen, n.0, n.1, false) && dry.insert(n) {
                todo.push(n)
            }
        }
    }
    for ((x, y), _) in sim::map::fen::HOUSES {
        assert!(dry.contains(&(x + 1, y + 2)), "the roof at {x},{y}")
    }
    assert!([(61, 6), (59, 42), (2, 32)].iter().all(|t| dry.contains(t)));
    // you carry on a little when you let go
    stand(&mut w);
    let right = Control { mx: 1.0, ..Default::default() };
    for _ in 0..40 {
        w.tick(1.0 / 60.0, &right)
    }
    let x = w.p.x;
    for _ in 0..90 {
        w.tick(1.0 / 60.0, &Control::default())
    }
    assert!(w.p.x - x > 8.0 && w.p.x - x < 90.0, "slid {}", w.p.x - x);
    // a hole is water, doesn't let you in, and is gone by spring
    w.holes.insert((28, 17));
    assert!(!w.ice_at(MapId::Fen, 28, 17) && w.tile_blocked(MapId::Fen, 28, 17, false));
    w.set_date(1, 3, 28);
    w.p.map = MapId::FarmHouse;
    w.end_day(false);
    assert!(w.holes.is_empty() && !w.frozen(MapId::Fen));
}

#[test]
fn old_seeds_come_out_of_the_mine_and_grow() {
    let (mut w, mut found) = (World::new(5, "Robin", "Wickfield", Default::default()), 0);
    for floor in (3..100).filter(|f| f % 5 != 0).take(60) {
        w.enter_floor(floor);
        let all: Vec<_> = w.objs[&MapId::Mine].iter().filter(|o| matches!(o.1, Obj::Cache(_, false))).map(|o| *o.0).collect();
        for (x, y) in all {
            w.interact((x, y))
        }
        found += w.drops.iter().filter(|d| sim::loot::OLD_SEEDS.contains(&d.what.id.key())).count();
        for d in &w.drops {
            // never one from another stretch
            if let Some(b) = sim::loot::OLD_SEEDS.iter().position(|s| *s == d.what.id.key()) {
                assert_eq!(b as u32, sim::mine::biome(floor))
            }
        }
        w.drops.clear()
    }
    assert!((3..30).contains(&found), "{found} lots of old seeds on sixty floors")
}

#[test]
fn the_ancient_seed_still_grows() {
    let mut w = World::new(5, "Robin", "Wickfield", Default::default());
    let t = (46, 24);
    w.p.map = MapId::Farm;
    w.remove(MapId::Farm, 46, 24);
    w.soil.insert(t, Default::default());
    w.p.inv[0] = Some(Stack::new(it("ancient_seed"), 1));
    w.p.sel = 0;
    assert!(w.placing() && w.useful(t));
    w.use_item(t, true);
    assert_eq!(w.soil[&t].crop.as_ref().unwrap().item, it("firstberry"));
    assert!(w.p.inv[0].is_none());
    // the other relics stay what they are
    w.soil.insert((47, 24), Default::default());
    w.p.inv[0] = Some(Stack::new(it("old_coin"), 1));
    w.use_item((47, 24), true);
    assert!(w.soil[&(47, 24)].crop.is_none() && w.p.inv[0].is_some())
}

#[test]
fn the_seed_maker_takes_fruit_too() {
    let mut w = World::new(5, "Robin", "Wickfield", Default::default());
    w.p.map = MapId::Farm;
    w.remove(MapId::Farm, 46, 24);
    let machine = |w: &mut World| {
        w.objs
            .get_mut(&MapId::Farm)
            .unwrap()
            .insert((46, 24), Obj::Machine { id: it("seed_maker"), input: None, out: None, left: 0.0 })
    };
    for (held, n, out) in
        [("firstberry", 1, ("firstberry_seeds", 2)), ("peach", 10, ("peach_sapling", 1)), ("turnip", 1, ("turnip_seeds", 2))]
    {
        machine(&mut w);
        w.p.inv[0] = Some(Stack::new(it(held), n));
        w.p.sel = 0;
        w.work_machine(46, 24);
        let Some(Obj::Machine { out: Some(o), .. }) = w.obj(MapId::Farm, 46, 24) else { panic!("{held} made nothing") };
        assert_eq!((o.id.key(), o.n), out);
        assert!(w.p.inv[0].is_none())
    }
    machine(&mut w);
    w.p.inv[0] = Some(Stack::new(it("peach"), 9));
    w.work_machine(46, 24);
    assert_eq!(w.p.inv[0].as_ref().unwrap().n, 9, "nine aren't enough")
}

#[test]
fn old_crops_bring_back_dishes_and_stories() {
    let mut w = World::new(5, "Robin", "Wickfield", Default::default());
    w.min = 720.0;
    let said = |w: &mut World| {
        let t = w.ev.drain(..).filter_map(|e| if let Ev::Say { text, .. } = e { Some(text) } else { None }).next_back();
        t.expect("not a word")
    };
    for r in &DATA.recipes {
        let sim::data::Unlock::Gift(n, crop) = r.unlock else { continue };
        assert!(!w.unlocked(r));
        w.p.inv[0] = Some(Stack::new(crop, 2));
        w.p.sel = 0;
        w.ev.clear();
        w.gift(n);
        let first = said(&mut w);
        assert!(w.unlocked(r), "{} kept it to themselves", DATA.npcs[n].id);
        assert_eq!(w.taste(n, crop), 2);
        // the story is told once
        w.npcs[n].gifted = false;
        w.gift(n);
        assert_ne!(said(&mut w), first);
    }
    assert_eq!(w.known.len(), 5);
    assert!((0..DATA.npcs.len()).all(|i| w.taste(i, it("firstberry")) > 0), "somebody turns one down");
}

#[test]
fn the_museum_has_a_place_for_everything() {
    use sim::museum::*;
    let mut seen = HashSet::new();
    for s in SETS.iter() {
        assert!(!s.items.is_empty() && s.items.len() <= CASE as usize, "{} doesn't fit its case", s.name);
        assert!(!s.said.0.is_empty() && !s.said.1.is_empty(), "{}", s.name);
        for i in &s.items {
            assert!(seen.insert(*i), "{} has two places", i.key())
        }
        let m = static_map(MapId::Museum);
        assert!(m.props.iter().any(|p| p.kind == "exhibit" && (p.x, p.y) == s.at), "no case for {}", s.name);
    }
    for (k, d) in DATA.items.iter().enumerate() {
        if matches!(d.cat, Cat::Fish | Cat::Gem | Cat::Mineral | Cat::Ore | Cat::Artifact | Cat::Insect) {
            let i = ItemId(k as _);
            assert!(seen.contains(&i), "nowhere for {}", i.key())
        }
    }
}

#[test]
fn juniper_pays_once_for_a_set() {
    use sim::museum::*;
    let mut w = World::new(5, "Robin", "Wickfield", Default::default());
    let k = SETS.iter().position(|s| s.id == "forgotten").unwrap();
    for (n, i) in SETS[k].items.iter().enumerate() {
        assert!(!w.set_done(k));
        w.p.inv[3] = Some(Stack::new(*i, 2));
        assert!(w.donate(3) && !w.donate(3), "one of each is enough");
        assert_eq!(w.on_show(k).count_ones() as usize, n + 1);
        w.p.inv[3] = None;
    }
    assert!(w.set_done(k));
    assert_eq!(w.p.count(it("stamina_fruit")), 1);
    w.settle_sets();
    assert_eq!(w.p.count(it("stamina_fruit")), 1, "paid twice");
    w.p.inv[3] = Some(Stack::new(it("turnip"), 1));
    assert!(!w.donate(3), "it isn't a greengrocer's");
    // and one for each room
    for s in SETS.iter() {
        w.museum.extend(s.items.iter().map(|i| i.key().to_string()))
    }
    w.settle_sets();
    assert!(WINGS.iter().all(|x| w.flags.contains(&format!("wing_{}", x.0))));
    let gold = w.p.gold;
    w.settle_sets();
    assert_eq!(w.p.gold, gold);
}

#[test]
fn every_season_has_a_dozen_insects() {
    use sim::bugs::*;
    for s in 0..4 {
        let n = BUGS.iter().filter(|b| b.seasons[s] && !b.places[0].starts_with("mine")).count();
        assert!(n >= 12, "{n} in season {s}");
    }
    // and each of them does turn up, somewhere that you can walk to
    let mut met = HashSet::new();
    for season in 0..4 {
        for m in [MapId::Forest, MapId::Town, MapId::Farm, MapId::Mountain] {
            for hour in [10.0, 13.0, 17.5, 21.5] {
                for day in 2..22 {
                    let mut w = world();
                    w.set_date(1, season, day);
                    w.weather = Weather::Sun;
                    w.min = hour * 60.0;
                    let s = static_map(m).spots.values().min().unwrap();
                    (w.p.map, w.p.x, w.p.y) = (m, s.0 as f32 * 16.0 + 8.0, s.1 as f32 * 16.0 + 8.0);
                    w.scene = None;
                    w.tick(0.05, &Control::default());
                    met.extend(w.swarm.bugs.iter().map(|b| BUGS[b.def].item))
                }
            }
        }
    }
    let gone: Vec<_> =
        BUGS.iter().filter(|b| !b.places[0].starts_with("mine") && !met.contains(&b.item)).map(|b| b.item.key()).collect();
    assert!(gone.is_empty(), "never seen: {gone:?}");
}

#[test]
fn a_net_catches_what_is_in_front_of_it() {
    let mut w = world();
    w.p.map = MapId::Farm;
    (w.p.x, w.p.y) = (55.0 * 16.0 + 8.0, 30.0 * 16.0 + 8.0);
    w.scene = None;
    w.p.inv[0] = Some(Stack::new(it("net"), 1));
    w.p.sel = 0;
    w.p.dir = Dir::Right;
    let (x, y, e) = (w.p.x, w.p.y, w.p.stamina);
    w.swarm = Default::default();
    w.set_bug("ladybird", x + 16.0, y);
    w.set_bug("grasshopper", x - 40.0, y);
    w.swing(it("net"), (w.p.tile().0 + 1, w.p.tile().1), 0);
    for _ in 0..30 {
        w.tick(0.05, &Control::default())
    }
    assert_eq!((w.p.count(it("ladybird")), w.p.count(it("grasshopper"))), (1, 0));
    assert_eq!(w.p.stamina, e, "it's for fun");
}

#[test]
fn stars_can_be_caught() {
    let mut w = world();
    let f = DATA.fests.iter().find(|f| f.kind == "stars").unwrap();
    w.set_date(1, f.season as u32, f.day);
    w.min = f.from as f32 + 10.0;
    let s = static_map(MapId::Mountain).spots["f0"];
    w.warp(MapId::Mountain, s.0, s.1);
    w.scene = None;
    w.fest_start(None);
    let mut lit = 0;
    for _ in 0..1200 {
        let Some(f) = w.fest.as_ref().filter(|f| f.active.is_some()) else { break };
        // wherever the next one is, there you are
        if let Some(s) = f.stars.iter().find(|s| s.1 >= 0.0) {
            (w.p.x, w.p.y) = (s.0 .0 as f32 * 16.0 + 8.0, s.0 .1 as f32 * 16.0 + 8.0);
            lit += 1
        }
        w.tick(0.05, &Control::default())
    }
    assert!(lit > 0);
    assert!(w.fest_done.is_some());
    assert_eq!(w.p.count(it("star_stone")), 5, "{:?}", w.fest.map(|f| f.score));
}
