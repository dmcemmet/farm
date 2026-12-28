//! The Polish catalogue covers everything and keeps what the game fills in.
use sim::lang::{set, tr, Lang, POLISH};

#[test]
fn every_line_has_one_translation() {
    assert!(POLISH.problems.is_empty(), "{:#?}", POLISH.problems)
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
        tr("Fall 16, 9:00 am to 4:00 pm, in Wickmere Village. In 3 days."),
        "Jesień 16, 9:00–16:00, we wsi Wickmere. Za 3 dni."
    );
    assert_eq!(tr("Today: the Tideglow Feast, on Lampwater Beach!"), "Dziś: Uczta Przypływu, na plaży Lamp!");
    assert_eq!(tr("Somebody's own words"), "Somebody's own words");
    set(Lang::English, false);
    assert_eq!(tr("7:10 pm"), "7:10 pm");
}
