//! The Polish catalogue covers everything and keeps what the game fills in.
use sim::lang::{set, tr, Lang, POLISH};

#[test]
fn every_line_has_one_translation() {
    assert!(POLISH.problems.is_empty(), "{:#?}", POLISH.problems)
}

#[test]
fn everybody_speaks_polish() {
    let known: std::collections::HashSet<&String> = POLISH.pairs().map(|p| p.0).collect();
    for (n, v) in sim::data::DATA.npcs.iter().zip(sim::tale::VOICES.iter()) {
        assert!(v.quick.iter().any(|q| known.contains(&q.text)), "{} has no page in the catalogue", n.id)
    }
}

#[test]
fn translations_keep_their_blanks() {
    let mut bad = vec![];
    for (en, pl) in POLISH.pairs() {
        for mark in ["{a}", "{b}"] {
            if en.contains(mark) != pl.contains(mark) {
                bad.push(format!("{mark}: {en} = {pl}"))
            }
        }
        for part in pl.split('{').skip(1) {
            let Some((hole, _)) = part.split_once('}') else {
                bad.push(format!("open brace: {pl}"));
                continue;
            };
            if hole.trim_start_matches('*').split_once('|').is_some_and(|(m, f)| m == f) {
                bad.push(format!("same for both: {pl}"))
            }
        }
        if pl.contains("  ") || pl.contains('"') || pl.matches('„').count() != pl.matches('”').count() {
            bad.push(format!("quotes or spaces: {pl}"))
        }
        if en == pl && en.contains(' ') && en.len() > 24 {
            bad.push(format!("still English: {en}"))
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn numbers_and_words_change_together() {
    set(Lang::Polish, true);
    assert_eq!(tr("12,500"), "12 500");
    assert_eq!(tr("7:10 pm"), "19:10");
    assert_eq!(
        tr("Fall 16, 9:00 am to 4:00 pm, in Wickmere Town. In 3 days."),
        "Jesień 16, 9:00–16:00, w miasteczku Wickmere. Za 3 dni."
    );
    assert_eq!(tr("Today: the Tideglow Feast, on Lampwater Beach!"), "Dziś: Uczta Przypływu, na plaży Lamp!");
    assert_eq!(tr("Somebody's own words"), "Somebody's own words");
    set(Lang::English, false);
    assert_eq!(tr("7:10 pm"), "7:10 pm");
}

#[test]
fn the_radio_always_has_something_new() {
    use sim::radio::*;
    use sim::world::*;
    let total: usize = SCRIPT.iter().map(|s| s.1.len()).sum();
    assert!(total > 240, "{total}");
    let mut w = World::new(7, "A", "B", Avatar::default());
    let (mut last, mut heard) = (vec![vec![]; 4], std::collections::BTreeSet::new());
    for day in 0..112 {
        w.day = day;
        for sky in [Weather::Sun, Weather::Rain, Weather::Storm, Weather::Snow, Weather::Wind] {
            w.tomorrow = sky;
            heard.extend(w.programme(0))
        }
        for (k, l) in last.iter_mut().enumerate() {
            let p = w.programme(k);
            assert!(!p.is_empty() && p.iter().all(|s| !s.is_empty()));
            assert!(k == 1 || p != *l, "day {day} station {k} is a repeat");
            set(Lang::Polish, true);
            for s in &p {
                assert_ne!(tr(s), s.as_str(), "no Polish");
            }
            set(Lang::English, true);
            heard.extend(p.iter().cloned());
            *l = p
        }
    }
    // in one year nearly everything that was written gets read out
    let spoken = SCRIPT.iter().flat_map(|s| &s.1).filter(|l| heard.contains(**l)).count();
    assert!(spoken * 100 > total * 90, "{spoken} of {total}")
}
