//! Settings and the controls page.
use super::*;
use crate::layout::{Btn, Layout};
use crate::update::{changes, Ask, Update, Updates, HERE};

/// `playing`: opened from a farm, rather than from the title screen.
pub fn system(cx: &mut Cx, b: R, st: &mut Settings, up: &Updates, playing: bool) -> Out {
    let mut y = b.y + 2;
    let x = b.x + 4;
    let vx = b.x + 112;
    let mut change = false;
    let mut opt = |cx: &mut Cx, name: &str, val: String, y: i32| -> i32 {
        let a = r(x, y, 226, 15);
        let q = cx.area(key(name, &[]), a);
        if q.hot {
            cx.lit(a)
        }
        cx.text(x + 4, y + 3, name, INK);
        cx.text_mid(vx + 62, y + 3, &val, BLUE);
        cx.text(vx + 8, y + 3, "<", SOFT);
        cx.text(vx + 112, y + 3, ">", SOFT);
        let dir = if q.click {
            if cx.focus.mouse && cx.ptr.is_some_and(|p| p.0 < vx + 40) {
                -1
            } else {
                1
            }
        } else if q.alt {
            -1
        } else {
            0
        };
        if dir != 0 {
            cx.sfx.push("ui_ok");
            change = true
        }
        dir
    };
    let pct = |v: u8| format!("{}%", v as u32 * 10);
    let d = opt(cx, "Music", pct(st.music), y);
    st.music = (st.music as i32 + d).rem_euclid(11) as u8;
    y += 15;
    let d = opt(cx, "Sound", pct(st.sound), y);
    st.sound = (st.sound as i32 + d).rem_euclid(11) as u8;
    y += 15;
    let screen = (cx.inp.screen.0.max(320), cx.inp.screen.1.max(180));
    for (name, v, (lo, hi)) in [("Zoom", &mut st.zoom, zooms(screen)), ("Interface size", &mut st.ui, sizes(screen))] {
        let now = (*v).clamp(lo, hi);
        let d = opt(cx, name, if now == 0 { "Automatic".into() } else { format!("{now:+}") }, y);
        if d != 0 {
            *v = lo + ((now - lo) as i32 + d).rem_euclid((hi - lo) as i32 + 1) as i8
        }
        y += 15
    }
    y -= 15;
    y += 15;
    let d = opt(cx, "Power use", ["Automatic", "Full speed", "Balanced", "Saver"][st.power as usize].into(), y);
    st.power = (st.power as i32 + d).rem_euclid(4) as u8;
    y += 15;
    let d = opt(cx, "Fullscreen", onoff(st.fullscreen), y);
    if d != 0 {
        st.fullscreen ^= true
    }
    y += 15;
    let d = opt(cx, "Click to walk", onoff(st.click_walk), y);
    if d != 0 {
        st.click_walk ^= true
    }
    y += 15;
    let d = opt(cx, "Screen shake", onoff(st.shake), y);
    if d != 0 {
        st.shake ^= true
    }
    y += 15;
    let d = opt(cx, "Rumble", onoff(st.rumble), y);
    if d != 0 {
        st.rumble ^= true
    }
    y += 15;
    let d = opt(cx, "Text speed", ["Gentle", "Brisk", "Instant"][st.text as usize].into(), y);
    st.text = (st.text as i32 + d).rem_euclid(3) as u8;
    y += 15;
    let kinds = ["Automatic", "Keyboard", "Xbox", "PlayStation", "Steam Deck", "Nintendo"];
    let d = opt(cx, "Button prompts", kinds[st.prompts as usize % 6].into(), y);
    st.prompts = (st.prompts as i32 + d).rem_euclid(6) as u8;
    y += 15;
    // off, ask first, by itself
    let at = st.updates as i32 * (1 + st.fetch as i32);
    let d = opt(cx, "Updates", ["Off", "Ask first", "Automatic"][at as usize].into(), y);
    let at = (at + d).rem_euclid(3);
    (st.updates, st.fetch) = (at > 0, at != 1);
    y += 15;
    let d = opt(cx, "Language", ["Automatic", "English", "Polski"][st.lang as usize].into(), y);
    st.lang = (st.lang as i32 + d).rem_euclid(3) as u8;
    let bx = b.x2() - 118;
    cx.para(bx, b.y + 4, 116, "The game saves by itself when you sleep and when you leave.", SOFT);
    let mut out = Out::Stay;
    if cx.button("Controls", r(bx, b.y + 40, 112, 18), "Controls") {
        out = Out::Go(Menu::Controls)
    }
    if cx.button("Updates", r(bx, b.y + 62, 112, 18), "Updates") {
        out = Out::Go(Menu::Updates)
    }
    if matches!(up.state, Update::Offered(_) | Update::Ready(_)) {
        cx.fill(r(bx + 101, b.y + 65, 5, 5), 0xffd06838)
    }
    if cx.button("Title screen", r(bx, b.y + 84, 112, 18), if playing { "Title screen" } else { "Back" }) {
        out = Out::Title
    }
    if cx.button("Quit", r(bx, b.y + 106, 112, 18), "Quit to desktop") {
        out = Out::Quit
    }
    if change && matches!(out, Out::Stay) {
        out = Out::Save
    }
    out
}

