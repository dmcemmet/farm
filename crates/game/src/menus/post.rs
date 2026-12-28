//! Letters, birthday cards and the calendar.
use super::*;
use sim::post::*;

const PAPER: u32 = 0xfff4ead0;
const PEN: u32 = 0xff4a3a2c;
const FADED: u32 = 0xff8a7658;

fn sheet(cx: &mut Cx, a: R) {
    cx.under(r(a.x + 2, a.y + 2, a.w, a.h), a, 0x60000000);
    cx.under(a, r(a.x, a.y, a.w - 1, a.h - 1), 0xffc8b48c);
    cx.fill(r(a.x, a.y, a.w - 1, a.h - 1), PAPER)
}

/// Arrows at either end of a dial, for the pointer.
fn turn(cx: &mut Cx, a: R, k: &mut usize, n: usize) {
    if cx.knob("before", r(a.x + 1, a.y, 16, a.h), "<", false) {
        *k = (*k + n - 1) % n
    }
    if cx.knob("after", r(a.x2() - 17, a.y, 16, a.h), ">", false) {
        *k = (*k + 1) % n
    }
}

/// The mailbox: letters down the side, and one of them open.
pub(super) fn mail(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
    let a = mid(cx, 380, 206);
    cx.window(a, "Mailbox");
    let b = a.inset(11);
    let n = w.post.mail.len();
    let foot_keys = [(Act::Back, "Close")];
    if n == 0 {
        cx.text_mid(b.x + b.w / 2, b.y + 70, "Nothing today but a snail. It seems settled.", SOFT);
        return foot(cx, a, b, &foot_keys);
    }
    let la = r(b.x, b.y + 4, 136, b.h - 20);
    let vis = (la.h / 27) as usize;
    let s = cx.list("mail", la, n, vis);
    for k in 0..vis.min(n) {
        let i = s + k;
        let q = r(la.x, la.y + k as i32 * 27, la.w - 8, 25);
        let o = cx.row(key("mail", &[i as u32]), q);
        if o.hot || o.click {
            mem.sel = i
        }
        let m = &w.post.mail[i];
        face(cx, w, m.from, q.x + 2, q.y + 2);
        let new = !m.read || m.gift.is_some();
        cx.text(q.x + 28, q.y + 3, &DATA.npcs[m.from].first, if new { INK } else { SOFT });
        cx.text(q.x + 28, q.y + 14, &date(m.day), FAINT);
        if new {
            cx.fill(r(q.x2() - 9, q.y + 10, 5, 5), 0xffd0483a)
        }
    }
    let i = mem.sel.min(n - 1);
    w.read_letter(i);
    let p = r(la.x2() + 6, b.y + 4, b.x2() - la.x2() - 8, b.h - 22);
    sheet(cx, p);
    let m = w.post.mail[i].clone();
    let mut y = p.y + 9;
    cx.text_r(p.x2() - 10, y, &date(m.day), FADED);
    y += 15;
    for l in m.lines() {
        y = cx.para(p.x + 11, y, p.w - 22, l, PEN) + 5
    }
    cx.text_r(p.x2() - 12, y + 3, &DATA.npcs[m.from].name, FADED);
    if let Some(g) = &m.gift {
        let q = r(p.x + 9, p.y2() - 24, p.w - 18, 18);
        if cx.button("encl", q, &format!("Take: {}", sim::lang::tr(&g.name()))) {
            w.take_enclosed(i)
        }
        cx.stack(w, g, q.x + 3, q.y + 1)
    }
    foot(cx, a, b, &foot_keys)
}

/// The picture on the front of a card.
fn front(cx: &mut Cx, k: usize, x: i32, y: i32) {
    let s = cx.sprite("front", &[k as u32], || art::cards::front(k));
    let (sw, sh) = (s.w as i32, s.h as i32);
    cx.under(r(x + 2, y + 2, sw, sh), r(x, y, sw, sh), 0x60000000);
    cx.put(s, x, y)
}

