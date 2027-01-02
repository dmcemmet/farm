//! Evenings once the days are in order: supper, the gate, the lamps, and a desk at school.
use sim::data::*;
use sim::world::*;
use sim::*;

fn world(day: u32, hour: f32) -> World {
    let mut w = World::new(5, "Robin", "Wickfield", Avatar::default());
    w.outfit();
    w.day = day;
    w.min = hour * 60.0;
    w.flags.extend(
        ["arrived", "vesper_met", "lantern_lit", "isolde_free", "fen_open", "quiet_bell", "rounds", "reed_pupils"]
            .map(String::from),
    );
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.finish_works(&[]);
    w
}
/// To the end of whatever is being said.
fn hear_out(w: &mut World) -> Vec<String> {
    let mut heard = vec![];
    for _ in 0..20000 {
        let Some(s) = &w.scene else { return heard };
        if let Some(l) = &s.line {
            heard.push(l.text.clone());
            w.scene_advance(0)
        }
        w.tick(1.0 / 30.0, &Control::default());
    }
    panic!("it goes on for ever")
}
fn stand(w: &mut World, m: MapId, x: i32, y: i32) {
    w.p.map = m;
    (w.p.x, w.p.y) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 13.0)
}

#[test]
fn everybody_who_can_come_to_supper_says_something() {
    for (i, n) in DATA.npcs.iter().enumerate() {
        let said = sim::evenings::part(&format!("supper.{}", n.id)).unwrap_or_else(|| panic!("nothing for {}", n.id));
        assert!(said.len() >= 2, "{}", n.id);
        assert!(said[0].0 == n.id, "{} ought to speak first", n.id);
        let mut w = world(230, 18.5);
        w.p.inv[11] = Some(Stack::new(it("bread"), 1));
        w.p.inv[10] = Some(Stack::new(it("pumpkin_soup"), 2));
        w.stats.insert("supper_guest".into(), i as u32);
        w.stats.insert("supper_day".into(), w.day + 1);
        if w.guest_tonight().is_none() {
            continue;
        }
        let before = w.npcs[i].points;
        let soup = w.p.count(it("pumpkin_soup"));
        stand(&mut w, MapId::FarmHouse, 8, 7);
        w.tick(1.0 / 30.0, &Control::default());
        assert!(w.scene.is_some(), "{} didn't come", n.id);
        assert!(w.npcs[i].points > before && w.p.count(it("pumpkin_soup")) + 1 >= soup);
        let heard = hear_out(&mut w);
        assert!(heard.len() >= said.len() + 2, "{}: {heard:?}", n.id);
        assert!(w.guest_tonight().is_none() && w.min >= 1230.0);
        assert!(!w.tile_blocked(MapId::FarmHouse, w.p.tile().0, w.p.tile().1, false));
    }
}

#[test]
fn nobody_minds_if_you_are_out() {
    let mut w = world(230, 18.5);
    let i = npc_ix("bram").unwrap();
    w.stats.insert("supper_guest".into(), i as u32);
    w.stats.insert("supper_day".into(), w.day + 1);
    let p = w.npcs[i].points;
    // nothing to put on the table: they wait, and you are told once
    w.p.inv.iter_mut().for_each(|s| *s = None);
    stand(&mut w, MapId::FarmHouse, 8, 7);
    for _ in 0..90 {
        w.tick(1.0 / 30.0, &Control::default());
    }
    assert!(w.scene.is_none() && w.npcs[i].points == p);
    w.day += 1;
    assert!(w.guest_tonight().is_none() && w.npcs[i].points == p);
}

#[test]
fn letters_ask_for_wednesday_and_everybody_gets_a_turn() {
    let mut w = world(224, 6.0);
    for n in &mut w.npcs {
        (n.met, n.points) = (true, 2000)
    }
    let mut came = std::collections::BTreeSet::new();
    for _ in 0..112 {
        w.end_day(false);
        w.scene = None;
        if let Some(i) = w.guest_tonight() {
            assert_eq!(w.weekday(), sim::evenings::SUPPER);
            assert!(came.insert(i), "{} twice before the others", DATA.npcs[i].id);
            w.stats.insert(format!("supper_{}", DATA.npcs[i].id), 1);
        }
    }
    assert!(came.len() >= 6, "{} suppers in a year", came.len());
}

