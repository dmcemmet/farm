//! Everybody's words: that they all parse, that there are plenty of them, and that nothing said can hurt.
use sim::data::*;
use sim::map::*;
use sim::tale::*;
use sim::world::*;

#[test]
fn a_hundred_conversations_each() {
    for (i, v) in VOICES.iter().enumerate() {
        let n = &DATA.npcs[i];
        let old = n
            .lines
            .iter()
            .filter(|l| !matches!(l.0.as_str(), "intro" | "love" | "like" | "neutral" | "dislike" | "fest"))
            .count();
        assert_eq!(v.tales.len(), 10, "{} has {} chapters", n.id, v.tales.len());
        assert!(old + v.quick.len() + v.tales.len() >= 100, "{} has only {}", n.id, old + v.quick.len() + v.tales.len());
        assert!(v.quick.iter().filter(|q| !q.replies.is_empty()).count() >= 3, "{} asks too little", n.id);
        assert!(
            v.tales.iter().all(|t| t.beats.iter().any(|b| matches!(b, Beat::Ask(r) if !r.is_empty()))),
            "{} has a chapter with nothing to answer",
            n.id
        );
        let mut seen = std::collections::HashSet::new();
        for q in &v.quick {
            assert!(seen.insert(q.id), "{} says this twice: {}", n.id, q.text)
        }
    }
}

