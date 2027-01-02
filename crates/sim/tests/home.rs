//! Furnishing the house, decorating it, and the cellar under it.
use sim::data::*;
use sim::home::*;
use sim::map::*;
use sim::player::*;
use sim::works::Stage;
use sim::*;

fn world() -> World {
    let mut w = World::new(7, "Ash", "Wickfield", Default::default());
    w.finish_works(&[]);
    w.p.map = MapId::FarmHouse;
    w.p.gold = 500_000;
    w
}
fn piece(kind: &str, suite: u8, x: i32, y: i32, turn: u8) -> Piece {
    Piece { kind: kind.into(), suite, x, y, turn }
}

#[test]
fn odiles_things_stand_where_they_fit() {
    for level in 0..3 {
        let mut w = world();
        w.p.house = level;
        w.refit();
        // by the door, which has to stay open from everywhere
        (w.p.x, w.p.y) = (8.0 * 16.0, 9.0 * 16.0 + 8.0);
        for i in 0..w.home.pieces.len() {
            let p = w.lift_piece(i).unwrap();
            assert!(w.fits(&p).is_ok(), "house {level}: {} at {},{}: {:?}", p.kind, p.x, p.y, w.fits(&p));
            w.return_piece(p);
        }
        let (x, y) = w.bedside();
        assert!(!w.tile_blocked(MapId::FarmHouse, x, y, false));
        assert_eq!(w.room_count(), [2, 3, 4][level as usize]);
    }
}

#[test]
fn a_chair_is_bought_put_down_moved_and_put_away() {
    let mut w = world();
    let (g, k) = (w.p.gold, kind("armchair").unwrap());
    assert!(w.buy_piece(k, 1) && w.p.gold == g - w.piece_price(k, 1));
    assert_eq!(w.home.store, [(("armchair".to_string(), 1), 1)].into_iter().collect::<Vec<_>>());
    let mut p = w.take_stored(&("armchair".into(), 1), 0, 0).unwrap();
    assert!(w.home.store.is_empty());
    // not in a wall, not on the table, not in the doorway
    for (x, y) in [(0, 0), (11, 5), (7, 9), (15, 4)] {
        (p.x, p.y) = (x, y);
        assert!(w.set_piece(p.clone()).is_err(), "{x},{y}");
    }
    (p.x, p.y) = (5, 7);
    assert!(w.set_piece(p.clone()).is_ok());
    let i = w.home.at((5, 7)).unwrap();
    assert_eq!(w.home.pieces[i], p);
    assert!(w.map(MapId::FarmHouse).props.iter().any(|q| q.kind == "armchair" && q.suite == 1 && (q.x, q.y) == (5, 7)));
    let p = w.lift_piece(i).unwrap();
    w.stow_piece(p);
    assert!(w.home.at((5, 7)).is_none() && w.home.store.len() == 1);
    // no money, no chair
    w.p.gold = 1;
    assert!(!w.buy_piece(k, 1) && w.home.store.len() == 1);
}

#[test]
fn there_is_always_a_bed() {
    let mut w = world();
    let i = w.home.pieces.iter().position(|p| p.kind == "bed").unwrap();
    let bed = w.lift_piece(i).unwrap();
    assert!(!w.may_stow(&bed));
    w.return_piece(bed);
    assert!(w.buy_piece(kind("cot").unwrap(), 1));
    let mut c = w.take_stored(&("cot".into(), 1), 0, 0).unwrap();
    let spot = (0..8).flat_map(|y| (16..25).map(move |x| (x, y))).find(|t| {
        (c.x, c.y) = *t;
        w.fits(&c).is_ok()
    });
    assert!(spot.is_some() && w.set_piece(c).is_ok());
    let bed = w.lift_piece(w.home.pieces.iter().position(|p| p.kind == "bed").unwrap()).unwrap();
    assert!(w.may_stow(&bed));
    w.stow_piece(bed);
    // and you wake beside the one that's left
    let (x, y) = w.bedside();
    let c = w.home.pieces.iter().find(|p| p.kind == "cot").unwrap();
    assert!((x - c.x).abs() <= 2 && (y - c.y).abs() <= 3);
}

#[test]
fn no_wall_of_wardrobes() {
    // a row of them across the kitchen would shut the bedroom off
    let mut w = world();
    w.home.pieces.retain(|p| p.kind == "bed");
    w.refit();
    (w.p.x, w.p.y) = (8.0 * 16.0, 9.0 * 16.0 + 8.0);
    let mut shut = false;
    for y in 2..9 {
        shut |= w.set_piece(piece("nightstand", 0, 14, y, 0)).is_err()
    }
    assert!(shut);
}

