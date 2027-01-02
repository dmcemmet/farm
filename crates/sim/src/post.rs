//! The post: letters to the farm, birthday cards from it, and the calendar that says when to send one.
use crate::data::*;
use crate::map::MapId;
use crate::npc::split_mood;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// Both languages in one file; `lang.rs` reads the Polish half.
pub const SCRIPT: &str = include_str!("../data/letters.txt");
/// What a card and its stamp cost.
pub const STAMP: i64 = 20;
/// What a card is worth to whoever gets it: less than a present of any kind on the day.
pub const CARD: i32 = 10;
/// The fronts to choose from.
pub const FRONTS: [&str; 5] = ["Wild Flowers", "The Long Lantern", "A Cake", "A Gull", "The Farm"];
/// Letters kept before the oldest goes on the fire.
const KEPT: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq)]
enum When {
    Day(u32),
    Hearts(u32),
    Eve(&'static str),
    Thanks,
    Said,
    /// Somebody would like to be asked to supper.
    Supper,
}
/// A letter as written in `letters.txt`. One that has come is a `Mail`.
pub struct Letter {
    pub id: &'static str,
    from: Option<usize>,
    when: When,
    gift: Option<(ItemId, u32)>,
    pub lines: Vec<&'static str>,
}

static LETTERS: LazyLock<Vec<Letter>> = LazyLock::new(|| {
    let mut v: Vec<Letter> = vec![];
    for l in SCRIPT.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some((words, _)) = l.split_once(" = ") {
            v.last_mut().unwrap().lines.push(words);
            continue;
        }
        let (id, rest) = l.strip_prefix('[').and_then(|l| l.split_once("] ")).unwrap_or_else(|| panic!("bad letter: {l}"));
        let f: Vec<&str> = rest.split(" | ").collect();
        let (when, arg) = f[1].split_once(':').unwrap_or((f[1], ""));
        v.push(Letter {
            id,
            from: npc_ix(f[0]),
            when: match when {
                "day" => When::Day(arg.parse().unwrap()),
                "hearts" => When::Hearts(arg.parse().unwrap()),
                "fest" => When::Eve(arg),
                "thanks" => When::Thanks,
                "said" => When::Said,
                "supper" => When::Supper,
                _ => panic!("bad letter: {l}"),
            },
            gift: f[2].split_once(':').map(|(i, n)| (it(i), n.parse().unwrap())),
            lines: vec![],
        })
    }
    v
});

/// A letter in the box on the farm.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mail {
    pub from: usize,
    /// The day it came.
    pub day: u32,
    /// Which letter it is, by its place in the script's own numbering of that name.
    pub id: String,
    pub nth: usize,
    pub gift: Option<Stack>,
    pub read: bool,
}
impl Mail {
    pub fn lines(&self) -> &'static [&'static str] {
        LETTERS.iter().filter(|l| l.id == self.id).nth(self.nth).map_or(&[], |l| &l.lines)
    }
}

/// A card on its way, or on somebody's shelf until tomorrow.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub to: usize,
    /// The birthday it is for.
    pub day: u32,
    pub front: usize,
    /// They have thanked you in person.
    pub told: bool,
}

/// Everything to do with the post: what has come, and what is on its way.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Post {
    pub mail: Vec<Mail>,
    /// Written, stamped, and still in the postman's bag.
    #[serde(default)]
    bag: Vec<Mail>,
    pub cards: Vec<Card>,
    /// Letters that only ever come once, and have.
    came: std::collections::BTreeSet<String>,
    /// Festivals somebody has told you about.
    pub heard: std::collections::BTreeSet<String>,
}

/// Something written on a day of the calendar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Birthday(usize),
    Festival(usize),
}

