//! The story, its scenes, the quests and the neighbours' notices.
use super::*;
use sim::errand::{Step, BOARDS, ERRANDS};
use sim::tale::Beat;

fn told(id: &str) -> &'static str {
    words::SCENES.iter().chain(&words::LATE).find(|s| s.0 == id).unwrap_or_else(|| panic!("wiki: scene {id} isn't described")).1
}
pub(super) fn name(id: &str) -> &'static str {
    sim::reel::title(id)
}
/// What a scene waits for, in words.
pub(super) fn when(e: &EventDef) -> String {
    if e.manual {
        return match e.id.as_str() {
            "arrival" => "at the very start".into(),
            "isolde" => "when the Gloam is beaten".into(),
            "wedding" => "when the day comes".into(),
            "hunter_fire" => "at his camp in the Whisperwood, the first time".into(),
            "hunter_name" => "at his camp, when you have read the three signs".into(),
            "hunter_sword" => "at his camp or at the inn, if you didn't take his sword the first time".into(),
            "hunter_hire" => "talk to Torsten while he lives at the inn".into(),
            x if x.starts_with("hunter_talk") => "in the evening at the inn, while Torsten lives there".into(),
            x if x.starts_with("morwen_talk") => "in the evening at the inn, while Morwen lives there".into(),
            "unsaid_end" => "when the strzyga is beaten".into(),
            id => {
                let o = sim::town::OFFERS.iter().find(|o| o.event == id).unwrap_or_else(|| panic!("wiki: when is {id}?"));
                format!("on offering {}", needs(o.items))
            }
        };
    }
    let mut v = vec![];
    for c in &e.conds {
        let a = c.get(1).map_or("", |s| s.as_str());
        v.push(match c[0].as_str() {
            "map" => whereabouts(map(a)),
            "fri" => "on a Friday".into(),
            "after" => format!("from {}", date(a.parse().unwrap())),
            "ch" => {
                let (n, k) = a.split_once(':').unwrap();
                format!("after {k} chapters with {}", who(npc_ix(n).unwrap()))
            }
            "seen" if a == "hush_found" => continue,
            "seen" => format!("after *{}*", name(a)),
            "ready" => "when Torsten thinks that you're ready".into(),
            "since" if a.starts_with("hole_day") => "a week after it was dug".into(),
            "since" if a.starts_with("page_day") => "six weeks later".into(),
            "since" if a.starts_with("press_day") => "six days later".into(),
            "since" if a.starts_with("found_day") => "two days later".into(),
            "since" => "three weeks after finding the Mausoleum".into(),
            "leg" => format!("during *{}*", sim::quests::quest("hunter").unwrap().title),
            "flag" => match a {
                "vesper_met" => "after meeting Vesper".into(),
                "arrived" => continue,
                "isolde_free" => format!("after *{}*", name("isolde")),
                "lantern_lit" => "once the Lantern is lit".into(),
                "works_begun" => "once the town has begun its repairs".into(),
                "varley_over" => format!("after *{}*", name("varley_vote")),
                "varley_named" => format!("after *{}*", name("varley_stone")),
                "hush_done" => format!("after *{}*", name("hush_hat")),
                "hush_open" => format!("after *{}*", name("hush_opens")),
                "fen_open" => format!("after *{}*", name("fen_opens")),
                "fen_done" => format!("after *{}*", name("fen_lamps")),
                "fen_low" => format!("the morning after *{}*", sim::quests::quest("sluice").unwrap().title),
                "reed_dry" => "a week or so after that, when the mud has dried".into(),
                "fen_seen" => format!("after *{}*", name("sluice_low")),
                "hunter_packs" => "on the first morning of the next spring".into(),
                "hunter_stays" => format!("after *{}*", name("hunter_stays")),
                "hill_found" => format!("after *{}*", name("hill_comes")),
                "temple_seen" => "after finding the temple".into(),
                a if a.starts_with("did_") => format!("after *{}*", sim::errand::errand(&a[4..]).title),
                _ => {
                    let s = a.strip_prefix("built_").and_then(sim::works::site).unwrap_or_else(|| panic!("wiki: flag {a}"));
                    format!("once *{}* is finished", s.title)
                }
            },
            "hill" => {
                let (k, n) = a.split_once(':').unwrap();
                match k {
                    "wine" => {
                        format!("after the {} wine", ["first", "second", "third", "fourth"][n.parse::<usize>().unwrap() - 1])
                    }
                    "bearing" => format!("{n} rows old enough to bear"),
                    _ => format!("{} {k}", plural(n.parse().unwrap(), "row")),
                }
            }
            "noflag" if a == "lantern_lit" => "before the Lantern is lit".into(),
            "season" => format!("in {}{}", a[..1].to_uppercase(), &a[1..]),
            "day>=" if a.parse::<u32>().unwrap() < 10 => format!("from day {a}"),
            "day>=" => format!("from the {a}th"),
            "thaw" => "not in Winter".into(),
            "year>=" if a == "1" => continue,
            "year>=" => format!("from year {a}"),
            "rank" => format!("town rank {a}"),
            "hour" if a == "6-22" => continue,
            "hour" => {
                let (x, y) = a.split_once('-').unwrap();
                format!("{} to {}", hour(x.parse().unwrap()), hour(y.parse().unwrap()))
            }
            "hearts" => {
                let (n, h) = a.split_once(':').unwrap();
                format!("{h} hearts with {}", who(npc_ix(n).unwrap()))
            }
            x => panic!("wiki: scene condition {x}"),
        })
    }
    v.join(", ")
}
pub(super) fn scene_row(e: &EventDef) -> String {
    format!("**{}** | {} | {}", name(&e.id), when(e), told(&e.id))
}

