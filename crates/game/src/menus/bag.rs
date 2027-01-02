//! The bag, and the pieces every screen with an inventory shares.
use super::*;

/// The tabs along the top of the menu: one family of little pictures, lit from the top left.
pub(super) fn tab_icon(i: usize) -> Img {
    type Art = (&'static [&'static str], &'static [(char, u32)]);
    let (rows, cols): Art = match i {
        // a satchel
        0 => (
            &[
                "....hhhhhh....",
                "...h......h...",
                "..LLLLLLLLLL..",
                ".LLmmmmmmmmmm.",
                ".Lmmmmmmmmmmm.",
                ".mmmmmmmmmmmd.",
                ".ddmmmGgmmmdd.",
                ".mmddmggmddmm.",
                ".LmmmdggdmmmD.",
                ".LmmmmmmmmmdD.",
                ".mmmmmmmmmddD.",
                "..DDDDDDDDDD..",
            ],
            &[
                ('h', 0x7c4a30),
                ('L', 0xdca468),
                ('m', 0xb87c48),
                ('d', 0x945a34),
                ('D', 0x744228),
                ('G', 0xfff0b0),
                ('g', 0xe8b848),
            ],
        ),
        // a hammer, and a nail for it
        1 => (
            &[
                "....SSs.......",
                "...SSsss......",
                "..SSsssss.....",
                "..ssssssdd....",
                "...ssssddd....",
                "....ssdWw.....",
                ".....d.wWo....",
                ".nnn....wWo...",
                "..n......wWo..",
                "..n.......wWo.",
                "..n........wo.",
                "..n...........",
            ],
            &[
                ('S', 0xe4e8e8),
                ('s', 0xacb4b8),
                ('d', 0x788088),
                ('W', 0xe0b078),
                ('w', 0xb8804c),
                ('o', 0x8c5834),
                ('n', 0xc8ccc8),
            ],
        ),
        // a star
        2 => (
            &[
                "......Yy......",
                "......Yy......",
                ".....YYyy.....",
                ".....Yyyy.....",
                ".YYYYYyyyyyyo.",
                "..Yyyyyyyyyo..",
                "...Yyyyyyyo...",
                "...Yyyyyyyo...",
                "...Yyyyyyyo...",
                "..Yyyyooyyyo..",
                "..Yyo....oyo..",
                "..oo......oo..",
            ],
            &[('Y', 0xfff0a8), ('y', 0xf0c048), ('o', 0xc88830)],
        ),
        // two neighbours
        3 => (
            &[
                "..hhhh........",
                ".hhhhhh..kkkk.",
                ".hhfffh.kkkkkk",
                ".hfefeh.kkfffk",
                "..ffff..kfefek",
                "...ff...k.ff.k",
                ".Ggggg....ff..",
                "Ggggggg.Rrrrr.",
                "Gggcggg.Rrrrrr",
                "Ggggggt.Rrcrrd",
                "Ggggggt.Rrrrrd",
                "gggggtt.rrrrdd",
            ],
            &[
                ('h', 0xa8683c),
                ('k', 0xe0b860),
                ('f', 0xf0c49c),
                ('e', 0x4c3430),
                ('G', 0x9cc48c),
                ('g', 0x6c9c6c),
                ('t', 0x4c7854),
                ('R', 0xe89478),
                ('r', 0xcc6450),
                ('d', 0xa04840),
                ('c', 0xf4ecd8),
            ],
        ),
        // the journal: something wants doing
        4 => (
            &[
                "..BBBBBBBBBB..",
                ".sBbbbbbbbbbp.",
                ".sBbbbGgbbbbp.",
                ".sBbbbGgbbbbp.",
                ".sBbbbGgbbbbp.",
                ".sBbbbGgbbbbp.",
                ".sBbbbggbbbbp.",
                ".sBbbbbbbbbbp.",
                ".sBbbbGgbbbbp.",
                ".sbbbbbbbbbbp.",
                ".sPPPPPPPrPPp.",
                "..ssssssrrrs..",
            ],
            &[
                ('B', 0x7caca0),
                ('b', 0x4c8078),
                ('s', 0x345850),
                ('G', 0xfff0b0),
                ('g', 0xe8b848),
                ('P', 0xf8f0dc),
                ('p', 0xd8c8a4),
                ('r', 0xd05844),
            ],
        ),
        // what you have found
        5 => (
            &[
                ".oo........oo.",
                "oYYo.k..k.oYYo",
                "oYyyo.kk.oyyyo",
                "oYyyyokkoyyyyo",
                "oyyyyykkyyyyyo",
                ".oyywykkywyyo.",
                "..oooykkyooo..",
                ".oRRrokkorrro.",
                ".oRrrokkorrro.",
                ".orro.kk.orro.",
                "..oo..kk..oo..",
                "......k.......",
            ],
            &[
                ('o', 0x8c4428),
                ('Y', 0xffd888),
                ('y', 0xf0a040),
                ('w', 0xfff4dc),
                ('R', 0xf0906c),
                ('r', 0xd86848),
                ('k', 0x54403c),
            ],
        ),
        // a folded map
        6 => (
            &[
                "....qqqqq.....",
                "PpppqqqqqPppp.",
                "PGGpqqqqqPbbb.",
                "PGGGqqgqqPbbb.",
                "PpGpqrrqqPpbb.",
                "Pppprqqrqpppb.",
                "PprpqqqqrPppp.",
                "PrppqqqqqrpXpX",
                "PpppqqqqqPppX.",
                "PppgGqqqqPpXpX",
                "PpggGqqqqPppp.",
                "....qqqqq.....",
            ],
            &[
                ('P', 0xfcf0cc),
                ('p', 0xecd8a8),
                ('q', 0xd0b480),
                ('G', 0x88b068),
                ('g', 0x6c9858),
                ('b', 0x6cacc0),
                ('r', 0xa8603c),
                ('X', 0xc84030),
            ],
        ),
        // a cog
        _ => (
            &[
                ".....SSss.....",
                ".Ss..Ssss..ss.",
                ".SSsSssssssss.",
                "..Sssssssssd..",
                "..Sss....ssd..",
                "SSss......sddd",
                "Ssss......sddd",
                "..sss....ssd..",
                "..sssssssddd..",
                ".sssssssdsddd.",
                ".ss..sddd..dd.",
                ".....dddd.....",
            ],
            &[('S', 0xe8d8b0), ('s', 0xc4a878), ('d', 0x947850)],
        ),
    };
    let mut m = Img::new(16, 14);
    m.blit(&Img::text(rows, cols), 1, 1);
    m.outline();
    m
}