/// Which version this is, what a newer one brings, and getting it. `Close` when done.
pub fn updates(cx: &mut Cx, a: R, up: &mut Updates, playing: bool) -> Out {
    cx.window(a, "Updates");
    let b = a.inset(12);
    let mut out = Out::Stay;
    let mut y = b.y + 6;
    cx.text(b.x + 4, y, &format!("This is version {HERE}."), INK);
    y += 13;
    let (status, act) = match &up.state {
        _ if !up.able => ("This copy was built from its source, so it can't update itself.".into(), None),
        Update::None => ("The game looks for a newer version once a day.".into(), Some(("Look now", Ask::Check))),
        Update::Checking => ("Looking...".into(), None),
        Update::Latest => ("There is nothing newer.".into(), Some(("Look again", Ask::Check))),
        Update::Offered(v) => (format!("Version {v} is out."), Some(("Get it", Ask::Fetch))),
        Update::Loading(n) => (format!("Fetching the new version: {n}%"), None),
        Update::Ready(v) => (format!("Version {v} is ready. It starts the next time you play."), None),
        Update::Failed(why) => (why.clone(), Some(("Try again", Ask::Fetch))),
    };
    y = cx.para(b.x + 4, y, b.w - 8, &status, BLUE) + 3;
    if let Update::Loading(n) = up.state {
        cx.bar(r(b.x + 4, y, b.w - 8, 7), n as f32 / 100.0, 0x7a9c58);
        y += 11
    }
    // what is coming, or else what this version brought
    let coming = !up.notes.is_empty() && matches!(up.state, Update::Offered(_) | Update::Loading(_) | Update::Ready(_));
    let notes: Vec<&str> = if coming { up.notes.iter().map(|s| s.as_str()).collect() } else { changes(HERE) };
    let foot = b.y2() - 20;
    if !notes.is_empty() {
        y += 4;
        cx.text(b.x + 4, y, if coming { "What it brings" } else { "New in this version" }, INK);
        y += 13;
        // a line at a time: there may be more than fit
        let lines: Vec<(bool, String)> = notes
            .iter()
            .flat_map(|n| font::wrap(n, b.w - 26).into_iter().enumerate().map(|(i, l)| (i == 0, l.to_string())))
            .collect();
        let short = playing && matches!(up.state, Update::Ready(_));
        let tall = foot - if short { 12 } else { 2 } - y;
        let vis = (tall / font::LINE).max(1) as usize;
        let s = cx.reel("news", r(b.x, y, b.w - 2, vis as i32 * font::LINE), lines.len(), vis);
        for (first, l) in lines.iter().skip(s).take(vis) {
            if *first {
                cx.fill(r(b.x + 6, y + 3, 2, 2), SOFT)
            }
            cx.raw(b.x + 12, y, l, SOFT);
            y += font::LINE
        }
    }
    if cx.button("upback", r(b.x + 2, foot + 2, 80, 17), "Back") || cx.inp.hit(Act::Back) {
        out = Out::Close
    }
    let k = r(b.x2() - 134, foot + 2, 132, 17);
    if let Some((label, ask)) = act {
        if cx.button("upact", k, label) {
            up.ask = Some(ask)
        }
    }
    if matches!(up.state, Update::Ready(_)) {
        if playing {
            cx.text(b.x + 4, foot - 9, "The day so far is kept.", INK)
        } else {
            0
        };
        if cx.button("upact", k, "Restart now") {
            out = Out::Restart
        }
    }
    out
}

