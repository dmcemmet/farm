//! Settings and the controls page.
use super::*;

/// `playing`: opened from a farm, rather than from the title screen.
pub fn system(cx: &mut Cx, b: R, st: &mut Settings, playing: bool) -> Out {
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
    let d = opt(cx, "Zoom", if st.zoom == 0 { "Automatic".into() } else { format!("{:+}", st.zoom) }, y);
    st.zoom = (st.zoom as i32 + d + 2).rem_euclid(5) as i8 - 2;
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
    let d =
        opt(cx, "Button prompts", ["Automatic", "Keyboard", "Xbox", "PlayStation", "Steam Deck"][st.prompts as usize].into(), y);
    st.prompts = (st.prompts as i32 + d).rem_euclid(5) as u8;
    y += 15;
    let d = opt(cx, "Look for updates", onoff(st.updates), y);
    if d != 0 {
        st.updates ^= true
    }
    y += 15;
    let d = opt(cx, "Language", ["Automatic", "English", "Polski"][st.lang as usize].into(), y);
    st.lang = (st.lang as i32 + d).rem_euclid(3) as u8;
    let bx = b.x2() - 118;
    cx.para(bx, b.y + 4, 116, "The game saves by itself each time you sleep.", SOFT);
    let mut out = Out::Stay;
    if cx.button("Controls", r(bx, b.y + 40, 112, 18), "Controls") {
        out = Out::Go(Menu::Controls)
    }
    if cx.button("Title screen", r(bx, b.y + 62, 112, 18), if playing { "Title screen" } else { "Back" }) {
        out = Out::Title
    }
    if cx.button("Quit", r(bx, b.y + 84, 112, 18), "Quit to desktop") {
        out = Out::Quit
    }
    if sim::lang::now() == sim::lang::Lang::Polish
        && cx.button("she", r(bx, b.y + 122, 112, 18), if st.she { "a farmer (she)" } else { "a farmer (he)" })
    {
        st.she ^= true;
        change = true
    }
    if change && matches!(out, Out::Stay) {
        out = Out::Save
    }
    out
}

/// What every button does, a page for each kind of device. `sel`: 0 follows what is in the player's hands. True when done.
pub fn controls(cx: &mut Cx, a: R, sel: &mut usize) -> bool {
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
    let i = |x: Act| pad.icon(x);
    let rt = if pad == Device::Xbox { "RT" } else { "R2" };
    let (left, right): (Vec<Row>, Vec<Row>) = match at {
        0 => (
            vec![
                (vec!["W", "A", "S", "D"], "Walk"),
                (vec!["Shift"], "Walk slowly"),
                (vec!["lmb", "C"], "Use, place, plant"),
                (vec!["rmb", "E"], "Talk, open, pick up"),
                (vec!["Space"], "Jump, dive"),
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
                (vec!["tap"], "Walk there, or use"),
                (vec!["tap2"], "Talk, open, pick up"),
                (vec!["slide"], "Choose from the hotbar"),
                (vec!["pinch"], "Zoom"),
                (vec!["tap22"], "Map"),
            ],
            vec![
                (vec!["tap"], "Choose"),
                (vec!["tap2"], "Half, or five at once"),
                (vec!["slide"], "Scroll a list"),
                (vec!["Space"], "Jump, dive"),
                (vec!["Tab"], "Bag"),
                (vec!["Esc"], "Pause, back"),
            ],
        ),
        _ => (
            vec![
                (vec!["ls", "dpad"], "Walk"),
                (vec![i(Act::Walk)], "Walk slowly, on or off"),
                (vec![i(Act::Use), rt], "Use, place, plant"),
                (vec![i(Act::Interact)], "Talk, open, pick up"),
                (vec![i(Act::Jump)], "Jump, dive"),
                (vec![i(Act::HotPrev), i(Act::HotNext), "rs"], "Choose from the hotbar"),
                (vec![i(Act::Spell)], "Cast a spell"),
                (vec!["menu"], "Pause"),
            ],
            vec![
                (vec![i(Act::Menu)], "Bag"),
                (vec![i(Act::Map)], "Map"),
                (vec![i(Act::Journal)], "Journal"),
                (vec![i(Act::TabPrev), i(Act::TabNext)], "Turn the tabs"),
                (vec![i(Act::Interact)], "Choose"),
                (vec![i(Act::Alt)], "Half, or five at once"),
                (vec![i(Act::Back)], "Back"),
            ],
        ),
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
