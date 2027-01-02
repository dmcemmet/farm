//! Villagers: schedules, pathfinding across maps, conversation, gifts, romance.
use crate::data::*;
use crate::map::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// A neighbour as they are now. Who they are is in `NpcDef`, at the same place in the list. Only what lies between you
/// is saved here; where they stand goes in `world/moment.rs`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Npc {
    /// Friendship. `hearts` turns it into hearts.
    pub points: i32,
    pub met: bool,
    /// Today.
    pub talked: bool,
    /// Today.
    pub gifted: bool,
    pub dating: bool,
    /// What you have seen them make of a present.
    pub gifts_known: Vec<ItemId>,
    #[serde(skip, default = "vmap")]
    pub map: MapId,
    #[serde(skip)]
    pub x: f32,
    #[serde(skip)]
    pub y: f32,
    #[serde(skip)]
    pub dir: Dir,
    /// The tiles still to walk, through doors and over several maps.
    #[serde(skip)]
    pub path: VecDeque<(MapId, i32, i32)>,
    /// The spot they are at, or on their way to.
    #[serde(skip)]
    pub goal: String,
    #[serde(skip)]
    pub moving: bool,
    /// How far through a step they are, for the drawing.
    #[serde(skip)]
    pub walk: f32,
    /// Seconds to stand still, as when somebody is talking to them.
    #[serde(skip)]
    pub pause: f32,
    /// How many everyday lines they have been asked for, so that they don't say the same one twice running.
    #[serde(skip)]
    pub line_no: u32,
    /// On a short wander about the place they were sent to.
    #[serde(skip)]
    pub stroll: u8,
    /// Seconds until they next do something where they stand.
    #[serde(skip)]
    pub wait: f32,
}
fn vmap() -> MapId {
    MapId::Void
}

/// Everybody, before you have met any of them.
pub fn spawn_all() -> Vec<Npc> {
    DATA.npcs
        .iter()
        .map(|_| Npc {
            points: 0,
            met: false,
            talked: false,
            gifted: false,
            dating: false,
            gifts_known: vec![],
            map: MapId::Void,
            x: 24.0,
            y: 24.0,
            dir: Dir::Down,
            path: VecDeque::new(),
            goal: String::new(),
            moving: false,
            walk: 0.0,
            pause: 0.0,
            line_no: 0,
            stroll: 0,
            wait: 0.0,
        })
        .collect()
}

/// So many pixels further along the way.
pub(crate) fn step_along(n: &mut Npc, mut left: f32) {
    while left > 0.0 {
        let Some(&(m, tx, ty)) = n.path.front() else { break };
        let (gx, gy) = (tx as f32 * TILE + 8.0, ty as f32 * TILE + 13.0);
        if m != n.map {
            n.map = m;
            n.x = gx;
            n.y = gy;
            n.path.pop_front();
            continue;
        }
        let (dx, dy) = (gx - n.x, gy - n.y);
        let d = (dx * dx + dy * dy).sqrt();
        n.moving = true;
        if d > 0.5 {
            n.dir = Dir::of(dx, dy)
        }
        if d <= left {
            n.x = gx;
            n.y = gy;
            n.walk += d;
            left -= d.max(0.01);
            n.path.pop_front();
            if n.path.is_empty() {
                n.dir = Dir::Down
            }
        } else {
            n.x += dx / d * left;
            n.y += dy / d * left;
            n.walk += left;
            left = 0.0;
        }
    }
}

/// Cumulative points for each heart, between Mistria's gentle curve and Stardew's flat 250.
pub const HEARTS: [i32; 10] = [80, 180, 290, 420, 570, 750, 950, 1180, 1440, 1755];
impl Npc {
    pub fn hearts(&self) -> u32 {
        HEARTS.iter().filter(|h| self.points >= **h).count() as u32
    }
    pub fn tile(&self) -> (i32, i32) {
        tile_at(self.x, self.y - 2.0)
    }
}

