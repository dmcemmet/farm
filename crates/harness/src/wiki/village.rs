//! Getting about, getting on, shops, repairs, festivals and evenings out.
use super::*;
use sim::player::*;
use sim::town::*;
use sim::works;
use sim::world::*;

/// (what the game calls the shop, where it is, who has to be at the counter).
pub(super) const SHOPS: [(&str, &str, &str); 10] = [
    ("store", "store", "mina"),
    ("smith", "smithy", "emeric"),
    ("ranch", "ranch", "hollis"),
    ("inn", "inn", "dot"),
    ("clinic", "clinic", "linnea"),
    ("harbour", "harbour", "ottilie"),
    ("tearoom", "tearoom", "wren"),
    ("bakery", "bakery", "toby"),
    ("carpenter", "carpenter", "bram"),
    ("florist", "florist", "magnus"),
];
pub(super) fn shop(k: &str) -> &'static (&'static str, &'static str, &'static str) {
    SHOPS.iter().find(|s| s.0 == k).unwrap()
}
/// Something for sale, with when and how often it is there.
pub(super) struct Sale {
    pub shop: &'static str,
    pub item: ItemId,
    pub price: i64,
    /// The town rank it first turns up at.
    rank: usize,
    seasons: [bool; 4],
    /// Days of the year it is on the shelf.
    days: usize,
}
/// Every shelf, looked over on every day of a year and at every town rank.
pub(super) static SALES: LazyLock<Vec<Sale>> = LazyLock::new(|| {
    let mut v: Vec<Sale> = vec![];
    let mut w = World::new(1, "", "", Avatar::default());
    w.npcs.iter_mut().for_each(|n| n.points = 1000);
    for (rank, r) in RANKS.iter().enumerate() {
        w.renown = r.1;
        for s in &SHOPS {
            for day in 0..112 {
                w.day = day;
                for (st, price) in w.shop_stock(s.0) {
                    let k = v.iter().position(|x| x.shop == s.0 && x.item == st.id).unwrap_or_else(|| {
                        v.push(Sale { shop: s.0, item: st.id, price, rank: rank + 1, seasons: [false; 4], days: 0 });
                        v.len() - 1
                    });
                    v[k].seasons[day as usize / 28] = true;
                    if rank + 1 == RANKS.len() {
                        v[k].days += 1
                    }
                }
            }
        }
    }
    v
});
/// The price of a pendant, which only turns up at the market.
pub(super) static PENDANT: LazyLock<i64> = LazyLock::new(|| {
    let w = World::new(1, "", "", Avatar::default());
    w.shop_stock("market").into_iter().find(|s| s.0.id.key() == "moth_pendant").unwrap().1
});

