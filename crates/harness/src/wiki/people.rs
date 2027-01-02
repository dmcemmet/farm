//! The neighbours: an index, a page each, and how to get on with them.
use super::*;
use sim::life::Doing;
use sim::tale::*;

pub(super) fn everybody() -> String {
    let d = &DATA.npcs;
    let mut o = format!(
        "{} people. ♥ marks the {} who can be courted. Nine of them don't live here until [something has been mended](@/rebuilding.md), Vesper shows herself on the third morning, and Isolde comes home at the end of the story.\n\n",
        d.len(),
        d.iter().filter(|n| n.romance).count()
    );
    table(
        &mut o,
        "| Name | What they do | Birthday | Loves",
        d.iter().enumerate().map(|(i, n)| {
            format!(
                "{} | **{}**{} | {} | {} {} | {}",
                img(&format!("people/{}", n.id), "", 64),
                who(i).replace(&n.first, &n.name),
                if n.romance { " ♥" } else { "" },
                n.role,
                SEASONS[n.birthday.0],
                n.birthday.1,
                list(&n.loves, |i| pic(*i))
            )
        }),
    );
    o.push_str("## Families and households\n\n");
    let mut homes: Vec<(MapId, Vec<usize>)> = vec![];
    for (i, n) in d.iter().enumerate() {
        let m = home_of(n);
        match homes.iter_mut().find(|h| h.0 == m) {
            Some(h) => h.1.push(i),
            None => homes.push((m, vec![i])),
        }
    }
    table(&mut o, "House | Who lives there", homes.iter().map(|(m, v)| format!("{} | {}", place(*m), list(v, |i| who(*i)))));
    o.push_str("## Passing through\n\nThese turn up in the story and don't stay: ");
    let mut names: Vec<_> = sim::event::STRANGERS.iter().map(|s| s.1).collect();
    names.dedup();
    let _ = writeln!(o, "{}.\n", list(&names, |s| s.to_string()));
    o.push_str(
        "### The lodgers at the inn\n\nOnce [the man with two swords](@/story.md) has done what he came for, Torsten and Morwen live at the inn until the \
         next spring.\n\nTorsten has breakfast and supper at the corner table, and walks the Whisperwood by day. About one day in three he goes down \
         [the mine](@/mine.md), and you can run into him there. For a price he'll go down with you for a day: talk to him. People like him, but they'd \
         rather not stand too close.\n\nMorwen sits at the same table. On dry mornings he shows her the town, and in the afternoon she's at the playground. \
         Everybody says good morning to her. Each of them has evenings when there's something they want to tell you, a week or so apart.\n\n",
    );
    table(
        &mut o,
        "Something new to Morwen | What she makes of it",
        sim::stay::SIGHTS
            .iter()
            .zip(["The postbox", "A bicycle", "The pump", "The fountain", "The notice board", "The slide"])
            .map(|(s, n)| {
                let t = s.2.replace("[happy]", "");
                format!("{n} | {t}")
            }),
    );
    o
}
fn home_of(n: &NpcDef) -> MapId {
    map(n.home.split('.').next().unwrap())
}

