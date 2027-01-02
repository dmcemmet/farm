//! Growing, gathering, keeping, catching and digging.
use super::*;
use game::ui::commas;
use sim::farm::*;
use sim::loot::*;
use sim::mine::*;
use sim::player::*;

pub(super) fn crops() -> String {
    let d = &DATA.crops;
    let mut o = format!(
        "{} kinds. Till with the hoe, plant, and water every day; rain does it for you. A bed with nothing in it slowly goes back to grass, from the edges in, in about two weeks; planting it or turning it over with the hoe stops that, and nothing spreads in winter. A crop that is out of its season when the season turns dies overnight, and one that was dry simply doesn't grow that day.\n\n![A summer farm](../img/sample_summer.png)\n\n",
        d.len()
    );
    for (s, name) in SEASONS.iter().enumerate() {
        let v: Vec<_> = d.iter().filter(|c| c.seasons[s]).collect();
        let _ = writeln!(o, "## {name}\n\n{}.\n", plural(v.len(), "kind"));
        table(
            &mut o,
            "Crop | How it grows | Days | Then every | A plant gives | Seed | Sells for",
            v.into_iter().map(|c| {
                format!(
                    "{} | {} | {} | {} | {} | {} | {}",
                    pic(c.item),
                    img(&format!("crops/{}", c.item.key()), "", 320),
                    c.days(),
                    if c.regrow > 0 { format!("{} days", c.regrow) } else { "–".into() },
                    if c.yields.0 == c.yields.1 { c.yields.0.to_string() } else { format!("{} to {}", c.yields.0, c.yields.1) },
                    if c.seed_price > 0 { gold(c.seed_price) } else { "not sold".into() },
                    gold(c.item.def().price)
                )
            }),
        );
    }
    o.push_str("Starpetal seeds come only from Zephyrine's cart, and the first lanternbloom seeds are [a present](@/story.md) in the third year. Any crop can be turned back into two seeds in a [Seed Maker](@/items.md#seed_maker).\n\n## Forgotten crops\n\nNobody sells these. The seeds lie in the packs, urns, strongboxes and treasure chests of [the mine](@/mine.md), where somebody put them by and never came back. Each stretch has its own, and they turn up more often until you've found the first. After that a [Seed Maker](@/items.md#seed_maker) keeps you in seed.\n\n![Forgotten crops in a summer bed](../img/old_crops.png)\n\n");
    table(
        &mut o,
        "Seed | Floors | Grows | In",
        OLD_SEEDS.iter().enumerate().map(|(b, s)| {
            let c = &d[sim::data::crop_by_seed(it(s)).unwrap()];
            let when = list((0..4).filter(|k| c.seasons[*k]), |k| SEASONS[k].to_string());
            format!("{} | {} to {} | {} | {when}", pic(it(s)), b * 20 + 1, (b * 20 + 20).min(99), pic(c.item))
        }),
    );
    o.push_str("An ancient seed can go to the museum or into the ground. Firstberries are slow to start, and then bear every week until the winter.\n\nTake one of each around the town. Everybody likes being given one, some people know a story about it, and one person for each crop knows how to cook it: see [cooking](@/cooking.md). The [museum](@/museum.md) has a shelf for them too.\n\n");
    o.push_str("## Quality\n\nA harvest can be plain, silver, gold or lucent, worth 1, 1.25, 1.5 and 2 times as much. Your farming skill and the compost in the soil decide the odds. Lucent needs Moonlit Compost.\n\n");
    o.push_str("## Compost\n\nOne to a tile, before or after planting. It stays until the soil goes back to grass.\n\n");
    table(
        &mut o,
        "Compost | What it does",
        DATA.items.iter().filter(|i| i.cat == Cat::Fertilizer).map(|i| format!("{} | {}", pic(it(&i.id)), i.desc)),
    );
    o.push_str("## Sprinklers\n\nThey water at dawn, every day. The dark square is the sprinkler itself.\n\n");
    let kinds = DATA.items.iter().filter(|i| i.id.starts_with("sprinkler"));
    let mut v: Vec<_> = kinds.map(|i| (sprinkled(&i.id, (0, 0)).len(), i)).collect();
    v.sort_by_key(|s| s.0);
    table(
        &mut o,
        "Sprinkler | Reach | Tiles | Made from | Learned",
        v.into_iter().map(|(n, i)| {
            let r = DATA.recipes.iter().find(|r| r.out.key() == i.id).unwrap();
            format!(
                "{} | {} | {n} | {} | {}",
                pic(r.out),
                img(&format!("sprinklers/{}", i.id), "", 110),
                made_from(r),
                unlock(&r.unlock)
            )
        }),
    );
    o.push_str("## Crows\n\nWith more than fifteen crops in the ground, up to three crows a night will come for them. A [Scarecrow](@/items.md#scarecrow) keeps them off everything within eight tiles.\n");
    o
}

