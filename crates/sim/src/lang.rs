//! Other languages.
//!
//! The game thinks in English: rules, saves and scripts never see a translation. Words are swapped at the last moment, when
//! something is about to be shown. Whole strings are looked up in a catalogue; strings with something filled in are matched
//! against patterns such as `You need {n} {}.`
//!
//! `data/pl/` mirrors the English data files line for line. `ui.txt` holds everything else, as `English = Polish`.
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

/// What the game is shown in. Rules and saves never ask.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    English,
    Polish,
}

#[derive(Default)]
struct State {
    lang: Lang,
    /** The player is spoken of as a woman. */
    she: bool,
    seen: HashMap<String, Option<Rc<str>>>,
    missing: Option<Vec<String>>,
}
thread_local! { static NOW: RefCell<State> = RefCell::default(); /** What was filled in as it stood: a name, or something nobody translated. */ static HOLES: RefCell<Vec<String>> = const { RefCell::new(vec![]) }; }

/// Choose a language for this thread. Cheap when nothing changes, so it can be called every frame.
pub fn set(lang: Lang, she: bool) {
    NOW.with_borrow_mut(|s| {
        if (s.lang, s.she) != (lang, she) {
            s.lang = lang;
            s.she = she;
            s.seen.clear()
        }
    });
}
pub fn now() -> Lang {
    NOW.with_borrow(|s| s.lang)
}
/// Start noting what has no translation.
pub fn watch() {
    NOW.with_borrow_mut(|s| {
        s.missing = Some(vec![]);
        s.seen.clear()
    })
}
pub fn missing() -> Vec<String> {
    NOW.with_borrow_mut(|s| s.missing.take().unwrap_or_default())
}

/// The words to show for an English string. Anything unknown, such as a name the player typed, comes back as it was.
pub fn tr(s: &str) -> Cow<'_, str> {
    NOW.with_borrow_mut(|st| {
        if st.lang == Lang::English || s.is_empty() {
            return Cow::Borrowed(s);
        }
        if let Some(t) = st.seen.get(s) {
            return t.as_ref().map_or(Cow::Borrowed(s), |t| Cow::Owned(t.to_string()));
        }
        let found = POLISH.whole(s).map(|t| gendered(&t, st.she));
        if found.is_none() {
            if let Some(m) = &mut st.missing {
                if s.split(|c: char| !c.is_ascii_alphabetic()).any(|w| w.len() > 1) {
                    m.push(s.into())
                }
            }
        }
        HOLES.with_borrow_mut(|h| if let Some(m) = &mut st.missing { m.append(h) } else { h.clear() });
        if st.seen.len() > 6000 {
            st.seen.clear()
        }
        st.seen.insert(s.into(), found.as_deref().map(Rc::from));
        found.map_or(Cow::Borrowed(s), Cow::Owned)
    })
}

/// `zrobi{łeś|łaś}`: the first for a man, the second for a woman.
fn gendered(s: &str, she: bool) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('{') {
        let Some(b) = rest[a..].find('}').map(|b| a + b) else { break };
        out += &rest[..a];
        match rest[a + 1..b].split_once('|').filter(|h| !h.0.starts_with('*')) {
            Some((m, f)) => out += if she { f } else { m },
            None => out += &rest[a..=b],
        }
        rest = &rest[b + 1..];
    }
    out + rest
}

/// Villagers who speak of themselves as women.
const WOMEN: [&str; 27] = [
    "clem",
    "joan",
    "liss",
    "maren",
    "sable",
    "juniper",
    "linnea",
    "hesper",
    "dot",
    "mina",
    "poppy",
    "greta",
    "edda",
    "nettie",
    "vesper",
    "zephyrine",
    "isolde",
    "ottilie",
    "wren",
    "bettany",
    "sunniva",
    "tamsin",
    "nell",
    "captain",
    "ada",
    "elsie",
    "marta",
];
/// `{*powiedziałem|powiedziałam}`: words that depend on who is speaking.
pub fn voiced(s: String, who: &str) -> String {
    if !s.contains("{*") {
        return s;
    }
    let k = WOMEN.contains(&who) as usize;
    let mut p = s.split("{*");
    let mut out = p.next().unwrap().to_string();
    for t in p {
        let (a, b) = t.split_once('}').unwrap_or((t, ""));
        out += a.split('|').nth(k).unwrap_or(a);
        out += b
    }
    out
}

