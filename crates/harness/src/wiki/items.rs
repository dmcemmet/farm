//! Every item: where it comes from and what it's for. Also the workbench and the kitchen.
use super::*;
use sim::farm::*;
use sim::loot::*;
use sim::player::*;
use sim::town::*;

pub(super) fn crafting() -> String {
    let mut o = String::from("Open your bag anywhere to make things. You need the materials on you.\n\n## At the bench\n\n");
    table(
        &mut o,
        "Makes | From | Learned",
        DATA.recipes
            .iter()
            .filter(|r| !r.cooking && !r.forge)
            .map(|r| format!("{} | {} | {}", some(r.out, r.n), made_from(r), unlock(&r.unlock))),
    );
    o.push_str("## At the anvil\n\nMake an anvil, and set it down on the farm. It's for swords and armour: see [the mine](@/mine.md#armour).\n\n");
    table(
        &mut o,
        "Makes | From | Learned",
        DATA.recipes
            .iter()
            .filter(|r| r.forge)
            .map(|r| format!("{} | {} | {}", some(r.out, r.n), made_from(r), unlock(&r.unlock))),
    );
    o.push_str("## Machines\n\nSet one down on the farm, indoors or out, hold what it takes and use it. Machines keep working while you sleep. An axe or a pickaxe picks them up again.\n\n");
    table(
        &mut o,
        "Machine | Takes | Gives | Time",
        DATA.processes.iter().map(|p| {
            format!(
                "{} | {}{} | {} | {}",
                pic(p.machine),
                some(p.input, p.input_n),
                p.fuel.map_or(String::new(), |f| format!(", {}", some(f.0, f.1))),
                some(p.out, p.n),
                fmt_min(p.minutes)
            )
        }),
    );
    let jam = |k: &str| pic(it(k));
    let _ = writeln!(o, "Some take anything of the right sort, and what comes out is named after it:\n");
    table(
        &mut o,
        "Machine | Takes | Gives | Worth | Time",
        [
            format!("{} | any fruit, vegetable or wild food | {} | twice the price, and 50g | {}", jam("preserves"), jam("jam"), fmt_min(1500.0)),
            format!("{} | any fruit, berries, grapes and melons included | {} | three times the price | {}", jam("keg"), jam("wine"), fmt_min(5400.0)),
            format!("{} | any other crop | {} | two and a quarter times the price | {}", jam("keg"), jam("juice"), fmt_min(3600.0)),
            format!("{} | nothing; flowers within five tiles flavour it | {} | 110g and twice the flower's price | 4 days, not in winter", jam("bee_house"), jam("honey")),
            format!("{} | any crop | two of its seeds | | {}", jam("seed_maker"), fmt_min(20.0)),
            format!("{} | {} of the same fruit off a tree | a sapling | | {}", jam("seed_maker"), sim::farm::SAPLING_FRUIT, fmt_min(1440.0)),
        ],
    );
    o
}

fn good_for(id: &str) -> String {
    list(tonic(id), |(k, n)| format!("{k} +{n}"))
}
pub(super) fn cooking() -> String {
    let mut o = String::from("Cook at the stove in your farmhouse. Better ingredients don't change the dish. Silver, gold and lucent food restores 1.4, 1.8 and 2.6 times as much. Health comes back at 45% of the stamina.\n\nA dish that does something for you lasts seven hours, and a second helping starts it over.\n\n");
    table(
        &mut o,
        "Dish | From | Learned | Stamina | Good for | Sells for",
        DATA.recipes.iter().filter(|r| r.cooking).map(|r| {
            let d = r.out.def();
            format!(
                "{}<br>*{}* | {} | {} | {} | {} | {}",
                some(r.out, r.n),
                d.desc,
                made_from(r),
                unlock(&r.unlock),
                d.energy,
                good_for(&d.id),
                gold(d.price)
            )
        }),
    );
    o.push_str("**Speed** is how fast you walk, **attack** and **defence** are damage dealt and avoided, **luck** helps with ladders and coal, and the others count as extra levels in that skill.\n");
    o
}

