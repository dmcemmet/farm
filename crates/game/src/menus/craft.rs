//! Crafting and cooking.
use super::*;

/// Where things are made, and so which of them can be.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum At {
    Bag,
    Stove,
    Anvil,
}

/// Making things: by hand, at the stove or at the anvil, which are the same page with other recipes.
pub(super) fn recipes(cx: &mut Cx, w: &mut World, place: At, mem: &mut Mem, at: Option<R>) -> Out {
    let cooking = place == At::Stove;
    let (b, own) = match at {
        Some(b) => (b, None),
        None => {
            let a = mid(cx, 380, 196);
            cx.window(a, if cooking { "Kitchen" } else { "Anvil" });
            (a.inset(10), Some(a))
        }
    };
    let list: Vec<&Recipe> = {
        let mut v: Vec<&Recipe> = DATA.recipes.iter().filter(|r| (r.cooking, r.forge) == (cooking, place == At::Anvil)).collect();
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
        if place == At::Anvil {
            // what it does, without having to make it first
            let t = crate::ui::describe(&Stack::new(rc.out, 1), w).1;
            for l in t.lines().skip(1) {
                y = cx.para(x + 7, y, iw, l, GREEN)
            }
            y += 4
        }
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
    cx.prompts(
        b.x + 4,
        b.y2() - 9,
        &[
            (
                Act::Interact,
                match place {
                    At::Stove => "Cook",
                    At::Bag => "Craft",
                    At::Anvil => "Forge",
                },
            ),
            (Act::Alt, "Make five"),
        ],
    );
    if let Some(a) = own {
        if close_x(cx, a) {
            return Out::Close;
        }
    }
    Out::Stay
}