struct Pattern {
    lits: Vec<String>,
    holes: Vec<bool>,
    to: String,
}
impl Pattern {
    fn new(en: &str, to: &str) -> Pattern {
        let (mut lits, mut holes, mut rest) = (vec![], vec![], en);
        while let Some(a) = rest.find('{') {
            let b = a + rest[a..].find('}').unwrap();
            lits.push(rest[..a].to_string());
            holes.push(&rest[a..=b] == "{n}");
            rest = &rest[b + 1..];
        }
        lits.push(rest.into());
        Pattern { lits, holes, to: to.into() }
    }
    fn weight(&self) -> usize {
        self.lits.iter().map(|l| l.len() * 4).sum::<usize>()
            + if self.lits[0].is_empty() { 0 } else { 8 }
            + self.holes.iter().filter(|n| **n).count()
    }
    fn fit<'a>(&self, s: &'a str) -> Option<Vec<&'a str>> {
        let mut got = vec![];
        self.step(0, s.strip_prefix(self.lits[0].as_str())?, &mut got).then_some(got)
    }
    /// Matches the rest of a pattern from hole `k` on, trying the nearest end for the hole first.
    fn step<'a>(&self, k: usize, s: &'a str, got: &mut Vec<&'a str>) -> bool {
        if k == self.holes.len() {
            return s.is_empty();
        }
        // a short pattern must not swallow whole sentences
        let good = |h: &str| {
            !h.is_empty()
                && !h.contains('\n')
                && (h.len() < 44 || self.weight() > 60)
                && (!self.holes[k] || h.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '+' | '-')))
        };
        let lit = self.lits[k + 1].as_str();
        if lit.is_empty() {
            if good(s) && k + 1 == self.holes.len() {
                got.push(s);
                return true;
            }
            return false;
        }
        for (at, _) in s.match_indices(lit) {
            if !good(&s[..at]) {
                continue;
            }
            got.push(&s[..at]);
            if self.step(k + 1, &s[at + lit.len()..], got) {
                return true;
            }
            got.pop();
        }
        false
    }
}

/// English and its translation, put together from every file in `data/pl`.
#[derive(Default)]
pub struct Catalogue {
    /// Whole strings.
    words: HashMap<String, String>,
    /** Lower case, for names in the middle of a sentence. */
    low: HashMap<String, String>,
    /// Strings with something filled in, such as `You need {n} {}.`
    patterns: Vec<Pattern>,
    /** Names in every case: nominative, genitive, dative, accusative, instrumental, locative. */
    names: HashMap<String, Vec<String>>,
    /// What is wrong with the files. A test wants this to be empty.
    pub problems: Vec<String>,
}

