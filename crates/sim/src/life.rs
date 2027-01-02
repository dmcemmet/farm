//! What people are up to when they get where they were going: work, chores, hobbies, and evenings at the inn.
use crate::data::*;
use crate::map::*;
use crate::npc::astar;
use crate::rng::Rng;
use crate::world::*;

crate::named! { /// Something a villager can be seen doing.
Doing:
    Idle, Chat, Stroll, Gaze, Warm,
    // meals and evenings
    Eat, Drink, Cards, Cheer, Dance, Strum, Squeeze, Pipe, Keys,
    // work
    Serve, Cook, Knead, Stir, Hammer, Saw, Chop, Weave, Write, Teach, Learn, Tinker, Dust, Sweep, Coil, Net, Dig, Tend,
    // out of doors
    Fish, Water, Rake, Gather, Feed,
    // time off
    Read, Knit, Paint, Carve, Skim, Play, Pray, Spyglass, Picnic, Kite, Catch,
    // looking after oneself, and after the lamps and the letters
    Wash, Bathe, Privy, Light, Deliver,
}
use Doing::*;
impl Doing {
    /// Done on the move, a few steps at a time.
    pub fn roams(self) -> bool {
        matches!(self, Stroll | Play | Gather | Sweep | Water | Rake | Feed)
    }
    /// Easily interrupted: they look up when somebody comes by.
    pub fn idle(self) -> bool {
        matches!(self, Idle | Chat | Stroll | Gaze | Warm)
    }
}

