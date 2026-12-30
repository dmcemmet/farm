//! The story, its scenes, the quests and the neighbours' notices.
use super::*;
use sim::errand::{Step, BOARDS, ERRANDS};
use sim::tale::Beat;

fn told(id: &str) -> &'static (&'static str, &'static str, &'static str) {
    words::SCENES.iter().chain(&words::LATE).find(|s| s.0 == id).unwrap_or_else(|| panic!("wiki: scene {id} isn't described"))
}
pub(super) fn name(id: &str) -> &'static str {
    told(id).1
}
/// What a scene waits for, in words.
pub(super) fn when(e: &EventDef) -> String {
    if e.manual {
        return match e.id.as_str() {
            "arrival" => "at the very start".into(),
            "isolde" => "when the Gloam is beaten".into(),
            "wedding" => "when the day comes".into(),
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
            "seen" => format!("after *{}*", name(a)),
            "flag" => match a {
                "vesper_met" => "after meeting Vesper".into(),
                "arrived" => continue,
                "isolde_free" => format!("after *{}*", name("isolde")),
                "lantern_lit" => "once the Lantern is lit".into(),
                "works_begun" => "once the village has begun its repairs".into(),
                "varley_over" => format!("after *{}*", name("varley_vote")),
                a if a.starts_with("did_") => format!("after *{}*", sim::errand::errand(&a[4..]).title),
                _ => {
                    let s = a.strip_prefix("built_").and_then(sim::works::site).unwrap_or_else(|| panic!("wiki: flag {a}"));
                    format!("once *{}* is finished", s.title)
                }
            },
            "noflag" if a == "lantern_lit" => "before the Lantern is lit".into(),
            "season" => format!("in {}{}", a[..1].to_uppercase(), &a[1..]),
            "day>=" if a.parse::<u32>().unwrap() < 10 => format!("from day {a}"),
            "day>=" => format!("from the {a}th"),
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
    format!("**{}** | {} | {}", name(&e.id), when(e), told(&e.id).2)
}

pub(super) fn story() -> String {
    let mut o = String::from(
        "![Lantern Head](../img/town_lantern.png)\n\n## What happened\n\nOdile and Isolde Vane kept the Long Lantern, the lighthouse on the headland, together. Thirty years ago the mine flooded, and the **Gloam**, a dark made of everything the village couldn't bear, came up behind the water. Isolde walked down with a lamp as everyone else ran up. She got seventeen miners out, and then turned back to hold the door shut.\n\nThe village thought the light had called the flood. Barnaby, the young mayor, begged Odile to put it out, and she did. With the light gone came the forgetting. Nobody remembered that Isolde had ever lived, except Odile and a moth called Vesper. Odile kept the farm alone for thirty years, and then left it to you.\n\n## The four flames\n\nEach flame you bring back returns a piece of that night. Leave the offering at the shrine in the [Whisperwood](@/places.md#forest). Nothing here has a time limit.\n\n",
    );
    table(
        &mut o,
        "Flame | The shrine asks for | What comes back",
        sim::town::OFFERS.iter().map(|f| format!("{} | {} | {}", pic(it(f.flame)), needs(f.items), told(f.event).2)),
    );
    o.push_str("Then carry all four down to the hundredth floor of [the mine](@/mine.md), and go into the village after six in the evening. The Gloam is grief that nobody would share, and that's how it ends: *share the dark, and it's small.*\n\n");
    o.push_str("![The flood](../img/cut_flood.png)\n\n## Every scene\n\nBe in the right place at the right time and they start by themselves. They wait as long as it takes, except for the two marked *before the Lantern is lit*.\n\n");
    let has = |e: &EventDef, k: &str| e.conds.iter().any(|c| c[0] == k);
    let flag = |e: &EventDef, f: &str| e.conds.iter().any(|c| c.get(1).is_some_and(|a| a.starts_with(f)));
    let heading = |e: &EventDef| {
        if e.id.starts_with("varley") {
            "The matter of Mr Varley"
        } else if has(e, "hearts") {
            "People"
        } else if flag(e, "built_") {
            "The village mended"
        } else if e.id == "the_night" || has(e, "after") || has(e, "seen") || has(e, "ch") {
            "Ten years"
        } else if matches!(e.id.as_str(), "wedding" | "meteor" | "aurora" | "gloam_night" | "isolde_visit" | "year3") {
            "Now and then"
        } else {
            "The Lantern"
        }
    };
    let about = [
        ("The Lantern", "The main story, in order."),
        ("The matter of Mr Varley", "A man with a plan for the village, and what comes of it. Each scene opens a small job, and the job opens the next scene."),
        ("Ten years", "The village's own story goes on for ten years after you arrive."),
        ("People", "At so many hearts."),
        ("The village mended", "One for each job, the next time you pass by day."),
        ("Now and then", "A few that belong to no one in particular."),
    ];
    let mut n = 0;
    for (h, t) in about {
        let v: Vec<_> = DATA.events.iter().filter(|e| heading(e) == h).collect();
        n += v.len();
        let _ = writeln!(o, "### {h}\n\n{t}\n");
        table(&mut o, "Scene | When | What happens", v.into_iter().map(scene_row));
    }
    assert_eq!(n, DATA.events.len());
    o.push_str("Everybody in the village also has [ten chapters of their own](@/villagers.md).\n");
    o
}

pub(super) fn quests() -> String {
    let mut o = String::from("They're kept in the journal, and pay when they're done. Each also earns 20 renown.\n\n");
    for (h, t, pick) in [
        ("The story", "One leads to the next.", (|q: &QuestDef| q.story) as fn(&QuestDef) -> bool),
        ("First steps", "These come up over the first week, and once the mine is open.", |q| {
            !q.story && !q.id.starts_with("work_") && q.id != "varley"
        }),
        ("The matter of Mr Varley", "It begins in the square, in the first spring.", |q| q.id == "varley"),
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
        Step::Count(..) => String::new(),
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
            _ if n == "f.varley_named" => format!("after *{}*", name("varley_stone")),
            _ if n == "f.lantern_lit" || n == "lit" => "once the Lantern is lit".into(),
            _ => match n.strip_prefix("w.").and_then(sim::works::site) {
                Some(s) => format!("once *{}* is finished", s.title),
                None => panic!("wiki: notice waits for {n}"),
            },
        })
        .collect();
    v.join(", ")
}
pub(super) fn notices() -> String {
    let mut o = format!(
        "{} small jobs, each growing out of somebody's own story. A card stays up until you take it, a job waits until you've done it, and leaving either alone costs nothing. A board shows {} at a time.\n\n![A notice board](../img/ui_notices.png)\n\n",
        ERRANDS.len(),
        sim::errand::PINS
    );
    for (b, title) in BOARDS.into_iter().chain([("-", "The matter of Mr Varley")]) {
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
