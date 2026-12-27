//! Checks on the pictures themselves.
use crate::*;
use std::collections::HashMap;

type Res = Result<(), String>;
fn same(v: impl Iterator<Item = (String, Img)>, least: usize) -> Res {
    let mut seen: HashMap<Vec<u32>, String> = HashMap::new();
    for (n, m) in v {
        let on = m.px.iter().filter(|p| **p >> 24 != 0).count();
        if on < least { return Err(format!("{n} is nearly empty ({on} pixels)")) }
        if let Some(o) = seen.insert(m.px, n.clone()) { return Err(format!("{n} looks exactly like {o}")) }
    }
    Ok(())
}
pub const ALL: &[(&str, fn() -> Res)] = &[
    ("every item has its own icon", || same(DATA.items.iter().filter(|i| !i.id.starts_with("note") && !i.id.ends_with("letter")).map(|i| (i.id.clone(), art::items::icon(sim::data::it(&i.id)))), 12)),
    ("every villager has their own face", || same(DATA.npcs.iter().map(|n| (n.id.clone(), art::portrait::portrait(&n.look, "", 1))), 2500)),
    ("every mood shows", || { for n in &DATA.npcs { same(["", "happy", "sad", "angry", "surprised", "love"].iter().map(|m| (format!("{} {m}", n.id), art::portrait::portrait(&n.look, m, 1))), 2500)? } Ok(()) }),
    ("every villager has their own sprite", || same(DATA.npcs.iter().map(|n| (n.id.clone(), art::chars::sprite(&n.look, Dir::Down, art::chars::Pose::Walk(0)))), 200)),
    ("portraits fill their frame", || { for n in &DATA.npcs { let p = art::portrait::portrait(&n.look, "", 1); let low = (0..96).filter(|x| p.get(*x, 95) >> 24 > 128).count(); if low < 40 { return Err(format!("{} floats: {low} px at the base", n.id)) } } Ok(()) }),
    ("the interface stays on screen", || {
        let bad = std::sync::Mutex::new(vec![]);
        each(&|n| n.starts_with("menu") || n.starts_with("ui_") || n.starts_with("title") || n.starts_with("deck") || n == "talk" || n == "small_window", |n, f| {
            let r = f(); let fr = &r.g.frame;
            for q in &fr.ui { let (x, y, w, h) = (q.x as i32, q.y as i32, q.w as i32, q.h as i32); if w >= fr.w || x + w <= 0 || y + h <= 0 || x >= fr.w || y >= fr.h { continue } let over = [-(q.x as i32), -(q.y as i32), q.x as i32 + q.w as i32 - fr.w, q.y as i32 + q.h as i32 - fr.h].into_iter().max().unwrap(); if over > 6 { bad.lock().unwrap().push(format!("{n}: {}x{} at {},{} on {}x{}", q.w, q.h, q.x, q.y, fr.w, fr.h)); break } }
        });
        let b = bad.into_inner().unwrap(); if b.is_empty() { Ok(()) } else { Err(b.join("; ")) }
    }),
    ("the atlas has room", || {
        let bad = std::sync::Mutex::new(vec![]);
        each(&|_| true, |n, f| { let r = f(); if r.g.atlas.used() > 0.9 { bad.lock().unwrap().push(format!("{n} {:.0}%", r.g.atlas.used() * 100.0)) } });
        let b = bad.into_inner().unwrap(); if b.is_empty() { Ok(()) } else { Err(b.join(", ")) }
    }),
];
