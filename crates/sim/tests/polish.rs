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

/// Everything that neighbours are overheard saying to each other, over some days in the town and at the inn.
#[test]
fn what_is_overheard_is_in_polish() {
    use sim::data::DATA;
    use sim::map::MapId;
    use sim::world::*;
    set(Lang::Polish, true);
    let names: Vec<&str> = DATA.npcs.iter().map(|n| n.first.as_str()).collect();
    // a name fits any hole, so it is put back before looking
    let bare = |s: &str| names.iter().fold(s.to_string(), |s, n| s.replace(n, "#"));
    let english: std::collections::HashSet<String> = POLISH
        .pairs()
        .filter(|p| p.0 != p.1)
        .map(|p| bare(&p.0.replace("{a}", "#").replace("{b}", "#").replace("{}", "#")))
        .collect();
    let mut heard = std::collections::BTreeSet::new();
    let mut w = World::new(9, "Tess", "Wickfield", Avatar::default());
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.finish_works(&[]);
    for day in 1..9 {
        w.day = day;
        for (m, x, y, from) in [
            (MapId::Town, 56, 42, 480.0),
            (MapId::Town, 40, 40, 700.0),
            (MapId::Town, 56, 52, 1000.0),
            (MapId::Inn, 14, 8, 1150.0),
        ] {
            w.min = from;
            w.p.map = m;
            (w.p.x, w.p.y) = (x as f32 * 16.0, y as f32 * 16.0);
            w.place_npcs_for_day();
            for _ in 0..900 {
                w.tick(0.1, &Control::default());
                (w.scene, w.chat) = (None, None);
                for b in &w.bubbles {
                    heard.insert(b.text.clone());
                }
            }
        }
    }
    set(Lang::English, false);
    let bad: Vec<_> = heard.iter().filter(|s| bare(s).contains(char::is_alphabetic) && english.contains(&bare(s))).collect();
    assert!(heard.len() > 60, "only {} things overheard", heard.len());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Sentences written in the code itself: each needs an entry in `pl/ui.txt`.
#[test]
fn nothing_in_the_code_is_left_in_english() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![];
    let mut dirs = vec![root.join("src"), root.join("../game/src")];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                dirs.push(p)
            } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("names.rs") && !p.ends_with("lang.rs") {
                files.push(p)
            }
        }
    }
    // names, and sentences whose holes are only ever filled with words that have entries of their own
    const KNOWN: [&str; 20] = [
        "Steam Deck",
        "Lives in the {}.",
        "The {} flame asks for:",
        "Lanterns of",
        "CHANGELOG.md has",
        "Plant in {}.",
        "Ada Marlow",
        "Elsie Marlow",
        "Thomas Marlow",
        "Lottie Teal",
        "Wilf Coote",
        "Tom Stone",
        "Torsten Vey",
        "Bram finished work",
        "You found {score}",
        "You followed {score}",
        "The horn sounds! You landed",
        "{}You remembered",
        "A card on the counter: 'Closed on",
        "Mend the old {}",
    ];
    set(Lang::Polish, true);
    let mut bad = vec![];
    for f in files {
        let s = std::fs::read_to_string(&f).unwrap().replace("\\\"", "\u{1}");
        for l in s.split('"').skip(1).step_by(2) {
            if !l.contains(' ') || !l.starts_with(|c: char| c.is_ascii_uppercase() || c == '{' || c == '\'') {
                continue;
            }
            let l = l.replace('\u{1}', "\"").replace("\\n", "\n");
            let (mut t, mut rest, mut n) = (String::new(), l.as_str(), 7);
            while let Some((a, b)) = rest.find('{').and_then(|a| Some((a, a + rest[a..].find('}')?))) {
                t += &format!("{}{n}", &rest[..a]);
                n += 1;
                rest = &rest[b + 1..]
            }
            t += rest;
            let word = |w: &str| w.len() > 1 && w.chars().all(|c| c.is_ascii_alphabetic() || ".,!?':".contains(c));
            if t.split(' ').filter(|w| word(w)).count() > 1 && tr(&t) == t && !KNOWN.iter().any(|k| l.starts_with(k)) {
                bad.push(format!("{}: {l}", f.file_name().unwrap().to_string_lossy()))
            }
        }
    }
    set(Lang::English, false);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_list_of_so_many_of_each_is_translated_through() {
    set(Lang::Polish, false);
    let t = tr("A lampkeeper's seal bars the way down. It asks for 10 Copper Bar and 2 Quartz.\n\nStill needed: 10 Copper Bar, 2 Quartz.");
    assert!(!t.contains("Quartz") && !t.contains("Copper") && t.contains(" i Kwarc (2)"), "{t}");
    set(Lang::English, false);
}

/// Money is `g` in both languages, and an ending is never stuck on to a word that has one already.
#[test]
fn money_and_endings_are_written_one_way() {
    fn walk(d: &std::path::Path, bad: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap().flatten().map(|e| e.path()) {
            if e.is_dir() {
                walk(&e, bad);
                continue;
            }
            for (n, l) in std::fs::read_to_string(&e).unwrap_or_default().lines().enumerate() {
                let money = l.split(|c: char| !c.is_alphabetic()).any(|w| w == "zł");
                let twice = ["em{|", "eś{|", "yś{|"].iter().any(|t| l.contains(t));
                if money || twice {
                    bad.push(format!("{}:{}: {l}", e.display(), n + 1));
                }
            }
        }
    }
    let mut bad = vec![];
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), &mut bad);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn junipers_presents_are_in_polish() {
    use sim::world::*;
    let mut w = World::new(7, "A", "B", Avatar::default());
    for s in sim::museum::SETS.iter() {
        w.museum.extend(s.items.iter().map(|i| i.key().to_string()))
    }
    w.settle_sets();
    let notes: Vec<String> = w.ev.drain(..).filter_map(|e| if let Ev::Note(s) = e { Some(s) } else { None }).collect();
    assert_eq!(notes.len(), sim::museum::SETS.len() + sim::museum::WINGS.len());
    set(Lang::Polish, true);
    for n in &notes {
        let t = tr(n);
        assert!(t.contains("Od Juniper: ") && !t.contains(" the ") && !t.contains("finished"), "{t}");
    }
    assert!(tr("Among the trees. Spring, Fall. Towards evening.").contains("Wiosna"));
    set(Lang::English, true);
}
