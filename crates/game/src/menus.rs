//! Every in-game screen. Each is a plain function over the widget context and the world.
use crate::chart;
use crate::input::*;
use crate::settings::*;
use crate::ui::*;
use art::canvas::*;
use art::draw::*;
use art::font;
use sim::data::*;
use sim::town::*;
use sim::*;
use std::f32::consts::FRAC_PI_4;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tab {
    Items,
    Craft,
    Skills,
    People,
    Journal,
    Finds,
    Map,
    System,
}
pub const TABS: [(Tab, &str); 8] = [
    (Tab::Items, "Bag"),
    (Tab::Craft, "Crafting"),
    (Tab::Skills, "Skills"),
    (Tab::People, "Neighbours"),
    (Tab::Journal, "Journal"),
    (Tab::Finds, "Collection"),
    (Tab::Map, "Map"),
    (Tab::System, "Settings"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    Bag(Tab),
    Of(Ui),
    Note(String),
    Pick(Pick),
    Controls,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Dance,
    Potluck,
    Gifts,
}

/// Menu-local memory that outlives a frame.
#[derive(Default)]
pub struct Mem {
    pub hand: Option<Stack>,
    pub sel: usize,
    pub sub: usize,
    pub qty: u32,
    pub area: usize,
}

pub enum Out {
    Stay,
    Close,
    Go(Menu),
    Title,
    Quit,
    Save,
}

fn mid(cx: &Cx, w: i32, h: i32) -> R {
    let w = w.min(cx.w() - 14);
    let h = h.min(cx.h() - 26);
    r((cx.w() - w) / 2, (cx.h() - h) / 2 + 5, w, h)
}

pub fn run(cx: &mut Cx, w: &mut World, m: &Menu, mem: &mut Mem, st: &mut Settings) -> Out {
    let back = cx.inp.hit(Act::Back) || matches!(m, Menu::Bag(_)) && cx.inp.hit(Act::Menu);
    let o = match m {
        Menu::Bag(t) => bag(cx, w, *t, mem, st),
        Menu::Note(s) => note(cx, s),
        Menu::Controls => {
            let a = mid(cx, 404, 218);
            if controls(cx, a, &mut mem.sub) {
                return Out::Go(Menu::Bag(Tab::System));
            }
            Out::Stay
        }
        Menu::Pick(p) => pick(cx, w, p),
        Menu::Of(u) => match u {
            Ui::Shop(s) => shop(cx, w, s, mem),
            Ui::Chest(m, x, y) => chest(cx, w, (*m, *x, *y)),
            Ui::Cook => recipes(cx, w, true, mem, None),
            Ui::Board => board(cx, w, mem),
            Ui::Works(s) => works(cx, w, s),
            Ui::Ship => ship(cx, w),
            Ui::Museum => museum(cx, w),
            Ui::Perks => perks(cx, w, mem),
            Ui::Shrine => shrine(cx, w),
            Ui::Lift => lift(cx, w),
            Ui::Sleep => sleep(cx, w),
            Ui::Festival => festival(cx, w),
            Ui::Smith => smith(cx, w),
            Ui::Build => build(cx, w),
            Ui::Ranch => ranch(cx, w),
            Ui::DaySummary => summary(cx, w),
        },
    };
    if back && matches!(o, Out::Stay) {
        if let Some(h) = mem.hand.take() {
            w.p.give(h);
        }
        return Out::Close;
    }
    if !matches!(o, Out::Stay) {
        if let Some(h) = mem.hand.take() {
            w.p.give(h);
        }
    }
    o
}

fn close_x(cx: &mut Cx, a: R) -> bool {
    let b = r(a.x2() - 14, a.y - 6, 16, 16);
    if !cx.focus.mouse {
        return false;
    }
    let hot = cx.ptr.is_some_and(|p| b.has(p));
    cx.button_on("close", b, "", hot, true) || {
        cx.text(b.x + 5, b.y + 3, "x", INK);
        false
    }
}

// ---------------------------------------------------------------- bag
fn bag(cx: &mut Cx, w: &mut World, tab: Tab, mem: &mut Mem, st: &mut Settings) -> Out {
    let a = mid(cx, 404, 218);
    let ti = TABS.iter().position(|t| t.0 == tab).unwrap();
    let mut go = None;
    if cx.inp.hit(Act::TabNext) {
        go = Some((ti + 1) % 8)
    }
    if cx.inp.hit(Act::TabPrev) {
        go = Some((ti + 7) % 8)
    }
    // tabs along the top edge
    for i in 0..8 {
        let on = i == ti;
        let b = r(a.x + 14 + i as i32 * 26, a.y - 16 - on as i32 * 2, 24, 22);
        let hot = cx.focus.mouse && cx.ptr.is_some_and(|p| b.has(p));
        cx.tab_bg(b, on, hot);
        let s = cx.sprite("tab", &[i as u32], || tab_icon(i));
        cx.put(s, b.x + 4, b.y + 2);
        if hot {
            cx.tip = Some((TABS[i].1.into(), String::new()));
            if cx.inp.left_pressed {
                go = Some(i)
            }
        }
    }
    cx.panel(a);
    if cx.inp.device.pad() {
        let k = (cx.inp.device.icon(Act::TabPrev), cx.inp.device.icon(Act::TabNext));
        cx.button_icon(a.x - 8, a.y - 14, k.0);
        cx.button_icon(a.x + 226, a.y - 14, k.1);
    }
    cx.text_out(a.x2() - 8 - font::text_w(TABS[ti].1), a.y - 11, TABS[ti].1, CREAM);
    let b = a.inset(10);
    let out = match tab {
        Tab::Items => items(cx, w, b, mem),
        Tab::Craft => recipes(cx, w, false, mem, Some(b)),
        Tab::Skills => skills(cx, w, b),
        Tab::People => people(cx, w, b, mem),
        Tab::Journal => journal(cx, w, b),
        Tab::Finds => finds(cx, w, b, mem),
        Tab::Map => map(cx, w, b, mem),
        Tab::System => system(cx, b, st, true),
    };
    if let Some(i) = go {
        cx.sfx.push("ui_move");
        cx.focus.cur = None;
        mem.sel = 0;
        mem.sub = 0;
        return Out::Go(Menu::Bag(TABS[i].0));
    }
    if close_x(cx, a) {
        return Out::Close;
    }
    out
}
fn tab_icon(i: usize) -> Img {
    use art::items::*;
    match i {
        0 => icon(it("chest")),
        1 => tool("axe", 1),
        2 => icon(it("mana_drop")),
        3 => icon(it("bouquet")),
        4 => icon(it("heat_scroll")),
        5 => icon(it("amethyst")),
        6 => {
            let mut m = Img::new(16, 16);
            m.rect(1, 3, 14, 11, rgb(0xf0dca8));
            m.rect(1, 3, 5, 11, rgb(0x88c868));
            m.rect(10, 6, 5, 8, rgb(0x68b0e0));
            m.line(2, 12, 7, 7, rgb(0xc04038));
            m.line(7, 7, 12, 5, rgb(0xc04038));
            m.rect(11, 4, 2, 2, rgb(0xc04038));
            m.outline();
            m
        }
        _ => {
            let mut m = Img::new(16, 16);
            let g = ramp(0x98a0b4);
            for k in 0..8 {
                let a = k as f32 * FRAC_PI_4;
                m.thick(8.0, 8.0, 8.0 + a.cos() * 5.6, 8.0 + a.sin() * 5.6, 1.1, g[2])
            }
            m.ell(7.5, 7.5, 4.6, 4.6, g[2]);
            m.ell(7.0, 7.0, 3.6, 3.6, g[3]);
            m.ell(7.5, 7.5, 1.8, 1.8, rgb(0x5a4050));
            m.outline();
            m
        }
    }
}

fn inv_grid(cx: &mut Cx, w: &World, x: i32, y: i32, dim: &dyn Fn(&Stack) -> bool) -> Option<(usize, bool)> {
    let mut hit = None;
    for i in 0..INV_SIZE {
        let (cx_, cy) = (x + (i % 12) as i32 * 21, y + (i / 12) as i32 * 21 + if i >= 12 { 4 } else { 0 });
        let s = w.p.inv[i].clone();
        let d = s.as_ref().is_some_and(dim);
        let q = cx.slot(w, key("inv", &[i as u32]), cx_, cy, s.as_ref(), false, d);
        if q.click {
            hit = Some((i, false))
        } else if q.alt {
            hit = Some((i, true))
        }
    }
    hit
}
fn items(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let gx = b.x + (b.w - 252) / 2;
    let hit = inv_grid(cx, w, gx, b.y + 2, &|_| false);
    if let Some((i, alt)) = hit {
        click_stack(&mut w.p.inv[i], &mut mem.hand, alt);
        cx.sfx.push("ui_ok")
    }
    let y = b.y + 76;
    // the farmer
    cx.well(r(b.x + 2, y, 72, 118));
    let l = w.p.avatar.look();
    cx.face(&l, "happy", b.x + 4 - 15, y + 2, false);
    cx.text_mid(b.x + 38, y + 102, &w.p.name.clone(), INK);
    let x = b.x + 82;
    cx.text(x, y + 2, &format!("{} Farm", w.p.farm), INK);
    cx.text(x, y + 14, &format!("{} {}, Year {}", SEASONS[w.season()], w.dom(), w.year()), SOFT);
    cx.gold(x, y + 27, w.p.gold, INK);
    let e = cx.sprite("item", &[it("moth_dust").0 as u32], || art::items::icon(it("moth_dust")));
    cx.put(e, x - 2, y + 37);
    cx.text(x + 16, y + 42, &format!("{} Essence", w.p.essence), INK);
    for (i, (n, v, m, c)) in [
        ("Health", w.p.health, w.p.max_health, 0xe85050u32),
        ("Stamina", w.p.stamina, w.p.max_stamina, 0x68c050),
        ("Mana", w.p.mana, w.p.max_mana, 0x7088e8),
    ]
    .into_iter()
    .enumerate()
    {
        let yy = y + 58 + i as i32 * 14;
        cx.text(x, yy, n, SOFT);
        cx.bar(r(x + 44, yy, 74, 8), v / m, c);
        cx.text(x + 122, yy, &format!("{}/{}", v as i32, m as i32), SOFT);
    }
    let bx = b.x2() - 92;
    if cx.button("sort", r(bx, y + 2, 90, 16), "Sort bag") || cx.inp.hit(Act::Sort) && !cx.inp.device.pad() {
        sort_inv(&mut w.p.inv);
    }
    let can = mem.hand.as_ref().is_some_and(|h| !matches!(h.id.def().cat, Cat::Tool | Cat::Quest));
    if cx.button_on("trash", r(bx, y + 22, 90, 16), "Throw away", false, can) {
        mem.hand = None;
        cx.sfx.push("break")
    }
    for (i, b) in w.p.buffs.iter().enumerate().take(4) {
        cx.text(bx, y + 44 + i as i32 * 11, &format!("+{} {} ({}m)", b.amount, b.kind, b.left as i32), BLUE);
    }
    if let Some((t, _)) = &w.p.upgrading {
        cx.para(bx, y + 90, 92, &format!("Emeric has your {}.", it(t).def().name.to_lowercase()), SOFT);
    }
    cx.prompts(x, y + 106, &[(Act::Interact, "Move"), (Act::Alt, "Split")]);
    if let Some(h) = &mem.hand {
        let (px, py) = if cx.focus.mouse {
            cx.ptr.unwrap_or((b.x, b.y))
        } else {
            cx.focus
                .cur
                .and_then(|c| (0..INV_SIZE).find(|i| key("inv", &[*i as u32]) == c))
                .map(|i| (gx + (i % 12) as i32 * 21 + 6, b.y + (i / 12) as i32 * 21 - 2))
                .unwrap_or((bx, y + 20))
        };
        let h = h.clone();
        cx.tip = None;
        cx.stack(w, &h, px, py);
    }
    Out::Stay
}
pub fn click_stack(slot: &mut Option<Stack>, hand: &mut Option<Stack>, alt: bool) {
    match (hand.take(), slot.take()) {
        (None, Some(mut s)) => {
            if alt && s.n > 1 {
                let k = s.n / 2;
                s.n -= k;
                *hand = Some(Stack { n: k, ..s.clone() });
                *slot = Some(s)
            } else {
                *hand = Some(s)
            }
        }
        (Some(mut h), None) => {
            if alt && h.n > 1 {
                h.n -= 1;
                *slot = Some(Stack { n: 1, ..h.clone() });
                *hand = Some(h)
            } else {
                *slot = Some(h)
            }
        }
        (Some(mut h), Some(mut s)) => {
            if h.same(&s) && s.max() > 1 {
                let k = if alt { 1 } else { h.n }.min(s.max() - s.n.min(s.max()));
                s.n += k;
                h.n -= k;
                *slot = Some(s);
                if h.n > 0 {
                    *hand = Some(h)
                }
            } else {
                *slot = Some(h);
                *hand = Some(s)
            }
        }
        _ => {}
    }
}
/// Tidy everything below the hotbar row, merging stacks.
pub fn sort_inv(inv: &mut [Option<Stack>]) {
    let from = if inv.len() > HOTBAR { HOTBAR } else { 0 };
    let mut v: Vec<Stack> = inv[from..].iter_mut().filter_map(|s| s.take()).collect();
    v.sort_by_key(|s| (s.id.def().cat as u8, s.id.0, 9 - s.q));
    for mut s in v {
        sim::world::add_to(&mut inv[from..], &mut s)
    }
}

// ---------------------------------------------------------------- crafting and cooking
fn recipes(cx: &mut Cx, w: &mut World, cooking: bool, mem: &mut Mem, at: Option<R>) -> Out {
    let (b, own) = match at {
        Some(b) => (b, None),
        None => {
            let a = mid(cx, 380, 196);
            cx.window(a, "Kitchen");
            (a.inset(10), Some(a))
        }
    };
    let list: Vec<&Recipe> = {
        let mut v: Vec<&Recipe> = DATA.recipes.iter().filter(|r| r.cooking == cooking).collect();
        v.sort_by_key(|r| (!w.unlocked(r), !w.can_make(r)));
        v
    };
    let cols = 10usize;
    let y0 = b.y + 4;
    let mut hot = None;
    for (i, rc) in list.iter().enumerate() {
        let (x, y) = (b.x + 2 + (i % cols) as i32 * 21, y0 + (i / cols) as i32 * 21);
        let id = key("rec", &[rc.out.0 as u32]);
        let q = cx.area(id, r(x, y, 20, 20));
        cx.slot_bg(x, y, false, q.hot);
        let known = w.unlocked(rc);
        let s = cx.sprite("item", &[rc.out.0 as u32], || art::items::icon(rc.out));
        if known {
            cx.put(s, x + 2, y + 2);
            if !w.can_make(rc) {
                cx.fill(r(x + 1, y + 1, 18, 18), 0xb0302b27)
            }
        } else {
            cx.f.ui.push(quad(s, x + 2, y + 2).flat(0xff24201e))
        }
        if q.hot {
            hot = Some(i);
            mem.sel = i;
        }
        if q.click || q.alt {
            let n = if q.alt { 5 } else { 1 };
            for _ in 0..n {
                if !w.make(rc) {
                    break;
                }
            }
        }
    }
    let i = hot.unwrap_or(mem.sel).min(list.len() - 1);
    let rc = list[i];
    let x = b.x + 222;
    cx.well(r(x, b.y + 2, b.x2() - x - 1, b.h - 20));
    let iw = b.x2() - x - 14;
    let known = w.unlocked(rc);
    if known {
        cx.icon(rc.out, x + 6, b.y + 7);
        for (k, l) in
            font::wrap(&format!("{}{}", rc.out.def().name, if rc.n > 1 { format!(" x{}", rc.n) } else { String::new() }), iw - 20)
                .iter()
                .enumerate()
        {
            cx.raw(x + 26, b.y + 6 + k as i32 * 10, l, INK);
        }
        let mut y = cx.para(x + 7, b.y + 29, iw, &rc.out.def().desc, SOFT) + 3;
        if cooking {
            let s = Stack::new(rc.out, 1);
            cx.text(x + 7, y, &format!("+{} stamina, {}g", s.energy(), s.price()), GREEN);
            y += 13
        }
        for n in &rc.needs {
            let (h, k) = w.have(n);
            let (ic, name) = match n {
                Ingr::Item(i, _) => (*i, i.def().name.clone()),
                Ingr::AnyFish(_) => (it("trout"), "Any fish".into()),
                Ingr::AnyFruit(_) => (it("apple"), "Any fruit".into()),
            };
            cx.icon(ic, x + 5, y - 3);
            cx.text_fit(x + 23, y + 1, iw - 50, &name, INK);
            cx.text_r(b.x2() - 8, y + 1, &format!("{h}/{k}"), if h >= k { GREEN } else { RED });
            y += 17;
        }
    } else {
        cx.text(x + 7, b.y + 8, "Not learned yet", INK);
        let t = w.unlock_text(rc);
        cx.para(x + 7, b.y + 24, iw, &format!("Needs {t}."), SOFT);
    }
    cx.prompts(b.x + 4, b.y2() - 9, &[(Act::Interact, if cooking { "Cook" } else { "Craft" }), (Act::Alt, "Make five")]);
    if let Some(a) = own {
        if close_x(cx, a) {
            return Out::Close;
        }
    }
    Out::Stay
}

// ---------------------------------------------------------------- skills
const SKILL_ICONS: [&str; 9] = ["turnip", "egg", "trout", "copper_ore", "slime_goo", "wood", "morel", "bread", "old_coin"];
fn skills(cx: &mut Cx, w: &mut World, b: R) -> Out {
    for i in 0..9 {
        let y = b.y + 2 + i as i32 * 21;
        let a = r(b.x + 2, y, b.w - 4, 19);
        let q = cx.area(key("skill", &[i as u32]), a);
        if q.hot {
            cx.lit(a)
        }
        cx.icon(it(SKILL_ICONS[i]), a.x + 2, y + 1);
        let lv = w.p.level(i);
        cx.text(a.x + 22, y + 5, SKILLS[i], INK);
        for k in 0..10 {
            let on = k < lv;
            cx.fill(r(a.x + 100 + k as i32 * 12, y + 4, 10, 10), 0xff5f564b);
            cx.fill(
                r(a.x + 101 + k as i32 * 12, y + 5, 8, 8),
                if on {
                    if k == 4 || k == 9 {
                        0xffff8850
                    } else {
                        0xffffc858
                    }
                } else {
                    0xff282421
                },
            );
        }
        cx.text(a.x + 226, y + 5, &lv.to_string(), INK);
        let (lo, hi) = (if lv == 0 { 0 } else { XP_TABLE[lv as usize - 1] }, *XP_TABLE.get(lv as usize).unwrap_or(&XP_TABLE[9]));
        if lv < 10 {
            cx.bar(r(a.x + 242, y + 6, 60, 7), (w.p.xp[i] - lo) as f32 / (hi - lo) as f32, 0x68b8e0)
        }
        let ps: Vec<&Perk> = PERKS.iter().filter(|p| p.skill == i).collect();
        for (k, p) in ps.iter().enumerate() {
            cx.star(if w.p.perk(p.id) { 2 } else { 0 }, a.x + 316 + k as i32 * 10, y + 6);
            if !w.p.perk(p.id) {
                cx.fill(r(a.x + 318 + k as i32 * 10, y + 9, 3, 3), FAINT)
            }
        }
        if q.hot {
            cx.tip = Some((
                format!("{} {}", SKILLS[i], lv),
                ps.iter()
                    .map(|p| format!("{} {}: {}", if w.p.perk(p.id) { "★" } else { "-" }, p.name, p.desc))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ))
        }
    }
    Out::Stay
}

// ---------------------------------------------------------------- people
fn face(cx: &mut Cx, w: &World, i: usize, x: i32, y: i32) {
    // the head from the walking sprite
    let l = &w.look(i);
    let s = cx.sprite("head", &[i as u32], || art::chars::face(l));
    cx.put(s, x, y);
}
fn people(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let list: Vec<usize> = {
        let mut v: Vec<usize> = (0..DATA.npcs.len()).filter(|i| !w.npc_hidden(*i)).collect();
        v.sort_by_key(|i| (!w.npcs[*i].met, -w.npcs[*i].points));
        v
    };
    let la = r(b.x + 2, b.y + 2, 196, b.h - 4);
    let vis = (la.h / 24) as usize;
    let s = cx.list("ppl", la, list.len(), vis);
    for k in 0..vis.min(list.len()) {
        let i = list[s + k];
        let a = r(la.x, la.y + k as i32 * 24, la.w - 8, 23);
        let q = cx.row(key("ppl", &[(s + k) as u32]), a);
        if q.hot || q.click {
            mem.sel = s + k
        }
        if w.npcs[i].met {
            face(cx, w, i, a.x + 2, a.y + 1);
            cx.text(a.x + 27, a.y + 2, &DATA.npcs[i].first, INK);
            cx.hearts(a.x + 27, a.y + 13, w.npcs[i].hearts(), 10);
            if w.npcs[i].gifted {
                cx.icon(it("bouquet"), a.x2() - 40, a.y + 3)
            }
            if w.npcs[i].talked {
                cx.text(a.x2() - 18, a.y + 7, "✓", GREEN);
            }
        } else {
            cx.text(a.x + 27, a.y + 7, "???", FAINT);
        }
    }
    let x = la.x2() + 6;
    let i = list[mem.sel.min(list.len() - 1)];
    let d = &DATA.npcs[i];
    cx.well(r(x, b.y + 2, b.x2() - x - 1, b.h - 4));
    if !w.npcs[i].met {
        cx.para(x + 8, b.y + 10, 150, "You haven't met yet. Say hello when you see them around the village.", SOFT);
        return Out::Stay;
    }
    let l = &w.look(i);
    crate::hud::bust(cx, l, "", x + 3, b.y + 5);
    let tx = x + 104;
    let tw = b.x2() - tx - 5;
    let mut y = b.y + 8;
    for l in font::wrap(&d.name, tw) {
        cx.raw(tx, y, &l, INK);
        y += 10
    }
    y = cx.para(tx, y + 2, tw, &d.role, SOFT) + 3;
    cx.text(tx, y, &format!("{} {}", SEASONS[d.birthday.0], d.birthday.1), BLUE);
    let mut y = b.y + 104;
    cx.fill(r(x + 5, y - 2, b.x2() - x - 11, 1), FAINT);
    let st = if w.p.spouse == Some(i) {
        "Married to you"
    } else if w.npcs[i].dating {
        "Sweethearts"
    } else if d.romance {
        "Single"
    } else {
        ""
    };
    cx.text(x + 7, y + 2, st, RED);
    y += 14;
    cx.text(x + 7, y, "Gifts you've learned about", SOFT);
    let known = &w.npcs[i].gifts_known;
    for (k, g) in known.iter().rev().take(16).enumerate() {
        let (gx, gy) = (x + 6 + (k % 8) as i32 * 19, y + 11 + (k / 8) as i32 * 20);
        cx.icon(*g, gx, gy);
        let t = w.taste(i, *g);
        cx.fill(
            r(gx + 2, gy + 16, 12, 2),
            match t {
                2 => 0xfff05070,
                1 => 0xff68b850,
                0 => FAINT,
                _ => 0xff705890,
            },
        )
    }
    if known.is_empty() {
        cx.text(x + 7, y + 13, "None yet.", FAINT);
    }
    Out::Stay
}

// ---------------------------------------------------------------- journal
fn journal(cx: &mut Cx, w: &mut World, b: R) -> Out {
    let said = |s: &str| sim::lang::tr(s).into_owned();
    let mut rows: Vec<(String, String, Option<(u32, u32)>, bool)> = vec![];
    for q in &w.quests {
        if let Some(d) = DATA.quests.iter().find(|d| d.id == *q) {
            rows.push((said(&d.title), d.desc.clone(), Some(w.quest_progress(d)), d.story))
        }
    }
    rows.sort_by_key(|r| !r.3);
    for (id, (k, _)) in &w.errands {
        let e = sim::errand::errand(id);
        let l = &e.legs[*k as usize];
        rows.insert(
            0,
            (
                format!("{}: {}", sim::lang::tr(&DATA.npcs[e.giver].first), sim::lang::tr(&e.title)),
                l.journal.clone(),
                matches!(l.step, sim::errand::Step::Bring(..) | sim::errand::Step::Count(..)).then(|| w.leg_progress(id)),
                false,
            ),
        )
    }
    for q in &w.requests {
        rows.push((
            said(&format!("{} for {}", q.item.def().name, DATA.npcs[q.npc].first)),
            format!("Bring {} {}. {} Pays {}g. Until {}.", q.n, q.item.def().name, q.text, q.gold, date(q.until)),
            Some((w.p.count(q.item).min(q.n), q.n)),
            false,
        ))
    }
    if let Some((what, d)) = &w.build_queue {
        rows.push((said(&format!("Bram is building: {what}")), format!("Ready on {}.", date(*d)), None, false))
    }
    if let Some(f) = next_fest(w) {
        rows.push((said(&format!("Coming up: {}", f.0)), f.1, None, false))
    }
    let done = w.quests_done.len();
    let la = r(b.x + 2, b.y + 2, b.w - 4, b.h - 14);
    let vis = (la.h / 38).max(1) as usize;
    let s = cx.list("jr", la, rows.len(), vis);
    for k in 0..vis.min(rows.len()) {
        let q = &rows[s + k];
        let a = r(la.x, la.y + k as i32 * 38, la.w - 8, 36);
        cx.row(key("jr", &[(s + k) as u32]), a);
        cx.raw(a.x + 4, a.y + 2, &if q.3 { format!("★ {}", q.0) } else { q.0.clone() }, if q.3 { GOLD } else { INK });
        for (i, l) in font::wrap(&q.1, a.w - 90).iter().take(2).enumerate() {
            cx.raw(a.x + 4, a.y + 13 + i as i32 * 10, l, SOFT);
        }
        if let Some((h, n)) = q.2 {
            cx.bar(r(a.x2() - 78, a.y + 16, 70, 8), h as f32 / n.max(1) as f32, 0x68c050);
            cx.text_r(a.x2() - 8, a.y + 4, &format!("{}/{}", h.min(n), n), INK)
        }
    }
    cx.text(
        b.x + 4,
        b.y2() - 9,
        &format!("Finished: {done}    Town Rank {}: {} ({} renown)", w.rank(), RANKS[w.rank() as usize - 1].0, w.renown),
        SOFT,
    );
    Out::Stay
}
pub fn date(d: u32) -> String {
    format!("{} {}", SEASONS[(d / 28 % 4) as usize], d % 28 + 1)
}
fn next_fest(w: &World) -> Option<(String, String)> {
    let now = w.day % 112;
    DATA.fests.iter().map(|f| ((f.season as u32 * 28 + f.day - 1 + 112 - now) % 112, f)).min_by_key(|f| f.0).map(|(n, f)| {
        (
            f.name.clone(),
            format!(
                "{} {}, {} to {}, at the {}.{}",
                SEASONS[f.season],
                f.day,
                sim::farm::fmt_min(f.from as f32),
                sim::farm::fmt_min(f.to as f32),
                MapId::from_key(&f.map).map(|m| m.title()).unwrap_or(""),
                if n == 0 { " That's today!".into() } else { format!(" In {n} days.") }
            ),
        )
    })
}

// ---------------------------------------------------------------- collection
fn finds(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let groups: [(&str, &[Cat]); 5] = [
        ("Farm", &[Cat::Crop, Cat::Fruit, Cat::Flower, Cat::Animal]),
        ("Wild", &[Cat::Forage, Cat::Resource, Cat::Monster]),
        ("Fish", &[Cat::Fish]),
        ("Mine", &[Cat::Mineral, Cat::Ore, Cat::Bar, Cat::Gem, Cat::Artifact]),
        ("Made", &[Cat::Artisan, Cat::Dish]),
    ];
    for (i, g) in groups.iter().enumerate() {
        if cx.button_on(&format!("cg{i}"), r(b.x + 4 + i as i32 * 54, b.y + 2, 50, 15), g.0, mem.sub == i, true) {
            mem.sub = i
        }
    }
    let v: Vec<ItemId> = (0..DATA.items.len() as u16).map(ItemId).filter(|i| groups[mem.sub].1.contains(&i.def().cat)).collect();
    let have = v.iter().filter(|i| w.collection.contains_key(i.key())).count();
    cx.text_r(b.x2() - 6, b.y + 5, &format!("{have} of {}", v.len()), SOFT);
    let cols = (b.w - 6) / 21;
    for (k, i) in v.iter().enumerate() {
        let (x, y) = (b.x + 4 + k as i32 % cols * 21, b.y + 22 + k as i32 / cols * 21);
        if y + 20 > b.y2() {
            break;
        }
        let q = cx.area(key("cf", &[i.0 as u32]), r(x, y, 20, 20));
        cx.slot_bg(x, y, false, q.hot);
        let s = cx.sprite("item", &[i.0 as u32], || art::items::icon(*i));
        let n = w.collection.get(i.key()).copied();
        if n.is_some() {
            cx.put(s, x + 2, y + 2)
        } else {
            cx.f.ui.push(quad(s, x + 2, y + 2).flat(0xff24201e))
        }
        if w.museum.contains(i.key()) {
            cx.star(2, x + 12, y + 1)
        }
        if q.hot {
            cx.tip = Some(match n {
                Some(n) => (i.def().name.clone(), format!("{}\nFound: {}", i.def().desc, n)),
                None => ("???".into(), hint_for(*i)),
            })
        }
    }
    Out::Stay
}
fn hint_for(i: ItemId) -> String {
    if let Some(f) = DATA.fish.iter().find(|f| f.item == i) {
        let s: Vec<_> = (0..4).filter(|k| f.seasons[*k]).map(|k| SEASONS[k]).collect();
        return format!("Swims near the {}. {}.", f.places.join(", "), s.join(", "));
    }
    if let Some(c) = crop_by_item(i) {
        let s: Vec<_> = (0..4).filter(|k| DATA.crops[c].seasons[*k]).map(|k| SEASONS[k]).collect();
        return format!("Grown in {}.", s.join(", "));
    }
    match i.def().cat {
        Cat::Dish => "Cook it.".into(),
        Cat::Artisan => "Made with a machine.".into(),
        Cat::Gem | Cat::Ore | Cat::Mineral => "Somewhere underground.".into(),
        Cat::Monster => "Dropped by something below.".into(),
        _ => "Undiscovered.".into(),
    }
}

// ---------------------------------------------------------------- map
const AREAS: [MapId; 5] = [MapId::Farm, MapId::Town, MapId::Forest, MapId::Beach, MapId::Mountain];
fn map(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let here = AREAS.iter().position(|a| *a == w.p.map);
    if mem.sub == 0 {
        mem.area =
            here.unwrap_or_else(|| AREAS.iter().position(|a| static_map(*a).warps.iter().any(|k| k.to == w.p.map)).unwrap_or(0));
        mem.sub = 1
    }
    for (i, a) in AREAS.iter().enumerate() {
        // laid out as a compass: mountain north, forest south, farm west, town and beach east
        if cx.button_on(&format!("ma{i}"), r(b.x + 2, b.y + 4 + [1, 2, 3, 4, 0][i] * 20, 100, 17), a.title(), mem.area == i, true)
        {
            mem.area = i
        }
    }
    let id = AREAS[mem.area];
    let m = static_map(id);
    let stamp = w.day * 8
        + w.objs.get(&id).map_or(0, |o| o.len() as u32)
        + w.soil.len() as u32 * 977
        + w.coop as u32
        + w.barn as u32
        + w.flag("lantern_lit") as u32 * 7;
    let sp = cx.sprite("mini", &[id as u32, stamp], || chart::draw(w, id));
    let area = r(b.x + 108, b.y, b.w - 110, b.h);
    let k = chart::scale(id);
    let q = |v: f32| (v * k) as i32;
    cx.well(area);
    let (ox, oy) = (area.x + (area.w - sp.w as i32) / 2, area.y + ((area.h - sp.h as i32) / 2).max(1));
    cx.put(sp, ox, oy);
    // written on the sheet: names in ink on a breath of bare paper
    let mut used: Vec<R> = vec![];
    let mut note = |cx: &mut Cx, x: i32, y: i32, t: &str, c: u32| {
        let n = art::font::text_w(t);
        let x = (x - n / 2).clamp(ox + 7, ox + sp.w as i32 - n - 7);
        // names that would run into each other step down a line
        let mut y = y;
        for _ in 0..3 {
            if used.iter().any(|u| x < u.x + u.w && x + n > u.x && y < u.y + u.h && y + 8 > u.y) {
                y += 8
            }
        }
        used.push(r(x - 1, y, n + 2, 8));
        cx.fill(r(x - 2, y + 1, n + 4, 7), 0xb0ecdfbe);
        cx.fill(r(x - 1, y, n + 2, 9), 0x70ecdfbe);
        cx.text(x, y, t, c);
    };
    let mut flags = vec![];
    for p in &m.props {
        let Some(name) = chart::place(&p.kind) else { continue };
        let (mut name, mut wanted) = (name.to_string(), false);
        if let Some(s) = sim::works::site_of(id, &p.kind).filter(|s| w.stage(s.id) != sim::works::Stage::Done) {
            let asked = w.works.contains_key(s.id);
            if s.shut.is_some() || s.fresh {
                name = if s.fresh { "An empty plot" } else { "An empty house" }.into()
            }
            if asked {
                wanted = true;
                name = format!(
                    "{}: {}",
                    s.title,
                    if w.stage(s.id) == sim::works::Stage::Raising { "being built" } else { "materials needed" }
                )
            }
        }
        let (mx, foot) = (ox + q(p.x as f32 + p.w as f32 / 2.0), oy + q((p.y + p.h) as f32));
        let (hw, up) =
            (q(p.w as f32 * 0.8).max(14) / 2 + 1, if p.kind == "lantern_tower" { 26 } else { q(p.h as f32).clamp(14, 17) });
        let resp = cx.area(key("mp", &[p.x as u32, p.y as u32]), r(mx - hw, foot - up, hw * 2, up + 2));
        if wanted {
            flags.push((mx + 3, foot - up - 6))
        }
        if resp.hot {
            cx.frame(r(mx - hw - 1, foot - up - 1, hw * 2 + 2, up + 4), 0xff9c3c30);
            cx.tip = Some((name, String::new()))
        }
    }
    // a pennant over every place where hands are wanted
    for (x, y) in flags {
        cx.fill(r(x - 1, y - 1, 3, 13), 0xff30202c);
        cx.fill(r(x, y, 1, 11), 0xffe8d8b8);
        for j in 0..7i32 {
            let n = 8 - (j - 3).abs() * 2;
            cx.fill(r(x + 2, y - 1 + j, n + 1, 1), 0xff30202c);
            if j > 0 && j < 6 {
                cx.fill(r(x + 1, y - 1 + j, n, 1), 0xffc4503c)
            }
        }
    }
    // where the roads go
    let mut seen = vec![];
    for g in &m.warps {
        if g.to.outdoor() && !seen.contains(&g.to) {
            seen.push(g.to);
            let v: Vec<_> = m.warps.iter().filter(|o| o.to == g.to).collect();
            let n = v.len() as f32;
            let (x, y) = (
                ox + q(v.iter().map(|o| o.x as f32 + 0.5).sum::<f32>() / n),
                oy + q(v.iter().map(|o| o.y as f32 + 0.5).sum::<f32>() / n),
            );
            let t = match g.to {
                MapId::Farm => "Farm",
                MapId::Town => "Village",
                MapId::Forest => "Whisperwood",
                MapId::Beach => "Beach",
                _ => "Hollow Ridge",
            };
            let c = 0xff7a3a2c;
            let (ax, ay, side) = if g.x <= 1 {
                (ox + 8, y, 0)
            } else if g.x >= m.w - 2 {
                (ox + sp.w as i32 - 9, y, 1)
            } else if g.y <= 1 {
                (x, oy + 7, 2)
            } else {
                (x, oy + sp.h as i32 - 8, 3)
            };
            for i in 0..4 {
                match side {
                    0 => cx.fill(r(ax - 3 + i, ay - i, 1, i * 2 + 1), c),
                    1 => cx.fill(r(ax + 3 - i, ay - i, 1, i * 2 + 1), c),
                    2 => cx.fill(r(ax - i, ay - 3 + i, i * 2 + 1, 1), c),
                    _ => cx.fill(r(ax - i, ay + 3 - i, i * 2 + 1, 1), c),
                }
            }
            let n = art::font::text_w(t);
            match side {
                0 => note(cx, ax + 5 + n / 2, ay - 4, t, c),
                1 => note(cx, ax - 5 - n / 2, ay - 4, t, c),
                2 => note(cx, ax + 8 + n / 2, ay - 4, t, c),
                _ => note(cx, ax + 8 + n / 2, ay - 4, t, c),
            }
        }
    }
    for (i, n) in w.npcs.iter().enumerate() {
        if n.map == id && n.met && !w.npc_hidden(i) {
            let (x, y) = (ox + q(n.x / 16.0), oy + q(n.y / 16.0));
            let l = &w.look(i);
            cx.fill(r(x - 2, y - 2, 5, 5), 0xff30202c);
            cx.fill(r(x - 1, y - 1, 3, 1), l.haircol);
            cx.fill(r(x - 1, y, 3, 2), l.skin);
            let q = cx.ptr.is_some_and(|p| cx.focus.mouse && r(x - 3, y - 3, 7, 7).has(p));
            if q {
                cx.tip = Some((DATA.npcs[i].first.clone(), String::new()))
            }
        }
    }
    if here == Some(mem.area) {
        let (x, y) = (ox + q(w.p.x / 16.0), oy + q(w.p.y / 16.0));
        let up = (cx.t * 2.0) as i32 % 2;
        let pin = cx.sprite("pin", &[], chart::pin);
        cx.fill(r(x - 2, y, 5, 1), 0x60302018);
        cx.put(pin, x - 3, y - 9 - up);
    }
    // who is about, as far as you know them
    let mut y = b.y + 112;
    let about: Vec<usize> = (0..w.npcs.len()).filter(|i| w.npcs[*i].map == id && w.npcs[*i].met && !w.npc_hidden(*i)).collect();
    cx.text(b.x + 4, y, if about.is_empty() { "Nobody you know is here" } else { "Round here now" }, SOFT);
    y += 11;
    for (row, i) in about.iter().enumerate() {
        if row == 5 && about.len() > 6 {
            cx.text(b.x + 14, y, &format!("and {} more", about.len() - 5), SOFT);
            break;
        }
        let l = &w.look(*i);
        cx.fill(r(b.x + 4, y + 1, 7, 7), 0xff30202c);
        cx.fill(r(b.x + 5, y + 2, 5, 2), l.haircol);
        cx.fill(r(b.x + 5, y + 4, 5, 3), l.skin);
        cx.text(b.x + 14, y, &DATA.npcs[*i].first, INK);
        y += 11;
    }
    Out::Stay
}

// ---------------------------------------------------------------- settings
/// `playing`: opened from a farm, rather than from the title screen.
pub fn system(cx: &mut Cx, b: R, st: &mut Settings, playing: bool) -> Out {
    let mut y = b.y + 2;
    let x = b.x + 4;
    let vx = b.x + 112;
    let mut change = false;
    let mut opt = |cx: &mut Cx, name: &str, val: String, y: i32| -> i32 {
        let a = r(x, y, 226, 15);
        let q = cx.area(key(name, &[]), a);
        if q.hot {
            cx.lit(a)
        }
        cx.text(x + 4, y + 3, name, INK);
        cx.text_mid(vx + 62, y + 3, &val, BLUE);
        cx.text(vx + 8, y + 3, "<", SOFT);
        cx.text(vx + 112, y + 3, ">", SOFT);
        let dir = if q.click {
            if cx.focus.mouse && cx.ptr.is_some_and(|p| p.0 < vx + 40) {
                -1
            } else {
                1
            }
        } else if q.alt {
            -1
        } else {
            0
        };
        if dir != 0 {
            cx.sfx.push("ui_ok");
            change = true
        }
        dir
    };
    let pct = |v: u8| format!("{}%", v as u32 * 10);
    let d = opt(cx, "Music", pct(st.music), y);
    st.music = (st.music as i32 + d).rem_euclid(11) as u8;
    y += 15;
    let d = opt(cx, "Sound", pct(st.sound), y);
    st.sound = (st.sound as i32 + d).rem_euclid(11) as u8;
    y += 15;
    let d = opt(cx, "Zoom", if st.zoom == 0 { "Automatic".into() } else { format!("{:+}", st.zoom) }, y);
    st.zoom = (st.zoom as i32 + d + 2).rem_euclid(5) as i8 - 2;
    y += 15;
    let d = opt(cx, "Power use", ["Automatic", "Full speed", "Balanced", "Saver"][st.power as usize].into(), y);
    st.power = (st.power as i32 + d).rem_euclid(4) as u8;
    y += 15;
    let d = opt(cx, "Fullscreen", onoff(st.fullscreen), y);
    if d != 0 {
        st.fullscreen ^= true
    }
    y += 15;
    let d = opt(cx, "Click to walk", onoff(st.click_walk), y);
    if d != 0 {
        st.click_walk ^= true
    }
    y += 15;
    let d = opt(cx, "Screen shake", onoff(st.shake), y);
    if d != 0 {
        st.shake ^= true
    }
    y += 15;
    let d = opt(cx, "Rumble", onoff(st.rumble), y);
    if d != 0 {
        st.rumble ^= true
    }
    y += 15;
    let d = opt(cx, "Text speed", ["Gentle", "Brisk", "Instant"][st.text as usize].into(), y);
    st.text = (st.text as i32 + d).rem_euclid(3) as u8;
    y += 15;
    let d =
        opt(cx, "Button prompts", ["Automatic", "Keyboard", "Xbox", "PlayStation", "Steam Deck"][st.prompts as usize].into(), y);
    st.prompts = (st.prompts as i32 + d).rem_euclid(5) as u8;
    y += 15;
    let d = opt(cx, "Look for updates", onoff(st.updates), y);
    if d != 0 {
        st.updates ^= true
    }
    y += 15;
    let d = opt(cx, "Language", ["Automatic", "English", "Polski"][st.lang as usize].into(), y);
    st.lang = (st.lang as i32 + d).rem_euclid(3) as u8;
    let bx = b.x2() - 118;
    cx.para(bx, b.y + 4, 116, "The game saves by itself each time you sleep.", SOFT);
    let mut out = Out::Stay;
    if cx.button("Controls", r(bx, b.y + 40, 112, 18), "Controls") {
        out = Out::Go(Menu::Controls)
    }
    if cx.button("Title screen", r(bx, b.y + 62, 112, 18), if playing { "Title screen" } else { "Back" }) {
        out = Out::Title
    }
    if cx.button("Quit", r(bx, b.y + 84, 112, 18), "Quit to desktop") {
        out = Out::Quit
    }
    if sim::lang::now() == sim::lang::Lang::Polish
        && cx.button("she", r(bx, b.y + 122, 112, 18), if st.she { "a farmer (she)" } else { "a farmer (he)" })
    {
        st.she ^= true;
        change = true
    }
    if change && matches!(out, Out::Stay) {
        out = Out::Save
    }
    out
}
/// What every button does, a page for each kind of device. `sel`: 0 follows what is in the player's hands. True when done.
pub fn controls(cx: &mut Cx, a: R, sel: &mut usize) -> bool {
    cx.window(a, "Controls");
    let b = a.inset(10);
    let done = cx.button("ctlback", r(b.x + b.w / 2 - 40, b.y2() - 16, 80, 17), "Back") || cx.inp.hit(Act::Back);
    let now = cx.inp.device;
    let mine = match now {
        Device::Keys => 0,
        Device::Touchpad => 1,
        _ => 2,
    };
    let mut at = if *sel == 0 { mine } else { *sel - 1 };
    let turn = cx.inp.hit(Act::TabNext) as usize + cx.inp.hit(Act::TabPrev) as usize * 2;
    if turn > 0 {
        at = (at + turn) % 3;
        *sel = at + 1
    }
    // the highlight starts on the page that is showing, and follows it
    if turn > 0 || cx.focus.cur.is_none() {
        cx.focus.cur = Some(key(&format!("ctl{at}"), &[]))
    }
    let w = (b.w - 16) / 3;
    for (i, t) in ["Keyboard and mouse", "Trackpad", "Controller"].iter().enumerate() {
        if cx.button_on(&format!("ctl{i}"), r(b.x + 2 + i as i32 * (w + 6), b.y + 5, w, 16), t, i == at, true) {
            *sel = i + 1
        }
    }
    type Row<'a> = (Vec<&'a str>, &'a str);
    let pad = if now.pad() { now } else { Device::Xbox };
    let i = |x: Act| pad.icon(x);
    let rt = if pad == Device::Xbox { "RT" } else { "R2" };
    let (left, right): (Vec<Row>, Vec<Row>) = match at {
        0 => (
            vec![
                (vec!["W", "A", "S", "D"], "Walk"),
                (vec!["Shift"], "Walk slowly"),
                (vec!["lmb", "C"], "Use, place, plant"),
                (vec!["rmb", "E"], "Talk, open, pick up"),
                (vec!["Space"], "Jump, dive"),
                (vec!["wheel", "1", "-", "0"], "Choose from the hotbar"),
                (vec!["R"], "Cast a spell"),
                (vec!["Shift", "R"], "Change spell"),
                (vec!["Esc"], "Pause"),
            ],
            vec![
                (vec!["Tab"], "Bag"),
                (vec!["M"], "Map"),
                (vec!["J"], "Journal"),
                (vec!["Q", "R"], "Turn the tabs"),
                (vec!["lmb", "E"], "Choose"),
                (vec!["rmb", "X"], "Half, or five at once"),
                (vec!["Z"], "Sort the bag"),
                (vec!["+", "-"], "Zoom"),
                (vec!["F11"], "Fullscreen"),
            ],
        ),
        1 => (
            vec![
                (vec!["tap"], "Walk there, or use"),
                (vec!["tap2"], "Talk, open, pick up"),
                (vec!["slide"], "Choose from the hotbar"),
                (vec!["pinch"], "Zoom"),
                (vec!["tap22"], "Map"),
            ],
            vec![
                (vec!["tap"], "Choose"),
                (vec!["tap2"], "Half, or five at once"),
                (vec!["slide"], "Scroll a list"),
                (vec!["Space"], "Jump, dive"),
                (vec!["Tab"], "Bag"),
                (vec!["Esc"], "Pause, back"),
            ],
        ),
        _ => (
            vec![
                (vec!["ls", "dpad"], "Walk"),
                (vec![i(Act::Walk)], "Walk slowly, on or off"),
                (vec![i(Act::Use), rt], "Use, place, plant"),
                (vec![i(Act::Interact)], "Talk, open, pick up"),
                (vec![i(Act::Jump)], "Jump, dive"),
                (vec![i(Act::HotPrev), i(Act::HotNext), "rs"], "Choose from the hotbar"),
                (vec![i(Act::Spell)], "Cast a spell"),
                (vec!["menu"], "Pause"),
            ],
            vec![
                (vec![i(Act::Menu)], "Bag"),
                (vec![i(Act::Map)], "Map"),
                (vec![i(Act::Journal)], "Journal"),
                (vec![i(Act::TabPrev), i(Act::TabNext)], "Turn the tabs"),
                (vec![i(Act::Interact)], "Choose"),
                (vec![i(Act::Alt)], "Half, or five at once"),
                (vec![i(Act::Back)], "Back"),
            ],
        ),
    };
    let half = b.w / 2;
    for (k, (rows, head)) in [(left, "Out and about"), (right, "In menus, and anywhere")].into_iter().enumerate() {
        let x = b.x + 4 + k as i32 * half;
        cx.text(x, b.y + 28, head, BLUE);
        for (n, (keys, what)) in rows.iter().enumerate() {
            let y = b.y + 40 + n as i32 * 15;
            let mut e = x;
            for t in keys {
                e = if *t == "-" && keys.len() == 4 {
                    cx.fill(r(e, y + 6, 3, 1), SOFT);
                    e + 5
                } else {
                    cx.button_icon(e, y, t) + 2
                }
            }
            cx.text(x + 66, y + 2, what, INK);
        }
    }
    if at == 1 {
        cx.para(
            b.x + 4,
            b.y + 134,
            b.w - 8,
            "Everything can be done with one-finger taps alone. The keyboard works alongside. Click to walk is under Settings.",
            SOFT,
        );
    }
    done
}
fn onoff(b: bool) -> String {
    if b { "On" } else { "Off" }.into()
}

// ---------------------------------------------------------------- shops
fn shop(cx: &mut Cx, w: &mut World, id: &str, mem: &mut Mem) -> Out {
    let a = mid(cx, 372, 200);
    let title = match id {
        "store" => "Mina's General Store",
        "inn" => "The Inn",
        "clinic" => "Clinic",
        "smith" => "Emeric's Smithy",
        "ranch" => "Hollis's Ranch",
        "tearoom" => "The Dog-Eared Page",
        "harbour" => "Crane's Chandlery",
        _ => "Zephyrine's Cart",
    };
    cx.window(a, title);
    let b = a.inset(10);
    let v = w.shop_stock(id);
    let la = r(b.x + 2, b.y + 4, 212, b.h - 22);
    let vis = (la.h / 20) as usize;
    let s = cx.list("shop", la, v.len(), vis);
    for k in 0..vis.min(v.len()) {
        let (st, price) = &v[s + k];
        let q = cx.row(key("shop", &[(s + k) as u32]), r(la.x, la.y + k as i32 * 20, la.w - 8, 19));
        let y = la.y + k as i32 * 20;
        cx.stack(w, st, la.x + 3, y + 1);
        let ok = w.p.gold >= *price;
        cx.text_fit(la.x + 24, y + 5, 120, &st.name(), if ok { INK } else { FAINT });
        cx.gold_r(la.x2() - 12, y + 5, *price, if ok { INK } else { RED });
        if q.hot {
            mem.sel = s + k
        }
        if q.click {
            w.buy(st, *price, 1);
        }
        if q.alt {
            let n = 5.min((w.p.gold / price.max(&1)) as u32).max(1);
            w.buy(st, *price, n);
        }
    }
    let x = la.x2() + 6;
    let dw = b.x2() - x - 2;
    cx.well(r(x, b.y + 4, dw, b.h - 22));
    if let Some((st, _)) = v.get(mem.sel) {
        let (n, d) = describe(st, w);
        cx.stack(w, st, x + 6, b.y + 10);
        for (i, l) in font::wrap(&n, dw - 34).iter().enumerate() {
            cx.raw(x + 26, b.y + 10 + i as i32 * 10, l, INK);
        }
        let y = cx.para(x + 7, b.y + 33, dw - 13, &d, SOFT);
        cx.text(x + 7, y + 4, &format!("You have {}", w.p.count(st.id)), BLUE);
    }
    cx.gold_r(b.x2() - 4, b.y2() - 9, w.p.gold, INK);
    cx.prompts(b.x + 4, b.y2() - 9, &[(Act::Interact, "Buy"), (Act::Alt, "Buy five"), (Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn chest(cx: &mut Cx, w: &mut World, at: (MapId, i32, i32)) -> Out {
    let a = mid(cx, 284, 200);
    cx.window(a, "Chest");
    let b = a.inset(10);
    let x = b.x + (b.w - 252) / 2;
    let Some(Obj::Chest(mut c)) = w.obj(at.0, at.1, at.2).cloned() else { return Out::Close };
    let mut dirty = false;
    for i in 0..c.len() {
        let s = c[i].clone();
        let q = cx.slot(
            w,
            key("ch", &[i as u32]),
            x + (i % 12) as i32 * 21,
            b.y + 4 + (i / 12) as i32 * 21,
            s.as_ref(),
            false,
            false,
        );
        if q.click || q.alt {
            if let Some(s) = c[i].take() {
                let k = if q.alt { s.n.div_ceil(2) } else { s.n };
                let left = w.p.give(Stack { n: k, ..s.clone() });
                let rest = s.n - k + left;
                if rest > 0 {
                    c[i] = Some(Stack { n: rest, ..s })
                }
                dirty = true;
                cx.sfx.push("pickup")
            }
        }
    }
    cx.text(x, b.y + 71, "Your bag", SOFT);
    if cx.button("fillc", r(x + 132, b.y + 68, 120, 14), "Stash matching") {
        for i in 0..INV_SIZE {
            if let Some(s) = w.p.inv[i].clone() {
                if s.max() > 1 && c.iter().flatten().any(|k| k.same(&s)) {
                    let mut s = s;
                    sim::world::add_to(&mut c, &mut s);
                    w.p.inv[i] = if s.n > 0 { Some(s) } else { None };
                    dirty = true
                }
            }
        }
    }
    if let Some((i, alt)) = inv_grid(cx, w, x, b.y + 86, &|s| s.id.def().cat == Cat::Quest) {
        if let Some(s) = w.p.inv[i].clone() {
            let k = if alt { s.n.div_ceil(2) } else { s.n };
            let mut m = Stack { n: k, ..s.clone() };
            sim::world::add_to(&mut c, &mut m);
            let rest = s.n - k + m.n;
            w.p.inv[i] = if rest > 0 { Some(Stack { n: rest, ..s }) } else { None };
            dirty = true;
            cx.sfx.push("place")
        }
    }
    if dirty {
        w.put(at.0, at.1, at.2, Obj::Chest(c))
    }
    cx.prompts(b.x + 4, b.y2() - 9, &[(Act::Interact, "Move"), (Act::Alt, "Half"), (Act::Back, "Close")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn ship(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 330, 186);
    cx.window(a, "Shipping Bin");
    let b = a.inset(10);
    let x = b.x + (b.w - 252) / 2;
    cx.well(r(x, b.y + 4, 252, 60));
    let total: i64 = w.ship.iter().map(|s| s.price() as i64 * s.n as i64).sum();
    let mut back = None;
    for (i, s) in w.ship.clone().iter().enumerate().rev().take(22) {
        let k = w.ship.len() - 1 - i;
        let (sx, sy) = (x + 6 + (k % 11) as i32 * 22, b.y + 8 + (k / 11) as i32 * 21);
        let q = cx.slot(w, key("sb", &[i as u32]), sx, sy, Some(s), false, false);
        if q.click {
            back = Some(i)
        }
    }
    if let Some(i) = back {
        let s = w.ship[i].clone();
        if w.p.has_room(&s) {
            w.ship.remove(i);
            w.p.give(s);
        }
    }
    cx.text(x + 6, b.y + 52, "Collected overnight. Click to take back.", SOFT);
    cx.gold_r(x + 248, b.y + 52, total, GOLD);
    if let Some((i, alt)) = inv_grid(cx, w, x, b.y + 72, &|s| s.price() <= 0 || matches!(s.id.def().cat, Cat::Tool | Cat::Quest))
    {
        let n = w.p.inv[i].as_ref().map_or(0, |s| if alt { 1 } else { s.n });
        w.ship_slot(i, n);
    }
    cx.prompts(x, b.y2() - 9, &[(Act::Interact, "Ship stack"), (Act::Alt, "Ship one"), (Act::Back, "Done")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn board(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
    use sim::errand::*;
    let here = w.board_here();
    let cards = w.pinned(here);
    let mine: Vec<&'static Errand> = w.errands.keys().map(|k| errand(k)).filter(|e| e.board == here).collect();
    if here != "town" || mem.sub == 1 {
        let a = mid(cx, 372, 200);
        cx.window(a, BOARDS.iter().find(|b| b.0 == here).unwrap().1);
        let b = a.inset(10);
        if here == "town" && cx.button("jobs", r(b.x2() - 98, b.y + 4, 94, 15), "Odd jobs") {
            mem.sub = 0;
            return Out::Stay;
        }
        cx.text(
            b.x + 4,
            b.y + 6,
            if cards.is_empty() && mine.is_empty() {
                "Nothing pinned up here just now."
            } else {
                "From your neighbours. There's never any hurry."
            },
            SOFT,
        );
        if cards.is_empty() && mine.is_empty() {
            cx.para(b.x + 30, b.y + 70, b.w - 60, "People pin things up once they know you. Stop and talk to them, listen to what's on their minds, and look here again.", SOFT);
        }
        for (i, e) in cards.iter().chain(&mine).enumerate().take(3) {
            let taken = i >= cards.len();
            let c = r(b.x + 4, b.y + 23 + i as i32 * 47, b.w - 8, 45);
            cx.well(c);
            for x in [c.x + 5, c.x2() - 9] {
                cx.fill(r(x, c.y - 2, 4, 5), 0xff7a4a28);
                cx.fill(r(x + 1, c.y - 1, 2, 3), 0xffd8bc84)
            }
            face(cx, w, e.giver, c.x + 6, c.y + 9);
            cx.text(c.x + 36, c.y + 4, &e.title, INK);
            for (k, l) in font::wrap(&e.notice, c.w - 126).iter().take(4).enumerate() {
                cx.raw(c.x + 36, c.y + 14 + k as i32 * 8, l, SOFT);
            }
            if cx.button_on(
                &format!("er{i}"),
                r(c.x2() - 74, c.y + 14, 68, 16),
                if taken { "In hand" } else { "I'll help" },
                !taken,
                !taken,
            ) {
                w.take_errand(&e.id);
                break;
            }
        }
        cx.prompts(b.x + 4, b.y2() - 9, &[(Act::Back, "Leave")]);
        if close_x(cx, a) {
            return Out::Close;
        }
        return Out::Stay;
    }
    let a = mid(cx, 372, 200);
    cx.window(a, "Notice Board");
    let b = a.inset(10);
    let rk = w.rank();
    let (lo, hi) = (RANKS[rk as usize - 1].1, RANKS.get(rk as usize).map(|r| r.1));
    cx.text(b.x + 4, b.y + 6, &format!("Wickmere, Rank {rk}: {}", RANKS[rk as usize - 1].0), INK);
    if let Some(h) = hi {
        cx.bar(r(b.x + 200, b.y + 6, 90, 8), (w.renown - lo) as f32 / (h - lo) as f32, 0xf0b030);
        cx.text(b.x + 294, b.y + 6, &format!("{}/{}", w.renown, h), SOFT);
    }
    if let Some(n) = RANKS.get(rk as usize) {
        cx.text_fit(b.x + 4, b.y + 18, b.w - 8, &format!("Next, {}: {}", n.0, n.2), SOFT)
    }
    if cx.button_on(
        "folk",
        r(b.x2() - 98, b.y2() - 34, 94, 15),
        &if cards.is_empty() { "Neighbours".to_string() } else { format!("Neighbours ({})", cards.len()) },
        !cards.is_empty(),
        true,
    ) {
        mem.sub = 1;
        return Out::Stay;
    }
    if w.rank() > w.rank_claimed && cx.button("claim", r(b.x2() - 110, b.y2() - 16, 106, 16), "Claim reward!") {
        w.claim_rank()
    }
    let rq = w.requests.clone();
    if rq.is_empty() {
        cx.text_mid(b.x + b.w / 2, b.y + 80, "Nothing pinned up today. Look again tomorrow.", SOFT)
    }
    for (i, q) in rq.iter().enumerate().take(4) {
        let (x, y) = (b.x + 4 + (i % 2) as i32 * ((b.w - 8) / 2), b.y + 33 + (i / 2) as i32 * 64);
        let c = r(x, y, (b.w - 14) / 2, 60);
        cx.well(c);
        cx.fill(r(x + c.w / 2 - 2, y - 2, 4, 5), 0xff7a4a28);
        cx.fill(r(x + c.w / 2 - 1, y - 1, 2, 3), 0xffd8bc84);
        face(cx, w, q.npc, x + 3, y + 5);
        cx.icon(q.item, x + 27, y + 4);
        cx.text(x + 45, y + 4, &format!("{} x{}", q.item.def().name, q.n), INK);
        cx.gold(x + 45, y + 15, q.gold, GOLD);
        cx.text(x + 90, y + 15, &format!("by {}", date(q.until)), SOFT);
        for (k, l) in font::wrap(&q.text, c.w - 12).iter().take(2).enumerate() {
            cx.raw(x + 6, y + 28 + k as i32 * 9, l, SOFT);
        }
        let ok = w.p.count(q.item) >= q.n;
        if cx.button_on(&format!("rq{i}"), r(c.x2() - 58, y + 45, 55, 14), if ok { "Deliver" } else { "Need more" }, ok, ok) {
            w.fill_request(i);
            break;
        }
    }
    if let Some(s) = w.current_work() {
        cx.text(
            b.x + 70,
            b.y2() - 9,
            &if w.stage(s.id) == sim::works::Stage::Raising {
                format!("Now building: {}", s.title)
            } else {
                format!("Hands wanted: {}", s.title)
            },
            BLUE,
        );
    }
    cx.prompts(b.x + 4, b.y2() - 9, &[(Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

/// The notice at a job in the village: what it will be, what it still needs, and who is waiting to come.
fn works(cx: &mut Cx, w: &mut World, id: &str) -> Out {
    use sim::works::*;
    let Some(s) = site(id) else { return Out::Close };
    let st = w.stage(id);
    if st == Stage::Done {
        return Out::Close;
    }
    let a = mid(cx, 392, 208);
    cx.window(a, s.title);
    let b = a.inset(10);
    // how it will look
    let pw = r(b.x + 2, b.y + 6, 166, b.h - 10);
    cx.well(pw);
    let season = w.season();
    let im = cx.sprite("plan", &[key(s.id, &[]) as u32, season as u32], || match s.prop {
        "bandstand" => art::ruin::bandstand(2, season, false),
        k => art::build::building(k, matches!(k, "coop" | "barn") as u32, season, false)
            .map(|b| b.0)
            .unwrap_or_else(|| art::props::prop(k, 0, season, 0, false, "")),
    });
    cx.put(im, pw.x + (pw.w - im.w as i32) / 2, pw.y + (134 - im.h as i32) / 2 + 4);
    if s.folk.is_empty() {
        cx.text_mid(pw.x + pw.w / 2, pw.y2() - 27, if s.map == MapId::Farm { "Yours to keep" } else { "For everyone" }, SOFT)
    } else {
        cx.text_mid(pw.x + pw.w / 2, pw.y2() - 45, "Waiting to move in", SOFT);
        let folk: Vec<&str> = if s.id == "bakery" { vec!["toby", "nell"] } else { s.folk.to_vec() };
        let n = folk.len() as i32;
        for (i, f) in folk.iter().enumerate() {
            face(cx, w, npc_ix(f).unwrap(), pw.x + pw.w / 2 - n * 15 + i as i32 * 30 + 3, pw.y2() - 31)
        }
    }
    let (x, wd) = (pw.x2() + 10, b.x2() - pw.x2() - 14);
    let mut y = cx.para(x, b.y + 8, wd, s.plea, SOFT) + 5;
    if st == Stage::Raising {
        let k = &w.works[id];
        let left = k.ready.unwrap_or(w.day).saturating_sub(w.day);
        cx.text(x, y, "Building is under way.", GREEN);
        cx.text(
            x,
            y + 13,
            &if left <= 1 { "Finished by tomorrow morning.".to_string() } else { format!("Finished in {left} days.") },
            INK,
        );
        cx.bar(r(x, y + 28, wd - 4, 8), 1.0 - (left as f32 - 0.5).max(0.0) / (s.days as f32 + 1.0), 0xc89048);
        let today = k.helped == Some(w.day);
        let ok = !today && left > 1 && w.p.stamina >= 25.0;
        if cx.button_on("lend", r(x, y + 46, 120, 18), "Lend a hand", ok, ok) {
            w.help_with_work(id);
        }
        cx.para(
            x,
            y + 70,
            wd,
            if today {
                "You've done your share for today."
            } else if left <= 1 {
                "They're only sweeping up now."
            } else if w.p.stamina < 25.0 {
                "You're too tired to swing a hammer."
            } else {
                "An hour and 25 stamina, once a day. They'll finish a day sooner."
            },
            SOFT,
        );
    } else {
        let mut any = false;
        for (i, (item, n)) in World::work_needs(s).into_iter().enumerate() {
            let got = w.work_given(s, i);
            let have = match item {
                Some(k) => w.p.count(k),
                None => w.p.gold.max(0) as u32,
            };
            any |= got < n && have > 0;
            match item {
                Some(k) => {
                    cx.icon(k, x, y - 3);
                    cx.text(x + 20, y + 1, &k.def().name, INK);
                }
                None => {
                    cx.coin(x + 5, y + 2);
                    cx.text(x + 20, y + 1, "Gold", INK);
                }
            }
            cx.text_r(
                x + wd - 58,
                y + 1,
                &if got >= n { "Done".to_string() } else { format!("{}/{}", commas(got), commas(n)) },
                if got >= n { GREEN } else { INK },
            );
            if got < n {
                cx.text_r(
                    x + wd - 4,
                    y + 1,
                    &if have > 99_999 { "plenty".into() } else { format!("have {}", commas(have)) },
                    if have > 0 { SOFT } else { FAINT },
                )
            }
            y += 17;
        }
        if cx.button_on("putin", r(x, b.y2() - 30, 130, 18), "Hand over what I have", any, any) {
            w.give_to_work(id);
        }
    }
    cx.prompts(x, b.y2() - 8, &[(Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}
fn commas(n: u32) -> String {
    crate::ui::commas(n as i64)
}

fn museum(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 320, 180);
    cx.window(a, "Wickmere Museum");
    let b = a.inset(10);
    let (n, t) = (w.museum.len(), World::museum_total());
    cx.text(b.x + 4, b.y + 6, &format!("On display: {n} of {t}"), INK);
    cx.bar(r(b.x + 130, b.y + 7, 150, 8), n as f32 / t as f32, 0xa880e0);
    cx.para(
        b.x + 4,
        b.y + 20,
        b.w - 8,
        "Juniper would love artefacts, gems, minerals and fish she hasn't catalogued. The next reward is never far away.",
        SOFT,
    );
    let next = [5, 10, 15, 20, 30, 40].into_iter().find(|k| *k > n);
    if let Some(k) = next {
        cx.text(b.x + 4, b.y + 44, &format!("{} more for a gift from Juniper.", k - n), GREEN);
    }
    let x = b.x + (b.w - 252) / 2;
    let dim = {
        let m = w.museum.clone();
        move |s: &Stack| {
            !(matches!(s.id.def().cat, Cat::Artifact | Cat::Gem | Cat::Fish | Cat::Mineral) && !m.contains(s.id.key()))
        }
    };
    if let Some((i, _)) = inv_grid(cx, w, x, b.y + 60, &dim) {
        w.donate(i);
    }
    cx.prompts(b.x + 4, b.y2() - 9, &[(Act::Interact, "Donate"), (Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn perks(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
    let a = mid(cx, 372, 206);
    cx.window(a, "Vesper's Shrine");
    let b = a.inset(10);
    for (i, p) in PERKS.iter().enumerate() {
        let (sk, k) = (p.skill, i % 3);
        let (x, y) = (b.x + 78 + k as i32 * 26, b.y + 4 + sk as i32 * 19);
        if k == 0 {
            cx.icon(it(SKILL_ICONS[sk]), b.x, y);
            cx.text(b.x + 18, y + 5, SKILLS[sk], INK);
        }
        let q = cx.area(key("pk", &[i as u32]), r(x, y, 24, 18));
        let own = w.p.perk(p.id);
        let can = w.p.level(sk) >= p.level;
        cx.fill(r(x, y, 24, 18), if q.hot { 0xffd8bc84 } else { 0xff5f564b });
        cx.fill(
            r(x + 1, y + 1, 22, 16),
            if own {
                0xffc88838
            } else if can && w.p.essence >= p.cost {
                0xff5c7060
            } else if can {
                0xff464038
            } else {
                0xff282421
            },
        );
        if own {
            cx.star(2, x + 9, y + 5)
        } else if can {
            cx.text_mid(x + 12, y + 5, &p.cost.to_string(), INK)
        } else {
            cx.text_mid(x + 12, y + 5, &format!("L{}", p.level), SOFT)
        }
        if q.hot {
            mem.sel = i
        }
        if q.click {
            w.buy_perk(i);
        }
    }
    let x = b.x + 164;
    let dw = b.x2() - x - 2;
    cx.well(r(x, b.y + 4, dw, 110));
    let p = &PERKS[mem.sel.min(26)];
    cx.text(x + 7, b.y + 10, p.name, INK);
    let y = cx.para(x + 7, b.y + 24, dw - 14, p.desc, SOFT);
    cx.text(
        x + 7,
        y + 6,
        &format!("{} level {}", SKILLS[p.skill], p.level),
        if w.p.level(p.skill) >= p.level { GREEN } else { RED },
    );
    cx.text(x + 7, y + 18, &if w.p.perk(p.id) { "Learned".to_string() } else { format!("{} Essence", p.cost) }, BLUE);
    let e = it("moth_dust");
    cx.icon(e, x + 4, b.y + 118);
    cx.text(x + 22, b.y + 123, &format!("You carry {} Essence", w.p.essence), INK);
    cx.para(x + 4, b.y + 138, dw - 4, "'Tend things, and the light finds you.'", SOFT);
    cx.prompts(b.x + 4, b.y2() - 8, &[(Act::Interact, "Learn"), (Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn shrine(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 280, 160);
    cx.window(a, "The Four Flames");
    let b = a.inset(12);
    let names = ["Root", "Tide", "Ember", "Frost"];
    for i in 0..4 {
        let on = w.flag(OFFERS[i].event);
        let x = b.x + 30 + i as i32 * 56;
        cx.icon(it(OFFERS[i].flame), x, b.y + 4);
        if !on {
            cx.fill(r(x, b.y + 4, 16, 16), 0xb0342f2b)
        }
        cx.text_mid(x + 8, b.y + 22, names[i], if on { GREEN } else { FAINT })
    }
    match w.current_offer() {
        None => {
            let s = if (0..4).all(|i| w.flag(OFFERS[i].event)) {
                "Every bowl is alight. What's left to do is below, on the hundredth floor."
            } else {
                "The bowls are quiet. Perhaps there is more to do before the next will answer."
            };
            cx.para(b.x + 6, b.y + 44, b.w - 12, s, SOFT);
        }
        Some(i) => {
            cx.text(b.x + 6, b.y + 38, &format!("The {} flame asks for:", names[i]), INK);
            let mut ok = true;
            for (k, (id, n)) in OFFERS[i].items.iter().enumerate() {
                let h = w.p.count(it(id));
                ok &= h >= *n;
                let (x, y) = (b.x + 10 + (k % 2) as i32 * 124, b.y + 52 + (k / 2) as i32 * 20);
                cx.icon(it(id), x, y);
                cx.text(x + 20, y + 4, &it(id).def().name, INK);
                cx.text_r(x + 112, y + 4, &format!("{h}/{n}"), if ok && h >= *n { GREEN } else { RED });
            }
            if cx.button_on("offer", r(b.x + b.w / 2 - 50, b.y + 98, 100, 18), "Make offering", ok, ok) && w.make_offering() {
                return Out::Close;
            }
        }
    }
    cx.prompts(b.x + 4, b.y2() - 8, &[(Act::Back, "Step away")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn lift(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 268, 172);
    cx.window(a, "The Lift");
    let b = a.inset(10);
    if cx.button("fl0", r(b.x + 4, b.y + 6, 56, 16), if w.p.map == MapId::Mine { "Surface" } else { "Floor 1" }) {
        if w.p.map == MapId::Mine {
            w.warp(MapId::Mountain, 33, 11)
        } else {
            w.enter_floor(1)
        }
        return Out::Close;
    }
    cx.text(b.x + 70, b.y + 10, &format!("Deepest: floor {}", w.deepest), SOFT);
    for k in 1..=20u32 {
        let f = k * 5;
        let (x, y) = (b.x + 4 + ((k - 1) % 4) as i32 * 60, b.y + 28 + ((k - 1) / 4) as i32 * 22);
        let ok = f <= w.deepest;
        if cx.button_on(&format!("fl{f}"), r(x, y, 56, 18), &if ok { f.to_string() } else { "--".into() }, false, ok) {
            w.enter_floor(f);
            return Out::Close;
        }
        let c = [0xff88b068, 0xff58a0c8, 0xffa088c0, 0xffd87040, 0xffc8b078][sim::mine::biome(f) as usize];
        cx.fill(r(x + 4, y + 13, 48, 2), if ok { c } else { FAINT });
    }
    cx.prompts(b.x + 4, b.y2() - 8, &[(Act::Back, "Stay here")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn sleep(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 210, 84);
    cx.window(a, "Bedtime");
    let b = a.inset(12);
    cx.text_mid(b.x + b.w / 2, b.y + 4, &format!("It's {}. Turn in for the night?", w.clock()), INK);
    if cx.button("slp", r(b.x + 8, b.y + 26, 80, 18), "Sleep") {
        w.end_day(false);
        return Out::Close;
    }
    if cx.button("nos", r(b.x2() - 88, b.y + 26, 80, 18), "Not yet") {
        return Out::Close;
    }
    Out::Stay
}

fn smith(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 372, 204);
    cx.window(a, "Emeric's Smithy");
    let b = a.inset(10);
    if cx.button("smshop", r(b.x + 4, b.y + 4, 100, 16), "Buy ore and coal") {
        return Out::Go(Menu::Of(Ui::Shop("smith".into())));
    }
    let g = w.p.count(it("geode"));
    if cx.button_on("geode", r(b.x + 110, b.y + 4, 150, 16), &format!("Crack geode, 25g ({g})"), false, g > 0) {
        w.crack_geode();
    }
    for (i, t) in ["hoe", "can", "axe", "pick", "sword", "rod"].iter().enumerate() {
        let tier = w.p.tier(t);
        let y = b.y + 26 + i as i32 * 23;
        let ra = r(b.x + 12, y, b.w - 16, 21);
        let q = cx.row(key("up", &[i as u32]), ra);
        cx.tool_icon(t, tier, ra.x + 2, y + 2);
        cx.text(ra.x + 22, y + 6, &sim::farm::tool_name(t, tier), INK);
        if tier < 5 {
            let (bar, n, g) = UPGRADES[tier as usize];
            cx.text(ra.x + 134, y + 6, "▶", SOFT);
            cx.tool_icon(t, tier + 1, ra.x + 144, y + 2);
            cx.icon(it(bar), ra.x + 178, y + 2);
            let h = w.p.count(it(bar));
            cx.text(ra.x + 196, y + 6, &format!("{h}/{n}"), if h >= n { GREEN } else { RED });
            cx.gold_r(ra.x2() - 6, y + 6, g, if w.p.gold >= g { INK } else { RED });
            if q.click {
                w.order_upgrade(t);
            }
            if q.hot {
                cx.tip = Some((
                    sim::farm::tool_name(t, tier + 1),
                    match *t {
                        "hoe" | "can" => "Hold the button to work a larger area.",
                        "axe" | "pick" => "Fewer swings, tougher targets.",
                        "sword" => "Hits harder.",
                        _ => "A longer bar while reeling.",
                    }
                    .into(),
                ))
            }
        } else {
            cx.text(ra.x + 178, y + 6, "Perfect", GREEN);
        }
    }
    cx.gold_r(b.x2() - 4, b.y2() - 9, w.p.gold, INK);
    cx.prompts(b.x + 4, b.y2() - 8, &[(Act::Interact, "Upgrade"), (Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn build(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 372, 190);
    cx.window(a, "Bram's Workshop");
    let b = a.inset(10);
    for (i, (what, name, desc, lv)) in [
        ("coop", ["Coop", "Large Coop", "Grand Coop", "Coop"], "Room for chickens, ducks and rabbits.", w.coop),
        ("barn", ["Barn", "Large Barn", "Grand Barn", "Barn"], "Room for cows, sheep and friends.", w.barn),
        ("farmhouse", ["Bigger house", "Finest house", "House", "House"], "More room, and a better kitchen.", w.p.house),
    ]
    .into_iter()
    .enumerate()
    {
        let y = b.y + 6 + i as i32 * 46;
        let c = r(b.x + 12, y, b.w - 16, 43);
        let q = cx.row(key("bd", &[i as u32]), c);
        cx.text(c.x + 5, y + 3, name[lv.min(3) as usize], INK);
        cx.text(c.x + 5, y + 15, desc, SOFT);
        match build_cost(w, what) {
            Some((g, mats, d)) => {
                let mut x = c.x + 4;
                for (m, n) in mats {
                    cx.icon(it(m), x, y + 25);
                    let h = w.p.count(it(m));
                    x = cx.text(x + 18, y + 30, &format!("{h}/{n}"), if h >= n { GREEN } else { RED }) + 8
                }
                cx.text(x + 6, y + 30, &format!("{d} days"), SOFT);
                cx.gold_r(c.x2() - 6, y + 4, g, if w.p.gold >= g { INK } else { RED });
                if q.click {
                    w.order_build(what);
                }
            }
            None if lv == 0 => {
                cx.text(
                    c.x + 5,
                    y + 30,
                    if what == "farmhouse" {
                        "Get the roof mended before you add to it."
                    } else {
                        "The old one on your farm needs mending first. Go and look it over."
                    },
                    FAINT,
                );
            }
            None => {
                cx.text(
                    c.x + 5,
                    y + 30,
                    if lv >= if what == "farmhouse" { 2 } else { 3 } {
                        "As grand as it gets."
                    } else {
                        "Bram needs a higher town rank for this."
                    },
                    FAINT,
                );
            }
        }
    }
    if let Some((q, d)) = &w.build_queue {
        cx.text(b.x + 100, b.y2() - 9, &format!("Building: {q}, ready {}", date(*d)), BLUE);
    }
    cx.gold_r(b.x2() - 4, b.y2() - 9, w.p.gold, INK);
    cx.prompts(b.x + 4, b.y2() - 8, &[(Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn ranch(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 372, 200);
    cx.window(a, "Hollis's Ranch");
    let b = a.inset(10);
    if cx.button("rshop", r(b.x2() - 104, b.y + 4, 100, 16), "Feed and treats") {
        return Out::Go(Menu::Of(Ui::Shop("ranch".into())));
    }
    let caps = sim::farm::COOP_CAP;
    cx.text(
        b.x + 6,
        b.y + 8,
        &format!(
            "Coop {}/{}   Barn {}/{}   Hay {}",
            w.animals_in(false),
            caps[w.coop as usize],
            w.animals_in(true),
            caps[w.barn as usize],
            w.hay
        ),
        SOFT,
    );
    for (i, k) in sim::farm::ANIMALS.iter().enumerate() {
        let (x, y) = (b.x + 12 + (i % 2) as i32 * (b.w / 2 - 4), b.y + 26 + (i / 2) as i32 * 33);
        let c = r(x, y, b.w / 2 - 18, 31);
        let q = cx.row(key("an", &[i as u32]), c);
        let f = if q.hot { (cx.t * 5.0) as u32 % 4 } else { 0 };
        let s = cx.sprite("pet", &[i as u32, 0, 0, Dir::Right as u32, f], || {
            art::critters::animal(k.id, 0, false, Dir::Right, f as u8)
        });
        cx.put(s, x + 1, y + 1);
        cx.text(x + 36, y + 4, k.name, INK);
        cx.gold(x + 36, y + 17, k.price, if w.p.gold >= k.price { INK } else { RED });
        cx.icon(it(k.product), c.x2() - 19, y + 8);
        if q.hot {
            cx.tip = Some((
                k.name.into(),
                format!(
                    "Lives in the {}. Gives {} every {}.",
                    if k.barn { "barn" } else { "coop" },
                    it(k.product).def().name.to_lowercase(),
                    if k.every == 1 { "day".into() } else { format!("{} days", k.every) }
                ),
            ))
        }
        if q.click {
            w.buy_animal(k.id);
        }
    }
    cx.gold_r(b.x2() - 4, b.y2() - 9, w.p.gold, INK);
    cx.prompts(b.x + 4, b.y2() - 8, &[(Act::Interact, "Adopt"), (Act::Back, "Leave")]);
    if close_x(cx, a) {
        return Out::Close;
    }
    Out::Stay
}

fn festival(cx: &mut Cx, w: &mut World) -> Out {
    let Some(f) = &w.fest else { return Out::Close };
    let d = &DATA.fests[f.def];
    let a = mid(cx, 330, 126);
    cx.window(a, &d.name);
    let b = a.inset(12);
    let l = &DATA.npcs[d.host].look;
    crate::hud::bust(cx, l, "happy", b.x - 2, b.y + 4);
    cx.para(b.x + 98, b.y + 8, b.w - 100, &d.intro, INK);
    if cx.button("fgo", r(b.x + 100, b.y + 76, 90, 18), "Let's begin!") {
        match d.kind.as_str() {
            "dance" => return Out::Go(Menu::Pick(Pick::Dance)),
            "potluck" => return Out::Go(Menu::Pick(Pick::Potluck)),
            "gifts" => return Out::Go(Menu::Pick(Pick::Gifts)),
            _ => {
                w.fest_start(None);
                return Out::Close;
            }
        }
    }
    if cx.button("fno", r(b.x + 198, b.y + 76, 90, 18), "Not yet") {
        return Out::Close;
    }
    Out::Stay
}
fn pick(cx: &mut Cx, w: &mut World, p: &Pick) -> Out {
    match p {
        Pick::Dance => {
            let v: Vec<usize> = (0..DATA.npcs.len()).filter(|i| DATA.npcs[*i].romance && w.npcs[*i].met).collect();
            let a = mid(cx, 330, 150);
            cx.window(a, "Ask someone to dance");
            let b = a.inset(12);
            if v.is_empty() {
                cx.text(b.x + 6, b.y + 10, "You don't know anybody well enough yet.", SOFT);
            }
            for (k, i) in v.iter().enumerate() {
                let c = r(b.x + 12 + (k % 2) as i32 * 148, b.y + 6 + (k / 2) as i32 * 25, 138, 24);
                let q = cx.row(key("dn", &[*i as u32]), c);
                face(cx, w, *i, c.x + 2, c.y + 1);
                cx.text(c.x + 28, c.y + 2, &DATA.npcs[*i].first, INK);
                cx.hearts(c.x + 28, c.y + 13, w.npcs[*i].hearts(), 10);
                if q.click {
                    w.fest_start(Some(*i));
                    return Out::Close;
                }
            }
        }
        _ => {
            let pot = *p == Pick::Potluck;
            let a = mid(cx, 290, 136);
            cx.window(a, if pot { "Add to the pot" } else { "Choose a gift" });
            let b = a.inset(12);
            let s = if pot {
                "What will you share with the whole village?".to_string()
            } else {
                format!("Your secret friend this year is {}!", DATA.npcs[w.secret_friend()].first)
            };
            cx.text(b.x + 6, b.y + 4, &s, INK);
            if let Some((i, _)) = inv_grid(cx, w, b.x + (b.w - 252) / 2, b.y + 20, &|s| !s.giftable() || pot && s.energy() == 0) {
                if w.p.inv[i].as_ref().is_some_and(|s| s.giftable()) {
                    w.fest_start(Some(i));
                    return Out::Close;
                }
            }
        }
    }
    Out::Stay
}

fn summary(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 330, 196);
    let s = w.last_summary.clone();
    cx.window(a, &format!("{} {}, Year {}", SEASONS[w.season()], w.dom(), w.year()));
    let b = a.inset(12);
    if s.passed_out {
        cx.text(b.x + 4, b.y + 6, "You collapsed. Somebody carried you home.", RED);
    } else {
        cx.text(b.x + 4, b.y + 6, "A new morning. Shipped yesterday:", INK);
    }
    cx.well(r(b.x + 2, b.y + 18, b.w - 4, 76));
    if s.lines.is_empty() {
        cx.text(b.x + 10, b.y + 26, "Nothing. The bin sits by your house.", SOFT);
    }
    for (i, (n, k, g)) in s.lines.iter().enumerate().take(12) {
        let (x, y) = (b.x + 8 + (i % 2) as i32 * (b.w / 2 - 2), b.y + 23 + (i / 2) as i32 * 12);
        cx.text_fit(x, y, 92, &format!("{n} x{k}"), INK);
        cx.gold_r(x + b.w / 2 - 12, y, *g, GOLD)
    }
    cx.text(b.x + 6, b.y + 99, "Total", INK);
    cx.gold_r(b.x + b.w / 2 - 8, b.y + 99, s.total, GOLD);
    cx.text(b.x + b.w / 2 + 8, b.y + 99, &format!("Renown +{}", s.renown), BLUE);
    let mut y = b.y + 113;
    for n in s.notes.iter().take(4) {
        if y > b.y2() - 34 {
            break;
        }
        y = cx.para(b.x + 6, y, b.w - 12, n, SOFT)
    }
    if cx.button("morning", r(b.x + b.w / 2 - 50, b.y2() - 17, 100, 18), "Good morning") {
        return Out::Close;
    }
    if cx.inp.hit(Act::Use) {
        return Out::Close;
    }
    Out::Stay
}

fn note(cx: &mut Cx, s: &str) -> Out {
    let lines = font::wrap(s, 236);
    let a = mid(cx, 270, lines.len() as i32 * 12 + 36);
    cx.panel(a);
    for (i, l) in lines.iter().enumerate() {
        cx.raw(a.x + (a.w - font::raw_w(l)) / 2, a.y + 12 + i as i32 * 12, l, INK);
    }
    let k = cx.inp;
    cx.text_mid(a.x + a.w / 2, a.y2() - 17, "▼", SOFT);
    if k.left_pressed || k.hit(Act::Interact) || k.hit(Act::Use) || k.hit(Act::Jump) {
        return Out::Close;
    }
    Out::Stay
}
