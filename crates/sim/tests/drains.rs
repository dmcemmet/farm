//! The Undersluice can't be got stuck in, whatever anybody does with the wheels.
use sim::data::*;
use sim::map::*;
use sim::mine::sluice::*;
use sim::mine::{REST, STRIKE, WIND};
use sim::world::*;
use std::collections::{BTreeMap, BTreeSet};

type T = (i32, i32);
/// Where you're standing, how high the water is, and whether the portcullis is up.
type S = (T, u32, bool);

fn maps() -> BTreeMap<(u32, bool, bool), Map> {
    let mut v = BTreeMap::new();
    for l in 0..3 {
        for up in [false, true] {
            for dry in [false, true] {
                v.insert((l, up, dry), drains(l, up, dry).0);
            }
        }
    }
    v
}
fn next(m: &BTreeMap<(u32, bool, bool), Map>, s: S) -> Vec<S> {
    let ((x, y), l, up) = s;
    let map = &m[&(l, up, false)];
    let mut v = vec![];
    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        let n = (x + dx, y + dy);
        if !map.is_solid(n.0, n.1) && map.at(n.0, n.1) != G::Water && map.warp_at(n.0, n.1).is_none() {
            v.push((n, l, up))
        }
        match map.props.iter().find(|p| p.covers(n.0, n.1)).map(|p| (p.kind.as_str(), p.var)) {
            Some(("drainwheel", k)) => {
                let [a, b] = WHEELS[k as usize];
                v.push(((x, y), if l == a { b } else { a }, up))
            }
            Some(("drainlever", _)) => v.push(((x, y), l, true)),
            _ => {}
        }
    }
    v
}
fn from(m: &BTreeMap<(u32, bool, bool), Map>, s: S) -> BTreeSet<S> {
    let mut seen = BTreeSet::from([s]);
    let mut todo = vec![s];
    while let Some(s) = todo.pop() {
        for n in next(m, s) {
            if seen.insert(n) {
                todo.push(n)
            }
        }
    }
    seen
}

#[test]
fn nobody_gets_stuck_in_the_drains() {
    let m = maps();
    let start = drains(1, false, false).1;
    let all = from(&m, (start, 1, false));
    let beside = |t: T, p: T| (t.0 - p.0).abs() + (t.1 - p.1).abs() == 1;
    for l in 0..3 {
        assert!(all.iter().any(|s| s.1 == l), "the water never stands at {l}")
    }
    for (what, p) in [("the gate", GATE), ("a paddle", PADDLES[0]), ("the other paddle", PADDLES[1]), ("the lever", LEVER)] {
        let p = if what == "the lever" { (p.0, p.1 - 1) } else { p };
        assert!(all.iter().any(|s| beside(s.0, p)), "nobody gets to {what}")
    }
    for c in [(15, 34), (5, 9), (39, 27)] {
        assert!(all.iter().any(|s| s.0 == c), "the chest at {c:?} is out of reach")
    }
    // none of it is handed to you: the gate room isn't open from the door
    let first: BTreeSet<T> = all.iter().filter(|s| s.1 == 1 && !s.2).map(|s| s.0).collect();
    assert!(!first.is_empty());
    let mut still = BTreeSet::from([start]);
    let mut todo = vec![start];
    while let Some(t) = todo.pop() {
        for n in next(&m, (t, 1, false)) {
            if n.1 == 1 && !n.2 && still.insert(n.0) {
                todo.push(n.0)
            }
        }
    }
    assert!(!still.iter().any(|t| beside(*t, GATE)) && !still.iter().any(|t| beside(*t, (LEVER.0, LEVER.1 - 1))));
    // and from anywhere that can be got to, in any state, there is a way out and a way on
    let mut back: BTreeMap<S, Vec<S>> = BTreeMap::new();
    for s in &all {
        for n in next(&m, *s) {
            back.entry(n).or_default().push(*s)
        }
    }
    for (what, goal) in [
        ("out", all.iter().filter(|s| s.0 == start).copied().collect::<Vec<_>>()),
        ("to the gate", all.iter().filter(|s| beside(s.0, GATE)).copied().collect()),
    ] {
        let mut ok: BTreeSet<S> = goal.iter().copied().collect();
        let mut todo = goal;
        while let Some(s) = todo.pop() {
            for p in back.get(&s).into_iter().flatten() {
                if ok.insert(*p) {
                    todo.push(*p)
                }
            }
        }
        let lost: Vec<_> = all.difference(&ok).take(5).collect();
        assert!(lost.is_empty(), "no way {what} from {lost:?}")
    }
}

fn down() -> World {
    let mut w = World::new(3, "Robin", "Wickfield", Avatar::default());
    w.flags.insert("sluice_open".into());
    w.enter_drains();
    w
}