pub(super) fn trees() -> String {
    let mut o = String::from("## Fruit trees\n\nMina sells saplings from town rank 4, and a [Seed Maker](@/items.md#seed_maker) makes one from ten of the fruit. Plant them on open grass. They're grown in 21 days, need no water, and bear one fruit a day in their season, holding up to three until you shake the tree. The older the tree, the better the fruit: silver after a year, gold after two, lucent after three.\n\n");
    table(
        &mut o,
        "Tree | | Bears in | Sapling | Fruit sells for",
        sim::world::FRUIT_TREES.iter().map(|(k, s)| {
            let sap = it(&format!("{k}_sapling"));
            format!(
                "{} | {} | {} | {} at {} | {}",
                pic(it(k)),
                img(&format!("trees/{k}"), "", 64),
                SEASONS[*s],
                pic(sap),
                gold(sap.def().price * 4),
                gold(it(k).def().price)
            )
        }),
    );
    let _ = writeln!(
        o,
        "![The orchard](../img/farm_orchard.png)\n\n## Wild trees\n\n{}\n\nTen kinds, in summer above and fall below. Willows keep to the water, and pines and spruces to the ridge. A grown tree gives 9 to 13 {}, some {} and often an {} or {}, which you can plant. The stump gives a little more. Big old stumps want a copper axe and give {}.\n",
        img("trees/wild", "Ten wild trees", 640),
        pic(it("wood")),
        pic(it("sap")),
        pic(it("acorn")),
        pic(it("pine_cone")),
        pic(it("hardwood"))
    );
    o.push_str("## Wild food\n\nNew things come up every night, most of all in the Whisperwood. What's left when the season turns is gone. The better your foraging, the more likely it is to be silver or gold.\n\n");
    table(
        &mut o,
        "Season | What there is",
        FORAGE.iter().enumerate().map(|(s, v)| format!("{} | {}", SEASONS[s], list(*v, |k| pic(it(k))))),
    );
    let mut fen: Vec<&str> = vec![];
    for k in FEN.into_iter().flatten().filter(|k| !matches!(*k, "frost_moss")) {
        if !fen.contains(&k) {
            fen.push(k)
        }
    }
    let _ = writeln!(
        o,
        "[Reedmere](@/places.md#fen) has its own: {}, and {} in the snow. A hoe brings up {} there, and in winter a pickaxe cuts {} out of the ice.\n",
        list(fen, |k| pic(it(k))),
        pic(it("frost_moss")),
        pic(it("peat")),
        pic(it("ice_block"))
    );
    let mut shore = SHORE.to_vec();
    shore.dedup();
    shore.truncate(4);
    let _ = writeln!(o, "On the beach, all year: {}. Mushrooms grow in the mine as well.\n", list(shore, |k| pic(it(k))));
    let _ = writeln!(
        o,
        "## Digging and wading\n\nA cracked patch of ground is worth a stroke of the hoe. Half the time it hides something the [museum](@/museum.md) hasn't got.\n\nWhere the water is pale you can wade in and feel about on the bottom; where it is dark it is too deep. Each stretch of water has something to find once a day at most. From the sea: {}. From rivers and lakes: {}.\n",
        list(&DIVES[0], |k| pic(it(k))),
        list(&DIVES[1], |k| pic(it(k)))
    );
    o
}