/// Who does what where. The first line that fits wins; `*` is anybody.
const LIVES: &[(&str, &str, Doing)] = &[
    ("*", ".wc", Privy),
    ("*", ".bath", Bathe),
    ("*", ".wash", Wash),
    ("silas", "town.lamp", Light),
    ("*", "town.at_", Deliver),
    ("rufus", "farm.mailbox", Deliver),
    ("silas", "lodge.table", Tinker),
    ("magnus", "florist.buckets", Water),
    ("magnus", "florist.bench", Tend),
    ("*", ".roses", Tend),
    ("sable", "listening.seat", Read),
    ("gideon", ".camp", Cook),
    ("gideon", "tent.table", Write),
    ("gideon", ".mine_gate", Paint),
    ("gideon", ".riverbank", Paint),
    ("gideon", "museum.reading", Write),
    // the fen
    ("hobb", "fen.stage", Coil),
    ("hobb", "fen.deck", Net),
    ("hobb", "fen.peat", Dig),
    ("wil", "fen.stage", Coil),
    ("wil", "fen.south", Hammer),
    ("wil", "town.quay", Coil),
    ("joan", "withys.piano", Keys),
    ("joan", "fen.green", Gather),
    ("clem", "hill.row2", Gather),
    ("clem", "hill.row5", Gather),
    ("clem", "hill.row3", Gather),
    ("clem", "presshouse.books", Write),
    ("liss", "fen.deck", Feed),
    ("liss", "fen.reeds", Gather),
    ("liss", "fen.roofs", Gaze),
    ("liss", "fen.landing", Pipe),
    ("liss", "fen.green", Pipe),
    ("liss", "stilts.hearth", Pipe),
    ("*", "fen.bell", Gaze),
    ("*", "fen.green", Gaze),
    // the inn by day
    ("*", "inn.kitchen", Knead),
    ("*", "inn.kitchen2", Cook),
    ("*", "inn.counter", Serve),
    ("*", "inn.counter2", Serve),
    ("*", "inn.hearth", Warm),
    ("*", "inn.stage2", Squeeze),
    ("*", "inn.stage", Strum),
    ("caspian", "inn.table6", Write),
    ("*", "inn.table", Eat),
    // shops and workshops
    ("*", "bakery.oven2", Cook),
    ("*", "bakery.oven", Knead),
    ("*", "smithy.anvil", Hammer),
    ("*", "carpenter.bench", Saw),
    ("*", "ranch.loom", Weave),
    ("juniper", "museum.desk", Tinker),
    ("*", "museum.shelf", Read),
    ("*", "museum.reading", Read),
    ("*", "clinic.desk", Write),
    ("*", "harbour.desk", Write),
    ("ambrose", "gablehouse.desk", Tinker),
    ("percival", "school.desk", Teach),
    ("joan", "school.singing", Teach),
    ("*", "school.seat", Learn),
    ("*", "manor.study", Write),
    ("oswin", "store.shelf", Dust),
    ("*", ".counter", Serve),
    ("*", ".shelf", Read),
    ("*", "witchhut.cauldron", Stir),
    ("*", "witchhut.books", Read),
    ("*", ".altar", Pray),
    ("*", ".shrine", Pray),
    ("*", "lamphouse.window", Gaze),
    ("*", "beachhut.bench", Net),
    // at home, at the table, between meals
    ("hesper", ".parlor", Knit),
    ("juniper", ".parlor", Read),
    ("*", ".parlor", Drink),
    ("*", "tearoom.table", Read),
    ("edda", ".table", Knit),
    ("bettany", ".table", Net),
    ("cass", ".table", Net),
    ("nettie", ".table", Net),
    ("percival", ".table", Write),
    ("mina", ".table", Write),
    ("sunniva", ".table", Paint),
    ("ambrose", ".table", Tinker),
    ("rufus", "postoffice.table", Write),
    ("isolde", ".table", Write),
    ("rowan", ".table", Carve),
    ("jory", ".table", Carve),
    ("pim", ".table", Learn),
    ("poppy", ".table", Learn),
    ("finn", ".table", Learn),
    ("greta", ".table", Drink),
    ("emeric", ".table", Drink),
    ("*", ".table", Read),
    ("*", "farmhouse.kitchen", Cook),
    ("*", "farm.porch", Sweep),
    ("*", "farm.mailbox", Write),
    // out and about
    ("*", ".work_", Hammer),
    ("*", "beach.boat", Hammer),
    ("*", ".pier", Fish),
    ("*", ".riverbank", Fish),
    ("cass", "forest.pond", Fish),
    ("pim", "forest.pond", Skim),
    ("percival", "forest.pond", Read),
    ("*", "forest.pond", Gather),
    ("rowan", "forest.clearing", Chop),
    ("*", "forest.clearing", Gather),
    ("*", "forest.stump", Carve),
    ("caspian", "beach.sand", Strum),
    ("nettie", "beach.sand", Spyglass),
    ("*", "beach.sand", Gather),
    ("*", "beach.tidepool", Gather),
    ("greta", ".mine_gate", Dig),
    ("juniper", ".quarry", Dig),
    ("*", ".springs", Gaze),
    ("*", ".overlook", Pray),
    ("*", ".telescope", Gaze),
    ("caspian", ".bench", Strum),
    ("rowan", ".bench", Carve),
    ("maren", ".bench", Eat),
    ("dot", ".bench", Eat),
    ("ambrose", ".bench", Tinker),
    ("*", ".bench", Read),
    ("caspian", ".bridge", Strum),
    ("*", ".bridge", Gaze),
    ("toby", ".fountain", Feed),
    ("wren", ".fountain", Read),
    ("sunniva", ".fountain", Paint),
    ("finn", ".fountain", Play),
    ("*", ".fountain", Gaze),
    ("linnea", ".garden", Gather),
    ("edda", ".garden", Gather),
    ("percival", ".garden", Rake),
    ("*", ".garden", Water),
    ("caspian", ".green", Strum),
    ("*", ".green", Stroll),
    ("tamsin", ".headland", Sweep),
    ("sunniva", ".headland", Paint),
    ("*", ".headland", Spyglass),
    ("ottilie", ".jetty", Write),
    ("jory", ".jetty", Coil),
    ("*", ".jetty", Fish),
    ("isolde", ".lantern", Dust),
    ("*", ".lantern", Sweep),
    ("toby", ".market", Serve),
    ("nell", ".market", Serve),
    ("sunniva", ".market", Paint),
    ("zephyrine", ".market", Serve),
    ("*", ".market", Stroll),
    ("poppy", ".memorial", Learn),
    ("*", ".memorial", Pray),
    ("*", ".graves", Pray),
    ("*", ".mooring", Coil),
    ("*", ".pasture", Rake),
    ("percival", ".playground", Read),
    ("*", ".playground", Play),
    ("ottilie", ".quay", Write),
    ("jory", ".quay", Coil),
    ("bettany", ".quay", Net),
    ("finn", ".quay", Play),
    ("jory", ".shore", Skim),
    ("finn", ".shore", Gather),
    ("sunniva", ".shore", Paint),
    ("barnaby", ".square", Sweep),
    ("barnaby", ".board", Hammer),
    ("barnaby", ".garden", Rake),
    ("*", ".square", Stroll),
    ("*", ".lane", Stroll),
];