#[test]
fn the_wheels_move_the_water_and_it_stays_there() {
    let mut w = down();
    assert!(w.in_drains() && w.water_mark() == 1);
    w.interact((AT[0].0, AT[0].1 - 1));
    assert_eq!(w.water_mark(), 2);
    assert!(w.map(MapId::Mine).at(14, 22) == G::Water && w.map(MapId::Mine).at(20, 11) == G::Plank);
    let l = World::load(&w.save().unwrap()).unwrap();
    assert!(l.in_drains() && l.water_mark() == 2 && l.map(MapId::Mine).at(20, 11) == G::Plank);
    // everything that lives there starts somewhere it can be
    for m in &w.mine.as_ref().unwrap().mons {
        let t = ((m.x / 16.0) as i32, (m.y / 16.0) as i32);
        assert!(!w.map(MapId::Mine).is_solid(t.0, t.1), "{} in the wall at {t:?}", m.k().id);
    }
}

#[test]
fn the_bellkeeper_goes_home_and_the_gate_is_shut() {
    let mut w = down();
    let (gx, gy) = GATE;
    w.p.gold = 0;
    w.interact(GATE);
    assert!(!w.flag("sluice_shut"));
    // a paddle strands her, and isn't ready again straight away
    (w.p.x, w.p.y) = (PADDLES[0].0 as f32 * 16.0 + 8.0, PADDLES[0].1 as f32 * 16.0 + 28.0);
    w.p.safe = 1e9;
    w.interact(PADDLES[0]);
    let eel = |w: &World| w.mine.as_ref().unwrap().mons.iter().position(|m| m.k().id == "eel");
    let i = eel(&w).unwrap();
    assert!(w.map(MapId::Mine).at(50, 12) == G::Dirt && w.mine.as_ref().unwrap().mons[i].there());
    for _ in 0..(DRAINED * 60.0) as u32 + 30 {
        w.tick(1.0 / 60.0, &Control::default())
    }
    assert_eq!(w.map(MapId::Mine).at(50, 12), G::Water);
    w.interact(PADDLES[1]);
    assert_eq!(w.map(MapId::Mine).at(50, 12), G::Water, "the cistern has to fill first");
    let i = eel(&w).unwrap();
    w.hurt_mon(i, 99999, false, (0.0, 0.0));
    assert!(w.flag("eel_gone") && eel(&w).is_none() && w.map(MapId::Mine).at(50, 12) == G::Dirt);
    w.p.give(Stack::new(it("sluice_wheel"), 1));
    w.interact((gx + 1, gy));
    assert!(!w.flag("sluice_shut"), "not without the bell");
    w.interact(BELL);
    assert!(w.flag("bell_found") && w.p.count(it("chapel_bell")) == 1);
    w.interact((gx + 1, gy));
    assert!(w.flag("sluice_shut") && w.p.count(it("sluice_wheel")) == 0);
    w.enter_drains();
    assert!(w.mine.as_ref().unwrap().mons.is_empty());
}

#[test]
fn the_fen_drops_a_yard_and_nobody_is_left_in_a_wall() {
    use sim::map::{low_fen, static_map};
    let (old, new) = (static_map(MapId::Fen), low_fen(0));
    for y in 0..old.h {
        for x in 0..old.w {
            // ground stays ground: only water has turned into something else
            assert!(old.at(x, y) == new.at(x, y) || old.at(x, y) == G::Water, "({x},{y})");
            assert!(new.at(x, y) == G::Water || !new.is_deep(x, y), "({x},{y}) still thinks that it's under water");
            if old.at(x, y) != G::Water {
                assert_eq!(old.is_solid(x, y), new.is_solid(x, y), "({x},{y})")
            }
        }
    }
    assert!(old.warps.iter().zip(&new.warps).all(|(a, b)| (a.x, a.y, a.to) == (b.x, b.y, b.to)) && old.spots == new.spots);
    assert_eq!(new.props.iter().filter(|p| p.kind == "mudhouse").count(), 9);
    // the morning after the gate is shut, and not before
    let mut w = World::new(3, "Robin", "Wickfield", Avatar::default());
    w.end_day(false);
    assert!(w.map(MapId::Fen).props.iter().all(|p| p.kind != "mudhouse"));
    w.flags.insert("sluice_shut".into());
    w.end_day(false);
    assert!(w.map(MapId::Fen).props.iter().any(|p| p.kind == "mudhouse"));
    let l = World::load(&w.save().unwrap()).unwrap();
    assert!(l.map(MapId::Fen).props.iter().any(|p| p.kind == "mudhouse"));
}