fn walk_cost(g: G) -> Option<u32> {
    match g {
        G::Water => None,
        g if g.solid() => None,
        G::Cobble | G::Plank | G::Floor | G::Rug => Some(10),
        G::Dirt => Some(11),
        _ => Some(22),
    }
}

/// Grid A* on one map. The goal tile itself may be solid (beds, chairs).
pub fn astar(m: &Map, block: &dyn Fn(i32, i32) -> bool, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
    let ix = |p: (i32, i32)| (p.1 * m.w + p.0) as usize;
    if !m.inside(from.0, from.1) || !m.inside(to.0, to.1) {
        return None;
    }
    let mut best = vec![u32::MAX; (m.w * m.h) as usize];
    let mut prev = vec![u32::MAX; (m.w * m.h) as usize];
    let mut q = BinaryHeap::new();
    let h = |p: (i32, i32)| ((p.0 - to.0).abs() + (p.1 - to.1).abs()) as u32 * 10;
    best[ix(from)] = 0;
    q.push((std::cmp::Reverse(h(from)), from));
    while let Some((_, p)) = q.pop() {
        if p == to {
            let mut v = vec![p];
            let mut k = ix(p);
            while prev[k] != u32::MAX {
                k = prev[k] as usize;
                v.push((k as i32 % m.w, k as i32 / m.w));
            }
            v.reverse();
            return Some(v);
        }
        for d in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let n = (p.0 + d.0, p.1 + d.1);
            if !m.inside(n.0, n.1) {
                continue;
            }
            let c = if n == to {
                10
            } else {
                if m.is_solid(n.0, n.1) || block(n.0, n.1) || m.warp_at(n.0, n.1).is_some() {
                    continue;
                }
                match walk_cost(m.at(n.0, n.1)) {
                    Some(c) => c,
                    None => continue,
                }
            };
            let g = best[ix(p)] + c;
            if g < best[ix(n)] {
                best[ix(n)] = g;
                prev[ix(n)] = ix(p) as u32;
                q.push((std::cmp::Reverse(g + h(n)), n));
            }
        }
    }
    None
}

/// The fewest maps to go through from one place to another, and of those ways the one with the least walking in it.
fn map_route(from: (MapId, i32, i32), to: (MapId, i32, i32)) -> Option<Vec<MapId>> {
    let far = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() + (a.1 - b.1).abs();
    // where you come in to each map, how far you've walked by then, and where from
    let mut came: HashMap<MapId, ((i32, i32), i32, MapId)> = HashMap::from([(from.0, ((from.1, from.2), 0, from.0))]);
    let mut edge = vec![from.0];
    while !came.contains_key(&to.0) && !edge.is_empty() {
        let mut next: Vec<(MapId, (i32, i32), i32, MapId)> = vec![];
        for m in edge {
            let (at, d, _) = came[&m];
            for w in static_map(m).warps.iter().filter(|w| !came.contains_key(&w.to)) {
                let mut d = d + far(at, (w.x, w.y));
                if w.to == to.0 {
                    d += far((w.tx, w.ty), (to.1, to.2))
                }
                match next.iter_mut().find(|n| n.0 == w.to) {
                    Some(n) if n.2 <= d => {}
                    Some(n) => *n = (w.to, (w.tx, w.ty), d, m),
                    None => next.push((w.to, (w.tx, w.ty), d, m)),
                }
            }
        }
        edge = next.iter().map(|n| n.0).collect();
        came.extend(next.into_iter().map(|n| (n.0, (n.1, n.2, n.3))))
    }
    let mut v = vec![to.0];
    while *v.last()? != from.0 {
        v.push(came.get(v.last()?)?.2)
    }
    v.reverse();
    Some(v)
}

