//! Everything with a counter: shops, the smith, the carpenter and the rancher.
use super::*;

/// A shop: what it has on the left, and the one chosen on the right.
pub(super) fn shop(cx: &mut Cx, w: &mut World, id: &str, mem: &mut Mem) -> Out {
    let a = mid(cx, 372, 200);
    cx.window(a, sim::town::shop_name(id));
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
    purse(cx, w, b);
    foot(cx, a, b, &[(Act::Interact, "Buy"), (Act::Alt, "Buy five"), (Act::Back, "Leave")])
}

/// Emeric: tools, geodes, and the way to his shop.
pub(super) fn smith(cx: &mut Cx, w: &mut World) -> Out {
    let a = mid(cx, 372, 204);
    cx.window(a, "Emeric's Smithy");
    let b = a.inset(10);
    if cx.button("smshop", r(b.x + 4, b.y + 4, 100, 16), "Ore, coal and arms") {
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
            let h = w.stock(it(bar));
            cx.text(ra.x + 196, y + 6, &format!("{h}/{n}"), if h >= n { GREEN } else { RED });
            cx.gold_r(ra.x2() - 6, y + 6, g, if w.p.gold >= g { INK } else { RED });
            if q.click {
                w.order_upgrade(t);
            }
            if q.hot {
                cx.tip = Some((
                    sim::farm::tool_name(t, tier + 1),
                    match *t {
                        "can" => "Holds more water, and a larger area at a time.",
                        "hoe" => "Hold the button to work a larger area.",
                        "axe" | "pick" => "Fewer swings, tougher targets.",
                        "sword" => "Hits harder.",
                        _ => "A stronger line.",
                    }
                    .into(),
                ))
            }
        } else {
            cx.text(ra.x + 178, y + 6, "Perfect", GREEN);
        }
    }
    purse(cx, w, b);
    foot(cx, a, b, &[(Act::Interact, "Upgrade"), (Act::Back, "Leave")])
}

/// Bram: bigger buildings, new ones, furniture and decoration.
pub(super) fn build(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
    let a = mid(cx, 392, 218);
    cx.window(a, "Bram's Workshop");
    let b = a.inset(10);
    let was = mem.sub;
    furnish::build_tabs(cx, b, &mut mem.sub);
    if mem.sub != was {
        (mem.area, mem.sel) = (0, 0)
    }
    let c = r(b.x, b.y + 24, b.w, b.h - 24);
    match mem.sub {
        1 => furnish::buy(cx, w, c, mem),
        2 => furnish::looks(cx, w, c, mem, false),
        3 => furnish::looks(cx, w, c, mem, true),
        4 => plans(cx, w, c),
        _ => return works_on(cx, w, a, b, c),
    }
    purse(cx, w, b);
    foot(cx, a, b, &[(Act::Interact, "Buy"), (Act::Back, "Leave")])
}

/// Plans for what you can put wherever you like.
fn plans(cx: &mut Cx, w: &mut World, b: R) {
    for (i, d) in sim::farm::DESIGNS.iter().enumerate() {
        let c = r(b.x + 12, b.y + 6 + i as i32 * 39, b.w - 16, 37);
        let q = cx.row(key("pl", &[i as u32]), c);
        cx.text(c.x + 5, c.y + 1, d.name, INK);
        cx.text(c.x + 5, c.y + 12, d.about, SOFT);
        let say = |cx: &mut Cx, s: &str, col| cx.text(c.x + 5, c.y + 25, s, col);
        let held = w.p.count(it(&format!("plan_{}", d.id))) > 0;
        match w.plots.get(d.id) {
            None if w.rank() < d.rank => {
                say(cx, "Bram needs a higher town rank for this.", FAINT);
            }
            None => {
                let mut x = c.x + 4;
                for (m, n) in d.needs {
                    cx.icon(it(m), x, c.y + 20);
                    let h = w.stock(it(m));
                    x = cx.text(x + 18, c.y + 25, &format!("{h}/{n}"), if h >= *n { GREEN } else { RED }) + 8
                }
                cx.text(x + 6, c.y + 25, &format!("{} days", d.days), SOFT);
                cx.gold_r(c.x2() - 6, c.y + 1, d.gold, if w.p.gold >= d.gold { INK } else { RED });
            }
            Some(p) if p.at.is_some() && w.day < p.ready => {
                say(cx, &format!("Building: ready {}", date(p.ready)), BLUE);
            }
            Some(p) if p.at.is_some() => {
                say(cx, "It stands. Take the plan if you'd like it moved: that's free.", GREEN);
            }
            Some(_) if held => {
                say(cx, "You have the plan. Choose a place for it on your farm.", BLUE);
            }
            Some(_) => {
                say(cx, "Paid for. Take another copy of the plan.", BLUE);
            }
        }
        if q.click {
            w.buy_plan(d);
        }
    }
}

/// What he builds on the farm.
fn works_on(cx: &mut Cx, w: &mut World, a: R, all: R, b: R) -> Out {
    for (i, (what, name, desc, lv)) in [
        ("coop", ["Coop", "Large Coop", "Grand Coop", "Coop"], "Room for chickens, ducks and rabbits.", w.coop),
        ("barn", ["Barn", "Large Barn", "Grand Barn", "Barn"], "Room for cows, sheep and friends.", w.barn),
        ("farmhouse", ["Bigger house", "Finest house", "House", "House"], "More room, and a better kitchen.", w.p.house),
        ("cellar", ["Cellar"; 4], "A hatch by the side of the house, and casks that make good wine better.", w.cellar as u8),
    ]
    .into_iter()
    .enumerate()
    {
        let y = b.y + 6 + i as i32 * 39;
        let c = r(b.x + 12, y, b.w - 16, 37);
        let q = cx.row(key("bd", &[i as u32]), c);
        cx.text(c.x + 5, y + 1, name[lv.min(3) as usize], INK);
        cx.text(c.x + 5, y + 12, desc, SOFT);
        match build_cost(w, what) {
            Some((g, mats, d)) => {
                let mut x = c.x + 4;
                for (m, n) in mats {
                    cx.icon(it(m), x, y + 20);
                    let h = w.stock(it(m));
                    x = cx.text(x + 18, y + 25, &format!("{h}/{n}"), if h >= n { GREEN } else { RED }) + 8
                }
                cx.text(x + 6, y + 25, &format!("{d} days"), SOFT);
                cx.gold_r(c.x2() - 6, y + 4, g, if w.p.gold >= g { INK } else { RED });
                if q.click {
                    w.order_build(what);
                }
            }
            None if lv == 0 => {
                cx.text(
                    c.x + 5,
                    y + 25,
                    if what == "cellar" && w.stage("roof") == sim::works::Stage::Done {
                        "Bram needs a higher town rank for this."
                    } else if matches!(what, "farmhouse" | "cellar") {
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
                    y + 25,
                    if what == "cellar" {
                        "It's dug, and dry."
                    } else if lv >= if what == "farmhouse" { 2 } else { 3 } {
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
    purse(cx, w, all);
    foot(cx, a, all, &[(Act::Back, "Leave")])
}

/// Hollis: animals, and the way to his shop.
pub(super) fn ranch(cx: &mut Cx, w: &mut World) -> Out {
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
    purse(cx, w, b);
    foot(cx, a, b, &[(Act::Interact, "Adopt"), (Act::Back, "Leave")])
}