/// The post office: whose birthday is next, and a card for tomorrow's.
pub(super) fn cards(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
    let a = mid(cx, 380, 206);
    cx.window(a, "The Post Office");
    let b = a.inset(11);
    let mut who: Vec<(u32, usize)> =
        (0..DATA.npcs.len()).filter(|i| w.knows_birthday(*i)).map(|i| ((w.until_birthday(i) + 111) % 112, i)).collect();
    who.sort();
    let keys = [(Act::Back, "Leave")];
    if who.is_empty() {
        cx.para(
            b.x + 10,
            b.y + 20,
            b.w - 20,
            "You don't know when anybody's birthday is yet. Say hello to a few people first.",
            SOFT,
        );
        return foot(cx, a, b, &keys);
    }
    let la = r(b.x, b.y + 4, 176, b.h - 20);
    let vis = (la.h / 25) as usize;
    let s = cx.list("bdays", la, who.len(), vis);
    for k in 0..vis.min(who.len()) {
        let (d, i) = who[s + k];
        let q = r(la.x, la.y + k as i32 * 25, la.w - 8, 24);
        let o = cx.row(key("bday", &[(s + k) as u32]), q);
        if o.hot || o.click {
            mem.sel = s + k
        }
        face(cx, w, i, q.x + 2, q.y + 1);
        cx.text(q.x + 28, q.y + 3, &DATA.npcs[i].first, INK);
        let b = DATA.npcs[i].birthday;
        if d == 0 {
            cx.text(q.x + 28, q.y + 13, "Tomorrow", GOLD);
        } else {
            cx.text(q.x + 28, q.y + 13, &format!("{} {}", SEASONS[b.0], b.1), FAINT);
        }
    }
    let (d, i) = who[mem.sel.min(who.len() - 1)];
    let p = r(la.x2() + 6, b.y + 4, b.x2() - la.x2() - 8, b.h - 22);
    cx.well(p);
    let (x, y) = (p.x + (p.w - art::cards::W) / 2, p.y + 12);
    let sent = w.card_to(i).map(|c| c.front);
    if d == 0 && sent.is_none() {
        let q = r(p.x + 6, y - 4, p.w - 12, art::cards::H + 8);
        let step = cx.dial("front", q).1;
        mem.sub = (mem.sub as i32 + step).rem_euclid(FRONTS.len() as i32) as usize;
        front(cx, mem.sub, x, y);
        turn(cx, r(q.x, y + art::cards::H + 6, q.w, 15), &mut mem.sub, FRONTS.len());
        cx.text_mid(p.x + p.w / 2, y + art::cards::H + 9, FRONTS[mem.sub], INK);
        cx.para(p.x + 9, y + art::cards::H + 24, p.w - 18, "It'll be there with the morning post.", SOFT);
        let ok = w.p.gold >= STAMP;
        if cx.button_on("send", r(p.x + 9, p.y2() - 24, p.w - 18, 17), &format!("Post it, {STAMP}g"), false, ok) {
            w.send_card(i, mem.sub);
        }
    } else if let Some(f) = sent {
        front(cx, f, x, y);
        cx.text_mid(p.x + p.w / 2, y + art::cards::H + 9, "Posted", GREEN);
        cx.para(p.x + 9, y + art::cards::H + 24, p.w - 18, "It'll be there with the morning post.", SOFT);
    } else {
        let b = DATA.npcs[i].birthday;
        cx.para(p.x + 9, p.y + 12, p.w - 18, "Birthday cards go out the day before, so that they come on the day.", SOFT);
        let eve = date((b.0 as u32 * 28 + b.1 - 1 + 111) % 112);
        cx.para(p.x + 9, p.y + 60, p.w - 18, &format!("Come back on {eve}."), INK);
    }
    purse(cx, w, b);
    foot(cx, a, b, &keys)
}

/// A season to a page, with the birthdays you know and the festivals you have heard of.
pub(super) fn calendar(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
    let a = mid(cx, 400, 212);
    cx.window(a, "Calendar");
    let b = a.inset(11);
    // `sub` is how many seasons on from this one
    let h = r(b.x, b.y + 3, 238, 15);
    mem.sub = (mem.sub as i32 + cx.dial("season", h).1).rem_euclid(4) as usize;
    let season = (w.season() + mem.sub) % 4;
    cx.text_mid(h.x + h.w / 2, h.y + 4, SEASONS[season], INK);
    turn(cx, h, &mut mem.sub, 4);
    let (cw, ch) = (34, 33);
    let mut told = if mem.sub == 0 { w.dom() } else { 1 };
    for (i, d) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].iter().enumerate() {
        cx.text_mid(b.x + i as i32 * cw + cw / 2, b.y + 21, d, FAINT)
    }
    for k in 0..28 {
        let (dom, q) = (k + 1, r(b.x + k as i32 % 7 * cw, b.y + 31 + k as i32 / 7 * ch, cw - 2, ch - 2));
        let today = mem.sub == 0 && dom == w.dom();
        let past = mem.sub == 0 && dom < w.dom();
        cx.fill(q, if today { 0xff6c5a38 } else { 0xff2a2622 });
        cx.fill(r(q.x, q.y, q.w, 1), if today { 0xffe8c468 } else { 0xff4a433a });
        if cx.area(key("cal", &[k]), q).hot {
            cx.fill(r(q.x, q.y2() - 1, q.w, 1), 0xffe8c468);
            mem.sel = k as usize + 1
        }
        cx.text(q.x + 2, q.y + 3, &dom.to_string(), if past { FAINT } else { INK });
        let mut x = q.x2() - 23;
        for m in w.marks(season, dom).iter().rev() {
            match m {
                Mark::Birthday(i) => face(cx, w, *i, x, q.y + 8),
                Mark::Festival(_) => {
                    let s = cx.sprite("festmark", &[], art::cards::lantern);
                    cx.put(s, x + 5, q.y + 9)
                }
            }
            x -= 8
        }
    }
    if mem.sel > 0 {
        told = mem.sel as u32
    }
    let p = r(b.x + 7 * cw + 5, b.y + 4, b.x2() - b.x - 7 * cw - 6, b.h - 22);
    cx.well(p);
    cx.text(p.x + 8, p.y + 8, &format!("{} {told}", SEASONS[season]), GOLD);
    let mut y = p.y + 24;
    let marks = w.marks(season, told);
    for m in &marks {
        y = match m {
            Mark::Birthday(i) => cx.para(p.x + 8, y, p.w - 16, &format!("{}'s birthday", DATA.npcs[*i].first), INK),
            Mark::Festival(f) => {
                let d = &DATA.fests[*f];
                let y = cx.para(p.x + 8, y, p.w - 16, &d.name, INK);
                let at = |m: u32| format!("{}:{:02}", m / 100 % 24, m % 100);
                let y = cx.para(p.x + 8, y + 1, p.w - 16, MapId::from_key(&d.map).unwrap().title(), SOFT);
                cx.para(p.x + 8, y + 1, p.w - 16, &format!("{} to {}", at(d.from), at(d.to)), SOFT)
            }
        } + 5
    }
    if marks.is_empty() {
        cx.para(p.x + 8, y, p.w - 16, "Nothing written here.", FAINT);
    }
    foot(cx, a, b, &[(Act::Back, "Close")])
}