pub(super) fn story() -> String {
    let mut o = String::from(
        "![Lantern Head](../img/town_lantern.png)\n\n## What happened\n\nOdile and Isolde Vane kept the Long Lantern, the lighthouse on the headland, together. Thirty years ago the mine flooded, and the **Gloam**, a dark made of everything the town couldn't bear, came up behind the water. Isolde walked down with a lamp as everyone else ran up. She got seventeen miners out, and then turned back to hold the door shut.\n\nThe town thought the light had called the flood. Barnaby, the young mayor, begged Odile to put it out, and she did. With the light gone came the forgetting. Nobody remembered that Isolde had ever lived, except Odile and a moth called Vesper. Odile kept the farm alone for thirty years, and then left it to you.\n\n## The four flames\n\nEach flame you bring back returns a piece of that night. Leave the offering at the shrine in the [Whisperwood](@/places.md#forest). Nothing here has a time limit.\n\n",
    );
    table(
        &mut o,
        "Flame | The shrine asks for | What comes back",
        sim::town::OFFERS.iter().map(|f| format!("{} | {} | {}", pic(it(f.flame)), needs(f.items), told(f.event))),
    );
    o.push_str("Then carry all four down to the hundredth floor of [the mine](@/mine.md), and go into the town after six in the evening. The Gloam is grief that nobody would share, and that's how it ends: *share the dark, and it's small.*\n\n");
    o.push_str("![The flood](../img/cut_flood.png)\n\n## Every scene\n\nBe in the right place at the right time and they start by themselves. They wait as long as it takes, except for the two marked *before the Lantern is lit*.\n\n");
    let about = [
        ("The Lantern", "The main story, in order."),
        ("The matter of Mr Varley", "A man with a plan for the town, and what comes of it. Each scene opens a small job, and the job opens the next scene."),
        ("The lamp by the gate", "Begins once the sailor in the graveyard has his name. Somebody has been keeping a secret for thirty years, and it turns out to be about Mr Varley's family, and Barnaby's."),
        ("The Keepers Below", "Begins when you find the hall under the sixtieth floor of [the mine](@/mine.md)."),
        ("What the wood was keeping", "Begins in the Whisperwood in the second summer. Until then a few people let something slip, now and then."),
        ("The man with two swords", "Begins at your own gate, three weeks after you first see the Mausoleum, once Hesper has talked to the wall. You can't miss it. Whichever of the three things you have Sable and Torsten make, it's yours for the fight; and how you speak to her at the end of it is up to you. After that, the inn has [two lodgers](@/villagers.md) until spring."),
        ("Nine lights", "It begins at the south end of the Whisperwood, any evening after the first summer, and ends on the ice."),
        ("Sixty-six steps", "It begins at the top of your farm, in the third spring, and takes about four years. [The vineyard](@/vineyard.md) says what the vines want, and when."),
        ("Ten years", "The town's own story goes on for ten years after you arrive."),
        ("The long middle", "Small ones, for the years when nothing much happens. Odile left a page behind for each thing you mend in the farmhouse; Margery had four other ships; Nettie has been keeping count; and somebody has dug a hole in the square. Silas's leads to [something you can do any evening](@/company.md)."),
        ("People", "At so many hearts."),
        ("The town mended", "One for each job, the next time you pass by day."),
        ("Now and then", "A few that belong to no one in particular."),
    ];
    let mut n = 0;
    for (h, t) in about {
        let v: Vec<_> = DATA.events.iter().filter(|e| sim::reel::part(e) == h).collect();
        n += v.len();
        let _ = writeln!(o, "### {h}\n\n{t}\n");
        table(&mut o, "Scene | When | What happens", v.into_iter().map(scene_row));
    }
    assert_eq!(n, DATA.events.len());
    o.push_str("Everybody in the town also has [ten chapters of their own](@/villagers.md).\n");
    o
}

