//! Writes docs/ALMANAC.md and the README's pictures from the game itself, so neither can drift.
use crate::*;
use sim::data::*;
use std::fmt::Write;

fn seasons(s: &[bool; 4]) -> String {
    if s.iter().all(|x| *x) {
        "All".into()
    } else {
        (0..4).filter(|i| s[*i]).map(|i| SEASONS[i]).collect::<Vec<_>>().join(", ")
    }
}
fn names(v: &[ItemId]) -> String {
    v.iter().map(|i| i.def().name.clone()).collect::<Vec<_>>().join(", ")
}
fn hour(h: u32) -> String {
    let k = h % 24;
    format!("{} {}", if k % 12 == 0 { 12 } else { k % 12 }, if k < 12 { "am" } else { "pm" })
}
fn table(o: &mut String, head: &str, rows: impl Iterator<Item = String>) {
    let n = head.matches('|').count() + 1;
    let _ = writeln!(o, "| {head} |\n|{}", "---|".repeat(n));
    for r in rows {
        let _ = writeln!(o, "| {r} |");
    }
    o.push('\n');
}

pub fn text() -> String {
    let d = &*DATA;
    let mut o = String::from("# Almanac\n\nEverything that grows, swims, walks or can be made in Wickmere. **Spoilers throughout.**\n\nThis file is written by `cargo run --release -p harness -- docs` from the game's own data; a test fails if it falls behind. Edit `crates/sim/data`, not this.\n\n");
    let _ = writeln!(o, "Contents: [Villagers](#villagers) · [Festivals](#festivals) · [Quests](#quests) · [Crops](#crops) · [Fish](#fish) · [Animals](#animals) · [Monsters](#monsters) · [Crafting](#crafting) · [Cooking](#cooking) · [Machines](#machines) · [Perks](#perks) · [Town ranks](#town-ranks) · [Upgrades and building](#upgrades-and-building)\n");
    let _ = writeln!(o, "## Villagers\n\n{} people. ♥ marks those who can be courted.\n", d.npcs.len());
    table(
        &mut o,
        "Name | What they do | Birthday | Loves | Can't stand",
        d.npcs.iter().map(|n| {
            format!(
                "{}{} | {} | {} {} | {} | {}",
                n.name,
                if n.romance { " ♥" } else { "" },
                n.role,
                SEASONS[n.birthday.0],
                n.birthday.1,
                names(&n.loves),
                names(&n.hates)
            )
        }),
    );
    o.push_str("## Festivals\n\n");
    table(
        &mut o,
        "Festival | When | Hours | Host | Where",
        d.fests.iter().map(|f| {
            format!(
                "{} | {} {} | {} to {} | {} | {}",
                f.name,
                SEASONS[f.season],
                f.day,
                hour(f.from / 60),
                hour(f.to / 60),
                d.npcs[f.host].first,
                sim::map::MapId::from_key(&f.map).map_or(f.map.as_str(), |m| m.title())
            )
        }),
    );
    o.push_str("## Quests\n\n");
    table(
        &mut o,
        "Quest | | What to do",
        d.quests.iter().map(|q| {
            format!(
                "{} | {} | {}",
                q.title,
                if q.story {
                    "Story"
                } else if q.id.starts_with("work_") {
                    "Village"
                } else {
                    "Starter"
                },
                q.desc
            )
        }),
    );
    let _ = writeln!(o, "## Crops\n\n{} kinds.\n", d.crops.len());
    table(
        &mut o,
        "Crop | Season | Days | Then every | Seed | Sells for",
        d.crops.iter().map(|c| {
            format!(
                "{} | {} | {} | {} | {}g | {}g",
                c.item.def().name,
                seasons(&c.seasons),
                c.days(),
                if c.regrow > 0 { format!("{} days", c.regrow) } else { "–".into() },
                c.seed_price,
                c.item.def().price
            )
        }),
    );
    let _ = writeln!(o, "## Fish\n\n{} kinds.\n", d.fish.len());
    table(
        &mut o,
        "Fish | Where | Season | Hours | Weather | Difficulty | Sells for",
        d.fish.iter().map(|f| {
            format!(
                "{} | {} | {} | {} | {} | {} | {}g",
                f.item.def().name,
                f.places.join(", "),
                seasons(&f.seasons),
                if f.hours == (6, 26) { "Any".into() } else { format!("{} to {}", hour(f.hours.0), hour(f.hours.1)) },
                f.weather,
                f.difficulty,
                f.item.def().price
            )
        }),
    );
    o.push_str("## Animals\n\n");
    table(
        &mut o,
        "Animal | Lives in | Price | Grown after | Gives | Coats",
        sim::farm::ANIMALS.iter().map(|a| {
            format!(
                "{} | {} | {}g | {} days | {} every {} | {}",
                a.name,
                if a.barn { "Barn" } else { "Coop" },
                a.price,
                a.grown,
                it(a.product).def().name,
                if a.every == 1 { "day".into() } else { format!("{} days", a.every) },
                a.coats.len()
            )
        }),
    );
    o.push_str("## Monsters\n\n");
    let place = ["Floors 1–20", "Floors 21–40", "Floors 41–60", "Floors 61–80", "Floors 81–99"];
    table(
        &mut o,
        "Monster | Found | Health | Damage | Drops",
        sim::mine::MONSTERS.iter().map(|m| {
            format!(
                "{} | {} | {} | {} | {}",
                m.name,
                place.get(m.biome as usize).unwrap_or(&"Floor 100"),
                m.hp,
                m.dmg,
                it(m.loot).def().name
            )
        }),
    );
    let made = |cook: bool| {
        d.recipes.iter().filter(move |r| r.cooking == cook).map(|r| {
            format!(
                "{}{} | {} | {}",
                r.out.def().name,
                if r.n > 1 { format!(" ×{}", r.n) } else { String::new() },
                r.needs
                    .iter()
                    .map(|i| match i {
                        Ingr::Item(i, n) => format!("{} {}", n, i.def().name),
                        Ingr::AnyFish(n) => format!("{n} any fish"),
                        Ingr::AnyFruit(n) => format!("{n} any fruit"),
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
                match r.unlock {
                    Unlock::Start => "From the start".into(),
                    Unlock::Skill(s, l) => format!("{} {l}", SKILLS[s]),
                    Unlock::Heart(n, h) => format!("{} at {h} hearts", d.npcs[n].first),
                    Unlock::Rank(r) => format!("Town rank {r}"),
                }
            )
        })
    };
    o.push_str("## Crafting\n\n");
    table(&mut o, "Makes | From | Learned", made(false));
    o.push_str("## Cooking\n\n");
    table(&mut o, "Dish | From | Learned", made(true));
    o.push_str("## Machines\n\n");
    table(
        &mut o,
        "Machine | In | Out | Takes",
        d.processes.iter().map(|p| {
            format!(
                "{} | {} {}{} | {}{} | {:.1} h",
                p.machine.def().name,
                p.input_n,
                p.input.def().name,
                p.fuel.map_or(String::new(), |f| format!(" + {} {}", f.1, f.0.def().name)),
                p.out.def().name,
                if p.n > 1 { format!(" ×{}", p.n) } else { String::new() },
                p.minutes / 60.0
            )
        }),
    );
    o.push_str("## Perks\n\nBought with Essence at the Whisperwood shrine.\n\n");
    table(
        &mut o,
        "Perk | Skill | Cost | What it does",
        sim::town::PERKS.iter().map(|p| format!("{} | {} {} | {} | {}", p.name, SKILLS[p.skill], p.level, p.cost, p.desc)),
    );
    o.push_str("## Town ranks\n\n");
    table(
        &mut o,
        "Rank | Name | Renown | What changes",
        sim::world::RANKS.iter().enumerate().map(|(i, r)| format!("{} | {} | {} | {}", i + 1, r.0, r.1, r.2)),
    );
    o.push_str("## Upgrades and building\n\nEmeric reworks any tool, one step at a time:\n\n");
    table(
        &mut o,
        "Tier | Bars | Gold",
        sim::town::UPGRADES.iter().enumerate().map(|(i, u)| format!("{} | {} {} | {}g", i + 1, u.1, it(u.0).def().name, u.2)),
    );
    o.push_str("Mending what the storms left, on the farm in any order and in the village one job at a time:\n\n");
    table(
        &mut o,
        "Job | Where | Gold | Materials | Takes | Town rank",
        sim::works::FARM.iter().chain(&sim::works::SITES).map(|s| {
            format!(
                "{} | {} | {}g | {} | {} days | {}",
                s.title,
                if s.map == MapId::Farm { "Farm" } else { "Village" },
                s.gold,
                s.needs.iter().map(|m| format!("{} {}", m.1, it(m.0).def().name)).collect::<Vec<_>>().join(", "),
                s.days,
                s.rank
            )
        }),
    );
    o.push_str("Once they stand, Bram makes them bigger:\n\n");
    let mut w = World::new(1, "", "", Avatar::default());
    w.renown = 9999;
    let mut rows = vec![];
    for what in ["coop", "barn", "farmhouse"] {
        for l in 0..3u8 {
            match what {
                "coop" => w.coop = l,
                "barn" => w.barn = l,
                _ => w.p.house = l,
            }
            if let Some((g, m, days)) = sim::town::build_cost(&w, what) {
                rows.push(format!(
                    "{} {} | {}g | {} | {} days",
                    what[..1].to_uppercase() + &what[1..],
                    l + if what == "farmhouse" { 2 } else { 1 },
                    g,
                    m.iter().map(|m| format!("{} {}", m.1, it(m.0).def().name)).collect::<Vec<_>>().join(", "),
                    days
                ))
            }
        }
    }
    table(&mut o, "Building and level | Gold | Materials | Takes", rows.into_iter());
    o
}
pub fn path() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/ALMANAC.md")
}

/// Scenes the README and docs show.
pub const PICTURES: &[&str] = &[
    "title",
    "title_create",
    "sample_spring",
    "sample_summer",
    "sample_fall",
    "sample_winter",
    "farm_orchard",
    "farm_pasture",
    "farmhouse",
    "town_square",
    "town_quay",
    "town_headland",
    "tearoom",
    "school",
    "ruin_tearoom",
    "farm_ruins",
    "raise_bakery",
    "town_bakery",
    "town_bandstand",
    "ui_works",
    "town_market",
    "town_lantern",
    "town_night",
    "forest_pond",
    "town_river_dusk",
    "dusk_summer",
    "dusk_winter",
    "cut_flood",
    "inn",
    "inn_friday",
    "ui_notices",
    "forest_hut",
    "beach",
    "mountain",
    "mine_1",
    "mine_3",
    "mine_4",
    "mine_5",
    "fishing",
    "talk",
    "festival",
    "festival_lights",
    "controls_keys",
    "controls_xbox",
    "menu_bag",
    "menu_people",
    "menu_skills",
    "map_town",
    "ui_shop",
    "deck_play",
];
pub fn write() -> std::io::Result<()> {
    std::fs::write(path(), text())?;
    let dir = path().parent().unwrap().join("img");
    std::fs::create_dir_all(&dir)?;
    each(&|n| PICTURES.contains(&n), |n, f| f().picture().save_png(&dir.join(format!("{n}.png")), 1).unwrap());
    // what menus and docks show
    let m = art::bust::portrait(&DATA.npcs[0].look, "happy", 1).crop(14, 4, 64, 64);
    m.save_png(&dir.join("icon.png"), 4)?;
    // the cast
    let n = DATA.npcs.len() as i32;
    let (c, s) = (9, 192);
    let mut im = Img::new(c * (s + 6) + 6, (n + c - 1) / c * (s + 6) + 6);
    im.px.fill(0xff2a2622);
    for (i, p) in DATA.npcs.iter().enumerate() {
        let i = i as i32;
        let (x, y) = (6 + i % c * (s + 6), 6 + i / c * (s + 6));
        im.rect(x, y, s, s, [0xff8f9c86, 0xffb8a27c, 0xff8c949c, 0xffb0917f][(i % 4) as usize]);
        let q = art::bust::portrait(&p.look, if i % 3 == 1 { "happy" } else { "" }, 2);
        lay(&mut im, &q, x, y, 1)
    }
    im.save_png(&dir.join("cast.png"), 1)?;
    // the cupboard
    let v: Vec<_> = DATA.items.iter().collect();
    let c = 32;
    let s = 38;
    let mut im = Img::new(c * s, (v.len() as i32 + c - 1) / c * s);
    im.px.fill(0xff2a2622);
    for (i, d) in v.iter().enumerate() {
        let q = art::items::icon(it(&d.id));
        let (x, y) = (i as i32 % c * s, i as i32 / c * s);
        lay(&mut im, &q, x + (s - q.w * 2) / 2, y + (s - q.h * 2) / 2, 2)
    }
    im.save_png(&dir.join("items.png"), 1)
}
fn lay(im: &mut Img, q: &Img, x: i32, y: i32, k: i32) {
    for v in 0..q.h * k {
        for u in 0..q.w * k {
            let c = q.get(u / k, v / k);
            let a = (c >> 24) as f32 / 255.0;
            if a > 0.0 {
                let b = im.get(x + u, y + v);
                im.set(x + u, y + v, art::canvas::mix(b, c | 0xff000000, a))
            }
        }
    }
}
