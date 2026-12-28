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
            {
                let (what, im, mark) = ("hole", art::ruin::ruined(k, v, 0, false, empty).unwrap(), 0x1c161cu32);
                let dark: Vec<usize> = (0..im.px.len()).filter(|i| im.px[*i] == 0xff00_0000 | mark).collect();
                if let Some(i) = dark.iter().find(|i| !mask[**i]) {
                    return Err(format!("{k}: a {what} at {},{} is not on the roof", *i as i32 % im.w, *i as i32 / im.w));
                }
                if empty && dark.is_empty() {
                    return Err(format!("{k}: a ruin with a sound roof"));
                }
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
    ("every villager has their own face", || {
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
    ("every villager has their own sprite", || {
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
                    if w >= fr.w || x + w <= 0 || y + h <= 0 || x >= fr.w || y >= fr.h {
                        continue;
                    }
                    let over = [-(q.x as i32), -(q.y as i32), q.x as i32 + q.w as i32 - fr.w, q.y as i32 + q.h as i32 - fr.h]
                        .into_iter()
                        .max()
                        .unwrap();
                    if over > 6 {
                        bad.lock().unwrap().push(format!("{n}: {}x{} at {},{} on {}x{}", q.w, q.h, q.x, q.y, fr.w, fr.h));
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