// ---------------------------------------------------------------- evenings at the Lantern Rest
/// Everybody's own chair.
pub const SEATS: [(&str, i32, i32); 38] = [
    // along the bar, and either side of the fire
    ("greta", 22, 6),
    ("emeric", 23, 6),
    ("sable", 25, 6),
    ("maren", 27, 6),
    ("jory", 28, 6),
    ("hesper", 13, 4),
    ("nettie", 19, 4),
    ("mina", 2, 11),
    ("oswin", 5, 11),
    ("poppy", 3, 10),
    ("barnaby", 4, 10),
    ("silas", 3, 12),
    // the long table
    ("hollis", 11, 11),
    ("bram", 19, 11),
    ("edda", 12, 10),
    ("rowan", 14, 10),
    ("toby", 15, 10),
    ("nell", 16, 10),
    ("juniper", 18, 10),
    ("pim", 13, 12),
    ("linnea", 16, 12),
    ("ottilie", 23, 10),
    ("tamsin", 26, 10),
    ("isolde", 24, 9),
    ("alder", 25, 9),
    // cards
    ("wren", 29, 10),
    ("percival", 32, 10),
    ("ambrose", 30, 9),
    ("sunniva", 31, 9),
    ("bettany", 23, 14),
    ("cass", 26, 14),
    ("finn", 24, 13),
    ("rufus", 25, 13),
    ("magnus", 30, 13),
    ("gideon", 29, 14),
    ("liss", 20, 13),
    ("joan", 31, 13),
    ("clem", 32, 14),
];
/// The card table's top left corner.
pub const CARDS: (i32, i32) = (30, 10);
/// Where couples stand on the rug: left partner, right partner.
pub const FLOOR: [(i32, i32); 10] = [(3, 6), (4, 6), (7, 6), (8, 6), (11, 6), (12, 6), (5, 8), (6, 8), (9, 8), (10, 8)];
/// Who dances with whom, a set at a time.
const SETS: [[&str; 10]; 3] = [
    ["hollis", "edda", "mina", "oswin", "maren", "rowan", "bettany", "cass", "barnaby", "hesper"],
    ["ambrose", "sunniva", "toby", "nell", "juniper", "sable", "bram", "ottilie", "poppy", "pim"],
    ["linnea", "emeric", "wren", "percival", "tamsin", "isolde", "nettie", "greta", "hollis", "edda"],
];
const FRIDAY: usize = 4;

impl World {
    /// When the inn fills up and empties again, if tonight is an evening like any other.
    fn inn_hours(&self) -> Option<(u32, u32)> {
        if self.festival_today().is_some_and(|f| f.to > 1080) {
            return None;
        }
        Some((1080, if self.weekday() == FRIDAY { 1410 } else { 1290 }))
    }
    /// The town is in for supper.
    pub fn inn_evening(&self) -> bool {
        self.inn_hours().is_some_and(|(a, b)| (a..b).contains(&(self.min as u32)))
    }
    /// Friday night.
    pub fn inn_party(&self) -> bool {
        self.weekday() == FRIDAY && self.inn_evening()
    }

