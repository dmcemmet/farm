//! Reedmere put back together: the order of the jobs, the ground between them, and the people who come home.
use sim::data::*;
use sim::map::{fen::*, *};
use sim::reed::*;
use sim::works::*;
use sim::world::*;

/// The morning after the gate is shut, with everything there is to see already seen.
fn dry() -> World {
    let mut w = World::new(4, "Robin", "Wickfield", Avatar::default());
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.finish_works(&[]);
    w.flags.extend(["fen_open", "fen_done", "fen_lit", "sluice_shut", "fen_low", "fen_seen"].map(String::from));
    w.ev.clear();
    w.end_day(false);
    w
}
fn all_done(w: &mut World) {
    w.finish_reed();
    w.end_day(false);
    assert_eq!(w.reed, 12)
}
fn who(n: &str) -> usize {
    npc_ix(n).unwrap()
}

#[test]
fn one_job_follows_another_and_people_come_home() {
    let mut w = dry();
    for _ in 0..12 {
        w.end_day(false)
    }
    assert!(w.flag("reed_dry") && w.reed_work().is_none(), "nobody starts before they've talked about it");
    w.flags.insert("reed_begun".into());
    for (k, s) in REED.iter().enumerate() {
        for f in s.folk {
            assert!(w.npc_hidden(who(f)), "{f} is early")
        }
        for _ in 0..=REST {
            w.end_day(false)
        }
        assert_eq!(w.reed_work().map(|x| x.id), Some(s.id));
        assert!(w.work_sign(MapId::Fen, SIGN.0, SIGN.1) && w.quests.contains(&format!("work_{}", s.id)));
        assert!(w.work_at(MapId::Fen, SIGN.0, SIGN.1).is_some_and(|x| x.id == s.id));
        w.p.gold = s.gold as i64;
        for (i, n) in s.needs {
            w.p.inv[20] = Some(sim::Stack::new(it(i), *n));
            w.give_to_work(s.id);
            w.p.inv[20] = None
        }
        assert_eq!((w.stage(s.id), w.p.gold), (Stage::Raising, 0), "{}", s.id);
        assert_eq!(w.reed as usize, k * 2 + 1);
        let mut nights = 0;
        while w.stage(s.id) != Stage::Done {
            w.end_day(false);
            nights += 1;
            assert!(nights <= s.days + 1)
        }
        assert_eq!(w.reed as usize, k * 2 + 2);
        assert!(w.flag(&format!("built_{}", s.id)) && w.quests_done.contains(&format!("work_{}", s.id)));
        for f in s.folk {
            assert!(!w.npc_hidden(who(f)) && w.npcs[who(f)].map != MapId::Void, "{f} never came")
        }
        let l = World::load(&w.save().unwrap()).unwrap();
        assert_eq!((l.reed, l.stage(s.id)), (w.reed, Stage::Done));
    }
    for _ in 0..9 {
        w.end_day(false)
    }
    assert!(w.reed_work().is_none() && !w.work_sign(MapId::Fen, SIGN.0, SIGN.1));
}

#[test]
fn every_door_can_be_walked_to_at_every_step() {
    for step in 0..=12u8 {
        let m = low_fen(step);
        let mut seen = vec![false; (m.w * m.h) as usize];
        let mut q = vec![m.spots["landing"]];
        while let Some((x, y)) = q.pop() {
            if x < 0 || y < 0 || x >= m.w || y >= m.h || seen[(y * m.w + x) as usize] || m.is_solid(x, y) || m.is_deep(x, y) {
                continue;
            }
            seen[(y * m.w + x) as usize] = true;
            q.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)])
        }
        let at = |x: i32, y: i32| seen[(y * m.w + x) as usize];
        assert!(at(SIGN.0, SIGN.1 + 1), "nobody could read the notice at step {step}");
        for (n, s) in &m.spots {
            // somewhere to stand for a neighbour, or the doorway of a house that's still shut
            if !n.starts_with("door_") {
                assert!(at(s.0, s.1), "{n} is cut off at step {step}")
            }
        }
        for (k, to) in LIVED {
            let done = DOES[..step as usize / 2].iter().any(|d| d.contains(&k));
            for q in m.warps.iter().filter(|q| q.to == to) {
                assert_eq!(at(q.x, q.y), done, "{to:?} at step {step}")
            }
        }
        for (h, _) in HOUSES {
            assert!((h.0..h.0 + 4).any(|x| at(x, h.1 + 2)), "house {h:?} can't be reached at step {step}")
        }
        // nobody asleep on their feet wakes up inside a wall; what people put in their gardens goes up round whoever's there,
        // and nobody is, overnight
        let garden = |x: i32, y: i32| {
            m.props.iter().any(|p| {
                (p.x..p.x + p.w).contains(&x)
                    && p.y == y
                    && ["eeltrap", "laundry", "barrels", "planter", "birdbath", "hydrangea", "woodpile", "oaktree", "birchtree"]
                        .contains(&p.kind.as_str())
            })
        };
        if step > 0 {
            let old = low_fen(step - 1);
            for y in 0..m.h {
                for x in 0..m.w {
                    assert!(old.is_solid(x, y) || !m.is_solid(x, y) || garden(x, y), "({x},{y}) filled in at step {step}")
                }
            }
        }
    }
}

/// A week in each season, an hour at a time: they have somewhere to be, and can get there from where they were.
#[test]
fn wil_and_joan_know_their_way_about() {
    let mut w = dry();
    all_done(&mut w);
    for n in ["wil", "joan"] {
        let i = who(n);
        for day in (0..112).step_by(28).flat_map(|s| s..s + 7) {
            w.day = day;
            let mut at = resolve_spot(&DATA.npcs[i].home).unwrap();
            for h in 5..25 {
                w.min = h as f32 * 60.0;
                w.schedule_npcs();
                let g = w.npcs[i].goal.clone();
                let Some(to) = resolve_spot(&g) else { panic!("{n}: no such place as {g}") };
                if to != at {
                    assert!(w.find_path(at, to).is_some(), "{n} can't get from {at:?} to {g}");
                    at = to
                }
            }
        }
    }
}

#[test]
fn a_plate_on_sundays() {
    let mut w = dry();
    all_done(&mut w);
    let (x, y) = HOUSES[HATCH].0;
    w.p.map = MapId::Fen;
    let plates = |w: &World| w.p.inv.iter().flatten().map(|s| s.n).sum::<u32>();
    while w.weekday() != 5 {
        w.end_day(false)
    }
    w.p.map = MapId::Fen;
    let n = plates(&w);
    w.interact((x + 1, y + 1));
    assert_eq!(plates(&w), n, "it was Saturday");
    w.end_day(false);
    w.p.map = MapId::Fen;
    let n = plates(&w);
    w.interact((x + 1, y + 1));
    w.interact((x + 1, y + 1));
    assert_eq!(plates(&w), n + 1)
}
