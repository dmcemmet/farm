//! Overlay while walking around: clock, meters, hotbar, toasts, fishing, dialogue.
use crate::input::*;
use crate::ui::*;
use art::canvas::*;
use art::draw::*;
use art::font;
use sim::data::*;
use sim::fishing::*;
use sim::*;

#[derive(Clone, Debug)]
pub struct Toast { pub text: String, pub t: f32 }
#[derive(Clone, Debug)]
pub struct Got { pub s: Stack, pub t: f32 }
#[derive(Clone, Debug)]
pub struct Banner { pub title: String, pub sub: String, pub t: f32 }

/// Something being said.
#[derive(Clone, Debug, Default)]
pub struct Talk { pub who: Option<String>, pub mood: String, pub text: String, pub choices: Vec<String>, pub shown: f32, pub page: usize, pub scene: bool }

pub const TALK_LINES: usize = 5;

pub fn weather_icon(w: Weather) -> Img {
    let mut m = Img::new(14, 12);
    let cloud = |m: &mut Img, c: u32| { m.ell(4.5, 5.0, 3.6, 2.8, rgb(c)); m.ell(8.5, 4.2, 4.2, 3.6, rgb(c)); m.rect(2, 5, 10, 3, rgb(c)) };
    match w {
        Weather::Sun => { for k in 0..8 { let a = k as f32 * 0.785; m.line(7, 6, (7.0 + a.cos() * 6.2) as i32, (6.0 + a.sin() * 5.6) as i32, rgb(0xf8b030)) } m.ell(6.5, 5.5, 3.6, 3.6, rgb(0xffd848)); m.ell(6.0, 5.0, 2.0, 2.0, rgb(0xfff0a0)) }
        Weather::Rain => { cloud(&mut m, 0x90a0c0); for x in [3, 6, 9] { m.line(x + 1, 9, x, 11, rgb(0x4890e0)) } }
        Weather::Storm => { cloud(&mut m, 0x687088); m.poly(&[(8.0, 6.0), (5.0, 10.0), (7.0, 10.0), (6.0, 12.0), (10.0, 8.5), (8.0, 8.5)], rgb(0xffd840)) }
        Weather::Snow => { cloud(&mut m, 0xb8c4d8); for (x, y) in [(3, 10), (6, 9), (9, 10), (7, 11)] { m.set(x, y, rgb(0x70a8f0)) } }
        Weather::Wind => { for (y, a, b) in [(3, 2, 11), (6, 0, 13), (9, 3, 10)] { m.line(a, y, b, y, rgb(0x78a0b0)); m.set(b, y - 1, rgb(0x78a0b0)) } m.rect(5, 1, 2, 1, rgb(0x68b050)); m.rect(9, 7, 2, 1, rgb(0xe08030)) }
    }
    m
}
fn season_icon(s: usize) -> Img {
    let i = [("tulip", 0), ("sunflower", 1), ("maple", 2), ("snowdrop", 3)][s].0;
    if let Some(i) = find(i) { return art::items::icon(i) }
    let mut m = Img::new(16, 16);
    let c = ramp(0xe07030);
    m.poly(&[(8.0, 1.0), (10.0, 5.0), (14.0, 4.0), (13.0, 8.0), (15.0, 10.0), (10.0, 12.0), (8.0, 14.0), (6.0, 12.0), (1.0, 10.0), (3.0, 8.0), (2.0, 4.0), (6.0, 5.0)], c[2]); m.line(8, 4, 8, 15, c[1]); m.outline(); m
}

