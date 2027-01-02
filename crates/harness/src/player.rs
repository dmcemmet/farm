//! Somebody who plays the game by themselves, from the first morning on, with nobody watching the screen.
//!
//! They read the world instead of a picture, decide what would be worth doing next, and do it with the same buttons a
//! player has. Every game hour the world is looked over for anything impossible; every night the day is written up.
//! All the steering they take is a list of goals (`Goal`) and how many days they have for them.
use crate::*;
use sim::errand::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

type Spot = (i32, i32);

/// Something to get done. `Goal::read("gold 2000")`.
#[derive(Clone, Debug)]
pub struct Goal {
    pub what: String,
    pub n: u32,
}
impl Goal {
    /// The goals there are, for whoever mistypes one.
    pub const HELP: &'static str = "day N, gold N (earned), crops N (harvested), met N, friends N (two hearts), floor N, \
scenes N, errands N, rank N, scene:ID, errand:ID, flag:NAME";
    /// Reads a goal, such as `gold 5000`.
    pub fn read(s: &str) -> Result<Goal, String> {
        let (a, b) = s.trim().split_once(' ').unwrap_or((s.trim(), "1"));
        let n = b.trim().parse().map_err(|_| format!("'{s}' needs a number. Goals: {}", Goal::HELP))?;
        let known = ["day", "gold", "crops", "met", "friends", "floor", "scenes", "errands", "rank"];
        let id = a.split_once(':').is_some_and(|(k, _)| ["scene", "errand", "flag"].contains(&k));
        if known.contains(&a) || id {
            Ok(Goal { what: a.into(), n })
        } else {
            Err(format!("nobody knows how to '{s}'. Goals: {}", Goal::HELP))
        }
    }
    /// How near it is.
    pub fn have(&self, p: &Player) -> u32 {
        let w = &p.r.g.w;
        match self.what.as_str() {
            "day" => w.day,
            "gold" => p.earned.max(0) as u32,
            "crops" => p.crops,
            "met" => w.npcs.iter().filter(|n| n.met).count() as u32,
            "friends" => w.npcs.iter().filter(|n| n.hearts() >= 2).count() as u32,
            "floor" => w.deepest,
            "scenes" => w.seen_events.len() as u32,
            "errands" => w.quests_done.iter().filter(|q| q.starts_with("errand_")).count() as u32,
            "rank" => w.rank(),
            s => match s.split_once(':').unwrap() {
                ("scene", x) => w.seen_events.contains(x) as u32,
                ("errand", x) => w.errand_done(x) as u32,
                (_, x) => w.flag(x) as u32,
            },
        }
    }
    pub fn met(&self, p: &Player) -> bool {
        self.have(p) >= self.n
    }
}

/// Why something was given up.
#[derive(Debug, Clone, PartialEq)]
enum Stop {
    /// The day was over, or a scene took them somewhere else.
    Moved,
    NoWay,
    Stuck,
    Late,
}
type Did = Result<(), Stop>;

/// Somebody who plays by themselves, pressing the same buttons as a person would.
pub struct Player {
    pub r: Rig,
    pub goals: Vec<Goal>,
    /// Everything that was wrong with the world, once each.
    pub wrong: BTreeSet<String>,
    /// A line for each day.
    pub diary: Vec<String>,
    pub earned: i64,
    pub crops: u32,
    /// Keep a line for each thing done.
    pub chatty: bool,
    tally: BTreeMap<&'static str, u32>,
    gave_up: BTreeMap<String, u32>,
    gold: i64,
    checked: (u32, u32),
    /// Jobs that came to nothing today.
    skip: HashSet<String>,
    stood: HashMap<usize, (f32, f32, f32, String)>,
    day: u32,
    choice: u64,
    /// Kept when there are years to fill.
    pub long: Option<Box<crate::decade::Notes>>,
}

/// Frames to a second: as few as the game still moves well at.
const HZ: f32 = 30.0;
const BED: f32 = 1410.0;

impl Player {
    /// At the very start of a new game, as the title screen would begin it.
    pub fn new(seed: u64, goals: Vec<Goal>) -> Player {
        let mut r = Rig::new(640, 360);
        r.i.dt = 1.0 / HZ;
        let mut w = World::new(seed, "Robin", "Wickfield", Avatar::default());
        w.outfit();
        let gold = w.p.gold;
        r.g.start(w, 0);
        Player {
            r,
            goals,
            wrong: Default::default(),
            diary: vec![],
            earned: 0,
            crops: 0,
            chatty: false,
            tally: Default::default(),
            gave_up: Default::default(),
            gold,
            checked: (0, 0),
            skip: Default::default(),
            stood: Default::default(),
            day: 0,
            choice: seed,
            long: None,
        }
    }
    fn w(&self) -> &World {
        &self.r.g.w
    }
    pub fn done(&self) -> bool {
        self.goals.iter().all(|g| g.met(self))
    }
    fn note(&mut self, s: String) {
        if self.chatty {
            let w = self.w();
            println!("  day {:>3} {:>5}  {:<10} {s}", w.day + 1, w.clock(), w.p.map.key())
        }
    }
    fn did(&mut self, what: &'static str) {
        *self.tally.entry(what).or_default() += 1
    }

    // ---- hands -------------------------------------------------------------------------------------------------