const ARCS: [&str; 8] = ["varley", "vault", "temple", "hush", "hunter", "fen", "hill", "hill_rows"];

pub(super) fn quests() -> String {
    let mut o = String::from("They're kept in the journal, and when one is done there's a button there to collect what it pays. Story quests that are over have a page to themselves, with a summary of what happened. Each also earns 20 renown.\n\n");
    for (h, t, pick) in [
        ("The story", "One leads to the next.", (|q: &QuestDef| q.kind == "story") as fn(&QuestDef) -> bool),
        ("First steps", "These come up over the first week, and once the mine is open.", |q| {
            !q.story && !q.id.starts_with("work_") && !ARCS.contains(&q.id.as_str())
        }),
        ("The matter of Mr Varley", "It begins in the square, in the first spring.", |q| q.id == "varley"),
        ("Ladder Hill", "They begin at the top of your farm, in the third spring. [The vineyard](@/vineyard.md) has the rest.", |q| {
            matches!(q.id.as_str(), "hill" | "hill_rows")
        }),
        (
            "Old secrets",
            "One begins by the graveyard gate once Mr Varley has gone, one a long way down the mine, one in the Whisperwood, in the second summer, one with a knock at your gate, some weeks after that, and one with a bell, south of the wood, from the end of the first summer.",
            |q| matches!(q.id.as_str(), "vault" | "temple" | "hush" | "hunter" | "fen"),
        ),
        ("Repairs", "[What each one needs](@/rebuilding.md).", |q| q.id.starts_with("work_")),
    ] {
        let _ = writeln!(o, "## {h}\n\n{t}\n");
        table(
            &mut o,
            "Quest | What to do | Reward",
            DATA.quests.iter().filter(|q| pick(q)).map(|q| format!("**{}** | {} | {}", q.title, q.desc, reward(quest_reward(q)))),
        );
    }
    o.push_str("## Requests\n\n![The board in the square](../img/ui_board.png)\n\nThe board in the square always has a few. Somebody wants something ordinary: a crop or fish that's in season, wild food, timber, or later on ore and iron. They pay about two and a half times what it's worth, and 40g on top; from town rank 7, a quarter more. Say you'll help whenever you like, even with an empty bag, and the journal keeps count for you. Take it to them within three to five days. It earns 20 renown and 30 points of friendship.\n");
    o
}

