use harness::*;
use std::sync::Mutex;

const HELP: &str = "harness <command> [name..]
  shots     write pictures of scenes to out/shots
  golden    compare scenes with crates/harness/goldens; --bless accepts the current look
  play      scripted sessions with keyboard, mouse, touchpad and controller
  checks    checks on the artwork and layout
  gpu       compare the graphics card with the reference renderer
  bot       random input; --seeds N --frames N
  power     what the game costs to run
  overdraw  how many times each pixel is painted, scene by scene; names draw maps to out/overdraw
  docs      rewrite docs/wiki and docs/img from the game
  words     the English of a data file, laid out for translating: words talk/maren.txt
  polish    the scenes in Polish, to out/polish, and whatever is still in English
  swings    every tool's swing, frame by frame, to out/swings.png
  hands     carrying and eating, each way, to out/hands.png
  film      lay the shots of a story scene out on a sheet in out/film
  fight     how hard the mine is, floor by floor and weapon by weapon
  blows     frames of fighting to out/blows, for the weapons and monsters named
  furniture, crops, doors    sheets for checking the art
  live      somebody plays by themselves for a while; --days, --seeds, --goal \"gold 2000\", --polish, --tell
  all       everything except shots, docs and the sheets";

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut pat = vec![];
    let mut it = a.iter().skip(1);
    while let Some(s) = it.next() {
        if s == "--seeds" || s == "--frames" {
            it.next();
        } else if !s.starts_with("--") {
            pat.push(s.clone())
        }
    }
    let opt = |k: &str, d: usize| a.iter().position(|s| s == k).and_then(|i| a.get(i + 1)?.parse().ok()).unwrap_or(d);
    let want = |n: &str| pat.is_empty() || pat.iter().any(|p| n.contains(p.as_str()));
    let bless = a.iter().any(|s| s == "--bless");
    let mut bad = 0;
    match a.first().map(|s| s.as_str()).unwrap_or("") {
        "shots" => {
            std::fs::create_dir_all("out/shots").unwrap();
            each(&want, |n, f| {
                let r = f();
                r.picture().save_png(format!("out/shots/{n}.png").as_ref(), 1).unwrap();
                println!(
                    "{n}: {} world + {} interface quads, atlas {:.0}%",
                    r.g.frame.world.len(),
                    r.g.frame.ui.len(),
                    r.g.atlas.used() * 100.0
                )
            })
        }
        "polish" => bad += polish(&want),
        "words" => {
            for n in &pat {
                print!("{}", sim::lang::sheet(n))
            }
        }
        "golden" => bad += goldens(&want, bless),
        "play" => bad += list(scenarios::ALL, &want),
        "checks" => bad += list(checks::ALL, &want),
        "gpu" => bad += card(&want),
        "bot" => bad += bots(opt("--seeds", 8), opt("--frames", 6000)),
        "live" => bad += live(&a),
        "power" => power(),
        "overdraw" => overdraw(&pat),
        "furniture" => {
            std::fs::create_dir_all("out").unwrap();
            furniture().save_png("out/furniture.png".as_ref(), 3).unwrap();
            println!("out/furniture.png")
        }
        "crops" => {
            std::fs::create_dir_all("out").unwrap();
            crops().save_png("out/crops.png".as_ref(), 2).unwrap();
            println!("out/crops.png")
        }
        "fight" => fight::report(),
        "blows" => {
            std::fs::create_dir_all("out/blows").unwrap();
            for n in &pat {
                fight::frames(n).save_png(format!("out/blows/{n}.png").as_ref(), 1).unwrap()
            }
        }
        "doors" => {
            std::fs::create_dir_all("out").unwrap();
            doors().save_png("out/doors.png".as_ref(), 2).unwrap();
            println!("out/doors.png")
        }
        "hands" => {
            std::fs::create_dir_all("out").unwrap();
            folk::hands().save_png("out/hands.png".as_ref(), 2).unwrap();
            println!("out/hands.png")
        }
        "swings" => {
            std::fs::create_dir_all("out").unwrap();
            swings::sheet().save_png("out/swings.png".as_ref(), 2).unwrap();
            swings::field().save_png("out/field.png".as_ref(), 2).unwrap();
            println!("out/swings.png out/field.png")
        }
        "works" => {
            std::fs::create_dir_all("out").unwrap();
            swings::works().save_png("out/works.png".as_ref(), 2).unwrap();
            println!("out/works.png")
        }
        "film" => {
            std::fs::create_dir_all("out/film").unwrap();
            std::thread::scope(|s| {
                for k in 0..4 {
                    let want = &want;
                    s.spawn(move || {
                        for (i, e) in sim::DATA.events.iter().enumerate() {
                            if i % 4 == k && want(&e.id) {
                                film(&e.id).save_png(format!("out/film/{}.png", e.id).as_ref(), 1).unwrap();
                                println!("out/film/{}.png", e.id)
                            }
                        }
                    });
                }
            })
        }
        "docs" => wiki::write().unwrap(),
        "all" => {
            bad += list(scenarios::ALL, &want)
                + list(checks::ALL, &want)
                + goldens(&want, false)
                + card(&want)
                + bots(8, 4000)
                + live(&a);
            power()
        }
        _ => {
            println!("{HELP}");
            return;
        }
    }
    if bad > 0 {
        println!("\n{bad} failed");
        std::process::exit(1)
    }
}
fn list(v: &[(&'static str, fn() -> Result<(), String>)], want: &(dyn Fn(&str) -> bool + Sync)) -> usize {
    let r = run_all(v, want);
    for (n, r) in &r {
        match r {
            Ok(()) => println!("ok    {n}"),
            Err(e) => println!("FAIL  {n}: {e}"),
        }
    }
    r.iter().filter(|r| r.1.is_err()).count()
}
fn polish(want: &(dyn Fn(&str) -> bool + Sync)) -> usize {
    use sim::lang;
    std::fs::create_dir_all("out/polish").unwrap();
    let left = Mutex::new(std::collections::BTreeMap::new());
    each(want, |n, f| {
        lang::set(lang::Lang::Polish, n.len() % 2 == 1);
        lang::watch();
        f().picture().save_png(format!("out/polish/{n}.png").as_ref(), 1).unwrap();
        for m in lang::missing() {
            left.lock().unwrap().entry(m).or_insert(n);
        }
    });
    let left = left.into_inner().unwrap();
    for (m, n) in &left {
        println!("{n}: {m:?}")
    }
    for p in lang::POLISH.problems.iter().take(300) {
        println!("{p}")
    }
    println!("{} words without Polish, {} slips in the catalogue", left.len(), lang::POLISH.problems.len());
    left.len() + lang::POLISH.problems.len()
}
fn goldens(want: &(dyn Fn(&str) -> bool + Sync), bless: bool) -> usize {
    let bad = Mutex::new(vec![]);
    std::fs::create_dir_all(golden::dir()).unwrap();
    std::fs::create_dir_all("out/golden").unwrap();
    each(want, |n, f| {
        if let Err(e) = golden::check(n, &f(), bless) {
            bad.lock().unwrap().push(e)
        }
    });
    let mut b = bad.into_inner().unwrap();
    b.sort();
    for e in &b {
        println!("FAIL  {e}")
    }
    println!("{} pictures {}", scenes::SCENES.iter().filter(|s| want(s.0)).count(), if bless { "blessed" } else { "compared" });
    b.len()
}
fn card(want: &dyn Fn(&str) -> bool) -> usize {
    let mut g = match parity::open() {
        Ok(g) => g,
        Err(e) => {
            println!("skip  no graphics adapter: {e}");
            return 0;
        }
    };
    println!("adapter: {} ({:?})", g.info.name, g.info.backend);
    let mut n = 0;
    for r in parity::run(&mut g, want) {
        match r {
            Ok(s) => println!("ok    {s}"),
            Err(e) => {
                n += 1;
                println!("FAIL  {e}")
            }
        }
    }
    n
}
fn bots(seeds: usize, frames: usize) -> usize {
    let v: Vec<_> = std::thread::scope(|s| {
        let h: Vec<_> = (0..seeds).map(|i| s.spawn(move || bot::mash(i as u64, frames))).collect();
        h.into_iter().enumerate().map(|(i, h)| h.join().unwrap_or_else(|_| Err(format!("seed {i} crashed")))).collect()
    });
    for r in &v {
        match r {
            Ok(s) => println!("ok    {s}"),
            Err(e) => println!("FAIL  {e}"),
        }
    }
    v.iter().filter(|r| r.is_err()).count()
}
/// `live --days 28 --seeds 2 --goal "gold 2000" --goal "met 20" [--polish] [--tell]`
fn live(a: &[String]) -> usize {
    use player::*;
    let num = |k: &str, d: u64| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)?.parse().ok()).unwrap_or(d);
    let goals: Result<Vec<_>, _> = a.windows(2).filter(|w| w[0] == "--goal").map(|w| Goal::read(&w[1])).collect();
    let goals = match goals {
        Ok(v) if v.is_empty() => ["day 14", "gold 600", "crops 15", "met 20", "friends 3", "scenes 6", "errands 1"]
            .map(|s| Goal::read(s).unwrap())
            .to_vec(),
        Ok(v) => v,
        Err(e) => {
            println!("{e}");
            return 1;
        }
    };
    let has = |k: &str| a.iter().any(|x| x == k);
    let (polish, tell) = (has("--polish"), has("--tell"));
    let (first, n, days) = (num("--seed", 1), num("--seeds", 1), num("--days", 14) as u32);
    let done: Vec<_> = std::thread::scope(|s| {
        let h: Vec<_> = (first..first + n)
            .map(|k| {
                let g = goals.clone();
                (k, s.spawn(move || live_report(k, days, g, polish, tell)))
            })
            .collect();
        h.into_iter().map(|(k, h)| h.join().unwrap_or_else(|_| (format!("seed {k} crashed"), 1))).collect()
    });
    for (s, _) in &done {
        println!("{s}")
    }
    done.iter().map(|d| d.1).sum()
}
fn live_report(seed: u64, days: u32, goals: Vec<player::Goal>, polish: bool, tell: bool) -> (String, usize) {
    let p = player::live(seed, days, goals, polish, tell);
    let bad = p.wrong.len() + p.goals.iter().filter(|g| !g.met(&p)).count();
    (format!("--- seed {seed}\n{}\n\n{}", p.diary.join("\n"), p.report()), bad)
}
fn power() {
    println!("\n| Situation | Updates/s | Pictures drawn/s | CPU per update | Longest | CPU load (one core) |\n|---|--:|--:|--:|--:|--:|");
    for c in power::report() {
        println!(
            "| {} | {:.0} | {:.0} | {:.2} ms | {:.1} ms | {:.1}% |",
            c.name,
            c.updates,
            c.shown,
            c.ms,
            c.worst,
            c.updates * c.ms / 10.0
        )
    }
    println!("\n| Walking into | Longest frame | Next longest |\n|---|--:|--:|");
    for (n, a, b) in power::entrances() {
        println!("| {n} | {a:.0} ms | {b:.1} ms |")
    }
}