    fn step(&mut self) {
        if self.long.is_some() {
            // nobody compares the pictures
            self.r.g.update(&self.r.i);
            self.r.i.next();
            self.r.g.sounds.clear();
            crate::decade::Notes::bosses(&mut self.r.g.w)
        } else {
            self.r.step()
        }
        let w = &self.r.g.w;
        self.earned += (w.p.gold - self.gold).max(0);
        self.gold = w.p.gold;
        let now = (w.day, w.min as u32 / 60);
        if now != self.checked {
            self.checked = now;
            self.look_over()
        }
    }
    fn let_go(&mut self) {
        for a in [Act::Up, Act::Down, Act::Left, Act::Right, Act::Use, Act::Walk, Act::Interact] {
            self.r.i.release(a)
        }
    }
    fn tap(&mut self, a: Act) {
        self.r.i.press(a);
        self.step();
        self.r.i.release(a);
        self.step();
        self.step()
    }
    fn click(&mut self, name: &str, k: &[u32]) -> bool {
        let Some(a) = self.r.g.focus.nth(name, k) else { return false };
        let s = self.r.g.ui_scale as f32;
        let (x, y) = a.mid();
        self.r.i.pointer = Some(((x as f32 + 0.5) * s, (y as f32 + 0.5) * s));
        self.r.i.pointer_moved = true;
        self.step();
        self.r.i.left_pressed = true;
        self.r.i.left_down = true;
        self.step();
        self.r.i.left_down = false;
        self.step();
        self.r.i.pointer = None;
        self.step();
        true
    }
    /// Deal with whatever has come up: read what is said, answer, watch the scene, close the page.
    fn attend(&mut self) {
        for n in 0.. {
            if !self.busy() && self.r.g.later.is_empty() {
                return;
            }
            self.let_go();
            let g = &self.r.g;
            let (talking, scene, menu) = (g.talk.is_some(), g.w.scene.is_some(), g.menu.clone());
            if n == 6000 {
                let what = format!("{menu:?}, scene {:?}, talk {talking}", g.w.scene.as_ref().map(|s| &s.id));
                self.wrong.insert(format!("nothing gets past this: {what}"));
                self.r.g.menu = None;
                self.r.g.w.scene = None;
                self.r.g.talk = None;
                return;
            }
            if talking {
                let t = self.r.g.talk.as_ref().unwrap();
                if let (Some(l), false) = (&mut self.long, t.scene) {
                    l.heard(self.r.g.w.day, t.who.as_deref().unwrap_or("-"), &t.text)
                }
                // another answer each time, so that over the days everything is said
                let answers = t.choices.len() as u64;
                if answers > 1 && t.shown > 1.0 {
                    self.choice += 1;
                    for _ in 0..self.choice % answers {
                        self.tap(Act::Down)
                    }
                }
                self.tap(Act::Interact)
            } else if menu.is_some() && !scene {
                let gone = match menu {
                    Some(Menu::Of(Ui::DaySummary)) => self.click("morning", &[]),
                    Some(Menu::Of(Ui::Festival)) => self.click("fgo", &[]) || self.click("fno", &[]),
                    _ => false,
                };
                if !gone {
                    self.tap(Act::Back)
                }
            } else {
                self.step()
            }
        }
    }
    fn wait(&mut self, n: usize) {
        for _ in 0..n {
            self.step();
            self.attend()
        }
    }
    fn late(&self) -> bool {
        self.w().min >= BED || self.w().day != self.day
    }

    // ---- getting about -----------------------------------------------------------------------------------------