pub(super) fn animals() -> String {
    let mut o = String::from("[Mend the coop or the barn](@/rebuilding.md) first, then see Hollis at the ranch. Stroke each animal once a day; it gives you what it has at the same time.\n\n![The pasture](../img/farm_pasture.png)\n\n");
    table(
        &mut o,
        "Animal | Coats, common to rare | Lives in | Price | Grown after | Gives",
        ANIMALS.iter().map(|a| {
            let more = if a.id == "chicken" { format!(", {} from a golden hen", pic(it("golden_egg"))) } else { String::new() };
            format!(
                "**{}** | {} | {} | {} | {} days | {}{}{more}, every {}",
                a.name,
                img(&format!("animals/{}", a.id), "", 64 * a.coats.len() as i32),
                if a.barn { "Barn" } else { "Coop" },
                gold(a.price),
                a.grown,
                pic(it(a.product)),
                if a.large != a.product { format!(", sometimes {}", pic(it(a.large))) } else { String::new() },
                if a.every == 1 { "day".into() } else { format!("{} days", a.every) },
            )
        }),
    );
    let _ = writeln!(
        o,
        "## Keeping them happy\n\n- They eat grass outdoors on dry days from spring to fall, and a bale of {} each from the loft otherwise. Cutting grass with the scythe fills the loft.\n- An animal that goes hungry likes you less and may give nothing.\n- A fond, cheerful animal gives better quality, and larger eggs and milk.\n- Pigs find truffles rather than giving them. Look on the grass.\n\n## Room\n\nA coop or barn holds {}, then {} and {} as Bram enlarges it.\n\n## Young ones\n\nFeed a {} to a grown animal at three hearts or more, with room to spare, and there's a little one in the morning. It mostly takes after its parent, and three times in ten its coat is one step rarer. The two rarest coats can't be bought.\n",
        pic(it("hay")),
        COOP_CAP[1],
        COOP_CAP[2],
        COOP_CAP[3],
        pic(it("heart_treat"))
    );
    o
}

const WATERS: [(&str, &str); 5] = [
    ("river", "the river, all the way down: the ridge below the falls, the Whisperwood, the town and its mouth on the beach"),
    ("lake", "still water: your own pond, the Whisperwood pond and the tarn on the ridge"),
    ("sea", "the beach, the Teeth and the town quay"),
    ("mine", "pools in the mine"),
    ("lava", "lava in the Cinderways"),
];

pub(super) fn fish() -> String {
    let d = &DATA.fish;
    let mut o = format!(
        "{} kinds.\n\n![Fishing](../img/fishing.png)\n\nHold to cast further. Dark shapes in the water are fish: drop the float close to one and it'll come. Press when the float dips, and it's on the line.\n\n- **While it rests**, hold to reel it in.\n- **When it runs**, let go, and lean the rod the other way: that tires it. The arrow shows which way.\n- **When it leaps**, let go at once.\n- The rod shows how hard it's pulling. If it turns red the line parts, and if the fish gets too far out it's gone.\n\nNever letting the rod reach red makes for a better fish. Each level and each new rod makes the line stronger, and {} halves the wait. Now and then something else comes up too: {}.\n\n",
        d.len(),
        pic(it("bait")),
        list(sim::fishing::SNAGS, |k| pic(it(k)))
    );
    table(
        &mut o,
        "Fish | Where | Season | Hours | Weather | Difficulty | Swims | Sells for",
        d.iter().map(|f| {
            format!(
                "{} | {} | {} | {} | {} | {} | {} | {}",
                pic(f.item),
                if f.item.key() == "anglerlight" { "mine, from floor 81".into() } else { f.places.join(", ") },
                seasons(&f.seasons),
                if f.hours == (6, 26) { "Any".into() } else { format!("{} to {}", hour(f.hours.0), hour(f.hours.1)) },
                match f.weather.as_str() {
                    "rain" => "Rain",
                    "sun" => "Dry",
                    _ => "Any",
                },
                f.difficulty,
                match f.style {
                    FishStyle::Smooth => "steadily",
                    FishStyle::Dart => "in darts",
                    FishStyle::Mixed => "every which way",
                    FishStyle::Sinker => "low",
                },
                gold(f.item.def().price)
            )
        }),
    );
    o.push_str("## Waters\n\n");
    for (k, t) in WATERS {
        assert!(d.iter().any(|f| f.places.iter().any(|p| p == k)), "wiki: nothing swims in the {k}");
        let _ = writeln!(o, "- **{}**: {t}", k[..1].to_uppercase() + &k[1..]);
    }
    o
}

