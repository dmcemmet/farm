//! The journal: what you've said you would do, what is waiting to be collected, and the stories that are over.
use super::*;
use sim::quests::{Job, Sort};

const PAGES: [&str; 7] = ["All", "Story", "Town", "Neighbours", "Requests", "Told", "Done"];
const ROW: i32 = 23;

/// A small picture for where a job comes from, when it doesn't come from a neighbour.
fn badge(cx: &mut Cx, w: &World, j: &Job, x: i32, y: i32) {
    match (j.who, j.sort) {
        (Some(i), _) => face(cx, w, i, x, y),
        (_, Sort::Story) => cx.icon(it("heat_scroll"), x + 3, y + 3),
        (_, Sort::Town) => cx.icon(it("wood"), x + 3, y + 3),
        _ => cx.icon(it("turnip_seeds"), x + 3, y + 3),
    }
}
fn kind(j: &Job) -> &'static str {
    match j.sort {
        Sort::Story => "Story",
        Sort::Town => "For the town",
        Sort::Neighbour => "For a neighbour",
        Sort::Request => "From the board",
        Sort::First => "First steps",
    }
}

/// The journal: a list on the left, and the one chosen on the right.
pub(super) fn journal(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let mut v = match mem.sub {
        5 => w.finished(true),
        6 => w.finished(false),
        _ => w.jobs(),
    };
    match mem.sub {
        1 => v.retain(|j| j.sort == Sort::Story),
        2 => v.retain(|j| matches!(j.sort, Sort::Town | Sort::First)),
        3 => v.retain(|j| j.sort == Sort::Neighbour),
        4 => v.retain(|j| j.sort == Sort::Request),
        _ => {}
    }
    let foot = b.y2() - 14;
    let la = r(b.x + 2, b.y + 20, 168, (foot - b.y - 24) / ROW * ROW);
    let vis = (la.h / ROW).max(1) as usize;
    let s = cx.list("jr", la, v.len(), vis);
    let mut take = None;
    for (k, j) in v.iter().enumerate().skip(s).take(vis) {
        let a = r(la.x, la.y + (k - s) as i32 * ROW, la.w - 7, ROW - 1);
        let keys = !cx.focus.mouse;
        let q = cx.row(key("jr", &[k as u32]), a);
        if q.click || q.hot && keys {
            mem.sel = k
        }
        // a button is enough; the mouse has one to click on
        if q.click && keys && j.ready {
            take = Some(j.id.clone())
        }
        if mem.sel == k && !q.hot {
            cx.fill(a, 0x28d8c8a4);
            cx.fill(r(a.x, a.y, 2, a.h), BRASS)
        }
        badge(cx, w, j, a.x + 4, a.y);
        let now = j.parts.iter().find(|p| !p.done).or(j.parts.last());
        let of = j.of.or(now.and_then(|p| p.of)).filter(|_| !j.done);
        let n = of.map(|(h, n)| format!("{h}/{n}"));
        let right = if j.ready { 14 } else { n.as_ref().map_or(0, |n| font::text_w(n) + 4) };
        cx.text_fit(a.x + 29, a.y + 2, a.w - 33 - right, &j.title, if j.sort == Sort::Story { GOLD } else { INK });
        if j.ready {
            let bob = (cx.t * 2.0) as i32 % 2;
            cx.star(2, a.x2() - 13, a.y + 3 - bob)
        } else if let Some(n) = &n {
            cx.text_r(a.x2() - 3, a.y + 2, n, if of.is_some_and(|o| o.0 >= o.1) { GREEN } else { SOFT })
        }
        let line = if j.ready { "Your reward is waiting." } else { now.map_or(j.text.as_str(), |p| p.text.as_str()) };
        cx.text_fit(a.x + 29, a.y + 12, a.w - 33, line, if j.ready { GREEN } else { FAINT });
        if w.follow.as_ref() == Some(&j.id) {
            cx.fill(r(a.x2() - 2, a.y + 2, 2, a.h - 4), 0xffc4503c)
        }
    }
    mem.sel = mem.sel.min(v.len().saturating_sub(1));
    let x = la.x2() + 3;
    let pane = r(x, b.y + 20, b.x2() - x - 1, foot - b.y - 23);
    cx.well(pane);
    let out = match v.get(mem.sel) {
        Some(j) => detail(cx, w, j, pane, mem, &mut take),
        None => {
            let t = match mem.sub {
                3 => "Nobody has asked you for anything. The neighbours pin up notices in the square, at the inn, by the harbour and at the mine.",
                4 => "You haven't taken any requests. They hang on the board in the square.",
                5 => "No story has come to its end yet.",
                6 => "Nothing finished yet.",
                _ => "Nothing in hand just now.",
            };
            cx.para(pane.x + 9, pane.y + 9, pane.w - 18, t, SOFT);
            Out::Stay
        }
    };
    if let Some(id) = take {
        w.collect(&id);
    }
    // the pages, each as wide as its name needs
    let wide: Vec<i32> = PAGES.iter().map(|t| font::text_w(t)).collect();
    let spare = (b.w - 2 - wide.iter().sum::<i32>()) / PAGES.len() as i32;
    let mut px = b.x + 1;
    for (i, t) in PAGES.iter().enumerate() {
        let a = r(px, b.y, wide[i] + spare - 2, 15);
        px += wide[i] + spare;
        if cx.button_on(&format!("jp{i}"), a, t, mem.sub == i, true) && mem.sub != i {
            mem.sub = i;
            mem.sel = 0
        }
    }
    // the town, what's coming, and the calendar
    cx.text(b.x + 4, foot + 4, &format!("Town Rank {}: {}", w.rank(), RANKS[w.rank() as usize - 1].0), SOFT);
    if let Some(f) = next_fest(w) {
        cx.text_r(b.x2() - 82, foot + 4, &format!("Coming up: {}", f.0), SOFT)
    }
    if cx.button("jrcal", r(b.x2() - 76, foot, 74, 15), "Calendar") {
        return Out::Go(Menu::Of(Ui::Calendar));
    }
    out
}