    fn free(&self, m: MapId, t: Spot) -> bool {
        let w = self.w();
        !w.tile_blocked(m, t.0, t.1, false) && !w.map(m).is_deep(t.0, t.1)
    }
    /// The way to the nearest tile that will do, on the map they are on.
    fn way(&self, ok: &dyn Fn(Spot) -> bool) -> Option<Vec<Spot>> {
        let w = self.w();
        let (m, from) = (w.p.map, w.p.tile());
        let map = w.map(m);
        let mut back: HashMap<Spot, Spot> = HashMap::from([(from, from)]);
        let mut q = VecDeque::from([from]);
        while let Some(t) = q.pop_front() {
            if ok(t) {
                let mut v = vec![t];
                let mut t = t;
                while back[&t] != t {
                    t = back[&t];
                    v.push(t)
                }
                v.pop();
                v.reverse();
                return Some(v);
            }
            // a doorstep is only for going through
            if t != from && map.warp_at(t.0, t.1).is_some() {
                continue;
            }
            for d in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let n = (t.0 + d.0, t.1 + d.1);
                if map.inside(n.0, n.1) && !back.contains_key(&n) && self.free(m, n) {
                    back.insert(n, t);
                    q.push_back(n);
                }
            }
        }
        None
    }
    /// Walk to the nearest tile that will do. What `ok` asks for is asked again on the way, as people move.
    fn walk(&mut self, ok: &dyn Fn(&World, Spot) -> bool) -> Did {
        let (m, day) = (self.w().p.map, self.w().day);
        let mut tries = 0;
        'plan: loop {
            self.attend();
            if self.w().p.map != m || self.w().day != day {
                return Err(Stop::Moved);
            }
            let Some(way) = self.way(&|t| ok(self.w(), t)) else { return Err(Stop::NoWay) };
            tries += 1;
            if tries > 40 {
                return Err(Stop::Stuck);
            }
            for (n, t) in way.into_iter().enumerate() {
                // people move: think again every so often
                if n == 24 {
                    continue 'plan;
                }
                let to = (t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 11.0);
                let mut best = f32::MAX;
                let mut slow = 0;
                loop {
                    let (px, py) = (self.w().p.x, self.w().p.y);
                    let (dx, dy) = (to.0 - px, to.1 - py);
                    let d = dx.abs().max(dy.abs());
                    if d < 3.5 {
                        break;
                    }
                    slow = if d < best - 0.2 { 0 } else { slow + 1 };
                    best = best.min(d);
                    if slow > 25 {
                        self.let_go();
                        // somebody is in the way, or the corner was cut: a step aside and another look
                        let a = [Act::Up, Act::Left, Act::Down, Act::Right][tries % 4];
                        self.r.i.press(a);
                        self.wait(6);
                        self.r.i.release(a);
                        continue 'plan;
                    }
                    for (a, on) in [(Act::Left, dx < -2.0), (Act::Right, dx > 2.0), (Act::Up, dy < -2.0), (Act::Down, dy > 2.0)] {
                        if on {
                            if self.r.i.down & a.bit() == 0 {
                                self.r.i.press(a)
                            }
                        } else {
                            self.r.i.release(a)
                        }
                    }
                    self.step();
                    if self.w().p.map != m || self.w().day != day {
                        self.let_go();
                        self.wait(8);
                        return Err(Stop::Moved);
                    }
                    if self.busy() {
                        continue 'plan;
                    }
                }
            }
            self.let_go();
            self.step();
            if ok(self.w(), self.w().p.tile()) {
                return Ok(());
            }
        }
    }
    fn busy(&self) -> bool {
        let g = &self.r.g;
        g.talk.is_some() || !g.queue.is_empty() || g.w.scene.is_some() || g.menu.is_some()
    }
    /// The maps to go through, by doors that are open now.
    fn route(&self, to: MapId) -> Option<Vec<MapId>> {
        let w = self.w();
        let mut back: HashMap<MapId, MapId> = HashMap::from([(w.p.map, w.p.map)]);
        let mut q = VecDeque::from([w.p.map]);
        while let Some(m) = q.pop_front() {
            if m == to {
                let (mut v, mut m) = (vec![m], m);
                while back[&m] != m {
                    m = back[&m];
                    v.push(m)
                }
                v.reverse();
                return Some(v);
            }
            if m == MapId::Mine {
                continue;
            }
            for x in &w.map(m).warps {
                if !back.contains_key(&x.to) && !w.shut(x.to) && (x.to.outdoor() || w.closed(x.to).is_none()) {
                    back.insert(x.to, m);
                    q.push_back(x.to);
                }
            }
        }
        None
    }
    /// Walks to another map, through the doors.
    fn travel(&mut self, to: MapId) -> Did {
        for _ in 0..12 {
            self.attend();
            if self.w().p.map == to {
                return Ok(());
            }
            if self.w().p.map == MapId::Mine {
                self.leave_mine()?
            }
            let Some(v) = self.route(to) else { return Err(Stop::NoWay) };
            let Some(next) = v.get(1).copied() else { return Ok(()) };
            let here = self.w().p.map;
            let r = self.walk(&|w, t| w.map(here).warp_at(t.0, t.1).is_some_and(|x| x.to == next));
            if r == Err(Stop::NoWay) || r == Err(Stop::Stuck) {
                let n = format!("day {}: no way from {} {:?} to {}", self.w().day + 1, here.key(), self.w().p.tile(), next.key());
                if self.w().closed(next).is_none() {
                    self.wrong.insert(n);
                }
                return r;
            }
            if self.w().day != self.day {
                return Err(Stop::Moved);
            }
        }
        Err(Stop::Stuck)
    }
    fn face(&mut self, t: Spot) {
        let p = self.w().p.tile();
        let a = match (t.0 - p.0, t.1 - p.1) {
            (0, d) if d < 0 => Act::Up,
            (0, _) => Act::Down,
            (d, _) if d < 0 => Act::Left,
            _ => Act::Right,
        };
        self.r.i.press(a);
        self.step();
        self.r.i.release(a);
        self.step()
    }
    /// Stand next to a tile and look at it.
    fn beside(&mut self, t: Spot) -> Did {
        self.walk(&|_, p| (p.0 - t.0).abs() + (p.1 - t.1).abs() == 1)?;
        self.face(t);
        Ok(())
    }
    fn prop(&self, kind: &str) -> Option<Spot> {
        let w = self.w();
        let m = w.p.map;
        let p = w.map(m).props.iter().find(|p| p.kind == kind)?.clone();
        // any tile of it that can be stood next to
        let (_, _) = (p.x, p.y);
        let map = w.map(m);
        (0..map.h)
            .flat_map(|y| (0..map.w).map(move |x| (x, y)))
            .filter(|t| p.covers(t.0, t.1))
            .find(|t| [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|d| self.free(m, (t.0 + d.0, t.1 + d.1))))
    }
    /// Get a thing out of the bag.
    fn hold(&mut self, ok: &dyn Fn(&Stack) -> bool) -> bool {
        let Some(i) = self.w().p.inv.iter().position(|s| s.as_ref().is_some_and(ok)) else { return false };
        let k = if i >= 12 {
            // moved to the belt; how that is done by hand is `play`'s business
            let k = self.w().p.inv[..12].iter().position(|s| s.is_none()).unwrap_or(11);
            self.r.g.w.p.inv.swap(i, k);
            k
        } else {
            i
        };
        self.tap(Act::slot(k));
        self.w().p.sel == k
    }
    fn swing(&mut self) {
        self.tap(Act::Use);
        for _ in 0..60 {
            if self.w().p.act.is_none() {
                break;
            }
            self.step()
        }
        self.attend()
    }

    // ---- what there is to do -----------------------------------------------------------------------------------

    /// What has to be done on the farm each day: harvest, plant, water.
    fn farm_work(&mut self) -> Did {
        self.travel(MapId::Farm)?;
        let f = MapId::Farm;
        // what is ripe
        while let Some(t) =
            self.nearest(self.w().soil.iter().filter(|s| s.1.crop.as_ref().is_some_and(|c| c.ripe())).map(|s| *s.0))
        {
            let had = self.w().soil[&t].crop.clone().map(|c| (c.item, c.stage, c.day));
            self.beside(t)?;
            self.tap(Act::Interact);
            self.wait(12);
            let now = self.w().soil.get(&t).and_then(|s| s.crop.clone());
            if now.as_ref().is_some_and(|c| c.ripe()) && now.map(|c| (c.item, c.stage, c.day)) == had {
                self.wrong.insert(format!("a ripe crop at {t:?} can't be picked"));
                return Err(Stop::Stuck);
            }
            self.crops += 1;
            self.did("picked")
        }
        // what is growing wild on the beds to come
        let now = self.w().season();
        let seed = |s: &Stack| DATA.crops.iter().any(|c| c.seeds == s.id && c.seasons[now]);
        let beds: Vec<Spot> = (0..4).flat_map(|y| (0..6).map(move |x| (43 + x, 29 + y))).collect();
        let sow = self.w().p.inv.iter().flatten().filter(|s| seed(s)).map(|s| s.n).sum::<u32>();
        let mut left = sow.min(24);
        for t in beds {
            if left == 0 || self.w().p.stamina < 20.0 || self.late() {
                break;
            }
            match self.w().soil.get(&t).and_then(|s| s.crop.as_ref()).map(|c| c.dead) {
                // last season's: cut it down and use the bed again
                Some(true) => {
                    self.beside(t)?;
                    let tool = if self.w().p.count(it("scythe")) == 0 { "pick" } else { "scythe" };
                    self.hold(&|s| s.id.key() == tool);
                    self.swing()
                }
                Some(false) => continue,
                None => {}
            }
            if let Some(o) = self.w().obj(f, t.0, t.1).cloned() {
                let tool = match o {
                    Obj::Weed(_) | Obj::Grass(_) => "scythe",
                    Obj::Twig | Obj::Tree { .. } | Obj::Stump { .. } => "axe",
                    Obj::Rock { .. } => "pick",
                    Obj::Forage(_) => "",
                    _ => continue,
                };
                self.beside(t)?;
                if tool.is_empty() {
                    self.tap(Act::Interact)
                } else {
                    let tool = if self.w().p.count(it(tool)) == 0 { "axe" } else { tool };
                    self.hold(&|s| s.id.key() == tool);
                    for _ in 0..12 {
                        if self.w().obj(f, t.0, t.1).is_none() {
                            break;
                        }
                        self.swing()
                    }
                }
            }
            if self.w().tile_blocked(f, t.0, t.1, false) {
                continue;
            }
            self.beside(t)?;
            if !self.w().soil.contains_key(&t) {
                self.hold(&|s| s.id.key() == "hoe");
                self.swing()
            }
            if self.w().soil.contains_key(&t) && self.hold(&seed) {
                self.tap(Act::Use);
                self.wait(8);
                if self.w().soil[&t].crop.as_ref().is_some_and(|c| !c.dead) {
                    left -= 1;
                    self.did("sown")
                }
            }
        }
        // water
        if !self.w().raining() {
            for _ in 0..80 {
                let dry = self.w().soil.iter().filter(|s| !s.1.water && s.1.crop.as_ref().is_some_and(|c| !c.dead)).map(|s| *s.0);
                let Some(t) = self.nearest(dry) else { break };
                if self.w().p.stamina < 12.0 || self.late() {
                    break;
                }
                if !self.hold(&|s| s.id.key() == "can") {
                    break;
                }
                if self.w().p.water == 0 {
                    self.walk(&|w, t| [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|d| w.can_fill((t.0 + d.0, t.1 + d.1))))?;
                    let p = self.w().p.tile();
                    let d = [(0, 1), (0, -1), (1, 0), (-1, 0)]
                        .into_iter()
                        .find(|d| self.w().can_fill((p.0 + d.0, p.1 + d.1)))
                        .unwrap();
                    self.face((p.0 + d.0, p.1 + d.1));
                    self.tap(Act::Interact);
                    self.wait(4);
                    if self.w().p.water == 0 {
                        self.wrong.insert(format!("the can won't fill at {p:?}"));
                        break;
                    }
                }
                self.beside(t)?;
                self.swing();
                if self.w().soil.get(&t).is_some_and(|s| s.water) {
                    self.did("watered")
                } else if self.w().target_tile(None) != t {
                    // slid on to it or past it while turning: step off and try again
                    self.wait(4)
                } else {
                    self.wrong.insert(format!("the can misses {t:?} from {:?}", self.w().p.tile()));
                    break;
                }
            }
        }
        // animals, the post, and the bin
        for a in 0..self.w().animals.len() {
            if self.w().animals[a].map == Some(f) && !self.w().animals[a].petted {
                let r = self.walk(&|w, t| {
                    let b = &w.animals[a];
                    let q = sim::map::tile_at(b.x, b.y);
                    (q.0 - t.0).abs() + (q.1 - t.1).abs() == 1
                });
                if r.is_ok() {
                    let b = &self.w().animals[a];
                    let q = sim::map::tile_at(b.x, b.y);
                    self.face(q);
                    self.tap(Act::Interact);
                    self.did("petted")
                }
            }
        }
        if self.w().post.mail.iter().any(|m| !m.read) {
            if let Some(t) = self.prop("mailbox") {
                self.beside(t)?;
                self.tap(Act::Interact);
                self.wait(4);
                self.did("letters")
            }
        }
        if self.w().p.inv.iter().flatten().any(|s| self.for_sale(s)) {
            if let Some(t) = self.prop("shipbin") {
                self.beside(t)?;
                self.tap(Act::Interact);
                self.step();
                for i in 0..self.w().p.inv.len() {
                    if self.r.g.menu == Some(Menu::Of(Ui::Ship)) && self.w().p.inv[i].as_ref().is_some_and(|s| self.for_sale(s)) {
                        let n = self.w().ship.len();
                        if self.click("inv", &[i as u32]) && self.w().ship.len() > n {
                            self.did("shipped")
                        }
                    }
                }
                self.attend()
            }
        }
        Ok(())
    }
    /// Spare produce: one of each thing is kept for presents and for the notice boards.
    fn for_sale(&self, s: &Stack) -> bool {
        let wanted =
            self.w().errands.iter().any(|(id, v)| matches!(errand(id).legs[v.0 as usize].step, Step::Bring(i, ..) if i == s.id));
        s.price() > 0 && matches!(s.id.def().cat, Cat::Crop | Cat::Fish | Cat::Gem | Cat::Animal) && !wanted && s.n > 1
    }
    fn nearest(&self, v: impl Iterator<Item = Spot>) -> Option<Spot> {
        let p = self.w().p.tile();
        v.min_by_key(|t| ((t.0 - p.0).abs() + (t.1 - p.1).abs(), t.0, t.1))
    }
    /// Seeds, and whatever else is wanted.
    fn shopping(&mut self) -> Did {
        self.travel(MapId::Store)?;
        let t = self.prop("counter").ok_or(Stop::NoWay)?;
        self.beside(t)?;
        self.tap(Act::Interact);
        self.wait_for_menu();
        if self.r.g.menu != Some(Menu::Of(Ui::Shop("store".into()))) {
            self.attend();
            return Err(Stop::NoWay);
        }
        let season = self.w().season();
        let days = 28 - self.w().dom();
        let stock = self.w().shop_stock("store");
        // the dearest seed that can be paid for a few times over and still has time to ripen
        let best = stock
            .iter()
            .enumerate()
            .filter(|(_, (s, p))| {
                s.id.def().cat == Cat::Seed
                    && *p * 6 <= self.w().p.gold
                    && DATA
                        .crops
                        .iter()
                        .any(|c| c.seeds == s.id && c.seasons[season] && c.stages.iter().map(|d| *d as u32).sum::<u32>() < days)
            })
            .max_by_key(|(_, (_, p))| *p)
            .map(|(k, (_, p))| (k, *p));
        if let Some((k, _)) = best {
            for _ in 0..k {
                self.tap(Act::Down)
            }
            for _ in 0..3 {
                let g = self.w().p.gold;
                self.tap(Act::Alt);
                if self.w().p.gold < g {
                    self.did("bought")
                }
            }
        }
        self.attend();
        Ok(())
    }
    fn wait_for_menu(&mut self) {
        for _ in 0..10 {
            if self.r.g.menu.is_some() {
                break;
            }
            self.step()
        }
    }
    /// Finds somebody and talks to them.
    fn greet(&mut self, i: usize) -> Did {
        let m = self.w().npcs[i].map;
        self.travel(m)?;
        let near = |w: &World, t: Spot| {
            let n = &w.npcs[i];
            let q = sim::map::tile_at(n.x, n.y - 4.0);
            (q.0 - t.0).abs() + (q.1 - t.1).abs() == 1
        };
        self.walk(&near)?;
        if self.w().npcs[i].map != self.w().p.map {
            return Err(Stop::Moved);
        }
        let n = &self.w().npcs[i];
        let q = sim::map::tile_at(n.x, n.y - 4.0);
        self.face(q);
        self.hold(&|s| !s.giftable());
        self.face(q);
        let (was, told) = (self.w().npcs[i].talked, self.w().errands.clone());
        self.tap(Act::Interact);
        self.wait(3);
        if self.w().npcs[i].talked && !was || self.w().errands != told {
            self.did("talked")
        }
        if !self.w().npcs[i].gifted {
            let love = |s: &Stack| s.giftable() && self.r.g.w.taste(i, s.id) > 0;
            let k = self.w().p.inv.iter().flatten().find(|s| love(s)).cloned();
            if let Some(k) = k {
                self.hold(&|s| s.id == k.id && s.q == k.q);
                if near(self.w(), self.w().p.tile()) {
                    let n = &self.w().npcs[i];
                    let q = sim::map::tile_at(n.x, n.y - 4.0);
                    self.face(q);
                    self.tap(Act::Use);
                    self.wait(3);
                    if self.w().npcs[i].gifted {
                        self.did("gifts")
                    }
                }
            }
        }
        Ok(())
    }
    /// Whatever grows by the wayside on this map.
    fn forage(&mut self, m: MapId) -> Did {
        self.travel(m)?;
        for _ in 0..12 {
            let v: Vec<Spot> =
                self.w().objs.get(&m).into_iter().flatten().filter(|o| matches!(o.1, Obj::Forage(_))).map(|o| *o.0).collect();
            let Some(t) = self.nearest(v.into_iter().filter(|t| !self.skip.contains(&format!("{t:?}")))) else { break };
            if self.late() {
                break;
            }
            match self.beside(t) {
                Err(Stop::NoWay) => {
                    // behind trees: it can be had with an axe, and they don't look that far ahead
                    *self.gave_up.entry("something behind the trees".into()).or_default() += 1;
                    self.skip.insert(format!("{t:?}"));
                    continue;
                }
                r => r?,
            }
            self.tap(Act::Interact);
            self.wait(10);
            if self.w().obj(m, t.0, t.1).is_some_and(|o| matches!(o, Obj::Forage(_))) {
                break;
            }
            self.did("foraged")
        }
        Ok(())
    }
    /// Does what the job in hand asks for next.
    fn errand_step(&mut self, id: &str) -> Did {
        let (k, _) = self.w().errands[id];
        match errand(id).legs[k as usize].step.clone() {
            Step::Go(s) => {
                let (m, x, y) = sim::map::resolve_spot(&s).unwrap();
                self.travel(m)?;
                let r = self.walk(&|_, t| (t.0 - x).abs() <= 1 && (t.1 - y).abs() <= 1);
                if r == Err(Stop::NoWay) {
                    self.wrong.insert(format!("job {id}: there's no way to {s}"));
                }
                r?;
                self.wait(40)
            }
            _ => {
                let i = errand(id).with(k as usize).unwrap();
                self.greet(i)?
            }
        }
        if self.w().errands.get(id).is_none_or(|v| v.0 != k) {
            self.did("jobs");
            Ok(())
        } else {
            Err(Stop::Stuck)
        }
    }
    /// Takes what is pinned to a board.
    fn read_board(&mut self, m: MapId, board: &'static str) -> Did {
        self.travel(m)?;
        let spots: Vec<Spot> = {
            let w = self.w();
            let map = w.map(m);
            map.props
                .iter()
                .filter(|p| p.kind == "board" || p.kind == "innboard")
                .filter(|p| m != MapId::Town || (p.x > 76) == (board == "harbour"))
                .flat_map(|p| (0..map.h).flat_map(move |y| (0..map.w).map(move |x| (x, y))).filter(|t| p.covers(t.0, t.1)))
                .collect()
        };
        let r = self.walk(&|_, t| spots.contains(&(t.0, t.1 - 1)));
        if r == Err(Stop::NoWay) {
            self.wrong.insert(format!("there's no way to the notices: {board} {spots:?}"));
        }
        r?;
        let p = self.w().p.tile();
        self.face((p.0, p.1 - 1));
        self.tap(Act::Interact);
        self.wait_for_menu();
        if board == "town" {
            self.click("folk", &[]);
        }
        for _ in 0..3 {
            let n = self.w().errands.len();
            self.click("er0", &[]);
            if self.w().errands.len() > n {
                self.did("taken on")
            }
        }
        self.attend();
        Ok(())
    }

    // ---- the mine ---------------------------------------------------------------------------------------------

    fn leave_mine(&mut self) -> Did {
        let way = self.w().map(MapId::Mine).warps.iter().any(|x| x.to != MapId::Mine);
        if way {
            let r = self.walk(&|w, t| w.map(MapId::Mine).warp_at(t.0, t.1).is_some_and(|x| x.to != MapId::Mine));
            if self.w().p.map != MapId::Mine {
                return Ok(());
            }
            r
        } else {
            Err(Stop::NoWay)
        }
    }
    /// An afternoon in the mine, until hurt, tired or late.
    fn mining(&mut self) -> Did {
        self.travel(MapId::Mountain)?;
        let t = self.prop("mine_gate").ok_or(Stop::NoWay)?;
        self.beside(t)?;
        self.tap(Act::Interact);
        self.wait_for_menu();
        if self.r.g.menu == Some(Menu::Of(Ui::Lift)) {
            let f = self.w().deepest / 5 * 5;
            self.click(&format!("fl{f}"), &[]);
        }
        self.wait(20);
        if self.w().p.map != MapId::Mine {
            // the sword comes first
            self.beside(t)?;
            self.tap(Act::Interact);
            self.wait(20)
        }
        let mut floor = 0;
        let mut spent = 0;
        while self.w().p.map == MapId::Mine {
            let f = self.w().mine.as_ref().map_or(0, |m| m.floor);
            if f != floor {
                (floor, spent) = (f, 0);
                self.did("floors");
            }
            spent += 1;
            let p = &self.w().p;
            if p.health < p.max_health * 0.4 || p.stamina < 25.0 || self.w().min > 1200.0 || spent > 90 {
                return self.leave_mine();
            }
            // something with teeth, close by
            let near = |w: &World| {
                w.mine.as_ref().and_then(|m| {
                    let d = |q: &sim::mine::Mon| (q.x - w.p.x).powi(2) + (q.y - w.p.y).powi(2);
                    m.mons
                        .iter()
                        .filter(|q| !q.dead && q.there() && d(q) < 46.0 * 46.0)
                        .min_by(|a, b| d(a).total_cmp(&d(b)))
                        .map(|q| (q.x, q.y))
                })
            };
            if let Some((x, y)) = near(self.w()) {
                if self.hold(&|s| s.id.def().cat == Cat::Tool && s.id.key() == "sword") {
                    for _ in 0..40 {
                        let Some((x, y)) = near(self.w()) else { break };
                        let (dx, dy) = (x - self.w().p.x, y - self.w().p.y);
                        self.let_go();
                        let a = match Dir::of(dx, dy) {
                            Dir::Up => Act::Up,
                            Dir::Down => Act::Down,
                            Dir::Left => Act::Left,
                            Dir::Right => Act::Right,
                        };
                        self.r.i.press(a);
                        self.step();
                        if dx.abs().max(dy.abs()) < 26.0 {
                            self.r.i.release(a);
                            self.tap(Act::Use)
                        } else {
                            for _ in 0..4 {
                                self.step()
                            }
                        }
                        self.attend();
                        if self.w().p.health < self.w().p.max_health * 0.3 || self.w().p.map != MapId::Mine {
                            break;
                        }
                    }
                    self.let_go();
                    self.did("fights");
                    continue;
                }
                let _ = (x, y);
            }
            let find = |w: &World, f: &dyn Fn(&Obj) -> bool| {
                let v: Vec<Spot> = w.objs.get(&MapId::Mine).into_iter().flatten().filter(|o| f(o.1)).map(|o| *o.0).collect();
                v
            };
            let open = find(self.w(), &|o| matches!(o, Obj::Ladder | Obj::Lever(false) | Obj::Treasure(_)));
            let rocks = find(self.w(), &|o| matches!(o, Obj::Rock { .. }));
            let next = |p: Spot, v: &[Spot]| v.iter().find(|q| (q.0 - p.0).abs() + (q.1 - p.1).abs() == 1).copied();
            let (v, dig) = if open.is_empty() { (rocks, true) } else { (open, false) };
            if v.is_empty() {
                return self.leave_mine();
            }
            let r = self.walk(&|w, t| next(t, &v).is_some() || near(w).is_some() && t == w.p.tile());
            if r == Err(Stop::NoWay) {
                return self.leave_mine();
            }
            if r.is_err() {
                continue;
            }
            let Some(q) = next(self.w().p.tile(), &v) else { continue };
            self.face(q);
            if dig {
                self.hold(&|s| s.id.key() == "pick");
                for _ in 0..8 {
                    if self.w().obj(MapId::Mine, q.0, q.1).is_none() {
                        self.did("rocks");
                        break;
                    }
                    self.swing()
                }
            } else {
                self.tap(Act::Interact);
                self.wait(16)
            }
        }
        Ok(())
    }

    // ---- the day ----------------------------------------------------------------------------------------------

    /// Open the journal and collect what the day's work pays.
    fn get_paid(&mut self) {
        for _ in 0..12 {
            let n = self.w().rewards.len();
            if n == 0 {
                return;
            }
            self.attend();
            self.tap(Act::Journal);
            self.wait_for_menu();
            self.step();
            if self.r.g.menu.is_none() {
                // too late in the night for paperwork
                let w = self.w();
                self.note(format!("no journal at {:.1}, scene {}, talk {}", w.hour(), w.scene.is_some(), w.chat.is_some()));
                return;
            }
            let hit = self.click("collect", &[]);
            self.attend();
            if !hit || self.w().rewards.len() == n {
                self.wrong.insert(format!("the journal won't pay for {:?}", self.w().rewards));
                return;
            }
            self.did("paid")
        }
    }
    /// Goes home to bed, or stays up till two if the bed can't be got to.
    fn sleep(&mut self) {
        for k in 0..3 {
            self.attend();
            if self.w().day != self.day {
                return;
            }
            let r = self.travel(MapId::FarmHouse).and_then(|_| {
                let t = self.prop("bigbed").ok_or(Stop::NoWay)?;
                self.beside(t)
            });
            if r.is_ok() {
                self.tap(Act::Interact);
                self.wait_for_menu();
                self.click("slp", &[]);
                self.wait(4);
                if self.w().day != self.day {
                    return self.attend();
                }
            }
            if k == 2 {
                self.note(format!("couldn't get to bed: {r:?}"));
                *self.gave_up.entry("bed".into()).or_default() += 1;
            }
        }
        // up all night, then
        for _ in 0..40_000 {
            if self.w().day != self.day {
                break;
            }
            self.step();
            if self.busy() {
                self.attend()
            }
        }
        self.attend()
    }

    /// What would be best to do now, and what it is called.
    fn think(&self) -> Option<(String, Job)> {
        let w = self.w();
        let h = w.hour();
        let mut v: Vec<(i32, String, Job)> = vec![];
        let mut add = |p: i32, n: String, j: Job| {
            if !self.skip.contains(&n) {
                v.push((p, n, j))
            }
        };
        add(90, "the farm".into(), Job::Farm);
        for (id, m, a, b) in w.scenes_waiting() {
            if h >= a && h < b - 0.5 {
                let aimed = self.goals.iter().any(|g| g.what == format!("scene:{id}"));
                add(if aimed { 99 } else { 70 }, format!("scene {id}"), Job::Scene(id, m))
            }
        }
        for (id, (k, _)) in &w.errands {
            let leg = &errand(id).legs[*k as usize];
            let (have, n) = w.leg_progress(id);
            let ready = matches!(leg.step, Step::Go(_) | Step::Talk(_)) || have >= n;
            let there = errand(id).with(*k as usize).is_none_or(|i| self.about(i));
            if ready && there {
                add(80, format!("job {id} {k}"), Job::Errand(id.clone()))
            }
        }
        for (b, m) in [("town", MapId::Town), ("harbour", MapId::Town), ("inn", MapId::Inn), ("mine", MapId::Mountain)] {
            if !w.pinned(b).is_empty() && w.errands.len() < 6 {
                add(60, format!("notices {b}"), Job::Board(m, b))
            }
        }
        let now = w.season();
        let seeds: u32 =
            w.p.inv.iter().flatten().filter(|s| DATA.crops.iter().any(|c| c.seeds == s.id && c.seasons[now])).map(|s| s.n).sum();
        if seeds < 4 && w.p.gold > 150 && (9.0..16.5).contains(&h) && w.weekday() != 2 && w.season() != 3 {
            add(75, "seeds".into(), Job::Shop)
        }
        if w.flag("mine_open")
            && h < 16.0
            && w.p.stamina > 60.0
            && (w.day % 2 == 0 || self.goals.iter().any(|g| g.what == "floor" && !g.met(self)))
        {
            add(if self.goals.iter().any(|g| g.what == "floor") { 72 } else { 40 }, "the mine".into(), Job::Mine)
        }
        for (i, n) in w.npcs.iter().enumerate() {
            if self.about(i) && !n.talked {
                let far = if n.map == w.p.map { 0 } else { 6 };
                let d = if far == 0 { (((n.x - w.p.x).abs() + (n.y - w.p.y).abs()) / 64.0) as i32 } else { 8 };
                add(if n.met { 50 } else { 58 } - far - d.min(12), format!("say hello to {}", DATA.npcs[i].id), Job::Greet(i))
            }
        }
        if h < 18.0 {
            for m in [MapId::Forest, MapId::Beach, MapId::Mountain] {
                add(if w.day % 3 == m as u32 % 3 { 45 } else { 20 }, format!("a walk on the {}", m.key()), Job::Forage(m))
            }
        }
        v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        v.into_iter().next().map(|x| (x.1, x.2))
    }
    fn about(&self, i: usize) -> bool {
        let w = self.w();
        let n = &w.npcs[i];
        !w.npc_hidden(i) && !w.asleep(i) && !w.private(i) && !n.moving && n.map != MapId::Void && self.route(n.map).is_some()
    }

    /// One whole day, from getting up to going to bed.
    pub fn play_day(&mut self) {
        self.attend();
        self.day = self.w().day;
        self.skip.clear();
        self.tally.clear();
        if let Some(l) = &mut self.long {
            l.affairs(&mut self.r.g.w);
            self.gold = self.r.g.w.p.gold;
            self.attend()
        }
        let (gold, scenes) = (self.w().p.gold, self.w().seen_events.clone());
        while !self.late() {
            self.attend();
            if self.late() {
                break;
            }
            let Some((name, job)) = self.think() else {
                // nothing to do but sit and watch the world go by
                self.wait(60);
                if self.w().hour() > 21.0 {
                    break;
                }
                // people move on, so everybody is worth another look later
                if self.w().min as u32 % 120 < 3 {
                    self.skip.retain(|s| !s.starts_with("say hello"))
                }
                continue;
            };
            let r = match &job {
                Job::Farm => self.farm_work(),
                Job::Shop => self.shopping(),
                Job::Mine => self.mining(),
                Job::Scene(id, m) => self.travel(*m).and_then(|_| {
                    self.wait(20);
                    if self.w().seen_events.contains(*id) {
                        Ok(())
                    } else {
                        Err(Stop::Late)
                    }
                }),
                Job::Errand(id) => self.errand_step(id),
                Job::Board(m, b) => self.read_board(*m, b),
                Job::Greet(i) => self.greet(*i),
                Job::Forage(m) => self.forage(*m),
            };
            self.let_go();
            self.attend();
            self.note(match &r {
                Ok(()) => name.clone(),
                Err(e) => format!("{name}: {e:?}"),
            });
            if let Err(e) = r {
                if e != Stop::Moved {
                    let kind = name.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
                    *self.gave_up.entry(format!("{kind} ({e:?})")).or_default() += 1
                }
            }
            self.skip.insert(name);
        }
        if self.w().day == self.day {
            self.get_paid();
            self.sleep()
        }
        self.write_up(gold, &scenes)
    }
    fn write_up(&mut self, gold: i64, before: &BTreeSet<String>) {
        let w = self.w();
        let did: Vec<String> = self.tally.iter().map(|(k, n)| format!("{k} {n}")).collect();
        let new: Vec<&String> = w.seen_events.iter().filter(|e| !before.contains(*e)).collect();
        let goals: Vec<String> = self.goals.iter().map(|g| format!("{} {}/{}", g.what, g.have(self).min(g.n), g.n)).collect();
        let l = format!(
            "day {:>3} {} {:>2}  gold {:>5} ({:+})  {}{}  [{}]",
            self.day + 1,
            sim::data::SEASONS[(self.day / 28 % 4) as usize],
            self.day % 28 + 1,
            w.p.gold,
            w.p.gold - gold,
            did.join(", "),
            if new.is_empty() { String::new() } else { format!("  saw {new:?}") },
            goals.join(", ")
        );
        self.diary.push(l);
        if let Some(l) = &mut self.long {
            l.night(&self.r.g.w, self.day)
        }
        self.reload()
    }
    /// What was saved overnight has to be the world that is being played.
    fn reload(&mut self) {
        let Ok(s) = self.w().save() else {
            self.wrong.insert("the game can't be saved".into());
            return;
        };
        match World::load(&s) {
            Ok(w) => {
                if w.save().ok().as_ref() != Some(&s) {
                    self.wrong.insert(format!("day {}: a loaded game isn't the one that was saved", self.day + 1));
                }
            }
            Err(e) => {
                self.wrong.insert(format!("day {}: the save doesn't load: {e}", self.day + 1));
            }
        }
    }

    // ---- is the world all right? ------------------------------------------------------------------------------

    /// Once every game hour.
    fn look_over(&mut self) {
        let w = &self.r.g.w;
        let at = format!("day {} {}", w.day + 1, w.clock());
        let mut bad = vec![];
        let p = &w.p;
        let t = p.tile();
        if !(p.x.is_finite() && p.y.is_finite()) || !w.map(p.map).inside(t.0, t.1) {
            bad.push(format!("the farmer is off the map: {} {t:?}", p.map.key()))
        } else if w.scene.is_none()
            && p.seat.is_none()
            && w.map(p.map).is_deep(t.0, t.1)
            && !w.frozen(p.map)
            && w.obj(p.map, t.0, t.1).is_none()
        {
            bad.push(format!("the farmer is in deep water: {} {t:?}", p.map.key()))
        }
        if p.gold < 0 || p.stamina > p.max_stamina + 0.5 || p.health > p.max_health + 0.5 || p.health < 0.0 {
            bad.push(format!("gold {} energy {} health {}", p.gold, p.stamina, p.health))
        }
        for s in p.inv.iter().flatten() {
            if s.n == 0 || s.n > s.max() {
                bad.push(format!("{} of {} in one place", s.n, s.id.key()))
            }
        }
        for (i, n) in w.npcs.iter().enumerate() {
            let id = &DATA.npcs[i].id;
            if w.npc_hidden(i) || n.map == MapId::Void {
                self.stood.remove(&i);
                continue;
            }
            let t = sim::map::tile_at(n.x, n.y);
            if !(n.x.is_finite() && n.y.is_finite()) || !w.map(n.map).inside(t.0, t.1) {
                bad.push(format!("{id} is off the map {}", n.map.key()))
            }
            // on the way somewhere, and not a step further than an hour ago
            let was = self
                .stood
                .insert(i, (n.x, n.y, w.min, if n.path.is_empty() || n.stroll > 0 { String::new() } else { n.goal.clone() }));
            if let Some((x, y, m, goal)) = was {
                let same = (x - n.x).abs() + (y - n.y).abs() < 2.0;
                // with no steps left they have arrived, and may be pottering about
                if same
                    && !n.path.is_empty()
                    && n.stroll == 0
                    && w.min > m
                    && w.min - m > 50.0
                    && goal == n.goal
                    && !n.goal.contains("dance")
                    && w.scene.is_none()
                    && w.p.map != n.map
                {
                    bad.push(format!(
                        "{id} has been stuck for an hour on {} at {t:?}, going to {} by {:?}",
                        n.map.key(),
                        n.goal,
                        n.path.front()
                    ))
                }
            }
        }
        for (id, v) in &w.errands {
            if v.0 as usize >= errand(id).legs.len() {
                bad.push(format!("job {id} is at step {} of {}", v.0, errand(id).legs.len()))
            }
        }
        for s in w.soil.values() {
            if s.crop.as_ref().is_some_and(|c| c.stage as usize > c.def().stages.len()) {
                bad.push("a crop is older than it can be".into())
            }
        }
        for b in bad {
            self.wrong.insert(format!("{at}: {b}"));
        }
    }

    /// What came of the goals, and everything that was wrong on the way.
    pub fn report(&self) -> String {
        let mut s = String::new();
        for g in &self.goals {
            s += &format!("{}  {} {} ({} so far)\n", if g.met(self) { "ok   " } else { "MISS " }, g.what, g.n, g.have(self))
        }
        for (k, n) in &self.gave_up {
            s += &format!("gave up {n}x: {k}\n")
        }
        for b in &self.wrong {
            s += &format!("WRONG {b}\n")
        }
        s
    }
}

