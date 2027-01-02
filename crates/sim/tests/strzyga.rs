//! The fight under the Mausoleum, played by somebody who watches her and by somebody who doesn't.
use sim::mine::{strzyga::*, *};
use sim::{data::*, map::*, world::*};

fn below(seed: u64, tier: u8, xp: u32) -> World {
    let mut w = World::new(seed, "Tester", "Farm", Default::default());
    w.flags.extend(["hush_open", "hush_done", "hunter_here"].map(String::from));
    w.errands.insert("hunter".into(), (8, 0));
    w.seen_events.insert("hunter_down".into());
    w.p.xp[S_COMBAT] = xp;
    w.p.tiers.insert("sword".into(), tier);
    w.give(Stack::new(it("sword"), 1));
    w.p.sel = w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id == it("sword"))).unwrap();
    w.p.worn = ["silver_helm", "silver_mail", "silver_boots"].map(|i| Some(it(i)));
    w.min = 20.5 * 60.0;
    w.p.map = MapId::Listening;
    (w.p.x, w.p.y) = (5.0 * 16.0 + 8.0, 5.0 * 16.0 + 13.0);
    w.ev.clear();
    w.scene = None;
    w.interact(sim::hunter::STAIR);
    w
}

/// Seconds it took, whether she lost, and how much health it cost; somebody with `suppers` meals in the bag.
fn bout(seed: u64, careful: bool, mut suppers: u32) -> (f32, bool, f32) {
    let mut w = below(seed, 3, 3300);
    assert_eq!(w.p.map, MapId::Mine);
    let (mut cost, mut was) = (0.0, w.p.health);
    for n in 0..60 * 400 {
        let Some(mine) = w.mine.as_ref().filter(|_| w.p.map == MapId::Mine && w.scene.is_none()) else {
            return (n as f32 / 60.0, w.scene.as_ref().is_some_and(|s| s.id == "unsaid_end"), cost);
        };
        let Some(m) = mine.mons.first() else { return (n as f32 / 60.0, true, cost) };
        let (dx, dy) = (m.x - w.p.x, m.y - w.p.y);
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / l, dy / l);
        let mut c = Control { aim: Some((m.x, m.y - 8.0)), ..Default::default() };
        let open = m.reel > 0.0 || m.state == REST || m.state == STRIKE && m.what == FEED || m.state == WIND && m.what == FEED;
        let near = mine.shots.iter().any(|s| {
            let (sx, sy) = (w.p.x + s.vx * -0.12 - s.x, w.p.y - 9.0 + s.vy * -0.12 - s.y);
            sx * sx + sy * sy < 13.0 * 13.0
        });
        if !careful || open {
            if l > 24.0 {
                (c.mx, c.my) = (ux, uy)
            } else {
                c.use_pressed = n % 6 == 0
            }
        } else {
            // round the room, and not into the wall
            let (cx, cy) = (15.5 * 16.0 - w.p.x, 11.5 * 16.0 - w.p.y);
            let out = if l < 86.0 { -1.0 } else { 0.2 };
            (c.mx, c.my) = (ux * out - uy * 0.8 + cx * 0.007, uy * out + ux * 0.8 + cy * 0.009);
            let lunge = m.state == STRIKE && m.what == CLAWS && l < 56.0;
            let land = m.state == STRIKE && m.what == SWOOP && l < 60.0;
            c.jump = lunge || land || m.what == FURY && m.state == WIND && m.t < 0.12 && l < 70.0
        }
        if careful && near {
            c.jump = true
        }
        w.tick(1.0 / 60.0, &c);
        cost += (was - w.p.health).max(0.0);
        if w.p.health < 35.0 && suppers > 0 && w.p.map == MapId::Mine {
            suppers -= 1;
            w.p.health = (w.p.health + 45.0).min(w.p.max_health)
        }
        was = w.p.health
    }
    (400.0, false, cost)
}

