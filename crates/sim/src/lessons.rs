//! Recipes that people pass on: in conversation, or written out on a card and sold.
use crate::data::*;
use crate::world::*;

const SCRIPT: &str = include_str!("../data/lessons.txt");

/// What somebody says as they hand a recipe over.
pub fn lesson(recipe: &str) -> Option<&'static str> {
    let mut on = false;
    SCRIPT.lines().find_map(|l| {
        if let Some(s) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            on = s == recipe;
            None
        } else {
            l.split_once(" = ").filter(|_| on && !l.starts_with('#')).map(|p| p.0)
        }
    })
}

/// Things of Odile's that somebody has been looking after: who, what, and the flag once you have it back.
pub const LOANS: [(&str, &str, &str); 2] = [("maren", "rod", "got_rod"), ("greta", "sword", "got_sword")];

impl World {
    /// Give back what this person has of Odile's. True if they had something and you could carry it.
    pub(crate) fn hand_back(&mut self, npc: usize) -> bool {
        let Some((_, tool, flag)) = LOANS.iter().find(|l| l.0 == DATA.npcs[npc].id) else { return false };
        let s = Stack::new(it(tool), 1);
        // nobody needs a sword until the mine is open
        if self.flag(flag) || *tool == "sword" && !self.flag("mine_open") || !self.p.has_room(&s) {
            return false;
        }
        if let Some(l) = lesson(tool) {
            self.say(npc, l)
        }
        self.flags.insert((*flag).into());
        self.give(s);
        self.check_quests();
        true
    }
    /// Something this person knows how to make and hasn't told you yet.
    pub(crate) fn untold(&self, npc: usize) -> Option<&'static Recipe> {
        DATA.recipes.iter().find(
            |r| matches!(r.unlock, Unlock::Heart(n, h) if n == npc && self.npcs[n].hearts() >= h && !self.known.contains(r.out.key())),
        )
    }
    pub(crate) fn tell(&mut self, npc: usize, r: &Recipe) {
        if let Some(l) = lesson(r.out.key()) {
            self.say(npc, l)
        }
        self.learn(r.out)
    }
    pub fn learn(&mut self, id: ItemId) {
        if self.known.insert(id.key().into()) {
            self.sfx("quest");
            self.toast(format!("Learned: {}", id.def().name))
        }
    }
    /// The cards a shop has that you haven't bought.
    pub(crate) fn cards(&self, shop: &str) -> impl Iterator<Item = (Stack, i64)> + '_ {
        let shop = shop.to_string();
        DATA.recipes.iter().filter_map(move |r| match &r.unlock {
            Unlock::Card(s, p) if *s == shop && !self.known.contains(r.out.key()) => {
                Some((Stack { of: Some(r.out), ..Stack::new(it("recipe_card"), 1) }, *p as i64))
            }
            _ => None,
        })
    }
}
