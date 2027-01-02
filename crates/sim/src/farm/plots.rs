//! Buildings that go up wherever you like on the farm. Bram sells the plans; you mark out the plot when you're ready.
use super::*;
use crate::player::*;

/// A building that Bram can put up on a plot you choose.
pub struct Design {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// What it covers, and how far along the front the door is.
    pub w: i32,
    pub h: i32,
    pub door: Option<i32>,
    /// What's behind the door.
    pub inside: Option<MapId>,
    pub gold: i64,
    pub needs: &'static [(&'static str, u32)],
    /// Days from the day it's marked out.
    pub days: u32,
    /// The town rank he asks for.
    pub rank: u32,
}

/// Everything he can build.
pub const DESIGNS: [Design; 4] = [
    Design {
        id: "workshed",
        name: "Workshed",
        about: "A dry floor and good light. Machines in it work a quarter faster.",
        w: 6,
        h: 4,
        door: Some(2),
        inside: Some(MapId::Workshed),
        gold: 6000,
        needs: &[("wood", 200), ("stone", 80)],
        days: 2,
        rank: 2,
    },
    Design {
        id: "storehouse",
        name: "Storehouse",
        about: "Four big chests. Whatever's in them counts as yours when you make or order things.",
        w: 7,
        h: 4,
        door: Some(3),
        inside: Some(MapId::Storehouse),
        gold: 10000,
        needs: &[("wood", 300), ("stone", 150)],
        days: 2,
        rank: 3,
    },
    Design {
        id: "fishpond",
        name: "Fish Pond",
        about: "Put two fish of a kind in it, and wait. You take out the ones there's no room for.",
        w: 5,
        h: 4,
        door: None,
        inside: None,
        gold: 5000,
        needs: &[("stone", 150), ("clay", 15)],
        days: 2,
        rank: 3,
    },
    Design {
        id: "greenhouse",
        name: "Greenhouse",
        about: "Anything grows in it, in any season, and no crow gets in.",
        w: 8,
        h: 5,
        door: Some(3),
        inside: Some(MapId::Greenhouse),
        gold: 35000,
        needs: &[("wood", 200), ("iron_bar", 10), ("quartz", 10)],
        days: 3,
        rank: 5,
    },
];
pub fn design(id: &str) -> Option<&'static Design> {
    DESIGNS.iter().find(|d| d.id == id)
}
/// The building a rolled-up plan is for.
pub fn plan_for(item: ItemId) -> Option<&'static Design> {
    design(item.key().strip_prefix("plan_")?)
}
/// How many fish a pond has room for.
pub const SHOAL: u32 = 10;
/// How many wait to be taken out before the rest stop having young.
pub const SPARE: u32 = 5;

/// A building that has been paid for.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plot {
    /// Its top left corner, once you've marked it out.
    pub at: Option<(i32, i32)>,
    /// The day Bram is done.
    pub ready: u32,
    /// It has stood before, and is only being moved.
    pub old: bool,
    /// What swims in it, how many, and how many more than there's room for.
    pub fish: Option<ItemId>,
    pub n: u32,
    pub spare: u32,
    /// Nights since there were any young.
    pub nights: u32,
}

