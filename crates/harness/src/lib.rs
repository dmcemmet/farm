//! Drives the real game with synthetic input and looks at what comes out.
//! No window, GPU, sound card or clock is involved, so runs are exactly repeatable.
pub mod bot;
pub mod checks;
pub mod decade;
pub mod fight;
pub mod folk;
pub mod golden;
pub mod overdraw;
pub mod parity;
pub mod player;
pub mod power;
pub mod scenarios;
pub mod scenes;
pub mod swings;
pub mod wiki;

use art::canvas::Img;
use game::{input::*, layout::*, menus::*, settings::*, *};
use sim::*;

/// A game plus the hands holding it.
pub struct Rig {
    pub g: Game,
    pub i: Input,
    pub frames: u64,
    /// Frames whose picture was identical to the one before; the shell skips these entirely.
    pub still: u64,
    pub sounds: Vec<&'static str>,
    last: u64,
}
impl Rig {
    pub fn new(w: i32, h: i32) -> Rig {
        Rig { g: Game::new(Box::new(MemStore::default())), i: Input::new(w, h), frames: 0, still: 0, sounds: vec![], last: 0 }
    }
    /// Have a neighbour the player knows wait on the tile below them. Returns who it is.
    pub fn meet(&mut self, id: &str) -> usize {
        let i = sim::data::npc_ix(id).unwrap();
        let (map, (x, y)) = (self.g.w.p.map, self.g.w.p.tile());
        let n = &mut self.g.w.npcs[i];
        n.met = true;
        n.map = map;
        (n.x, n.y) = (x as f32 * TILE + 8.0, (y + 1) as f32 * TILE + 12.0);
        n.path.clear();
        n.pause = 60.0;
        i
    }
    /// In play, past the opening scene, on a sunny morning.
    pub fn world(season: u32, day: u32, hour: f32) -> Rig {
        let mut r = Rig::new(1440, 810);
        let mut w = World::new(5, "Robin", "Wickfield", Avatar::default());
        w.outfit();
        w.flags.insert("arrived".into());
        for e in &DATA.events {
            w.seen_events.insert(e.id.clone());
        }
        w.finish_works(&[]);
        w.set_date(1, season, day);
        w.weather = if season == 3 { Weather::Snow } else { Weather::Sun };
        w.min = hour * 60.0;
        r.g.start(w, 0);
        // everyone is already where their day has taken them
        for h in 6..=hour as u32 {
            r.g.w.min = (h * 60) as f32;
            r.g.w.schedule_npcs();
        }
        r.g.w.min = hour * 60.0;
        r.g.w.schedule_npcs();
        for n in &mut r.g.w.npcs {
            if let Some(&(m, x, y)) = n.path.back() {
                n.map = m;
                n.x = x as f32 * 16.0 + 8.0;
                n.y = y as f32 * 16.0 + 13.0;
                n.path.clear()
            }
        }
        r.g.w.ev.clear();
        r
    }
    pub fn at(mut self, m: MapId, x: i32, y: i32, d: Dir) -> Rig {
        self.g.w.p.map = m;
        self.put(x, y, d);
        self.g.view.reset();
        self
    }
    pub fn put(&mut self, x: i32, y: i32, d: Dir) {
        let p = &mut self.g.w.p;
        p.x = x as f32 * 16.0 + 8.0;
        p.y = y as f32 * 16.0 + 12.0;
        p.dir = d
    }
    pub fn device(mut self, d: Device) -> Rig {
        self.i.device = d;
        self
    }
    pub fn with(mut self, f: impl FnOnce(&mut World)) -> Rig {
        f(&mut self.g.w);
        self
    }
    /// One frame: update, keep the sounds, and notice whether the picture changed.
    pub fn step(&mut self) {
        self.g.update(&self.i);
        self.i.next();
        self.sounds.append(&mut self.g.sounds);
        let h = self.g.frame.hash();
        if h == self.last {
            self.still += 1
        }
        self.last = h;
        self.frames += 1;
    }
    pub fn run(&mut self, n: usize) {
        for _ in 0..n {
            self.step()
        }
    }
    pub fn tap(&mut self, a: Act) {
        self.i.press(a);
        self.step();
        self.i.release(a);
        self.run(3)
    }
    pub fn hold(&mut self, a: Act, n: usize) {
        self.i.press(a);
        self.run(n);
        self.i.release(a);
        self.step()
    }
    pub fn point(&mut self, x: f32, y: f32) {
        self.i.pointer = Some((x, y));
        self.i.pointer_moved = true;
        self.step()
    }
    /// Click the button with this name, wherever it is.
    pub fn click_on(&mut self, name: &str) {
        let a = self.g.focus.place(name).unwrap_or_else(|| panic!("there is no button called {name}"));
        let (x, y) = a.mid();
        let s = self.g.ui_scale as f32;
        self.point((x as f32 + 0.5) * s, (y as f32 + 0.5) * s);
        self.click()
    }
    /// Point at the middle of a tile.
    pub fn aim(&mut self, x: i32, y: i32) {
        let p = self.g.view.world_to_screen(&self.g.frame, x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0);
        let s = self.g.scale as f32;
        self.point((p.0 as f32 + 0.5) * s, (p.1 as f32 + 0.5) * s);
    }
    pub fn click(&mut self) {
        self.i.left_pressed = true;
        self.i.left_down = true;
        self.step();
        self.i.left_down = false;
        self.run(3)
    }
    pub fn right_click(&mut self) {
        self.i.right_pressed = true;
        self.step();
        self.run(3)
    }
    pub fn settle(&mut self) {
        self.run(50)
    }
    pub fn open(&mut self, m: Menu) {
        self.g.open(m);
        self.settle()
    }
    /// Page through whatever is being said, taking the first choice.
    pub fn hear_out(&mut self) {
        for _ in 0..4000 {
            if self.g.talk.is_none() && self.g.queue.is_empty() && self.g.w.scene.is_none() {
                break;
            }
            if self.g.talk.is_some() {
                self.tap(Act::Interact)
            } else {
                self.step()
            }
        }
    }
    pub fn picture(&self) -> Img {
        art::draw::raster_at(&self.g.frame, &self.g.atlas.img, &self.g.view.ground, self.g.frame.scale)
    }
}

