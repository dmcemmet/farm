//! What happens between bedtime and morning.
use super::*;

impl World {
    /// Finish the day: ship goods, grow things, roll the weather, wake up.
    pub fn end_day(&mut self, passed_out: bool) {
        self.holes.clear();
        self.miss_date();
        self.beds_for(false);
        let mut sum = Summary { passed_out, ..Default::default() };
        self.sell_shipped(&mut sum);
        if passed_out {
            let fee = (self.p.gold / 10).min(1000);
            self.p.gold -= fee;
            sum.notes.push(format!("Someone carried you home. Lost {fee}g along the way."));
        }
        let (old_season, late) = (self.season(), self.min >= 1440.0);
        let winter_before = old_season == 3;
        self.day += 1;
        if self.flag("sluice_shut") {
            self.flags.insert("fen_low".into());
        }
        self.min = DAY_START;
        self.acc_min = 0.0;
        self.weather = self.tomorrow;
        let new_season = self.season() != old_season;
        if self.p.map == MapId::Mine {
            self.sweep(48.0)
        }
        self.mine = None;
        self.objs.remove(&MapId::Mine);
        self.drops.retain(|d| d.map != MapId::Mine);
        self.fest = None;
        self.fest_done = None;

        let season = self.season();
        self.grow_beds(new_season, false, &mut sum);
        if new_season {
            sum.notes.push(format!("{} has come to Wickmere.", SEASONS[season]))
        }

        self.sprinkle(MapId::Farm);
        self.tend_farm();
        // and everything again under glass, where there are no seasons
        self.beds_for(true);
        self.grow_beds(false, true, &mut sum);
        self.sprinkle(MapId::Greenhouse);
        self.beds_for(false);
        self.age_casks();
        for (id, m) in &mut self.objs {
            let pace = World::pace_of(*id);
            for o in m.values_mut() {
                if let Obj::Machine { id, left, .. } = o {
                    if id.key() != "cask" {
                        *left -= 480.0 * pace
                    }
                }
            }
        }
        self.regrow_wilds();
        if new_season {
            for m in self.objs.values_mut() {
                m.retain(|_, o| !matches!(o, Obj::Forage(_)))
            }
        }
        if winter_before && season == 0 || season != 3 {
            // farm grass spreads slowly
            for _ in 0..4 {
                let (x, y) = (self.rng.range(4, 75), self.rng.range(20, 50));
                if static_map(MapId::Farm).is_wild(x, y)
                    && self.obj(MapId::Farm, x, y).is_none()
                    && !self.soil.contains_key(&(x, y))
                {
                    let v = self.rng.below(3) as u8;
                    self.put(MapId::Farm, x, y, Obj::Grass(v));
                }
            }
        }
        self.plots_overnight(&mut sum);
        self.spawn_forage();

        self.animals_overnight(&mut sum);

        // recovery (Mistria leaves you a quarter short after fainting)
        let r = if passed_out {
            0.75
        } else if late {
            0.9
        } else {
            1.0
        };
        self.p.stamina = self.p.max_stamina * r;
        self.p.health = self.p.max_health * r;
        self.p.mana = self.p.max_mana;
        self.p.buffs.clear();
        self.p.act = None;
        self.p.charge = 0.0;
        self.p.z = 0.0;
        self.p.vz = 0.0;
        self.p.swim = false;
        self.fishing = None;
        self.finish_orders(&mut sum);
        self.roll_weather();
        self.p.map = MapId::FarmHouse;
        let (x, y) = self.bedside();
        self.p.x = x as f32 * TILE + 8.0;
        self.p.y = y as f32 * TILE + 13.0;
        self.p.dir = Dir::Down;
        self.last_summary = sum;
        self.start_day();
        self.ev.push(Ev::Open(Ui::DaySummary));
        self.ev.push(Ev::Warp);
    }