/// How many times pixels are painted in every scene, heaviest first; for the scenes named, a map and the widest quads.
fn overdraw(pat: &[String]) {
    let todo: Vec<_> = scenes::SCENES.iter().filter(|s| pat.is_empty() || pat.iter().any(|p| p == s.0)).collect();
    let (at, rows) = (std::sync::atomic::AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some((name, f)) = todo.get(at.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let mut r = f();
                    let p = overdraw::of(&r);
                    if !pat.is_empty() {
                        std::fs::create_dir_all("out/overdraw").unwrap();
                        p.world.map().save_png(format!("out/overdraw/{name}.png").as_ref(), 3).unwrap();
                        p.ui.map().save_png(format!("out/overdraw/{name}-ui.png").as_ref(), 1).unwrap();
                        let mut o = String::new();
                        for (l, q) in [(&p.world, &r.g.frame.world), (&p.ui, &r.g.frame.ui)] {
                            for (n, none, i) in &l.worst {
                                let q = &q[*i];
                                o += &format!(
                                    "  {n} px, {none} empty: {}x{} at {},{} tint {:08x} flags {}\n",
                                    q.w, q.h, q.x, q.y, q.tint, q.flags
                                )
                            }
                        }
                        println!("{name}\n{o}")
                    }
                    let mut ms: Vec<f32> = (0..40)
                        .map(|_| {
                            let a = std::time::Instant::now();
                            r.step();
                            a.elapsed().as_secs_f32() * 1000.0
                        })
                        .collect();
                    ms.sort_by(f32::total_cmp);
                    rows.lock().unwrap().push((*name, p, r.g.frame.world.len(), r.g.frame.ui.len(), ms[20], ms[39]))
                }
            });
        }
    });
    let mut v = rows.into_inner().unwrap();
    v.sort_by(|a, b| b.1.each().total_cmp(&a.1.each()));
    println!("| Scene | Paints a screen pixel | World | laid | hidden | most | Lamps | Interface | most | Quads | CPU | worst |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for (n, p, w, u, ms, top) in &v {
        let l = &p.world;
        println!(
            "| {n} | {:.2} | {:.2} | {:.2} | {:.2} | {} | {:.2} | {:.2} | {} | {w}+{u} | {ms:.2} | {top:.2} |",
            p.each(),
            l.mean(&l.run),
            l.mean(&l.laid),
            l.hidden as f32 / l.run.len() as f32,
            l.most(),
            p.lamps.mean(&p.lamps.run),
            p.ui.mean(&p.ui.run),
            p.ui.most()
        )
    }
}