fn step(s: &Step) -> String {
    match s {
        Step::Bring(i, n, w) => format!("Bring {} to {}", some(*i, *n), who(*w)),
        Step::Talk(w) => format!("Talk to {}", who(*w)),
        Step::Go(p) => format!("Go to {}", spot(p)),
        Step::Count(..) | Step::Flag(_) => String::new(),
    }
}
fn waits(e: &sim::errand::Errand) -> String {
    let v: Vec<String> = e
        .needs
        .iter()
        .map(|n| match n.split_once(':') {
            Some(("ch", k)) => format!("after {} of {}'s story", plural(k.parse().unwrap(), "chapter"), DATA.npcs[e.giver].first),
            Some(("day", d)) => format!("from {}", date(d.parse().unwrap())),
            _ if n == "f.vesper_met" => "after meeting Vesper".into(),
            _ if n == "f.vinegar_sold" => format!("after *{}*", name("hill_vinegar")),
            _ if n == "f.fen_done" => format!("after *{}*", name("fen_lamps")),
            _ if n == "f.varley_named" => format!("after *{}*", name("varley_stone")),
            _ if n == "f.lantern_lit" || n == "lit" => "once the Lantern is lit".into(),
            _ if n == "f.vault_done" => format!("after *{}*", name("vault_family")),
            _ if n.starts_with("f.did_") => format!("after *{}*", sim::errand::errand(&n[6..]).title),
            _ => match n.strip_prefix("w.").or(n.strip_prefix("f.built_")).and_then(sim::works::site) {
                Some(s) => format!("once *{}* is finished", s.title),
                None => panic!("wiki: notice waits for {n}"),
            },
        })
        .collect();
    v.join(", ")
}
pub(super) fn notices() -> String {
    let mut o = format!(
        "{} small jobs, each growing out of somebody's own story. A card stays up for two days; if nobody takes it, it comes down, and is back some days later. A job you've taken waits until you've done it, and leaving either alone costs nothing. The pay is collected from the journal. A board shows {} at a time.\n\n![A notice board](../img/ui_notices.png)\n\n",
        ERRANDS.len(),
        sim::errand::PINS
    );
    for (b, title) in BOARDS.into_iter().chain([("-", "Out of the story")]) {
        let _ = writeln!(o, "## {title}\n");
        if b == "-" {
            o.push_str("These aren't pinned up. Each one is handed to you by a scene in [the story](@/story.md).\n\n")
        }
        for e in ERRANDS.iter().filter(|e| e.board == b) {
            let _ =
                writeln!(o, "### <a id=\"{}\"></a>{}\n\nFrom {}, {}.\n\n> {}\n", e.id, e.title, who(e.giver), waits(e), e.notice);
            for (k, l) in e.legs.iter().enumerate() {
                let s = step(&l.step);
                let _ = writeln!(o, "{}. {}{}", k + 1, l.journal, if s.is_empty() { s } else { format!(" *({s})*") });
            }
            let ask = e.legs.iter().any(|l| l.beats.iter().any(|b| matches!(b, Beat::Ask(_))));
            let _ = writeln!(
                o,
                "\n**Reward:** {}{}\n",
                reward(e.reward.iter().map(|r| (r.0.as_str(), r.1))),
                if ask { ". You'll be asked something on the way; any answer is a good one." } else { "" }
            );
        }
    }
    o
}

// ---- the map of it all ----

