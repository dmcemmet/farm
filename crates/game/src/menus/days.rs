//! Bedtime, festivals, the lift and short notes.
use super::*;

/// The mine's lift.
pub(super) fn lift(cx: &mut Cx, w: &mut World) -> Out {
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
    foot(cx, a, b, &[(Act::Back, "Stay here")])
}

/// Asks whether to go to bed.
pub(super) fn sleep(cx: &mut Cx, w: &mut World) -> Out {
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

/// The host of a festival, and the way into its contest.
pub(super) fn festival(cx: &mut Cx, w: &mut World) -> Out {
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

/// Choosing somebody to dance with, or something to bring.
pub(super) fn pick(cx: &mut Cx, w: &mut World, p: &Pick) -> Out {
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
                "What will you share with the whole town?".to_string()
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

/// What happened overnight.
pub(super) fn summary(cx: &mut Cx, w: &mut World) -> Out {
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

/// Something written down, to read.
pub(super) fn note(cx: &mut Cx, s: &str) -> Out {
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
