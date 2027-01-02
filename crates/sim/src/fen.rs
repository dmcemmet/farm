//! Reedmere. All winter the fen is frozen: you can walk on it, cut it into blocks, and fish through the holes you leave.
use crate::data::*;
use crate::map::*;
use crate::world::*;

/// What the ice costs to cut, in strength.
const SAW: f32 = 5.0;

/// What it says on the post by each house, in the order of `fen::HOUSES`.
const POSTS: [&str; 9] = [
    "SALLOW. Hobb and Bess, and Wil, and his gran. Underneath somebody has painted, very small: 'Mind the gap.'",
    "WITHY. Joan and Peter, and three girls. 'They all sang, and never the same thing.'",
    "OAKE. Three. 'The best cook in Reedmere, and two people who weren't.'",
    "DUNNOCK. Six. 'One bed.'",
    "LAMB. Two. 'They had a clock, and it was right.'",
    "TEAL. Old Mrs Teal, and the young ones, and the baby.",
    "COOTE. Two. 'You could hear her from here.'",
    "BRIDGER. Three. 'He laid these boards.'",
    "HAZEL. Two sisters. 'Not on speaking terms since the spring. They shared a blanket.'",
];

impl World {
    /// Reads what is cut into one of the old boundary posts.
    pub(crate) fn read_post(&mut self, x: i32, y: i32) {
        let k = self.prop_at(self.p.map, x, y).map_or(0, |p| p.var as usize) % POSTS.len();
        self.ev.push(Ev::Note(POSTS[k].into()));
        self.sfx("page");
        if self.errands.contains_key("fen_posts") && self.flags.insert(format!("post{k}")) {
            self.count("posts_read", 1)
        }
    }
    pub(crate) fn ring_fen(&mut self) {
        if !self.flag("fen_done") {
            return self.toast("The rope is worn thin in one place, just where a hand would go. It isn't yours to ring.");
        }
        self.sfx("bell");
        self.toast("You ring it. Somebody waves from the deck, and a duck complains.")
    }
    /// Whether the water here has turned into something to stand on.
    pub fn frozen(&self, m: MapId) -> bool {
        m == MapId::Fen && self.season() == 3
    }
    /// Ice on this tile, with nobody having made a hole in it.
    pub fn ice_at(&self, m: MapId, x: i32, y: i32) -> bool {
        self.frozen(m) && self.map(m).at(x, y) == G::Water && !self.holes.contains(&(x, y))
    }
    /// Water that would take you in.
    pub fn wet_at(&self, m: MapId, x: i32, y: i32) -> bool {
        self.map(m).at(x, y) == G::Water && !self.frozen(m)
    }
    /// The hurdle across the way down from the Whisperwood, while it's still tied.
    pub(crate) fn hurdle_shut(&self, m: MapId, x: i32, y: i32) -> bool {
        let (hx, hy) = fen::HURDLE;
        m == MapId::Forest && !self.flag("fen_open") && (hx..hx + 3).contains(&x) && y == hy
    }
    /// A hole needs firm ice on every side of it, and nobody standing on it.
    pub(crate) fn cuttable(&self, x: i32, y: i32) -> bool {
        let m = self.p.map;
        let bare = |x: i32, y: i32| self.map(m).prop_near(x, y).is_none() && self.obj(m, x, y).is_none();
        self.ice_at(m, x, y)
            && bare(x, y)
            && (-1..=1).all(|a| (-1..=1).all(|b| !self.holes.contains(&(x + a, y + b))))
            && self.npc_near((x, y)).is_none()
    }
    /// Saws a block out of the ice. The hole stays till morning.
    pub(crate) fn cut_ice(&mut self, x: i32, y: i32) {
        self.holes.insert((x, y));
        self.tire(SAW, 3);
        self.sfx("rockbreak");
        self.ev.push(Ev::Fx("splash", self.p.map, x as f32 * TILE + 8.0, y as f32 * TILE + 8.0));
        self.drop_at(self.p.tile().0, self.p.tile().1, Stack::new(it("ice_block"), 1));
        self.count("ice_cut", 1)
    }
    /// Over the ice you keep some of the speed you had: `push` is where the stick is pointing, in pixels a second.
    pub(crate) fn skid(&mut self, push: (f32, f32), dt: f32) -> (f32, f32) {
        let (tx, ty) = self.p.tile();
        if self.p.z > 0.0 && self.frozen(self.p.map) {
            return self.p.glide;
        }
        if !self.ice_at(self.p.map, tx, ty) {
            self.p.glide = push;
            return push;
        }
        let skates = self.p.has_trick(crate::wear::Trick::Skate);
        let (grip, fast) = match (push == (0.0, 0.0), skates) {
            (true, false) => (2.2, 1.3),
            (false, false) => (3.6, 1.3),
            (true, true) => (1.6, 1.8),
            (false, true) => (7.0, 1.8),
        };
        let k = 1.0 - (-grip * dt).exp();
        let (gx, gy) = self.p.glide;
        self.p.glide = (gx + (push.0 * fast - gx) * k, gy + (push.1 * fast - gy) * k);
        if push == (0.0, 0.0) && self.p.glide.0.hypot(self.p.glide.1) < 6.0 {
            self.p.glide = (0.0, 0.0)
        }
        self.p.glide
    }
    /// Let go of the stick on the ice, and you carry on.
    pub(crate) fn coast(&mut self, dt: f32) {
        if self.p.glide == (0.0, 0.0) {
            return;
        }
        let (gx, gy) = self.skid((0.0, 0.0), dt);
        let (m, air) = (self.p.map, self.p.z > 0.0);
        let (dx, dy) = (gx * dt, gy * dt);
        for (x, y) in [(dx, 0.0), (0.0, dy)] {
            if self.box_blocked(m, self.p.x + x, self.p.y + y, air) {
                self.p.glide = (if x != 0.0 { 0.0 } else { self.p.glide.0 }, if y != 0.0 { 0.0 } else { self.p.glide.1 })
            } else {
                self.p.x += x;
                self.p.y += y
            }
        }
    }
}
