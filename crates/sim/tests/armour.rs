//! What you wear: made, found and given, put on and taken off, and what it does down there.
use sim::mine::*;
use sim::wear::*;
use sim::{data::*, map::*, world::*};

fn world() -> World {
    let mut w = World::new(9, "Tester", "Farm", Default::default());
    w.outfit();
    w.scene = None;
    w.ev.clear();
    w
}
fn slot_of(w: &World, id: &str) -> Option<usize> {
    w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it(id)))
}
fn don(w: &mut World, id: &str) {
    w.p.worn[wear(id).unwrap().slot as usize] = Some(it(id))
}
/// One floor with nothing on it but a monster of this kind, far off.
fn below(floor: u32, kind: &str) -> World {
    let mut w = world();
    w.flags.insert("fighting".into());
    w.freeze_time = true;
    w.enter_floor(floor);
    w.objs.insert(MapId::Mine, Default::default());
    let m = w.mine.as_mut().unwrap();
    m.map.props.clear();
    for y in 2..m.map.h - 2 {
        for x in 2..m.map.w - 2 {
            m.map.set(x, y, G::CaveFloor)
        }
    }
    (w.p.x, w.p.y) = (m.map.w as f32 * 8.0, m.map.h as f32 * 8.0);
    w.set_monsters(1, &mut sim::rng::Rng::new(3));
    let at = (w.p.x + 90.0, w.p.y);
    let m = &mut w.mine.as_mut().unwrap().mons[0];
    m.kind = MONSTERS.iter().position(|k| k.id == kind).unwrap();
    (m.x, m.y) = at;
    (m.hp, m.max) = (4000, 4000);
    w
}
/// Health lost to one shot of this strength.
fn shot(w: &mut World, dmg: i32) -> f32 {
    (w.p.health, w.p.hurt, w.p.safe) = (w.p.max_health, 0.0, 0.0);
    let (x, y) = (w.p.x, w.p.y - 9.0);
    w.mine.as_mut().unwrap().shots.push(Shot { x, y, vx: 1.0, vy: 0.0, dmg, life: 1.0, col: 0 });
    w.tick(0.01, &Control::default());
    w.p.max_health - w.p.health
}

#[test]
fn it_goes_on_and_comes_off() {
    let mut w = world();
    for id in ["iron_helm", "gold_helm", "bark_mail"] {
        w.give(Stack::new(it(id), 1));
        let at = slot_of(&w, id).unwrap();
        assert!(w.put_on(at), "{id}");
    }
    // the iron one went back where the gold one was
    assert!(slot_of(&w, "iron_helm").is_some() && slot_of(&w, "gold_helm").is_none());
    assert_eq!(w.p.guard(), wear("gold_helm").unwrap().guard + wear("bark_mail").unwrap().guard);
    let hoe = slot_of(&w, "hoe").unwrap();
    assert!(!w.put_on(hoe), "nobody wears a hoe");
    // no room, so it stays on
    w.p.inv.iter_mut().filter(|s| s.is_none()).for_each(|s| *s = Some(Stack::new(it("rod"), 1)));
    assert!(!w.take_off(Slot::Head) && w.p.worn[0] == Some(it("gold_helm")));
    w.p.inv[20] = None;
    assert!(w.take_off(Slot::Head) && w.p.worn[0].is_none() && w.p.inv[20].as_ref().unwrap().id == it("gold_helm"));
    // and in the hand, at a press
    w.p.sel = 0;
    w.p.inv[0] = Some(Stack::new(it("cinder_boots"), 1));
    w.tick(0.05, &Control { use_pressed: true, ..Default::default() });
    assert_eq!(w.p.worn[2], Some(it("cinder_boots")));
    // it is still on after a night, and after a save
    let kept = World::load(&w.save().unwrap()).unwrap();
    assert!(kept.p.worn == w.p.worn && kept.p.worn[2].is_some())
}

#[test]
fn it_is_made_at_an_anvil_of_your_own() {
    let mut w = world();
    w.p.map = MapId::Farm;
    let (x, y) = (47, 24);
    w.put(MapId::Farm, x, y, Obj::Machine { id: it("anvil"), input: None, out: None, left: 0.0 });
    (w.p.x, w.p.y) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 - 3.0);
    w.interact((x, y));
    assert!(w.ev.iter().any(|e| matches!(e, Ev::Open(Ui::Forge))));
    for m in ["copper", "iron", "silver", "gold", "glimmer"] {
        let mut guard = 0;
        for k in ["broadsword", "helm", "mail", "boots"] {
            let id = it(&format!("{m}_{k}"));
            let r = DATA.recipes.iter().find(|r| r.out == id).unwrap_or_else(|| panic!("{m}_{k} can't be made"));
            assert!(r.forge && !r.cooking);
            guard += wear(id.key()).map_or(0, |w| w.guard)
        }
        assert!((10..=35).contains(&guard), "a whole set of {m} takes off {guard}%")
    }
    // every piece that isn't made is found or given, and the found ones are better than what is made of the same stretch
    for k in WEAR.iter().filter(|k| k.by != By::Anvil) {
        assert!(!DATA.recipes.iter().any(|r| r.out == it(k.id)) && k.trick != Trick::None, "{}", k.id);
        let plain = WEAR.iter().find(|p| p.by == By::Anvil && (p.slot, p.biome) == (k.slot, k.biome)).unwrap();
        assert!(k.guard > plain.guard, "{} guards no better than {}", k.id, plain.id);
        let given = DATA.events.iter().any(|e| e.script.iter().any(|l| l.starts_with(&format!("give {} ", k.id))))
            || sim::errand::ERRANDS.iter().any(|e| e.reward.iter().any(|r| r.0 == k.id));
        assert_eq!(given, k.by == By::Gift, "{}", k.id)
    }
}

