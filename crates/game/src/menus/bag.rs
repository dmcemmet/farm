//! The bag, and the pieces every screen with an inventory shares.
use super::*;

pub(super) fn tab_icon(i: usize) -> Img {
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

pub(super) fn inv_grid(cx: &mut Cx, w: &World, x: i32, y: i32, dim: &dyn Fn(&Stack) -> bool) -> Option<(usize, bool)> {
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

pub(super) fn items(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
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

pub(super) fn chest(cx: &mut Cx, w: &mut World, at: (MapId, i32, i32)) -> Out {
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
    foot(cx, a, b, &[(Act::Interact, "Move"), (Act::Alt, "Half"), (Act::Back, "Close")])
}

pub(super) fn ship(cx: &mut Cx, w: &mut World) -> Out {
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
    foot(cx, a, R { x: x - 4, ..b }, &[(Act::Interact, "Ship stack"), (Act::Alt, "Ship one"), (Act::Back, "Done")])
}