    /// Does this evening find them at the inn, and if so, where in it?
    pub(crate) fn inn_goal(&self, i: usize, now: u32) -> Option<String> {
        let id = DATA.npcs[i].id.as_str();
        let (open, close) = self.inn_hours()?;
        if matches!(id, "vesper" | "zephyrine" | "varley" | "dot" | "gus" | "hobb" | "wil")
            || self.p.spouse == Some(i) && self.weekday() != FRIDAY
            || self.date_tonight() == Some(i)
        {
            return None;
        }
        let friday = self.weekday() == FRIDAY;
        // it's a long way home in the dark, and she hadn't been asked
        if id == "liss" && !(friday && self.flag("fen_done")) {
            return None;
        }
        if id == "joan" && !friday {
            return None;
        }
        let mut r = Rng::mix(&[self.seed, self.day as u64, i as u64, 0x1aa]);
        let child = matches!(id, "pim" | "poppy" | "finn");
        // how often each of them turns up on a weeknight, out of a hundred
        let keen = match id {
            "caspian" | "nettie" | "toby" | "jory" => 90,
            "maren" | "greta" | "pim" => 80,
            "alder" | "hesper" | "tamsin" => 25,
            "sable" | "linnea" | "percival" | "clem" => 40,
            "poppy" | "finn" => 30,
            _ => 55,
        };
        if !friday && r.below(100) >= keen {
            return None;
        }
        // nobody arrives or leaves all at once
        let from = open - 15 + r.below(6) as u32 * 10;
        let to = if child { 1200 } else { close - r.below(4) as u32 * 15 };
        if now < from || now >= to {
            return None;
        }
        if id == "caspian" {
            return Some("inn.stage".into());
        }
        if friday && id == "jory" {
            return Some("inn.stage2".into());
        }
        if friday && now >= 1130 && now < close - 45 {
            // every half hour a new set takes the floor
            let turn = (now - 1130) / 30;
            if let Some(k) = SETS[turn as usize % 3].iter().position(|n| *n == id) {
                if !child && k < 10 && self.dancer(turn, k ^ 1) {
                    return Some(format!("inn.dance{k}"));
                }
            }
        }
        if friday && id == "toby" {
            return Some("inn.counter2".into());
        }
        Some(format!("inn.seat_{id}"))
    }
    /// Is there somebody to fill this place in the set?
    fn dancer(&self, turn: u32, k: usize) -> bool {
        npc_ix(SETS[turn as usize % 3][k]).is_some_and(|i| !self.npc_hidden(i))
    }

    /// The seat somebody on this tile would be in, as the way they'd face.
    pub fn seat_at(&self, m: MapId, x: i32, y: i32) -> Option<Dir> {
        self.map(m)
            .props
            .iter()
            .find(|p| matches!(p.kind.as_str(), "chair" | "bench" | "armchair" | "sofa") && y == p.y && x >= p.x && x < p.x + p.w)
            .map(|p| {
                if matches!(p.kind.as_str(), "bench" | "sofa") {
                    Dir::Down
                } else {
                    [Dir::Down, Dir::Right, Dir::Left, Dir::Up][p.var as usize % 4]
                }
            })
    }

