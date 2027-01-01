//! The lamplighter's round, the shops' hours, and what people do when nobody is looking.
use sim::data::*;
use sim::habits::*;
use sim::map::*;
use sim::world::*;

fn town() -> World {
    let mut w = World::new(5, "Tess", "Wickfield", Avatar::default());
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    for s in &sim::works::SITES {
        w.finish_works(&[s.id])
    }
    w.ev.clear();
    w
}

#[test]
fn every_lamp_can_be_walked_to() {
    let w = town();
    let mut at = resolve_spot("lodge.table").unwrap();
    for k in 0..sim::lamps::ROUTE.len() {
        let to = resolve_spot(&format!("town.lamp{k}")).unwrap();
        assert!(w.find_path(at, to).is_some(), "lamp {k} at {:?} from {at:?} to {to:?}", sim::lamps::ROUTE[k]);
        at = to
    }
}

/// Every lamp is dark until he has been up to it, and all but the dead one burn before it is late.
#[test]
fn the_lamps_are_lit_one_by_one() {
    let mut w = town();
    w.day = 8;
    w.min = 900.0;
    w.p.map = MapId::FarmHouse;
    w.place_npcs_for_day();
    let i = npc_ix("silas").unwrap();
    let mut seen = 0;
    while w.min < 1290.0 && w.lamps.lit.len() + 1 < sim::lamps::ROUTE.len() {
        w.tick(0.1, &Control::default());
        let n = w.lamps.lit.len();
        assert!(n <= seen + 1, "{} lamps at once at {}", n - seen, w.min);
        if n > seen {
            let (x, y) = w.npcs[i].tile();
            let near = w.lamps.lit.iter().map(|k| sim::lamps::ROUTE[*k]).any(|l| (l.0 - x).abs() + (l.1 - y).abs() < 9);
            assert!(near, "lit {:?} from {:?} {x},{y}, going to {}", w.lamps.lit, w.npcs[i].map, w.npcs[i].goal);
        }
        seen = n
    }
    println!("{} lamps by {}:{:02}", seen, w.min as u32 / 60, w.min as u32 % 60);
    assert_eq!(seen + 1, sim::lamps::ROUTE.len(), "still going at {}", w.min);
    assert!(w.min < 1275.0, "finished as late as {}", w.min);
    assert!(!w.street_lamp(17, 24).1, "nobody lights that one");
}

/// Whoever keeps a shop is in it while it is open, or has left a card on the door.
#[test]
fn shops_are_kept() {
    let mut w = town();
    for day in 0..112 {
        w.day = day;
        if w.festival_today().is_some() {
            continue;
        }
        for t in &TRADES {
            if t.off == Some(w.weekday()) {
                continue;
            }
            for m in (t.from..t.to).step_by(10) {
                w.min = m as f32;
                w.schedule_npcs();
                let there = t.keepers.iter().any(|k| w.npcs[npc_ix(k).unwrap()].goal.starts_with(&format!("{}.", t.map.key())));
                assert!(there, "{:?} empty on day {day} at {}:{:02}", t.map, m / 60, m % 60);
            }
        }
    }
}

/// A door shuts for a few minutes now and then, and opens again.
#[test]
fn back_in_a_minute() {
    let mut w = town();
    let (mut shut, mut open) = (0, 0);
    for day in 0..28 {
        w.day = day;
        for m in (540..1020).step_by(5) {
            w.min = m as f32;
            for t in &TRADES {
                if w.back_soon(t.map) {
                    shut += 1;
                    assert!(w.closed(t.map).is_some())
                } else {
                    open += 1
                }
            }
        }
    }
    let part = shut as f32 / (shut + open) as f32;
    assert!((0.01..0.08).contains(&part), "shut {part} of the time");
}

/// Everybody with a washroom at home uses all of it in the course of a week, and the postman puts the letters in the box himself.
#[test]
fn clean_hands() {
    let mut w = town();
    let mut did = std::collections::BTreeMap::<usize, std::collections::BTreeSet<String>>::new();
    for day in 1..15 {
        w.day = day;
        for m in (360..1550).step_by(10) {
            w.min = m as f32;
            w.place_npcs_for_day();
            w.ev.clear();
            for (i, n) in w.npcs.iter().enumerate() {
                let g = n.goal.split('.').nth(1).unwrap();
                if matches!(g, "wc" | "bath" | "wash") {
                    did.entry(i).or_default().insert(g.into());
                }
            }
        }
    }
    for (i, d) in DATA.npcs.iter().enumerate() {
        let home = d.home.split('.').next().unwrap();
        if !w.npc_hidden(i)
            && resolve_spot(&format!("{home}.bath")).is_some()
            && w.sched_for(i).last().unwrap().1.starts_with(home)
        {
            assert!(did.get(&i).is_some_and(|s| s.contains("bath") && s.contains("wash")), "{}: {:?}", d.id, did.get(&i));
        }
    }
}

#[test]
fn letters_come_with_the_postman() {
    let mut w = town();
    w.end_day(false);
    w.p.map = MapId::Farm;
    let start = w.unread();
    let mut at = None;
    while w.min < 700.0 && at.is_none() {
        w.tick(0.1, &Control::default());
        if w.unread() > start {
            at = Some(w.min)
        }
    }
    let n = &w.npcs[npc_ix("rufus").unwrap()];
    assert!(at.is_some_and(|m| m > 380.0) && n.map == MapId::Farm, "{at:?}, and he is {:?}", n.map);
}
