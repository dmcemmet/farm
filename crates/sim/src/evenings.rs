//! What there is to do of an evening once the days are in order: a neighbour to supper, a turn at the mine gate, a few of
//! Silas's lamps. And a desk at the back of the school. `data/evenings.txt`.
use crate::data::*;
use crate::event::Scene;
use crate::lamps::{DUSK, ROUTE};
use crate::map::*;
use crate::world::*;
use std::sync::LazyLock;

/// Both languages in one file; `lang.rs` reads the Polish half.
pub const SCRIPT: &str = include_str!("../data/evenings.txt");
/// The evening for it.
pub const SUPPER: usize = 2;
/// Lamps that earn you your share of the night's pay.
pub const SHARE: u32 = 8;
/// How close somebody must be before they ask themselves to supper.
const CLOSE: i32 = 4;
const TURNS: u32 = 8;
const LESSONS: u32 = 10;

/// Two children from the new houses, and where they sit: name, tile.
pub const PUPILS: [(&str, (i32, i32)); 2] = [("lottie", (8, 9)), ("wilf", (13, 9))];
const ASIDE: [[&str; 3]; 2] = [
    [
        "I've got my own desk. It's got a lid. I keep an onion in it.",
        "At home you could see fish out of the window. Here it's only sky.",
        "Liss says that you did our roof. It's a good roof. It doesn't do anything.",
    ],
    [
        "I'm Wilf. I can count up to the boats.",
        "Mister Thorne says my name on the roll every day, and I say 'Here'. It's my favourite bit.",
        "I've lent Pim my frog. He's got to give it back by Friday.",
    ],
];

/// Who says it (or `*`), and what.
type Said = (&'static str, &'static str);
static PARTS: LazyLock<Vec<(&'static str, Vec<Said>)>> = LazyLock::new(|| {
    let mut v: Vec<(&str, Vec<Said>)> = vec![];
    for l in SCRIPT.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(h) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            v.push((h, vec![]));
            continue;
        }
        let said = l.split_once(" = ").and_then(|(e, _)| e.split_once(": ")).unwrap_or_else(|| panic!("evenings: {l}"));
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
pub fn part(id: &str) -> Option<&'static [Said]> {
    PARTS.iter().find(|p| p.0 == id).map(|p| p.1.as_slice())
}
fn told(v: &mut Vec<String>, said: &[Said]) {
    for (who, l) in said {
        v.push(match *who {
            "*" => format!("narrate {l}"),
            w => format!("say {w} {l}"),
        })
    }
}