pub(super) fn friendship() -> String {
    let h = sim::npc::HEARTS;
    let mut o = String::from("Nobody can be offended for good, and nobody minds if you skip a conversation. Friendship only drops if you hand somebody a thing they dislike.\n\n## Ten hearts\n\n");
    table(
        &mut o,
        &format!("Hearts | {}", (1..=10).map(|n| n.to_string()).collect::<Vec<_>>().join(" | ")),
        [format!("Points | {}", h.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" | "))],
    );
    o.push_str("## What earns points\n\n");
    let rows: [(&str, &str); 11] = [
        ("Meeting somebody", "20"),
        ("The first talk of the day", "8 (12 with the perk Good Company)"),
        ("A gift they love", "40"),
        ("A gift they like", "20"),
        ("A gift they don't mind", "5"),
        ("A gift they dislike, or hate", "-8, or -15"),
        ("Any gift on their birthday", "four times as much, and never less than 20"),
        ("A request from the board", "30"),
        ("Standing a round at the inn", "12 with everybody there"),
        ("Dancing on a Friday", "10 with those nearby"),
        ("Their own story", "20 to 40 for each chapter"),
    ];
    table(&mut o, "What | Points", rows.iter().map(|(a, b)| format!("{a} | {b}")));
    o.push_str("One gift a day each. Silver, gold and lucent things count for 1.1, 1.25 and 1.5 times as much if they're liked or loved. ");
    o.push_str("Unless their page says otherwise, people like dishes, artisan goods, flowers, fruit and gems, and dislike ore, monster parts, compost and plain materials.\n\n");
    o.push_str("## Talking\n\nEverybody has at least a hundred things to say, depending on how well they know you, the season, the weather, the hour, the place and the year. Each of them also has a story in ten chapters, told over ten years. A chapter waits until the date below and until you're close enough, with at least three days between two of them, and then it waits for as long as you like.\n\n");
    table(&mut o, "Chapter | From | Hearts", (0..10).map(|k| format!("{} | {} | {}", k + 1, date(AFTER[k]), CLOSE[k])));
    o.push_str("## Courting\n\n");
    let _ = writeln!(o, "{} can be courted.\n", list(DATA.npcs.iter().enumerate().filter(|n| n.1.romance), |(i, _)| who(i)));
    let _ = writeln!(
        o,
        "1. Single neighbours stop at eight hearts until you're a couple. Each has a scene of their own at two hearts and another at six.\n2. Once somebody is at six hearts, Mina stocks the {}. Give it at seven hearts or more.\n3. At ten hearts, give them a {} from Zephyrine's cart ({}g). Your farmhouse needs to have been made bigger once.\n4. Choose the day: in three days, a week or two weeks. If you need longer, talk to them twice in a day and ask. The wedding starts when you're on the farm or in the town between 7:00 and 20:00, and never on a festival.\n\n### Evenings out\n\nTalk to your sweetheart, or the one you married, a second time in the same day, before 19:00, and you can ask if they're free. They'll be waiting from 18:00 to 23:00: on the pier, in the clearing in the Whisperwood, at the lookout on Hollow Ridge, in the tea room, or on your porch. Only the tea room will do in the rain, and the clearing and the porch are too cold in winter. An evening out is worth 60 points, and there have to be two nights between one and the next. If you don't turn up, nobody minds.\n\n### Married\n\nThey move in, and bring one thing of their own, which you can put where you like. On Mondays, Wednesdays, Thursdays and Fridays they go to work as they always did. They're at the inn on Friday night, see their own people on Sunday afternoon, and sleep at home. Every morning they'll have done something: watered up to 24 plants, been round the animals, or left something in your bag. Once a year, on the day, be at home after 18:00 for supper, and you'll have 5 more stamina for good.\n",
        pic(it("bouquet")),
        pic(it("moth_pendant")),
        *village::PENDANT
    );
    o
}

/// When a list of tags holds, in words.
fn when(tags: &[String]) -> String {
    let full = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    list(tags, |t| {
        let day = DAYS.iter().position(|d| d.eq_ignore_ascii_case(t)).map(|i| format!("{}s", full[i]));
        let season = SEASONS.iter().find(|s| s.eq_ignore_ascii_case(t)).map(|s| format!("in {s}"));
        day.or(season).unwrap_or_else(|| match t.as_str() {
            "lit" => "once the Lantern is lit".into(),
            t if t.starts_with("f.") => "once they've met again".into(),
            t if t.starts_with('y') => format!("in year {}", &t[1..]),
            t => panic!("wiki: outing tag {t}"),
        })
    })
}
fn doing(d: Doing) -> &'static str {
    match d {
        Doing::Fish => "fishing",
        Doing::Tend => "gardening",
        Doing::Chat => "talking",
        Doing::Gather => "gathering herbs",
        Doing::Picnic => "a picnic",
        Doing::Read => "reading",
        Doing::Catch => "playing catch",
        Doing::Kite => "flying a kite",
        Doing::Paint => "painting",
        Doing::Skim => "skimming stones",
        Doing::Strum => "playing music",
        Doing::Dance => "dancing",
        Doing::Keys => "at the piano",
        Doing::Pipe => "playing a reed pipe",
        Doing::Spyglass => "watching the stars",
        d => panic!("wiki: nothing to call {d:?}"),
    }
}