#[allow(clippy::too_many_arguments)]
pub fn draw(cx: &mut Cx, w: &World, toasts: &[Toast], gots: &[Got], banner: Option<&Banner>, hint: Option<&str>, spell: usize, idle: f32) -> Option<usize> {
    let (vw, vh) = (cx.w(), cx.h());
    // clock, top right
    let c = r(vw - 100, 5, 95, 48);
    cx.panel_small(c);
    let s = cx.sprite("season", &[w.season() as u32], || season_icon(w.season()));
    cx.put(s, c.x + 6, c.y + 6);
    cx.text(c.x + 25, c.y + 6, &format!("{} {}", DAYS[w.weekday()], w.dom()), INK);
    let s = cx.sprite("weather", &[w.weather as u32], || weather_icon(w.weather));
    cx.put(s, c.x2() - 21, c.y + 6);
    let late = w.min >= 1440.0;
    cx.text(c.x + 25, c.y + 18, &w.clock(), if late { RED } else { INK });
    cx.fill(r(c.x + 7, c.y + 30, c.w - 14, 1), FAINT);
    cx.gold_r(c.x2() - 7, c.y + 34, w.p.gold, INK);
    // meters, bottom right
    let mut y = vh - 9;
    for (v, m, col, tag) in [(w.p.stamina, w.p.max_stamina, 0x68c848u32, 0), (w.p.health, w.p.max_health, 0xf05050, 1), (w.p.mana, w.p.max_mana, 0x7890f0, 2)] {
        if tag == 1 && v >= m && w.p.map != MapId::Mine && idle > 0.0 { continue }
        if tag == 2 && w.p.spells.is_empty() { continue }
        let bw = (m * if tag == 2 { 5.0 } else { 0.62 }).min(110.0) as i32;
        let low = v / m < 0.2 && (cx.t * 3.0) as i32 % 2 == 0;
        let b = r(vw - 8 - bw, y - 9, bw, 9);
        cx.fill(r(b.x - 1, b.y - 1, b.w + 2, b.h + 2), 0xff2c1c2c);
        cx.bar(b, v / m, if low { 0xffffff } else { col });
        if tag == 2 { for i in 1..m as i32 { cx.fill(r(b.x + i * bw / m as i32, b.y + 1, 1, 7), 0xff4a2c34) } }
        let ic = [("⚡", 0xffd8f0a0u32), ("♥", 0xffff9090), ("★", 0xffb8c8ff)][tag];
        let _ = ic;
        let t = cx.sprite("mtr", &[tag as u32], || match tag { 0 => Img::text(&["...ww", "..ww.", ".wwww", "..ww.", ".ww..", ".w..."], &[('w', 0xe8ffa8)]), 1 => Img::text(&[".w.w.", "wwwww", "wwwww", ".www.", "..w.."], &[('w', 0xff7080)]), _ => Img::text(&["..w..", ".www.", "wwwww", ".www.", "..w.."], &[('w', 0xc0d0ff)]) });
        cx.fill(r(b.x - 11, b.y - 1, 11, 11), 0xff2c1c2c);
        cx.put(t, b.x - 8, b.y + 2);
        y -= 13;
    }
    // hotbar
    let hw = 12 * 21 + 5;
    let (hx, hy) = ((vw - hw) / 2, vh - 27);
    let hx = hx.min(vw - 98 - hw).max(4);
    let low = w.p.y as i32 + 40 > 999_999;
    let _ = low;
    cx.dark(r(hx, hy, hw, 25));
    let mut pick = None;
    for i in 0..HOTBAR {
        let (x, y) = (hx + 3 + i as i32 * 21, hy + 3 - (i == w.p.sel) as i32 * 2);
        let hot = cx.focus.mouse && cx.ptr.is_some_and(|p| r(x, y, 20, 20).has(p));
        cx.slot_bg(x, y, i == w.p.sel, hot);
        if let Some(s) = &w.p.inv[i] { cx.stack(w, s, x + 2, y + 2); if hot { cx.tip = Some((describe(s, w).0, String::new())) } }
        if hot && cx.inp.left_pressed { pick = Some(i) }
    }
    if let Some(s) = w.p.held() {
        let n = if s.id.def().cat == Cat::Tool { sim::farm::tool_name(s.id.key(), w.p.tier(s.id.key())) } else { s.name() };
        if idle < 2.5 { cx.text_out(hx + 5 + w.p.sel as i32 * 21 - (font::text_w(&n) / 2 - 8).min(w.p.sel as i32 * 21), hy - 13, &n, CREAM) }
    }
    // spell
    if let Some(sp) = w.p.spells.get(spell) { let i = sim::player::spell_info(sp); let k = cx.inp.device.prompt(Act::Spell); cx.text_out(6, vh - 14, &format!("{k} {}", i.0), 0xffd8c8ff) }
    for (i, b) in w.p.buffs.iter().enumerate() { cx.text_out(6, vh - 28 - i as i32 * 11, &format!("+{} {} {}m", b.amount, b.kind, b.left as i32), 0xffb8f0a0) }
    // what a press would do
    if let Some(h) = hint {
        let k = cx.inp.device.prompt(Act::Interact);
        let wd = font::text_w(k) + font::text_w(h) + 18;
        let (x, y) = ((hx + hw / 2) - wd / 2, hy - 28);
        cx.dark(r(x, y, wd, 15));
        cx.fill(r(x + 3, y + 2, font::text_w(k) + 5, 11), 0xfff4e4c8);
        cx.text(x + 6, y + 3, k, INK);
        cx.text(x + font::text_w(k) + 13, y + 3, h, CREAM);
    }
    // place name and mine floor
    if let Some(m) = &w.mine { if w.p.map == MapId::Mine {
        cx.text_out(8, 8, &format!("Floor {}  {}", m.floor, sim::mine::BIOMES[sim::mine::biome(m.floor) as usize]), CREAM);
        if let Some(b) = m.mons.iter().find(|b| b.k().ai == sim::mine::Ai::Boss && !b.dead) { let bw = 190; cx.text_out((vw - 60) / 2, 10, "The Gloam", 0xffd0b8ff); let a = r((vw - bw) / 2, 22, bw, 9); cx.fill(r(a.x - 1, a.y - 1, a.w + 2, a.h + 2), 0xff180c28); cx.bar(a, b.hp as f32 / b.max as f32, 0x9060e0) }
    } }
    // festival
    if let Some(f) = &w.fest { if let Some(t) = f.active {
        let d = &DATA.fests[f.def];
        let s = match d.kind.as_str() { "hunt" | "maze" => format!("Found {}  Left {}  {}s", f.score, f.items.len(), t.ceil()), "derby" => format!("Landed {}   {}s", f.score, t.ceil()), _ => format!("{}...", d.name) };
        let wd = font::text_w(&s) + 20;
        cx.panel_small(r((vw - wd) / 2, 6, wd, 21)); cx.text_mid(vw / 2, 12, &s, INK);
    } }
    // pickups
    for (i, g) in gots.iter().rev().take(5).enumerate() {
        let y = vh - 52 - i as i32 * 20;
        let slide = if g.t < 0.12 { ((0.12 - g.t) * 160.0) as i32 } else { 0 };
        let n = g.s.name();
        let wd = font::text_w(&n) + 40;
        cx.dark(r(6 - slide, y, wd, 19));
        cx.stack(w, &Stack { n: 1, ..g.s.clone() }, 9 - slide, y + 1);
        cx.text(28 - slide, y + 5, &n, CREAM);
        cx.text(28 - slide + font::text_w(&n) + 3, y + 5, &format!("x{}", g.s.n), 0xfff0c860);
    }
    // toasts
    let mut y = if w.p.map == MapId::Mine { 24 } else { 8 };
    for t in toasts.iter().rev().take(4) {
        let lines = font::wrap(&t.text, (vw - 230).min(230));
        let wd = lines.iter().map(|l| font::text_w(l)).max().unwrap_or(0) + 14;
        cx.dark(r(6, y, wd, lines.len() as i32 * 10 + 8));
        for (i, l) in lines.iter().enumerate() { cx.text(13, y + 4 + i as i32 * 10, l, CREAM); }
        y += lines.len() as i32 * 10 + 10;
    }
    if let Some(b) = banner {
        let k = (b.t * 5.0).min(1.0).min((3.0 - b.t).max(0.0) * 4.0);
        let hh = (34.0 * k) as i32;
        let y = vh / 4;
        cx.fill(r(0, y - hh / 2, vw, hh), 0xc0301c30); cx.fill(r(0, y - hh / 2, vw, 1), 0xffe8b048); cx.fill(r(0, y + hh / 2, vw, 1), 0xffe8b048);
        if k > 0.9 { cx.text_mid(vw / 2, y - 11, &b.title, 0xfff8d870); cx.text_mid(vw / 2, y + 3, &b.sub, CREAM) }
    }
    pick
}

