//! Livestock and pets.
use super::*;

impl World {
    /// A new animal, with a name that nobody has yet.
    pub fn add_animal(&mut self, kind: &str, coat: u8) {
        let used: Vec<String> = self.animals.iter().map(|a| a.name.clone()).collect();
        let free: Vec<_> = NAMES.iter().filter(|n| !used.contains(&n.to_string())).collect();
        let name = if free.is_empty() { format!("Bun {}", used.len()) } else { free[self.rng.below(free.len())].to_string() };
        self.animals.push(Animal {
            kind: kind.into(),
            name,
            coat,
            age: 0,
            friend: 0,
            mood: 180,
            fed: true,
            petted: false,
            ready: false,
            since: 0,
            expecting: false,
            map: None,
            x: 0.0,
            y: 0.0,
            dir: Dir::Down,
            t: 0.0,
            moving: false,
            eating: 0.0,
        });
        self.place_animals();
    }

    pub fn animals_in(&self, barn: bool) -> usize {
        self.animals.iter().filter(|a| a.k().barn == barn).count()
    }

    /// The animal you would touch at this tile.
    pub fn animal_near(&self, t: (i32, i32)) -> Option<usize> {
        let (cx, cy) = (t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 10.0);
        closest(
            self.animals
                .iter()
                .enumerate()
                .filter(|(_, a)| a.map == Some(self.p.map))
                .map(|(i, a)| (i, (a.x - cx).abs().max((a.y - cy).abs()))),
            15.0,
        )
    }

    /// Strokes an animal and takes what it has ready, if it has.
    pub fn pet_animal(&mut self, i: usize) {
        let shep = self.p.perk("shepherd");
        let a = &mut self.animals[i];
        let (x, y, m) = (a.x, a.y, a.map.unwrap());
        if a.ready && a.adult() && a.kind != "pig" {
            // Stardew's produce quality model.
            let k = a.k();
            let score = a.friend as f32 / 1000.0 - (1.0 - a.mood as f32 / 225.0) + if shep { 0.2 } else { 0.0 };
            let large = k.large != k.product && a.friend >= 200 && self.rng.chance((a.friend as f32 + a.mood as f32) / 1600.0);
            let q = if score > 0.95 && self.rng.chance(score / 2.0) {
                3
            } else if self.rng.chance(score / 2.0) {
                2
            } else if self.rng.chance(score) {
                1
            } else {
                0
            };
            let rare = a.kind == "chicken" && a.coat == 4;
            let id = if rare && self.rng.chance(0.25) {
                "golden_egg"
            } else if large {
                k.large
            } else {
                k.product
            };
            a.ready = false;
            a.friend = (a.friend + 5).min(1000);
            self.give(Stack { id: it(id), n: 1, q, of: None });
            self.xp(S_RANCH, 10);
            self.count("produce", 1);
            self.sfx("pickup");
        }
        let a = &mut self.animals[i];
        if !a.petted {
            a.petted = true;
            a.friend = (a.friend + if shep { 30 } else { 15 }).min(1000);
            a.mood = (a.mood + 35).min(255);
            a.eating = 0.0;
            a.moving = false;
            a.t = 1.5;
            let v = match a.kind.as_str() {
                "chicken" => "cluck",
                "duck" => "quack",
                "cow" => "moo",
                "goat" | "sheep" => "baa",
                "pig" => "oink",
                _ => "squeak",
            };
            self.ev.push(Ev::Fx("heart", m, x, y - 14.0));
            self.sfx(v);
            self.xp(S_RANCH, 5);
            self.count("pets", 1);
            self.p.act = Some(Action { done: true, ..Action::new(ActKind::Pet, 0.35) });
        } else {
            let s = format!(
                "{} the {}  {}",
                a.name,
                a.k().name,
                "♥".repeat(a.hearts() as usize) + &"♡".repeat(5 - a.hearts() as usize)
            );
            self.toast(s);
        }
    }

