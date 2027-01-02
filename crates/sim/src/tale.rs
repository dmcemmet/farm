//! What people say: everyday talk that depends on how well they know you, long personal stories told a chapter at a
//! time, and the things they say to each other. The words live in `data/talk/`.
//!
//! Nothing here can be missed. A chapter waits until it is heard, and leaving one unheard costs nothing.
use crate::data::*;
use crate::event::Line;
use crate::life::Doing;
use crate::map::*;
use crate::npc::split_mood;
use crate::rng::Rng;
use crate::world::*;
use std::collections::VecDeque;
use std::sync::LazyLock;

/// What an answer does.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Effect {
    /// Somebody likes you better or worse. Nobody in particular means whoever you are talking to.
    Points(Option<usize>, i32),
    Flag(String),
    /// An evening out, at one of `courting::PLACES`.
    Meet(usize),
    /// The wedding is to be this many days from now.
    Wed(u32),
}
/// An answer you may give, what it does, and what they say to it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Reply {
    pub label: String,
    pub effects: Vec<Effect>,
    pub lines: Vec<Beat>,
}
/// One line of a conversation, or a question put to the player.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Beat {
    Say { cond: Option<String>, who: Option<usize>, text: String },
    Ask(Vec<Reply>),
}
/// A short exchange, for any day that its tags fit.
#[derive(Clone, Debug)]
pub struct Quick {
    pub tags: Vec<String>,
    pub text: String,
    pub replies: Vec<Reply>,
    pub id: u32,
    /** Everybody it mentions. */
    pub about: Vec<usize>,
}
/// A chapter of somebody's story, told once.
#[derive(Clone, Debug)]
pub struct Tale {
    pub title: String,
    /// What you remember of it afterwards, on their page.
    pub note: String,
    /** Never told before this year. */
    pub year: u32,
    /// A flag that it waits for.
    pub wait: Option<String>,
    /** Never told before the lantern is lit. */
    pub lit: bool,
    /** Everybody it mentions. */
    pub about: Vec<usize>,
    pub beats: Vec<Beat>,
}
/// Everything one neighbour has to say: their file in `data/talk`.
#[derive(Clone, Debug, Default)]
pub struct Voice {
    pub quick: Vec<Quick>,
    pub tales: Vec<Tale>,
}
/// Something that two of them say to each other while you are near.
#[derive(Clone, Debug)]
pub struct Banter {
    pub who: Vec<usize>,
    pub tags: Vec<String>,
    pub lines: Vec<(usize, String)>,
    pub id: u32,
}
/// Something they do together now and then: a line of `_together.txt`.
#[derive(Clone, Debug)]
pub struct Outing {
    pub who: Vec<usize>,
    pub tags: Vec<String>,
    /// In minutes since midnight.
    pub from: u32,
    pub to: u32,
    pub spot: String,
    pub doing: Doing,
}

/// A conversation under way with the player.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Chat {
    pub npc: usize,
    pub tale: Option<usize>,
    /** A neighbour's job this belongs to. */
    pub errand: Option<String>,
    pub beats: VecDeque<Beat>,
    pub line: Option<Line>,
    pub replies: Vec<Reply>,
}
/// Words over somebody's head.
#[derive(Clone, Debug)]
pub struct Bubble {
    pub npc: usize,
    pub text: String,
    pub t: f32,
}

/// The day each chapter is ready to be told, and how close you need to be: a story for each season of the first year, and
/// then one a year or so, up to the tenth.
pub const AFTER: [u32; 10] = [3, 24, 56, 90, 150, 260, 390, 540, 760, 1008];
/// The hearts for each of them.
pub const CLOSE: [u32; 10] = [1, 2, 3, 4, 5, 5, 6, 6, 7, 7];