/// Every piece of indoor furniture side by side, wall things on a wall and the rest on boards.
fn furniture() -> art::canvas::Img {
    use art::{
        canvas::{rgb, tone, Img},
        room,
    };
    let mut kinds: Vec<(&str, u32, i32)> = vec![];
    for k in room::KINDS {
        let n = match *k {
            "bed" | "plant" => 5,
            "armchair" | "drawers" => 3,
            "portrait" => 7,
            "kitchen" | "pedestal" => 4,
            "basket" | "sidetable" | "desk" => 3,
            "crates" => 5,
            "table" => 4,
            _ => 1,
        };
        for v in 0..n {
            kinds.push((
                k,
                match *k {
                    "table" => [202, 302, 201, 101][v as usize] + v * 10000,
                    "counter" => 4,
                    "doorway" => 2,
                    _ => v,
                },
                0,
            ))
        }
    }
    let (cw, ch, per) = (72, 74, 9);
    let rows = (kinds.len() as i32 + per - 1) / per;
    let mut im = Img::new(cw * per, ch * rows);
    for (n, (k, v, _)) in kinds.iter().enumerate() {
        let (x0, y0) = (n as i32 % per * cw, n as i32 / per * ch);
        let hung = room::hung(k);
        for y in 0..ch {
            for x in 0..cw {
                im.set(
                    x0 + x,
                    y0 + y,
                    if x == 0 || y == 0 {
                        rgb(0x3a2c28)
                    } else if hung {
                        rgb(0xe8d8b0)
                    } else {
                        tone(rgb(0xb88a58), if y % 7 == 0 { -0.9 } else { 0.0 })
                    },
                )
            }
        }
        if let Some(s) = room::piece(k, *v, 0, 0, false, "cottage") {
            im.blit(&s, x0 + cw / 2 - s.w / 2, y0 + ch - 6 - s.h)
        }
    }
    let mut out = Img::new(im.w, im.h + 34 * 2);
    out.blit(&im, 0, 0);
    // the mine's lootables, shut and searched, in each stretch of it
    for b in 0..5 {
        for k in 0..3 {
            for o in 0..2 {
                out.blit(
                    &art::loot::cache(k, b, o == 1),
                    (b * 6 + k * 2 + o) as i32 * 21,
                    im.h + if b < 5 { 4 + (k as i32 % 2) * 32 } else { 0 },
                )
            }
        }
    }
    out
}

