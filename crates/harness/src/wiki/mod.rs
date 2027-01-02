//! Writes `docs/wiki` from the game's own data, so that it can't drift. The words the data doesn't have are in `words`.
//! `pages` stops with a message if anything in the game has nothing written about it, or if an item can't be come by.
use crate::*;
use sim::data::*;
use sim::map::MapId;
use std::fmt::Write;
use std::sync::LazyLock;

mod farm;
mod items;
mod people;
mod pictures;
mod story;
mod village;
mod words;
pub use pictures::write;

/// Every page: (path under docs/wiki, text).
pub type Pages = Vec<(String, String)>;

/// The pages in the order they are listed: (file, title, what's on it).
const CONTENTS: [(&str, &[(&str, &str, &str)]); 5] = [
    (
        "Beginning",
        &[
            ("start", "Getting started", "The first week, the day, and staying on your feet"),
            ("calendar", "Calendar", "Four seasons of festivals and birthdays"),
            ("skills", "Skills, perks and magic", "Nine skills, 27 perks and four spells"),
            ("tools", "Tools and upgrades", "What each metal does, and what it costs"),
        ],
    ),
    (
        "Living off the land",
        &[
            ("crops", "Crops", "Seeds, seasons, soil and sprinklers"),
            ("trees", "Trees and foraging", "Orchards, timber, and what grows wild"),
            ("animals", "Animals", "Coop, barn, and what they give"),
            ("fish", "Fish", "Where, when and how hard"),
            ("insects", "Insects", "Odile's net, and who lives where"),
            ("mine", "The mine", "A hundred floors, sixteen monsters, and the things left behind"),
            ("house", "Your house", "Furniture, paint and paper, and the cellar"),
            ("plots", "Farm buildings", "A greenhouse, a storehouse, a workshed and a fish pond, wherever you like"),
            ("vineyard", "The vineyard", "Ladder Hill: eleven rows, a year's work, and wine"),
            ("crafting", "Crafting and machines", "Everything made at a bench or in a barrel"),
            ("cooking", "Cooking", "Every dish and what it does for you"),
            ("items", "All items", "Where each thing comes from and what it's for"),
        ],
    ),
    (
        "The town",
        &[
            ("villagers", "Villagers", "Everybody, with a page each"),
            ("friendship", "Friendship and marriage", "Hearts, gifts and moth pendants"),
            ("places", "Places", "Every map and every building"),
            ("shops", "Shops", "Who sells what, and when they're in"),
            ("rebuilding", "Rebuilding", "Town ranks, repairs and new buildings"),
            ("museum", "The museum", "Five rooms, every set in them, and what Juniper gives you"),
            ("inn", "Evenings at the inn", "Supper, Fridays and standing a round"),
            ("company", "Supper, lamps and lessons", "Guests, a turn at the gate, Silas's round and the school"),
        ],
    ),
    (
        "What there is to do",
        &[
            ("festivals", "Festivals", "Eight a year"),
            ("quests", "Quests", "The story, the first steps and the repairs"),
            ("notices", "Notices", "Small jobs for the neighbours"),
        ],
    ),
    (
        "The story",
        &[
            ("story", "Story and scenes", "Four flames, ten years, and every scene"),
            ("threads", "Story map", "What leads to what, who is in it, and where"),
        ],
    ),
];

// ---- pieces ----

const MOTTO: &str = "This wiki gives everything away.";