#[test]
fn she_is_hard_and_she_is_fair() {
    let run = |careful, food| (1..=12).map(|s| bout(s * 77, careful, food)).collect::<Vec<_>>();
    let wins = |v: &[(f32, bool, f32)]| v.iter().filter(|b| b.1).count();
    let (rash, fed, none) = (run(false, 6), run(true, 6), run(true, 0));
    assert_eq!(wins(&rash), 0, "hitting and hoping: {rash:?}");
    assert!(wins(&fed) >= 8, "watching her, with supper in the bag: {fed:?}");
    assert!(wins(&none) <= 4, "nobody does it on an empty stomach: {none:?}");
    assert!(fed.iter().filter(|b| b.1).all(|b| b.0 > 60.0 && b.2 > 80.0), "she makes you work for it: {fed:?}");
}

#[test]
fn he_only_takes_you_down_when_you_are_ready() {
    for (tier, xp, lets) in [(3, 3300, true), (3, 3299, false), (2, 3300, false), (0, 0, false), (5, 15000, true)] {
        let mut w = below(5, tier, xp);
        assert_eq!(w.p.map == MapId::Mine, lets, "sword {tier}, {xp} points");
        assert_eq!(w.not_yet().is_none(), lets);
        if !lets {
            assert!(w.ev.iter().any(|e| matches!(e, Ev::Guest(..))), "he says why");
            w.seen_events.remove("hunter_down");
            w.check_events();
            assert!(w.scene.is_none(), "and the stair stays shut")
        }
    }
    let mut w = below(5, 5, 15000);
    w.p.worn[1] = None;
    assert!(w.not_yet().is_some_and(|s| s.contains("shirt")));
}

#[test]
fn she_shows_everything_she_has() {
    let mut seen = std::collections::BTreeSet::new();
    let mut w = below(9, 3, 3300);
    for n in 0..60 * 200 {
        if n % 900 == 0 {
            // over to the other side of the room: some of it she only does from a distance
            let side = if n % 1800 == 0 { 6.0 } else { 24.0 };
            (w.p.x, w.p.y) = (side * 16.0, 14.0 * 16.0)
        }
        w.p.health = w.p.max_health;
        w.tick(1.0 / 60.0, &Control::default());
        let m = &mut w.mine.as_mut().unwrap().mons[0];
        // worn down slowly, and never to the end
        if n % 60 == 0 {
            m.hp = (m.hp - m.max / 90).max(m.max / 20)
        }
        if m.state == STRIKE || m.state == REST && m.what == FURY {
            seen.insert((m.what, temper(m)));
        }
    }
    for what in [CLAWS, QUILLS, SWOOP, SCREAM, FEED, FURY] {
        assert!(seen.iter().any(|s| s.0 == what), "{what} of {seen:?}")
    }
    // and a meal that's spilt leaves her reeling
    let m = &mut w.mine.as_mut().unwrap().mons[0];
    (m.state, m.what, m.t, m.len, m.hp, m.held, m.reel) = (STRIKE, FEED, 2.0, 3.6, m.max / 2, m.max / 2, 0.0);
    m.mood = 1;
    m.hp -= m.max / 20;
    w.tick(1.0 / 60.0, &Control::default());
    assert!(w.mine.as_ref().unwrap().mons[0].reel > 1.0);
}

#[test]
fn everything_can_be_practised() {
    for k in 0..sim::drill::DRILLS.len() {
        for kit in 0..2 {
            let mut w = sim::drill::drill(k, kit, 11);
            let name = sim::drill::DRILLS[k].0;
            assert_eq!(w.p.map, MapId::Mine, "{name}");
            assert!(w.p.inv.iter().flatten().filter(|s| sim::arms::is_weapon(s.id.key())).count() >= 4, "{name}");
            for _ in 0..120 {
                w.tick(1.0 / 60.0, &Control::default())
            }
            assert!(w.mine.is_some(), "{name}")
        }
    }
}

#[test]
fn a_gift_that_does_not_fit_is_never_sold() {
    let mut w = World::new(5, "F", "F", Avatar::default());
    w.outfit();
    w.p.inv = vec![Some(Stack::new(it("stone"), 999)); w.p.inv.len()];
    w.give(Stack::new(it("old_silver"), 1));
    let held = |w: &World| w.p.inv.iter().flatten().any(|s| s.id == it("old_silver"));
    w.end_day(false);
    assert!(!held(&w) && w.ship.len() == 1, "it waits for some room");
    w.p.inv[3] = None;
    w.end_day(false);
    assert!(held(&w) && w.ship.is_empty());
}
