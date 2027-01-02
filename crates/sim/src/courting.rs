//! Two people: evenings out, a wedding, and sharing a house afterwards. What they say is in `data/hearts.txt`.
//! None of it has to happen, and nothing is lost by taking your time.
use crate::data::*;
use crate::event::Scene;
use crate::home::{kind, Lies, Piece};
use crate::map::*;
use crate::tale::{hash, Beat, Effect, Quick, Reply};
use crate::world::*;
use std::sync::LazyLock;

const SCRIPT: &str = include_str!("../data/hearts.txt");

/// Somewhere to spend an evening: its key, where, what you say to ask for it, and what you're told when it's time.
pub struct Place {
    pub id: &'static str,
    pub spot: &'static str,
    pub ask: &'static str,
    pub told: &'static str,
}
/// Where an evening out can be. Saves and `hearts.txt` go by position, so new ones are added to the end.
pub const PLACES: [Place; 5] = [
    Place { id: "pier", spot: "beach.pier", ask: "The end of the pier.", told: "{} will be at the end of the pier from six." },
    Place {
        id: "clearing",
        spot: "forest.clearing",
        ask: "The clearing in the wood.",
        told: "{} will be in the clearing in the wood from six.",
    },
    Place {
        id: "ridge",
        spot: "mountain.overlook",
        ask: "The lookout, up on the ridge.",
        told: "{} will be at the lookout on the ridge from six.",
    },
    Place { id: "tea", spot: "tearoom.table1", ask: "The tea room.", told: "{} will be in the tea room from six." },
    Place { id: "gate", spot: "farm.porch", ask: "My porch.", told: "{} will be on your porch from six." },
];
/// From when they set out, to when they give up and go home.
const EVENING: (u32, u32) = (1050, 1380);
/// Nights to leave between one evening out and the next.
const BETWEEN: u32 = 3;

/// Who they are, what they bring into the house, what they leave you of a morning, and where their own people live.
struct Match {
    id: &'static str,
    gifts: &'static [(&'static str, u32)],
    kin: &'static str,
}
const MATCHES: [Match; 8] = [
    Match { id: "maren", gifts: &[("sardine", 3), ("tuna", 1)], kin: "beachhut.table" },
    Match { id: "rowan", gifts: &[("wood", 15), ("hardwood", 3)], kin: "carpenter.table" },
    Match { id: "sable", gifts: &[("lavender", 2), ("moth_dust", 3), ("chanterelle", 2)], kin: "witchhut.books" },
    Match { id: "toby", gifts: &[("bread", 2), ("fruit_tart", 1)], kin: "inn.table1" },
    Match { id: "juniper", gifts: &[("old_coin", 1), ("geode", 1)], kin: "manor.parlor" },
    Match { id: "caspian", gifts: &[], kin: "inn.table6" },
    Match { id: "linnea", gifts: &[("berry_tea", 1)], kin: "clinic.desk" },
    Match { id: "emeric", gifts: &[("iron_bar", 2), ("copper_bar", 2)], kin: "smithy.table" },
];
fn of(i: usize) -> &'static Match {
    MATCHES.iter().find(|m| m.id == DATA.npcs[i].id).expect("somebody to marry")
}