impl World {
    /// The way from one place to another, over as many maps as it takes. None if there isn't one.
    pub fn find_path(&self, from: (MapId, i32, i32), to: (MapId, i32, i32)) -> Option<VecDeque<(MapId, i32, i32)>> {
        let route = map_route(from, to)?;
        let mut out = VecDeque::new();
        let mut cur = (from.1, from.2);
        for i in 0..route.len() {
            let m = self.map(route[i]);
            let objs = self.objs.get(&route[i]);
            let block = |x: i32, y: i32| {
                objs.and_then(|o| o.get(&(x, y))).is_some_and(|o| o.solid())
                    || self.work_sign(route[i], x, y)
                    || self.pegged_out(route[i]).any(|p| p.solid && p.covers(x, y))
                    || route[i] == MapId::Farm && self.farm_building_blocks(x, y)
            };
            if i + 1 == route.len() {
                for p in astar(m, &block, cur, (to.1, to.2))?.into_iter().skip(1) {
                    out.push_back((route[i], p.0, p.1))
                }
            } else {
                // nearest warp that leads the right way
                let w =
                    m.warps.iter().filter(|w| w.to == route[i + 1]).min_by_key(|w| (w.x - cur.0).abs() + (w.y - cur.1).abs())?;
                for p in astar(m, &block, cur, (w.x, w.y))?.into_iter().skip(1) {
                    out.push_back((route[i], p.0, p.1))
                }
                out.push_back((w.to, w.tx, w.ty));
                cur = (w.tx, w.ty);
            }
        }
        Some(out)
    }