enum Job {
    Farm,
    Shop,
    Mine,
    Scene(&'static str, MapId),
    Errand(String),
    Board(MapId, &'static str),
    Greet(usize),
    Forage(MapId),
}

/// Play until every goal is met or the days run out.
pub fn live(seed: u64, days: u32, goals: Vec<Goal>, polish: bool, chatty: bool) -> Player {
    use sim::lang;
    if polish {
        lang::set(lang::Lang::Polish, seed % 2 == 1)
    }
    lang::watch();
    let mut p = Player::new(seed, goals);
    p.chatty = chatty;
    for _ in 0..days {
        p.play_day();
        if p.done() {
            break;
        }
    }
    let done: HashSet<String> = lang::POLISH.pairs().map(|p| p.1.clone()).collect();
    for m in lang::missing() {
        // names stay as they are, and some words are asked for twice
        let name =
            m.strip_suffix(" ♥").is_some_and(|n| DATA.npcs.iter().any(|d| d.first == n || d.name == n || lang::tr(&d.name) == n));
        if !name && !done.contains(&m) {
            p.wrong.insert(format!("still English: {m:?}"));
        }
    }
    p
}

/// Years of it, telling each day as it goes by.
pub fn live_with(seed: u64, days: u32, mut tell: impl FnMut(&str)) -> Player {
    let mut p = Player::new(seed, vec![]);
    p.long = Some(Default::default());
    for _ in 0..days {
        p.play_day();
        tell(p.diary.last().unwrap())
    }
    p
}