pub(super) fn mine() -> String {
    let mut o = String::from("The Underglow lies under Hollow Ridge: a hundred floors, dug afresh every day. The gate opens at town rank 2, once you've met Vesper.\n\n![In the mine](../img/mine_1.png)\n\n![A rift in the Lantern Ruins](../img/mine_deep.png)\n\n## Getting down\n\n- Break rocks until a ladder turns up. The fewer are left, the better the odds. Fallen monsters sometimes leave one too.\n- On some floors somebody has left a ladder already. It's at the far end.\n- The floors are big, and no two are alike: caves, winding passages, lakes, rivers and, far down, rooms that were built. You can walk everywhere that matters. Look for the planks.\n- Mind the **chasms**. Jump as you walk to leap a narrow one. If you drop in, it hurts a little, and you land one to three floors further down, never past the next lift.\n- The lift stops at every fifth floor you've reached.\n- Some floors are different: a **sealed arena** opens when every monster is gone, a **lever** has to be found, a **treasure** floor has one thing set out for you, and a **fountain** gives back 20 health and stamina.\n- On floors 20, 40, 60 and 80 a lampkeeper's seal wants an offering, once.\n- If your health runs out you wake at home, short of a tenth of your gold (1000g at most) and a quarter of your strength.\n\n");
    let ores = ["copper_ore", "iron_ore", "silver_ore", "gold_ore", "glimmer_ore"];
    table(
        &mut o,
        "Floors | | What it's like | Ore | Gems | Seal at the bottom",
        BIOMES.iter().enumerate().map(|(b, n)| {
            let end = (b as u32 + 1) * 20;
            format!(
                "{} to {end} | **{n}** | {} | {} | {} | {}",
                end - 19,
                words::BIOMES[b],
                pic(it(ores[b])),
                list(&GEMS[b], |g| pic(it(g))),
                seal_cost(end).map_or("–".into(), |c| needs(&c))
            )
        }),
    );
    let _ = writeln!(
        o,
        "Stone, {} and the odd {} are everywhere. Emeric opens geodes for 25g; the deeper you've been, the better they are.\n\nA treasure floor holds one of {}.\n",
        pic(it("coal")),
        pic(it("geode")),
        needs(&TREASURE)
    );
    o.push_str(words::FIGHTING);
    o.push_str("## Monsters\n\nEach one hits harder towards the bottom of its stretch.\n\n");
    table(
        &mut o,
        "| Monster | Floors | Health | Hits for | Leaves | ",
        MONSTERS.iter().map(|m| {
            let floors = match m.biome {
                b if b < 5 => format!("{} to {}", b * 20 + 1, b * 20 + 20),
                _ if m.id == "unsaid" => "Under the Mausoleum".into(),
                _ if m.id == "eel" || m.biome == sim::mine::DRAIN => "The Undersluice".into(),
                _ => "100".into(),
            };
            format!(
                "{} | **{}** | {floors} | {} | {} | {} | {}",
                img(&format!("monsters/{}", m.id), "", 64),
                m.name,
                m.hp,
                bites(m),
                if m.loot.is_empty() { String::new() } else { pic(it(m.loot)) },
                words::find(&words::MONSTERS, m.id)
            )
        }),
    );
    o.push_str(words::UNDERSLUICE);
    o.push_str("## Things left behind\n\nPacks, urns and strongboxes stand against the walls. Packs hold ore, coal, food and scraps of writing from the people who worked here, ten in all. Urns hold gems, coins and relics, or a beetle. Any of them may have [old seeds](@/crops.md) in it. Strongboxes hold a weapon or charm you haven't got, or gold, bars and a gem. There's always one the first time you reach every tenth floor, and floors 5, 85 and 95. On those floors it holds a weapon while there is one from that stretch still to find.\n\n![Packs, urns and strongboxes](../img/mine_loot.png)\n\n### Weapons\n\nOnly the plain sword can be [upgraded](@/tools.md); the others are as they were made. Skill, food, perks and charms add to all of them alike.\n\n");
    for s in [Style::Knife, Style::Sword, Style::Heavy, Style::Spear, Style::Staff] {
        let _ = writeln!(o, "#### {}\n\n{}\n", words::style(s).0, words::style(s).1);
        table(
            &mut o,
            "Weapon | From | Damage | Blows a second | Telling blows | What else it does",
            std::iter::once(&PLAIN).chain(&BLADES).filter(|b| b.style == s).map(|b| {
                let plain = b.id == "sword";
                format!(
                    "{}<br>*{}* | {} | {} | {:.1} | {:.0}% | {}",
                    pic(it(b.id)),
                    it(b.id).def().desc,
                    match b.from {
                        From::Start => "the first day".into(),
                        From::Box => format!("strongboxes, floors {} to {}", b.biome * 20 + 1, (b.biome * 20 + 20).min(99)),
                        From::Smith(g, f) => format!("Emeric, {}g, once you\'ve been to floor {f}", commas(g)),
                        From::Gloam => "the end of the mine".into(),
                        From::Anvil => "[your own anvil](@/crafting.md)".into(),
                        From::Torsten => "Torsten Vey, when Morwen is herself again".into(),
                    },
                    if plain { SWORD.map(|d| d.to_string()).join(", ") } else { b.dmg.to_string() },
                    1.0 / b.dur,
                    b.crit * 100.0,
                    if plain { "gets better with every metal" } else { b.knack.about() }
                )
            }),
        );
    }
    o.push_str("### Armour\n\nThere's a place each for your head, your body and your feet, in your bag. What it takes off each blow is added up. Plain pieces are made at [an anvil](@/crafting.md); the ones that do something else have to be found or given.\n\n");
    table(
        &mut o,
        "Armour | Worn on the | From | Off each blow | What else it does",
        sim::wear::WEAR.iter().map(|k| {
            use sim::wear::By;
            format!(
                "{}<br>*{}* | {} | {} | {}% | {}",
                pic(it(k.id)),
                it(k.id).def().desc,
                sim::wear::SLOTS[k.slot as usize].1.to_lowercase(),
                match k.by {
                    By::Anvil => "[your own anvil](@/crafting.md)".into(),
                    By::Box => format!("strongboxes, floors {} to {}", k.biome * 20 + 1, (k.biome * 20 + 20).min(99)),
                    By::Gift => "[a gift](@/items.md)".into(),
                },
                k.guard,
                k.trick.about()
            )
        }),
    );
    o.push_str("### Charms\n\nThey work for as long as they're in your bag.\n\n");
    table(
        &mut o,
        "Charm | Found from floor | What it does",
        CHARMS.iter().map(|(k, b)| format!("{} | {} | {}", pic(it(k)), b * 20 + 1, it(k).def().desc)),
    );
    o.push_str("### Scraps of writing\n\n");
    for n in NOTES {
        let _ = writeln!(o, "- {}", n.replace("\n\n", " "));
    }
    o
}

