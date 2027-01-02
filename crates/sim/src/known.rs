//! What you have found out about everybody so far. Their stories come a piece at a time, and not always in order, so each
//! piece is a line that can stand beside any other; the lines are kept in the order they are best read.
use crate::data::*;
use crate::world::*;
use std::sync::LazyLock;

enum When {
    /// So many chapters of their story heard; kept with the name of the count.
    Chapter(String, u32),
    Flag(String),
    Quest(String),
}
/// Something you can find out about somebody: a line of `known.txt`.
pub struct Fact {
    pub id: &'static str,
    pub who: usize,
    when: When,
    pub text: &'static str,
}
/// All of them, in the order that somebody's page shows them.
pub static KNOWN: LazyLock<Vec<Fact>> = LazyLock::new(|| {
    script(include_str!("../data/known.txt"))
        .map(|l| {
            let (id, text) = l.split_once('|').unwrap();
            let (n, when) = id.split_once('.').unwrap();
            let who = npc_ix(n).unwrap_or_else(|| panic!("known: nobody called {n}"));
            let when = match when.split_once('.') {
                Some(("f", f)) => When::Flag(f.into()),
                Some(("q", q)) => When::Quest(q.into()),
                _ => When::Chapter(format!("tale_{who}"), when.parse().unwrap_or_else(|_| panic!("known: {id}"))),
            };
            Fact { id, who, when, text }
        })
        .collect()
});

impl World {
    fn found_out(&self, f: &Fact) -> bool {
        match &f.when {
            When::Chapter(k, n) => self.stat(k) >= *n,
            When::Flag(k) => self.flag(k),
            When::Quest(q) => self.quests_done.contains(q),
        }
    }
    /// Somebody's story as far as you know it.
    pub fn story_of(&self, i: usize) -> Vec<&'static str> {
        KNOWN.iter().filter(|f| f.who == i && self.found_out(f)).map(|f| f.text).collect()
    }
    /// Write down what is new, and say so about people you've met.
    pub(crate) fn note_down(&mut self) {
        for f in KNOWN.iter() {
            if self.npcs[f.who].met && self.found_out(f) && self.noted.insert(f.id.into()) && self.fresh.insert(f.who) {
                self.ev.push(Ev::Learned(f.who))
            }
        }
    }
}