impl World {
    /// Everything that's marked out: the design, its corner, and whether it's finished.
    pub fn plotted(&self) -> impl Iterator<Item = (&'static Design, (i32, i32), bool)> + '_ {
        self.plots.iter().filter_map(|(k, p)| Some((design(k)?, p.at?, self.day >= p.ready)))
    }
    pub fn plot_on(&self, x: i32, y: i32) -> Option<(&'static Design, (i32, i32), bool)> {
        self.plotted().find(|(d, a, _)| (a.0..a.0 + d.w).contains(&x) && (a.1..a.1 + d.h).contains(&y))
    }
    /// Whether a building of yours is in the way here. The door isn't, when there's something behind it.
    pub(super) fn plot_blocks(&self, x: i32, y: i32) -> bool {
        self.plot_on(x, y).is_some_and(|p| self.plot_door(p) != Some((x, y)))
    }
    fn plot_door(&self, (d, a, done): (&'static Design, (i32, i32), bool)) -> Option<(i32, i32)> {
        d.door.filter(|_| done).map(|k| (a.0 + k, a.1 + d.h - 1))
    }
    /// Where a step onto this tile of the farm takes you, if it's a door.
    pub(crate) fn through_plot(&self, x: i32, y: i32) -> Option<MapId> {
        self.plot_on(x, y).filter(|p| self.plot_door(*p) == Some((x, y))).and_then(|p| p.0.inside)
    }
    /// The ground in front of a building, for coming out of it.
    pub(crate) fn plot_step(&self, m: MapId) -> Option<(i32, i32)> {
        let p = self.plotted().find(|p| p.0.inside == Some(m))?;
        let (x, y) = self.plot_door(p)?;
        nearest((x, y + 1), 0..12, |x, y| !self.tile_blocked(MapId::Farm, x, y, false) && self.plot_on(x, y).is_none())
    }

    /// Buy the plan for a building. What it's made of is paid for now, and Bram comes when it's marked out.
    pub fn buy_plan(&mut self, d: &'static Design) -> bool {
        let plan = it(&format!("plan_{}", d.id));
        if let Some(p) = self.plots.get(d.id).cloned() {
            // it has been bought already: Bram hands out another copy, or takes the building down
            let busy = p.at.is_some() && self.day < p.ready;
            if busy || p.at.is_none() && self.p.count(plan) > 0 {
                self.sfx("deny");
                return false;
            }
            if !self.p.has_room(&Stack::new(plan, 1)) {
                self.toast("Your bag is full.");
                return false;
            }
            if let Some(q) = self.plots.get_mut(d.id) {
                (q.at, q.old) = (None, p.old || p.at.is_some())
            }
            self.give(Stack::new(plan, 1));
            self.sfx("pickup");
            return true;
        }
        if self.rank() < d.rank {
            self.sfx("deny");
            return false;
        }
        if self.p.gold < d.gold || d.needs.iter().any(|(k, n)| self.stock(it(k)) < *n) {
            self.toast("You don't have everything Bram needs.");
            self.sfx("deny");
            return false;
        }
        if !self.p.has_room(&Stack::new(plan, 1)) {
            self.toast("Your bag is full.");
            return false;
        }
        self.p.gold -= d.gold;
        for (k, n) in d.needs {
            self.spend(it(k), *n)
        }
        self.plots.insert(d.id.into(), Plot::default());
        self.give(Stack::new(plan, 1));
        self.toast("Hold the plan on your farm, and choose a place. Bram will see it.");
        self.sfx("coin");
        true
    }

    /// Where a building would go if you marked it out from here: in front of you, or round the pointer.
    pub fn plot_lay(&self, d: &Design, aim: Option<(f32, f32)>) -> (i32, i32) {
        if let Some((ax, ay)) = aim {
            let t = tile_at(ax, ay);
            return (t.0 - d.w / 2, t.1 - d.h / 2);
        }
        let (px, py) = self.p.tile();
        match self.p.dir {
            Dir::Up => (px - d.door.unwrap_or(d.w / 2), py - d.h),
            Dir::Down => (px - d.door.unwrap_or(d.w / 2), py + 1),
            Dir::Left => (px - d.w, py - d.h + 1),
            Dir::Right => (px + 1, py - d.h + 1),
        }
    }
    /// The plan you're holding, if you are.
    pub fn plan_in_hand(&self) -> Option<&'static Design> {
        self.p.held().and_then(|s| plan_for(s.id))
    }
    /// Whether Bram could build it there, or why not.
    pub fn plot_fits(&self, d: &Design, at: (i32, i32)) -> Result<(), &'static str> {
        self.plot_clear(d, at)?;
        if self.plot_open(d, at) {
            Ok(())
        } else {
            Err("That would shut something in. Leave a way past.")
        }
    }
    /// Is the ground clear? What grows wild doesn't count: Bram digs it up.
    fn plot_clear(&self, d: &Design, (x, y): (i32, i32)) -> Result<(), &'static str> {
        let (id, map) = (MapId::Farm, static_map(MapId::Farm));
        if self.p.map != id {
            return Err("You can only build on your farm.");
        }
        // and a step all the way round, so that you can get past
        for (a, b) in (x - 1..=x + d.w).flat_map(|a| (y..=y + d.h).map(move |b| (a, b))) {
            let on = (x..x + d.w).contains(&a) && (y..y + d.h).contains(&b);
            if !(3..map.w - 3).contains(&a) || !(3..map.h - 3).contains(&b) {
                return Err("That's too close to the edge of the farm.");
            }
            if self.farm_building_blocks(a, b) || self.plot_on(a, b).is_some() {
                return Err("It needs more room round it.");
            }
            let g = map.at(a, b);
            let prop = map.props.iter().any(|p| p.covers(a, b) && !p.plant());
            let bush = map.props.iter().any(|p| p.covers(a, b) && p.plant());
            if g == G::Water || on && (g.solid() || prop) {
                return Err("Something's in the way there.");
            }
            if map.is_solid(a, b) && !(bush || self.cleared.contains(&(a, b))) {
                return Err("It needs more room round it.");
            }
            if !on {
                continue;
            }
            if self.soil.get(&(a, b)).is_some_and(|s| s.crop.is_some()) {
                return Err("You've got something growing there.");
            }
            if self.obj(id, a, b).is_some_and(|o| !matches!(o, Obj::Weed(_) | Obj::Grass(_) | Obj::Twig | Obj::Forage(_))) {
                return Err("Something's in the way there.");
            }
            if self.p.tile() == (a, b) {
                return Err("You're standing in it.");
            }
            if map.warps.iter().any(|w| (w.x - a).abs() <= 1 && (w.y - b).abs() <= 2)
                || ["gate", "porch", "mailbox", "shrine"].iter().any(|s| map.spots.get(*s) == Some(&(a, b)))
            {
                return Err("That would shut somebody in.");
            }
        }
        Ok(())
    }
    /// With a building there, can you still walk from the gate to everything?
    fn plot_open(&self, d: &Design, (x, y): (i32, i32)) -> bool {
        let (id, map) = (MapId::Farm, static_map(MapId::Farm));
        let shut = |a: i32, b: i32| {
            !map.inside(a, b)
                || (x..x + d.w).contains(&a) && (y..y + d.h).contains(&b)
                || map.is_solid(a, b) && !self.cleared.contains(&(a, b))
                || self.farm_building_blocks(a, b)
                || self.obj(id, a, b).is_some_and(|o| o.placed())
        };
        let mut seen = std::collections::BTreeSet::new();
        let mut todo = vec![map.spots["gate"]];
        while let Some(t) = todo.pop() {
            if shut(t.0, t.1) || !seen.insert(t) {
                continue;
            }
            todo.extend([(t.0 + 1, t.1), (t.0 - 1, t.1), (t.0, t.1 + 1), (t.0, t.1 - 1)])
        }
        let doors = [(COOP_DOOR.0, COOP_DOOR.1 + 1), (BARN_DOOR.0, BARN_DOOR.1 + 1)];
        let ways = map.warps.iter().filter(|w| w.to.outdoor()).map(|w| (w.x, w.y));
        let spots = ["porch", "mailbox", "shrine"].iter().map(|s| map.spots[*s]);
        let own = self.plotted().filter_map(|(q, a, _)| q.door.map(|k| (a.0 + k, a.1 + q.h)));
        let front = d.door.map(|k| (x + k, y + d.h));
        // somewhere that was shut in before is nobody's fault now
        let open = |t: (i32, i32)| seen.contains(&t) || shut(t.0, t.1);
        doors.into_iter().chain(ways).chain(spots).chain(own).all(open)
            && front.is_none_or(|t| seen.contains(&t))
            && seen.contains(&self.p.tile())
    }
    /// Peg out the plot. Bram does the rest.
    pub(crate) fn mark_out(&mut self, d: &'static Design, at: (i32, i32)) -> bool {
        if let Err(e) = self.plot_fits(d, at) {
            self.toast(e);
            self.sfx("deny");
            return false;
        }
        let Some(p) = self.plots.get(d.id) else { return false };
        let days = if p.old { 1 } else { d.days };
        let ready = self.day + days;
        if let Some(p) = self.plots.get_mut(d.id) {
            (p.at, p.ready) = (Some(at), ready)
        }
        self.p.take(it(&format!("plan_{}", d.id)), 1);
        self.clear_plots();
        self.sfx("place");
        self.fx("puff", at.0 + d.w / 2, at.1 + d.h - 1);
        self.toast(if days == 1 { "Bram will be done by morning.".into() } else { format!("Bram will be done in {days} days.") });
        true
    }
    /// Nothing grows through a floor, nor right outside the door.
    pub fn clear_plots(&mut self) {
        let all: Vec<_> = self.plotted().map(|(d, a, _)| (a.0, a.1, d.w, d.h)).collect();
        for (x, y, w, h) in all {
            for t in (x..x + w).flat_map(|a| (y..y + h).map(move |b| (a, b))) {
                self.soil.remove(&t);
                if let Some(o) = self.objs.get_mut(&MapId::Farm) {
                    o.remove(&t);
                }
            }
            let plants = static_map(MapId::Farm).props.iter().filter(|p| p.plant());
            for p in plants.filter(|p| (x..x + w).contains(&p.x) && (y..y + h + 1).contains(&p.y)) {
                self.cleared.insert((p.x, p.y));
            }
        }
    }
    /// What was finished today, and what happened in the pond.
    pub(super) fn plots_overnight(&mut self, sum: &mut Summary) {
        self.clear_plots();
        let done: Vec<_> = self.plotted().filter(|(d, ..)| self.plots[d.id].ready == self.day).map(|p| p.0).collect();
        for d in done {
            sum.notes.push(
                match d.id {
                    "greenhouse" => "Bram has finished your greenhouse.",
                    "storehouse" => "Bram has finished your storehouse.",
                    "workshed" => "Bram has finished your workshed.",
                    _ => "Bram has finished your fish pond, and filled it.",
                }
                .into(),
            );
            let first = !std::mem::replace(&mut self.plots.get_mut(d.id).unwrap().old, true);
            if first && d.id == "storehouse" {
                for x in [4, 6, 11, 13] {
                    self.put(MapId::Storehouse, x, 2, Obj::Chest(vec![None; 36]))
                }
            }
        }
        let day = self.day;
        if let Some(p) = self.plots.get_mut("fishpond").filter(|p| p.at.is_some() && day > p.ready && p.n >= 2) {
            p.nights += 1;
            // the more there are, the sooner there are more
            if p.nights >= if p.n < 5 { 3 } else { 2 } {
                p.nights = 0;
                if p.n < SHOAL {
                    p.n += 1
                } else {
                    p.spare = (p.spare + 1).min(SPARE)
                }
            }
        }
    }

    /// What pressing the button at the pond would do.
    pub(crate) fn pond_hint(&self, t: (i32, i32)) -> Option<&'static str> {
        let p = self.pond_near(t)?;
        Some(if p.spare > 0 {
            "Take Out the Fish"
        } else if self.p.held().is_some_and(|s| s.id.def().cat == Cat::Fish && p.fish.is_none_or(|f| f == s.id) && p.n < SHOAL) {
            "Put In"
        } else if p.n > 0 && self.p.held().is_some_and(|s| s.id.key() == "rod") {
            "Take One Out"
        } else {
            "Look"
        })
    }
    fn pond_near(&self, (x, y): (i32, i32)) -> Option<&Plot> {
        if self.p.map != MapId::Farm {
            return None;
        }
        self.plot_on(x, y).filter(|(d, _, done)| *done && d.id == "fishpond").and_then(|(d, ..)| self.plots.get(d.id))
    }
    /// Puts fish in the pond or takes them out. False if there isn't one here.
    pub(crate) fn use_pond(&mut self, t: (i32, i32)) -> bool {
        let Some(mut p) = self.pond_near(t).cloned() else { return false };
        let kept = p.fish;
        if p.spare > 0 {
            let s = Stack::new(kept.unwrap(), p.spare);
            if !self.p.has_room(&s) {
                self.toast("Your bag is full.");
                return true;
            }
            self.count("pond", p.spare);
            self.xp(S_FISH, 6 * p.spare);
            p.spare = 0;
            self.give(s);
            self.sfx("splash")
        } else if p.n > 0 && self.p.held().is_some_and(|s| s.id.key() == "rod") {
            let s = Stack::new(kept.unwrap(), 1);
            if !self.p.has_room(&s) {
                self.toast("Your bag is full.");
                return true;
            }
            p.n -= 1;
            if p.n == 0 {
                (p.fish, p.nights) = (None, 0)
            }
            self.give(s);
            self.sfx("splash")
        } else if let Some(s) = self.p.held().cloned().filter(|s| s.id.def().cat == Cat::Fish) {
            if kept.is_some_and(|f| f != s.id) {
                self.toast("There's another kind in there, and they wouldn't get on. Your rod will take them out.");
                self.sfx("deny");
                return true;
            }
            if p.n >= SHOAL {
                self.toast("The pond's full.");
                self.sfx("deny");
                return true;
            }
            let n = s.n.min(SHOAL - p.n);
            self.p.take_held(n);
            (p.fish, p.n) = (Some(s.id), p.n + n);
            self.sfx("splash");
            self.fx("splash", t.0, t.1);
            if p.n == 1 {
                self.toast("It swims round once, and looks for somebody to talk to. Put in another.")
            }
        } else {
            match kept {
                None => self.toast("Clear water, and nobody in it. Hold a fish, and put it in."),
                Some(f) => self.toast(format!("{}: {} of {SHOAL}", f.def().name, p.n)),
            }
        }
        self.plots.insert("fishpond".into(), p);
        true
    }

    /// How many of a thing you have: in your bag, and in the chests of your storehouse.
    pub fn stock(&self, id: ItemId) -> u32 {
        self.p.count(id) + self.shelves().filter(|s| s.id == id).map(|s| s.n).sum::<u32>()
    }
    /// What's in the storehouse, if it stands.
    pub(crate) fn shelves(&self) -> impl Iterator<Item = &Stack> {
        self.objs
            .get(&MapId::Storehouse)
            .into_iter()
            .flat_map(|o| o.values())
            .flat_map(|o| match o {
                Obj::Chest(c) => c.as_slice(),
                _ => &[],
            })
            .flatten()
    }
    /// Use some up: out of the bag first, and then from the storehouse.
    pub(crate) fn spend(&mut self, id: ItemId, n: u32) {
        let own = self.p.count(id).min(n);
        if own > 0 {
            self.p.take(id, own);
        }
        self.unshelve(n - own, |s| s.id == id)
    }
    /// Takes so many things out of the storehouse, from whichever chests have them.
    pub(crate) fn unshelve(&mut self, mut n: u32, want: impl Fn(&Stack) -> bool) {
        for o in self.objs.get_mut(&MapId::Storehouse).into_iter().flat_map(|o| o.values_mut()) {
            let Obj::Chest(c) = o else { continue };
            for s in c.iter_mut() {
                let Some(k) = s.as_mut().filter(|s| n > 0 && want(s)) else { continue };
                let took = k.n.min(n);
                k.n -= took;
                n -= took;
                if k.n == 0 {
                    *s = None
                }
            }
        }
    }

    /// The beds you can reach are in `soil`: the field's, or the greenhouse's while you're in there. The others wait.
    pub fn mind_beds(&mut self) {
        self.beds_for(self.p.map == MapId::Greenhouse)
    }
    pub(super) fn beds_for(&mut self, glass: bool) {
        if self.in_glass != glass {
            std::mem::swap(&mut self.soil, &mut self.beds);
            self.in_glass = glass
        }
    }
    /// How much faster a machine works in here.
    pub(crate) fn pace_of(m: MapId) -> f32 {
        if matches!(m, MapId::Cellar | MapId::Workshed) {
            1.25
        } else {
            1.0
        }
    }
}

impl MapId {
    /// Somewhere with beds to dig, sow and water.
    pub fn tilled(self) -> bool {
        matches!(self, MapId::Farm | MapId::Greenhouse)
    }
}