/// What a hit takes, at the top and the bottom of where it lives.
fn bites(m: &MonKind) -> String {
    let (a, b) = (m.bite(m.biome * 20 + 1), m.bite(m.biome * 20 + 20));
    if a == b {
        a.to_string()
    } else {
        format!("{a} to {b}")
    }
}

/// The farmhouse: what Bram makes for it, and what's under it.
/// The buildings you put up where you like.
pub(super) fn vineyard() -> String {
    use sim::hill::*;
    let p = &PRESS[0];
    let needs: Vec<_> = p.needs.iter().map(|(k, n)| format!("{n} {}", it(k).def().name)).collect();
    let mut o = format!(
        "![Ladder Hill in the fall](../img/hill_fall.png)\n\nLadder Hill is through the gap at the top of your farm, and it's another way to Hollow Ridge. From the third spring on it belongs to {}, who has never seen a vine. Nothing up here has a date on it. You can walk past it for ten years.\n\n## The rows\n\nThere are eleven. Stand at one and do whatever it wants. Each job takes 12 stamina and twenty minutes.\n\n",
        who(npc_ix("clem").unwrap())
    );
    table(
        &mut o,
        "Job | When | What you get",
        [
            "Clear the brambles | any time | fiber, and a row of sound posts",
            "Plant | spring, summer or fall | nothing yet: it bears from the next year on",
            "Tie them in | spring | better wine",
            "Pick | fall, from the 15th | better wine, and some grapes to keep; older rows give more",
            "Prune | winter | better wine, and some sticks for the stove",
        ]
        .map(String::from),
    );
    let _ = write!(
        o,
        "There are cuttings for three rows in the first year, and for four more in each year after that.\n\n## The press house\n\n![The press house](../img/presshouse.png)\n\nOnce three rows are planted, a notice goes up by its door: {}, and {}. It takes {} days. Then Clem leaves the bank and moves in, and from that day on **she does whatever you don't**. A row that you never touch is still tied, picked and pruned. She clears and plants the rest of them too, a row at a time.\n\n## Wine\n\nIt's made on the first night of winter, from every row that's old enough. The first year's is vinegar. That can't be helped. After that it's wine, and your share is by the rack in the press house: a couple of bottles, one more for every two rows, and up to eight more for the jobs you did yourself. If you did more than a fifth of the work it's silver, and if you did more than three fifths it's gold. It gets better still in a cask in [the cellar](@/house.md).\n\n## The goat\n\nShe came with the property.\n",
        gold(commas(p.gold as i64)),
        needs.join(", "),
        p.days
    );
    o
}

