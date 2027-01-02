//! Buildings that the player puts up wherever they like on the farm.
use sim::farm::*;
use sim::map::*;
use sim::*;

fn world() -> World {
    let mut w = World::new(42, "Tess", "Wickfield", Avatar::default());
    w.outfit();
    w.flags.insert("arrived".into());
    w.renown = 100_000;
    w.p.gold = 100_000;
    w.p.inv[10..].fill(None);
    if let Some(o) = w.objs.get_mut(&MapId::Farm) {
        o.retain(|t, _| !(44..76).contains(&t.0) || !(28..46).contains(&t.1))
    }
    w.ev.clear();
    w
}
/// Buy the plan, stand below the spot and mark it out. `at` is the top left corner.
fn raise(w: &mut World, id: &str, at: (i32, i32)) {
    let d = design(id).unwrap();
    for (k, n) in d.needs {
        w.give(Stack::new(it(k), *n));
    }
    assert!(w.buy_plan(d), "couldn't buy the {id}");
    mark(w, id, at);
    for _ in 0..d.days {
        w.end_day(false)
    }
    assert!(w.plotted().any(|p| p.0.id == id && p.2), "the {id} never got done");
}
fn mark(w: &mut World, id: &str, at: (i32, i32)) {
    let d = design(id).unwrap();
    w.warp(MapId::Farm, at.0 + d.door.unwrap_or(d.w / 2), at.1 + d.h);
    w.p.dir = Dir::Up;
    w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| plan_for(s.id).is_some())).unwrap();
    assert_eq!(w.plot_lay(d, None), at);
    assert_eq!(w.plot_fits(d, at), Ok(()));
    w.tick(1.0 / 60.0, &Control { use_pressed: true, use_held: true, ..Default::default() });
    assert!(w.plot_on(at.0, at.1).is_some(), "the {id} wasn't marked out: {:?}", w.ev);
    assert!(w.plan_in_hand().is_none());
}
fn walk(w: &mut World, my: f32, to: MapId) {
    for _ in 0..180 {
        w.tick(1.0 / 60.0, &Control { my, ..Default::default() });
        if w.p.map == to {
            return;
        }
    }
    panic!("never got to {to:?}, stuck at {:?} {:?}", w.p.map, w.p.tile())
}

#[test]
fn a_building_goes_where_you_put_it_and_moves_when_you_like() {
    let mut w = world();
    let gold = w.p.gold;
    raise(&mut w, "workshed", (48, 31));
    assert!(gold - w.p.gold <= 6000 && w.p.count(it("wood")) == 0);
    // in by the door, and out to the same step
    w.warp(MapId::Farm, 50, 36);
    walk(&mut w, -1.0, MapId::Workshed);
    w.put(MapId::Workshed, 3, 3, Obj::Chest(vec![Some(Stack::new(it("stone"), 7))]));
    walk(&mut w, 1.0, MapId::Farm);
    assert!((49..=51).contains(&w.p.tile().0) && w.p.tile().1 == 35, "came out at {:?}", w.p.tile());
    assert!(w.tile_blocked(MapId::Farm, 48, 31, false) && !w.tile_blocked(MapId::Farm, 50, 34, false));
    // take it down and put it up somewhere else: no charge, and what's inside is still there
    let gold = w.p.gold;
    assert!(w.buy_plan(design("workshed").unwrap()));
    assert!(w.plot_on(48, 31).is_none() && !w.tile_blocked(MapId::Farm, 48, 31, false));
    mark(&mut w, "workshed", (62, 36));
    // only one of them, however often you ask
    assert!(!w.buy_plan(design("workshed").unwrap()));
    assert_eq!(w.p.gold, gold);
    w.end_day(false);
    w.warp(MapId::Farm, 64, 41);
    walk(&mut w, -1.0, MapId::Workshed);
    assert!(w.obj(MapId::Workshed, 3, 3).is_some());
    let l = World::load(&w.save().unwrap()).unwrap();
    assert_eq!(l.plots, w.plots);
}

#[test]
fn nothing_gets_built_over_or_shut_in() {
    let w = {
        let mut w = world();
        w.warp(MapId::Farm, 56, 44);
        w
    };
    let d = design("greenhouse").unwrap();
    assert_eq!(w.plot_fits(d, (48, 31)), Ok(()));
    let copy = || {
        let mut v = World::load(&w.save().unwrap()).unwrap();
        v.warp(MapId::Farm, 56, 44);
        v
    };
    let mut v = copy();
    v.put(MapId::Farm, 50, 33, Obj::Chest(vec![None; 36]));
    assert!(v.plot_fits(d, (48, 31)).is_err(), "on top of a chest");
    let mut v = copy();
    let crop = Crop { item: it("turnip"), stage: 0, day: 0, regrowing: false, dead: false };
    v.soil.insert((50, 33), Soil { crop: Some(crop), ..Default::default() });
    assert!(v.plot_fits(d, (48, 31)).is_err(), "on top of a crop");
    let map = static_map(MapId::Farm);
    for (x, y) in (0..map.w).flat_map(|x| (0..map.h).map(move |y| (x, y))) {
        if w.plot_fits(d, (x, y)).is_err() {
            continue;
        }
        // wherever it's allowed, every way off the farm is still free
        for s in map.warps.iter().filter(|s| s.to.outdoor()) {
            assert!(!(x..x + d.w).contains(&s.x) || !(y..y + d.h).contains(&s.y), "{x},{y} is on the way to {:?}", s.to)
        }
        for dx in 0..d.w {
            assert!(map.at(x + dx, y) != G::Water, "{x},{y} stands in the pond")
        }
    }
    // and not in front of the house, where the post comes
    assert!(w.plot_fits(d, (37, 20)).is_err());
}

