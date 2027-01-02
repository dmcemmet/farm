//! Checks on the pictures themselves.
use crate::*;
use std::collections::HashMap;

type Res = Result<(), String>;
fn same(v: impl Iterator<Item = (String, Img)>, least: usize) -> Res {
    let mut seen: HashMap<Vec<u32>, String> = HashMap::new();
    for (n, m) in v {
        let on = m.px.iter().filter(|p| **p >> 24 != 0).count();
        if on < least {
            return Err(format!("{n} is nearly empty ({on} pixels)"));
        }
        if let Some(o) = seen.insert(m.px, n.clone()) {
            return Err(format!("{n} looks exactly like {o}"));
        }
    }
    Ok(())
}
/// Rules about the pictures: what it is, and what finds out.
pub const ALL: &[(&str, fn() -> Res)] = &[
    ("holes only ever open in roofs", || {
        for (k, v, empty) in [
            ("coop", 1, true),
            ("barn", 1, true),
            ("farmhouse", 0, false),
            ("farmhouse", 1, false),
            ("farmhouse", 2, false),
            ("tearoom", 0, true),
            ("school", 0, true),
            ("netloft", 0, true),
            ("gablehouse", 0, true),
            ("museum", 0, false),
            ("harbour", 0, false),
        ] {
            let mask = art::build::roof_mask(k, v).unwrap();
            let im = art::ruin::ruined(k, v, 0, false, empty).unwrap();
            let dark: Vec<usize> = (0..im.px.len()).filter(|i| im.px[*i] == 0xff1c_161c).collect();
            if let Some(i) = dark.iter().find(|i| !mask[**i]) {
                return Err(format!("{k}: a hole at {},{} is not on the roof", *i as i32 % im.w, *i as i32 / im.w));
            }
            if empty && dark.is_empty() {
                return Err(format!("{k}: a ruin with a sound roof"));
            }
        }
        Ok(())
    }),
    ("every item has its own icon", || {
        same(
            DATA.items
                .iter()
                .filter(|i| !i.id.starts_with("note") && !i.id.ends_with("letter"))
                .map(|i| (i.id.clone(), art::items::icon(sim::data::it(&i.id)))),
            12,
        )
    }),
    ("item descriptions don't repeat themselves", || {
        let w = sim::World::new(1, "Robin", "Wickfield", Default::default());
        for i in &DATA.items {
            let (_, t) = game::ui::describe(&sim::Stack::new(sim::data::it(&i.id), 2), &w);
            let t = t.to_lowercase();
            let mut said = std::collections::HashSet::new();
            for l in t.split(['.', '\n']).map(str::trim).filter(|l| !l.is_empty()) {
                if !said.insert(l) {
                    return Err(format!("{} says '{l}' twice", i.id));
                }
            }
            for k in ["spring", "summer", "fall", "winter", " days", "stamina", "sells", "eat"] {
                // "ready in 9 days, then every 4 days" is two different facts
                let most = if k == " days" { 2 } else { 1 };
                if t.split(k).count() - 1 > most {
                    return Err(format!("{} mentions '{}' more than it needs to: {t}", i.id, k.trim()));
                }
            }
        }
        Ok(())
    }),
    ("every neighbour has their own face", || {
        same(DATA.npcs.iter().map(|n| (n.id.clone(), art::bust::portrait(&n.look, "", 1))), 2500)
    }),
    ("every mood shows", || {
        for n in &DATA.npcs {
            same(
                ["", "happy", "sad", "angry", "surprised", "love"]
                    .iter()
                    .map(|m| (format!("{} {m}", n.id), art::bust::portrait(&n.look, m, 1))),
                2500,
            )?
        }
        Ok(())
    }),
    ("every neighbour has their own sprite", || {
        same(DATA.npcs.iter().map(|n| (n.id.clone(), art::chars::sprite(&n.look, Dir::Down, art::chars::Pose::Walk(0)))), 200)
    }),
    ("portraits fill their frame", || {
        for n in &DATA.npcs {
            let p = art::bust::portrait(&n.look, "", 1);
            let low = (0..96).filter(|x| p.get(*x, 95) >> 24 > 128).count();
            if low < 30 {
                return Err(format!("{} floats: {low} px at the base", n.id));
            }
        }
        Ok(())
    }),
    ("the interface stays on screen", || {
        let bad = std::sync::Mutex::new(vec![]);
        each(
            &|n| {
                n.starts_with("menu")
                    || n.starts_with("ui_")
                    || n.starts_with("title")
                    || n.starts_with("deck")
                    || n.starts_with("controls")
                    || n == "talk"
                    || n == "small_window"
            },
            |n, f| {
                let r = f();
                let fr = &r.g.frame;
                for q in &fr.ui {
                    let (x, y, w, h) = (q.x as i32, q.y as i32, q.w as i32, q.h as i32);
                    if w >= fr.uw || x + w <= 0 || y + h <= 0 || x >= fr.uw || y >= fr.uh {
                        continue;
                    }
                    let over = [-(q.x as i32), -(q.y as i32), q.x as i32 + q.w as i32 - fr.uw, q.y as i32 + q.h as i32 - fr.uh]
                        .into_iter()
                        .max()
                        .unwrap();
                    if over > 6 {
                        bad.lock().unwrap().push(format!("{n}: {}x{} at {},{} on {}x{}", q.w, q.h, q.x, q.y, fr.uw, fr.uh));
                        break;
                    }
                }
            },
        );
        let b = bad.into_inner().unwrap();
        if b.is_empty() {
            Ok(())
        } else {
            Err(b.join("; "))
        }
    }),
    ("nothing turns round as the view moves", || {
        let mut r = Rig::world(1, 9, 11.0).at(sim::MapId::Farm, 30, 24, sim::Dir::Down);
        // the birds and beasts are at home when it rains
        r.g.w.weather = sim::Weather::Rain;
        r.run(2);
        // which way round each thing stood when it was last seen, by its picture and its place in the world
        let mut way: HashMap<(i16, i16, i16, i16, i32, i32), bool> = HashMap::new();
        for i in 0..240 {
            let k = i as f32;
            (r.g.w.p.x, r.g.w.p.y) = (420.0 + k * 3.0, 330.0 + (k * 0.11).sin() * 90.0);
            // an insect turns round when it likes
            r.g.w.swarm.bugs.clear();
            r.g.view.reset();
            r.step();
            let (cx, cy) = r.g.view.world_to_screen(&r.g.frame, 0.0, 0.0);
            for q in r.g.frame.world.iter().filter(|q| q.w > 8 && q.w < 24 && q.h < 24) {
                let at = (q.sx, q.sy, q.w, q.h, q.x as i32 - cx, q.y as i32 - cy);
                let left = q.flags & 2 != 0;
                if *way.entry(at).or_insert(left) != left {
                    return Err(format!("the thing at {},{} was mirrored, {}x{} in frame {i}", at.4, at.5, at.2, at.3));
                }
            }
        }
        if way.len() < 200 {
            return Err(format!("only {} things seen", way.len()));
        }
        Ok(())
    }),
    ("wild things live everywhere and run from you", || {
        for (map, x, y, want) in [
            (sim::MapId::Farm, 47, 23, "rabbit"),
            (sim::MapId::Town, 40, 30, "squirrel"),
            (sim::MapId::Forest, 40, 30, "frog"),
            (sim::MapId::Beach, 30, 12, "crab"),
            (sim::MapId::Mountain, 30, 30, "rabbit"),
        ] {
            // not every day, but within a week or two
            let found = (1..15).find_map(|day| {
                let mut r = Rig::world(0, day, 11.0).at(map, x, y, sim::Dir::Down);
                r.g.w.weather = sim::Weather::Sun;
                r.run(2);
                let b = r.g.view.fauna().iter().find(|b| b.0 == want).copied()?;
                Some((r, b))
            });
            let Some((mut r, b)) = found else { return Err(format!("no {want} on the {map:?}")) };
            (r.g.w.p.x, r.g.w.p.y) = (b.1 as f32 + 4.0, b.2 as f32 + 4.0);
            r.g.view.reset();
            r.run(3);
            if !r.g.view.fauna().iter().any(|a| (a.0, a.1, a.2, a.3) == (want, b.1, b.2, true)) {
                return Err(format!("the {want} on the {map:?} let itself be trodden on"));
            }
        }
        Ok(())
    }),
    ("wild things keep to their hours and seasons", || {
        use game::view::{passing, Daypart};
        let mut days = [[0; 4]; 7];
        let kinds = ["bird", "rabbit", "squirrel", "duck", "frog", "hedgehog", "crab"];
        for season in 0..4 {
            for (day, hour) in (1..=10).flat_map(|d| [11.0, 23.0].map(|h| (d, h))) {
                for map in [sim::MapId::Forest, sim::MapId::Beach] {
                    let mut r = Rig::world(season as u32, day, hour).at(map, 30, 12, sim::Dir::Down);
                    r.g.w.weather = sim::Weather::Sun;
                    r.run(2);
                    let all = r.g.view.fauna();
                    if all.len() > 24 {
                        return Err(format!("{} on the {map:?}", all.len()));
                    }
                    for (k, n) in kinds.iter().zip(&mut days) {
                        let here = all.iter().any(|b| b.0 == *k);
                        n[season] += here as i32;
                        let wrong = match *k {
                            "hedgehog" => hour < 12.0 || season == 3,
                            "bird" | "squirrel" | "duck" | "rabbit" if hour > 12.0 => true,
                            "duck" | "frog" | "crab" => season == 3,
                            _ => false,
                        };
                        if here && wrong {
                            return Err(format!("a {k} at {hour} in season {season}"));
                        }
                    }
                }
            }
        }
        if days[2][2] <= days[2][0] || days[4][1] <= days[4][2] || days.iter().any(|d| d.iter().sum::<i32>() == 0) {
            return Err(format!("the seasons are all alike: {days:?}"));
        }
        for (season, phase) in (0..4).flat_map(|s| [Daypart::Day, Daypart::Dusk, Daypart::Night].map(|p| (s, p))) {
            for (lane, pick) in (0..2).flat_map(|l| (0..20).map(move |p| (l, p))) {
                let Some((k, ..)) = passing(sim::MapId::Beach, season, phase, lane, pick) else { continue };
                let right = match k {
                    "bat" => phase == Daypart::Night && season != 3,
                    "owl" => phase == Daypart::Night,
                    "swallow" | "finch" => phase != Daypart::Night && season < 2,
                    _ => phase != Daypart::Night,
                };
                if !right {
                    return Err(format!("a {k} in season {season}, {phase:?}"));
                }
            }
        }
        Ok(())
    }),
    ("shadows reach in from what is out of sight", || {
        // late on a winter's day a tree throws its shadow further than it is wide
        let mut r = Rig::world(3, 9, 16.0).at(sim::MapId::Farm, 30, 40, sim::Dir::Down);
        r.g.w.objs.remove(&sim::MapId::Farm);
        r.g.w.weather = sim::Weather::Sun;
        r.g.w.put(sim::MapId::Farm, 45, 38, sim::Obj::Tree { kind: 1, stage: 4, hp: 14, fruit: 0, age: 0 });
        let (mut early, mut both) = (false, false);
        for i in 0..400 {
            (r.g.w.p.x, r.g.w.p.y) = (420.0 + i as f32 * 1.5, 650.0);
            r.g.view.reset();
            r.step();
            let (cx, cy) = r.g.view.world_to_screen(&r.g.frame, 0.0, 0.0);
            let (tree, foot) = (45 * 16 + 8 + cx, 39 * 16 + cy);
            // what is dark, flat and leaning is a shadow; the woods behind have their own, at another height
            let shade = r.g.frame.world.iter().any(|q| {
                let top = q.x as i32 + (q.flags as i32 >> 16);
                q.tint & 0xffffff == 0x1c2820
                    && q.h > 20
                    && (foot - 60..foot).contains(&(q.y as i32))
                    && (tree - 40..tree + 40).contains(&(q.x as i32 + q.w as i32 / 2))
                    && {
                        let (a, b) = (top.min(q.x as i32), top.max(q.x as i32) + q.w as i32);
                        b > 0 && a < r.g.frame.w
                    }
            });
            // it falls to the right, so past that edge there is nothing to see of either
            let shown = (-20..r.g.frame.w).contains(&tree);
            early |= shade && !shown;
            both |= shade && shown;
            if shown && !shade {
                return Err(format!("the tree is at {tree} with no shadow"));
            }
        }
        if !early || !both {
            return Err(format!("its shadow comes only with the tree: {early} {both}"));
        }
        Ok(())
    }),
    ("a new game never shows the house before its first scene", || {
        let mut r = Rig::new(1440, 810);
        r.g.start(sim::World::new(5, "Robin", "Wickfield", Default::default()), 0);
        for i in 0..200 {
            r.step();
            if r.g.w.p.map == sim::MapId::LostOffice {
                return Ok(());
            }
            if let Some(p) = r.picture().px.iter().find(|p| [16, 8, 0].iter().any(|s| *p >> s & 255 > 60)) {
                return Err(format!("frame {i} shows {p:x}"));
            }
        }
        Err("the first scene never came".into())
    }),
    ("the atlas has room", || {
        let bad = std::sync::Mutex::new(vec![]);
        each(&|_| true, |n, f| {
            let r = f();
            if r.g.atlas.used() > 0.9 {
                bad.lock().unwrap().push(format!("{n} {:.0}%", r.g.atlas.used() * 100.0))
            }
        });
        let b = bad.into_inner().unwrap();
        if b.is_empty() {
            Ok(())
        } else {
            Err(b.join(", "))
        }
    }),
];
