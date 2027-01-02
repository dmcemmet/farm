//! The neighbours and what is known about them.
use super::*;

pub(crate) fn face(cx: &mut Cx, w: &World, i: usize, x: i32, y: i32) {
    // the head from the walking sprite
    let l = &w.everyday(i);
    let s = cx.sprite("head", &[i as u32], || art::chars::face(l));
    cx.put(s, x, y);
}

/// What you know of somebody's story, over the whole page.
fn story(cx: &mut Cx, w: &mut World, b: R, i: usize, mem: &mut Mem) -> Out {
    w.fresh.remove(&i);
    let d = &DATA.npcs[i];
    crate::hud::bust(cx, &w.everyday(i), "", b.x + 3, b.y + 5);
    let mut y = b.y + 108;
    for l in font::fold(&d.name, 98) {
        cx.raw(b.x + 5, y, &l, INK);
        y += 10
    }
    y = cx.para(b.x + 5, y + 2, 98, &d.role, SOFT) + 3;
    cx.hearts(b.x + 5, y, w.npcs[i].hearts(), 10);
    if cx.button("back", r(b.x + 3, b.y2() - 19, 98, 17), "Everybody") {
        mem.sub = 0;
        cx.focus.reset()
    }
    let a = r(b.x + 110, b.y + 2, b.w - 112, b.h - 4);
    cx.well(a);
    let t = a.inset(9);
    let mut lines = vec![];
    for (k, p) in w.story_of(i).iter().enumerate() {
        if k > 0 {
            lines.push(String::new())
        }
        lines.extend(font::wrap(p, t.w - 10))
    }
    if lines.is_empty() {
        lines = font::wrap("You don't know much yet. People tell you about themselves when they know you better.", t.w - 10)
    }
    // the space between two pieces is half a line
    let tall = |v: &[String]| v.iter().map(|l| if l.is_empty() { 5 } else { 10 }).sum::<i32>();
    let steps = (0..lines.len()).take_while(|k| tall(&lines[*k..]) > t.h).count();
    let vis = lines.len() - steps;
    let s = cx.reel("story", t, lines.len(), vis);
    let mut y = t.y;
    for l in &lines[s..] {
        if y + 9 > t.y2() {
            break;
        }
        cx.raw(t.x, y, l, INK);
        y += if l.is_empty() { 5 } else { 10 }
    }
    Out::Stay
}

/// The neighbours, best known first. Choosing one opens their page.
pub(super) fn people(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    if let Some(i) = mem.sub.checked_sub(1) {
        return story(cx, w, b, i.min(DATA.npcs.len() - 1), mem);
    }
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
        if q.click && w.npcs[i].met {
            mem.sub = i + 1;
            cx.focus.reset()
        }
        if w.npcs[i].met {
            if w.fresh.contains(&i) {
                cx.star(2, a.x2() - 62, a.y + 7)
            }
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
        cx.para(x + 8, b.y + 10, 150, "You haven't met yet. Say hello when you see them around the town.", SOFT);
        return Out::Stay;
    }
    let l = &w.everyday(i);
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
    let st = if w.date_tonight() == Some(i) {
        "Meeting you this evening"
    } else if w.flag("engaged") && w.p.spouse.is_none() && w.stat("fiance") == i as u32 + 1 {
        "Going to marry you"
    } else if w.p.spouse == Some(i) {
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
    let new = w.fresh.contains(&i);
    if cx.button_on(
        "story",
        r(x + 5, b.y2() - 22, b.x2() - x - 11, 17),
        if new { "Something new" } else { "Their story" },
        new,
        true,
    ) {
        mem.sub = i + 1;
        cx.focus.reset()
    }
    Out::Stay
}