#[test]
fn strongboxes_hold_it() {
    let mut w = world();
    let want: Vec<&str> = sim::loot::boxed().map(|b| b.0).collect();
    for n in 0..400 {
        if want.iter().all(|i| w.collection.contains_key(*i)) {
            break;
        }
        w.enter_floor(81 + n % 18);
        w.day = n;
        w.p.inv = vec![None; INV_SIZE];
        let (x, y) = w.p.tile();
        w.put(MapId::Mine, x, y + 1, Obj::Cache(sim::loot::BOX, false));
        w.interact((x, y + 1));
    }
    let not: Vec<_> = want.iter().filter(|i| !w.collection.contains_key(**i)).collect();
    assert!(not.is_empty(), "never turned up: {not:?}")
}

#[test]
fn it_takes_its_share_of_a_blow() {
    let mut w = below(90, "shade");
    let bare = shot(&mut w, 60);
    for id in ["glimmer_helm", "glimmer_mail", "glimmer_boots"] {
        don(&mut w, id)
    }
    let clad = shot(&mut w, 60);
    let part = 1.0 - clad / bare;
    assert!((part * 100.0 - w.p.guard() as f32).abs() < 2.0, "{bare} bare, {clad} in armour");
    don(&mut w, "bell_helm");
    assert!(shot(&mut w, 60) < clad * 0.6, "a diver's helm is for shots");
}

#[test]
fn the_lamp_in_the_breastplate_burns_once_a_floor() {
    let mut w = below(90, "shade");
    don(&mut w, "lantern_mail");
    for left in [1.0, 0.0] {
        (w.p.health, w.p.hurt, w.p.safe) = (5.0, 0.0, 0.0);
        let (x, y) = (w.p.x, w.p.y - 9.0);
        w.mine.as_mut().unwrap().shots.push(Shot { x, y, vx: 1.0, vy: 0.0, dmg: 90, life: 1.0, col: 0 });
        w.tick(0.01, &Control::default());
        if left == 0.0 {
            assert!(w.p.health <= 0.0 || w.p.map != MapId::Mine, "it burned twice")
        } else {
            assert_eq!((w.p.health, w.p.map), (1.0, MapId::Mine))
        }
    }
}

#[test]
fn each_trick_does_what_it_says() {
    let hit = |id: &str| {
        let mut w = below(50, "shade");
        don(&mut w, id);
        let at = (w.p.x + 6.0, w.p.y);
        let m = &mut w.mine.as_mut().unwrap().mons[0];
        (m.x, m.y, m.state, m.t) = (at.0, at.1, STRIKE, 0.3);
        for _ in 0..20 {
            w.tick(1.0 / 60.0, &Control::default())
        }
        4000 - w.mine.as_ref().unwrap().mons[0].hp
    };
    assert!(hit("bark_mail") > 0 && hit("gold_mail") == 0, "{} and {}", hit("bark_mail"), hit("gold_mail"));
    let mut w = below(50, "shade");
    w.p.health = 50.0;
    w.mine.as_mut().unwrap().mons.clear();
    don(&mut w, "keepers_mantle");
    for _ in 0..600 {
        w.tick(1.0 / 60.0, &Control::default())
    }
    assert!(w.p.health > 52.0, "{}", w.p.health);
    let b = sim::arms::blade("thornblade").unwrap();
    let was = w.blade_crit(b);
    don(&mut w, "pale_hood");
    assert!(w.blade_crit(b) > was + 0.05);
    let leap = |id: &str| {
        let mut w = below(50, "shade");
        don(&mut w, id);
        w.tick(0.016, &Control { mx: -1.0, jump: true, ..Default::default() });
        w.p.cool
    };
    assert!(leap("cinder_boots") < leap("gold_boots") - 0.2);
    assert!(w.trick(Trick::Mend));
    w.p.map = MapId::Farm;
    assert!(!w.trick(Trick::Mend), "only down there")
}