/// What every button does, a page for each kind of device. `sel`: 0 follows what is in the player's hands. The page
/// for controllers is also where their layout is chosen. True when done.
pub fn controls(cx: &mut Cx, a: R, sel: &mut usize, st: &mut Settings) -> bool {
    cx.window(a, "Controls");
    let b = a.inset(10);
    let done = cx.button("ctlback", r(b.x + b.w / 2 - 40, b.y2() - 16, 80, 17), "Back") || cx.inp.hit(Act::Back);
    let now = cx.inp.device;
    let mine = match now {
        Device::Keys => 0,
        Device::Touchpad => 1,
        _ => 2,
    };
    let mut at = if *sel == 0 { mine } else { *sel - 1 };
    let turn = cx.inp.hit(Act::TabNext) as usize + cx.inp.hit(Act::TabPrev) as usize * 2;
    if turn > 0 {
        at = (at + turn) % 3;
        *sel = at + 1
    }
    // the highlight starts on the page that is showing, and follows it
    if turn > 0 || cx.focus.cur.is_none() {
        cx.focus.cur = Some(key(&format!("ctl{at}"), &[]))
    }
    let w = (b.w - 16) / 3;
    for (i, t) in ["Keyboard and mouse", "Trackpad", "Controller"].iter().enumerate() {
        if cx.button_on(&format!("ctl{i}"), r(b.x + 2 + i as i32 * (w + 6), b.y + 5, w, 16), t, i == at, true) {
            *sel = i + 1
        }
    }
    type Row<'a> = (Vec<&'a str>, &'a str);
    let pad = if now.pad() { now } else { Device::Xbox };
    let l = st.layout();
    // every button for it, or as many as there is room for
    let all = |x: Act| -> Vec<&str> { l.buttons(x, pad).map(|b| pad.picture(b)).take(2).collect() };
    let i = |x: Act| all(x)[0];
    let (walk, other) = if l.mirrored() { ("rs", "ls") } else { ("ls", "rs") };
    let (left, right): (Vec<Row>, Vec<Row>) = match at {
        0 => (
            vec![
                (vec!["W", "A", "S", "D"], "Walk"),
                (vec!["Shift"], "Walk slowly"),
                (vec!["lmb", "C"], "Use, plant, strike"),
                (vec!["rmb", "E"], "Talk, open, pick up"),
                (vec!["Space"], "Jump, leap aside"),
                (vec!["wheel", "1", "-", "0"], "Choose from the hotbar"),
                (vec!["R"], "Cast a spell"),
                (vec!["Shift", "R"], "Change spell"),
                (vec!["Esc"], "Pause"),
            ],
            vec![
                (vec!["Tab"], "Bag"),
                (vec!["M"], "Map"),
                (vec!["J"], "Journal"),
                (vec!["Q", "R"], "Turn the tabs"),
                (vec!["lmb", "E"], "Choose"),
                (vec!["rmb", "X"], "Half, or five at once"),
                (vec!["Z"], "Sort the bag"),
                (vec!["+", "-"], "Zoom"),
                (vec!["F11"], "Fullscreen"),
            ],
        ),
        1 => (
            vec![
                (vec!["tap"], "Walk, talk, open, use"),
                (vec!["tap2"], "Talk, open, shake a tree"),
                (vec!["slide"], "Choose from the hotbar"),
                (vec!["pinch"], "Zoom"),
                (vec!["tap22"], "Map"),
            ],
            vec![
                (vec!["tap"], "Choose"),
                (vec!["tap2"], "Half, or five at once"),
                (vec!["slide"], "Scroll a list"),
                (vec!["Space"], "Jump, leap aside"),
                (vec!["Tab"], "Bag"),
                (vec!["Esc"], "Pause, back"),
            ],
        ),
        _ => {
            let mut out = vec![
                (if l.mirrored() { vec![walk] } else { vec![walk, "dpad"] }, "Walk"),
                (all(Act::Walk), "Walk slowly, on or off"),
                (all(Act::Use), "Use, plant, strike"),
                (all(Act::Interact), "Talk, open, pick up"),
                (all(Act::Jump), "Jump, leap aside"),
                (vec![i(Act::HotPrev), i(Act::HotNext)], "Choose from the hotbar"),
                (all(Act::Spell), "Cast a spell"),
                (vec![i(Act::Walk), i(Act::Spell)], "Change spell"),
            ];
            let mut any = vec![
                (all(Act::Menu), "Bag"),
                (all(Act::Map), "Map"),
                (all(Act::Journal), "Journal"),
                (vec![i(Act::TabPrev), i(Act::TabNext)], "Turn the tabs"),
                (all(Act::Interact), "Choose"),
                (all(Act::Alt), "Half, or five at once"),
                (all(Act::Back), "Back"),
            ];
            if l.points() {
                out.push((vec![other], "Move the pointer"));
                any.insert(1, (all(Act::Craft), "Crafting"))
            } else {
                out[5].0.push(other);
                out.push((vec![pad.picture(Btn::Start)], "Pause"))
            }
            (out, any)
        }
    };
    let half = b.w / 2;
    for (k, (rows, head)) in [(left, "Out and about"), (right, "In menus, and anywhere")].into_iter().enumerate() {
        let x = b.x + 4 + k as i32 * half;
        cx.text(x, b.y + 28, head, BLUE);
        for (n, (keys, what)) in rows.iter().enumerate() {
            let y = b.y + 40 + n as i32 * 15;
            let mut e = x;
            for t in keys {
                e = if *t == "-" && keys.len() == 4 {
                    cx.fill(r(e, y + 6, 3, 1), SOFT);
                    e + 5
                } else {
                    cx.button_icon(e, y, t) + 2
                }
            }
            cx.text(x + 66, y + 2, what, INK);
        }
    }
    if at == 2 {
        // turned from side to side, or clicked
        let q = r(b.x + half, b.y + 160, half - 4, 15);
        let (over, click) = cx.spot("layout", q);
        let (on, step) = cx.dial("layout", q);
        if over && !on {
            cx.lit(q)
        }
        let n = (st.layout as i32 + step + click as i32).rem_euclid(Layout::ALL.len() as i32);
        st.layout = n as u8;
        cx.text(q.x + 4, q.y + 3, "Layout", INK);
        cx.text(q.x + 62, q.y + 3, "<", SOFT);
        cx.text_mid(q.x + 120, q.y + 3, st.layout().name(), BLUE);
        cx.text(q.x + 176, q.y + 3, ">", SOFT);
    }
    if at == 1 {
        cx.para(
            b.x + 4,
            b.y + 134,
            b.w - 8,
            "Everything can be done with one-finger taps alone. The keyboard works alongside. Click to walk is under Settings.",
            SOFT,
        );
    }
    done
}

pub(super) fn onoff(b: bool) -> String {
    if b { "On" } else { "Off" }.into()
}