/// Who says it (or `*`, or when they say it), and what.
type Said = (&'static str, &'static str);
static PARTS: LazyLock<Vec<(&'static str, Vec<Said>)>> = LazyLock::new(|| {
    let mut v: Vec<(&str, Vec<Said>)> = vec![];
    for l in SCRIPT.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(h) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            v.push((h, vec![]));
            continue;
        }
        let said = l.split_once(" = ").and_then(|(e, _)| e.split_once(": ")).unwrap_or_else(|| panic!("hearts: {l}"));
        v.last_mut().unwrap().1.push(said)
    }
    v
});
/// Every line in English and Polish, for the catalogue.
pub fn pairs() -> impl Iterator<Item = (&'static str, &'static str)> {
    SCRIPT
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(" = "))
        .filter_map(|(e, t)| Some((crate::npc::split_mood(e.split_once(": ")?.1).1, crate::npc::split_mood(t).1)))
}
pub fn part(id: &str) -> &'static [Said] {
    PARTS.iter().find(|p| p.0 == id).map_or(&[], |p| p.1.as_slice())
}
/// What each of them has to say to a sweetheart, and then to somebody they share a kitchen with.
static LINES: LazyLock<Vec<Vec<Quick>>> = LazyLock::new(|| {
    let line = |tags: Vec<String>, text: &str| Quick { tags, id: hash(text), text: text.into(), replies: vec![], about: vec![] };
    DATA.npcs
        .iter()
        .map(|n| {
            let sweet = part(&format!("sweet.{}", n.id)).iter().map(|(t, l)| line(vec!["dating".into(), t.to_string()], l));
            let home = part(&format!("home.{}", n.id)).iter().map(|(t, l)| line(vec!["married".into(), format!("m.{t}")], l));
            sweet.chain(home).collect()
        })
        .collect()
});
pub(crate) fn lines(i: usize) -> &'static [Quick] {
    &LINES[i]
}
fn told(v: &mut Vec<String>, said: &[Said]) {
    for (who, l) in said {
        v.push(match *who {
            "*" => format!("narrate {l}"),
            w => format!("say {w} {l}"),
        })
    }
}
fn say(text: &str) -> Beat {
    Beat::Say { cond: None, who: Some(0), text: text.into() }
}
fn reply(label: &str, effects: Vec<Effect>, lines: Vec<Beat>) -> Reply {
    Reply { label: label.into(), effects, lines }
}
fn ask(text: &str, replies: Vec<Reply>) -> Quick {
    Quick { tags: vec![], text: text.into(), replies, id: 0, about: vec![] }
}

impl World {
    /// Are the two of you together, in whatever way?
    pub fn together(&self, i: usize) -> bool {
        DATA.npcs[i].romance && (self.npcs[i].dating || self.p.spouse == Some(i))
    }