pub(crate) fn hash(s: &str) -> u32 {
    s.bytes().fold(0x811c9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x01000193))
}
fn effects(s: &str) -> Vec<Effect> {
    s.split_whitespace()
        .map(|e| {
            if let Some(f) = e.strip_prefix('!') {
                Effect::Flag(f.into())
            } else {
                match e.rsplit_once(':') {
                    Some((n, p)) => {
                        let n = n.trim_start_matches('+');
                        Effect::Points(
                            Some(npc_ix(n).unwrap_or_else(|| panic!("talk: nobody called {n}"))),
                            p.parse().unwrap_or_else(|_| panic!("talk: {e}")),
                        )
                    }
                    None => Effect::Points(
                        None,
                        e.trim_start_matches('+').parse().unwrap_or_else(|_| panic!("talk: bad effect {e:?} in {s:?}")),
                    ),
                }
            }
        })
        .collect()
}
/// A line, cut into separate boxes wherever the speaker's mood changes in the middle of it.
pub(crate) fn said(s: &str) -> Vec<Beat> {
    let s = s.trim();
    let (who, s) = match s.strip_prefix("* ") {
        Some(t) => (None, t),
        None => (Some(0), s.strip_prefix("- ").unwrap_or(s)),
    };
    let mut out = vec![];
    let mut from = 0;
    let cuts = s.match_indices(" [").map(|m| m.0).filter(|k| {
        ["happy", "sad", "surprised", "love", "neutral", "angry"]
            .iter()
            .any(|m| s[k + 2..].strip_prefix(m).is_some_and(|r| r.starts_with([']', '+'])))
    });
    for k in cuts.chain([s.len()]) {
        out.push(Beat::Say { cond: None, who, text: s[from..k].trim().into() });
        from = k
    }
    out
}
fn reply(s: &str) -> Reply {
    let p: Vec<&str> = s.splitn(3, " > ").collect();
    assert!(p.len() == 3, "talk: a reply needs three parts: {s}");
    Reply { label: p[0].trim().into(), effects: effects(p[1]), lines: p[2].split(" // ").flat_map(said).collect() }
}

/// Who a line talks about, by the names people use for them.
fn about(me: usize, s: &str) -> Vec<usize> {
    let words: Vec<&str> = s.split(|c: char| !c.is_alphabetic()).collect();
    DATA.npcs
        .iter()
        .enumerate()
        .filter(|(i, n)| {
            *i != me
                && (words.contains(&n.first.as_str())
                    || n.id == "percival" && words.contains(&"Thorne")
                    || n.id == "isolde" && words.contains(&"Izzy"))
        })
        .map(|n| n.0)
        .collect()
}

/// Reads somebody's file. The format is described in docs/DESIGN.md.
fn voice(me: usize, src: &str) -> Voice {
    let mut v = Voice::default();
    for l in crate::data::script(src) {
        if let Some(t) = l.strip_prefix("== ") {
            let (a, b) = t.split_once(" :: ").unwrap_or_else(|| panic!("talk: a chapter needs a note: {l}"));
            let (b, when) = b.split_once(" :: ").unwrap_or((b, ""));
            let year = when.split_whitespace().filter_map(|y| y.parse().ok()).next().unwrap_or(1);
            let wait = when.split_whitespace().find_map(|t| t.strip_prefix("f.")).map(String::from);
            v.tales.push(Tale {
                title: a.into(),
                note: b.into(),
                year,
                wait,
                lit: when.contains("lit"),
                about: vec![],
                beats: vec![],
            });
        } else if let Some(t) = v.tales.last_mut() {
            t.about.extend(about(me, l));
            if let Some(r) = l.strip_prefix("? ") {
                let r = reply(r);
                if let Some(Beat::Ask(a)) = t.beats.last_mut() {
                    a.push(r)
                } else {
                    t.beats.push(Beat::Ask(vec![r]))
                }
            } else {
                let (cond, rest) = match l.strip_prefix('{') {
                    Some(r) => {
                        let (c, r) = r.split_once('}').unwrap();
                        (Some(c.to_string()), r)
                    }
                    None => (None, l),
                };
                assert!(rest.starts_with("- ") || rest.starts_with("* "), "talk: {l}");
                for b in said(rest) {
                    if let Beat::Say { who, text, .. } = b {
                        t.beats.push(Beat::Say { cond: cond.clone(), who, text })
                    }
                }
            }
        } else {
            let (tags, rest) = l.split_once(": ").unwrap_or_else(|| panic!("talk: {l}"));
            let mut p = rest.split(" | ");
            let text = p.next().unwrap().to_string();
            v.quick.push(Quick {
                tags: tags.split('+').map(|s| s.to_string()).collect(),
                id: hash(&text),
                text,
                replies: p.map(reply).collect(),
                about: about(me, rest),
            });
        }
    }
    v
}