pub(super) fn start() -> String {
    let mut w = World::new(1, "", "", Avatar::default());
    let mut sun = |day| {
        w.day = day;
        let (a, b) = w.sun();
        format!("{} to {}", clock((a * 6.0).round() as u32 * 10), clock((b * 6.0).round() as u32 * 10))
    };
    let mut o = format!(
        "![The farm as you find it](../img/farm_ruins.png)\n\nThis page gives nothing away about the story.\n\n## Who you are\n\nBefore you move in you choose a name, age, build, face, hair and clothes. Up and down go from one row to the next, and left and right change it. None of it makes the game easier or harder, and the wardrobe at home changes all of it but the names.\n\n![Choosing what to wear](../img/title_create_clothes.png)\n\n## The first week\n\n1. **Clear a patch and plant.** You have the tools and fifteen turnip seeds. Hoe, plant, water. Turnips take four days.\n2. **Meet people.** The town is east along the road. Everybody you greet counts.\n3. **Ship things.** The box by the farmhouse sells whatever is in it overnight, and every 60g of it also earns the town a point of [renown](@/rebuilding.md), up to 40 a day.\n4. **Pick wild food** on the way about. It sells, it's good to eat, and most people like it.\n5. **Mend the roof** of the farmhouse. It wants no gold, only timber, stone and fiber, and you'll sleep better.\n6. **Read the notice boards.** Neighbours want small things and pay well for them.\n7. **Get the town to rank 2** and the mine can be opened. Fish while you wait: the river in town is a good start.\n\nThe journal keeps track of all of this. The radio by the hearth has four programmes, new every morning: tomorrow's weather, what's on, tips, and letters with a story that goes on from day to day.\n\n![The radio](../img/ui_radio.png)\n\n## A day\n\nThe day runs from 6 am to 2 am and takes fourteen minutes. The clock stops while a menu is open. The game saves when you sleep.\n\n- **Midnight** is late. Go to bed after it and you wake with nine tenths of your strength.\n- **At 2 am**, or if your health runs out, you're carried home. It costs a tenth of your gold, 1000g at most, and you wake a quarter short.\n- The sun is up from {} at midsummer and {} at midwinter.\n\nA week is seven days, a season is 28, and a year is four seasons. Nothing is missed for good: festivals come round again, and people wait.\n\n",
        sun(41),
        sun(97)
    );
    let _ = writeln!(
        o,
        "## Strength\n\nYou start with 100 stamina, 100 health and 4 mana. Tools use stamina only when they do something, and less as you get better with them. Food gives back both; [mana](@/skills.md) comes back overnight.\n\nMore of each can be had for good: {} (+15 health), {} (+15 stamina), {} (+1 mana), and by [mending the farmhouse](@/rebuilding.md).\n\n## Scorching days\n\nA few days in summer are too hot to work in, and the radio says so the evening before. Outdoors on a day like that, tools and fishing take half as much strength again. Indoors, and down in the mine, nothing changes.\n\n## Getting about\n\nJump over fences, crops and low rocks. Wade into any water that is pale; the dark part is too deep. Paths are quicker than grass. You can sit on any chair or bench.\n\nFor keys and buttons see [Controls](@/../CONTROLS.md).\n",
        pic(it("heart_crystal")),
        pic(it("stamina_fruit")),
        pic(it("mana_drop"))
    );
    o.push_str("## Next\n\nYour [first quests](@/quests.md), what [grows this season](@/crops.md), and [who lives here](@/villagers.md), if you don't mind knowing.\n");
    o
}

