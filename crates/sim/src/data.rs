//! Static content tables, parsed once from `crates/sim/data/*.txt`.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;
use std::sync::LazyLock;

/// The lines of a data file that say something: no blanks, no `#` remarks.
pub fn script(src: &str) -> impl Iterator<Item = &str> {
    src.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'))
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct ItemId(pub u16);

impl ItemId {
    pub fn def(self) -> &'static ItemDef {
        &DATA.items[self.0 as usize]
    }
    pub fn key(self) -> &'static str {
        &self.def().id
    }
}
impl Serialize for ItemId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.key())
    }
}
impl<'de> Deserialize<'de> for ItemId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        find(&s).ok_or_else(|| serde::de::Error::custom(format!("unknown item {s}")))
    }
}

crate::named! { /// What sort of thing an item is.
Cat:
    Tool, Seed, Sapling, Crop, Fruit, Flower, Forage, Fish, Animal, Artisan, Mineral, Ore, Bar, Gem, Artifact, Resource, Dish, Machine, Decor, Monster, Quest, Special, Fertilizer,
}

#[derive(Debug, Clone)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub cat: Cat,
    pub price: i32,
    pub energy: i32,
    pub shape: String,
    pub a: u32,
    pub b: u32,
    pub desc: String,
}

#[derive(Debug, Clone)]
pub struct CropDef {
    pub item: ItemId,
    pub seeds: ItemId,
    pub seasons: [bool; 4],
    pub stages: Vec<u8>,
    pub regrow: u8,
    pub seed_price: i32,
    pub yields: (i32, i32),
    pub form: String,
    pub a: u32,
    pub b: u32,
}
impl CropDef {
    pub fn days(&self) -> u32 {
        self.stages.iter().map(|d| *d as u32).sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FishStyle {
    Smooth,
    Dart,
    Mixed,
    Sinker,
}

#[derive(Debug, Clone)]
pub struct FishDef {
    pub item: ItemId,
    pub places: Vec<String>,
    pub seasons: [bool; 4],
    pub hours: (u32, u32),
    pub weather: String,
    pub difficulty: u32,
    pub style: FishStyle,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ingr {
    Item(ItemId, u32),
    AnyFish(u32),
    AnyFruit(u32),
}

#[derive(Debug, Clone)]
pub enum Unlock {
    Start,
    Skill(usize, u32),
    /// Told by somebody, once they're fond enough of you.
    Heart(usize, u32),
    /// On a card, from this shop, at this price.
    Card(String, u32),
    Rank(u32),
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub cooking: bool,
    /// Made at an anvil, and nowhere else.
    pub forge: bool,
    pub out: ItemId,
    pub n: u32,
    pub needs: Vec<Ingr>,
    pub unlock: Unlock,
}
#[derive(Debug, Clone)]
pub struct Process {
    pub machine: ItemId,
    pub out: ItemId,
    pub n: u32,
    pub input: ItemId,
    pub input_n: u32,
    pub fuel: Option<(ItemId, u32)>,
    pub minutes: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Look {
    pub skin: u32,
    pub hair: String,
    pub haircol: u32,
    pub eye: u32,
    pub top: String,
    pub topcol: u32,
    pub under: u32,
    pub bottom: u32,
    pub acc: Vec<String>,
    pub build: String,
    /// What is on over all of that, when it's cold.
    pub warm: Option<Warm>,
}

/// Winter things: a coat, and the wool that goes with it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Warm {
    /// `parka`, `long`, `cloak`, or `scarf` for the scarf by itself.
    pub cut: String,
    pub coat: u32,
    pub trim: u32,
    pub wool: u32,
    /// Something for the head; empty keeps whatever is on it.
    pub hat: String,
}
/// What a coat covers up, or nobody would wear outside in the cold.
const UNDER_A_COAT: [&str; 26] = [
    "rolled",
    "bareforearms",
    "stethoscope",
    "bowtie",
    "neckerchief",
    "shawl",
    "capelet",
    "brooch",
    "pearls",
    "beads",
    "suspenders",
    "belt",
    "toolbelt",
    "plaid",
    "patches",
    "pattern",
    "yarn",
    "needle",
    "cape",
    "scarf",
    "veil",
    "hat_straw",
    "hat_chef",
    "flower",
    "tattoo",
    "rope",
];
impl Look {
    /// The same person with their winter things on.
    pub fn wrapped(mut self, w: &Warm) -> Look {
        if w.cut != "scarf" {
            self.acc.retain(|a| !UNDER_A_COAT.contains(&a.as_str()));
            if !w.hat.is_empty() {
                self.acc.retain(|a| !a.starts_with("hat_") && a != "headband");
                self.acc.push(w.hat.clone())
            }
        } else {
            self.acc.retain(|a| a != "neckerchief" && a != "scarf")
        }
        self.warm = Some(w.clone());
        self
    }
    /// Winter things for somebody passing through, made up out of what they came in.
    pub fn own_coat(&self) -> Warm {
        let dim = |c: u32| (0..3).fold(0, |a, k| a | ((c >> (k * 8) & 255) * 4 / 5) << (k * 8));
        Warm {
            cut: if self.build == "child" { "parka" } else { "long" }.into(),
            coat: dim(self.topcol),
            trim: 0xd8ccb0,
            wool: 0xc89858,
            hat: if self.acc.iter().any(|a| a.starts_with("hat_") && a != "hat_straw") { "" } else { "hat_wool" }.into(),
        }
    }
    pub fn has(&self, a: &str) -> bool {
        self.acc.iter().any(|x| x == a)
    }
}

#[derive(Debug, Clone)]
pub struct NpcDef {
    pub id: String,
    pub name: String,
    pub first: String,
    pub role: String,
    pub birthday: (usize, u32),
    pub romance: bool,
    pub look: Look,
    pub winter: Option<Warm>,
    pub home: String,
    pub loves: Vec<ItemId>,
    pub likes: Vec<ItemId>,
    pub dislikes: Vec<ItemId>,
    pub hates: Vec<ItemId>,
    pub sched: Vec<(String, Vec<(u32, String)>)>,
    pub lines: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct FestDef {
    pub id: String,
    pub name: String,
    pub season: usize,
    pub day: u32,
    pub map: String,
    pub from: u32,
    pub to: u32,
    pub kind: String,
    pub host: usize,
    pub intro: String,
}

#[derive(Debug, Clone)]
pub struct QuestDef {
    pub id: String,
    pub kind: String,
    pub story: bool,
    pub title: String,
    pub desc: String,
    pub goal: (String, String),
    pub reward: String,
    /// What happened, in a few sentences, for when a story is over.
    pub told: String,
}

#[derive(Debug, Clone)]
pub struct EventDef {
    pub id: String,
    pub manual: bool,
    pub conds: Vec<Vec<String>>,
    pub script: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct InteriorDef {
    pub id: String,
    pub style: String,
    pub rows: Vec<String>,
    pub spots: Vec<(char, String, char)>,
    /// letters only this house uses: symbol, what it is, which kind of one, how wide, whether it's in the way
    pub uses: Vec<(char, String, Option<u32>, i32, bool)>,
}

pub struct Data {
    pub items: Vec<ItemDef>,
    pub by_id: HashMap<String, ItemId>,
    pub crops: Vec<CropDef>,
    pub fish: Vec<FishDef>,
    pub recipes: Vec<Recipe>,
    pub processes: Vec<Process>,
    pub npcs: Vec<NpcDef>,
    pub fests: Vec<FestDef>,
    pub quests: Vec<QuestDef>,
    pub events: Vec<EventDef>,
    pub interiors: Vec<InteriorDef>,
}

pub static DATA: LazyLock<Data> = LazyLock::new(load);

pub const SEASONS: [&str; 4] = ["Spring", "Summer", "Fall", "Winter"];
pub const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
pub const SKILLS: [&str; 9] =
    ["Farming", "Ranching", "Fishing", "Mining", "Combat", "Woodcraft", "Foraging", "Cooking", "Archaeology"];
pub const S_FARM: usize = 0;
pub const S_RANCH: usize = 1;
pub const S_FISH: usize = 2;
pub const S_MINE: usize = 3;
pub const S_COMBAT: usize = 4;
pub const S_WOOD: usize = 5;
pub const S_FORAGE: usize = 6;
pub const S_COOK: usize = 7;
pub const S_ARCH: usize = 8;

pub fn find(id: &str) -> Option<ItemId> {
    DATA.by_id.get(id).copied()
}
/// Look an item up by id. Panics on a typo, which the data tests would catch.
pub fn it(id: &str) -> ItemId {
    find(id).unwrap_or_else(|| panic!("unknown item id '{id}'"))
}
pub fn npc_ix(id: &str) -> Option<usize> {
    DATA.npcs.iter().position(|n| n.id == id)
}
pub fn crop_by_seed(id: ItemId) -> Option<usize> {
    DATA.crops.iter().position(|c| c.seeds == id)
}
pub fn crop_by_item(id: ItemId) -> Option<usize> {
    DATA.crops.iter().position(|c| c.item == id)
}

fn lines(s: &'static str) -> impl Iterator<Item = &'static str> {
    s.lines().map(|l| l.trim_end()).filter(|l| !l.is_empty() && !l.starts_with('#'))
}
fn hex(s: &str) -> u32 {
    u32::from_str_radix(s, 16).unwrap_or_else(|_| panic!("bad colour {s}"))
}
fn num<T: std::str::FromStr>(s: &str) -> T {
    s.trim().parse().unwrap_or_else(|_| panic!("bad number '{s}'"))
}
fn seasons(s: &str) -> [bool; 4] {
    ["S", "U", "F", "W"].map(|c| s.contains(c))
}
fn season_ix(s: &str) -> usize {
    SEASONS.iter().position(|x| x.eq_ignore_ascii_case(s)).unwrap_or_else(|| panic!("bad season {s}"))
}
/// `830` -> minutes since midnight
fn hhmm(s: &str) -> u32 {
    let v: u32 = num(s);
    v / 100 * 60 + v % 100
}
fn cat(s: &str) -> Cat {
    Cat::named(s).unwrap_or_else(|| panic!("bad category {s}"))
}

fn load() -> Data {
    let mut items: Vec<ItemDef> = vec![];
    for l in lines(include_str!("../data/items.txt")).chain(lines(include_str!("../data/items2.txt"))) {
        let f: Vec<&str> = l.split('|').collect();
        assert_eq!(f.len(), 9, "bad item line: {l}");
        items.push(ItemDef {
            id: f[0].into(),
            name: f[1].into(),
            cat: cat(f[2]),
            price: num(f[3]),
            energy: num(f[4]),
            shape: f[5].into(),
            a: hex(f[6]),
            b: hex(f[7]),
            desc: f[8].into(),
        });
    }
    let mut crop_rows = vec![];
    for l in lines(include_str!("../data/crops.txt")) {
        let f: Vec<&str> = l.split('|').collect();
        assert_eq!(f.len(), 13, "bad crop line: {l}");
        let form = f[9];
        let (a, b) = (hex(f[10]), hex(f[11]));
        items.push(ItemDef {
            id: f[0].into(),
            name: f[1].into(),
            cat: if form == "flower" { Cat::Flower } else { Cat::Crop },
            price: num(f[5]),
            energy: num(f[7]),
            shape: format!("crop_{form}"),
            a,
            b,
            desc: f[12].into(),
        });
        let sp: i32 = num(f[6]);
        let st: Vec<u8> = f[3].split(',').map(num).collect();
        let days: u32 = st.iter().map(|d| *d as u32).sum();
        let names: Vec<&str> = (0..4).filter(|i| seasons(f[2])[*i]).map(|i| SEASONS[i]).collect();
        let re = if f[4] != "0" { format!(", then every {} days", f[4]) } else { String::new() };
        items.push(ItemDef {
            id: format!("{}_seeds", f[0]),
            name: format!("{} Seeds", f[1]),
            cat: Cat::Seed,
            price: (sp / 2).max(1),
            energy: 0,
            shape: "seeds".into(),
            a,
            b,
            desc: format!("Plant in {}. Ready in {days} days{re}.", names.join(" or ")),
        });
        crop_rows.push(f);
    }
    let by_id: HashMap<String, ItemId> = items.iter().enumerate().map(|(i, d)| (d.id.clone(), ItemId(i as u16))).collect();
    assert_eq!(by_id.len(), items.len(), "duplicate item ids");
    let g = |s: &str| *by_id.get(s.trim()).unwrap_or_else(|| panic!("data references unknown item '{s}'"));

    let crops = crop_rows
        .iter()
        .map(|f| {
            let y: Vec<i32> = f[8].split('-').map(num).collect();
            CropDef {
                item: g(f[0]),
                seeds: g(&format!("{}_seeds", f[0])),
                seasons: seasons(f[2]),
                stages: f[3].split(',').map(num).collect(),
                regrow: num(f[4]),
                seed_price: num(f[6]),
                yields: (y[0], *y.last().unwrap()),
                form: f[9].into(),
                a: hex(f[10]),
                b: hex(f[11]),
            }
        })
        .collect();

    let fish = lines(include_str!("../data/fish.txt"))
        .map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            FishDef {
                item: g(f[0]),
                places: f[1].split(',').map(|s| s.into()).collect(),
                seasons: seasons(f[2]),
                hours: (num(f[3]), num(f[4])),
                weather: f[5].into(),
                difficulty: num(f[6]),
                style: match f[7] {
                    "smooth" => FishStyle::Smooth,
                    "dart" => FishStyle::Dart,
                    "mixed" => FishStyle::Mixed,
                    "sinker" => FishStyle::Sinker,
                    x => panic!("fish style {x}"),
                },
            }
        })
        .collect();

    let npcs = parse_npcs(&g);
    let nix = |s: &str| npcs.iter().position(|n: &NpcDef| n.id == s).unwrap_or_else(|| panic!("unknown npc {s}"));

    let ingr = |s: &str| -> Vec<Ingr> {
        s.split(',')
            .map(|p| {
                let (a, n) = p.split_once(':').unwrap_or_else(|| panic!("bad ingredient {p}"));
                match a {
                    "any_fish" => Ingr::AnyFish(num(n)),
                    "any_fruit" => Ingr::AnyFruit(num(n)),
                    _ => Ingr::Item(g(a), num(n)),
                }
            })
            .collect()
    };
    let (mut recipes, mut processes) = (vec![], vec![]);
    for l in lines(include_str!("../data/recipes.txt")) {
        let f: Vec<&str> = l.split('|').collect();
        assert_eq!(f.len(), 5, "bad recipe: {l}");
        if matches!(f[0], "craft" | "cook" | "forge") {
            let u: Vec<&str> = f[4].split(':').collect();
            let unlock = match u[0] {
                "start" => Unlock::Start,
                "heart" => Unlock::Heart(nix(u[1]), num(u[2])),
                "card" => Unlock::Card(u[1].into(), num(u[2])),
                "rank" => Unlock::Rank(num(u[1])),
                s => Unlock::Skill(
                    SKILLS.iter().position(|k| k.eq_ignore_ascii_case(s)).unwrap_or_else(|| panic!("bad skill {s}")),
                    num(u[1]),
                ),
            };
            recipes.push(Recipe {
                cooking: f[0] == "cook",
                forge: f[0] == "forge",
                out: g(f[1]),
                n: num(f[2]),
                needs: ingr(f[3]),
                unlock,
            });
        } else {
            let i = ingr(f[3]);
            let get = |x: &Ingr| if let Ingr::Item(a, n) = x { (*a, *n) } else { panic!("process input") };
            processes.push(Process {
                machine: g(f[0]),
                out: g(f[1]),
                n: num(f[2]),
                input: get(&i[0]).0,
                input_n: get(&i[0]).1,
                fuel: i.get(1).map(get),
                minutes: num(f[4]),
            });
        }
    }

    let fests = lines(include_str!("../data/festivals.txt"))
        .map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            FestDef {
                id: f[0].into(),
                name: f[1].into(),
                season: season_ix(f[2]),
                day: num(f[3]),
                map: f[4].into(),
                from: hhmm(f[5]),
                to: hhmm(f[6]),
                kind: f[7].into(),
                host: nix(f[8]),
                intro: f[9].into(),
            }
        })
        .collect();

    let quests = lines(include_str!("../data/quests.txt"))
        .map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            assert_eq!(f.len(), 7, "bad quest {l}");
            let (a, b) = f[4].split_once(' ').unwrap();
            QuestDef {
                id: f[0].into(),
                kind: f[1].into(),
                story: matches!(f[1], "story" | "tale"),
                title: f[2].into(),
                desc: f[3].into(),
                goal: (a.into(), b.into()),
                reward: f[5].into(),
                told: f[6].into(),
            }
        })
        .collect();