pub fn fishing(cx: &mut Cx, w: &World, f: &Fishing, at: (i32, i32)) {
    if f.phase != Phase::Reel { return }
    let h = 116;
    let x = if at.0 > cx.w() / 2 { at.0 - 66 } else { at.0 + 34 };
    let y = (at.1 - 90).clamp(6, cx.h() - h - 14);
    cx.panel_small(r(x, y, 38, h + 8));
    let tr = r(x + 7, y + 6, 13, h - 4);
    cx.fill(tr, 0xff2c5478);
    for i in 0..tr.h / 3 { let c = mix(0xff4a90c8, 0xff24446c, i as f32 * 3.0 / tr.h as f32); cx.fill(r(tr.x, tr.y + i * 3, tr.w, 3), c) }
    let py = |v: f32| tr.y2() - (v * tr.h as f32) as i32;
    let inside = f.fish_y >= f.bar && f.fish_y <= f.bar + f.bar_h;
    let b = r(tr.x, py(f.bar + f.bar_h), tr.w, (f.bar_h * tr.h as f32) as i32);
    cx.fill(b, if inside { 0xff90e060 } else { 0xff5a9850 }); cx.frame(b, 0xffe8ffc0);
    let fi = &DATA.fish[f.fish];
    let known = w.collection.contains_key(fi.item.key());
    let s = cx.sprite("item", &[fi.item.0 as u32], || art::items::icon(fi.item));
    let q = quad(s, tr.x - 2, py(f.fish_y) - 8);
    cx.f.ui.push(if known { q } else { q.flat(0xff1c2c48) });
    let pr = r(x + 24, y + 6, 7, h - 4);
    cx.fill(pr, 0xff4a2c34);
    let ph = (f.progress.clamp(0.0, 1.0) * (pr.h - 2) as f32) as i32;
    cx.fill(r(pr.x + 1, pr.y2() - 1 - ph, 5, ph), if f.progress > 0.6 { 0xff80d850 } else if f.progress > 0.3 { 0xfff0c840 } else { 0xffe86040 });
    if f.perfect { cx.star(2, x + 24, y - 6) }
}