/// A farm a hard worker might have by their second summer: used for screenshots, soak and performance.
pub fn lived_in(w: &mut World) {
    let s = w.season();
    w.p.gold = 48_250;
    w.p.house = 1;
    w.p.essence = 3400;
    w.renown = 2600;
    w.deepest = 45;
    w.coop = 2;
    w.barn = 2;
    w.hay = 80;
    w.p.max_mana = 8.0;
    w.p.mana = 6.0;
    w.p.spells = ["dewfall", "growth", "sunbreath", "mend"].iter().map(|s| s.to_string()).collect();
    w.p.xp = [4900, 2200, 1400, 900, 3400, 800, 500, 400, 2300];
    for t in ["hoe", "can", "axe", "pick", "sword", "rod"] {
        w.p.tiers.insert(t.into(), 2);
    }
    for (k, n) in [("chicken", 3), ("duck", 1), ("rabbit", 1), ("cow", 2), ("sheep", 1), ("alpaca", 1), ("goat", 1), ("pig", 1)] {
        for c in 0..n {
            if sim::farm::ANIMALS.iter().any(|a| a.id == k) {
                w.add_animal(k, c);
                let a = w.animals.last_mut().unwrap();
                a.age = 20;
                a.friend = 500 + c as i32 * 130;
                a.ready = c == 0;
            }
        }
    }
    let crops: Vec<_> = DATA.crops.iter().filter(|c| c.seasons[s]).collect();
    for y in 0..6 {
        for x in 0..9 {
            // on both sides of the lane, never across it
            let t = (42 + x, [23, 24, 25, 29, 30, 31][y as usize]);
            w.remove(MapId::Farm, t.0, t.1);
            let c = crops[(x as usize / 2 + (y as usize / 3) * 5) % crops.len()];
            let n = c.stages.len();
            w.soil.insert(
                t,
                Soil {
                    wild: 0,
                    water: (x + y) % 4 != 0 || y > 2,
                    fert: None,
                    crop: Some(Crop {
                        item: c.item,
                        stage: if y % 3 == 2 { n as u8 } else { ((x + y) as usize % (n + 1)) as u8 },
                        day: 0,
                        regrowing: false,
                        dead: false,
                    }),
                },
            );
        }
    }
    for (x, y, k) in [
        (41, 23, "scarecrow"),
        (52, 23, "keg"),
        (54, 23, "furnace"),
        (56, 23, "preserves"),
        (53, 25, "bee_house"),
        (55, 25, "sprinkler2"),
    ] {
        if let Some(i) = sim::data::find(k) {
            w.remove(MapId::Farm, x, y);
            w.put(MapId::Farm, x, y, Obj::Machine { id: i, input: None, out: None, left: 0.0 })
        }
    }
    for (k, n) in [
        ("wood", 180),
        ("stone", 140),
        ("copper_bar", 12),
        ("iron_bar", 7),
        ("turnip", 24),
        ("strawberry", 9),
        ("egg", 5),
        ("milk", 3),
        ("ruby", 1),
        ("coal", 22),
        ("clay", 14),
        ("fiber", 60),
        ("apple", 4),
        ("honey", 2),
    ] {
        if let Some(i) = sim::data::find(k) {
            let mut st = Stack::new(i, n);
            if n < 10 {
                st.q = (n % 3) as u8
            }
            w.p.give(st);
        }
    }
    for (i, n) in w.npcs.iter_mut().enumerate() {
        n.met = i % 6 != 5;
        n.points = (i as i32 * 337) % 2100
    }
    for i in DATA.items.iter().step_by(2) {
        w.collection.insert(i.id.clone(), 3);
    }
    w.roll_requests();
    w.last_summary = Summary {
        lines: vec![
            ("Crops".into(), 24, 1840),
            ("Animal goods".into(), 9, 1290),
            ("Fish".into(), 3, 410),
            ("Forage".into(), 6, 260),
        ],
        total: 3800,
        renown: 60,
        notes: vec!["Clover had a good day and left something for you.".into()],
        passed_out: false,
    };
    w.place_animals();
    w.ev.clear();
}

