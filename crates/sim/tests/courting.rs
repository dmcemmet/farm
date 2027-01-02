//! Evenings out, the wedding, and sharing a house: for each of the people who can be courted.
use sim::courting::*;
use sim::data::DATA;
use sim::map::*;
use sim::*;

fn world() -> World {
    let mut w = World::new(42, "Tess", "Wickfield", Avatar::default());
    w.outfit();
    w.flags.insert("arrived".into());
    w.finish_works(&[]);
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.p.house = 2;
    w.refit();
    w.day = 30; // a Wednesday in summer
    w.weather = Weather::Sun;
    w.min = 600.0;
    for n in &mut w.npcs {
        n.met = true
    }
    w.place_npcs_for_day();
    w.ev.clear();
    w
}
fn sweethearts() -> Vec<usize> {
    (0..DATA.npcs.len()).filter(|i| DATA.npcs[*i].romance).collect()
}
fn finish(w: &mut World) -> Vec<String> {
    let mut said = vec![];
    for _ in 0..20000 {
        if w.scene.is_none() {
            return said;
        }
        w.tick(0.05, &Control::default());
        if let Some(l) = w.scene.as_ref().and_then(|s| s.line.as_ref()) {
            said.push(l.text.clone());
            w.scene_advance(0)
        }
    }
    panic!("a scene that never ended")
}
/// Answer a conversation with these choices, in order, and then with whatever comes first.
fn answer(w: &mut World, mut with: Vec<&str>) {
    while let Some(c) = w.chat.clone() {
        let l = c.line.expect("something said");
        let k = if l.choices.is_empty() {
            0
        } else if with.is_empty() {
            l.choices.len() - 1
        } else {
            let want = with.remove(0);
            l.choices.iter().position(|c| c.0 == want).unwrap_or_else(|| panic!("no {want:?} in {:?}", l.choices))
        };
        w.chat_advance(k)
    }
    assert!(with.is_empty(), "never asked: {with:?}")
}
fn married(i: usize) -> World {
    let mut w = world();
    w.npcs[i].dating = true;
    w.npcs[i].points = 1755;
    w.stats.insert("fiance".into(), i as u32 + 1);
    w.flags.insert("engaged".into());
    w.start_event("wedding");
    let said = finish(&mut w);
    assert!(said.len() > 10);
    assert_eq!(w.p.spouse, Some(i));
    w
}

#[test]
fn everybody_has_everything_to_say() {
    for i in sweethearts() {
        let id = &DATA.npcs[i].id;
        let n = |k: &str| part(&format!("{k}.{id}")).len();
        assert_eq!(n("at"), PLACES.len(), "{id}");
        assert!((1..=3).all(|k| part(&format!("date.{id}.{k}")).len() == 3), "{id}");
        assert_eq!((n("vow"), n("year"), n("help"), n("toast")), (2, 2, 1, 1), "{id}");
        assert!(n("sweet") >= 3 && n("home") >= 8, "{id}");
    }
    for p in &PLACES {
        assert!(!part(&format!("place.{}", p.id)).is_empty());
        let (m, x, y) = resolve_spot(p.spot).unwrap();
        for x in [x, x + 1] {
            assert!(!static_map(m).is_solid(x, y) || p.id == "tea", "{} {x} {y}", p.id)
        }
    }
}

#[test]
fn an_evening_out_in_every_place() {
    for (n, i) in sweethearts().into_iter().enumerate() {
        let k = n % PLACES.len();
        let mut w = world();
        w.npcs[i].dating = true;
        w.npcs[i].points = 1000;
        w.npcs[i].talked = true;
        w.talk(i);
        answer(&mut w, vec!["Are you free this evening?", PLACES[k].ask]);
        assert_eq!(w.date_tonight(), Some(i));
        // they walk there by themselves
        w.p.map = MapId::FarmHouse;
        w.min = 1049.0;
        while w.min < 1200.0 {
            w.tick(0.5, &Control::default());
            assert!(w.scene.is_none());
        }
        let (m, x, y) = resolve_spot(PLACES[k].spot).unwrap();
        assert_eq!((w.npcs[i].map, w.npcs[i].path.len()), (m, 0), "{} to {}", DATA.npcs[i].id, PLACES[k].id);
        let before = w.npcs[i].points;
        w.p.map = m;
        (w.p.x, w.p.y) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 13.0);
        w.tick(0.05, &Control::default());
        assert!(w.scene.is_some(), "{} at {}", DATA.npcs[i].id, PLACES[k].id);
        assert!(finish(&mut w).len() >= 7);
        assert!(w.npcs[i].points > before && w.date_tonight().is_none() && w.min < 1440.0);
    }
}