macro_rules! voices { ($($id:literal)*) => { &[$(($id, include_str!(concat!("../data/talk/", $id, ".txt")))),*] } }
const SRC: &[(&str, &str)] = voices!["maren" "rowan" "sable" "toby" "juniper" "caspian" "linnea" "emeric" "barnaby" "hesper" "dot" "gus" "pim" "mina" "oswin" "poppy" "bram" "greta" "hollis" "edda" "alder" "nettie" "vesper" "zephyrine" "isolde" "ottilie" "jory" "wren" "percival" "bettany" "cass" "finn" "ambrose" "sunniva" "tamsin" "nell" "rufus" "varley" "silas" "magnus" "gideon" "hobb" "liss" "wil" "joan" "clem"];
/// Everybody's words, in the order of `DATA.npcs`.
pub static VOICES: LazyLock<Vec<Voice>> = LazyLock::new(|| {
    DATA.npcs
        .iter()
        .enumerate()
        .map(|(i, n)| SRC.iter().find(|s| s.0 == n.id).map(|s| voice(i, s.1)).unwrap_or_default())
        .collect()
});

/// `[a b] tags` then `a: line`. `[* *]` is small talk between any two.
pub static BANTER: LazyLock<Vec<Banter>> = LazyLock::new(|| {
    let mut v: Vec<Banter> = vec![];
    let mut names: Vec<String> = vec![];
    for l in crate::data::script(include_str!("../data/talk/_banter.txt")) {
        if let Some(h) = l.strip_prefix('[') {
            let (w, t) = h.split_once(']').unwrap();
            names = w.split_whitespace().map(|s| s.to_string()).collect();
            v.push(Banter {
                who: names.iter().filter(|n| *n != "*").map(|n| npc_ix(n).unwrap_or_else(|| panic!("banter: {n}"))).collect(),
                tags: t.split_whitespace().map(|s| s.to_string()).collect(),
                lines: vec![],
                id: hash(h),
            });
        } else {
            let (n, t) = l.split_once(": ").unwrap_or_else(|| panic!("banter: {l}"));
            let k = match n {
                "a" => 0,
                "b" => 1,
                n => names.iter().position(|x| x == n).unwrap_or_else(|| panic!("banter: {l}")),
            };
            let b = v.last_mut().unwrap();
            b.id = hash(&format!("{}{t}", b.id));
            b.lines.push((k, t.into()));
        }
    }
    v
});
/// All of them, from `_together.txt`.
pub static OUTINGS: LazyLock<Vec<Outing>> = LazyLock::new(|| {
    crate::data::script(include_str!("../data/talk/_together.txt"))
        .map(|l| {
            let p: Vec<&str> = l.split('|').map(str::trim).collect();
            let (a, b) = p[2].split_once('-').unwrap();
            let hm = |s: &str| {
                let v: u32 = s.trim().parse().unwrap();
                v / 100 * 60 + v % 100
            };
            Outing {
                who: p[0].split_whitespace().map(|n| npc_ix(n).unwrap_or_else(|| panic!("together: {n}"))).collect(),
                tags: p[1].split_whitespace().map(|s| s.to_string()).collect(),
                from: hm(a),
                to: hm(b),
                spot: p[3].into(),
                doing: match p[4] {
                    "fish" => Doing::Fish,
                    "picnic" => Doing::Picnic,
                    "kite" => Doing::Kite,
                    "catch" => Doing::Catch,
                    "music" => Doing::Strum,
                    "paint" => Doing::Paint,
                    "stars" => Doing::Spyglass,
                    "garden" => Doing::Tend,
                    "gather" => Doing::Gather,
                    "chat" => Doing::Chat,
                    "read" => Doing::Read,
                    "dance" => Doing::Dance,
                    "skim" => Doing::Skim,
                    "hammer" => Doing::Hammer,
                    x => panic!("together: {x}"),
                },
            }
        })
        .collect()
});