    /// Gives it the treat in your hand, so that there is a little one by morning. It has to be grown and fond of you,
    /// and there has to be room.
    pub fn treat_animal(&mut self, i: usize) {
        let a = &self.animals[i];
        let (barn, full) = (a.k().barn, a.hearts() >= 3 && a.adult());
        let cap = COOP_CAP[if barn { self.barn } else { self.coop } as usize];
        if !full {
            return self.toast(format!("{} isn't fond enough of you yet (3 hearts).", a.name));
        }
        if self.animals_in(barn) >= cap {
            return self.toast("There's no room for a little one.");
        }
        self.p.take_held(1);
        self.animals[i].expecting = true;
        let (x, y, m) = (self.animals[i].x, self.animals[i].y, self.p.map);
        self.ev.push(Ev::Fx("heart", m, x, y - 14.0));
        self.toast(format!("{} looks delighted. Check back in the morning!", self.animals[i].name));
        self.sfx("magic");
    }

    /// Puts them where they belong at this hour: outdoors on a fair day, and otherwise in.
    pub fn place_animals(&mut self) {
        let out = matches!(self.weather, Weather::Sun | Weather::Wind | Weather::Heat);
        let outside = out && self.season() != 3 && self.hour() < self.sun().1 - 1.0;
        let (mut c, mut b) = (0, 0);
        for a in &mut self.animals {
            let barn = a.k().barn;
            let i = if barn {
                b += 1;
                b - 1
            } else {
                c += 1;
                c - 1
            };
            if outside {
                a.map = Some(MapId::Farm);
                let (x, y) = if barn { (62 + i % 5 * 2, 19 + i / 5 * 2) } else { (53 + i % 4 * 2, 19 + i / 4 * 2) };
                a.x = x as f32 * TILE + 8.0;
                a.y = y as f32 * TILE + 12.0;
            } else {
                let m = if barn { MapId::Barn } else { MapId::Coop };
                a.map = Some(m);
                let s = static_map(m).spots[&format!("a{}", i % 8)];
                a.x = s.0 as f32 * TILE + 8.0;
                a.y = s.1 as f32 * TILE + 12.0;
            }
            a.t = i as f32 * 0.7;
        }
    }

    /// Lets the animals on this map wander, graze and, if they are pigs, dig.
    pub(crate) fn tick_animals(&mut self, dt: f32) {
        if self.animals.is_empty() {
            return;
        }
        if self.hour() >= self.sun().1 - 1.0
            && self.animals.iter().any(|a| a.map == Some(MapId::Farm))
            && self.p.map != MapId::Farm
        {
            self.place_animals();
        }
        for i in 0..self.animals.len() {
            let mut a = self.animals[i].clone();
            if a.map != Some(self.p.map) {
                continue;
            }
            a.t -= dt;
            if a.t <= 0.0 {
                a.moving = !a.moving && self.rng.chance(0.6);
                a.t = 0.6 + self.rng.f() * 2.2;
                a.eating = 0.0;
                if a.moving {
                    a.dir = [Dir::Down, Dir::Up, Dir::Left, Dir::Right][self.rng.below(4)]
                } else if self.rng.chance(0.5) {
                    a.eating = a.t
                }
            }
            if a.moving {
                let (dx, dy) = a.dir.v();
                let sp = if a.k().barn { 14.0 } else { 20.0 };
                let (nx, ny) = (a.x + dx as f32 * sp * dt, a.y + dy as f32 * sp * dt);
                let m = a.map.unwrap();
                let (tx, ty) = ((nx / TILE) as i32, (ny / TILE) as i32);
                // Keep the herd around the pasture side of the farm.
                let home = m != MapId::Farm || (48..76).contains(&tx) && (18..42).contains(&ty);
                if home
                    && !self.box_blocked(m, nx, ny, false)
                    && self.map(m).at(tx, ty) != G::Water
                    && self.map(m).warp_at(tx, ty).is_none()
                {
                    a.x = nx;
                    a.y = ny;
                } else {
                    a.t = 0.0
                }
            }
            if a.eating > 0.0 && a.map == Some(MapId::Farm) {
                let t = ((a.x / TILE) as i32, (a.y / TILE) as i32);
                if let Some(Obj::Grass(_)) = self.obj(MapId::Farm, t.0, t.1) {
                    self.remove(MapId::Farm, t.0, t.1);
                    a.fed = true;
                    a.friend = (a.friend + 8).min(1000);
                    a.mood = 255;
                }
            }
            if a.kind == "pig" && a.ready && a.adult() && a.map == Some(MapId::Farm) && self.rng.chance(dt * 0.05) {
                let t = ((a.x / TILE) as i32, (a.y / TILE) as i32);
                if self.obj(MapId::Farm, t.0, t.1).is_none() && !self.soil.contains_key(&t) {
                    self.put(MapId::Farm, t.0, t.1, Obj::Forage(it("truffle")));
                    a.ready = false;
                }
            }
            self.animals[i] = a;
        }
    }