/// Somebody's page: who they are, what they like, where they go, and their story.
pub(super) fn person(i: usize) -> String {
    let (n, v) = (&DATA.npcs[i], &VOICES[i]);
    let mut o = format!("{}\n\n", img(&format!("people/{}", n.id), &n.first, 192));
    let intro = n.lines.iter().find(|l| l.0 == "intro").unwrap_or_else(|| panic!("{} says nothing", n.id));
    let _ = writeln!(o, "> {}\n\n{}\n", sim::npc::split_mood(&intro.1).1, words::find(&words::PEOPLE, &n.id));
    let arrives = sim::works::SITES.iter().chain(&sim::reed::REED).find(|s| s.folk.contains(&n.id.as_str()));
    let mut facts = vec![
        format!("**Work** | {}", n.role),
        format!("**Birthday** | {} {}", SEASONS[n.birthday.0], n.birthday.1),
        format!("**Home** | {}", place(home_of(n))),
        format!("**Can be courted** | {}", if n.romance { "yes" } else { "no" }),
    ];
    if let Some(s) = arrives {
        facts.push(format!("**Moves in** | once [{}](@/rebuilding.md) is mended", s.title))
    }
    if let Some(s) = village::SHOPS.iter().find(|s| s.2 == n.id) {
        facts.push(format!("**Shop** | [{}](@/shops.md)", map(s.1).title()))
    }
    o.push_str(&format!("| | |\n|---|---|\n{}\n\n", facts.iter().map(|f| format!("| {f} |")).collect::<Vec<_>>().join("\n")));

    o.push_str("## Gifts\n\n");
    table(
        &mut o,
        "Loves | Likes | Dislikes | Hates",
        [[&n.loves, &n.likes, &n.dislikes, &n.hates]
            .map(|v| v.iter().map(|i| pic(*i)).collect::<Vec<_>>().join("<br>"))
            .join(" | ")],
    );
    o.push_str("[How everyone else's tastes run](@/friendship.md).\n\n");

    o.push_str("## Their day\n\n");
    if n.sched.len() == 1 && n.sched[0].1.len() == 1 {
        let _ = writeln!(o, "Always to be found at {}.\n", spot(&n.sched[0].1[0].1));
    } else {
        table(
            &mut o,
            "When | Where",
            n.sched.iter().map(|(k, v)| {
                let k = match k.as_str() {
                    "default" => "Most days".to_string(),
                    "rain" => "Rain, or heavy snow".into(),
                    "bakery" => "After moving into the bakery".into(),
                    "listening" => "Thursdays, once she has a seat in the Hush".into(),
                    "lessons" => "Wednesdays, once the town has met her and the school is open".into(),
                    "bandstand" => "Sundays, once there's a bandstand".into(),
                    k => when(&[k.to_string()]).replace("in ", ""),
                };
                format!("{k} | {}", list(v, |(t, s)| format!("**{}** {}", clock(*t), spot(s))).replace(", **", "<br>**"))
            }),
        );
        if matches!(n.id.as_str(), "liss" | "joan") {
            o.push_str("On Fridays, from about six, she's [at the inn](@/inn.md) instead.\n\n")
        } else if !matches!(n.id.as_str(), "vesper" | "zephyrine" | "dot" | "gus" | "hobb" | "wil") {
            o.push_str("From about six they may be [at the inn](@/inn.md) instead, and on Fridays they certainly are.\n\n")
        }
    }
    let mut out: Vec<(String, String)> = vec![];
    for g in OUTINGS.iter().filter(|g| g.who.contains(&i)) {
        let with = list(g.who.iter().filter(|w| **w != i), |w| who(*w));
        let what = format!("{} with {with}, {}", doing(g.doing), spot(&g.spot));
        let t = format!("{}, {} to {}", when(&g.tags), clock(g.from), clock(g.to));
        out.push((t, what))
    }
    if !out.is_empty() {
        o.push_str("Time off with friends:\n\n");
        for (t, what) in out {
            let _ = writeln!(o, "- {t}: {what}");
        }
        o.push('\n')
    }

    let mut about: Vec<(usize, usize)> = (0..DATA.npcs.len())
        .map(|k| {
            (
                v.quick.iter().filter(|q| q.about.contains(&k)).count()
                    + v.tales.iter().filter(|t| t.about.contains(&k)).count() * 2,
                k,
            )
        })
        .filter(|a| a.0 > 2)
        .collect();
    about.sort_by_key(|a| (std::cmp::Reverse(a.0), a.1));
    if !about.is_empty() {
        let _ = writeln!(o, "Talks most about {}.\n", list(about.iter().take(5), |a| who(a.1)));
    }

    o.push_str("## Their story\n\n");
    table(
        &mut o,
        "| Chapter | | From | Hearts",
        v.tales.iter().enumerate().map(|(k, t)| {
            format!(
                "{} | **{}** | {} | {}{} | {}",
                k + 1,
                t.title,
                t.note,
                date(AFTER[k].max((t.year - 1) * 112)),
                if t.lit { ", once the Lantern is lit" } else { "" },
                CLOSE[k]
            )
        }),
    );
    let mine: Vec<_> = DATA
        .events
        .iter()
        .filter(|e| e.conds.iter().any(|c| c[0] == "hearts" && c[1].starts_with(&format!("{}:", n.id))))
        .collect();
    if !mine.is_empty() {
        o.push_str("### Scenes\n\n");
        table(&mut o, "Scene | When | What happens", mine.iter().map(|e| story::scene_row(e)));
    }
    let jobs: Vec<_> = sim::errand::ERRANDS.iter().filter(|e| e.giver == i).collect();
    if !jobs.is_empty() {
        o.push_str("### Notices\n\n");
        for e in jobs {
            let _ = writeln!(o, "- [{}](@/notices.md#{}): {}", e.title, e.id, e.legs[0].journal);
        }
        o.push('\n')
    }
    let teaches: Vec<_> =
        DATA.recipes.iter().filter(|r| matches!(r.unlock, Unlock::Heart(k, _) | Unlock::Gift(k, _) if k == i)).collect();
    if !teaches.is_empty() {
        o.push_str("### Teaches you\n\n");
        for r in teaches {
            let _ = match r.unlock {
                Unlock::Heart(_, h) => writeln!(o, "- {} at {h} hearts", pic(r.out)),
                Unlock::Gift(_, k) => writeln!(o, "- {}, when you bring a {}", pic(r.out), pic(k)),
                _ => continue,
            };
        }
        o.push('\n')
    }
    o
}