    let mut events: Vec<EventDef> = vec![];
    for l in lines(include_str!("../data/events.txt")) {
        if let Some(id) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            events.push(EventDef { id: id.into(), manual: false, conds: vec![], script: vec![] });
        } else if let Some(w) = l.strip_prefix("when=") {
            let e = events.last_mut().unwrap();
            e.manual = w == "manual";
            if !e.manual {
                e.conds = w.split('|').map(|c| c.split_whitespace().map(|x| x.to_string()).collect()).collect();
            }
        } else {
            events.last_mut().unwrap().script.push(l.into());
        }
    }

    let mut interiors: Vec<InteriorDef> = vec![];
    // every room has a front wall, with the door in it, even where the plan stops at the boards
    let front = |rows: &mut Vec<String>| {
        let last: Vec<char> = rows.last().unwrap().chars().collect();
        if !last.contains(&'D') || last.iter().all(|c| matches!(c, '#' | 'D' | ' ')) {
            return;
        }
        let room = |i: usize| last.get(i).is_some_and(|c| !matches!(c, '#' | ' '));
        let wall = (0..last.len())
            .map(|i| match last[i] {
                'D' => 'D',
                _ if room(i) || room(i + 1) || i > 0 && room(i - 1) => '#',
                _ => ' ',
            })
            .collect();
        *rows.last_mut().unwrap() = last.iter().map(|c| if *c == 'D' { '.' } else { *c }).collect();
        rows.push(wall)
    };
    for l in include_str!("../data/interiors.txt").lines() {
        let l = l.trim_end();
        if l.starts_with("# ") || l.starts_with("#'") {
            continue;
        }
        if l.starts_with('[') {
            interiors.push(InteriorDef {
                id: l.trim_matches(|c| c == '[' || c == ']').into(),
                style: String::new(),
                rows: vec![],
                spots: vec![],
                uses: vec![],
            });
        } else if let Some(s) = l.strip_prefix("style=") {
            interiors.last_mut().unwrap().style = s.into();
        } else if let Some(s) = l.strip_prefix("spots ") {
            for p in s.split_whitespace() {
                // symbol is the first char, then '=' then name[:kind]
                let sym = p.chars().next().unwrap();
                let rest = &p[sym.len_utf8() + 1..];
                let (name, kind) = rest.split_once(':').unwrap_or((rest, " "));
                interiors.last_mut().unwrap().spots.push((sym, name.into(), kind.chars().next().unwrap()));
            }
        } else if let Some(s) = l.strip_prefix("use ") {
            for p in s.split_whitespace() {
                let (sym, rest) = p.split_once('=').unwrap();
                let solid = !rest.ends_with('~');
                let (rest, w) = rest
                    .trim_end_matches('~')
                    .split_once('*')
                    .map(|(a, b)| (a, b.parse().unwrap()))
                    .unwrap_or((rest.trim_end_matches('~'), 1));
                let (kind, var) = rest.split_once(':').map(|(a, b)| (a, Some(b.parse().unwrap()))).unwrap_or((rest, None));
                interiors.last_mut().unwrap().uses.push((sym.chars().next().unwrap(), kind.into(), var, w, solid));
            }
        } else if !l.is_empty() {
            interiors.last_mut().unwrap().rows.push(l.into());
        }
    }

    interiors.iter_mut().for_each(|i| front(&mut i.rows));
    Data { items, by_id, crops, fish, recipes, processes, npcs, fests, quests, events, interiors }
}