    /// Feeds them from the hay, works out moods and produce, and brings on the young.
    pub(super) fn animals_overnight(&mut self, sum: &mut Summary) {
        let mut born = vec![];
        let mut hungry = 0;
        for i in 0..self.animals.len() {
            let mut a = self.animals[i].clone();
            if !a.fed && self.hay > 0 {
                self.hay -= 1;
                a.fed = true;
                a.mood = (a.mood + 10).min(255);
            }
            if !a.fed {
                a.friend = (a.friend - 20).max(0);
                a.mood = (a.mood - 100).max(0);
                hungry += 1;
            }
            if !a.petted {
                a.friend = (a.friend - (10 - a.friend / 200)).max(0);
                a.mood = (a.mood - 20).max(0);
            }
            a.age += 1;
            a.since += 1;
            if a.adult() && a.fed && a.since >= a.k().every && (a.mood >= 70 || self.rng.chance(a.mood as f32 / 70.0)) {
                a.ready = true;
                a.since = 0;
            }
            if a.expecting {
                a.expecting = false;
                let n = a.k().coats.len();
                // Mostly the parent's coat; sometimes a step rarer.
                let c = if self.rng.chance(0.3) {
                    (a.coat as usize + 1).min(n - 1)
                } else if self.rng.chance(0.3) {
                    self.rng.below(n - 1)
                } else {
                    a.coat as usize
                };
                born.push((a.kind.clone(), c as u8));
            }
            a.fed = false;
            a.petted = false;
            self.animals[i] = a;
        }
        if hungry > 0 {
            sum.notes.push(format!("{hungry} of your animals went hungry. They need hay or fresh grass."))
        }
        for (k, c) in born {
            self.add_animal(&k, c);
            let a = self.animals.last().unwrap();
            sum.notes.push(format!("A baby {} was born! You named it {}.", a.k().name.to_lowercase(), a.name));
        }
    }
}

/// A kind of animal, as the ranch sells it.
pub struct AnimalKind {
    pub id: &'static str,
    pub name: &'static str,
    /// It lives in the barn. Otherwise it lives in the coop.
    pub barn: bool,
    pub price: i64,
    /// Days between one egg, or fleece, and the next.
    pub every: u32,
    /// Days until it is full grown.
    pub grown: u32,
    pub product: &'static str,
    /// What a fond and happy one gives now and then instead. The same as `product` if there is no such thing.
    pub large: &'static str,
    /// Coat colours, common to rare.
    pub coats: &'static [(u32, u32)],
}