/// A story scene as a strip of stills: one for every line spoken, and one a second in between.
fn film(id: &str) -> art::canvas::Img {
    use art::canvas::Img;
    use game::input::Act;
    use sim::*;
    let e = DATA.events.iter().find(|e| e.id == id).unwrap();
    let get = |k: &str| e.conds.iter().find(|c| c[0] == k).map(|c| c[1].clone());
    let mut r = Rig::world(1, 9, 19.0);
    r.g.w.day = get("after")
        .and_then(|d| d.parse().ok())
        .unwrap_or_else(|| get("year>=").and_then(|y| y.parse::<u32>().ok()).unwrap_or(1) * 112 - 90);
    if let Some(h) = get("hour") {
        r.g.w.min = h.split('-').next().unwrap().parse::<f32>().unwrap() * 60.0 + 60.0
    }
    for f in ["lantern_lit", "vesper_met"] {
        r.g.w.flags.insert(f.into());
    }
    r.g.w.weather = Weather::Sun;
    r.g.w.start_event(id);
    let mut stills = vec![];
    let mut quiet = 0;
    for _ in 0..9000 {
        if r.g.w.scene.is_none() || stills.len() >= 80 {
            break;
        }
        if r.g.talk.is_some() {
            r.run(90);
            stills.push(r.picture());
            let was = r.g.talk.as_ref().map(|t| t.text.clone());
            for _ in 0..8 {
                if r.g.talk.as_ref().map(|t| t.text.clone()) == was {
                    r.tap(Act::Interact)
                }
            }
            quiet = 0;
        } else {
            r.step();
            quiet += 1;
            if quiet % 60 == 45 {
                stills.push(r.picture())
            }
        }
    }
    let (sw, sh) = (stills[0].w / 3, stills[0].h / 3);
    let mut out = Img::new((sw + 4) * 4, (sh + 4) * stills.len().div_ceil(4) as i32);
    for (k, p) in stills.iter().enumerate() {
        let (ox, oy) = (k as i32 % 4 * (sw + 4), k as i32 / 4 * (sh + 4));
        for y in 0..sh {
            for x in 0..sw {
                out.set(ox + x, oy + y, p.get(x * 3 + 1, y * 3 + 1))
            }
        }
    }
    out
}