    /// What a neighbour is busy with, and which way they face to do it. Nothing while they walk or sleep.
    pub fn doing(&self, i: usize) -> Option<(Doing, Dir)> {
        let n = &self.npcs[i];
        if n.moving || !n.path.is_empty() && n.stroll == 0 || self.asleep(i) {
            return None;
        }
        let id = DATA.npcs[i].id.as_str();
        let t = n.tile();
        let seat = self.seat_at(n.map, t.0, t.1);
        let mut d = Idle;
        if n.goal.starts_with("inn.dance") && self.inn_party() {
            let left = n.goal.as_bytes().last().is_some_and(|b| (b - b'0') % 2 == 0);
            return Some((Dance, if left { Dir::Right } else { Dir::Left }));
        }
        if n.goal.starts_with("inn.seat_") {
            // a drink, a bite, a word with the neighbours
            let k = Rng::mix(&[self.day as u64, i as u64, self.min as u64 / 25]).below(5);
            d = if self.cheer > 0.0 {
                Cheer
            } else {
                if (t.0 - CARDS.0).abs() < 3 && (t.1 - CARDS.1).abs() < 2 {
                    [Cards, Drink, Cards, Chat, Cards][k]
                } else {
                    [Drink, Eat, Chat, Eat, Drink][k]
                }
            };
        } else if let Some((o, k)) = n.goal.contains('+').then(|| self.outing(i, self.min as u32)).flatten() {
            // side by side for the view, face to face for anything they share
            let face = if k % 2 == 0 { Dir::Right } else { Dir::Left };
            let share = matches!(o.doing, Picnic | Catch | Chat | Dance);
            if share {
                return Some((o.doing, face));
            }
            d = o.doing;
        } else if let Some(l) = LIVES.iter().find(|l| (l.0 == "*" || l.0 == id) && n.goal.contains(l.1)) {
            d = l.2
        }
        // breakfast, dinner and supper come before hobbies
        let h = self.hour();
        if n.goal.ends_with(".table") && ((7.0..9.0).contains(&h) || (12.0..13.0).contains(&h) || (18.0..19.5).contains(&h)) {
            d = Eat
        }
        if n.goal.contains(".table")
            && crate::habits::trade(n.map).is_some_and(|t| t.keepers[0] == id)
            && (12.0..14.0).contains(&h)
        {
            d = Eat
        }
        if self.p.map.outdoor() && self.raining() && matches!(d, Read | Paint | Write | Knit | Strum | Learn | Carve) {
            d = Idle
        }
        if d.idle() && d != Warm {
            // two people with nothing pressing will find something to say
            let near = |j: usize| {
                let o = &self.npcs[j];
                j != i
                    && o.map == n.map
                    && !o.moving
                    && o.path.is_empty()
                    && !self.npc_hidden(j)
                    && !self.asleep(j)
                    && (o.x - n.x).abs() < 40.0
                    && (o.y - n.y).abs() < 28.0
            };
            if let Some(j) = (0..self.npcs.len()).find(|j| near(*j)) {
                let o = &self.npcs[j];
                return Some((Chat, seat.unwrap_or(Dir::of(o.x - n.x, (o.y - n.y) * 0.8))));
            }
        }
        let m = self.map(n.map);
        let dir = seat.unwrap_or_else(|| {
            if matches!(d, Fish | Skim | Spyglass | Coil | Gaze | Pipe) && n.map.outdoor() {
                for r in 1..5 {
                    for (w, (x, y)) in [(Dir::Right, (r, 0)), (Dir::Left, (-r, 0)), (Dir::Down, (0, r)), (Dir::Up, (0, -r))] {
                        if m.at(t.0 + x, t.1 + y) == G::Water {
                            return w;
                        }
                    }
                }
            }
            if matches!(d, Serve | Teach | Strum | Squeeze | Read) && n.map != MapId::Museum {
                return Dir::Down;
            }
            if matches!(d, Paint | Chop | Dig | Rake | Sweep | Water | Feed | Knit | Net) {
                return if (i + t.0 as usize) % 2 == 0 { Dir::Right } else { Dir::Left };
            }
            if d == Light {
                let lamp = n.goal.strip_prefix("town.lamp").and_then(|k| k.parse::<usize>().ok()).map(|k| crate::lamps::ROUTE[k]);
                return lamp.map_or(Dir::Up, |l| Dir::of((l.0 - t.0) as f32, (l.1 - t.1) as f32));
            }
            if matches!(d, Deliver | Wash) {
                return if n.map == MapId::Farm { Dir::Left } else { Dir::Up };
            }
            let solid = |x: i32, y: i32| m.is_solid(t.0 + x, t.1 + y);
            if n.map.outdoor() && !n.goal.contains(".work_") {
                return Dir::Down;
            }
            if solid(0, -1) || n.goal.contains(".work_") {
                Dir::Up
            } else if solid(-1, 0) {
                Dir::Left
            } else if solid(1, 0) {
                Dir::Right
            } else {
                Dir::Down
            }
        });
        Some((d, dir))
    }