fn page(file: &str, title: &str, body: String) -> (String, String) {
    let nav = "[Wiki home](@/README.md) · [Villagers](@/villagers.md) · [Items](@/items.md) · [Calendar](@/calendar.md) · [Story](@/story.md)";
    let text = format!("# {title}\n\n{nav}\n\n{}\n", body.trim());
    // `@/` stands for the wiki's own folder, wherever the page is
    let up = "../".repeat(file.matches('/').count());
    (format!("{file}.md"), text.replace("@/", &up))
}
fn table(o: &mut String, head: &str, rows: impl IntoIterator<Item = String>) {
    let n = head.matches('|').count() + 1;
    let _ = writeln!(o, "| {head} |\n|{}", "---|".repeat(n));
    for r in rows {
        let _ = writeln!(o, "| {r} |");
    }
    o.push('\n');
}
fn seasons(s: &[bool; 4]) -> String {
    if s.iter().all(|x| *x) {
        "All year".into()
    } else {
        (0..4).filter(|i| s[*i]).map(|i| SEASONS[i]).collect::<Vec<_>>().join(", ")
    }
}
fn hour(h: u32) -> String {
    clock(h * 60)
}
/// `7 am`, `10:30 am`.
fn clock(m: u32) -> String {
    let (h, m) = (m / 60 % 24, m % 60);
    let (a, half) = (if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "am" } else { "pm" });
    if m == 0 {
        format!("{a} {half}")
    } else {
        format!("{a}:{m:02} {half}")
    }
}
/// A day of the game, counted from nought, as a date.
fn date(day: u32) -> String {
    format!("{} {}, year {}", SEASONS[(day % 112 / 28) as usize], day % 28 + 1, day / 112 + 1)
}
fn img(path: &str, alt: &str, width: i32) -> String {
    format!("<img src=\"@/img/{path}.png\" alt=\"{alt}\" width=\"{width}\">")
}
fn item(i: ItemId) -> String {
    format!("[{}](@/items.md#{})", i.def().name, i.key())
}
/// With its picture.
fn pic(i: ItemId) -> String {
    format!("{}&nbsp;{}", icon(i), item(i))
}
fn icon(i: ItemId) -> String {
    img(&format!("items/{}", i.key()), "", 24)
}
fn some(i: ItemId, n: u32) -> String {
    if n == 1 {
        pic(i)
    } else {
        format!("{} ×{n}", pic(i))
    }
}
fn list<T>(v: impl IntoIterator<Item = T>, f: impl Fn(T) -> String) -> String {
    v.into_iter().map(f).collect::<Vec<_>>().join(", ")
}
fn needs(v: &[(&str, u32)]) -> String {
    list(v, |(k, n)| some(it(k), *n))
}
fn gold(n: impl std::fmt::Display) -> String {
    format!("{n}g")
}
/// Gold and goods, as quests and notices write them.
fn reward<'a>(v: impl IntoIterator<Item = (&'a str, u32)>) -> String {
    list(v, |(k, n)| if k == "g" { gold(n) } else { some(it(k), n) })
}
fn quest_reward(q: &QuestDef) -> Vec<(&str, u32)> {
    q.reward.split(',').map(|p| p.split_once(':').unwrap()).map(|(k, n)| (k, n.parse().unwrap())).collect()
}
fn who(i: usize) -> String {
    format!("[{}](@/villagers/{}.md)", DATA.npcs[i].first, DATA.npcs[i].id)
}
fn place(m: MapId) -> String {
    format!("[{}](@/places.md#{})", m.title(), m.key())
}
fn map(key: &str) -> MapId {
    MapId::from_key(key).unwrap_or_else(|| panic!("wiki: no map {key}"))
}
/// The same with `in`, `on` or `at` before it.
fn whereabouts(m: MapId) -> String {
    let (at, name) = (m.whereabouts(), m.title());
    let name = if at.contains(name) { name.to_string() } else { name.replace("The ", "the ") };
    assert!(at.contains(&name), "wiki: {at} doesn't name {name}");
    at.replace(&name, &format!("[{name}](@/places.md#{})", m.key()))
}
/// `town.bench2` as a place to look for somebody.
fn spot(s: &str) -> String {
    let (m, at) = s.split_once('.').unwrap();
    if m == "void" {
        return "away on the road".into();
    }
    let at = match at {
        _ if at.starts_with("bed_") || at.starts_with("room_") => "in bed".into(),
        "lane" => "back lane".into(),
        "lantern" => "Long Lantern".into(),
        "mine_gate" => "mine gate".into(),
        "sand" => "on the sand".into(),
        "deadlamp" => "by the graveyard gate".into(),
        "chest" => "the sea chest".into(),
        "gate" | "gate2" => "graveyard gate".into(),
        "pond" => "by the pond".into(),
        "work" => "at work".into(),
        "table2b" => "table".into(),
        _ => at.trim_end_matches(|c: char| c.is_ascii_digit()).replace('_', " "),
    };
    format!("{}, {at}", place(map(m)))
}
fn unlock(u: &Unlock) -> String {
    match u {
        Unlock::Start => "From the start".into(),
        Unlock::Skill(s, l) => format!("[{}](@/skills.md) {l}", SKILLS[*s]),
        Unlock::Heart(n, h) => format!("From {}, at {h} hearts", who(*n)),
        Unlock::Gift(n, i) => format!("From {}, for {}", who(*n), item(*i)),
        Unlock::Card(s, p) => format!("A card from {}, {p}g", sim::town::shop_name(s)),
        Unlock::Rank(r) => format!("[Town rank](@/rebuilding.md) {r}"),
    }
}
fn made_from(r: &Recipe) -> String {
    list(&r.needs, |i| match i {
        Ingr::Item(i, n) => some(*i, *n),
        Ingr::AnyFish(n) => format!("any [fish](@/fish.md) ×{n}"),
        Ingr::AnyFruit(n) => format!("any fruit ×{n}"),
    })
}
fn plural(n: usize, s: &str) -> String {
    format!("{n} {s}{}", if n == 1 { "" } else { "s" })
}