/// A farm a few good years in: fenced plots with paths between, an orchard, a yard of machines, animals out.
pub fn sample_farm(w: &mut World) {
    lived_in(w);
    let (f, season) = (MapId::Farm, w.season());
    w.soil.clear();
    let map = sim::map::static_map(f);
    let clear = |w: &mut World, x0: i32, y0: i32, x1: i32, y1: i32| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                w.remove(f, x, y);
            }
        }
    };
    clear(w, 20, 19, 60, 42);
    let put = |w: &mut World, x: i32, y: i32, k: &str| {
        let Some(i) = sim::data::find(k) else { panic!("no item called {k}") };
        if w.tile_blocked(f, x, y, false) || matches!(map.at(x, y), sim::map::G::Dirt | sim::map::G::Cobble) {
            return;
        }
        w.put(
            f,
            x,
            y,
            if i.def().cat == Cat::Machine { Obj::Machine { id: i, input: None, out: None, left: 0.0 } } else { Obj::Deco(i) },
        )
    };
    // plots: four crops to a plot in tidy rows, a sprinkler in the middle, a scarecrow at one corner
    let crops: Vec<_> = DATA.crops.iter().filter(|c| c.seasons[season]).collect();
    if !crops.is_empty() {
        for (n, (x0, y0)) in [(43, 20), (50, 20), (43, 31), (50, 31), (43, 37), (50, 37)].into_iter().enumerate() {
            for y in 0..5 {
                for x in 0..6 {
                    let t = (x0 + x, y0 + y);
                    if (x, y) == (2, 2) {
                        put(w, t.0, t.1, "sprinkler2");
                        continue;
                    }
                    if w.tile_blocked(f, t.0, t.1, false) || !matches!(map.at(t.0, t.1), sim::map::G::Grass | sim::map::G::Meadow)
                    {
                        continue;
                    }
                    let c = crops[(n * 2 + (y > 2) as usize) % crops.len()];
                    let full = c.stages.len() as u8;
                    let stage = if n % 3 == 2 { full.saturating_sub(1 + (y == 4) as u8) } else { full };
                    w.soil.insert(
                        t,
                        Soil {
                            water: true,
                            fert: None,
                            crop: Some(Crop { item: c.item, stage, day: 0, regrowing: false, dead: false }),
                            wild: 0,
                        },
                    );
                }
            }
        }
    }
    for y in 30..42 {
        put(w, 42, y, "fence");
        put(w, 56, y, "fence");
        if y != 36 {
            put(w, 49, y, "stone_path")
        }
    }
    for x in 42..57 {
        if x != 49 {
            put(w, x, 30, "fence")
        }
        put(w, x, 36, "stone_path");
        put(w, x, 42, "fence")
    }
    for (x, y) in [(49, 20), (49, 21), (49, 22), (49, 23), (49, 24)] {
        put(w, x, y, "stone_path")
    }
    for (x, y, k) in [
        (56, 21, "scarecrow"),
        (56, 22, "keg"),
        (56, 23, "keg"),
        (56, 24, "preserves"),
        (57, 30, "scarecrow"),
        (41, 30, "lamp_post"),
        (57, 36, "lamp_post"),
        (48, 30, "torch"),
        (50, 30, "torch"),
    ] {
        if sim::data::find(k).is_some() {
            w.remove(f, x, y);
            put(w, x, y, k)
        }
    }
    // the orchard, with hives between the rows
    for (n, y) in [30, 34, 38].into_iter().enumerate() {
        for (i, x) in [23, 27, 31, 35].into_iter().enumerate() {
            if w.tile_blocked(f, x, y, false) {
                continue;
            }
            let kind = if (i + n * 3) % 7 == 6 { 12 } else { [[11, 15], [12, 13], [10, 14], [10, 11]][season][(i + n) % 2] };
            let ripe = sim::world::FRUIT_TREES[kind - 10].1 == season;
            w.put(
                f,
                x,
                y,
                Obj::Tree { kind: kind as u8, stage: 4, hp: 14, fruit: if ripe { 2 + (i % 2) as u8 } else { 0 }, age: 60 },
            );
            if i < 3 {
                put(w, x + 2, y, if (i + n) % 2 == 0 { "bee_house" } else { "flower_pot" })
            }
        }
    }
    w.place_animals();
    w.ev.clear();
}

/// Run scenes across the machine's cores.
pub fn each(want: &(dyn Fn(&str) -> bool + Sync), f: impl Fn(&'static str, fn() -> Rig) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let n = std::thread::available_parallelism().map_or(2, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| {
                while let Some((k, g)) = scenes::SCENES.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    if want(k) {
                        f(k, *g)
                    }
                }
            });
        }
    });
}
type Case = (&'static str, fn() -> Result<(), String>);
/// Run named cases in parallel; a crash counts as a failure of that case alone.
pub fn run_all(v: &[Case], want: &(dyn Fn(&str) -> bool + Sync)) -> Vec<(&'static str, Result<(), String>)> {
    std::thread::scope(|s| {
        let h: Vec<_> = v.iter().filter(|c| want(c.0)).map(|c| (c.0, s.spawn(c.1))).collect();
        h.into_iter()
            .map(|(n, h)| {
                (
                    n,
                    h.join().unwrap_or_else(|e| {
                        Err(format!(
                            "crashed: {}",
                            e.downcast_ref::<String>()
                                .cloned()
                                .or(e.downcast_ref::<&str>().map(|s| s.to_string()))
                                .unwrap_or_default()
                        ))
                    }),
                )
            })
            .collect()
    })
}
