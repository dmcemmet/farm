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

impl World {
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
