//! The Mausoleum, past the thorns behind Sable's cottage.
use crate::world::*;
use crate::*;

/// What is in the three bowls that somebody left without a lid.
pub const WHISPERS: [&str; 3] = [
    "A boy, very close, and out of breath.\n\n'It was me that ate the harvest cake. All of it. I said that it was the dog. His name's Biscuit, and he got no supper. I'm going to be good for the rest of my life. I'm Barnaby.'",
    "A boy, so quiet that you have to hold your own breath.\n\n'Everybody shouts, and I don't like it. I think that I came out wrong. I like the bees. They don't look at you. ...It's Oswin. That's all. Thank you.'",
    "A girl. She's trying not to laugh.\n\n'I'm going to swim to the Teeth tomorrow, before breakfast, to see if there are mermaids. I can nearly swim. You've got to promise not to tell my mother. You're not allowed to tell.'",
];
impl World {
    fn bowl_leg(&self) -> bool {
        self.errands.get("whispers").is_some_and(|e| e.0 == 0)
    }
    /// An ear to one of the bowls.
    pub(crate) fn hear_bowl(&mut self, k: usize) {
        if k >= 3 {
            return self.hear_last();
        }
        self.ev.push(Ev::Note(WHISPERS[k].into()));
        self.sfx("page");
        if self.bowl_leg() && self.flags.insert(format!("bowl{k}")) {
            self.count("bowls_heard", 1)
        }
    }
    /// The one with a label tied to it, and then, once a day, somewhere to put down whatever you are carrying.
    fn hear_last(&mut self) {
        if !self.flag("hush_done") {
            return self.toast("There's a label tied round this one, with your name on it. The lid won't move. Not yet.");
        }
        if self.flags.insert("odile_heard".into()) {
            self.sfx("magic");
            return self.ev.push(Ev::Note(format!(
                "You know the voice. You've only ever seen it in handwriting.\n\n'I know that there's nobody behind the wall now. I've come anyway. There's a baby in Saltreach. I held it for an hour this morning, and I told it about honey. They've called it {}.'\n\n'I'm going to leave it the farm. I shan't tell a soul. I don't want it to come because it ought to. I want it to come when it has had enough of everywhere else.'\n\n'If that's you, and you're listening: hello. Mind the third stair.'",
                self.p.name
            )));
        }
        if self.stat("bowl_day") == self.day {
            return self.toast("You've told it already. It hasn't forgotten.");
        }
        self.stats.insert("bowl_day".into(), self.day);
        self.p.stamina = (self.p.stamina + 40.0).min(self.p.max_stamina);
        self.sfx("heart");
        self.toast("You tell the bowl about your day. It weighs less on the way out. +40 stamina")
    }
    /// Searches the Listener's seat, where a hatpin has been lying.
    pub(crate) fn hear_seat(&mut self) {
        if self.flag("hush_done") {
            return self.toast("The Listener's seat. There's a cushion on it, and a card: 'THURSDAYS. Knock. S.'");
        }
        if self.p.count(it("hatpin")) > 0 || self.flag("hatpin") {
            return self.toast(
                "A stone seat, behind a wall with holes in it. You could hear everything from here, and nobody would see you.",
            );
        }
        let s = Stack::new(it("hatpin"), 1);
        if !self.p.has_room(&s) {
            return self.toast("Your bag is full.");
        }
        self.give(s);
        self.flags.insert("hatpin".into());
        self.sfx("pickup");
        self.toast("A stone seat, behind a wall with holes in it. Something silver is stuck in the cushion.")
    }
}
