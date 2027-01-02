//! The notice board, town projects, the museum and the shrine.
use super::*;

/// A notice board. The one in the square also has people's small requests.
pub(super) fn board(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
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
                "Each card is up for two days. If nobody takes it, it'll be back before long."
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
            if !taken {
                let last = w.last_day(e);
                cx.text(c.x2() - 74, c.y + 33, if last { "Last day" } else { "Until tomorrow" }, if last { RED } else { SOFT });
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
        return foot(cx, a, b, &[(Act::Back, "Leave")]);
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
        // how long it can be taken for, and then how long there is to do it
        match (q.taken, q.until == w.day) {
            (true, _) => cx.text(x + 90, y + 15, &format!("by {}", date(q.until)), SOFT),
            (_, true) => cx.text(x + 90, y + 15, "Last day", RED),
            _ => cx.text(x + 90, y + 15, "Until tomorrow", SOFT),
        };
        for (k, l) in font::wrap(&q.text, c.w - 12).iter().take(2).enumerate() {
            cx.raw(x + 6, y + 28 + k as i32 * 9, l, SOFT);
        }
        let ok = w.p.count(q.item) >= q.n;
        let (label, live) = match (ok, q.taken) {
            (true, _) => ("Deliver", true),
            (_, true) => ("In hand", false),
            _ => ("I'll help", true),
        };
        if cx.button_on(&format!("rq{i}"), r(c.x2() - 58, y + 45, 55, 14), label, live, live) {
            if ok {
                w.fill_request(i)
            } else {
                w.take_request(i)
            }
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
    foot(cx, a, b, &[(Act::Back, "Leave")])
}

/// The notice at a job in the town: what it will be, what it still needs, and who is waiting to come.
pub(super) fn works(cx: &mut Cx, w: &mut World, id: &str) -> Out {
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
        "reed_green" => art::props::prop("greenplot", 0, season, 0, false, ""),
        "reed_chapel" => art::props::prop("reedchapel", 0, season, 0, false, ""),
        k if k.starts_with("reed_") => {
            let n = ["reed_blue", "reed_withy", "reed_oake"].iter().position(|x| *x == k).unwrap_or(5);
            art::props::prop("reedhouse", n as u32, season, 0, false, "")
        }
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
                Some(k) => w.stock(k),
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
                x + wd - 66,
                y + 1,
                &if got >= n { "Done".to_string() } else { format!("{}/{}", commas(got.into()), commas(n.into())) },
                if got >= n { GREEN } else { INK },
            );
            if got < n {
                cx.text_r(
                    x + wd - 4,
                    y + 1,
                    &if have > 99_999 { "plenty".into() } else { format!("have {}", commas(have.into())) },
                    if have > 0 { SOFT } else { FAINT },
                )
            }
            y += 17;
        }
        if cx.button_on("putin", r(x, b.y2() - 30, 130, 18), "Hand over what I have", any, any) {
            w.give_to_work(id);
        }
    }
    foot(cx, a, R { x: x - 4, ..b }, &[(Act::Back, "Leave")])
}