fn home() -> String {
    let d = &*DATA;
    let mut o = format!(
        "# The Wickmere wiki\n\nEverything in *Lanterns of Wickmere*: {} neighbours, {} crops, {} fish, {} items, {} recipes, {} notices and {} scenes.\n\n> **Spoilers.** {MOTTO} If you haven't lit the Long Lantern yet, [Getting started](@/start.md) and [Crops](@/crops.md) are safe.\n\n![The town square](../img/town_square.png)\n\n",
        d.npcs.len(),
        d.crops.len(),
        d.fish.len(),
        d.items.len(),
        d.recipes.len(),
        sim::errand::ERRANDS.len(),
        d.events.len()
    );
    for (head, pages) in CONTENTS {
        let _ = writeln!(o, "## {head}\n");
        table(&mut o, "Page | What's on it", pages.iter().map(|(f, t, about)| format!("[{t}](@/{f}.md) | {about}")));
    }
    o.push_str("## Everybody\n\n");
    let faces: Vec<String> = (0..d.npcs.len())
        .map(|i| format!("[{}](@/villagers/{}.md)", img(&format!("people/{}", d.npcs[i].id), &d.npcs[i].first, 72), d.npcs[i].id))
        .collect();
    let _ = writeln!(o, "{}\n", faces.join(" "));
    o.push_str("---\n\nWritten by `cargo run --release -p harness -- docs` from the game's own data. A test fails if it falls behind, if a link leads nowhere, or if something in the game isn't described. Change `crates/sim/data` or `crates/harness/src/wiki`, not these pages.\n");
    o.replace("@/", "")
}

/// Every page of the wiki, by its file name.
pub fn pages() -> Pages {
    let mut v = vec![("README.md".to_string(), home())];
    for (f, title, _) in CONTENTS.iter().flat_map(|c| c.1) {
        let body = match *f {
            "start" => village::start(),
            "calendar" => village::calendar(),
            "skills" => village::skills(),
            "tools" => village::tools(),
            "crops" => farm::crops(),
            "trees" => farm::trees(),
            "animals" => farm::animals(),
            "fish" => farm::fish(),
            "mine" => farm::mine(),
            "house" => farm::house(),
            "plots" => farm::plots(),
            "vineyard" => farm::vineyard(),
            "crafting" => items::crafting(),
            "cooking" => items::cooking(),
            "items" => items::all(),
            "villagers" => people::everybody(),
            "friendship" => people::friendship(),
            "places" => village::places(),
            "shops" => village::shops(),
            "rebuilding" => village::rebuilding(),
            "museum" => village::museum(),
            "insects" => village::insects(),
            "inn" => village::inn(),
            "company" => village::company(),
            "festivals" => village::festivals(),
            "quests" => story::quests(),
            "notices" => story::notices(),
            "story" => story::story(),
            "threads" => story::threads(),
            x => panic!("wiki: {x} is listed but not written"),
        };
        v.push(page(f, title, body))
    }
    for i in 0..DATA.npcs.len() {
        v.push(page(&format!("villagers/{}", DATA.npcs[i].id), &DATA.npcs[i].name, people::person(i)))
    }
    v
}
pub fn dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/wiki")
}

/// Pages on disk that differ from what the game says, and links that lead nowhere.
pub fn faults() -> Vec<String> {
    let all = pages();
    let read = |f: &str| std::fs::read_to_string(dir().join(f)).unwrap_or_default().replace("\r\n", "\n");
    let mut bad: Vec<String> = all.iter().filter(|(f, t)| read(f) != *t).map(|(f, _)| format!("{f} is out of date")).collect();
    let anchors: std::collections::HashMap<&str, Vec<String>> = all.iter().map(|(f, t)| (f.as_str(), marks(t))).collect();
    for (f, t) in &all {
        let folder = f.rsplit_once('/').map_or("", |p| p.0);
        let mut links: Vec<&str> = t.split("](").skip(1).filter_map(|s| s.split(')').next()).collect();
        links.extend(t.split("src=\"").skip(1).filter_map(|s| s.split('"').next()));
        for l in links {
            let (to, mark) = l.split_once('#').unwrap_or((l, ""));
            let path = match to.strip_prefix("../") {
                Some(rest) if !folder.is_empty() => rest.to_string(),
                _ if to.is_empty() => f.clone(),
                _ if folder.is_empty() => to.to_string(),
                _ => format!("{folder}/{to}"),
            };
            if !dir().join(&path).exists() {
                bad.push(format!("{f}: nothing at {l}"))
            } else if !mark.is_empty() && anchors.get(path.as_str()).is_some_and(|a| !a.iter().any(|m| m == mark)) {
                bad.push(format!("{f}: no such place as {l}"))
            }
        }
    }
    bad.sort();
    bad.dedup();
    bad
}
/// What can be linked to on a page: its headings, the way GitHub names them, and its own marks.
fn marks(t: &str) -> Vec<String> {
    let heads = t.lines().filter(|l| l.starts_with('#')).map(|l| {
        l.trim_start_matches('#')
            .trim()
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || " -_".contains(*c))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect()
    });
    heads.chain(t.split("<a id=\"").skip(1).filter_map(|s| s.split('"').next()).map(str::to_string)).collect()
}