/// One job in full, with its steps, its reward and the buttons to follow or collect.
fn detail(cx: &mut Cx, w: &mut World, j: &Job, a: R, mem: &mut Mem, take: &mut Option<String>) -> Out {
    let (x, tw) = (a.x + 9, a.w - 18);
    let mut y = a.y + 7;
    for l in font::wrap(&j.title, tw) {
        cx.raw(x, y, &l, if j.sort == Sort::Story { GOLD } else { INK });
        y += 10
    }
    let from = match j.who {
        Some(i) => format!("{}: {}", sim::lang::tr(kind(j)), sim::lang::tr(&DATA.npcs[i].first)),
        None => sim::lang::tr(kind(j)).into_owned(),
    };
    cx.raw(x, y, &from, FAINT);
    y += 12;
    cx.fill(r(x, y, tw, 1), 0xff5f564b);
    y += 5;
    // from the bottom up: buttons, then what it pays
    let base = a.y2() - 21;
    let low = base - 22;
    cx.text(x, low + 5, if j.done && !j.ready { "It paid" } else { "Pays" }, SOFT);
    let mut ix = x + font::text_w(if j.done && !j.ready { "It paid" } else { "Pays" }) + 6;
    for (k, n) in &j.reward {
        if k == "g" {
            let t = format!("{n}");
            cx.coin(ix + 1, low + 6);
            cx.text(ix + 12, low + 5, &t, INK);
            ix += 20 + font::text_w(&t)
        } else {
            cx.stack(w, &Stack::new(it(k), *n), ix, low);
            let tip = it(k).def();
            if cx.focus.mouse && cx.ptr.is_some_and(|p| r(ix, low, 17, 17).has(p)) {
                cx.tip = Some((tip.name.clone(), tip.desc.clone()))
            }
            ix += 22
        }
    }
    // what to do; once a story is over, what happened
    let room = |y: i32| ((low - 3 - y) / 10).max(0) as usize;
    let over = j.done && !j.text.is_empty() && j.sort == Sort::Story;
    let lines = font::wrap(&j.text, tw);
    let keep = if over { lines.len() } else { 5 };
    for l in lines.iter().take(keep.min(room(y))) {
        cx.raw(x, y, l, if over { INK } else { SOFT });
        y += 10
    }
    y += 4;
    if !over {
        // the steps behind are ticked, and the one in hand stands out; when there are many the oldest are left out
        let mut v: Vec<(bool, Option<ItemId>, Vec<String>, Option<(u32, u32)>)> = j
            .parts
            .iter()
            .map(|p| (p.done, p.item, font::wrap(&p.text, tw - 14 - if p.of.is_some() { 30 } else { 0 }), p.of))
            .collect();
        while v.iter().map(|p| p.2.len()).sum::<usize>() > room(y) && v.len() > 1 {
            v.remove(0);
        }
        for (done, _, ls, of) in v {
            tick(cx, x, y, done);
            if let Some((h, n)) = of {
                cx.text_r(x + tw, y, &format!("{h}/{n}"), if h >= n { GREEN } else { RED })
            }
            for l in ls {
                cx.raw(x + 13, y, &l, if done { FAINT } else { INK });
                y += 10
            }
            y += 1
        }
        if j.parts.is_empty() {
            if let Some((h, n)) = j.of {
                cx.bar(r(x, y + 1, tw - 44, 8), h as f32 / n.max(1) as f32, 0x68c050);
                cx.text_r(x + tw, y, &format!("{h}/{n}"), INK)
            }
        }
    }
    let half = (tw - 4) / 2;
    if j.ready {
        if cx.button_on("collect", r(x, base, tw, 17), "Collect the reward", true, true) {
            *take = Some(j.id.clone())
        }
        return Out::Stay;
    }
    if j.done {
        return Out::Stay;
    }
    let on = w.follow.as_ref() == Some(&j.id);
    if cx.button_on("follow", r(x, base, half, 17), if on { "Following" } else { "Follow" }, on, true) {
        w.follow = (!on).then(|| j.id.clone())
    }
    if let Some((m, ..)) = w.job_at(&j.id) {
        if cx.button("jmap", r(x + half + 4, base, half, 17), "Show on the Map") {
            w.follow = Some(j.id.clone());
            mem.area = area_of(m);
            mem.sub = 1;
            return Out::Go(Menu::Bag(Tab::Map));
        }
    }
    Out::Stay
}

fn tick(cx: &mut Cx, x: i32, y: i32, done: bool) {
    cx.frame(r(x, y, 9, 9), if done { 0xff6c7c62 } else { BRASS });
    if done {
        for (i, d) in [(1, 4), (2, 5), (3, 6), (4, 5), (5, 4), (6, 3), (7, 2)] {
            cx.fill(r(x + i, y + d - 1, 1, 2), GREEN)
        }
    }
}