#[test]
fn tags_flags_and_answers_make_sense() {
    let w = World::new(1, "Robin", "Wickfield", Default::default());
    let mut set: std::collections::HashSet<String> =
        ["lantern_lit", "vesper_met", "arrived", "built_lamps", "fen_low", "reed_dry"].iter().map(|s| s.to_string()).collect();
    set.extend(sim::works::all().map(|s| format!("built_{}", s.id)));
    let mut asked: Vec<String> = vec![];
    for e in &DATA.events {
        for l in &e.script {
            if let Some(f) = l.strip_prefix("flag ") {
                set.insert(f.into());
            }
        }
    }
    let bad = std::cell::RefCell::new(vec![]);
    let say = |t: &str, who: &str| {
        let t = t.strip_prefix('[').and_then(|x| x.split_once(']')).map_or(t, |x| {
            let (mood, air) = x.0.split_once('+').unwrap_or((x.0, "rain"));
            assert!(["happy", "sad", "surprised", "love"].contains(&mood), "{who}: mood {}", x.0);
            assert!(["rain", "sun", "stars", "notes", "dark", "steam"].contains(&air), "{who}: air {}", x.0);
            x.1
        });
        let no = |why: &str| bad.borrow_mut().push(format!("{who}: {why}: {t}"));
        if t.chars().count() > 340 {
            no("too long for the box")
        }
        if t.contains("  ") || t.contains('_') || t.contains(" ,") || t.replace(" ...", "").contains(" .") {
            no("untidy")
        }
        if !t.trim_end_matches(['"', '\'', ')', '*']).ends_with(['.', '!', '?', ':']) {
            no("no full stop")
        }
        if t.matches('*').count() % 2 == 1 || t.contains('[') || t.contains('{') && who != "banter" {
            no("stray mark")
        }
        if !t.chars().all(|c| c.is_ascii() || "\u{2665}\u{2026}\u{e9}\u{e8}".contains(c)) {
            no("no letter in the font")
        }
    };
    for (i, v) in VOICES.iter().enumerate() {
        let who = &DATA.npcs[i].id;
        let mut effects = |r: &Reply| {
            assert!(!r.label.contains('[') && r.label.chars().count() <= 60, "{who}: {}", r.label);
            for e in &r.effects {
                match e {
                    Effect::Points(_, p) => assert!(*p > 0, "{who}: an answer that hurts: {}", r.label),
                    Effect::Meet(_) | Effect::Wed(_) => panic!("{who}: only for sweethearts"),
                    Effect::Flag(f) => {
                        set.insert(f.clone());
                    }
                }
            }
        };
        for q in &v.quick {
            for t in &q.tags {
                w.tag(Some(i), t);
                if let Some(f) = t.strip_prefix("!f.").or(t.strip_prefix("f.")) {
                    asked.push(f.into())
                }
            }
            say(&q.text, who);
            for r in &q.replies {
                effects(r);
                for b in &r.lines {
                    if let Beat::Say { text, .. } = b {
                        say(text, who)
                    }
                }
            }
        }
        for t in &v.tales {
            assert!((1..=10).contains(&t.year));
            say(&t.note, who);
            for b in &t.beats {
                match b {
                    Beat::Say { cond, text, .. } => {
                        say(text, who);
                        if let Some(c) = cond {
                            asked.push(c.trim_start_matches('!').into())
                        }
                    }
                    Beat::Ask(rs) => {
                        for r in rs {
                            effects(r);
                            for b in &r.lines {
                                if let Beat::Say { text, .. } = b {
                                    say(text, who)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for b in BANTER.iter() {
        for t in &b.tags {
            w.tag(None, t);
            if let Some(f) = t.strip_prefix("f.") {
                asked.push(f.into())
            }
        }
        assert!(b.lines.len() >= 2);
        for l in &b.lines {
            assert!(l.1.chars().count() <= 100, "banter too long: {}", l.1);
            say(&l.1, "banter")
        }
    }
    for o in OUTINGS.iter() {
        for t in &o.tags {
            w.tag(None, t);
            if let Some(f) = t.strip_prefix("f.") {
                asked.push(f.into())
            }
        }
        for k in 0..o.who.len() {
            let (m, x, y) = resolve_spot(&format!("{}+{k}", o.spot)).unwrap_or_else(|| panic!("no spot {}", o.spot));
            assert!(!static_map(m).is_solid(x, y), "{}+{k} is no place to stand", o.spot);
        }
    }
    assert!(bad.borrow().is_empty(), "{:#?}", bad.borrow());
    for f in asked {
        assert!(set.contains(&f), "nothing ever sets {f}")
    }
}

/// Nobody is only ever talked about by their own family.
#[test]
fn people_know_each_other() {
    let mut knows: Vec<std::collections::HashSet<usize>> = vec![Default::default(); DATA.npcs.len()];
    for (i, v) in VOICES.iter().enumerate() {
        let mut all: Vec<String> = v.quick.iter().map(|q| q.text.clone()).collect();
        for t in &v.tales {
            for b in &t.beats {
                if let Beat::Say { text, .. } = b {
                    all.push(text.clone())
                }
            }
        }
        for t in all {
            for (j, n) in DATA.npcs.iter().enumerate() {
                if i != j && t.contains(&n.first) {
                    knows[i].insert(j);
                }
            }
        }
    }
    for b in BANTER.iter() {
        for i in &b.who {
            for j in &b.who {
                if i != j {
                    knows[*i].insert(*j);
                }
            }
        }
    }
    for (i, k) in knows.iter().enumerate() {
        assert!(k.len() >= 6, "{} only knows {}", DATA.npcs[i].id, k.len())
    }
}

#[test]
fn nobody_introduces_themselves_twice() {
    // whoever gives their name in a scene has done it by the time you first talk to them
    let scenes = include_str!("../data/events.txt");
    let names = |s: &str, first: &str| ["I'm", "I am"].iter().any(|i| s.contains(&format!("{i} {first}")));
    let mut told = vec![];
    for n in &DATA.npcs {
        let say = format!("say {} ", n.id);
        if scenes.lines().any(|l| l.starts_with(&say) && names(l, &n.first)) {
            let intro = &n.lines.iter().find(|l| l.0 == "intro").unwrap().1;
            assert!(!names(intro, &n.first), "{} says it again: {intro}", n.first);
            told.push(n.id.as_str())
        }
    }
    assert!(told.contains(&"barnaby"), "the mayor never says who he is: {told:?}");
}