    /// Which schedule applies today.
    pub fn sched_for(&self, i: usize) -> &'static Vec<(u32, String)> {
        let d = &DATA.npcs[i];
        let day = DAYS[self.weekday()].to_lowercase();
        let season = SEASONS[self.season()].to_lowercase();
        let get = |k: &str| d.sched.iter().find(|s| s.0 == k).map(|s| &s.1);
        // moving house changes everything about their day
        if d.id == "toby" && !self.shut(MapId::Bakery) {
            if let Some(s) = get("bakery") {
                return s;
            }
        }
        // on Wednesdays the town's children have somebody new to sit behind
        if d.id == "liss" && self.weekday() == 2 && self.flag("fen_done") && !self.shut(MapId::School) {
            if let Some(s) = get("lessons") {
                return s;
            }
        }
        if d.id == "sable" && self.weekday() == 3 && self.flag("hush_done") {
            if let Some(s) = get("listening") {
                return s;
            }
        }
        if d.id == "caspian" && self.weekday() == 6 && !self.raining() && self.flag("built_bandstand") {
            if let Some(s) = get("bandstand") {
                return s;
            }
        }
        (if self.raining() || self.weather == Weather::Snow && self.season() == 3 && self.dom() % 3 == 0 {
            get("rain")
        } else {
            None
        })
        .or_else(|| get(&day))
        .or_else(|| get(&season))
        .or_else(|| get("default"))
        .expect("default schedule")
    }

    /// They aren't about at all today.
    pub fn npc_hidden(&self, i: usize) -> bool {
        match DATA.npcs[i].id.as_str() {
            "vesper" => !self.flag("vesper_met"),
            "isolde" => !self.flag("lantern_lit"),
            "hobb" | "liss" => !self.flag("fen_open"),
            // here every day until the vote, and at weekends after it
            "varley" => !self.flag("varley_here") || self.flag("varley_over") && self.weekday() < 4,
            // grown up and gone, but home on the Friday coach, and all winter
            "pim" | "poppy" | "finn"
                if self.seen_events.contains("send_off")
                    && !self.seen_events.contains("roll_again")
                    && self.weekday() < 4
                    && self.season() != 3 =>
            {
                true
            }
            id => self.not_arrived(id),
        }
    }
    /// Where the timetable wants them at `now`, passing over houses that are still ruins.
    pub(crate) fn sched_goal(&self, i: usize, now: u32) -> Option<String> {
        if DATA.npcs[i].id == "silas" {
            if let Some(k) = self.next_lamp(now) {
                return Some(format!("town.lamp{k}"));
            }
        }
        let Some(g) = self.timetable(i, now) else {
            // not out of the door yet
            return self.habit(i, now, &DATA.npcs[i].home);
        };
        self.habit(i, now, &g).or(Some(g))
    }
    /// The same, for somebody who never needs a bath.
    pub(crate) fn timetable(&self, i: usize, now: u32) -> Option<String> {
        // builders spend the working day on the site
        if (540..1020).contains(&now)
            && !self.raining()
            && self.weekday() < 5
            && matches!(DATA.npcs[i].id.as_str(), "rowan" | "jory")
        {
            let (town, farm) = self.building_at();
            let rowan = DATA.npcs[i].id == "rowan";
            // with two jobs on, they take one each
            if let Some(s) = if rowan { farm.or(town) } else { town.or(farm) } {
                // for jobs indoors they do their sawing out by the front wall
                let (map, id) = if s.map == MapId::FarmHouse { ("farm", "roof") } else { (s.map.key(), s.id) };
                return Some(format!("{map}.work_{id}_{}", if rowan { "a" } else { "b" }));
            }
        }
        if let Some(g) = self.inn_goal(i, now) {
            return Some(g);
        }
        if let Some((o, k)) = self.outing(i, now) {
            return Some(format!("{}+{k}", o.spot));
        }
        // once the evening winds down it is time for bed, not for another chair at the inn
        let late = now >= 1200 && self.inn_goal(i, 1140).is_some();
        self.sched_for(i)
            .iter()
            .rev()
            .filter(|e| e.0 <= now)
            .map(|e| &e.1)
            .find(|g| !(late && g.starts_with("inn.") && !g.contains("bed_") && !g.contains("room_")))
            .or_else(|| late.then_some(&self.sched_for(i).last().unwrap().1))
            .filter(|g| resolve_spot(g).is_none_or(|s| !self.shut(s.0)))
            .cloned()
    }

    /// Puts everybody where they wake up, or wherever they ought to be by now.
    pub fn place_npcs_for_day(&mut self) {
        self.light_up();
        self.greeted.clear();
        for i in 0..self.npcs.len() {
            // Before their first entry of the day people are at home.
            let home = if self.p.spouse == Some(i) {
                "farmhouse.bed_side"
            } else if DATA.npcs[i].id == "isolde" {
                "lamphouse.table"
            } else if DATA.npcs[i].id == "toby" && !self.shut(MapId::Bakery) {
                "bakery.bed_toby"
            } else {
                &DATA.npcs[i].home
            };
            let spot = self.sched_goal(i, self.min as u32).filter(|_| self.p.spouse != Some(i)).unwrap_or(home.to_string());
            let (m, x, y) =
                if self.npc_hidden(i) { (MapId::Void, 1, 1) } else { self.spot_now(&spot).unwrap_or((MapId::Void, 1, 1)) };
            let n = &mut self.npcs[i];
            n.map = m;
            n.x = x as f32 * TILE + 8.0;
            n.y = y as f32 * TILE + 13.0;
            n.path.clear();
            n.goal = spot;
            n.talked = false;
            n.gifted = false;
            n.dir = Dir::Down;
            n.moving = false;
        }
    }

    /// Send people on their way when their schedule says so.
    pub fn schedule_npcs(&mut self) {
        for i in 0..self.npcs.len() {
            self.schedule_npc(i)
        }
    }
    /// Sends somebody on to the next place in their day, if it's time. An evening out with you comes before anything
    /// else.
    pub(crate) fn schedule_npc(&mut self, i: usize) {
        let now = self.min as u32;
        {
            if self.npc_hidden(i) {
                return;
            }
            let mut goal = self.date_goal(i, now).or_else(|| {
                if self.p.spouse == Some(i) {
                    Some(self.spouse_goal(i, now))
                } else {
                    self.sched_goal(i, now)
                }
            });
            if let Some(f) = self.festival_today() {
                if now + 90 >= f.from
                    && now < f.to
                    && !matches!(DATA.npcs[i].id.as_str(), "vesper" | "zephyrine" | "varley")
                    && !goal.as_ref().is_some_and(|g| g.starts_with("town.lamp"))
                {
                    goal = Some(format!("{}.f{}", f.map, i % RING));
                }
            }
            let Some(goal) = goal else { return };
            if self.npcs[i].goal == goal {
                return;
            }
            self.npcs[i].stroll = 0;
            let to = self.spot_now(&goal).unwrap_or((MapId::Void, 1, 1));
            let n = &self.npcs[i];
            let t = n.tile();
            if let Some(p) = self.find_path((n.map, t.0, t.1), to) {
                self.npcs[i].path = p;
            } else {
                // travellers come and go by cart
                let n = &mut self.npcs[i];
                n.path.clear();
                n.map = to.0;
                n.x = to.1 as f32 * TILE + 8.0;
                n.y = to.2 as f32 * TILE + 13.0;
            }
            self.npcs[i].goal = goal;
        }
    }

    /// Walks everybody on along their way, whether you can see them or not.
    pub(crate) fn tick_npcs(&mut self, dt: f32) {
        for n in &mut self.npcs {
            n.moving = false;
            if n.pause > 0.0 {
                n.pause -= dt;
                continue;
            }
            // the lamplighter has a long way to go before dark
            let brisk = n.goal.starts_with("town.lamp");
            let step = if n.stroll > 0 {
                34.0
            } else if brisk {
                80.0
            } else {
                46.0
            } * dt;
            step_along(n, step)
        }
    }

    pub fn asleep(&self, i: usize) -> bool {
        let n = &self.npcs[i];
        n.path.is_empty() && (n.goal.contains(".bed_") || n.goal.contains("room_")) && (self.hour() >= 20.0 || self.hour() < 9.0)
    }

    pub fn npc_near(&self, t: (i32, i32)) -> Option<usize> {
        let (cx, cy) = (t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 12.0);
        let here = self.npcs.iter().enumerate().filter(|(i, n)| n.map == self.p.map && !self.npc_hidden(*i));
        closest(here.map(|(i, n)| (i, (n.x - cx).abs().max((n.y - cy).abs() * 0.8))), 14.0)
    }

    fn heart_over(&mut self, i: usize) {
        let n = &self.npcs[i];
        self.ev.push(Ev::Fx("heart", n.map, n.x, n.y - 26.0));
    }

    /// Changes a friendship. It stops short of the last hearts with anybody who could be courted and isn't.
    pub fn add_points(&mut self, i: usize, p: i32) {
        let n = &mut self.npcs[i];
        let a = n.hearts();
        // a single neighbour stops short of the last hearts until they are courting
        let cap = if DATA.npcs[i].romance && !n.dating && self.p.spouse != Some(i) { HEARTS[7] + 200 } else { 1755 };
        n.points = (n.points + p).clamp(0, cap.max(n.points));
        if n.hearts() > a {
            let h = n.hearts();
            self.ev.push(Ev::Toast(format!("{} ♥ {}", DATA.npcs[i].first, h)));
            self.ev.push(Ev::Sfx("heart"));
        }
    }

    pub fn act(&self) -> u32 {
        ["flame_root", "flame_tide", "flame_ember", "flame_frost"].iter().filter(|f| self.flag(f)).count() as u32
            + if self.flag("lantern_lit") { 1 } else { 0 }
    }

    /// Written words made ready to be read: in the player's language, with the player's name in them.
    pub(crate) fn speak(&self, who: &str, s: &str) -> String {
        let mut t = crate::lang::tr(s.trim()).into_owned();
        if t.contains("{fee}") {
            t = t.replace("{fee}", &self.hire_price().to_string())
        }
        if t.contains("{remark}") {
            t = t.replace("{remark}", &crate::lang::tr(self.remark()))
        }
        crate::lang::voiced(t, who).replace('@', &self.p.name)
    }
    pub fn say(&mut self, i: usize, text: &str) {
        let (mood, body) = split_mood(text);
        let body = self.speak(&DATA.npcs[i].id, body);
        self.ev.push(Ev::Say { npc: i, mood, text: body });
    }

    /// Talks to somebody. What they say is chosen here, most particular first.
    pub fn talk(&mut self, i: usize) {
        if self.asleep(i) {
            return self.toast(format!("{} is fast asleep.", DATA.npcs[i].first));
        }
        if self.private(i) {
            return self.toast("Somebody's in there.");
        }
        let n = &mut self.npcs[i];
        n.pause = 2.0;
        n.dir = match self.p.dir {
            Dir::Down => Dir::Up,
            Dir::Up => Dir::Down,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        };
        self.sfx("talk");
        // hand in a request
        if let Some(r) = self.requests.iter().position(|r| r.npc == i && self.p.count(r.item) >= r.n) {
            return self.fill_request(r);
        }
        if !self.npcs[i].met {
            self.npcs[i].met = true;
            self.npcs[i].talked = true;
            self.count("talk", 1);
            self.add_points(i, 20);
            let l = DATA.npcs[i].lines.iter().find(|l| l.0 == "intro").map(|l| l.1.clone()).unwrap_or_default();
            self.say(i, &l);
            self.hand_back(i);
            self.check_quests();
            return;
        }
        let again = self.npcs[i].talked;
        if !again {
            self.npcs[i].talked = true;
            if self.p.spouse == Some(i) {
                self.heart_over(i);
                self.p.stamina = (self.p.stamina + 15.0).min(self.p.max_stamina)
            }
            self.add_points(i, if self.p.perk("charming") { 12 } else { 8 });
        }
        if self.hand_back(i) {
            return;
        }
        let fest = self.fest.is_some() && DATA.npcs[i].lines.iter().any(|l| l.0 == "fest");
        if fest && self.rng.chance(0.7) {
            let t = DATA.npcs[i].lines.iter().find(|l| l.0 == "fest").unwrap().1.clone();
            return self.say(i, &t);
        }
        if let Some(id) = self.errand_with(i).map(str::to_string) {
            return self.start_leg_chat(&id);
        }
        if let Some(q) = self.courting_talk(i, again) {
            return self.start_quick(i, q);
        }
        if let Some(l) = self.thanks_for_card(i) {
            return self.say(i, l);
        }
        if let Some(r) = self.untold(i) {
            return self.tell(i, r);
        }
        if let Some(k) = self.ready_tale(i) {
            return self.start_tale(i, k);
        }
        if let Some(q) = self.quick(i) {
            self.start_quick(i, q)
        }
    }

    /// -2 hate .. 2 love
    pub fn taste(&self, i: usize, s: ItemId) -> i32 {
        let d = &DATA.npcs[i];
        if d.loves.contains(&s) {
            return 2;
        }
        if d.hates.contains(&s) {
            return -2;
        }
        if d.likes.contains(&s) {
            return 1;
        }
        if d.dislikes.contains(&s) {
            return -1;
        }
        match s.def().cat {
            // nobody has seen one in their lives
            _ if crate::loot::OLD_CROPS.contains(&s.key()) => 1,
            Cat::Dish | Cat::Artisan | Cat::Flower | Cat::Fruit | Cat::Gem => 1,
            Cat::Insect if matches!(d.id.as_str(), "pim" | "finn" | "poppy" | "gideon" | "sable") => 1,
            Cat::Monster | Cat::Insect | Cat::Ore | Cat::Fertilizer | Cat::Resource => -1,
            _ => 0,
        }
    }

    /// Gives somebody what you are holding. Bouquets, pendants and things they have asked for are seen to first.
    pub fn gift(&mut self, i: usize) {
        if self.asleep(i) {
            return self.toast("Let them sleep.");
        }
        let Some(s) = self.p.held().cloned() else { return };
        let d = &DATA.npcs[i];
        match s.id.key() {
            "bouquet" => {
                if !d.romance {
                    return self.say(i, "[surprised]Oh! That's... I think you mean that for somebody else.");
                }
                let taken = self.p.spouse.map(|s| s as u32 + 1).or(self.flag("engaged").then(|| self.stat("fiance")));
                if taken.is_some_and(|t| t != i as u32 + 1) {
                    return self.say(i, "You're spoken for, @, and I'm glad for you both. Take these home.");
                }
                if self.npcs[i].dating {
                    return self.say(i, "[love]Another one? You do know I already said yes.");
                }
                if self.npcs[i].hearts() < 7 {
                    return self.say(i, "[sad]It's lovely, @. But let's get to know one another a bit better first?");
                }
                self.p.take_held(1);
                self.npcs[i].dating = true;
                self.add_points(i, 60);
                self.sfx("fanfare");
                self.heart_over(i);
                return self.say(i, "[love]Is this... for me? Yes. Yes! I was starting to think I'd have to buy one myself.");
            }
            "moth_pendant" => {
                if !self.npcs[i].dating || self.npcs[i].hearts() < 10 {
                    return self.say(
                        i,
                        "[surprised]@! That's a moth pendant. Do you know what that...? Not yet. Ask me when we're both sure.",
                    );
                }
                if self.p.spouse.is_some() || self.flag("engaged") {
                    return self.toast("You are already spoken for.");
                }
                if self.p.house < 1 {
                    return self.say(i, "[love]Yes! But, my love, one bed and a stove? Let's have Bram see to the house first.");
                }
                self.p.take_held(1);
                self.stats.insert("fiance".into(), i as u32 + 1);
                self.flags.insert("engaged".into());
                self.name_the_day(7);
                return self.ask_the_day(i);
            }
            _ => {}
        }
        if self.npcs[i].gifted {
            return self.toast(format!("You've already given {} something today.", d.first));
        }
        self.p.take_held(1);
        let t = self.taste(i, s.id);
        // Mistria's gentle gift scale, Stardew's quality multiplier.
        let mut p = [-15, -8, 5, 20, 40][(t + 2) as usize] as f32;
        if t > 0 {
            p *= [1.0, 1.1, 1.25, 1.5][s.q as usize]
        }
        let bday = d.birthday == (self.season(), self.dom());
        if bday {
            p = p.max(5.0) * 4.0
        }
        let n = &mut self.npcs[i];
        n.gifted = true;
        n.pause = 2.0;
        if !n.met {
            n.met = true;
            self.count("talk", 1)
        }
        if !self.npcs[i].gifts_known.contains(&s.id) {
            self.npcs[i].gifts_known.push(s.id)
        }
        self.add_points(i, p as i32);
        self.count("gifts", 1);
        let tag = ["dislike", "dislike", "neutral", "like", "love"][(t + 2) as usize];
        let own = d.lines.iter().filter(|l| l.0 == tag).map(|l| &l.1);
        let more = crate::tale::VOICES[i].quick.iter().filter(|q| q.tags.iter().any(|t| t.strip_prefix("thx.") == Some(tag)));
        let all: Vec<&String> = own.chain(more.map(|q| &q.text)).collect();
        // not the same words two days running
        let l = all.get((self.day as usize + i) % all.len().max(1)).map_or("Thank you.".into(), |l| l.to_string());
        let l = if bday {
            format!("{}You remembered my birthday! {}", if t >= 0 { "[happy]" } else { "" }, split_mood(&l).1)
        } else if t == -2 {
            format!("[angry]{}", split_mood(&l).1)
        } else {
            l
        };
        // the first time, some of them have something to say about what it is
        let l = crate::lessons::lesson(&format!("{} {}", d.id, s.id.key()))
            .filter(|_| self.flags.insert(format!("shown_{}_{}", d.id, s.id.key())))
            .map_or(l, String::from);
        self.sfx(if t > 0 { "heart" } else { "talk" });
        if t > 0 {
            self.heart_over(i)
        }
        self.say(i, &l);
        if let Some(r) = DATA.recipes.iter().find(|r| matches!(r.unlock, Unlock::Gift(n, k) if n == i && k == s.id)) {
            self.learn(r.out)
        }
        self.check_quests();
    }
}

/// The nearest of some things and how far off they are, if it is within reach.
pub(crate) fn closest(all: impl Iterator<Item = (usize, f32)>, reach: f32) -> Option<usize> {
    all.filter(|a| a.1 < reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
}

/// Split a leading `[mood]` tag from a line.
pub fn split_mood(t: &str) -> (String, &str) {
    if let Some(r) = t.strip_prefix('[') {
        if let Some((m, b)) = r.split_once(']') {
            return (m.into(), b);
        }
    }
    ("".into(), t)
}