pub const ANIMALS: [AnimalKind; 8] = [
    AnimalKind {
        id: "chicken",
        name: "Chicken",
        barn: false,
        price: 800,
        every: 1,
        grown: 3,
        product: "egg",
        large: "large_egg",
        coats: &[(0xfaf6ee, 0xe8d8c0), (0xb8713c, 0x8a4c28), (0x4a4450, 0x2e2a36), (0x8ab8e0, 0x5a88c0), (0xffd44a, 0xe89a20)],
    },
    AnimalKind {
        id: "duck",
        name: "Duck",
        barn: false,
        price: 1200,
        every: 2,
        grown: 5,
        product: "duck_egg",
        large: "feather",
        coats: &[(0xf4f0e4, 0xd8d0b8), (0x8a6a4a, 0x5e4630), (0x4a8a6a, 0x6a5040), (0xf0a0c0, 0xd07098)],
    },
    AnimalKind {
        id: "rabbit",
        name: "Rabbit",
        barn: false,
        price: 4000,
        every: 4,
        grown: 6,
        product: "rabbit_wool",
        large: "rabbit_wool",
        coats: &[(0xe8dccc, 0xc8b49c), (0x8a6a50, 0x684c38), (0x5a5660, 0x3e3a46), (0xc8b8f0, 0x9a88d0)],
    },
    AnimalKind {
        id: "cow",
        name: "Cow",
        barn: true,
        price: 1500,
        every: 1,
        grown: 5,
        product: "milk",
        large: "large_milk",
        coats: &[(0xf8f4ec, 0x3a3438), (0xc88450, 0xf4e4d0), (0x5a4038, 0x3e2a26), (0xf4b8c8, 0xffffff), (0x98b8e8, 0xe8f0ff)],
    },
    AnimalKind {
        id: "goat",
        name: "Goat",
        barn: true,
        price: 3200,
        every: 2,
        grown: 5,
        product: "goat_milk",
        large: "goat_milk",
        coats: &[(0xe8e0d0, 0xb8a890), (0x8a6448, 0x5c4030), (0x484450, 0xd8d4dc), (0xf0c060, 0xc08830)],
    },
    AnimalKind {
        id: "sheep",
        name: "Sheep",
        barn: true,
        price: 5000,
        every: 3,
        grown: 4,
        product: "wool",
        large: "wool",
        coats: &[(0xf6f2ea, 0x4a4048), (0xd8c4a4, 0x6a4c3a), (0x5c5864, 0x2e2a34), (0xf4c0d8, 0x8a5870), (0xb8d8f8, 0x50688a)],
    },
    AnimalKind {
        id: "alpaca",
        name: "Alpaca",
        barn: true,
        price: 7500,
        every: 3,
        grown: 6,
        product: "alpaca_wool",
        large: "alpaca_wool",
        coats: &[(0xe8c498, 0xc89a68), (0xf8f0e4, 0xd8c8b0), (0x7a5440, 0x583a2c), (0xb0a0e0, 0x8070b8)],
    },
    AnimalKind {
        id: "pig",
        name: "Pig",
        barn: true,
        price: 9000,
        every: 1,
        grown: 8,
        product: "truffle",
        large: "truffle",
        coats: &[(0xf4b0a8, 0xd88880), (0x6a5a5c, 0xf0b8b0), (0xc88858, 0xa06438), (0xf8d860, 0xd8a830)],
    },
];

pub fn animal_kind(id: &str) -> &'static AnimalKind {
    ANIMALS.iter().find(|a| a.id == id).expect("animal kind")
}

/// One of your animals. Where it stands isn't saved, and is worked out again each morning.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Animal {
    pub kind: String,
    pub name: String,
    pub coat: u8,
    pub age: u32,
    /// 0..1000
    pub friend: i32,
    /// 0..255
    pub mood: i32,
    pub fed: bool,
    pub petted: bool,
    /// There is something to collect.
    pub ready: bool,
    /// Days since it last gave anything.
    pub since: u32,
    /// There will be a young one in the morning.
    pub expecting: bool,
    #[serde(skip)]
    pub map: Option<MapId>,
    #[serde(skip)]
    pub x: f32,
    #[serde(skip)]
    pub y: f32,
    #[serde(skip)]
    pub dir: Dir,
    /// Seconds until it thinks of something else to do.
    #[serde(skip)]
    pub t: f32,
    #[serde(skip)]
    pub moving: bool,
    #[serde(skip)]
    pub eating: f32,
}

impl Animal {
    pub fn k(&self) -> &'static AnimalKind {
        animal_kind(&self.kind)
    }
    pub fn adult(&self) -> bool {
        self.age >= self.k().grown
    }
    pub fn hearts(&self) -> i32 {
        self.friend / 200
    }
}

/// How many animals the coop holds at each size, and the barn too.
pub const COOP_CAP: [usize; 4] = [0, 4, 6, 8];

/// Names for new animals.
pub(super) const NAMES: [&str; 28] = [
    "Bun",
    "Clover",
    "Pickle",
    "Mabel",
    "Truffle",
    "Button",
    "Pudding",
    "Hazel",
    "Sprout",
    "Dumpling",
    "Biscuit",
    "Fern",
    "Marble",
    "Waffle",
    "Nutmeg",
    "Olive",
    "Pepper",
    "Mochi",
    "Juniper Jr",
    "Bramble",
    "Toffee",
    "Maple",
    "Figgy",
    "Posy",
    "Noodle",
    "Tansy",
    "Crumpet",
    "Moss",
];