/// Every front door with a tall man, a woman and a child beside it, to see that they would all fit through.
fn doors() -> art::canvas::Img {
    use art::{
        canvas::{rgb, Img},
        chars::{sprite, Pose},
    };
    let look = |id: &str| sim::DATA.npcs[sim::data::npc_ix(id).unwrap()].look.clone();
    let kinds = [
        "farmhouse",
        "inn",
        "store",
        "museum",
        "clinic",
        "smithy",
        "carpenter",
        "ranch",
        "manor",
        "tearoom",
        "school",
        "harbour",
        "netloft",
        "gablehouse",
        "bakery",
        "lamphouse",
        "postoffice",
        "beachhut",
        "witchhut",
        "hermitage",
        "coop",
        "barn",
    ];
    let mut out = Img::new(232 * 5, 186 * 5);
    out.rect(0, 0, out.w, out.h, rgb(0x86a868));
    for (k, kind) in kinds.iter().enumerate() {
        let (ox, base) = (k as i32 % 5 * 232 + 4, k as i32 / 5 * 186 + 168);
        let im = art::build::building(kind, 0, 1, false).unwrap().0;
        out.blit(&im, ox, base - im.h);
        let door = ox
            + 8
            + match *kind {
                "inn" => 5,
                "manor" => 6,
                "coop" | "tearoom" => 2,
                "store" | "clinic" | "postoffice" => 1,
                "netloft" | "gablehouse" | "lamphouse" | "bakery" | "witchhut" | "hermitage" | "barn" => 3,
                _ => 4,
            } * 16
            + 8;
        for (id, dx) in [("maren", 24), ("bram", 0), ("finn", -22)] {
            if id == "bram" && k % 2 == 0 {
                continue;
            }
            let s = sprite(&look(id), sim::Dir::Down, Pose::Walk(0));
            out.blit(&s, door + dx - s.w / 2, base + if id == "bram" { 2 } else { 6 } - s.h)
        }
    }
    out
}

/// Every crop: how it grows, the four ways it can turn out, and its icons.
fn crops() -> art::canvas::Img {
    use art::canvas::{rgb, Img};
    let all = &sim::DATA.crops;
    let rows = (all.len() as i32 + 1) / 2;
    let mut out = Img::new(620, rows * 38);
    out.rect(0, 0, out.w, out.h, rgb(0x8a6448));
    for (k, c) in all.iter().enumerate() {
        let (ox, y) = (k as i32 / rows * 310 + 4, k as i32 % rows * 38);
        let n = c.stages.len();
        out.blit(&art::items::icon(c.item), ox, y + 18);
        out.blit(&art::items::icon(c.seeds), ox + 18, y + 18);
        for st in 0..=n {
            out.blit(&art::crops::crop(&c.form, c.item.key(), st, n, st == n, false, c.a, c.b, 0), ox + 40 + st as i32 * 22, y)
        }
        for v in 0..8 {
            out.blit(
                &art::crops::crop(&c.form, c.item.key(), n, n, true, false, c.a, c.b, [0, 1, 2, 3, 2, 0, 3, 1][v as usize]),
                ox + 170 + v * 16,
                y + 1,
            )
        }
    }
    out
}