impl World {
    // ---- supper ----
    /// Who has asked themselves to supper tonight.
    pub fn guest_tonight(&self) -> Option<usize> {
        (self.stat("supper_day") == self.day + 1).then(|| self.stat("supper_guest") as usize).filter(|i| !self.npc_hidden(*i))
    }
    /// Every other week, on the Monday: somebody writes to ask if you're in on Wednesday.
    pub(crate) fn supper_post(&mut self) {
        if self.weekday() != 0 || self.year() < 2 || (self.day / 7) % 2 != 0 || self.stage("hearth") != crate::works::Stage::Done
        {
            return;
        }
        let mut v: Vec<usize> = (0..DATA.npcs.len())
            .filter(|i| {
                let n = &DATA.npcs[*i];
                self.npcs[*i].hearts() as i32 >= CLOSE
                    && self.p.spouse != Some(*i)
                    && !self.npc_hidden(*i)
                    && part(&format!("supper.{}", n.id)).is_some()
            })
            .collect();
        // whoever has been the fewest times, and then the luck of the post
        let been = |i: &usize| self.stat(&format!("supper_{}", DATA.npcs[*i].id));
        let Some(few) = v.iter().map(been).min() else { return };
        v.retain(|i| been(i) == few);
        let i = v[self.rng.below(v.len())];
        self.stats.insert("supper_guest".into(), i as u32);
        self.stats.insert("supper_day".into(), self.day + SUPPER as u32 + 1);
        self.ask_to_supper(i)
    }
    /// What would go on the table: what they love, if you have it with you, or else the best of what there is.
    pub fn supper_dish(&self, i: usize) -> Option<ItemId> {
        let n = &DATA.npcs[i];
        self.p
            .inv
            .iter()
            .flatten()
            .filter(|s| s.id.def().cat == Cat::Dish)
            .max_by_key(|s| (!n.hates.contains(&s.id), n.loves.contains(&s.id), n.likes.contains(&s.id), s.id.def().price))
            .map(|s| s.id)
    }
    /// Starts the supper, if this is the evening, you are at home and there is something to put on the table.
    pub(crate) fn tick_supper(&mut self) {
        if self.p.map != MapId::FarmHouse
            || self.hour() < 18.0
            || self.hour() >= 23.0
            || self.scene.is_some()
            || self.fest.is_some()
        {
            return;
        }
        let Some(i) = self.guest_tonight() else { return };
        let Some(dish) = self.supper_dish(i) else {
            if self.stat("supper_told") != self.day + 1 {
                self.stats.insert("supper_told".into(), self.day + 1);
                self.toast(format!("{} is coming to supper. There ought to be something cooked in your bag.", DATA.npcs[i].first))
            }
            return;
        };
        self.stats.remove("supper_day");
        self.count(&format!("supper_{}", DATA.npcs[i].id), 1);
        self.count("suppers", 1);
        self.p.take(dish, 1);
        self.add_points(
            i,
            match (DATA.npcs[i].loves.contains(&dish), DATA.npcs[i].likes.contains(&dish)) {
                (true, _) => 90,
                (_, true) => 70,
                _ => 50,
            },
        );
        self.p.stamina = (self.p.stamina + 60.0).min(self.p.max_stamina);
        let late = self.min.max(1230.0);
        self.play("supper", self.supper(i, dish));
        self.min = self.min.max(late)
    }
    /// Writes the scene for a supper with somebody, round the table as it stands in your house.
    fn supper(&self, i: usize, dish: ItemId) -> Vec<String> {
        let n = &DATA.npcs[i];
        let said = part(&format!("supper.{}", n.id)).unwrap_or(&[]);
        let mut v: Vec<String> = ["fade out", "scene farmhouse 9 7", "place player 7 8 down"].map(String::from).into();
        v.push(format!("place {} 8 10 up", n.id));
        v.extend(["night", "fade in", "sfx door"].map(String::from));
        v.push(format!("move {} 8 9", n.id));
        told(&mut v, &said[..1]);
        v.push("fade out".into());
        let [mine, theirs, third] = self.table_places();
        v.push(format!("place player {} {} right", mine.0, mine.1));
        v.push(format!("place {} {} {} left", n.id, theirs.0, theirs.1));
        v.push(format!("act {} eat left", n.id));
        if let Some(s) = self.p.spouse {
            let s = &DATA.npcs[s].id;
            v.push(format!("place {s} {} {} right", third.0, third.1));
            v.push(format!("act {s} eat right"))
        }
        v.extend([
            "fade in".into(),
            "wait 0.6".into(),
            format!("narrate Supper is {}. There's enough to go round.", dish.def().name),
        ]);
        told(&mut v, &said[1..]);
        v.push(format!("emote {} ♥", n.id));
        v.push(format!(
            "narrate {}",
            [
                "You wash, and they dry. Afterwards you find things in the wrong cupboard for a week.",
                "The candle goes down by about an inch. Nobody looks at the clock.",
                "You walk them as far as the gate with a lamp, and then a bit further.",
                "When the door has shut, the house goes on being warm for some time.",
            ][self.stat("suppers") as usize % 4]
        ));
        v.extend(["fade out", "place player 8 8 down", "end"].map(String::from));
        v
    }

    // ---- the gate ----
    /// Is tonight a night for sitting by the bell?
    pub fn gate_turn(&self) -> bool {
        self.flag("quiet_bell") && self.hour() >= 20.0 && self.stat("gate_week") != self.day / 7 + 1
    }
    /// A turn at the temple gate with the bell, and whoever happens to come by.
    pub(crate) fn sit_by_bell(&mut self) {
        self.stats.insert("gate_week".into(), self.day / 7 + 1);
        let k = self.stat("gate_turns") % TURNS + 1;
        self.count("gate_turns", 1);
        let said = part(&format!("gate.{k}")).unwrap();
        let mut v: Vec<String> = ["fade out", "scene mountain 34 12", "place player 34 11 down", "night", "fade in", "wait 0.8"]
            .map(String::from)
            .into();
        let mut here = vec![];
        for s in said {
            if s.0 != "*" && !here.contains(&s.0) {
                here.push(s.0);
                v.push(format!("place {} 37 15 left", s.0));
                v.push(format!("move {} 36 12", s.0));
                v.push(format!("face {} left", s.0))
            }
            told(&mut v, std::slice::from_ref(s))
        }
        v.extend(
            [
                "wait 0.6",
                "narrate At the end of your turn you hang up the lamp for whoever is next. Nothing has happened. That's what it's for.",
                "fade out",
                "end",
            ]
            .map(String::from),
        );
        self.p.essence += 5;
        for w in here {
            self.add_points(npc_ix(w).unwrap(), 30)
        }
        self.min = (self.min + 90.0).min(1500.0);
        self.play("gate", v)
    }