pub fn parse_look(s: &str) -> Look {
    let mut k = Look::default();
    for p in s.split_whitespace() {
        let (a, v) = p.split_once(':').unwrap_or_else(|| panic!("bad look {p}"));
        match a {
            "skin" => k.skin = hex(v),
            "hair" => k.hair = v.into(),
            "haircol" => k.haircol = hex(v),
            "eye" => k.eye = hex(v),
            "top" => k.top = v.into(),
            "topcol" => k.topcol = hex(v),
            "under" => k.under = hex(v),
            "bottom" => k.bottom = hex(v),
            "acc" => k.acc = v.split(',').map(|x| x.into()).collect(),
            "build" => k.build = v.into(),
            _ => panic!("bad look key {a}"),
        }
    }
    k
}

fn parse_npcs(g: &dyn Fn(&str) -> ItemId) -> Vec<NpcDef> {
    let mut out: Vec<NpcDef> = vec![];
    for l in lines(include_str!("../data/npcs1.txt"))
        .chain(lines(include_str!("../data/npcs2.txt")))
        .chain(lines(include_str!("../data/npcs3.txt")))
    {
        if let Some(id) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            out.push(NpcDef {
                id: id.into(),
                name: String::new(),
                first: String::new(),
                role: String::new(),
                birthday: (0, 1),
                romance: false,
                look: Look::default(),
                winter: None,
                home: String::new(),
                loves: vec![],
                likes: vec![],
                dislikes: vec![],
                hates: vec![],
                sched: vec![],
                lines: vec![],
            });
            continue;
        }
        let n = out.last_mut().expect("npc header first");
        let (k, v) = l.split_once('=').unwrap_or_else(|| panic!("bad npc line {l}"));
        let list = |v: &str| v.split(',').map(g).collect::<Vec<_>>();
        match k {
            "name" => {
                n.name = v.into();
                n.first = if v.starts_with("Brother") { v.into() } else { v.split(' ').next().unwrap().into() };
            }
            "first" => n.first = v.into(),
            "role" => n.role = v.into(),
            "wrap" => {
                let mut w = Warm::default();
                for p in v.split_whitespace() {
                    let (a, v) = p.split_once(':').unwrap_or_else(|| panic!("bad wrap {p}"));
                    match a {
                        "cut" => w.cut = v.into(),
                        "coat" => w.coat = hex(v),
                        "trim" => w.trim = hex(v),
                        "wool" => w.wool = hex(v),
                        "hat" => w.hat = v.into(),
                        _ => panic!("bad wrap key {a}"),
                    }
                }
                n.winter = Some(w)
            }
            "birthday" => {
                let (s, d) = v.split_once(' ').unwrap();
                n.birthday = (season_ix(s), num(d));
            }
            "romance" => n.romance = v == "yes",
            "look" => n.look = parse_look(v),
            "home" => n.home = v.into(),
            "loves" => n.loves = list(v),
            "likes" => n.likes = list(v),
            "dislikes" => n.dislikes = list(v),
            "hates" => n.hates = list(v),
            _ if k.starts_with("sched ") => {
                let e = v
                    .split('|')
                    .map(|p| {
                        let (t, s) = p.trim().split_once(' ').unwrap_or_else(|| panic!("bad sched {p}"));
                        (hhmm(t), s.trim().to_string())
                    })
                    .collect();
                n.sched.push((k[6..].into(), e));
            }
            _ => n.lines.push((k.into(), v.into())),
        }
    }
    out
}