    /// What was in the box by the road: sold, and written down.
    fn sell_shipped(&mut self, sum: &mut Summary) {
        let mut by: std::collections::BTreeMap<String, (u32, i64)> = Default::default();
        let mult = 1.0 + if self.rank() >= 9 { 0.05 } else { 0.0 } + if self.flag("built_harbour") { 0.05 } else { 0.0 };
        for s in std::mem::take(&mut self.ship) {
            // a gift that didn't fit in the bag ends up here; nobody buys those, so it comes back, or waits
            if matches!(s.id.def().cat, Cat::Tool | Cat::Quest) {
                let n = self.p.give(s.clone());
                if n > 0 {
                    self.ship.push(Stack { n, ..s })
                }
                continue;
            }
            let pk = match s.id.def().cat {
                Cat::Crop | Cat::Flower | Cat::Fruit if self.p.perk("tiller") => 1.1,
                Cat::Animal if self.p.perk("rancher") => 1.2,
                Cat::Fish if self.p.perk("fisher") => 1.25,
                Cat::Bar if self.p.perk("smith") => 1.3,
                Cat::Artisan | Cat::Dish if self.p.perk("connoisseur") => 1.2,
                _ => 1.0,
            };
            let g = (s.price() as f64 * s.n as f64 * pk * mult) as i64;
            let e = by.entry(s.name()).or_default();
            e.0 += s.n;
            e.1 += g;
            self.count("ship", s.n);
            *self.stats.entry(format!("ship_{}", s.id.key())).or_default() += s.n;
        }
        for (k, (n, g)) in by {
            sum.total += g;
            sum.lines.push((k, n, g));
        }
        sum.lines.sort_by_key(|l| -l.2);
        self.p.gold += sum.total;
        sum.renown = ((sum.total / 60) as u32).min(40);
        self.add_renown(sum.renown);
    }
    /// Every bed on the farm, a day further on: crops, crows, and the grass coming in from the edges.
    fn grow_beds(&mut self, new_season: bool, glass: bool, sum: &mut Summary) {
        let season = self.season();
        let retain = self.p.perk("dew");
        let keys: Vec<_> = self.soil.keys().copied().collect();
        let scare: Vec<(i32, i32)> = self
            .objs
            .get(&MapId::Farm)
            .map(|o| {
                o.iter()
                    .filter(|(_, v)| matches!(v, Obj::Machine { id, .. } if id.key() == "scarecrow"))
                    .map(|(k, _)| *k)
                    .collect()
            })
            .unwrap_or_default();
        let mut crows = 0;
        let planted = self.soil.values().filter(|s| s.crop.is_some()).count();
        // grass comes in from the edges of a bed left empty, and not in winter
        let beds: std::collections::BTreeSet<_> = self.soil.keys().copied().collect();
        for k in keys {
            let mut s = self.soil.remove(&k).unwrap();
            let quick = matches!(s.fert.map(|f| f.key()), Some("speed_gro"));
            let dewy = matches!(s.fert.map(|f| f.key()), Some("retain_soil"));
            if let Some(c) = &mut s.crop {
                if !c.dead {
                    if s.water {
                        grow(c);
                        if quick && self.rng.chance(0.17) || self.p.perk("agronomist") && self.rng.chance(0.1) {
                            grow(c)
                        }
                    }
                    if new_season && !c.def().seasons[season] {
                        c.dead = true
                    }
                    if !glass
                        && planted > 15
                        && crows < 3
                        && self.rng.chance(0.004)
                        && !scare.iter().any(|p| (p.0 - k.0).pow(2) + (p.1 - k.1).pow(2) <= 64)
                    {
                        crows += 1;
                        s.crop = None;
                    }
                }
            }
            let mut dice = Rng::mix(&[self.seed, self.day as u64, k.0 as u64, k.1 as u64, 83]);
            let open = [(0, 1), (1, 0), (0, -1), (-1, 0)].iter().filter(|d| !beds.contains(&(k.0 + d.0, k.1 + d.1))).count();
            if s.crop.is_some() {
                s.wild = 0
            } else if !glass && season != 3 && dice.chance(0.22 + 0.1 * open as f32) {
                s.wild += 1
            }
            let keep = s.wild <= WILD;
            s.water = s.water && (dewy && self.rng.chance(0.66) || retain && self.rng.chance(0.25));
            if keep {
                self.soil.insert(k, s);
            } else if dice.chance(0.4) && self.obj(MapId::Farm, k.0, k.1).is_none() {
                self.put(MapId::Farm, k.0, k.1, Obj::Grass(dice.below(3) as u8))
            }
        }
        if crows > 0 {
            sum.notes.push(format!("Crows ate {crows} of your crops. A scarecrow would help."))
        }
    }
    /// The sprinklers of a field, or of the greenhouse.
    fn sprinkle(&mut self, m: MapId) {
        let all = self.objs.get(&m).into_iter().flatten();
        let all: Vec<_> = all
            .filter_map(|(t, o)| match o {
                Obj::Machine { id, .. } if id.key().starts_with("sprinkler") => Some((*t, id.key())),
                _ => None,
            })
            .collect();
        for (t, k) in all {
            let v = sprinkled(k, t);
            self.wet(&v);
            if k == "sprinkler_feed" {
                for t in &v {
                    if let Some(so) = self.soil.get_mut(t) {
                        if so.fert.is_none() && so.crop.is_none() {
                            so.fert = Some(it("fertilizer"))
                        }
                    }
                }
            }
        }
    }
    /// Bees and trees.
    fn tend_farm(&mut self) {
        let season = self.season();
        let farm: Vec<((i32, i32), Obj)> =
            self.objs.get(&MapId::Farm).map(|o| o.iter().map(|(k, v)| (*k, v.clone())).collect()).unwrap_or_default();
        for ((x, y), o) in farm {
            match o {
                Obj::Machine { id, input, out, left } => match id.key() {
                    "bee_house" if season != 3 && out.is_none() => {
                        let k = format!("bee_{x}_{y}");
                        let d = *self.stats.get(&k).unwrap_or(&0) + 1;
                        self.stats.insert(k.clone(), d);
                        if d >= 4 {
                            self.stats.insert(k, 0);
                            let mut near = None;
                            for (p, s) in &self.soil {
                                if (p.0 - x).abs() + (p.1 - y).abs() <= 5 {
                                    if let Some(c) = &s.crop {
                                        if c.ripe() && c.def().form == "flower" {
                                            near = Some(c.item)
                                        }
                                    }
                                }
                            }
                            self.put(
                                MapId::Farm,
                                x,
                                y,
                                Obj::Machine { id, input, out: Some(Stack { of: near, ..Stack::new(it("honey"), 1) }), left },
                            );
                        }
                    }
                    _ => {}
                },
                Obj::Tree { kind, mut stage, hp, mut fruit, mut age } => {
                    age += 1;
                    if kind >= 10 {
                        if age % 5 == 0 && stage < 4 {
                            stage += 1
                        }
                        if age >= 21 {
                            stage = 4
                        }
                        let f = FRUIT_TREES[kind as usize - 10];
                        if stage == 4 && f.1 == season {
                            fruit = (fruit + 1).min(3)
                        } else if f.1 != season {
                            fruit = 0
                        }
                    } else if stage < 4 && season != 3 && self.rng.chance(0.25) {
                        stage += 1
                    }
                    let hp = if stage == 4 { 14.max(hp) } else { hp };
                    self.put(MapId::Farm, x, y, Obj::Tree { kind, stage, hp, fruit, age });
                    if kind < 10 && stage == 4 && self.rng.chance(0.02) {
                        let (a, b) = (x + self.rng.range(-3, 3), y + self.rng.range(-3, 3));
                        if static_map(MapId::Farm).is_wild(a, b)
                            && static_map(MapId::Farm).verdant(a, b)
                            && self.obj(MapId::Farm, a, b).is_none()
                            && !self.soil.contains_key(&(a, b))
                            && !self.tile_blocked(MapId::Farm, a, b, false)
                        {
                            self.put(MapId::Farm, a, b, Obj::Tree { kind, stage: 0, hp: 4, fruit: 0, age: 0 });
                        }
                    }
                }
                _ => {}
            }
        }
    }
    /// Wild places recover: a few new things a night, and young trees come on.
    fn regrow_wilds(&mut self) {
        for id in [MapId::Forest, MapId::Mountain, MapId::Town] {
            let map = static_map(id);
            for _ in 0..6 {
                let (x, y) = (self.rng.below(map.w as usize) as i32, self.rng.below(map.h as usize) as i32);
                if map.is_wild(x, y)
                    && !map.reading(x, y)
                    && self.obj(id, x, y).is_none()
                    && self.objs.get(&id).map(|o| o.len()).unwrap_or(0) < 420
                {
                    let o = if map.at(x, y) == G::Rock {
                        Obj::Rock { kind: if self.rng.chance(0.15) { 1 } else { 0 }, hp: 2 }
                    } else {
                        match self.rng.below(if map.verdant(x, y) { 4 } else { 3 }) {
                            0 => Obj::Twig,
                            1 => Obj::Weed(self.rng.below(3) as u8),
                            2 => Obj::Grass(self.rng.below(3) as u8),
                            _ => Obj::Tree {
                                kind: {
                                    let roll = self.rng.below(4) as u32;
                                    wild_tree(map, x, y, roll)
                                },
                                stage: 1,
                                hp: 8,
                                fruit: 0,
                                age: 0,
                            },
                        }
                    };
                    self.put(id, x, y, o);
                }
            }
            let k: Vec<_> = self
                .objs
                .get(&id)
                .map(|o| o.iter().filter(|(_, v)| matches!(v, Obj::Tree { stage, .. } if *stage < 4)).map(|(k, _)| *k).collect())
                .unwrap_or_default();
            for (x, y) in k {
                if self.rng.chance(0.2) {
                    if let Some(Obj::Tree { stage, hp, .. }) = self.obj_mut(id, x, y) {
                        *stage += 1;
                        *hp = 14;
                    }
                }
            }
        }
    }
    /// What Emeric and Bram had promised for today.
    fn finish_orders(&mut self, sum: &mut Summary) {
        if let Some((t, d)) = self.p.upgrading.clone() {
            if self.day >= d {
                *self.p.tiers.entry(t.clone()).or_default() += 1;
                self.p.upgrading = None;
                if t == "can" {
                    self.p.water = self.can_holds()
                }
                self.count("upgrade", 1);
                self.give(Stack::new(it(&t), 1));
                sum.notes.push(format!("Emeric left your new {} by the door.", tool_name(&t, self.p.tier(&t))));
            }
        }
        if let Some((b, d)) = self.build_queue.clone() {
            if self.day >= d {
                match b.as_str() {
                    "coop" => self.coop += 1,
                    "barn" => self.barn += 1,
                    "cellar" => self.dig_cellar(),
                    _ => {
                        self.p.house += 1;
                        self.refit()
                    }
                }
                self.build_queue = None;
                sum.notes.push(format!("Bram finished work on your {b}."));
            }
        }
    }