/// Where a thing comes from. Everything has to come from somewhere.
fn sources(i: ItemId) -> Vec<String> {
    let (k, d) = (i.key(), i.def());
    let mut v: Vec<String> = vec![];
    let has = |l: &[&str]| l.contains(&k);
    if DATA.crops.iter().any(|c| c.item == i) {
        v.push("[grown](@/crops.md)".into())
    }
    if let Some(f) = DATA.fish.iter().find(|f| f.item == i) {
        v.push(format!("[caught](@/fish.md) in the {}", f.places.join(" or ")))
    }
    for (kind, _) in sim::world::FRUIT_TREES {
        if kind == k {
            v.push(format!("[{kind} trees](@/trees.md)"))
        }
    }
    for (s, f) in FORAGE.iter().enumerate() {
        if has(f) {
            v.push(format!("[wild in {}](@/trees.md)", SEASONS[s]))
        }
    }
    if has(&SHORE) {
        v.push("[the beach](@/trees.md)".into())
    }
    for (s, f) in FEN.iter().enumerate() {
        if has(f) {
            v.push(format!("[Reedmere](@/places.md#fen) in {}", SEASONS[s]))
        }
    }
    for (w, f) in ["the sea", "rivers and lakes"].iter().zip(&DIVES) {
        if has(f) {
            v.push(format!("the bottom of {w}"))
        }
    }
    for a in &ANIMALS {
        if a.product == k || a.large == k {
            v.push(format!("[{}](@/animals.md)", if a.name == "Sheep" { "sheep".into() } else { a.name.to_lowercase() + "s" }))
        }
    }
    v.extend(DATA.recipes.iter().filter(|r| r.out == i).map(|r| {
        if r.cooking {
            "[cooked](@/cooking.md)".into()
        } else if r.forge {
            "[forged at an anvil](@/crafting.md)".into()
        } else {
            "[crafted](@/crafting.md)".into()
        }
    }));
    let mut m: Vec<ItemId> = DATA.processes.iter().filter(|p| p.out == i).map(|p| p.machine).collect();
    m.dedup();
    v.extend(m.into_iter().map(item));
    let m: Vec<_> = sim::mine::MONSTERS.iter().filter(|m| m.loot == k).map(|m| m.name).collect();
    if !m.is_empty() {
        v.push(format!("left by {}", m.join(", ")))
    }
    if let Some(r) = sim::mine::RARE.iter().find(|r| r.1 == k) {
        let m: Vec<_> = sim::mine::MONSTERS.iter().filter(|m| m.loot == r.0).map(|m| m.name).collect();
        v.push(format!("once in a long while, left by {}", m.join(", ")))
    }
    if let Some(b) = GEMS.iter().position(|g| has(g)) {
        v.push(format!("[mined](@/mine.md) from floor {}", b * 20 + 1))
    }
    if has(&["copper_ore", "iron_ore", "silver_ore", "gold_ore", "glimmer_ore"]) {
        v.push("[mined](@/mine.md)".into())
    }
    if has(&GEODE) {
        v.push("geodes".into())
    }
    if has(&sim::fishing::SNAGS) {
        v.push("now and then with a fish".into())
    }
    if let Some(b) = sim::loot::BELOW.iter().position(|b| has(b)) {
        v.push(format!("[old packs, urns and boxes](@/mine.md), floors {} to {}", b * 20 + 1, (b * 20 + 20).min(99)))
    } else if d.cat == Cat::Artifact {
        v.push("[digging](@/trees.md)".into())
    }
    if d.cat == Cat::Insect {
        v.push("[a net](@/insects.md)".into())
    }
    if let Some(From::Smith(g, f)) = BLADES.iter().find(|b| b.id == k).map(|b| b.from) {
        v.push(format!("Emeric, {}g, once you've been to floor {f} of [the mine](@/mine.md)", game::ui::commas(g)))
    }
    if BLADES.iter().any(|b| b.id == k && b.from == From::Box) || CHARMS.into_iter().chain(boxed()).any(|c| c.0 == k) {
        v.push("[strongboxes](@/mine.md) in the mine".into())
    }
    if sim::mine::TREASURE.iter().any(|t| t.0 == k) {
        v.push("treasure floors in the mine".into())
    }
    if let Some(o) = OFFERS.iter().find(|o| o.flame == k) {
        v.push(format!(
            "[an offering](@/story.md) of {}",
            list(o.items, |(k, n)| if *n > 1 { format!("{n} {}", item(it(k))) } else { item(it(k)) })
        ))
    }
    v.extend(
        match k {
            "wood" => &["trees, branches and stumps"][..],
            "hardwood" => &["old stumps, with a copper axe"],
            "stone" => &["rocks"],
            "coal" => &["rocks in the mine"],
            "fiber" => &["weeds"],
            "sap" | "acorn" | "pine_cone" => &["felled trees"],
            "clay" => &["tilling and digging"],
            "peat" => &["digging in [Reedmere](@/places.md#fen)"],
            "ice_block" => &["a pickaxe, on the ice of [Reedmere](@/places.md#fen) in winter"],
            "geode" => &["rocks", "digging"],
            "hay" => &["cutting grass (goes to the loft)"],
            "moth_dust" => &["digging"],
            "golden_egg" => &["golden hens"],
            "jam" => &["[a Preserves Crock](@/crafting.md)"],
            "wine" | "juice" => &["[a Keg](@/crafting.md)"],
            "honey" => &["[a Bee House](@/crafting.md)"],
            "odile_letter" => &["Barnaby, on the first day"],
            "turnip_seeds" => &["fifteen on the first day"],
            "rod" => &["Maren, who borrowed it"],
            "net" => &["Nettie, once [you've found the pieces](@/insects.md)"],
            "star_stone" => &["the [Night of Falling Stars](@/calendar.md)"],
            "sword" => &["waiting at the mine gate"],
            "first_light" => &["the end of [the mine](@/mine.md)"],
            "old_silver" => &["Torsten Vey, when Morwen is herself again"],
            "heron_medal" => &["Torsten Vey, when he leaves"],
            "hatpin" => &["the seat behind the wall in [the Mausoleum](@/places.md#listening)"],
            "quiet_bell" => &["the altar in the [temple](@/places.md#temple)"],
            "sluice_wheel" => &["Emeric, for [the Undersluice](@/mine.md)"],
            "chapel_bell" => &["the last room of [the Undersluice](@/mine.md)"],
            _ if sim::farm::plan_for(i).is_some() => &["[Bram's workshop](@/plots.md)"],
            _ if d.cat == Cat::Tool && blade(k).is_none() => &["yours from the first day"],
            _ => &[],
        }
        .iter()
        .map(|s| s.to_string()),
    );
    if let Some(b) = sim::loot::OLD_SEEDS.iter().position(|s| *s == k) {
        v.push(format!("[old packs, urns and boxes](@/crops.md), floors {} to {}", b * 20 + 1, (b * 20 + 20).min(99)))
    }
    if d.cat == Cat::Seed && DATA.crops.iter().any(|c| c.seeds == i) || d.cat == Cat::Sapling {
        v.push(item(it("seed_maker")))
    }
    let mut shops: Vec<String> = village::SALES
        .iter()
        .filter(|s| s.item == i)
        .map(|s| format!("[{}](@/shops.md#{}) {}", map(village::shop(s.shop).1).title(), s.shop, gold(s.price)))
        .collect();
    if MARKET.iter().any(|m| m.0 == k) || k == "moth_pendant" {
        shops.push("[Zephyrine's cart](@/shops.md#market)".into())
    }
    v.extend(shops);
    if let Some(r) = RANK_GIFTS.iter().position(|g| g.0 == k) {
        v.push(format!("[town rank](@/rebuilding.md) {}", r + 1))
    }
    let sets: Vec<_> = sim::museum::SETS.iter().filter(|s| s.reward.0 == k).collect();
    if !sets.is_empty() {
        v.push(format!("[the museum](@/museum.md), for {}", list(sets, |s| s.name.clone())))
    }
    if let Some(w) = sim::museum::WINGS.iter().find(|w| w.2 == k) {
        v.push(format!("[the museum](@/museum.md), for all of {}", w.1))
    }
    let q: Vec<_> = DATA.quests.iter().filter(|q| quest_reward(q).iter().any(|r| r.0 == k)).collect();
    if !q.is_empty() {
        v.push(format!("[quests](@/quests.md): {}", list(q, |q| q.title.clone())))
    }
    let e: Vec<_> = sim::errand::ERRANDS.iter().filter(|e| e.reward.iter().any(|r| r.0 == k)).collect();
    if !e.is_empty() {
        v.push(format!("notices: {}", list(e, |e| format!("[{}](@/notices.md#{})", e.title, e.id))))
    }
    let given = DATA.events.iter().filter(|e| e.script.iter().any(|l| l.split_whitespace().take(2).eq(["give", k])));
    v.extend(given.map(|e| format!("the scene [{}](@/story.md)", story::name(&e.id))));
    assert!(!v.is_empty(), "wiki: {k} can't be come by");
    v
}
/// What a thing is for, besides selling it.
fn uses(i: ItemId) -> Vec<String> {
    let k = i.key();
    let mut v: Vec<String> = vec![];
    let good = good_for(k);
    if !good.is_empty() {
        v.push(good)
    }
    if let Some(c) = sim::data::crop_by_seed(i).map(|c| &DATA.crops[c]) {
        v.push(format!("grows {}", item(c.item)))
    }
    if let Some(f) = k.strip_suffix("_sapling") {
        v.push(format!("grows {}", item(it(f))))
    }
    let makes = list(
        DATA.recipes.iter().filter(|r| r.needs.iter().any(|n| matches!(n, Ingr::Item(x, _) if *x == i))).map(|r| r.out).chain(
            DATA.processes
                .iter()
                .filter(|p| p.input == i || p.fuel.is_some_and(|f| f.0 == i && p.input.key() == "copper_ore"))
                .map(|p| p.out),
        ),
        item,
    );
    if !makes.is_empty() {
        v.push(format!("makes {makes}"))
    }
    let jobs = list(sim::works::all().filter(|s| s.needs.iter().any(|n| n.0 == k)), |s| s.title.to_string());
    if !jobs.is_empty() {
        v.push(format!("[repairs](@/rebuilding.md): {jobs}"))
    }
    if let Some(u) = UPGRADES.iter().find(|u| u.0 == k) {
        v.push(format!("[upgrades](@/tools.md) ({})", u.1))
    }
    if let Some(f) = [20, 40, 60, 80].into_iter().find(|f| sim::mine::seal_cost(*f).unwrap().iter().any(|s| s.0 == k)) {
        v.push(format!("the [seal](@/mine.md) on floor {f}"))
    }
    if OFFERS.iter().any(|o| o.items.iter().any(|n| n.0 == k)) {
        v.push("an [offering](@/story.md) at the shrine".into())
    }
    let e: Vec<_> = sim::errand::ERRANDS
        .iter()
        .filter(|e| e.legs.iter().any(|l| matches!(&l.step, sim::errand::Step::Bring(x, _, _) if *x == i)))
        .collect();
    if !e.is_empty() {
        v.push(format!("notices: {}", list(e, |e| format!("[{}](@/notices.md#{})", e.title, e.id))))
    }
    if sim::museum::place_of(i).is_some() {
        v.push("the [museum](@/museum.md)".into())
    }
    let love = list((0..DATA.npcs.len()).filter(|n| DATA.npcs[*n].loves.contains(&i)), who);
    if !love.is_empty() {
        v.push(format!("loved by {love}"))
    }
    v
}