    // ---- an evening out ----
    /// Who is expecting you this evening.
    pub fn date_tonight(&self) -> Option<usize> {
        (self.stat("date_day") == self.day + 1).then(|| self.stat("date_who") as usize)
    }
    fn date_place(&self) -> &'static Place {
        &PLACES[self.stat("date_place") as usize % PLACES.len()]
    }
    /// The places that would do tonight.
    pub fn date_places(&self) -> Vec<usize> {
        let open = |p: &Place| match p.id {
            "tea" => !self.shut(MapId::Tearoom),
            "clearing" | "gate" => !self.raining() && self.season() != 3,
            _ => !self.raining(),
        };
        (0..PLACES.len()).filter(|k| open(&PLACES[*k])).collect()
    }
    pub(crate) fn meet(&mut self, i: usize, k: usize) {
        for (s, v) in [("date_day", self.day + 1), ("date_who", i as u32), ("date_place", k as u32)] {
            self.stats.insert(s.into(), v);
        }
        self.toast(PLACES[k].told.replace("{}", &DATA.npcs[i].first))
    }
    /// What comes of stopping to talk, over and above the day's news: an evening out to arrange, or a wedding.
    pub(crate) fn courting_talk(&mut self, i: usize, again: bool) -> Option<Quick> {
        if self.stat("date_missed") == i as u32 + 1 {
            self.stats.remove("date_missed");
            return Some(ask("I sat there for a bit last night. It was nice and quiet. Come along another time?", vec![]));
        }
        if !again || !self.together(i) {
            return None;
        }
        if self.date_tonight() == Some(i) {
            return Some(ask("[love]This evening, then. I haven't forgotten.", vec![]));
        }
        if self.flag("engaged") && self.p.spouse.is_none() && self.stat("fiance") == i as u32 + 1 {
            if self.stat("date_asked") == self.day + 1 {
                return None;
            }
            self.stats.insert("date_asked".into(), self.day + 1);
            let soon = [say("[love]I've been counting. I count very fast.")];
            let wait = [say("Of course we can. I'd marry you on a wet Tuesday, so there's no hurry.")];
            let put_off = self.stat("wedding_day").saturating_sub(self.day) + 7;
            return Some(ask(
                "[love]I keep thinking about the wedding. Is the day still all right for you?",
                vec![
                    reply("I can't wait.", vec![], soon.into()),
                    reply("Could we put it off for a week?", vec![Effect::Wed(put_off)], wait.into()),
                ],
            ));
        }
        let last = self.stat("date_last");
        let places = self.date_places();
        if self.stat("date_asked") == self.day + 1
            || self.date_tonight().is_some()
            || self.min >= 1140.0
            || last > 0 && self.day + 1 < last + BETWEEN
            || self.festival_today().is_some_and(|f| f.to > EVENING.0)
            || places.is_empty()
        {
            return None;
        }
        self.stats.insert("date_asked".into(), self.day + 1);
        let mut to: Vec<Reply> = places
            .iter()
            .map(|k| {
                let yes =
                    say("[love]Six o'clock. I'll be there first. And if you get held up, it doesn't matter. I like it there.");
                reply(PLACES[*k].ask, vec![Effect::Meet(*k)], vec![yes])
            })
            .collect();
        let never_mind = || vec![say("All right. I'm not going anywhere.")];
        to.push(reply("Another time, perhaps.", vec![], never_mind()));
        Some(ask(
            "[happy]You've come back! What is it?",
            vec![
                reply("Are you free this evening?", vec![], vec![say("[love]I am now. Where shall we go?"), Beat::Ask(to)]),
                reply(
                    "Nothing. I just wanted to look at you.",
                    vec![Effect::Points(None, 5)],
                    vec![say("[love]Well, look, then.")],
                ),
            ],
        ))
    }
    /// They go there ahead of you, and wait.
    pub(crate) fn date_goal(&self, i: usize, now: u32) -> Option<String> {
        (self.date_tonight() == Some(i) && (EVENING.0..EVENING.1).contains(&now)).then(|| format!("{}+1", self.date_place().spot))
    }
    /// Starts the evening once you are both at the place you agreed on.
    pub(crate) fn tick_date(&mut self) {
        let Some(i) = self.date_tonight() else { return };
        let p = self.date_place();
        let now = self.min as u32;
        if now < 1080 || now >= EVENING.1 || self.scene.is_some() || self.chat.is_some() || self.fest.is_some() {
            return;
        }
        let Some((m, x, y)) = resolve_spot(p.spot) else { return };
        let (n, t) = (&self.npcs[i], self.p.tile());
        let here = self.p.map == m && (t.0 - x).abs() <= 3 && (t.1 - y).abs() <= 3;
        if here && n.map == m && n.path.is_empty() && !self.p.swim {
            self.go_out(i)
        }
    }
    /// The evening itself.
    fn go_out(&mut self, i: usize) {
        let (id, place) = (&DATA.npcs[i].id, self.stat("date_place") as usize % PLACES.len());
        let p = &PLACES[place];
        let k = self.stat(&format!("dates_{id}"));
        self.stats.remove("date_day");
        self.stats.insert("date_last".into(), self.day + 1);
        self.count(&format!("dates_{id}"), 1);
        self.count("dates", 1);
        let (m, x, y) = resolve_spot(p.spot).unwrap();
        // the bench is already there in the wood, and so are the chairs in the tea room
        let ((x, y), brought) = match p.id {
            "clearing" => ((40, 32), false),
            "tea" => ((x, y), false),
            "gate" => (self.lawn(), true),
            _ => ((x, y), true),
        };
        let mut v = vec![
            "fade out".to_string(),
            format!("scene {} {x} {y}", m.key()),
            "hour 20".into(),
            "music wedding".into(),
            format!("place player {x} {y} down"),
            format!("place {id} {} {y} down", x + 1),
        ];
        if brought {
            v.extend([format!("extra bench {x} {y}"), format!("extra bench {} {y}", x + 1)])
        }
        if p.id != "tea" {
            v.push(format!("extra handlamp {} {y}", x + 2))
        }
        v.extend(["sit player".into(), format!("sit {id} drink"), "fade in".into(), "wait 0.8".into()]);
        told(&mut v, part(&format!("place.{}", p.id)));
        // the first time in each place they have something to say about it
        let been = format!("date_at_{id}_{}", p.id);
        if self.stats.insert(been, self.day + 1).is_none() {
            told(&mut v, &part(&format!("at.{id}"))[place..=place])
        }
        told(&mut v, part(&format!("date.{id}.{}", k + 1)));
        v.extend(
            [
                "answer|Tell them about your day.=d1|Share what's in your bag.=d2|Say nothing, and hold hands.=d3",
                "label d1",
                "narrate You tell them all of it, and the bit with the goose twice. They want to know the goose's name.",
                "goto d4",
                "label d2",
                "narrate It's a squashed bun. You break it in half, and they give you back the bigger bit.",
                "goto d4",
                "label d3",
                "narrate Their hand is warm. Neither of you moves for some time, in case the other one does.",
                "label d4",
            ]
            .map(String::from),
        );
        for l in v.iter_mut().filter(|l| l.starts_with("answer")) {
            *l = l.replacen("answer", &format!("choice {id} [happy]And you? It's your turn."), 1)
        }
        v.push(format!("emote {id} ♥"));
        told(&mut v, part(&format!("end.{}", (self.stat("dates") + 3) % 4 + 1)));
        v.extend(["fade out", "end"].map(String::from));
        self.add_points(i, 60);
        self.min = (self.min + 60.0).max(1260.0);
        self.play_hearts("date", v)
    }
    /// Room for two chairs in front of the house.
    fn lawn(&self) -> (i32, i32) {
        let open = |x: i32, y: i32| !self.tile_blocked(MapId::Farm, x, y, false) && !self.soil.contains_key(&(x, y));
        let clear = |x: i32, y: i32| (x - 1..=x + 2).all(|a| (y - 1..=y + 1).all(|b| open(a, b)));
        let all = (22..34).flat_map(|y| (30..56).map(move |x| (x, y)));
        all.filter(|t| clear(t.0, t.1)).min_by_key(|t| (t.0 - 44).abs() + (t.1 - 25).abs()).unwrap_or((40, 21))
    }
    /// The night comes, and you weren't there. Nobody minds.
    pub(crate) fn miss_date(&mut self) {
        if let Some(i) = self.date_tonight() {
            self.stats.insert("date_missed".into(), i as u32 + 1);
            self.stats.remove("date_day");
        }
    }

    // ---- the wedding ----
    /// The wedding is to be in so many days, or on the first day after that with no festival on it.
    pub(crate) fn name_the_day(&mut self, n: u32) {
        let busy = |d: u32| DATA.fests.iter().any(|f| f.season as u32 == d / 28 % 4 && f.day == d % 28 + 1);
        let d = (self.day + n..).find(|d| !busy(*d)).unwrap();
        self.stats.insert("wedding_day".into(), d);
    }
    /// They have said yes: asks how soon the wedding is to be.
    pub(crate) fn ask_the_day(&mut self, i: usize) {
        let yes = || vec![say("[love]Then that's the day. I'm going to go and tell everybody. Everybody!")];
        let q = ask(
            "[love]Yes. A hundred times, yes! When?",
            vec![
                reply("In three days. I can't wait.", vec![Effect::Wed(3)], yes()),
                reply("In a week.", vec![Effect::Wed(7)], yes()),
                reply("In two weeks. Let's do it properly.", vec![Effect::Wed(14)], yes()),
            ],
        );
        self.start_quick(i, q)
    }
    /// The script in `events.txt`, with the right two people in it.
    pub(crate) fn wedding_script(&self, s: &[String]) -> Vec<String> {
        let i = (self.stat("fiance").max(1) - 1) as usize;
        let id = &DATA.npcs[i].id;
        let mut v = vec![];
        for l in s {
            match l.as_str() {
                "vows" => told(&mut v, part(&format!("vow.{id}"))),
                "toast" => {
                    let said = part(&format!("toast.{id}"));
                    v.push(format!("place {} 13 8 left", said[0].0));
                    told(&mut v, said)
                }
                "corner" => v.push(format!("narrate There's something new indoors: {}.", self.brings(i).name)),
                l => {
                    let mut w: Vec<&str> = l.split(' ').collect();
                    if w.get(1) == Some(&"spouse") {
                        w[1] = id
                    }
                    v.push(w.join(" "))
                }
            }
        }
        v
    }
    fn brings(&self, i: usize) -> &'static crate::home::Kind {
        kind(&format!("of_{}", DATA.npcs[i].id)).expect("one thing of their own")
    }
    /// Married: they move in, and bring one thing with them.
    pub(crate) fn wed(&mut self) {
        let i = (self.stat("fiance").max(1) - 1) as usize;
        self.p.spouse = Some(i);
        self.min = self.min.max(1290.0);
        for (k, n) in self.npcs.iter_mut().enumerate() {
            n.dating = k == i
        }
        self.stats.insert("wed_on".into(), self.day + 1);
        self.move_in(i)
    }
    fn move_in(&mut self, i: usize) {
        self.flags.insert("moved_in".into());
        let k = self.brings(i);
        let m = self.map(MapId::FarmHouse);
        let (w, h) = (m.w, m.h);
        // against a wall if it can be, and not in the middle of the floor
        let walled = |x: i32, y: i32| k.lies == Lies::Wall || self.map(MapId::FarmHouse).at(x, y - 1).solid();
        let at = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|t| walled(t.0, t.1));
        let piece = at.map(|(x, y)| Piece { kind: k.id.into(), suite: 0, x, y, turn: 0 }).find(|p| self.fits(p).is_ok());
        match piece {
            Some(p) => _ = self.set_piece(p),
            None => self.home.stow((k.id.into(), 0)),
        }
    }

    // ---- afterwards ----
    /// Where a spot is today: the ones in your own house move about with the furniture.
    pub(crate) fn spot_now(&self, s: &str) -> Option<(MapId, i32, i32)> {
        let (x, y) = match s {
            "farmhouse.bed_side" => {
                let beds: Vec<_> = self.home.pieces.iter().filter(|p| matches!(p.def().prop, "bigbed" | "bed")).collect();
                match (beds.iter().find(|p| p.def().prop == "bigbed"), beds.as_slice()) {
                    (Some(b), _) => (b.x + 1, b.y),
                    (None, [_, b, ..]) | (None, [b]) => (b.x, b.y),
                    _ => return resolve_spot("farmhouse.kitchen"),
                }
            }
            "farmhouse.table_side" => self.table_places()[1],
            _ => return resolve_spot(s),
        };
        Some((MapId::FarmHouse, x, y))
    }
    /// A working day in the town, or one at home? They keep their job, and their friends.
    pub fn spouse_works(&self) -> bool {
        matches!(self.weekday(), 0 | 2 | 3 | 4)
    }
    /// Where they are at this time of day, now that they live with you.
    pub(crate) fn spouse_goal(&self, i: usize, now: u32) -> String {
        if let Some(g) = self.inn_goal(i, now) {
            return g;
        }
        let at = |s: &str| s.to_string();
        if now < 400 || now >= 1320 {
            return at("farmhouse.bed_side");
        }
        if now < 510 {
            return at("farmhouse.kitchen");
        }
        if let Some((o, k)) = self.outing(i, now) {
            return format!("{}+{k}", o.spot);
        }
        if self.spouse_works() && now < 1020 {
            if let Some(g) = self.timetable(i, now).filter(|g| !g.contains("bed_") && !g.contains("room_")) {
                return g;
            }
        }
        // round to see their own people, of a Sunday
        if self.weekday() == 6 && (840..990).contains(&now) {
            return at(of(i).kin);
        }
        let indoors = self.raining() || self.season() == 3 && now >= 1020;
        match now {
            _ if indoors => {
                at(if (720..800).contains(&now) || now >= 1200 { "farmhouse.kitchen" } else { "farmhouse.table_side" })
            }
            510..=629 => at("farm.mailbox"),
            630..=749 => at("farm.porch"),
            750..=839 => at("farmhouse.kitchen"),
            840..=959 => at("farm.shrine"),
            960..=1109 => at("farm.porch"),
            _ => at("farmhouse.table_side"),
        }
    }
    /// What a line in `hearts.txt` is for: a time of day at home, rain on the roof, out on the farm, or about town.
    pub(crate) fn wed_tag(&self, i: usize, t: &str) -> bool {
        let m = self.npcs[i].map;
        let home = matches!(m, MapId::Farm | MapId::FarmHouse);
        match t {
            "morn" => home && self.hour() < 11.0,
            "eve" => home && self.hour() >= 17.0,
            "rain" => m == MapId::FarmHouse && self.raining(),
            "farm" => m == MapId::Farm,
            "town" => !home,
            t => panic!("hearts: when is {t:?}?"),
        }
    }
    /// One thing done before breakfast, and on the day itself, something to look forward to.
    pub(crate) fn spouse_helps(&mut self) {
        let Some(i) = self.p.spouse else {
            if self.flag("engaged") && self.stat("wedding_day") == self.day + 1 {
                self.last_summary.notes.push("The wedding is tomorrow.".into())
            }
            return;
        };
        // married before anybody thought of bringing their things
        if !self.flag("moved_in") {
            self.move_in(i)
        }
        let first = &DATA.npcs[i].first;
        if self.years_wed().is_some() {
            self.last_summary.notes.push(format!("It's your wedding anniversary. {} will be home for supper.", first))
        }
        let r = self.rng.below(20);
        let n = self.help_with(r);
        self.last_summary.notes.push(n)
    }
    /// What your husband or wife does on the farm this morning, and the note they leave about it. `r` is a throw out of
    /// a hundred or so; whatever there is no call for falls through to the next job.
    fn help_with(&mut self, r: usize) -> String {
        let i = self.p.spouse.unwrap();
        let first = &DATA.npcs[i].first;
        if r < 8 {
            let dry: Vec<_> = self.soil.iter().filter(|s| s.1.crop.is_some() && !s.1.water).map(|s| *s.0).take(24).collect();
            if !dry.is_empty() {
                self.wet(&dry);
                return format!("{} was up early, and watered {} plants.", first, dry.len());
            }
        }
        if r < 13 && !self.animals.is_empty() {
            for a in &mut self.animals {
                if !a.petted {
                    a.petted = true;
                    a.friend = (a.friend + 8).min(1000)
                }
            }
            return format!("{} has been round to say good morning to all the animals.", first);
        }
        let all = of(i).gifts;
        if all.is_empty() {
            self.p.gold += 200
        } else {
            let (k, n) = all[self.rng.below(all.len())];
            self.give(Stack::new(it(k), n))
        }
        part(&format!("help.{}", DATA.npcs[i].id))[0].1.into()
    }
    /// Is today the day, and how many years is it?
    pub fn years_wed(&self) -> Option<u32> {
        let on = if self.stat("wed_on") > 0 { self.stat("wed_on") } else { self.stat("wedding_day") + 1 };
        let d = (self.day + 1).checked_sub(on)?;
        (on > 1 && self.p.spouse.is_some() && d > 0 && d % 112 == 0).then_some(d / 112)
    }
    /// Home on the evening of the day: a candle, and a few words.
    pub(crate) fn tick_anniversary(&mut self) {
        let (Some(i), Some(n)) = (self.p.spouse, self.years_wed()) else { return };
        if self.p.map != MapId::FarmHouse
            || self.hour() < 18.0
            || self.stat("anniversary") == n
            || self.scene.is_some()
            || self.chat.is_some()
            || self.guest_tonight().is_some()
        {
            return;
        }
        self.stats.insert("anniversary".into(), n);
        let id = &DATA.npcs[i].id;
        let [mine, theirs, _] = self.table_places();
        let mut v = vec![
            "fade out".to_string(),
            "scene farmhouse 9 7".into(),
            format!("place player {} {} right", mine.0, mine.1),
            format!("place {id} {} {} left", theirs.0, theirs.1),
            "sit player".into(),
            format!("sit {id} eat"),
            "night".into(),
            "music wedding".into(),
            "fade in".into(),
            "narrate There's a candle on the table, and the good plates.".into(),
        ];
        let said = part(&format!("year.{id}"));
        told(&mut v, &said[(n > 1) as usize..][..1]);
        v.push(format!("emote {id} ♥"));
        v.push("max stamina 5".into());
        v.push("narrate You sleep better than you used to. You have a little more energy than before.".into());
        v.extend(["fade out", "end"].map(String::from));
        self.add_points(i, 60);
        self.play_hearts("anniversary", v)
    }
    fn play_hearts(&mut self, id: &str, script: Vec<String>) {
        self.p.act = None;
        self.fishing = None;
        self.scene = Some(Scene::new(id, script))
    }
}