pub(super) fn plots() -> String {
    use sim::farm::*;
    let mut o = String::from(
        "![A greenhouse, a storehouse, a workshed and a pond](../img/plots.png)\n\nBram sells plans at [his workshop](@/shops.md), under Plots. You pay for the whole building when you buy the plan, and then it waits in your bag for as long as you like.\n\nHold the plan on your farm and you'll see the building where it would stand, green if it fits and red if it doesn't. With a mouse it follows the pointer. Otherwise it's in front of you, so turn or walk to move it. Use the plan and Bram starts that day. Flowers, weeds and bushes get cleared, but he won't build over crops, trees, rocks or anything you've put down, and he always leaves a way past.\n\nChanged your mind? Take the plan from him again. The building comes down, and you can put it somewhere else for nothing. It takes him one night, and everything inside stays as it was.\n\n",
    );
    table(
        &mut o,
        "Building | Tiles | Price | Goods | Town rank | Days",
        DESIGNS.iter().map(|d| {
            let needs: Vec<_> = d.needs.iter().map(|(k, n)| format!("{n} {}", it(k).def().name)).collect();
            format!(
                "**{}.** {} | {} by {} | {} | {} | {} | {}",
                d.name,
                d.about,
                d.w,
                d.h,
                gold(commas(d.gold)),
                needs.join(", "),
                d.rank,
                d.days
            )
        }),
    );
    let _ = write!(
        o,
        "## The greenhouse\n\n![Inside the greenhouse in winter](../img/greenhouse.png)\n\nDig, sow, water and feed the beds as you would outside. Seasons, frost, crows and rain don't get in, so you have to do the watering, or a sprinkler does.\n\n## The storehouse\n\n![Inside the storehouse](../img/storehouse.png)\n\nIt counts for everything you craft, cook or forge, for what Bram and Emeric need, and for the works in town. Your bag is used up first. Gifts and the jobs on the boards still have to be in your bag.\n\n## The workshed\n\n![Inside the workshed](../img/workshed.png)\n\nPut your own machines in it. Casks belong in [the cellar](@/house.md) instead.\n\n## The fish pond\n\nHold a fish and put it in. From two of them on, there's another every two or three nights, up to {SHOAL}. After that up to {SPARE} more wait for you to take them out. All of them have to be the same kind. To keep a different one, take the old ones out with your rod.\n"
    );
    o
}