#[test]
fn everything_on_sale_can_be_put_somewhere() {
    let mut w = world();
    w.p.house = 2;
    w.home.pieces.retain(|p| p.kind == "bed");
    w.refit();
    (w.p.x, w.p.y) = (8.0 * 16.0, 9.0 * 16.0 + 8.0);
    let (mw, mh) = (w.map(MapId::FarmHouse).w, w.map(MapId::FarmHouse).h);
    for k in KINDS {
        for turn in 0..k.turns.max(1) {
            let n = (0..mw * mh).filter(|i| w.fits(&piece(k.id, 0, i % mw, i / mw, turn)).is_ok()).count();
            assert!(n > 5, "{} turned {turn}: {n} places", k.id)
        }
    }
}

#[test]
fn papers_are_paid_for_once() {
    let mut w = world();
    assert_eq!(w.look_price("paper", 0), 0);
    let g = w.p.gold;
    assert!(w.look_price("paper", 3) > 0 && w.buy_look("paper", 3) && w.p.gold < g);
    let g = w.p.gold;
    w.redecorate("paper", 0, 3);
    w.redecorate("paper", 1, 3);
    w.redecorate("paper", 0, 0);
    assert!(w.home.decor[0].paper == 0 && w.home.decor[1].paper == 3 && w.p.gold == g);
    assert!(w.buy_look("paper", 3) && w.p.gold == g);
}

#[test]
fn the_house_survives_a_save() {
    let mut w = world();
    w.home.pieces.push(piece("globe", 0, 6, 7, 0));
    w.home.outside = [2, 1, 3];
    w.dig_cellar();
    w.refit();
    let l = World::load(&w.save().unwrap()).unwrap();
    assert!(l.home == w.home && l.cellar);
    assert!(l.map(MapId::FarmHouse).props.iter().any(|p| p.kind == "globe"));
}

#[test]
fn a_cellar_makes_wine_better() {
    let mut w = world();
    w.renown = 100_000;
    for (k, n) in [("stone", 200), ("wood", 150), ("iron_bar", 4)] {
        w.give(Stack::new(it(k), n));
    }
    // a chest in the way, first
    let (x, y, ..) = CELLAR_PLOT;
    w.put(MapId::Farm, x, y, Obj::Chest(vec![None; 36]));
    assert!(!w.order_build("cellar"));
    w.remove(MapId::Farm, x, y);
    assert!(w.stage("roof") == Stage::Done && w.order_build("cellar"));
    for _ in 0..4 {
        w.end_day(false)
    }
    assert!(w.cellar && w.build_queue.is_none() && !w.order_build("cellar"));
    // down the steps and back up
    w.p.map = MapId::Farm;
    assert!(w.tile_blocked(MapId::Farm, x, y, false) && !w.tile_blocked(MapId::Farm, x, y + 1, false));
    let (ex, ey) = interior_entry(MapId::Cellar);
    w.warp(MapId::Cellar, ex, ey);
    assert!(!w.tile_blocked(MapId::Cellar, ex, ey, false));
    let up = w.map(MapId::Cellar).warp_at(ex, ey - 1).unwrap();
    assert!(up.to == MapId::Farm && !w.tile_blocked(MapId::Farm, up.tx, up.ty, false));
    let walk = Control { my: -1.0, ..Default::default() };
    for _ in 0..120 {
        w.tick(1.0 / 60.0, &walk);
        if w.p.map == MapId::Farm {
            break;
        }
    }
    assert!(w.p.map == MapId::Farm, "stuck at the foot of the steps");
    w.warp(MapId::Cellar, ex, ey);
    // six bottles in one of Bram's casks
    let (c, _) = w.objs[&MapId::Cellar].iter().find(|o| matches!(o.1, Obj::Machine { .. })).map(|o| (*o.0, 0)).unwrap();
    let wine = Stack { of: Some(it("grape")), ..Stack::new(it("wine"), 8) };
    w.p.inv[0] = Some(wine.clone());
    w.p.sel = 0;
    w.work_machine(c.0, c.1);
    assert_eq!(w.p.inv[0].as_ref().unwrap().n, 2);
    w.p.inv[0] = None;
    let want = [7, 21, 49];
    for day in 1..=50 {
        w.end_day(false);
        let Some(Obj::Machine { out, .. }) = w.obj(MapId::Cellar, c.0, c.1) else { panic!() };
        let q = want.iter().filter(|d| day >= **d).count() as u8;
        assert_eq!(out.as_ref().map_or(0, |o| o.q), q, "after {day} nights");
    }
    w.p.map = MapId::Cellar;
    w.work_machine(c.0, c.1);
    let got = w.p.inv.iter().flatten().find(|s| s.id == it("wine")).unwrap();
    assert!(got.n == 6 && got.q == 3 && got.price() == wine.price() * 2);
}