    /// Small lives: a few steps this way and that, a toast at the inn.
    pub(crate) fn tick_life(&mut self, dt: f32) {
        self.cheer = (self.cheer - dt).max(0.0);
        if self.p.map == MapId::Inn && self.inn_evening() {
            self.cheer_in -= dt;
            if self.cheer_in <= 0.0 {
                self.raise_glasses()
            }
            // the best chair in the town
            if self.p.seat.is_some() && self.p.stamina < self.p.max_stamina && self.stat("rested") < (self.day + 1) * 1000 + 60 {
                let was = self.stat("rested").max((self.day + 1) * 1000);
                self.p.rest += dt;
                if self.p.rest >= 1.5 {
                    self.p.rest = 0.0;
                    self.p.stamina = (self.p.stamina + 2.0).min(self.p.max_stamina);
                    self.stats.insert("rested".into(), was + 2);
                }
            }
        }
        for i in 0..self.npcs.len() {
            let n = &self.npcs[i];
            if n.map != self.p.map || n.moving || n.pause > 0.0 {
                continue;
            }
            if n.path.is_empty() && self.npcs[i].stroll > 0 {
                self.npcs[i].stroll = 0
            }
            let Some((d, dir)) = self.doing(i) else { continue };
            let n = &mut self.npcs[i];
            let near = (self.p.x - n.x).powi(2) + (self.p.y - n.y).powi(2) < 900.0;
            if near && d.idle() && self.seat_at(self.npcs[i].map, self.npcs[i].tile().0, self.npcs[i].tile().1).is_none() {
                self.npcs[i].dir = Dir::of(self.p.x - self.npcs[i].x, self.p.y - self.npcs[i].y);
                continue;
            }
            self.npcs[i].dir = dir;
            if !d.roams() || near {
                continue;
            }
            self.npcs[i].wait -= dt;
            if self.npcs[i].wait > 0.0 {
                continue;
            }
            let Some((_, sx, sy)) = self.spot_now(&self.npcs[i].goal) else { continue };
            let n = &mut self.npcs[i];
            let mut r = Rng::mix(&[self.seed, self.day as u64, i as u64, (self.min * 10.0) as u64]);
            n.wait = if d == Play { 0.8 + r.f() * 2.0 } else { 5.0 + r.f() * 7.0 };
            let (from, m) = (n.tile(), n.map);
            let k = if d == Play { 3 } else { 2 };
            let to = (sx + r.below(k * 2 + 1) as i32 - k as i32, sy + r.below(k * 2 + 1) as i32 - k as i32);
            let map = static_map(m);
            if !map.inside(to.0, to.1)
                || self.tile_blocked(m, to.0, to.1, false)
                || map.at(to.0, to.1) == G::Water
                || map.warp_at(to.0, to.1).is_some()
                || self.npcs.iter().any(|o| o.map == m && o.tile() == to)
            {
                continue;
            }
            if let Some(p) = astar(map, &|x, y| self.tile_blocked(m, x, y, false), from, to) {
                if p.len() < 9 {
                    let n = &mut self.npcs[i];
                    n.path = p.into_iter().skip(1).map(|p| (m, p.0, p.1)).collect();
                    n.stroll = 1
                }
            }
        }
    }