impl Catalogue {
    /// Every English string with its translation.
    pub fn pairs(&self) -> impl Iterator<Item = (&String, &String)> {
        self.words.iter()
    }
    fn exact(&self, s: &str) -> Option<String> {
        self.words.get(s).or_else(|| self.low.get(s)).cloned()
    }
    /// Translates a whole string, without the patterns: known words, numbers, clock times and lists.
    fn whole(&self, s: &str) -> Option<String> {
        if let Some(t) = self.exact(s) {
            return Some(t);
        }
        if s.len() > 3 && s.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '/')) {
            return Some(s.replace(',', " "));
        }
        if let Some(t) = clock(s) {
            return Some(t);
        }
        // "10 Copper Bar and 2 Quartz": each of them by itself, or the first number would take the rest for its own
        for (a, b) in [(", ", ", "), (" and ", " i ")] {
            let counted = |x: &str| x.split_once(' ').is_some_and(|(n, t)| n.parse::<u32>().is_ok() && self.exact(t).is_some());
            if s.contains(a) && s.split(a).all(counted) {
                return Some(s.split(a).map(|x| self.whole(x).unwrap_or(x.into())).collect::<Vec<_>>().join(b));
            }
        }
        if let Some(p) = self.patterns.iter().find_map(|p| p.fit(s).map(|g| self.fill(p, &g))) {
            return Some(p);
        }
        if s.contains('\n') {
            return Some(s.split('\n').map(|l| self.whole(l).unwrap_or(l.into())).collect::<Vec<_>>().join("\n"));
        }
        for (a, b) in [(", ", ", "), (" and ", " i "), (" or ", " lub ")] {
            if s.contains(a) {
                let v: Option<Vec<String>> = s.split(a).map(|x| self.exact(x)).collect();
                if let Some(v) = v {
                    return Some(v.join(b));
                }
            }
        }
        None
    }
    /// Puts what was found in the holes into the translation, each in the case or the plural it asks for.
    fn fill(&self, p: &Pattern, got: &[&str]) -> String {
        let (mut out, mut rest) = (String::new(), p.to.as_str());
        while let Some(a) = rest.find('{') {
            let b = a + rest[a..].find('}').unwrap();
            out += &rest[..a];
            let h = &rest[a + 1..b];
            let k = h.chars().next().and_then(|c| c.to_digit(10)).map(|k| k as usize);
            match k {
                Some(k) => {
                    let g = got[k];
                    match h[1..].chars().next() {
                        None => {
                            out += &if p.holes[k] {
                                g.replace(',', " ")
                            } else {
                                self.whole(g).unwrap_or_else(|| {
                                    if g.contains(' ') {
                                        HOLES.with_borrow_mut(|h| h.push(g.into()))
                                    }
                                    g.into()
                                })
                            }
                        }
                        Some('=') => out += g,
                        // {0?dzień|dni|dni}
                        Some('?') => {
                            let f: Vec<&str> = h[2..].split('|').collect();
                            let n: i64 = g.replace([',', '+', '-'], "").parse().unwrap_or(0);
                            out += f[plural(n)]
                        }
                        // {0:g}
                        _ => {
                            let c = "ngdail".find(&h[2..]).unwrap_or_else(|| panic!("lang: case {h}"));
                            out += self.names.get(g).map_or(g, |v| v[c].as_str())
                        }
                    }
                }
                None => out += &rest[a..=b],
            }
            rest = &rest[b + 1..];
        }
        out + rest
    }
    fn add(&mut self, from: &str, en: &str, pl: &str) {
        let (en, pl) = (en.trim(), pl.trim());
        if let Some(old) = self.words.insert(en.into(), pl.into()) {
            if old != pl {
                self.problems.push(format!("{from}: two translations of {en:?}: {old:?} and {pl:?}"))
            }
        }
    }
}
/// `7:10 pm` and `7pm`, on a day of twenty-four hours.
fn clock(s: &str) -> Option<String> {
    let (t, late) = if let Some(t) = s.strip_suffix("am") { (t, 0) } else { (s.strip_suffix("pm")?, 12) };
    let (h, m) = t.trim().split_once(':').unwrap_or((t.trim(), "00"));
    if m.len() != 2 {
        return None;
    }
    Some(format!("{}:{m}", h.parse::<u32>().ok()? % 12 + late))
}
/// Which of the three Polish plural forms goes with a number.
fn plural(n: i64) -> usize {
    if n == 1 {
        0
    } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) {
        1
    } else {
        2
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Kind {
    Table(&'static [usize]),
    People,
    Talk,
    Banter,
    Errands,
    Events,
}
macro_rules! files { ($($name:literal $kind:expr),* $(,)?) => { &[$(($name, $kind, include_str!(concat!("../data/", $name)), include_str!(concat!("../data/pl/", $name)))),*] } }
const FILES: &[(&str, Kind, &str, &str)] = files![
    "items.txt" Kind::Table(&[1, 8]), "items2.txt" Kind::Table(&[1, 8]), "crops.txt" Kind::Table(&[1, 12]), "festivals.txt" Kind::Table(&[1, 9]), "quests.txt" Kind::Table(&[2, 3, 6]), "known.txt" Kind::Table(&[1]),
    "npcs1.txt" Kind::People, "npcs2.txt" Kind::People, "npcs3.txt" Kind::People, "errands.txt" Kind::Errands, "events.txt" Kind::Events, "talk/_banter.txt" Kind::Banter,
    "talk/maren.txt" Kind::Talk, "talk/rowan.txt" Kind::Talk, "talk/sable.txt" Kind::Talk, "talk/toby.txt" Kind::Talk, "talk/juniper.txt" Kind::Talk, "talk/caspian.txt" Kind::Talk,
    "talk/linnea.txt" Kind::Talk, "talk/emeric.txt" Kind::Talk, "talk/barnaby.txt" Kind::Talk, "talk/hesper.txt" Kind::Talk, "talk/dot.txt" Kind::Talk, "talk/gus.txt" Kind::Talk,
    "talk/pim.txt" Kind::Talk, "talk/mina.txt" Kind::Talk, "talk/oswin.txt" Kind::Talk, "talk/poppy.txt" Kind::Talk, "talk/bram.txt" Kind::Talk, "talk/greta.txt" Kind::Talk,
    "talk/hollis.txt" Kind::Talk, "talk/edda.txt" Kind::Talk, "talk/alder.txt" Kind::Talk, "talk/nettie.txt" Kind::Talk, "talk/vesper.txt" Kind::Talk, "talk/zephyrine.txt" Kind::Talk,
    "talk/isolde.txt" Kind::Talk, "talk/ottilie.txt" Kind::Talk, "talk/jory.txt" Kind::Talk, "talk/wren.txt" Kind::Talk, "talk/percival.txt" Kind::Talk, "talk/bettany.txt" Kind::Talk,
    "talk/cass.txt" Kind::Talk, "talk/finn.txt" Kind::Talk, "talk/ambrose.txt" Kind::Talk, "talk/sunniva.txt" Kind::Talk, "talk/tamsin.txt" Kind::Talk, "talk/nell.txt" Kind::Talk, "talk/rufus.txt" Kind::Talk, "talk/varley.txt" Kind::Talk, "talk/silas.txt" Kind::Talk, "talk/magnus.txt" Kind::Talk, "talk/gideon.txt" Kind::Talk, "talk/hobb.txt" Kind::Talk, "talk/liss.txt" Kind::Talk, "talk/wil.txt" Kind::Talk, "talk/joan.txt" Kind::Talk, "talk/clem.txt" Kind::Talk,
];

/// A line of speech, cut the way the game cuts it, without its moods.
fn boxes(s: &str) -> Vec<String> {
    crate::tale::said(s)
        .into_iter()
        .filter_map(|b| {
            if let crate::tale::Beat::Say { text, .. } = b {
                Some(crate::npc::split_mood(&text).1.trim().to_string())
            } else {
                None
            }
        })
        .collect()
}
/// Everything in one line of an English file that a player gets to read; a heading that both files share comes back as `Err`.
fn units(kind: Kind, l: &str) -> Result<Vec<String>, String> {
    let head = |l: &str| l.split_once(']').map(|h| format!("{}]", h.0));
    let reply = |r: &str| {
        let p: Vec<&str> = r.splitn(3, " > ").collect();
        let mut v = vec![p[0].trim().to_string()];
        v.extend(p[2].split(" // ").flat_map(boxes));
        v
    };
    Ok(match kind {
        Kind::Table(cols) => {
            let f: Vec<&str> = l.split('|').collect();
            let mut v: Vec<String> = cols.iter().map(|c| f[*c].trim().to_string()).collect();
            // most rows have nothing in the last column
            while v.last().is_some_and(|s| s.is_empty()) {
                v.pop();
            }
            v
        }
        Kind::Talk => {
            if let Some(t) = l.strip_prefix("== ") {
                t.splitn(3, " :: ").take(2).map(|s| s.trim().into()).collect()
            } else if let Some(r) = l.strip_prefix("? ") {
                reply(r)
            } else if l.starts_with('{') {
                boxes(l.split_once('}').unwrap().1)
            } else if l.starts_with("- ") || l.starts_with("* ") {
                boxes(l)
            } else {
                let mut p = l.split_once(": ").unwrap().1.split(" | ");
                let mut v = boxes(p.next().unwrap());
                v.extend(p.flat_map(reply));
                v
            }
        }
        Kind::Banter => {
            if l.starts_with('[') {
                return Err(String::new());
            } else {
                vec![l.split_once(": ").unwrap().1.trim().into()]
            }
        }
        Kind::People => {
            if l.starts_with('[') {
                return Err(head(l).unwrap());
            } else {
                let (k, v) = l.split_once('=').unwrap();
                if matches!(
                    k,
                    "name"
                        | "first"
                        | "birthday"
                        | "romance"
                        | "look"
                        | "wrap"
                        | "home"
                        | "loves"
                        | "likes"
                        | "dislikes"
                        | "hates"
                ) || k.starts_with("sched ")
                {
                    vec![]
                } else {
                    boxes(v)
                }
            }
        }
        Kind::Errands => {
            if l.starts_with('[') {
                return Err(head(l).unwrap());
            } else if let Some(n) = l.strip_prefix("notice: ") {
                vec![n.into()]
            } else if let Some(s) = l.strip_prefix("> ") {
                vec![s.split_once(" :: ").unwrap().1.into()]
            } else {
                boxes(l)
            }
        }
        Kind::Events => {
            if l.starts_with('[') {
                return Err(head(l).unwrap());
            } else {
                let (c, r) = l.split_once(' ').unwrap_or((l, ""));
                let t = match c {
                    "say" | "choice" => r.split_once(' ').unwrap().1,
                    "narrate" => r,
                    _ => return Ok(vec![]),
                };
                let mut p = t.split('|');
                let mut v = vec![crate::npc::split_mood(p.next().unwrap()).1.trim().to_string()];
                v.extend(p.map(|c| c.rsplit_once('=').unwrap_or((c, "")).0.trim().to_string()));
                v.retain(|s| !s.is_empty());
                v
            }
        }
    })
}
/// The English side of a file as rows of units, each with the heading it stands under.
fn rows(kind: Kind, src: &str) -> Vec<(String, Vec<String>)> {
    let mut at = String::new();
    let mut v: Vec<(String, Vec<String>)> = vec![];
    for l in crate::data::script(src) {
        if let Kind::Table(_) = kind {
            v.push((l.split('|').next().unwrap().into(), units(kind, l).unwrap()));
            continue;
        }
        match units(kind, l) {
            // a conversation overheard is one row; a job's title sits in its heading
            Err(h) => {
                at = h;
                if kind == Kind::Banter {
                    v.push((String::new(), vec![]))
                } else if kind == Kind::Errands {
                    v.push((at.clone(), vec![l.split(" | ").nth(2).unwrap().into()]))
                }
            }
            Ok(u) if kind == Kind::Banter => v.last_mut().unwrap().1.extend(u),
            Ok(u) => {
                if !u.is_empty() {
                    v.push((at.clone(), u))
                }
            }
        }
    }
    v
}
/// The English of one file, laid out as its translation should be, for whoever is about to write it.
pub fn sheet(name: &str) -> String {
    let Some(f) = FILES.iter().find(|f| f.0 == name) else { return format!("no such file: {name}\n") };
    let mut at = String::new();
    rows(f.1, f.2)
        .into_iter()
        .map(|(h, u)| {
            let head = if h == at || h.is_empty() { String::new() } else { format!("{h}\n") };
            at = h;
            if let Kind::Table(_) = f.1 {
                format!("{at}: {}\n", u.join(" | "))
            } else {
                format!("{head}{}\n", u.join(" | "))
            }
        })
        .collect()
}
/// The translated side: `[heading]` lines, then a line for each row with its units between bars. Tables start each line with `id: `.
fn theirs(kind: Kind, src: &str) -> Vec<(String, Vec<String>)> {
    let mut at = String::new();
    let mut v = vec![];
    for l in crate::data::script(src) {
        let cut = |s: &str| s.split(" | ").map(|s| s.trim().to_string()).collect::<Vec<_>>();
        if let Kind::Table(_) = kind {
            let (a, b) = l.split_once(": ").unwrap_or((l, ""));
            v.push((a.into(), cut(b)))
        } else if l.starts_with('[') && l.ends_with(']') {
            at = l.into()
        } else {
            v.push((at.clone(), cut(l)))
        }
    }
    v
}

/// Built the first time anything is shown in Polish. Lines that don't pair up go into `problems`.
pub static POLISH: LazyLock<Catalogue> = LazyLock::new(|| {
    let mut c = Catalogue::default();
    for &(name, kind, en, pl) in FILES {
        let (a, b) = (rows(kind, en), theirs(kind, pl));
        let mut heads: Vec<&str> = vec![];
        for r in &a {
            if heads.last() != Some(&r.0.as_str()) {
                heads.push(&r.0)
            }
        }
        for h in heads {
            let x: Vec<_> = a.iter().filter(|r| r.0 == h).collect();
            let y: Vec<_> = b.iter().filter(|r| r.0 == h).collect();
            if x.len() != y.len() {
                c.problems.push(format!("{name} {h}: {} lines, {} translated", x.len(), y.len()))
            }
            for (n, (p, q)) in x.iter().zip(&y).enumerate() {
                if p.1.len() != q.1.len() {
                    c.problems.push(format!("{name} {h} line {}: {:?} is not {:?}", n + 1, p.1, q.1));
                    continue;
                }
                for (e, t) in p.1.iter().zip(&q.1) {
                    c.add(name, e, t)
                }
            }
        }
    }
    for l in include_str!("../data/pl/ui.txt").lines().filter(|l| !l.trim().is_empty() && !l.starts_with("# ")) {
        if let Some(n) = l.strip_prefix("@ ") {
            let v: Vec<String> = n.split_whitespace().map(|s| s.replace('_', " ")).collect();
            if v.len() != 7 {
                c.problems.push(format!("ui.txt: {l}"))
            } else {
                c.add("ui.txt", &v[0], &v[1]);
                c.names.insert(v[0].clone(), v[1..].to_vec());
            }
            continue;
        }
        if let Some(n) = l.strip_prefix("= ") {
            for n in n.split(", ") {
                c.add("ui.txt", n, n)
            }
            continue;
        }
        let Some((e, t)) = l.split_once(" = ") else {
            c.problems.push(format!("ui.txt: {l}"));
            continue;
        };
        let (e, t) = (e.replace("\\n", "\n"), t.replace("\\n", "\n"));
        if e.contains('{') {
            c.patterns.push(Pattern::new(&e, &t))
        } else {
            c.add("ui.txt", &e, &t)
        }
    }
    let pairs = [("radio.txt", include_str!("../data/radio.txt")), ("lessons.txt", include_str!("../data/lessons.txt"))];
    for (file, l) in pairs.iter().flat_map(|(f, s)| s.lines().map(move |l| (*f, l))) {
        if l.is_empty() || l.starts_with('#') || l.starts_with('[') && l.ends_with(']') {
            continue;
        }
        match l.split_once(" = ") {
            Some((e, t)) => c.add(file, crate::npc::split_mood(e).1, crate::npc::split_mood(t).1),
            None => c.problems.push(format!("{file}: {l}")),
        }
    }
    for s in crate::museum::SETS.iter() {
        c.add("museum.txt", &s.said.0, &s.said.1)
    }
    for (e, t) in crate::evenings::pairs() {
        c.add("evenings.txt", e, t)
    }
    for (e, t) in crate::courting::pairs() {
        c.add("hearts.txt", e, t)
    }
    for (e, t) in crate::post::pairs() {
        c.add("letters.txt", e, t)
    }
    c.patterns.sort_by_key(|p| std::cmp::Reverse(p.weight()));
    c.low = c
        .words
        .iter()
        .filter(|(e, _)| e.len() < 40)
        .map(|(e, t)| (e.to_lowercase(), t.to_lowercase()))
        .filter(|(e, _)| !c.words.contains_key(e))
        .collect();
    c
});