/// The bag, three rows of twelve. Gives back the slot that was pressed, and whether with the other button.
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

/// The bag's page, with the farmer and what they are wearing.
pub(super) fn items(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let gx = b.x + (b.w - 252) / 2;
    let hit = inv_grid(cx, w, gx, b.y + 2, &|_| false);
    if let Some((i, alt)) = hit {
        if !(alt && mem.hand.is_none() && w.put_on(i)) {
            click_stack(&mut w.p.inv[i], &mut mem.hand, alt);
            cx.sfx.push("ui_ok")
        }
    }
    let y = b.y + 76;
    // the farmer
    cx.well(r(b.x + 2, y, 72, 118));
    cx.face(&w.p.avatar.look(), "happy", b.x + 4 - 15, y + 2, false);
    worn(cx, w, mem, b.x + 77, y);
    cx.text_mid(b.x + 38, y + 102, &w.p.name.clone(), INK);
    let x = b.x + 104;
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

/// What you have on: a place each for the head, the body and the feet.
fn worn(cx: &mut Cx, w: &mut World, mem: &mut Mem, x: i32, y: i32) {
    use sim::wear::*;
    for (i, (slot, name)) in SLOTS.into_iter().enumerate() {
        let s = w.p.worn[i].map(|i| Stack::new(i, 1));
        let yy = y + i as i32 * 24;
        let q = cx.slot(w, key("worn", &[i as u32]), x, yy, s.as_ref(), false, false);
        if s.is_none() {
            // what would go here, faintly
            let g = it(["iron_helm", "iron_mail", "iron_boots"][i]);
            let g = cx.sprite("item", &[g.0 as u32], || art::items::icon(g));
            cx.f.ui.push(quad(g, x + 2, yy + 2).flat(0x30d8c8a8));
            if q.hot {
                cx.tip = Some((name.into(), String::new()))
            }
        }
        if q.alt && mem.hand.is_none() {
            w.take_off(slot);
        } else if q.click {
            match &mem.hand {
                None => mem.hand = w.p.worn[i].take().map(|i| Stack::new(i, 1)),
                Some(h) if h.n == 1 && wear(h.id.key()).is_some_and(|k| k.slot == slot) => {
                    let new = h.id;
                    mem.hand = w.p.worn[i].replace(new).map(|i| Stack::new(i, 1));
                    cx.sfx.push("clank")
                }
                _ => cx.sfx.push("deny"),
            }
        }
    }
    let g = w.p.guard();
    if g > 0 {
        cx.text_mid(x + 10, y + 74, &format!("-{g}%"), GREEN)
    }
}

/// Picks a stack up, puts it down, or swaps it for the one in hand. `alt` takes half, or puts down one.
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

/// A chest, with the bag below it.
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

/// The shipping bin. What is in it can be taken back until you go to bed.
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