    // ---- lamps ----
    /// The lamp on this tile, if Silas would be glad of it.
    pub fn lamp_for_me(&self, t: (i32, i32)) -> Option<usize> {
        if self.p.map != MapId::Town || !self.flag("rounds") || self.min < DUSK || self.fest.is_some() {
            return None;
        }
        let k = ROUTE.iter().position(|p| *p == t)?;
        (self.street_lamp(t.0, t.1) == (true, false)).then_some(k)
    }
    /// Lights one of Silas's lamps for him. Enough of them in an evening and he notices.
    pub(crate) fn light_lamp(&mut self, k: usize) {
        if Some(k) == self.last_of_round() {
            return self.toast("It's the last one of the round. Silas likes to do that one himself.");
        }
        self.lit_by_hand(k);
        self.sfx("lamp");
        if self.stat("lamps_day") != self.day + 1 {
            self.stats.insert("lamps_day".into(), self.day + 1);
            self.stats.remove("lamps_lit");
        }
        self.count("lamps_lit", 1);
        if self.stat("lamps_lit") != SHARE {
            return;
        }
        self.count("rounds", 1);
        self.p.gold += 200;
        self.sfx("coin");
        self.add_points(npc_ix("silas").unwrap(), 30);
        self.toast(
            [
                "That's eight. Silas lifts his hat to you from the top of the ladder. 200g is your share.",
                "That's eight. A window opens, and somebody says, 'You're early tonight!' 200g is your share.",
                "That's eight. You can tell which ones are yours. They lean a bit. 200g is your share.",
            ][self.stat("rounds") as usize % 3],
        )
    }

    // ---- school ----
    /// Percival is at his desk, and there are children at theirs.
    pub fn in_class(&self) -> bool {
        self.min < 810.0
            && npc_ix("percival").is_some_and(|i| {
                let n = &self.npcs[i];
                n.map == MapId::School && n.goal == "school.desk" && n.path.is_empty() && !self.npc_hidden(i)
            })
    }
    /// The children from Reedmere: who, where, and which way they're looking.
    pub fn pupils(&self) -> impl Iterator<Item = (usize, &'static str, (i32, i32))> {
        let here = self.flag("reed_pupils") && self.in_class() && self.min > 510.0;
        PUPILS.iter().enumerate().filter(move |_| here).map(|(k, p)| (k, p.0, p.1))
    }
    pub(crate) fn pupil_near(&self, t: (i32, i32)) -> Option<usize> {
        (self.p.map == MapId::School)
            .then(|| self.pupils().find(|p| p.2 == t || (p.2 .0, p.2 .1 - 1) == t))
            .flatten()
            .map(|p| p.0)
    }
    pub(crate) fn ask_pupil(&mut self, k: usize) {
        let n = self.stat("pupils_said");
        self.count("pupils_said", 1);
        self.ev.push(Ev::Guest(PUPILS[k].0, ASIDE[k][n as usize % 3].into()))
    }
    /// You've sat down at a desk. If there's a lesson going on, you're in it.
    pub(crate) fn lesson_begins(&mut self) {
        if self.p.map != MapId::School || !self.in_class() || self.min < 510.0 || self.stat("lesson_week") == self.day / 7 + 1 {
            return;
        }
        let kids = ["pim", "poppy", "finn"].map(|k| npc_ix(k).unwrap());
        if kids.iter().any(|i| self.npc_hidden(*i) || self.npcs[*i].map != MapId::School || !self.npcs[*i].path.is_empty()) {
            return;
        }
        self.stats.insert("lesson_week".into(), self.day / 7 + 1);
        let k = self.stat("lessons");
        self.count("lessons", 1);
        let t = self.p.tile();
        let seated = |v: &mut Vec<String>, who: &str, (x, y): (i32, i32)| {
            v.push(format!("place {who} {x} {y} up"));
            v.push(format!("act {who} learn up"))
        };
        let at = |i: usize| self.npcs[i].tile();
        let mut v: Vec<String> = vec![format!("scene school {} {}", t.0, t.1), format!("place player {} {} up", t.0, t.1)];
        let (px, py) = at(npc_ix("percival").unwrap());
        v.push(format!("place percival {px} {py} down"));
        for i in kids {
            seated(&mut v, &DATA.npcs[i].id, at(i))
        }
        for (_, who, p) in self.pupils() {
            seated(&mut v, who, p)
        }
        v.push("look 8 4".into());
        v.push("wait 0.6".into());
        told(&mut v, part(&format!("school.{}", k % LESSONS + 1)).unwrap());
        v.push("end".into());
        // a little of everything, one thing at a time
        self.xp(k as usize % 5, 40);
        self.add_points(npc_ix("percival").unwrap(), 20);
        self.play("lesson", v)
    }

    /// A scene put together on the spot.
    fn play(&mut self, id: &str, script: Vec<String>) {
        self.p.act = None;
        self.fishing = None;
        self.scene = Some(Scene::new(id, script))
    }
}