    pub(crate) fn wet(&mut self, v: &[(i32, i32)]) {
        for p in v {
            if let Some(s) = self.soil.get_mut(p) {
                s.water = true
            }
        }
    }

    /// Decides tomorrow's weather, a day ahead, so that the radio can tell it.
    pub(super) fn roll_weather(&mut self) {
        // tomorrow's forecast; festivals always get fair weather
        let d = self.day + 1;
        let (s, dom) = ((d / 28 % 4) as usize, d % 28 + 1);
        if DATA.fests.iter().any(|f| f.season == s && f.day == dom) {
            self.tomorrow = if s == 3 { Weather::Snow } else { Weather::Sun };
            return;
        }
        let r = self.rng.f();
        self.tomorrow = match s {
            0 => {
                if r < 0.2 {
                    Weather::Rain
                } else if r < 0.35 {
                    Weather::Wind
                } else {
                    Weather::Sun
                }
            }
            1 => {
                if r < 0.1 {
                    Weather::Rain
                } else if r < 0.2 {
                    Weather::Storm
                } else if r < 0.42 && dom > 3 {
                    Weather::Heat
                } else {
                    Weather::Sun
                }
            }
            2 => {
                if r < 0.2 {
                    Weather::Rain
                } else if r < 0.25 {
                    Weather::Storm
                } else if r < 0.45 {
                    Weather::Wind
                } else {
                    Weather::Sun
                }
            }
            _ => {
                if r < 0.55 {
                    Weather::Snow
                } else {
                    Weather::Sun
                }
            }
        };
        if self.day < 2 {
            self.tomorrow = if self.day == 1 { Weather::Rain } else { Weather::Sun }
        }
    }

    /// Sets everything up for the morning: rain, people, animals, notices and the post.
    pub(crate) fn start_day(&mut self) {
        if self.raining() {
            for s in self.soil.values_mut() {
                s.water = true
            }
        }
        self.works_overnight();
        self.hunter_night();
        self.place_npcs_for_day();
        self.place_animals();
        self.spouse_helps();
        self.roll_requests();
        self.pin_notices();
        if self.weather == Weather::Heat {
            self.last_summary.notes.push("It's scorching today. Anything you do outside will tire you faster.".into())
        }
        if let Some(f) = self.festival_today() {
            self.hear_of(&f.id);
            self.last_summary.notes.push(format!("Today: the {}, {}!", f.name, MapId::from_key(&f.map).unwrap().whereabouts()));
        }
        self.supper_post();
        self.postman();
        if let Some(i) = self.guest_tonight() {
            self.last_summary.notes.push(format!("{} is coming to supper tonight.", DATA.npcs[i].first))
        }
        let today = (self.season(), self.dom());
        for n in &DATA.npcs {
            if n.birthday == today && n.id != "isolde" && !self.not_arrived(&n.id) {
                self.last_summary.notes.push(format!("It's {}'s birthday.", n.first))
            }
        }
        self.check_quests();
    }
}