    /// Cups up, all round the room.
    pub(crate) fn raise_glasses(&mut self) {
        self.cheer = 2.4;
        self.cheer_in = if self.inn_party() { 20.0 } else { 34.0 } + self.rng.f() * 14.0;
        self.sfx("cheers");
    }
    fn here_tonight(&self) -> Vec<usize> {
        (0..self.npcs.len()).filter(|i| self.npcs[*i].map == MapId::Inn && !self.npc_hidden(*i) && !self.asleep(*i)).collect()
    }
    fn once_tonight(&mut self, k: &str) -> bool {
        let d = self.day + 1;
        if self.stat(k) == d {
            return false;
        }
        self.stats.insert(k.into(), d);
        true
    }
    pub fn round_price(&self) -> i64 {
        self.here_tonight().len() as i64 * 15
    }

    /// Ring the bell by the bar: drinks for everybody.
    pub(crate) fn buy_round(&mut self) {
        if !self.inn_evening() {
            return self.toast("The brass is worn thin. Ring it of an evening and you're buying.");
        }
        if self.stat("round_day") == self.day + 1 {
            return self.toast("One round's generous. Two's showing off.");
        }
        let (all, cost) = (self.here_tonight(), self.round_price());
        if self.p.gold < cost {
            self.sfx("deny");
            return self.toast(format!("A round for {} comes to {cost}g.", all.len()));
        }
        self.once_tonight("round_day");
        self.p.gold -= cost;
        self.sfx("bell");
        self.sfx("coin");
        for i in all {
            if self.npcs[i].met {
                self.add_points(i, 12)
            }
            self.ev.push(Ev::Emote(i, '♥'))
        }
        self.raise_glasses();
        self.toast(format!("A round for the house! ({cost}g)"));
    }
    /// The long side table on a Friday.
    pub(crate) fn use_buffet(&mut self) {
        if !self.inn_party() {
            return self.toast("Bare boards and a stack of plates. Fridays are when it earns its keep.");
        }
        if !self.once_tonight("buffet_day") {
            return self.toast("Gus has seen you coming. 'Leave some for Bram.'");
        }
        self.p.stamina = (self.p.stamina + 80.0).min(self.p.max_stamina);
        self.p.health = (self.p.health + 30.0).min(self.p.max_health);
        self.sfx("eat");
        self.toast("Pie, pickles, and something of Gus's that fights back. You feel much better.");
    }
    pub fn can_dance(&self) -> bool {
        self.p.map == MapId::Inn && self.inn_party() && self.p.dance <= 0.0 && {
            let (x, y) = self.p.tile();
            (2..=14).contains(&x) && (5..=8).contains(&y)
        }
    }
    /// Dances at the inn. Whoever is dancing near you thinks the better of you, once a night.
    pub(crate) fn start_dancing(&mut self) {
        self.p.dance = 9.0;
        self.sfx("jump");
        if !self.once_tonight("dance_day") {
            return;
        }
        let mut near: Vec<usize> = self
            .here_tonight()
            .into_iter()
            .filter(|i| self.npcs[*i].met && self.npcs[*i].goal.starts_with("inn.dance"))
            .collect();
        near.sort_by_key(|i| ((self.npcs[*i].x - self.p.x).powi(2) + (self.npcs[*i].y - self.p.y).powi(2)) as i32);
        for i in near.into_iter().take(4) {
            self.add_points(i, 10);
            self.ev.push(Ev::Emote(i, '♥'))
        }
    }
    /// Take the weight off, or get up again.
    pub(crate) fn sit(&mut self, x: i32, y: i32) {
        let Some(d) = self.seat_at(self.p.map, x, y) else { return };
        if self.npcs.iter().enumerate().any(|(i, n)| n.map == self.p.map && n.tile() == (x, y) && !self.npc_hidden(i)) {
            return self.toast("That one's taken.");
        }
        if self.p.map == MapId::School && self.pupils().any(|p| p.2 == (x, y)) {
            return self.toast("That one's taken.");
        }
        self.p.seat = Some((self.p.x, self.p.y));
        self.p.x = x as f32 * TILE + 8.0;
        self.p.y = y as f32 * TILE + 13.0;
        self.p.dir = d;
        self.sfx("sit");
        self.lesson_begins()
    }
}