/// Dialogue box. Returns Some(choice) once dismissed (usize::MAX for plain text).
pub fn talk(cx: &mut Cx, w: &World, t: &mut Talk, speed: u8) -> Option<usize> {
    let (vw, vh) = (cx.w(), cx.h());
    let bw = (vw - 16).min(420);
    let who = t.who.clone();
    let portrait = who.is_some();
    let a = r((vw - bw) / 2, vh - 82, bw, 76);
    let tx = if portrait { a.x + 112 } else { a.x + 16 };
    let tw = a.x2() - tx - 14;
    cx.panel(a);
    if let Some(id) = &who {
        let (look, name, ix) = if id == "player" { (w.p.avatar.look(), w.p.name.clone(), 900) } else { let i = npc_ix(id).unwrap_or(0); (DATA.npcs[i].look.clone(), DATA.npcs[i].first.clone(), i as u32) };
        let p = r(a.x + 5, a.y - 30, 102, 102);
        let back = key(&format!("{:?}", look.topcol), &[]) as u32 % 4;
        cx.fill(r(p.x - 1, p.y - 1, p.w + 2, p.h + 2), 0xff4a2418); cx.fill(p, 0xffc88848); cx.fill(p.inset(2), 0xff4a2418);
        let bg = cx.sprite("pbg", &[back], || { let (c, d) = [(0xb8dcc8u32, 0x88b8a8), (0xf0d0a0, 0xd8a878), (0xc8c8ec, 0x9c9ccc), (0xf4c8c0, 0xd89c98)][back as usize]; let mut m = Img::new(96, 96); for y in 0..96 { for x in 0..96 { let k = y as f32 / 96.0 + bayer(x, y) * 0.12; let ray = ((x + y) / 12 % 2 == 0) as i32 as f32 * 0.12; m.set(x, y, mix(rgb(c), rgb(d), ((k + ray) * 4.0).floor() / 4.0)) } } m });
        cx.put(bg, p.x + 3, p.y + 3);
        let ph = key(&t.mood, &[]) as u32;
        let av = key(&format!("{look:?}"), &[]) as u32;
        let s = cx.sprite("port", &[ix, ph, av], || art::chars::portrait(&look, &t.mood));
        cx.put(s, p.x + 3, p.y + 3);
        let nw = (font::text_w(&name) + 22).max(60);
        let n = r(tx - 4, a.y - 11, nw, 17);
        cx.panel_small(n); cx.text_mid(n.x + nw / 2, n.y + 4, &name, INK);
        if ix < 900 && w.npcs[ix as usize].met && !t.scene { let h = w.npcs[ix as usize].hearts(); cx.fill(r(n.x2() + 3, n.y + 4, 84, 11), 0xd0301c30); cx.hearts(n.x2() + 6, n.y + 6, h, 10) }
    }
    let lines = font::wrap(&t.text, tw);
    let pages = lines.len().div_ceil(TALK_LINES).max(1);
    let page: Vec<&String> = lines.iter().skip(t.page * TALK_LINES).take(TALK_LINES).collect();
    let total: usize = page.iter().map(|l| l.chars().count()).sum();
    if speed == 2 { t.shown = total as f32 } else { t.shown = (t.shown + cx.inp.dt * [38.0, 75.0][speed as usize]).min(total as f32) }
    let mut left = t.shown as usize;
    let voice = (t.shown / 4.0) as i32 != ((t.shown - cx.inp.dt * 60.0) / 4.0) as i32 && left < total;
    if voice && portrait { cx.sfx.push("voice") }
    for (i, l) in page.iter().enumerate() { let n = l.chars().count().min(left); left -= n; let s: String = l.chars().take(n).collect(); cx.text(tx, a.y + 13 + i as i32 * 11, &s, INK); }
    let full = t.shown as usize >= total;
    let i = cx.inp;
    let last = t.page + 1 >= pages;
    if full && last && !t.choices.is_empty() {
        let cw = t.choices.iter().map(|c| font::text_w(c)).max().unwrap_or(0) + 26;
        let ch = t.choices.len() as i32 * 17 + 10;
        let c = r(a.x2() - cw - 4, a.y - ch - 6, cw, ch);
        cx.panel_small(c);
        let mut out = None;
        for (k, s) in t.choices.clone().iter().enumerate() { let q = cx.row(key("choice", &[k as u32]), r(c.x + 6, c.y + 5 + k as i32 * 17, cw - 12, 16)); cx.text(c.x + 12, c.y + 9 + k as i32 * 17, s, INK); if q.click { out = Some(k) } }
        return out;
    }
    if full { let b = (cx.t * 3.0) as i32 % 2; cx.text(a.x2() - 18, a.y2() - 17 + b, "▼", GOLD); }
    if i.left_pressed || i.hit(Act::Interact) || i.hit(Act::Use) || i.hit(Act::Jump) || i.hit(Act::Back) {
        if !full { t.shown = 9999.0; return None }
        if !last { t.page += 1; t.shown = 0.0; return None }
        if t.choices.is_empty() { return Some(usize::MAX) }
    }
    None
}