pub(super) fn house() -> String {
    use sim::{farm::cellar::*, home::*};
    let mut o = String::from(
        "![A big house, furnished](../img/home_grand.png)\n\nYou can move everything in the farmhouse except the kitchen and the chimney. Open the plan on the kitchen wall, point at a thing, and put it somewhere else or put it away. A piece won't go where it would shut you out of a door, a bed or the stairs. Nothing is lost by changing your mind.\n\nBram sells all of this at [his workshop](@/shops.md). What you buy waits in the cupboard at home.\n\n## Sets\n\nEvery piece in the next table comes in each of these.\n\n",
    );
    table(
        &mut o,
        "Set | | Price | When",
        SUITES.iter().map(|s| {
            let when = match s.id {
                "harbour" => "from the town's fourth rank, Taper",
                "manor" => "from the second year, once Bram has enlarged the house",
                "fenland" => "once Reedmere has its green back",
                _ => "from the start",
            };
            format!(
                "**{}.** {} | {} | ×{} | {when}",
                s.name,
                s.about,
                img(&format!("suites/{}", s.id), s.name, 420),
                s.price as f32 / 100.0
            )
        }),
    );
    let size = |k: &Kind| format!("{} by {}", k.w, k.h);
    o.push_str("## Pieces\n\n");
    table(
        &mut o,
        "Piece | Goes | Tiles | Cottage price",
        KINDS.iter().filter(|k| k.suited).map(|k| {
            let goes = match k.lies {
                Lies::Floor => "on the floor",
                Lies::Flat => "on the floor, under other things",
                Lies::Wall => "on a wall",
            };
            format!("{} | {goes} | {} | {}", k.name, size(k), gold(commas(k.price)))
        }),
    );
    o.push_str(
        "## By themselves\n\nMost of these do something if you go up to them. A bath gives back 30 stamina, once a day.\n\n",
    );
    table(
        &mut o,
        "Piece | Tiles | Price",
        KINDS.iter().filter(|k| !k.suited).map(|k| {
            let price = if k.price > 0 {
                gold(commas(k.price))
            } else {
                "moves in with [the one you marry](@/friendship.md#courting)".into()
            };
            format!("{} | {} | {price}", k.name, size(k))
        }),
    );
    o.push_str("## Walls, floors and the outside\n\nYou pay once for a pattern or a colour. After that you can change as often as you like.\n\n");
    let names = |v: Vec<(&str, i64)>| {
        let price = |n: i64| if n == 0 { "yours already".to_string() } else { gold(commas(n)) };
        v.into_iter().map(|(n, p)| format!("{n} ({})", price(p))).collect::<Vec<_>>().join(", ")
    };
    table(
        &mut o,
        "What | To choose from",
        [
            ("Walls", names(PAPERS.iter().map(|p| (p.1, p.2)).collect())),
            ("Floors", names(FLOORS.iter().map(|p| (p.1, p.2)).collect())),
            ("Roof", names(ROOFS.to_vec())),
            ("Outside walls", names(WALLS.to_vec())),
            ("Doors and shutters", names(TRIMS.to_vec())),
        ]
        .map(|(a, b)| format!("{a} | {b}")),
    );
    let n = cost();
    let _ = write!(
        o,
        "## The cellar\n\n![The cellar](../img/cellar.png)\n\nOnce the farmhouse roof is mended and the town is at its third rank, Bram will dig a cellar for {}, {}. It takes him {} days, and the hatch goes on the left of the house, so keep that bit of ground clear. He leaves four casks behind, and more can be [made](@/crafting.md).\n\nA cask takes up to {CASKFUL} bottles or cheeses of one kind and makes them better by one grade: {} nights to silver, {} more to gold, and {} more to lucent. It takes {}. Casks only work in the cellar, and nothing goes off if you leave it. A {} down there is a quarter quicker.\n\n",
        gold(commas(n.0)),
        needs(&n.1),
        n.2,
        AGE[0],
        AGE[1],
        AGE[2],
        list(AGES, |a| item(it(a))),
        item(it("keg")),
    );
    o
}