pub(super) fn calendar() -> String {
    let mut o = String::from("Four seasons of 28 days. Every season starts on a Monday. Zephyrine's cart comes on Saturdays, and the whole town is at the inn on Fridays.\n\n");
    for (s, name) in SEASONS.iter().enumerate() {
        let _ = writeln!(o, "## {name}\n");
        table(
            &mut o,
            &DAYS.join(" | "),
            (0..4).map(|week| {
                (0..7)
                    .map(|d| {
                        let day = week * 7 + d + 1;
                        let mut c = vec![format!("**{day}**")];
                        c.extend(
                            DATA.fests
                                .iter()
                                .filter(|f| f.season == s && f.day == day)
                                .map(|f| format!("[{}](@/festivals.md)", f.name)),
                        );
                        c.extend(
                            DATA.npcs
                                .iter()
                                .enumerate()
                                .filter(|n| n.1.birthday == (s, day))
                                .map(|(i, n)| format!("{} {}", img(&format!("people/{}", n.id), "", 32), who(i))),
                        );
                        c.join("<br>")
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            }),
        );
    }
    o.push_str("Faces are birthdays.\n");
    o
}

pub(super) fn skills() -> String {
    let mut o = String::from("Nine skills, each with ten levels. Doing a thing is how you get better at it.\n\n");
    let how = [
        "Harvesting. Better crops earn more.",
        "Stroking animals and taking what they give.",
        "Landing fish. Hard ones and perfect catches earn more.",
        "Breaking rocks and ore, and smelting.",
        "Beating monsters.",
        "Felling trees and clearing stumps.",
        "Picking wild things and cutting weeds.",
        "Cooking, and emptying kegs, crocks and presses.",
        "Digging up relics, giving to the museum, and searching the mine.",
    ];
    for (s, name) in SKILLS.iter().enumerate() {
        let _ = writeln!(o, "## {name}\n\n{}\n", how[s]);
        let v: Vec<_> = DATA.recipes.iter().filter(|r| matches!(r.unlock, Unlock::Skill(k, _) if k == s)).collect();
        if !v.is_empty() {
            let _ = writeln!(
                o,
                "Teaches: {}.\n",
                list(v, |r| {
                    let Unlock::Skill(_, l) = r.unlock else { unreachable!() };
                    format!("{} ({l})", pic(r.out))
                })
            );
        }
        table(
            &mut o,
            "Perk | Level | Essence | What it does",
            PERKS.iter().filter(|p| p.skill == s).map(|p| format!("**{}** | {} | {} | {}", p.name, p.level, p.cost, p.desc)),
        );
    }
    o.push_str("## Experience\n\n");
    table(
        &mut o,
        &format!("Level | {}", (1..=10).map(|n| n.to_string()).collect::<Vec<_>>().join(" | ")),
        [format!("Points in all | {}", XP_TABLE.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" | "))],
    );
    let _ = writeln!(o, "Every level also makes that skill's tools a little less tiring.\n\n## Essence\n\nEvery 25 points of experience, in anything, leave one Essence behind. Spend it on perks at Vesper's shrine on the farm, once you've met. A {} holds 40.\n", pic(it("heat_scroll")));
    o.push_str("## Magic\n\nSpells use mana, which comes back while you sleep.\n\n");
    let learnt = |s: &str| {
        let e = DATA.events.iter().find(|e| e.script.iter().any(|l| l == &format!("spell {s}")));
        e.map_or("the perk Lampkeeper's Mercy".into(), |e| format!("[{}](@/story.md)", story::name(&e.id)))
    };
    table(
        &mut o,
        "Spell | Mana | What it does | Learned from",
        ["dewfall", "growth", "sunbreath", "mend"].iter().map(|s| {
            let (n, m, d) = spell_info(s);
            format!("**{n}** | {m} | {d} | {}", learnt(s))
        }),
    );
    let _ = writeln!(o, "{} gives back 2 mana, and {} all of it.", pic(it("berry_tea")), pic(it("starlight_jelly")));
    o
}

pub(super) fn tools() -> String {
    let mut o = String::from("The farming tools are yours from the first day. Maren has Odile's fishing rod, and a sword is waiting at the mine gate. Better metal is stronger and quicker, and every third blow at the same tree or rock counts double.\n\nEmeric reworks them one at a time, overnight, and leaves them by your door. While he has one, you do without it.\n\n");
    let w = World::new(1, "", "", Avatar::default());
    let area = |t: u8| {
        let v = charge_area(t, (0, 0), sim::Dir::Right);
        let deep = v.iter().map(|p| p.1).collect::<std::collections::HashSet<_>>().len();
        if deep == 1 {
            plural(v.len(), "tile")
        } else {
            format!("{} by {deep}", v.len() / deep)
        }
    };
    let blows = |t: usize| (14 + AXE[t] - 1) / AXE[t];
    table(
        &mut o,
        "Metal | Costs | Hoe and can reach | Axe: blows to fell a tree | Pickaxe: strength | Sword: damage | From town rank",
        (0..6u8).map(|t| {
            let k = t as usize;
            format!(
                "**{}** | {} | {} | {} | {} | {} | {}",
                sim::farm::TIER_NAMES[k],
                if k == 0 {
                    "–".into()
                } else {
                    format!("{}, {}", some(it(UPGRADES[k - 1].0), UPGRADES[k - 1].1), gold(UPGRADES[k - 1].2))
                },
                area(t),
                blows(k),
                PICK[k],
                w.sword_damage(t),
                match k {
                    4 => "5",
                    5 => "8",
                    _ => "–",
                }
            )
        }),
    );
    o.push_str("Hold the button to charge the hoe or the can up to its reach. Old stumps need a copper axe, and boulders an iron pickaxe. A better rod has a stronger line. There are also [ten weapons to find](@/mine.md) in the mine.\n\n");
    table(
        &mut o,
        "Tool | What it's for",
        DATA.items
            .iter()
            .filter(|i| i.cat == Cat::Tool && sim::loot::blade(&i.id).is_none())
            .map(|i| format!("{} | {}", pic(it(&i.id)), i.desc)),
    );
    o
}

/// The buildings that can be seen from outside.
pub(super) const HOUSES: [&str; 25] = [
    "farmhouse",
    "coop",
    "barn",
    "inn",
    "store",
    "smithy",
    "carpenter",
    "clinic",
    "museum",
    "manor",
    "ranch",
    "beachhut",
    "witchhut",
    "hermitage",
    "tearoom",
    "school",
    "harbour",
    "netloft",
    "gablehouse",
    "lamphouse",
    "bakery",
    "postoffice",
    "florist",
    "tent",
    "listening",
];
/// The scene that shows a place at its best.
pub(super) fn view(key: &str) -> &str {
    match key {
        "farm" => "sample_spring",
        "town" => "town_square",
        "forest" => "forest_pond",
        "cove" => "teeth",
        "wreck" => "aboard",
        "crypt" => "vault",
        "hush" => "hush_court",
        "fen" => "fen_bell",
        "hill" => "hill_lane",
        k => k,
    }
}
pub(super) fn places() -> String {
    let mut o = String::from("![Map of the town](../img/map_town.png)\n\n");
    let all = sim::map::STATIC_MAPS.iter().filter(|m| !matches!(m, MapId::Void | MapId::LostOffice));
    let (out, inside): (Vec<MapId>, Vec<MapId>) = all.copied().partition(|m| m.outdoor());
    for (head, v) in [("Out of doors", out), ("Indoors", inside)] {
        let _ = writeln!(o, "## {head}\n");
        for m in v {
            let k = m.key();
            let _ = writeln!(o, "### <a id=\"{k}\"></a>{}\n\n{}\n", m.title(), words::find(&words::PLACES, k));
            let home = list((0..DATA.npcs.len()).filter(|i| DATA.npcs[*i].home.split('.').next() == Some(k)), who);
            if !home.is_empty() {
                let _ = writeln!(o, "**Lives here:** {home}\n");
            }
            if let Some(s) = SHOPS.iter().find(|s| s.1 == k) {
                let _ = writeln!(o, "**Shop:** [what's for sale](@/shops.md#{})\n", s.0);
            }
            if HOUSES.contains(&k) {
                let _ = writeln!(o, "{}\n", img(&format!("houses/{k}"), &format!("{} from outside", m.title()), 260));
            }
            let _ = writeln!(o, "![{}](../img/{}.png)\n", m.title(), view(k));
        }
    }
    let _ = writeln!(
        o,
        "### <a id=\"mine\"></a>{}\n\nUnder the ridge. It has [a page of its own](@/mine.md).\n\n### <a id=\"temple\"></a>The temple\n\n{}\n\n![The temple](../img/temple.png)\n\n### <a id=\"void\"></a>{}\n\n{}\n",
        MapId::Mine.title(),
        words::find(&words::PLACES, "temple"),
        MapId::Void.title(),
        words::find(&words::PLACES, "void")
    );
    o
}

/// When the keeper is behind the counter on an ordinary day.
fn hours(npc: &str, map: &str) -> String {
    let n = &DATA.npcs[npc_ix(npc).unwrap()];
    let key = if npc == "toby" { "bakery" } else { "default" };
    let v = &n.sched.iter().find(|s| s.0 == key).unwrap().1;
    let mut spans: Vec<(u32, u32)> = vec![];
    for (k, (t, s)) in v.iter().enumerate() {
        let end = v.get(k + 1).map_or(1560, |x| x.0);
        if s.starts_with(&format!("{map}.")) && !s.contains(".bed_") {
            match spans.last_mut() {
                Some(l) if l.1 == *t => l.1 = end,
                _ => spans.push((*t, end)),
            }
        }
    }
    assert!(!spans.is_empty(), "wiki: {npc} is never in the shop");
    spans.iter().map(|(a, b)| format!("{} to {}", clock(*a), clock(*b))).collect::<Vec<_>>().join(" and ")
}
pub(super) fn shops() -> String {
    let mut o = String::from("A shop is open while its keeper is in it. The hours below are for an ordinary day; days off are on each keeper's own page. You can sell anything, any time, by putting it in the box by the farmhouse.\n\n![At the general store](../img/ui_shop.png)\n\n");
    for (k, m, npc) in SHOPS {
        let _ = writeln!(
            o,
            "## <a id=\"{k}\"></a>{}\n\nAsk for {}, usually in from {}.\n",
            map(m).title(),
            who(npc_ix(npc).unwrap()),
            hours(npc, m)
        );
        if let Some(s) = works::SITES.iter().find(|s| s.shut == Some(map(m))) {
            let _ = writeln!(o, "Opens once [{}](@/rebuilding.md) is finished.\n", s.title);
        }
        match k {
            "carpenter" => {
                o.push_str("Bram sells nothing over the counter. He [makes your buildings bigger](@/rebuilding.md).\n\n");
                continue;
            }
            "smith" => o.push_str("Emeric also opens geodes for 25g and [reworks tools](@/tools.md).\n\n"),
            "ranch" => o.push_str("Hollis also sells [animals](@/animals.md).\n\n"),
            "inn" => {
                o.push_str("One dish of the day changes every morning. In the evenings there's [more going on](@/inn.md).\n\n")
            }
            _ => {}
        }
        let mut v: Vec<&Sale> = SALES.iter().filter(|s| s.shop == k).collect();
        v.sort_by_key(|s| (s.days < 20, s.rank));
        table(
            &mut o,
            "For sale | Price | When",
            v.into_iter().map(|s| {
                let full = 28 * s.seasons.iter().filter(|x| **x).count();
                let mut t = if s.days == full { seasons(&s.seasons) } else { "Some days".into() };
                if s.days < full && s.seasons.iter().any(|x| !x) {
                    let _ = write!(t, " in {}", seasons(&s.seasons));
                }
                if s.rank > 1 {
                    let _ = write!(t, ", from town rank {}", s.rank);
                }
                if s.item.key() == "bouquet" {
                    t = "Once a single neighbour is at six hearts".into()
                }
                format!("{} | {} | {t}", pic(s.item), gold(s.price))
            }),
        );
    }
    let _ = writeln!(
        o,
        "## <a id=\"market\"></a>Zephyrine's cart\n\n![The Saturday market](../img/town_market.png)\n\nIn the market, on Saturdays until 7 pm. {} always has a {} for {}g, and four other things, or seven from town rank 3, out of these:\n",
        who(npc_ix("zephyrine").unwrap()),
        pic(it("moth_pendant")),
        *PENDANT
    );
    table(&mut o, "Perhaps | Price", MARKET.iter().map(|(k, p)| format!("{} | {}", pic(it(k)), gold(p))));
    o
}

pub(super) fn rebuilding() -> String {
    let mut o = String::from("## Town ranks\n\nRenown is how the town is doing. When it passes one of these marks the town goes up a rank, and there's something for you in the chest by the board in the square.\n\n");
    table(
        &mut o,
        "Rank | Name | Renown | What changes | In the chest",
        RANKS.iter().enumerate().map(|(i, r)| {
            format!(
                "{} | **{}** | {} | {} | {}, {}",
                i + 1,
                r.0,
                r.1,
                r.2,
                some(it(RANK_GIFTS[i].0), RANK_GIFTS[i].1),
                gold(250 * (i + 1))
            )
        }),
    );
    o.push_str("What earns renown:\n\n");
    for l in [
        "Shipping: 1 for every 60g, up to 40 a night",
        "A quest finished: 20",
        "A request from the board: 20",
        "Something given to the museum: 6",
        "A seal broken in the mine: 25",
        "A festival joined: 20, or 40 to 60 for doing well",
        "The repairs below",
    ] {
        let _ = writeln!(o, "- {l}");
    }
    let row = |s: &works::Site| {
        let mut need = needs(s.needs);
        if s.gold > 0 {
            let _ = write!(need, ", {}", gold(s.gold));
        }
        format!("**{}**<br>*{}* | {need} | {} | {} | {}", s.title, s.plea, plural(s.days as usize, "day"), s.renown, s.news)
    };
    let _ = writeln!(
        o,
        "\n## The town\n\nThe same winter the light went out, storms broke the town and families left. The jobs come up one at a time, in this order, at least {} days apart. Materials can be handed over a little at a time. While it's being built you can lend a hand once a day, for an hour and 25 stamina, and it'll be finished a day sooner.\n\n| Before | During |\n|---|---|\n| ![The tea room in ruins](../img/ruin_tearoom.png) | ![The bakery going up](../img/raise_bakery.png) |\n",
        works::REST
    );
    table(
        &mut o,
        "Job | Needs | Takes | Renown | Afterwards | Town rank | Moves in",
        works::SITES.iter().map(|s| {
            let folk = list(s.folk, |f| who(npc_ix(f).unwrap()));
            format!("{} | {} | {folk}", row(s), s.rank)
        }),
    );
    let _ = writeln!(
        o,
        "## Reedmere\n\nOnce [the gate under the hill is shut](@/story.md) the mud needs a week or so to dry. Then somebody has to say it out loud: go down to the chapel, and Barnaby will be there with a chair. The notices go up beside the pump, one at a time, {} days apart. It's a great deal of money. There's no hurry.\n\n| Before | After |\n|---|---|\n| ![Reedmere in the mud](../img/fen_low.png) | ![Reedmere with everybody home](../img/reed_north.png) |\n",
        works::REST
    );
    table(
        &mut o,
        "Job | Needs | Takes | Renown | Afterwards | Moves in",
        sim::reed::REED.iter().map(|s| format!("{} | {}", row(s), list(s.folk, |f| who(npc_ix(f).unwrap())))),
    );
    o.push_str(
        "When the Oakes' kitchen is mended there's a hatch by the door. Knock on a Sunday and there'll be something hot.\n\n",
    );
    o.push_str("## The farm\n\nYours to mend from the first day, in any order. Walk up to the damage to see what it needs.\n\n");
    table(&mut o, "Job | Needs | Takes | Renown | Afterwards", works::FARM.iter().map(row));
    o.push_str(
        "## Bigger still\n\nOnce they stand, Bram makes them bigger, one at a time. The farmhouse needs its roof first.\n\n",
    );
    let mut w = World::new(1, "", "", Avatar::default());
    w.finish_works(&[]);
    w.renown = 9999;
    let mut rows = vec![];
    for what in ["farmhouse", "coop", "barn"] {
        for l in 0..3u8 {
            match what {
                "coop" => w.coop = l,
                "barn" => w.barn = l,
                _ => w.p.house = l,
            }
            let Some((g, m, days)) = build_cost(&w, what) else { continue };
            w.renown = 0;
            let early = build_cost(&w, what).is_some();
            w.renown = 9999;
            rows.push(format!(
                "{}, {} time | {}, {} | {days} days | {}",
                what[..1].to_uppercase() + &what[1..],
                if l == (what != "farmhouse") as u8 { "first" } else { "second" },
                needs(&m),
                gold(g),
                if early { "–" } else { "6" }
            ));
        }
    }
    table(&mut o, "What | Needs | Takes | Town rank", rows);
    o
}

pub(super) fn museum() -> String {
    use sim::museum::{SETS, SET_RENOWN, WINGS};
    let mut o = format!(
        "![The museum](../img/museum.png)\n\nThe museum has five rooms, and a case in them for each of {} sets: {} things altogether. Whatever you give stands in its own place from then on, and you can walk round and look at it. Nothing in here is ever asked for, and nothing runs out of time.\n\n![The page](../img/ui_museum.png)\n\n- **Give things** at the desk, or at any case.\n- **Each one** earns 6 renown, a little of {}'s friendship, and experience in Archaeology.\n- **A finished set** earns {SET_RENOWN} more, and a present. If you finished one before there were sets, the present is waiting for you.\n- **A finished room** has a present of its own.\n\n",
        SETS.len(),
        World::museum_total(),
        who(npc_ix("juniper").unwrap())
    );
    for (k, (id, name, gift, n)) in WINGS.iter().enumerate() {
        let _ = writeln!(o, "## {name}\n\n![{name}](../img/museum_{id}.png)\n\nFor the whole room: {}.\n", some(it(gift), *n));
        table(
            &mut o,
            "Set | What's in it | Juniper's present",
            SETS.iter().filter(|s| s.wing == k).map(|s| {
                let gift = if s.reward.0 == "g" { gold(s.reward.1 as i64) } else { some(it(&s.reward.0), s.reward.1) };
                format!("**{}** | {} | {gift}", s.name, list(&s.items, |i| pic(*i)))
            }),
        );
    }
    o.push_str("Relics come out of cracked patches of ground, and the packs, urns and strongboxes in the mine. What the miners and the lampkeepers left is only in the mine, a different stretch for each. The ground offers something new half the time, for as long as there is anything new.\n\n");
    o
}

pub(super) fn insects() -> String {
    use sim::bugs::BUGS;
    let mut o = String::from("![By the river](../img/bugs_day.png)\n\nThey're there from the first day, and for the first few you can only look. For more than looking you need Odile's net.\n\n## Odile's net\n\nJuniper pins up a card in the town, **");
    let e = sim::errand::errand("net");
    let _ = writeln!(
        o,
        "{}**, once you've met and a few days have gone by. Follow it and you'll have the net by the end of it. Nobody minds if you never do.\n\n## Catching them\n\n- **Hold the net and use it** when something is right in front of you. It comes down over whatever is there.\n- **Most of them hear you coming.** If you run right up to one it makes off, so swing a step early.\n- **A miss costs nothing**, but everything near it has been warned.\n- **Crawlers and fireflies** never run away.\n- Most of them stay at home in the rain.\n\nAn insect can go to the [museum](@/museum.md), be sold, or be given to somebody who likes them: Pim, Finn, Poppy, Gideon and Sable do.\n\n![After dark](../img/bugs_night.png)\n\n![Out in the snow](../img/bugs_snow.png)\n\nThere are at least a dozen about in every season, winter as well.\n\n## Who lives where\n",
        e.title
    );
    table(
        &mut o,
        "Insect | Where | Season | When | Worth",
        BUGS.iter().map(|b| {
            let place = list(&b.places, |p| {
                match p.as_str() {
                    "grass" => "in the open",
                    "wood" => "among trees",
                    "water" => "over the water",
                    "mine0" => "the Upper Hollows",
                    "mine1" => "the Tidal Caves",
                    "mine2" => "Deeproot",
                    "mine3" => "the Cinderways",
                    "mine4" => "the Lantern Ruins",
                    _ => "the town",
                }
                .to_string()
            });
            let hours =
                if b.hours == (360, 1560) { "any time".into() } else { format!("{} to {}", time(b.hours.0), time(b.hours.1)) };
            format!("{} | {place} | {} | {hours} | {}", pic(b.item), seasons(&b.seasons), gold(b.item.def().price as i64))
        }),
    );
    o
}

pub(super) fn inn() -> String {
    let mut o = String::from("Most of the town eats at the Lantern Rest. From six until half past nine, or half past eleven on Fridays, the room fills with people eating, arguing, playing cards and warming their feet. Festivals that run late replace it.\n\n![An ordinary evening](../img/inn.png)\n\n## Any evening\n\n- **Sit down** in any free chair.\n- **Talk.** People say different things of an evening, and to each other too.\n- **Ring the bell** by the bar to stand a round: 15g for everybody there, and they all like you a little better. Once a night.\n- **Stroke Ballast**, the cat.\n\n## Fridays\n\n![Friday night](../img/inn_friday.png)\n\nEverybody comes. There's bunting, Caspian's fiddle and Jory's squeezebox, and a new set takes the floor every half hour.\n\n- **Dance.** Stand on the open floor and press the button you talk with. Those dancing near you like you better for it.\n- **The long table** is free. One plate gives back 80 stamina and 30 health.\n\n## Who comes on a weeknight\n\n");
    o.push_str("Caspian, Nettie, Toby and Jory are nearly always there. Maren, Greta and Pim mostly are. Sable, Linnea and Percival come now and then, and Alder, Hesper and Tamsin seldom. Dot and Gus are working. Everybody else comes about every other night, and the children go home at eight.\n\n## What happens here\n\nSeveral of the town's own [scenes](@/story.md) happen here, some of them only on a Friday:\n\n");
    for e in DATA.events.iter().filter(|e| e.conds.iter().any(|c| c[0] == "map" && c[1] == "inn")) {
        let _ = writeln!(o, "- [{}](@/story.md), {}", story::name(&e.id), story::when(e));
    }
    o
}

pub(super) fn company() -> String {
    let day = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"][sim::evenings::SUPPER];
    format!(
        "Four things to do with somebody else, once the days are in order. None of them has to be done, and nobody minds if you don't.\n\n\
        ## Supper\n\n![Bram at the table](../img/supper_bram.png)\n\n\
        From the second year on, once the hearth is mended, a letter comes every other Monday. Somebody with at least four hearts would like to come to supper on {day}. Everybody gets a turn before anybody comes twice.\n\n\
        - **Be at home after six** on {day} with something cooked in your bag. They get what they love, if you have it, and otherwise the best dish there is.\n\
        - **Any dish at all** and they like you better for it: most of all for one they love. You get some of your strength back, too.\n\
        - **Each of them has their own things to say**, and it's half past eight when they go.\n\
        - **If you're out**, nothing happens. There'll be another letter.\n\n\
        ## A turn at the gate\n\n![Sitting by the bell](../img/gate_turn.png)\n\n\
        When the bell from [the temple](@/story.md) hangs by the mine, the town takes turns to sit by it. Once a week, after eight in the evening, you can take yours. It lasts an hour and a half, somebody usually comes by, and you go home with a little magic.\n\n\
        ## Silas's round\n\n![A lamp of your own](../img/rounds.png)\n\n\
        In the third year, at four hearts, Silas gives you Mr Penn's pole. From then on you can light any street lamp at dusk that he hasn't got to. He goes on to the next dark one. **{} lamps** in an evening earn you 200g, and Silas likes you better for it. The last one of the round is always his.\n\n\
        ## The school\n\n![Five at their desks](../img/school_five.png)\n\n\
        Percival teaches on weekday mornings, until half past one. He lives in the rooms behind the classroom. Pim, Poppy and Finn are there from the day the school has its slates, and two more come over once [Reedmere](@/rebuilding.md) has been rebuilt: Lottie Teal and Wilf Coote.\n\n\
        **Sit down at a free desk** while the children are there, and you're in the lesson. There are ten of them, one a week, and each teaches you a little of one skill.\n",
        sim::evenings::SHARE
    )
}

pub(super) fn festivals() -> String {
    let mut o = String::from("Nine a year, and something in every season. Come to the place during those hours, and talk to the host when you're ready. The clock stands still while you compete, and with everybody there, no shop has anyone behind the counter.\n\n");
    for f in &DATA.fests {
        let _ = writeln!(
            o,
            "## {}\n\n**{} {}**, {} to {}, {}. Host: {}.\n\n> {}\n\n{}\n",
            f.name,
            SEASONS[f.season],
            f.day,
            clock(f.from),
            clock(f.to),
            whereabouts(map(&f.map)),
            who(f.host),
            f.intro,
            words::find(&words::FESTIVALS, &f.kind)
        );
        if let Some(p) = match f.kind.as_str() {
            "dance" => Some("festival"),
            "lights" => Some("festival_lights"),
            "stars" => Some("festival_stars"),
            "gifts" => Some("festival_starfeast"),
            _ => None,
        } {
            let _ = writeln!(o, "![{}](../img/{p}.png)\n", f.name);
        }
    }
    o
}
