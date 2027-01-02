//! Nine yearly festivals, each with its own activity.
use crate::data::*;
use crate::map::*;
use crate::world::*;

/// Today's festival, while you are at it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Fest {
    /// Its place in `DATA.fests`.
    pub def: usize,
    /// Seconds left of the contest, while there is one.
    pub active: Option<f32>,
    pub score: u32,
    pub done: bool,
    /// Hidden things for hunts.
    pub items: Vec<(i32, i32)>,
    /// Whoever you danced with, or gave your present to.
    pub partner: Option<usize>,
    pub result: String,
    /// Stars on their way down, or on the grass: where each lands, and the seconds since it did, less than 0 until then.
    #[serde(default)]
    pub stars: Vec<((i32, i32), f32)>,
}

/// How long a falling star can be seen coming, and how long it glows once it's down.
pub const STAR: (f32, f32) = (1.3, 6.0);

impl World {
    pub fn festival_today(&self) -> Option<&'static FestDef> {
        DATA.fests.iter().find(|f| f.season == self.season() && f.day == self.dom())
    }
    /// Joins the festival when you walk in on it, and leaves it when you go.
    pub(crate) fn check_festival_entry(&mut self) {
        let Some(f) = self.festival_today() else {
            self.fest = None;
            return;
        };
        let m = MapId::from_key(&f.map).unwrap();
        let now = self.min as u32;
        if self.p.map != m || now < f.from || now >= f.to {
            self.fest = None;
            return;
        }
        if self.fest.is_some() {
            return;
        }
        let def = DATA.fests.iter().position(|x| x.id == f.id).unwrap();
        self.fest = Some(Fest {
            def,
            active: None,
            score: 0,
            done: self.fest_done.is_some(),
            items: vec![],
            partner: None,
            result: String::new(),
            stars: vec![],
        });
        for i in 0..self.npcs.len() {
            if matches!(DATA.npcs[i].id.as_str(), "vesper" | "zephyrine" | "varley") || self.npc_hidden(i) {
                continue;
            }
            let g = format!("{}.f{}", f.map, i % RING);
            if let Some((mm, x, y)) = resolve_spot(&g) {
                let n = &mut self.npcs[i];
                n.map = mm;
                n.x = x as f32 * TILE + 8.0;
                n.y = y as f32 * TILE + 13.0;
                n.path.clear();
                n.goal = g;
            }
        }
        let host = &DATA.npcs[f.host].first;
        self.toast(format!("{}! Speak to {} to begin.", f.name, host));
        self.sfx("fanfare");
    }

    /// What the button does at a festival. False leaves it to whatever it would do on any other day.
    pub(crate) fn fest_interact(&mut self, t: (i32, i32)) -> bool {
        let Some(f) = &mut self.fest else { return false };
        if f.active.is_some() {
            let (px, py) = ((self.p.x / TILE) as i32, ((self.p.y - 2.0) / TILE) as i32);
            if let Some(i) = f.items.iter().position(|p| *p == t || (p.0 - px).abs() + (p.1 - py).abs() <= 1) {
                let p = f.items.remove(i);
                f.score += 1;
                self.fx("sparkle", p.0, p.1);
                self.sfx("pickup");
                return true;
            }
            return false;
        }
        let host = DATA.fests[f.def].host;
        if !f.done && self.npc_near(t) == Some(host) {
            self.ev.push(Ev::Open(Ui::Festival));
            return true;
        }
        false
    }

    /// Begin the main activity. `choice` is an NPC index (dance) or inventory slot (potluck, gifts).
    pub fn fest_start(&mut self, choice: Option<usize>) {
        let Some(def) = self.fest.as_ref().map(|f| f.def) else { return };
        let d = &DATA.fests[def];
        let map = self.p.map;
        let time;
        match d.kind.as_str() {
            "hunt" | "maze" => {
                let n = if d.kind == "hunt" { 9 } else { 6 };
                time = if d.kind == "hunt" { 60.0 } else { 75.0 };
                let m = static_map(map);
                let mut items = vec![];
                for _ in 0..5000 {
                    if items.len() == n {
                        break;
                    }
                    let (x, y) = (self.rng.range(40, 87), self.rng.range(23, 66));
                    let near = (x - 58).abs() + (y - 45).abs();
                    if m.is_solid(x, y)
                        || m.at(x, y) == G::Water
                        || self.obj(map, x, y).is_some()
                        || near < 9
                        || m.warp_at(x, y).is_some()
                    {
                        continue;
                    }
                    let ok =
                        crate::npc::astar(m, &|a, b| self.obj(map, a, b).is_some_and(|o| o.solid()), (58, 45), (x, y)).is_some();
                    if ok {
                        items.push((x, y))
                    }
                }
                self.fest.as_mut().unwrap().items = items;
            }
            "derby" => time = 75.0,
            "stars" => time = 45.0,
            "dance" => {
                let Some(c) = choice else { return };
                if self.npcs[c].hearts() < 3 {
                    let s = "[surprised]Oh! I'm, um, already promised to the punch bowl. Maybe next year?";
                    return self.say(c, s);
                }
                self.fest.as_mut().unwrap().partner = Some(c);
                time = 9.0;
            }
            "potluck" => {
                let Some(s) = choice.and_then(|c| self.p.inv[c].clone()) else { return };
                self.p.take(s.id, 1);
                let v = s.price() + s.energy() * 2;
                let (t, p) = if s.energy() <= 0 {
                    (0, -10)
                } else if v > 500 {
                    (3, 40)
                } else if v > 220 {
                    (2, 25)
                } else {
                    (1, 10)
                };
                let f = self.fest.as_mut().unwrap();
                f.score = t;
                f.result = [
                    format!("Gus stirs in your {}. There is a long silence. Linnea starts taking names.", s.name()),
                    format!("Your {} vanishes into the pot. 'Hearty!' says everybody, kindly.", s.name()),
                    format!("Your {} turns the whole pot golden. There are second helpings. There are thirds.", s.name()),
                    format!("Your {}! Gus weeps openly. Nettie proposes marriage to the ladle.", s.name()),
                ][t as usize]
                    .clone();
                for i in 0..self.npcs.len() {
                    if self.npcs[i].met {
                        self.add_points(i, p)
                    }
                }
                time = 5.0;
            }
            "fair" => {
                // nine best things in your bag, with variety counting
                let mut v: Vec<&Stack> = self.p.inv.iter().flatten().filter(|s| s.price() > 0 && s.giftable()).collect();
                v.sort_by_key(|s| -s.price());
                v.truncate(9);
                let cats: std::collections::HashSet<_> = v.iter().map(|s| format!("{:?}", s.id.def().cat)).collect();
                let pts: i32 =
                    v.iter().map(|s| (s.price() / 25).clamp(1, 8) + s.q as i32 * 2).sum::<i32>() + cats.len() as i32 * 5;
                self.fest.as_mut().unwrap().score = pts as u32;
                time = 5.0;
            }
            "gifts" => {
                let Some(s) = choice.and_then(|c| self.p.inv[c].clone()) else { return };
                let who = self.secret_friend();
                self.p.take(s.id, 1);
                let t = self.taste(who, s.id);
                self.npcs[who].met = true;
                self.add_points(who, [0, 10, 40, 80, 150][(t + 2) as usize]);
                self.fest.as_mut().unwrap().partner = Some(who);
                self.fest.as_mut().unwrap().score = (t + 2) as u32;
                time = 4.0;
            }
            _ => time = 10.0,
        }
        let f = self.fest.as_mut().unwrap();
        f.active = Some(time);
        self.sfx("bell");
    }
    /// Whoever you drew for the winter gifts. The same all year, and never somebody you haven't a chance of meeting.
    pub fn secret_friend(&self) -> usize {
        let mut r = crate::rng::Rng::mix(&[self.seed, self.year() as u64, 61]);
        let v: Vec<usize> = (0..self.npcs.len())
            .filter(|i| {
                !matches!(DATA.npcs[*i].id.as_str(), "vesper" | "zephyrine" | "isolde" | "varley")
                    && !self.not_arrived(&DATA.npcs[*i].id)
            })
            .collect();
        r.pick(&v)
    }
    pub fn fest_score(&mut self, n: u32) {
        if let Some(f) = &mut self.fest {
            f.score += n
        }
    }

    /// Stars come down all round you. Be where one lands, before it goes out, and it's yours.
    fn tick_stars(&mut self, dt: f32) {
        let (px, py) = self.p.tile();
        let (x, y) = (px + self.rng.range(-9, 10), py + self.rng.range(-5, 6));
        let open = !self.tile_blocked(self.p.map, x, y, false) && self.p.map.outdoor();
        let Some(f) = &mut self.fest else { return };
        let left = f.active.unwrap_or(0.0);
        // one every second and a half, and none that there'd be no time for
        let due = (left / 1.5) as i32 != ((left + dt) / 1.5) as i32;
        if due && open && left > STAR.0 + 2.0 {
            f.stars.push(((x, y), -STAR.0))
        }
        let (mut down, mut got) = (vec![], vec![]);
        f.stars.retain_mut(|(at, t)| {
            let falling = *t < 0.0;
            *t += dt;
            if falling && *t >= 0.0 {
                down.push(*at)
            }
            if *t >= 0.0 && (at.0 - px).abs() <= 1 && (at.1 - py).abs() <= 1 {
                got.push(*at);
                return false;
            }
            *t < STAR.1
        });
        f.score += got.len() as u32;
        for (x, y) in down {
            self.fx("sparkle", x, y)
        }
        for (x, y) in got {
            self.fx("sparkle", x, y);
            self.sfx("pickup")
        }
    }

    /// Runs the contest's clock, and works out who won when it stops.
    pub(crate) fn tick_fest(&mut self, dt: f32) {
        // leaving the hours of the festival ends it
        if let Some(f) = &self.fest {
            if f.active.is_none() && self.min as u32 >= DATA.fests[f.def].to {
                self.fest = None;
                self.toast("The festival winds down.");
                self.schedule_npcs();
                return;
            }
        }
        let Some(f) = &mut self.fest else { return };
        let Some(t) = &mut f.active else { return };
        *t -= dt;
        if DATA.fests[f.def].kind == "stars" {
            self.tick_stars(dt)
        }
        let Some(f) = &mut self.fest else { return };
        let Some(t) = &mut f.active else { return };
        let kind = DATA.fests[f.def].kind.clone();
        if *t > 0.0 && !(matches!(kind.as_str(), "hunt" | "maze") && f.items.is_empty()) {
            return;
        }
        f.active = None;
        f.done = true;
        f.items.clear();
        f.stars.clear();
        let (score, partner) = (f.score, f.partner);
        self.fest_done = Some(DATA.fests[self.fest.as_ref().unwrap().def].id.clone());
        let mut text = self.fest.as_ref().unwrap().result.clone();
        let mut renown = 20;
        match kind.as_str() {
            "hunt" => {
                text = format!("You found {score} of 9 sprig-dolls!");
                if score >= 7 {
                    text += " Pim demands a recount. The Sprig Crown is yours!";
                    self.give(Stack::new(it("strawberry_seeds"), 10));
                    self.p.gold += 1000;
                    renown = 40
                } else if score >= 4 {
                    text += " Respectable! Mina hands you a little packet.";
                    self.give(Stack::new(it("strawberry_seeds"), 4))
                } else {
                    text += " Pim found the rest. Pim always finds the rest."
                }
            }
            "maze" => {
                text = format!("You followed {score} of 6 wisps through the dark.");
                if score >= 5 {
                    text += " The last one was holding something for you.";
                    self.give(Stack::new(it("moonstone"), 1));
                    self.give(Stack::new(it("lanternbloom_seeds"), 2));
                    renown = 40
                } else if score >= 2 {
                    self.give(Stack::new(it("moth_dust"), 3))
                }
                text += " Out on Lantern Head, everybody has left one flower on the empty step.";
            }
            "derby" => {
                text = format!("The horn sounds! You landed {score} fish.");
                if score >= 3 {
                    text += " Maren lifts your arm. Champion!";
                    self.give(Stack::new(it("stamina_fruit"), 1));
                    self.p.gold += 1500;
                    renown = 40
                } else {
                    text += " Nettie wins with nine. Nettie is not modest about it.";
                    self.give(Stack::new(it("bait"), 20))
                }
            }
            "dance" => {
                let p = partner.unwrap();
                self.add_points(p, 100);
                text = format!(
                    "Petals in your hair, {}'s hand in yours. For one whole song nobody in Wickmere is lonely.",
                    DATA.npcs[p].first
                );
            }
            "fair" => {
                let (pl, g) = if score >= 75 {
                    ("First place", 2500)
                } else if score >= 50 {
                    ("Second place", 1000)
                } else if score >= 30 {
                    ("Third place", 500)
                } else {
                    ("A participation ribbon", 100)
                };
                self.p.gold += g;
                if g == 2500 {
                    renown = 60;
                    self.give(Stack::new(it("heart_crystal"), 1))
                }
                text = format!("Your display scores {score} points. {pl}! (+{g}g)");
            }
            "gifts" => {
                let p = partner.unwrap();
                let r = ["Oh. How... memorable.", "Thank you. Truly.", "How thoughtful!", "It's lovely!", "It's PERFECT!"]
                    [score as usize];
                text =
                    format!("{} opens your gift. '{}' There's one for you, too, wrapped in blue paper.", DATA.npcs[p].first, r);
                let g =
                    self.rng.pick(&["moonstone", "strawberry_cake", "cloth", "stamina_fruit", "starlight_jelly", "sprinkler2"]);
                self.give(Stack::new(it(g), 1));
            }
            "stars" => {
                text = match score {
                    0 => "You lay on your back in the grass and watched. Sable counted forty-one, and then she stopped counting. Everybody has made a wish, and nobody is telling.".into(),
                    1..=5 => format!("You got to {score} before they went out. Sable holds each one up to her ear. Everybody has made a wish, and nobody is telling."),
                    _ => format!("You got to {score} before they went out! Pim is telling everybody that you can fly. Everybody has made a wish, and nobody is telling."),
                };
                for i in 0..self.npcs.len() {
                    if self.npcs[i].met {
                        self.add_points(i, 8)
                    }
                }
                self.give(Stack::new(it("star_stone"), 1 + (score / 3).min(4)));
            }
            "lights" => {
                for i in 0..self.npcs.len() {
                    if self.npcs[i].met {
                        self.add_points(i, 12)
                    }
                }
                text = "One by one the lamps go out past the breakers, small and gold. Nobody speaks. Everybody stays.".into();
                self.give(Stack::new(it("moth_dust"), 2));
            }
            _ => {}
        }
        self.add_renown(renown);
        self.count("festivals", 1);
        if let Some(f) = &mut self.fest {
            f.result = text.clone()
        }
        self.sfx("fanfare");
        self.ev.push(Ev::Note(text));
        self.fishing = None;
    }
}