impl World {
    /// Does a tag fit this moment, and this neighbour?
    pub fn tag(&self, i: Option<usize>, t: &str) -> bool {
        let inn = |w: &World| i.map_or(w.p.map, |i| w.npcs[i].map) == MapId::Inn && w.inn_evening();
        let h = i.map_or(0, |i| self.npcs[i].hearts());
        let hour = self.hour();
        match t {
            "any" => true,
            "a" => h < 3,
            "b" => (3..6).contains(&h),
            "c" => h >= 6,
            "spring" | "summer" | "fall" | "winter" => SEASONS[self.season()].eq_ignore_ascii_case(t),
            "mon" | "tue" | "wed" | "thu" | "fri" | "sat" | "sun" => {
                ["mon", "tue", "wed", "thu", "fri", "sat", "sun"][self.weekday()] == t
            }
            "rain" => self.raining(),
            "dry" => !self.raining(),
            // something they only let slip now and then
            "rare" => Rng::mix(&[self.seed, self.day as u64, i.unwrap_or(99) as u64, 0x5e1]).below(9) == 0,
            "hot" => self.sky() == Weather::Heat && (8.0..20.0).contains(&self.hour()),
            // kept for when something is handed over
            t if t.starts_with("thx.") => false,
            "morn" => hour < 11.0,
            "noon" => (11.0..14.0).contains(&hour),
            "eve" => hour >= 17.0,
            "inn" => inn(self) && !self.inn_party(),
            "party" => inn(self) && self.inn_party(),
            "lit" => self.flag("lantern_lit"),
            "dark" => !self.flag("lantern_lit"),
            "y10" => self.year() >= 10,
            "young" => self.year() <= 2,
            "dating" => i.is_some_and(|i| self.npcs[i].dating && self.p.spouse != Some(i)),
            "married" => i.is_some_and(|i| self.p.spouse == Some(i)),
            t if t.starts_with("m.") => i.is_some_and(|i| self.wed_tag(i, &t[2..])),
            t if t.starts_with("f.") => self.flag(&t[2..]),
            t if t.starts_with("!f.") => !self.flag(&t[3..]),
            t if t.starts_with("act") => {
                let k: u32 = t[3..].parse().unwrap_or(9);
                if k >= 5 {
                    self.flag("lantern_lit")
                } else {
                    self.act() >= k && !self.flag("lantern_lit")
                }
            }
            t if t.len() > 1 && t.starts_with('y') && t[1..].parse::<u32>().is_ok() => {
                self.year() == t[1..].parse::<u32>().unwrap()
            }
            t if t.len() > 1 && t.starts_with('h') && t[1..].parse::<u32>().is_ok() => {
                let k: u32 = t[1..].parse().unwrap();
                h >= k && h < k + 3
            }
            "bakery" => !self.shut(MapId::Bakery),
            t if t.starts_with("w.") => self.flag(&format!("built_{}", &t[2..])),
            t => panic!("talk: unknown tag {t:?}"),
        }
    }

    /// The next chapter of somebody's story, once enough days have gone by and you know each other well enough.
    pub fn ready_tale(&self, i: usize) -> Option<usize> {
        if !self.npcs[i].met || self.npc_hidden(i) {
            return None;
        }
        let k = self.tales_heard(i);
        let t = VOICES[i].tales.get(k)?;
        if t.year > self.year()
            || t.wait.as_ref().is_some_and(|f| !self.flag(f))
            || t.lit && !self.flag("lantern_lit")
            || self.not_arrived(&DATA.npcs[i].id)
            || t.about.iter().any(|j| self.not_arrived(&DATA.npcs[*j].id))
        {
            return None;
        }
        let last = self.stat(&format!("tale_day_{i}"));
        (self.day >= AFTER[k]
            && self.npcs[i].hearts() >= CLOSE[k]
            && (last == 0 || self.day + 1 >= last + 4)
            && self.scene.is_none()
            && self.fest.is_none())
        .then_some(k)
    }
    pub fn tales_heard(&self, i: usize) -> usize {
        self.stat(&format!("tale_{i}")) as usize
    }