#[test]
fn everything_grows_under_glass() {
    let mut w = world();
    raise(&mut w, "greenhouse", (48, 31));
    w.soil.clear();
    w.soil.insert((60, 44), Soil::default());
    // the middle of winter
    w.day = 28 * 3 + 9;
    w.warp(MapId::Farm, 51, 37);
    walk(&mut w, -1.0, MapId::Greenhouse);
    assert!(w.soil.is_empty(), "the field came along");
    w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id.key() == "hoe")).unwrap();
    w.warp(MapId::Greenhouse, 6, 8);
    w.p.dir = Dir::Up;
    for i in 0..80 {
        w.tick(1.0 / 60.0, &Control { use_pressed: i == 0, ..Default::default() })
    }
    assert!(w.soil.contains_key(&(6, 7)), "the hoe did nothing");
    assert!(!w.soil[&(6, 7)].water);
    w.p.inv[11] = Some(Stack::new(it("tomato_seeds"), 3));
    w.p.sel = 11;
    w.use_item((6, 7), true);
    assert!(w.soil[&(6, 7)].crop.is_some(), "tomatoes wouldn't go in: {:?}", w.ev);
    w.put(MapId::Greenhouse, 7, 7, Obj::Machine { id: it("sprinkler"), input: None, out: None, left: 0.0 });
    for _ in 0..28 {
        w.end_day(false);
        assert!(!w.in_glass || w.p.map == MapId::Greenhouse)
    }
    w.warp(MapId::Greenhouse, 6, 8);
    let c = w.soil[&(6, 7)].crop.as_ref().unwrap();
    assert!(c.ripe() && !c.dead, "{c:?}");
    w.warp(MapId::Farm, 51, 37);
    assert!(!w.soil.contains_key(&(6, 7)), "tomatoes on the lawn");
    // and the beds come through a save, from either side of the door
    for m in [MapId::Farm, MapId::Greenhouse] {
        w.warp(m, 51, 37);
        let mut l = World::load(&w.save().unwrap()).unwrap();
        l.warp(MapId::Greenhouse, 6, 8);
        assert!(l.soil.contains_key(&(6, 7)))
    }
}

#[test]
fn the_storehouse_counts_as_your_bag() {
    let mut w = world();
    raise(&mut w, "storehouse", (48, 31));
    let chests: Vec<_> = w.objs[&MapId::Storehouse].keys().copied().collect();
    assert_eq!(chests.len(), 4);
    let m = static_map(MapId::Storehouse);
    assert!(chests.iter().all(|c| !m.is_solid(c.0, c.1)));
    w.put(
        MapId::Storehouse,
        chests[2].0,
        chests[2].1,
        Obj::Chest(vec![None, Some(Stack::new(it("wood"), 500)), Some(Stack::new(it("stone"), 500))]),
    );
    w.give(Stack::new(it("wood"), 30));
    assert_eq!(w.stock(it("wood")), 530);
    let d = design("workshed").unwrap();
    assert!(w.buy_plan(d));
    // the bag first, then the shelves
    assert!(w.p.count(it("wood")) == 0 && w.stock(it("wood")) == 330 && w.stock(it("stone")) == 420);
    let r = sim::data::DATA.recipes.iter().find(|r| r.out == it("chest")).unwrap();
    assert!(w.make(r), "a chest can't be made from what's in the storehouse");
    assert!(w.stock(it("wood")) < 330 && w.p.count(it("chest")) > 0)
}

#[test]
fn fish_in_the_pond_have_young() {
    let mut w = world();
    raise(&mut w, "fishpond", (50, 33));
    w.warp(MapId::Farm, 52, 38);
    let side = (52, 36);
    w.p.inv[11] = Some(Stack::new(it("carp"), 2));
    w.p.sel = 11;
    assert_eq!(w.hint(side), Some("Put In".into()));
    w.interact(side);
    assert!(w.p.inv[11].is_none() && w.plots["fishpond"].n == 2);
    for _ in 0..40 {
        w.end_day(false)
    }
    let p = &w.plots["fishpond"];
    assert!(p.n == SHOAL && p.spare == SPARE, "{p:?}");
    w.warp(MapId::Farm, 52, 38);
    assert_eq!(w.hint(side), Some("Take Out the Fish".into()));
    w.interact(side);
    assert_eq!(w.p.count(it("carp")), SPARE);
    // somebody else's kind has to wait until they've gone
    w.p.inv[12] = Some(Stack::new(it("trout"), 1));
    w.p.sel = 12;
    w.interact(side);
    assert_eq!(w.p.count(it("trout")), 1);
    w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id.key() == "rod")).unwrap();
    for _ in 0..SHOAL {
        assert_eq!(w.hint(side), Some("Take One Out".into()));
        w.interact(side);
    }
    w.p.sel = 12;
    w.interact(side);
    assert!(w.plots["fishpond"].fish == Some(it("trout")) && w.p.count(it("trout")) == 0);
}