/// The museum's rooms, every set in them, and what you have with you that there's a place for.
pub(super) fn museum(cx: &mut Cx, w: &mut World, at: usize, mem: &mut Mem) -> Out {
    use sim::museum::{SETS, WINGS};
    let a = mid(cx, 404, 218);
    cx.window(a, "Wickmere Museum");
    let b = a.inset(10);
    // it opens at the room you're standing in
    if mem.area == 0 {
        mem.area = SETS[at].wing + 1;
        cx.focus.cur = Some(key(&format!("wing{}", mem.area - 1), &[]))
    }
    let tw = b.w / WINGS.len() as i32;
    for (k, (_, name, ..)) in WINGS.iter().enumerate() {
        if cx.button_on(&format!("wing{k}"), r(b.x + k as i32 * tw, b.y + 2, tw - 3, 15), name, mem.area == k + 1, true) {
            mem.area = k + 1
        }
    }
    let wing = mem.area - 1;
    for (n, k) in (0..SETS.len()).filter(|k| SETS[*k].wing == wing).enumerate() {
        museum_set(cx, w, k, b.x + 2 + n as i32 % 2 * (b.w / 2), b.y + 21 + n as i32 / 2 * 33)
    }
    let (have, all) = w.wing_count(wing);
    let y = b.y2() - 34;
    cx.text_r(
        b.x2() - 2,
        b.y2() - 9,
        &format!("In this room: {have} of {all}. In all: {} of {}", w.museum.len(), World::museum_total()),
        SOFT,
    );
    // one of each, in the order they lie in the bag
    let mut mine: Vec<(usize, Stack)> = vec![];
    for (i, s) in w.p.inv.iter().enumerate() {
        if let Some(s) = s.as_ref().filter(|s| w.donatable(s) && !mine.iter().any(|m| m.1.id == s.id)) {
            mine.push((i, Stack { n: 1, ..s.clone() }))
        }
    }
    if mine.is_empty() {
        cx.text(b.x + 4, y + 6, "There's nothing in your bag that the museum hasn't got.", FAINT);
    } else {
        let mut give = None;
        let vis = mine.len().min(13);
        for (k, (i, s)) in mine.iter().take(vis).enumerate() {
            if cx.slot(w, key("mus", &[k as u32]), b.x + 2 + k as i32 * 21, y, Some(s), false, false).click {
                give = Some(*i)
            }
        }
        if cx.button("musall", r(b.x2() - 104, y + 1, 102, 18), "Give One of Each") {
            for (i, _) in &mine {
                w.donate(*i);
            }
        } else if let Some(i) = give {
            mem.area = sim::museum::place_of(w.p.inv[i].as_ref().unwrap().id).map_or(mem.area, |p| SETS[p.0].wing + 1);
            w.donate(i);
        }
    }
    foot(cx, a, b, &[(Act::Interact, "Donate"), (Act::Back, "Leave")])
}

/// One set: what's in its case, what isn't yet, and what Juniper has for you when it's full.
fn museum_set(cx: &mut Cx, w: &World, k: usize, x: i32, y: i32) {
    let s = &sim::museum::SETS[k];
    let done = w.set_done(k);
    cx.text(x + 2, y, &s.name, if done { GREEN } else { INK });
    for (n, i) in s.items.iter().enumerate() {
        let at = r(x + n as i32 * 21, y + 10, 20, 20);
        let q = cx.area(key("set", &[i.0 as u32]), at);
        cx.slot_bg(at.x, at.y, done, q.hot);
        cx.in_grid(at, q.hot);
        let d = i.def();
        if w.museum.contains(i.key()) {
            cx.icon(*i, at.x + 2, at.y + 2)
        } else {
            cx.shade(*i, at.x + 2, at.y + 2)
        }
        if q.hot {
            cx.hand(at);
            cx.tip = Some(if w.museum.contains(i.key()) {
                (d.name.clone(), d.desc.clone())
            } else if w.collection.contains_key(i.key()) {
                (d.name.clone(), hint_for(*i))
            } else {
                ("???".into(), hint_for(*i))
            })
        }
    }
    let gx = x + 112;
    if done {
        cx.text(gx, y + 16, "Finished", GREEN);
        return;
    }
    let (what, n) = &s.reward;
    if what == "g" {
        cx.gold(gx, y + 15, *n as i64, SOFT);
    } else {
        let i = it(what);
        let q = cx.area(key("prize", &[k as u32]), r(gx, y + 11, 18, 18));
        cx.icon(i, gx, y + 12);
        cx.text(gx + 19, y + 16, &format!("x{n}"), SOFT);
        if q.hot {
            cx.hand(r(gx - 1, y + 11, 18, 18));
            cx.tip = Some((i.def().name.clone(), "From Juniper, when the set is finished.".into()))
        }
    }
}

/// The four flames, and what the next one asks for.
pub(super) fn shrine(cx: &mut Cx, w: &mut World) -> Out {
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
    foot(cx, a, b, &[(Act::Back, "Step away")])
}