    /// Something to say that they haven't said lately, chosen for the day, the place and the two of you.
    pub(crate) fn quick(&mut self, i: usize) -> Option<Quick> {
        let old = DATA.npcs[i]
            .lines
            .iter()
            .filter(|l| !matches!(l.0.as_str(), "intro" | "love" | "like" | "neutral" | "dislike" | "fest"))
            .map(|(t, x)| Quick { tags: vec![t.clone()], id: hash(x), text: x.clone(), replies: vec![], about: about(i, x) });
        let mut pool: Vec<(Quick, usize)> = old
            .chain(VOICES[i].quick.iter().cloned())
            .chain(crate::courting::lines(i).iter().cloned())
            .filter(|q| {
                q.tags.iter().all(|t| self.tag(Some(i), t))
                    && (q.about.iter().all(|j| !self.npc_hidden(*j))
                        || q.tags
                            .iter()
                            .any(|t| t == "dark" || t == "y9" || t == "y10" || t.starts_with("act") || t.starts_with("f.")))
            })
            .map(|q| {
                let w: usize = q
                    .tags
                    .iter()
                    .map(|t| match t.as_str() {
                        "any" | "a" | "b" => 2,
                        "c" => 4,
                        "inn" => 14,
                        "party" => 30,
                        "married" => 9,
                        "hot" => 7,
                        "rain" | "fri" | "sat" | "sun" | "dating" => 5,
                        t if t.starts_with('y') => 6,
                        _ => 3,
                    })
                    .sum();
                (q, w)
            })
            .collect();
        // anything new first; then whatever was said longest ago
        let day = |q: &Quick| self.heard.get(&q.id).copied().unwrap_or(0);
        let oldest = pool.iter().map(|q| day(&q.0)).min()?;
        pool.retain(|q| day(&q.0) == oldest);
        let mut r = Rng::mix(&[self.seed, self.day as u64, i as u64, self.npcs[i].line_no as u64]);
        self.npcs[i].line_no += 1;
        let mut k = r.below(pool.iter().map(|p| p.1).sum::<usize>().max(1));
        let q = pool
            .into_iter()
            .find(|(_, w)| {
                if k < *w {
                    true
                } else {
                    k -= w;
                    false
                }
            })?
            .0;
        self.heard.insert(q.id, self.day + 1);
        Some(q)
    }