const SHELVES: [(&str, &[Cat]); 17] = [
    ("Crops", &[Cat::Crop]),
    ("Flowers", &[Cat::Flower]),
    ("Fruit", &[Cat::Fruit]),
    ("Seeds and saplings", &[Cat::Seed, Cat::Sapling]),
    ("Compost", &[Cat::Fertilizer]),
    ("Wild food and beach finds", &[Cat::Forage]),
    ("Fish", &[Cat::Fish]),
    ("Insects", &[Cat::Insect]),
    ("From animals", &[Cat::Animal]),
    ("Artisan goods", &[Cat::Artisan]),
    ("Dishes", &[Cat::Dish]),
    ("Materials", &[Cat::Resource]),
    ("Ore, bars and gems", &[Cat::Ore, Cat::Bar, Cat::Gem, Cat::Mineral]),
    ("Relics", &[Cat::Artifact]),
    ("From monsters", &[Cat::Monster]),
    ("Machines and furniture", &[Cat::Machine, Cat::Decor]),
    ("Tools, weapons and keepsakes", &[Cat::Tool, Cat::Special, Cat::Quest]),
];

pub(super) fn all() -> String {
    let mut o = format!(
        "{} things. Prices are for plain quality; silver, gold and lucent fetch 1.25, 1.5 and 2 times as much.\n\n",
        DATA.items.len()
    );
    let _ = writeln!(
        o,
        "{}\n",
        SHELVES
            .iter()
            .map(|(t, _)| format!("[{t}](#{})", t.to_lowercase().replace(',', "").replace(' ', "-")))
            .collect::<Vec<_>>()
            .join(" · ")
    );
    let mut n = 0;
    for (t, cats) in SHELVES {
        let v: Vec<_> = DATA.items.iter().filter(|i| cats.contains(&i.cat)).collect();
        n += v.len();
        let _ = writeln!(o, "## {t}\n");
        table(
            &mut o,
            "| Item | Sells for | Stamina | Comes from | Good for",
            v.into_iter().map(|d| {
                let i = it(&d.id);
                format!(
                    "{} | <a id=\"{}\"></a>**{}**<br>*{}* | {} | {} | {} | {}",
                    img(&format!("items/{}", d.id), "", 48),
                    d.id,
                    d.name,
                    d.desc,
                    if d.price > 0 && !matches!(d.cat, Cat::Tool | Cat::Quest) { gold(d.price) } else { "–".into() },
                    if d.energy != 0 { format!("{:+}", d.energy) } else { String::new() },
                    sources(i).join("; "),
                    uses(i).join("; ")
                )
            }),
        );
    }
    assert_eq!(n, DATA.items.len(), "wiki: a kind of item is missing from the shelves");
    o
}