/// Who speaks or stands about in a scene, in order of appearance.
fn cast(e: &EventDef) -> Vec<usize> {
    let mut v = vec![];
    for l in &e.script {
        let mut w = l.split_whitespace();
        if matches!(w.next(), Some("say" | "place" | "choice")) {
            if let Some(i) = w.next().and_then(npc_ix) {
                if !v.contains(&i) {
                    v.push(i)
                }
            }
        }
    }
    v
}
fn stage(e: &EventDef) -> Option<MapId> {
    let played = e.script.iter().find_map(|l| l.strip_prefix("scene ")).and_then(|l| l.split(' ').next());
    played.or(e.conds.iter().find(|c| c[0] == "map").map(|c| c[1].as_str())).map(map)
}
/// Everybody a job sends you to, and everywhere.
fn company(e: &sim::errand::Errand) -> (Vec<usize>, Vec<String>) {
    let (mut v, mut at) = (vec![e.giver], vec![]);
    for (k, l) in e.legs.iter().enumerate() {
        if let Some(i) = e.with(k).filter(|i| !v.contains(i)) {
            v.push(i)
        }
        if let Step::Go(p) = &l.step {
            at.push(spot(p))
        }
    }
    (v, at)
}
/// What leads to what: read off the scripts, so that it's always what the game does.
fn leads() -> Vec<(String, String, String)> {
    let mut v = vec![];
    let scene = |id: &str| format!("s_{id}");
    let job = |id: &str| format!("j_{id}");
    for e in &DATA.events {
        for l in &e.script {
            if let Some(j) = l.strip_prefix("errand ") {
                v.push((scene(&e.id), job(j), String::new()))
            }
            if let Some(f) = l.strip_prefix("flag ") {
                for t in DATA.events.iter().filter(|t| t.id != e.id && t.conds.iter().any(|c| c[0] == "flag" && c[1] == f)) {
                    v.push((scene(&e.id), scene(&t.id), String::new()))
                }
                for t in ERRANDS.iter().filter(|t| t.needs.iter().any(|n| n.strip_prefix("f.") == Some(f))) {
                    v.push((scene(&e.id), job(&t.id), String::new()))
                }
            }
        }
        for c in &e.conds {
            match c[0].as_str() {
                "seen" => v.push((scene(&c[1]), scene(&e.id), String::new())),
                "flag" => {
                    if let Some(j) = c[1].strip_prefix("did_") {
                        v.push((job(j), scene(&e.id), String::new()))
                    }
                }
                _ => {}
            }
        }
    }
    // the flames come one after another, and the last of them opens the bottom of the mine
    for w in ["flame_root", "flame_tide", "flame_ember", "flame_frost", "isolde", "rekindling"].windows(2) {
        v.push((scene(w[0]), scene(w[1]), String::new()))
    }
    v.push((scene("vesper_wakes"), scene("flame_root"), "an offering".into()));
    v.sort();
    v.dedup();
    v
}
/// The longer stories, without giving away how they end.
pub(super) fn threads() -> String {
    let all = leads();
    let mut o = String::from(
        "What leads to what, who is in it, and where it happens. The pictures are drawn from the game's own scripts. Round boxes are scenes, which start by themselves; square ones are jobs, which are yours to do.\n\n## Thirty years ago\n\nEverything in the game comes out of one night.\n\n```mermaid\nflowchart TD\n",
    );
    for (a, b, how) in [
        ("mine[The mine floods, and the Gloam comes up behind the water]", "isolde[Isolde goes down with a small lamp]", ""),
        ("isolde", "miners[Seventeen miners get out. Alder is the last]", ""),
        ("isolde", "door[She stays to hold the door. Everybody forgets her]", ""),
        ("mine", "out[Barnaby begs Odile to put out the Long Lantern]", "the town blames the light"),
        (
            "out",
            "margery[The Margery can't find the harbour. Joseph Varley sends his crew off and holds her away from the town]",
            "",
        ),
        ("margery", "sailor[Nettie buries a sailor with no name]", ""),
        ("margery", "conrad[In Saltreach, a boy of nine watches for a light]", ""),
        ("out", "quill[Margery Quill dies asking if the light is burning. Silas says that it is, and hides her will]", ""),
        ("quill", "oil[No money for oil. The street lamps go out one by one]", ""),
        ("out", "leave[Families leave: the Rudds, the Linds, the Marlows, Rufus]", ""),
        ("door", "odile[Only Odile and Vesper remember]", ""),
        ("odile", "you[She leaves the farm to you]", ""),
        ("conrad", "works[A man who builds lamps that never go out]", ""),
    ] {
        let _ = writeln!(o, "  {a} -->{} {b}", if how.is_empty() { String::new() } else { format!("|{how}|") });
    }
    o.push_str("```\n\n");
    let label = |k: &str| {
        let (kind, id) = k.split_once('_').unwrap();
        let clean = |s: &str| s.replace('"', "'");
        if kind == "s" {
            format!("{k}([\"{}\"])", clean(name(id)))
        } else {
            format!("{k}[\"{}\"]", clean(&sim::errand::errand(id).title))
        }
    };
    let arcs: [(&str, &str, &[&str]); 4] = [
        (
            "The Lantern",
            "The main story. Each flame wants an offering, and gives back a piece of that night.",
            &["s_vesper_wakes", "s_isolde"],
        ),
        (
            "Mr Varley, and what Silas kept",
            "One story runs into the other. They can be finished before or after the Lantern is lit.",
            &["s_varley_comes"],
        ),
        ("The Keepers Below", "Begins when you walk into the temple, under the sixtieth floor.", &["s_temple_found"]),
        (
            "Ten years",
            "The town's own story. Barnaby's letter starts it, a few weeks in.",
            &["s_letter", "s_the_road", "s_barnaby_steps_down", "s_drought", "s_send_off"],
        ),
    ];
    let mut drawn: Vec<String> = vec![];
    for (title, about, roots) in arcs {
        let mut in_it: Vec<String> = roots.iter().map(|r| r.to_string()).collect();
        let mut k = 0;
        while k < in_it.len() {
            let here = in_it[k].clone();
            for (a, b, _) in &all {
                for (x, y) in [(a, b), (b, a)] {
                    let other = arcs.iter().any(|c| c.0 != title && c.2.contains(&y.as_str()));
                    if *x == here && !other && !in_it.contains(y) && !drawn.contains(y) {
                        in_it.push(y.clone())
                    }
                }
            }
            k += 1
        }
        let _ = writeln!(o, "## {title}\n\n{about}\n\n```mermaid\nflowchart TD");
        for n in &in_it {
            let _ = writeln!(o, "  {}", label(n));
        }
        for (a, b, how) in all.iter().filter(|l| in_it.contains(&l.0) && in_it.contains(&l.1)) {
            let _ = writeln!(o, "  {a} -->{} {b}", if how.is_empty() { String::new() } else { format!("|{how}|") });
        }
        o.push_str("```\n\n");
        let _ = writeln!(o, "| | Where | Who |\n|---|---|---|");
        for n in &in_it {
            let (kind, id) = n.split_once('_').unwrap();
            if kind == "s" {
                let e = DATA.events.iter().find(|e| e.id == id).unwrap();
                let _ = writeln!(
                    o,
                    "| *{}* | {} | {} |",
                    name(id),
                    match stage(e) {
                        Some(MapId::LostOffice) => "Saltreach".into(),
                        Some(m) => place(m),
                        None => "[The mine](@/mine.md)".into(),
                    },
                    list(cast(e), who)
                );
            } else {
                let e = sim::errand::errand(id);
                let (v, at) = company(e);
                let _ = writeln!(o, "| [{}](@/notices.md#{id}) | {} | {} |", e.title, at.join(", "), list(v, who));
            }
        }
        o.push('\n');
        drawn.extend(in_it)
    }
    o.push_str("## Who is in what\n\nScenes in italics, jobs plain. Everybody also has ten chapters of their own, which are on their page.\n\n");
    table(
        &mut o,
        "Neighbour | Scenes | Jobs",
        (0..DATA.npcs.len()).map(|i| {
            format!(
                "{} | {} | {}",
                who(i),
                list(DATA.events.iter().filter(|e| cast(e).contains(&i)), |e| format!("*{}*", name(&e.id))),
                list(ERRANDS.iter().filter(|e| company(e).0.contains(&i)), |e| format!("[{}](@/notices.md#{})", e.title, e.id))
            )
        }),
    );
    o
}