    /// Somebody tells you the `k`th chapter of their story.
    pub(crate) fn start_tale(&mut self, i: usize, k: usize) {
        self.chat = Some(Chat {
            npc: i,
            tale: Some(k),
            errand: None,
            beats: VOICES[i].tales[k].beats.clone().into(),
            line: None,
            replies: vec![],
        });
        self.chat_on();
    }
    /// Somebody starts a short exchange.
    pub(crate) fn start_quick(&mut self, i: usize, q: Quick) {
        let mut beats: VecDeque<Beat> = said(&q.text).into();
        if !q.replies.is_empty() {
            beats.push_back(Beat::Ask(q.replies))
        }
        self.chat = Some(Chat { npc: i, tale: None, errand: None, beats, line: None, replies: vec![] });
        self.chat_on();
    }
    /// Goes on to the next thing said, skipping what doesn't hold, and ends the conversation when there is nothing
    /// left.
    pub(crate) fn chat_on(&mut self) {
        let Some(mut c) = self.chat.take() else { return };
        while let Some(b) = c.beats.pop_front() {
            let Beat::Say { cond, who, text } = b else { continue };
            if cond.is_some_and(|f| match f.strip_prefix('!') {
                Some(f) => self.flag(f),
                None => !self.flag(&f),
            }) {
                continue;
            }
            let (mood, body) = split_mood(&text);
            c.replies = if let Some(Beat::Ask(_)) = c.beats.front() {
                let Some(Beat::Ask(r)) = c.beats.pop_front() else { unreachable!() };
                r
            } else {
                vec![]
            };
            c.line = Some(Line {
                who: who.map(|_| DATA.npcs[c.npc].id.clone()),
                mood,
                text: self.speak(&DATA.npcs[c.npc].id, body),
                choices: c.replies.iter().map(|r| (self.speak("", &r.label), String::new())).collect(),
            });
            self.sfx("talk");
            self.chat = Some(c);
            return;
        }
        // all said
        if let Some(id) = &c.errand {
            self.finish_leg(id)
        }
        if let Some(k) = c.tale {
            let i = c.npc;
            self.stats.insert(format!("tale_{i}"), k as u32 + 1);
            self.stats.insert(format!("tale_day_{i}"), self.day + 1);
            self.add_points(i, 30);
            self.ev.push(Ev::Emote(i, '♥'));
            self.toast(format!("{}'s story: {}", DATA.npcs[i].first, VOICES[i].tales[k].title));
        }
    }
    /// The player has read the line, and maybe answered. Answers only ever help; there is no wrong one.
    pub fn chat_advance(&mut self, choice: usize) {
        let Some(c) = &mut self.chat else { return };
        c.line = None;
        let i = c.npc;
        let r = std::mem::take(&mut c.replies);
        if let Some(r) = r.get(choice) {
            for l in r.lines.iter().rev() {
                c.beats.push_front(l.clone())
            }
            for e in r.effects.clone() {
                match e {
                    Effect::Points(n, p) => self.add_points(n.unwrap_or(i), p),
                    Effect::Flag(f) => {
                        self.flags.insert(f);
                    }
                    Effect::Meet(k) => self.meet(i, k),
                    Effect::Wed(n) => self.name_the_day(n),
                }
            }
        }
        self.chat_on();
    }

    /// Where people have agreed to meet, if it is time.
    pub(crate) fn outing(&self, i: usize, now: u32) -> Option<(&'static Outing, usize)> {
        OUTINGS.iter().find_map(|o| {
            let k = o.who.iter().position(|w| *w == i)?;
            let dry = !self.raining()
                || o.spot.starts_with("inn")
                || !MapId::from_key(o.spot.split('.').next()?).is_some_and(|m| m.outdoor());
            (now >= o.from
                && now < o.to
                && dry
                && self.festival_today().is_none()
                && o.who.iter().all(|w| !self.npc_hidden(*w) && self.date_tonight() != Some(*w))
                && o.tags.iter().all(|t| self.tag(None, t)))
            .then_some((o, k))
        })
    }