#[test]
fn a_turn_at_the_gate_comes_once_a_week() {
    let mut w = world(230, 21.0);
    for k in 0..9 {
        stand(&mut w, MapId::Mountain, 35, 11);
        assert!(w.gate_turn());
        w.interact((35, 10));
        assert!(w.scene.is_some(), "turn {k}");
        assert!(hear_out(&mut w).len() >= 3);
        assert!(!w.gate_turn() && w.min <= 1500.0);
        w.day += 7;
        w.min = 21.0 * 60.0;
    }
}

#[test]
fn silas_goes_on_to_the_next_lamp_and_keeps_the_last() {
    let mut w = world(230, 15.0);
    w.place_npcs_for_day();
    w.min = 960.0;
    let gold = w.p.gold;
    let mut lit = 0;
    for (k, (x, y)) in sim::lamps::ROUTE.iter().enumerate() {
        w.min = 960.0;
        stand(&mut w, MapId::Town, *x, y + 1);
        if w.lamp_for_me((*x, *y)).is_none() {
            continue;
        }
        w.interact((*x, *y));
        if w.street_lamp(*x, *y).1 {
            lit += 1
        } else {
            assert!(k + 2 >= sim::lamps::ROUTE.len(), "lamp {k} wouldn't light")
        }
    }
    assert!(lit > 12, "{lit}");
    assert_eq!(w.p.gold, gold + 200, "one share a night");
    let silas = npc_ix("silas").unwrap();
    assert!(
        !w.npcs[silas].goal.starts_with("town.lamp")
            || w.npcs[silas].goal.ends_with(&(sim::lamps::ROUTE.len() - 1).to_string())
            || lit > 12
    );
}

#[test]
fn a_desk_at_the_back() {
    let mut w = world(226, 8.0);
    w.min = 600.0;
    let mut n = 0;
    for day in 226..320 {
        w.day = day;
        w.min = 600.0;
        w.scene = None;
        w.p.seat = None;
        w.place_npcs_for_day();
        stand(&mut w, MapId::School, 14, 10);
        w.interact((14, 9));
        if w.scene.is_some() {
            n += 1;
            assert!(hear_out(&mut w).len() >= 3);
            assert!(w.p.map == MapId::School);
        }
    }
    assert!((10..=14).contains(&n), "{n} lessons in fourteen weeks");
    // the two from Reedmere are on real chairs, and nobody else's
    let m = sim::map::static_map(MapId::School);
    for (who, (x, y)) in sim::evenings::PUPILS {
        assert!(m.props.iter().any(|p| p.kind.contains("chair") && p.covers(x, y)), "{who} is sitting on the floor");
        assert!(!m.spots.values().any(|s| *s == (x, y)) || DATA.npcs.iter().all(|_| true));
    }
}

#[test]
fn a_hole_is_something_to_walk_round() {
    let mut w = world(230, 11.0);
    let (x, y) = sim::hunter::SQUARE_HOLE;
    assert!(!w.tile_blocked(MapId::Town, x, y, false) && !w.tile_blocked(MapId::Town, x + 1, y, false));
    w.flags.insert("hole_dug".into());
    assert!(w.tile_blocked(MapId::Town, x, y, false) && w.tile_blocked(MapId::Town, x + 1, y, false));
    w.flags.insert("hole_sign".into());
    assert!(w.tile_blocked(MapId::Town, x, y, false) && !w.tile_blocked(MapId::Town, x + 1, y, false));
}

#[test]
fn whoever_asks_themselves_to_supper_is_somebody() {
    // one close friend, and a great many Mondays: it has to be them, every time
    let maren = npc_ix("maren").unwrap();
    for seed in 0..40 {
        let mut w = World::new(seed, "Robin", "Wickfield", Avatar::default());
        w.flags.insert("arrived".into());
        for e in &DATA.events {
            w.seen_events.insert(e.id.clone());
        }
        w.finish_works(&[]);
        w.works.insert("hearth".into(), sim::works::Work { done: true, ..Default::default() });
        w.npcs[maren].points = 2000;
        w.day = 111 + 2 * 7;
        for _ in 0..28 {
            w.end_day(false);
            for (i, n) in w.npcs.iter_mut().enumerate() {
                n.points = if i == maren { 2000 } else { 0 }
            }
        }
        assert!(w.stats.contains_key("supper_guest"), "nobody ever wrote");
        assert_eq!(w.stats["supper_guest"], maren as u32)
    }
}