/// The job from end to end: two halves of a wheel, a key behind a clock, and a hole in a bank.
#[test]
fn the_way_down_to_the_gate() {
    let mut w = World::new(3, "Robin", "Wickfield", Avatar::default());
    let arch = |w: &mut World| {
        w.p.map = MapId::Fen;
        w.interact((fen::CULVERT.0 + 1, fen::CULVERT.1 + 1))
    };
    arch(&mut w);
    assert!(!w.in_drains(), "it's locked to begin with");
    (w.scene, w.min) = (None, 700.0);
    w.place_npcs_for_day();
    w.errands.insert("sluice_way".into(), (0, 0));
    w.p.give(Stack::new(it("iron_bar"), 5));
    let talk = |w: &mut World, who: &str| {
        let i = npc_ix(who).unwrap();
        assert_eq!(w.errand_with(i), Some("sluice_way"), "{who}");
        w.npcs[i].met = true;
        w.talk(i);
        for _ in 0..40 {
            if w.chat.is_some() {
                w.chat_advance(0)
            }
        }
    };
    talk(&mut w, "emeric");
    talk(&mut w, "emeric");
    assert_eq!((w.p.count(it("sluice_wheel")), w.p.count(it("iron_bar"))), (1, 0));
    talk(&mut w, "greta");
    arch(&mut w);
    assert!(w.in_drains());
}

/// Seconds it took, whether she went, and what it cost; with a gold sword, silver on, and `suppers` meals in the bag.
fn bout(seed: u64, careful: bool, mut suppers: u32) -> (f32, bool, f32) {
    let mut w = down();
    w.rng = sim::rng::Rng::new(seed);
    (w.scene, w.freeze_time) = (None, true);
    w.p.xp[S_COMBAT] = 3300;
    w.p.tiers.insert("sword".into(), 3);
    w.p.inv[0] = Some(Stack::new(it("sword"), 1));
    w.p.sel = 0;
    w.p.worn = ["silver_helm", "silver_mail", "silver_boots"].map(|i| Some(it(i)));
    w.enter_drains();
    w.mine.as_mut().unwrap().mons.retain(|m| m.k().id == "eel");
    (w.p.x, w.p.y) = (50.0 * 16.0, 19.0 * 16.0);
    let (mut cost, mut was) = (0.0, w.p.health);
    for n in 0..60 * 400 {
        let Some(m) = w.mine.as_ref().and_then(|m| m.mons.first()).filter(|_| w.in_drains()) else {
            return (n as f32 / 60.0, w.flag("eel_gone"), cost);
        };
        let (dx, dy) = (m.x - w.p.x, m.y - w.p.y);
        let l = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / l, dy / l);
        let mut c = Control { aim: Some((m.x, m.y - 8.0)), ..Default::default() };
        let shot = w.mine.as_ref().unwrap().shots.iter().any(|s| {
            let (sx, sy) = (w.p.x + s.vx * -0.12 - s.x, w.p.y - 9.0 + s.vy * -0.12 - s.y);
            sx * sx + sy * sy < 13.0 * 13.0
        });
        if m.state == REST || !careful {
            if l > if m.fed > 0.0 { 44.0 } else { 24.0 } {
                (c.mx, c.my) = (ux, uy)
            } else {
                c.use_pressed = n % 6 == 0
            }
        } else if matches!(m.state, WIND | STRIKE) {
            // out of the way of it, along the edge
            (c.mx, c.my) = (-uy, ux);
            c.jump = m.state == WIND && m.t < 0.1 || m.state == STRIKE && l < 50.0
        } else if l < 50.0 {
            (c.mx, c.my) = (-ux * 0.6 + uy * 0.5, -uy * 0.6 - ux * 0.5)
        }
        c.jump |= careful && shot;
        w.tick(1.0 / 60.0, &c);
        cost += (was - w.p.health).max(0.0);
        if w.p.health < 35.0 && suppers > 0 && w.in_drains() {
            suppers -= 1;
            w.p.health = (w.p.health + 45.0).min(w.p.max_health)
        }
        was = w.p.health
    }
    (400.0, false, cost)
}
#[test]
fn the_bellkeeper_is_a_fair_fight() {
    let run = |careful, food| (1..=12).map(|s| bout(s * 77, careful, food)).collect::<Vec<_>>();
    let wins = |v: &[(f32, bool, f32)]| v.iter().filter(|b| b.1).count();
    let (rash, fed) = (run(false, 2), run(true, 5));
    println!("{rash:?}\n{fed:?}");
    assert!(wins(&rash) <= 4, "hitting and hoping: {rash:?}");
    assert!(wins(&fed) >= 9, "watching her, with supper in the bag: {fed:?}");
    assert!(fed.iter().filter(|b| b.1).all(|b| b.0 > 35.0), "she makes you work for it: {fed:?}");
}