impl World {
    pub fn unread(&self) -> usize {
        self.post.mail.iter().filter(|m| !m.read || m.gift.is_some()).count()
    }
    /// Days until somebody's next birthday; 0 is today.
    pub fn until_birthday(&self, i: usize) -> u32 {
        let (s, d) = DATA.npcs[i].birthday;
        (s as u32 * 28 + d - 1 + 112 - self.day % 112) % 112
    }
    /// Whether you know when their birthday is.
    pub fn knows_birthday(&self, i: usize) -> bool {
        self.npcs[i].met && !self.npc_hidden(i) && !matches!(DATA.npcs[i].id.as_str(), "isolde" | "vesper")
    }
    pub fn hear_of(&mut self, fest: &str) {
        self.post.heard.insert(fest.into());
    }
    /// What the calendar says about a day of the year.
    pub fn marks(&self, season: usize, dom: u32) -> Vec<Mark> {
        let on = (season, dom);
        let fests = DATA.fests.iter().enumerate().filter(|(_, f)| (f.season, f.day) == on && self.post.heard.contains(&f.id));
        let folk = (0..DATA.npcs.len()).filter(|i| DATA.npcs[*i].birthday == on && self.knows_birthday(*i));
        fests.map(|(i, _)| Mark::Festival(i)).chain(folk.map(Mark::Birthday)).collect()
    }
    /// The card on its way to somebody, if there is one.
    pub fn card_to(&self, i: usize) -> Option<&Card> {
        self.post.cards.iter().find(|c| c.to == i && c.day >= self.day)
    }
    /// Cards are taken the day before, and only then.
    pub fn send_card(&mut self, i: usize, front: usize) -> bool {
        if !self.knows_birthday(i) || self.until_birthday(i) != 1 || self.card_to(i).is_some() {
            self.sfx("deny");
            return false;
        }
        if self.p.gold < STAMP {
            self.toast("You can't afford that.");
            self.sfx("deny");
            return false;
        }
        self.p.gold -= STAMP;
        self.post.cards.push(Card { to: i, day: self.day + 1, front, told: false });
        self.count("cards", 1);
        self.sfx("stamp");
        self.toast(format!("The card will reach {} in the morning.", DATA.npcs[i].first));
        true
    }
    /// Opens a letter. One about a festival puts it in your calendar.
    pub fn read_letter(&mut self, k: usize) {
        let Some(m) = self.post.mail.get_mut(k) else { return };
        m.read = true;
        let id = m.id.clone();
        if let Some(When::Eve(f)) = LETTERS.iter().find(|l| l.id == id).map(|l| l.when) {
            self.hear_of(f)
        }
    }
    /// Takes out what came with a letter.
    pub fn take_enclosed(&mut self, k: usize) {
        let Some(s) = self.post.mail.get(k).and_then(|m| m.gift.clone()) else { return };
        if !self.p.has_room(&s) {
            return self.toast("Your bag is full.");
        }
        self.post.mail[k].gift = None;
        self.give(s);
        self.sfx("pickup")
    }
    fn letter(&mut self, id: &str, nth: usize, from: usize) {
        let gift = LETTERS.iter().filter(|l| l.id == id).nth(nth).and_then(|l| l.gift).map(|(i, n)| Stack::new(i, n));
        self.post.mail.insert(0, Mail { from, day: self.day, id: id.into(), nth, gift, read: false });
        while self.post.mail.len() > KEPT {
            let Some(k) = self.post.mail.iter().rposition(|m| m.read && m.gift.is_none()) else { break };
            self.post.mail.remove(k);
        }
    }
    /// Somebody asks themselves to supper. It comes with the morning's post.
    pub(crate) fn ask_to_supper(&mut self, from: usize) {
        let n = LETTERS.iter().filter(|l| l.when == When::Supper).count();
        let k = self.rng.below(n);
        self.letter("supper", k, from);
        // it travels with the rest of the morning's post
        let m = self.post.mail.remove(0);
        self.post.bag.push(m)
    }
    /// The morning's round: cards to the town, and letters to the farm.
    pub(crate) fn postman(&mut self) {
        let before = self.post.mail.len();
        let today = self.day;
        for c in self.post.cards.clone() {
            let name = &DATA.npcs[c.to].first;
            if c.day == today {
                self.add_points(c.to, CARD);
                self.last_summary.notes.push(format!("Your card has reached {name}."))
            } else if c.day < today {
                let n = LETTERS.iter().filter(|l| l.when == When::Thanks).count();
                self.letter("thanks", (today as usize + c.to) % n, c.to)
            }
        }
        self.post.cards.retain(|c| c.day >= today);
        let tomorrow = ((((today + 1) / 28) % 4) as usize, (today + 1) % 28 + 1);
        let mut friendly = false;
        for l in LETTERS.iter() {
            let Some(from) = l.from.filter(|i| !self.npc_hidden(*i)) else { continue };
            let come = match l.when {
                When::Day(n) => today + 1 >= n && !self.post.came.contains(l.id),
                // no more than one of these a day
                When::Hearts(n) => !friendly && self.npcs[from].hearts() >= n && !self.post.came.contains(l.id),
                When::Eve(f) => DATA.fests.iter().any(|d| d.id == f && (d.season, d.day) == tomorrow),
                When::Thanks | When::Said | When::Supper => false,
            };
            if come {
                friendly |= matches!(l.when, When::Hearts(_));
                self.post.came.insert(l.id.into());
                self.letter(l.id, 0, from)
            }
        }
        // all of it goes in the bag, until he gets here
        let new = self.post.mail.split_off(before.min(self.post.mail.len()));
        self.post.bag.extend(new)
    }
    /// The postman has got as far as the box, or is so late that it must have come while nobody was looking.
    pub(crate) fn tick_post(&mut self) {
        if self.post.bag.is_empty() {
            return;
        }
        let here = npc_ix("rufus").is_some_and(|i| {
            let n = &self.npcs[i];
            n.goal == "farm.mailbox" && n.map == MapId::Farm && n.path.is_empty()
        });
        if here || self.min > 570.0 {
            self.deliver();
            if here {
                self.sfx("page");
                self.toast("The postman's been. There's something in your mailbox.")
            }
        }
    }
    fn deliver(&mut self) {
        let bag = std::mem::take(&mut self.post.bag);
        self.post.mail.extend(bag);
        while self.post.mail.len() > KEPT {
            self.post.mail.remove(0);
        }
    }
    /// The morning's round on its own, for pictures and tests.
    pub fn morning_post(&mut self) {
        self.postman();
        self.deliver()
    }
    /// What somebody says on their birthday, if your card came.
    pub(crate) fn thanks_for_card(&mut self, i: usize) -> Option<&'static str> {
        let day = self.day;
        let c = self.post.cards.iter_mut().find(|c| c.to == i && c.day == day && !c.told)?;
        c.told = true;
        let v: Vec<_> = LETTERS.iter().filter(|l| l.when == When::Said).collect();
        Some(v[(day as usize + i) % v.len()].lines[0])
    }
}

/// Every line in Polish and English, for the catalogue.
pub fn pairs() -> impl Iterator<Item = (&'static str, &'static str)> {
    SCRIPT
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once(" = "))
        .map(|(e, t)| (split_mood(e).1, split_mood(t).1))
}
