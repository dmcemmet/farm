//! The neighbours and what is known about them.
use super::*;

pub(super) fn face(cx: &mut Cx, w: &World, i: usize, x: i32, y: i32) {
    // the head from the walking sprite
    let l = &w.look(i);
    let s = cx.sprite("head", &[i as u32], || art::chars::face(l));
    cx.put(s, x, y);
}

pub(super) fn people(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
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