#[test]
fn nobody_minds_if_you_dont_come() {
    let mut w = world();
    let i = sweethearts()[0];
    w.npcs[i].dating = true;
    w.npcs[i].points = 1000;
    w.npcs[i].talked = true;
    w.talk(i);
    // and you can always change your mind halfway
    answer(&mut w, vec!["Are you free this evening?", "Another time, perhaps."]);
    assert!(w.date_tonight().is_none());
    w.talk(i);
    answer(&mut w, vec![]);
    assert!(w.date_tonight().is_none(), "asked twice in a day");
    w.end_day(false);
    w.weather = Weather::Sun;
    w.npcs[i].talked = true;
    w.min = 600.0;
    w.talk(i);
    answer(&mut w, vec!["Are you free this evening?", PLACES[0].ask]);
    let p = w.npcs[i].points;
    w.end_day(false);
    w.talk(i);
    assert!(w.npcs[i].points >= p && w.date_tonight().is_none());
}

#[test]
fn the_wedding_waits_for_you() {
    let mut w = world();
    let i = sweethearts()[1];
    w.npcs[i].dating = true;
    w.npcs[i].points = 1755;
    w.p.inv[20] = Some(Stack::new(data::it("moth_pendant"), 1));
    w.p.sel = 20;
    w.gift(i);
    answer(&mut w, vec!["In two weeks. Let's do it properly."]);
    let day = w.stats["wedding_day"];
    assert!(day >= w.day + 14);
    w.npcs[i].talked = true;
    w.talk(i);
    answer(&mut w, vec!["Could we put it off for a week?"]);
    assert!(w.stats["wedding_day"] >= day + 7);
    // the day comes, and it doesn't drag you out of the mine
    w.day = w.stats["wedding_day"];
    w.p.map = MapId::Mountain;
    w.check_events();
    assert!(w.scene.is_none());
    w.p.map = MapId::Farm;
    w.check_events();
    assert!(w.scene.is_some());
    finish(&mut w);
    assert_eq!(w.p.spouse, Some(i));
}

#[test]
fn they_move_in_and_keep_their_own_life() {
    for i in sweethearts() {
        let id = &DATA.npcs[i].id;
        let mut w = married(i);
        let own = format!("of_{id}");
        assert!(w.pieces_owned().keys().any(|k| k.0 == own), "{id} brought nothing");
        assert!(w.home.pieces.iter().any(|p| p.kind == own), "{id}: no room for {own}");
        let (mut town, mut inn) = (0, 0);
        for _ in 0..7 {
            w.end_day(false);
            w.scene = None;
            if w.festival_today().is_some() {
                continue;
            }
            assert_eq!(w.npcs[i].map, MapId::FarmHouse, "{id} wakes up somewhere else");
            let mut out = false;
            while w.min < 1430.0 {
                w.p.stamina = 100.0;
                w.scene = None;
                w.tick(0.5, &Control::default());
                let m = w.npcs[i].map;
                out |= !matches!(m, MapId::Farm | MapId::FarmHouse);
                inn += (m == MapId::Inn && w.weekday() == 4 && w.min > 1100.0) as u32;
            }
            town += out as u32;
            assert!(w.asleep(i), "{id} isn't in bed on a {}: {:?} {}", w.weekday(), w.npcs[i].map, w.npcs[i].goal);
        }
        assert!((3..=6).contains(&town), "{id}: {town} days in town");
        assert!(inn > 0, "{id} missed Friday at the inn");
    }
}

#[test]
fn they_help_every_morning() {
    for i in sweethearts() {
        let mut w = married(i);
        for _ in 0..30 {
            w.end_day(false);
            w.scene = None;
            let first = &DATA.npcs[i].first;
            assert!(w.last_summary.notes.iter().any(|n| n.contains(first)), "{first}: {:?}", w.last_summary.notes)
        }
    }
}

#[test]
fn a_year_later() {
    let i = sweethearts()[2];
    let mut w = married(i);
    let (day, most) = (w.day, w.p.max_stamina);
    for n in 1..=2 {
        w.day = day + 112 * n;
        assert_eq!(w.years_wed(), Some(n));
        w.p.map = MapId::FarmHouse;
        w.min = 1090.0;
        w.scene = None;
        w.tick(0.05, &Control::default());
        assert_eq!(w.scene.as_ref().map(|s| s.id.as_str()), Some("anniversary"));
        finish(&mut w);
        w.tick(0.05, &Control::default());
        assert!(w.scene.is_none(), "once is enough");
    }
    assert_eq!(w.p.max_stamina, most + 10.0);
}