    /// Greetings in the street, and conversations you happen to be near enough to hear.
    pub(crate) fn tick_banter(&mut self, dt: f32) {
        for b in &mut self.bubbles {
            b.t -= dt
        }
        self.bubbles.retain(|b| b.t > 0.0);
        if self.scene.is_some() || self.fest.is_some() {
            self.banter = None;
            self.bubbles.clear();
            return;
        }
        let long = |s: &str| 1.3 + s.chars().count() as f32 * 0.05;
        if let Some((b, who, k, t)) = self.banter.take() {
            // everybody in it stays put, and looks at whoever is speaking
            if who.iter().any(|i| self.npcs[*i].map != self.p.map) || self.p.map != self.npcs[who[0]].map {
                self.bubbles.clear();
                return;
            }
            for i in &who {
                self.npcs[*i].wait = 3.0
            }
            if t > 0.0 {
                self.banter = Some((b, who, k, t - dt));
                return;
            }
            let l = &BANTER[b].lines;
            if k >= l.len() {
                self.chatter = 9.0 + self.rng.f() * 9.0;
                return;
            }
            let name = |n: usize| DATA.npcs[who[n]].first.clone();
            let text = self
                .speak(&DATA.npcs[who[l[k].0]].id, &l[k].1)
                .replace("{a}", &name(0))
                .replace("{b}", &name(1.min(who.len() - 1)));
            let d = long(&text);
            self.bubbles.clear();
            self.bubbles.push(Bubble { npc: who[l[k].0], text, t: d });
            self.banter = Some((b, who, k + 1, d + 0.25));
            return;
        }
        // a word in passing
        if self.p.map.outdoor() {
            let here: Vec<usize> = (0..self.npcs.len())
                .filter(|i| self.npcs[*i].map == self.p.map && !self.npc_hidden(*i) && !self.asleep(*i))
                .collect();
            for (n, i) in here.iter().enumerate() {
                for j in &here[n + 1..] {
                    let (a, b) = (&self.npcs[*i], &self.npcs[*j]);
                    if !(a.moving || b.moving)
                        || (a.x - b.x).abs() > 30.0
                        || (a.y - b.y).abs() > 20.0
                        || a.pause > 0.0
                        || b.pause > 0.0
                    {
                        continue;
                    }
                    if !self.greeted.insert((*i, *j)) {
                        continue;
                    }
                    let mut r = Rng::mix(&[self.seed, self.day as u64, *i as u64, *j as u64]);
                    let h = self.hour();
                    let first = |k: usize| DATA.npcs[k].first.clone();
                    let hello = match r.below(5) {
                        0 => format!(
                            "{}, {}.",
                            if h < 12.0 {
                                "Morning"
                            } else if h < 17.0 {
                                "Afternoon"
                            } else {
                                "Evening"
                            },
                            first(*j)
                        ),
                        1 => format!("Hello, {}!", first(*j)),
                        2 if self.raining() => "Lovely weather. For ducks.".into(),
                        2 => "Nice day for it.".into(),
                        3 => format!("All right, {}?", first(*j)),
                        _ => format!("There you are, {}!", first(*j)),
                    };
                    let back = match r.below(5) {
                        0 => format!("{}. Can't stop!", first(*i)),
                        1 => "Mustn't grumble.".into(),
                        2 => format!("Hello, {}!", first(*i)),
                        3 => "See you at the inn?".into(),
                        _ => "And to you!".into(),
                    };
                    let (ax, ay, bx, by) = (a.x, a.y, b.x, b.y);
                    let (hello, back) = (self.speak(&DATA.npcs[*i].id, &hello), self.speak(&DATA.npcs[*j].id, &back));
                    self.npcs[*i].dir = Dir::of(bx - ax, by - ay);
                    self.npcs[*j].dir = Dir::of(ax - bx, ay - by);
                    for k in [*i, *j] {
                        self.npcs[k].pause = 2.2
                    }
                    self.bubbles.push(Bubble { npc: *i, text: hello, t: 1.8 });
                    self.bubbles.push(Bubble { npc: *j, text: back, t: 2.6 });
                    return;
                }
            }
        }
        self.chatter -= dt;
        if self.chatter > 0.0 {
            return;
        }
        self.chatter = 3.0;
        let ok = |i: usize| {
            let n = &self.npcs[i];
            n.map == self.p.map
                && !n.moving
                && (n.path.is_empty())
                && n.pause <= 0.0
                && !self.npc_hidden(i)
                && !self.asleep(i)
                && (n.x - self.p.x).abs() < 190.0
                && (n.y - self.p.y).abs() < 120.0
        };
        let near =
            |i: usize, j: usize| (self.npcs[i].x - self.npcs[j].x).abs() < 84.0 && (self.npcs[i].y - self.npcs[j].y).abs() < 52.0;
        let fresh = |b: &Banter| self.heard.get(&b.id).is_none_or(|d| self.day + 1 >= d + 14);
        let fits = |b: &Banter| fresh(b) && b.tags.iter().all(|t| self.tag(None, t));
        let mut r = Rng::mix(&[self.seed, self.day as u64, (self.min * 6.0) as u64, 77]);
        let known: Vec<usize> = BANTER
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                !b.who.is_empty() && fits(b) && b.who.iter().all(|i| ok(*i)) && b.who.windows(2).all(|w| near(w[0], w[1]))
            })
            .map(|b| b.0)
            .collect();
        let pick = if !known.is_empty() {
            let k = known[r.below(known.len())];
            Some((k, BANTER[k].who.clone()))
        } else {
            let any: Vec<usize> = BANTER.iter().enumerate().filter(|(_, b)| b.who.is_empty() && fits(b)).map(|b| b.0).collect();
            let grown = |i: usize| !matches!(DATA.npcs[i].id.as_str(), "pim" | "poppy" | "finn" | "vesper");
            let here: Vec<usize> = (0..self.npcs.len()).filter(|i| ok(*i) && grown(*i)).collect();
            let pairs: Vec<(usize, usize)> =
                here.iter().flat_map(|i| here.iter().map(move |j| (*i, *j))).filter(|(i, j)| i != j && near(*i, *j)).collect();
            (!any.is_empty() && !pairs.is_empty()).then(|| {
                let p = pairs[r.below(pairs.len())];
                (any[r.below(any.len())], vec![p.0, p.1])
            })
        };
        if let Some((k, who)) = pick {
            self.heard.insert(BANTER[k].id, self.day + 1);
            self.banter = Some((k, who, 0, 0.0))
        }
    }

    /// How cold it is where somebody is standing: 0 not at all, 1 enough for a scarf, 2 for everything they have.
    fn cold(&self, map: MapId) -> u32 {
        if !map.outdoor() || self.scene.as_ref().is_some_and(|s| s.past) {
            return 0;
        }
        match (self.season(), self.dom()) {
            (3, _) => 2,
            (2, 15..) | (0, ..=5) => 1,
            _ => 0,
        }
    }
    fn for_the_cold(l: Look, w: Option<&Warm>, cold: u32) -> Look {
        match (w, cold) {
            (Some(w), 2) => l.wrapped(w),
            (Some(w), 1) => l.wrapped(&Warm { cut: "scarf".into(), ..w.clone() }),
            _ => l,
        }
    }
    /// What somebody has on just now, where they are.
    pub fn look(&self, i: usize) -> Look {
        let id = &DATA.npcs[i].id;
        let here = self.scene.as_ref().is_some_and(|s| s.actors.iter().any(|a| &a.id == id));
        let cold = self.cold(if here { self.p.map } else { self.npcs[i].map });
        let mut l = self.everyday(i);
        // and in the heat the sleeves go up
        if self.season() == 1 && l.top == "sweater" {
            l.top = "shirt".into();
            l.acc.retain(|a| !matches!(a.as_str(), "shawl" | "scarf"));
            l.acc.push("rolled".into())
        }
        Self::for_the_cold(l, DATA.npcs[i].winter.as_ref(), cold)
    }
    /// And somebody from elsewhere, who brought a coat.
    pub fn stranger_look(&self, l: Look) -> Look {
        let mut own = l.own_coat();
        // nothing that would get between a man and his swords, or hide a crown
        if l.has("twoswords") || l.has("onesword") || l.has("circlet") {
            own.cut = "scarf".into()
        }
        let cold = self.cold(self.p.map);
        Self::for_the_cold(l, Some(&own), if cold == 2 { 2 } else { 0 })
    }
    /// The way you think of them, whatever the weather. The children do not stay small for ten years.
    pub fn everyday(&self, i: usize) -> Look {
        let n = &DATA.npcs[i];
        let mut l = n.look.clone();
        // thirty years ago
        if self.scene.as_ref().is_some_and(|s| s.past) && n.id != "isolde" {
            if matches!(l.hair.as_str(), "bald" | "balding") {
                l.hair = "swept".into()
            }
            l.haircol = if n.id == "alder" { 0x6a4630 } else { 0x7a5a3c };
            l.acc.retain(|a| !matches!(a.as_str(), "longbeard" | "beard" | "mustache" | "wrinkles" | "droop" | "hat_flat"));
        }
        if l.build == "child" {
            l.build = match (n.id.as_str(), self.year()) {
                (_, ..=3) => "child",
                (_, 4..=6) => "petite",
                ("poppy", _) => "adult",
                ("pim", _) => "tall",
                _ => "lanky",
            }
            .into()
        }
        l
    }
}
