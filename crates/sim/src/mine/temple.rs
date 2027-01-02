//! The hall of the Keepers Below: one floor of the mine that somebody built, always the same one in the same town.
use super::*;

/// What the three tablets say, once somebody has taught you to read them.
pub const TABLETS: [&str; 3] = [
    "'Each of us carries one lamp. When one burns low, her neighbour tips a little in. Nobody asks how much she has left.'",
    "'Whoever is tired lifts the bell. Whoever takes the bell takes her lamp.'",
    "'We don't fight the dark. We take turns with it.'",
];

impl World {
    /// Below the last stop before the seventies, and not on a lift.
    pub fn temple_floor(&self) -> u32 {
        [61, 62, 63, 64, 66, 67, 68, 69][Rng::mix(&[self.seed, 0x7e3]).below(8)]
    }
    /// Is the altar bare?
    pub fn bell_taken(&self) -> bool {
        self.p.count(it("quiet_bell")) > 0 || self.errand_done("temple")
    }
    fn temple_leg(&self) -> Option<u32> {
        self.errands.get("temple").map(|e| e.0)
    }
    pub(crate) fn see_temple(&mut self) {
        if self.flags.insert("temple_seen".into()) {
            self.ev.push(Ev::Note(
                "The rock stops. In front of you there's a wide hall, with a floor that somebody laid by hand.\n\nTwo rows of stone women are looking at you. Every one of them is holding a lamp.".into(),
            ))
        }
    }
    /// Looks at a tablet. It counts towards the job only while that is what you are down here for.
    pub(crate) fn read_tablet(&mut self, k: usize) {
        let k = k % 3;
        self.ev.push(Ev::Note(if self.temple_leg().is_none() && !self.errand_done("temple") {
            "Somebody cut these letters very carefully. You can't make them out, but there may be somebody who can.".into()
        } else {
            TABLETS[k].into()
        }));
        if self.temple_leg() == Some(0) && self.flags.insert(format!("tablet{k}")) {
            self.count("temple_read", 1);
            self.sfx("page")
        }
    }
    /// Takes the bell, if you know whose it is.
    pub(crate) fn touch_altar(&mut self) {
        if self.bell_taken() {
            return self.toast("There's a round mark in the dust, where the bell used to be.");
        }
        if self.temple_leg() != Some(2) {
            return self.toast("A small bronze bell. It doesn't feel right to take it without knowing whose it is.");
        }
        let s = Stack::new(it("quiet_bell"), 1);
        if !self.p.has_room(&s) {
            return self.toast("Your bag is full.");
        }
        self.give(s);
        self.sfx("magic");
        self.toast("You lift the bell. It doesn't make a sound, and it's warm.")
    }
    /// A hand on the bell, on the way down.
    pub(crate) fn touch_bell(&mut self) {
        if self.flag("quiet_bell") && self.stat("bell_day") != self.day {
            self.stats.insert("bell_day".into(), self.day);
            self.p.health = (self.p.health + 15.0).min(self.p.max_health);
            self.p.stamina = (self.p.stamina + 15.0).min(self.p.max_stamina);
            self.toast("The bell is warm under your hand. +15 health, +15 stamina")
        }
    }
}

/// A nave with a row of columns and a row of keepers down each side, and the altar at the head of it.
pub(super) fn hall() -> (Map, (i32, i32)) {
    let mut m = Map::blank(MapId::Mine, 31, 24, G::CaveWall);
    m.biome = 3;
    m.style = "temple".into();
    m.rect(3, 5, 25, 16, G::CaveFloor);
    // where the roof has come in
    for (x, y, w, h) in [(24, 17, 4, 4), (26, 15, 2, 2), (3, 19, 3, 2), (3, 18, 1, 1), (22, 20, 2, 1)] {
        m.rect(x, y, w, h, G::CaveWall)
    }
    let start = (4, 5);
    m.set(4, 4, G::CaveFloor);
    m.warps.push(Warp { x: 4, y: 4, to: MapId::Mountain, tx: 33, ty: 11 });
    m.prop("mineexit", 4, 4, 1, 1, false);
    m.prop("bellshrine", 14, 6, 3, 2, true);
    for y in [9, 13, 17] {
        for x in [11, 19] {
            m.prop("column", x, y, 1, 1, true).var = if (x, y) == (19, 17) { 1 } else { 0 };
        }
        for x in [7, 22] {
            m.prop("keeper", x, y - 1, 2, 1, true);
        }
    }
    for (k, (x, y)) in [(8, 5), (21, 5), (14, 19)].into_iter().enumerate() {
        m.prop("tablet", x, y, 2, 1, true).var = k as u32
    }
    (m, start)
}
