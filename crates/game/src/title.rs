//! Title screen, save slots and the character creator.
use crate::input::*;
use crate::settings::*;
use crate::ui::*;
use crate::*;
use art::canvas::*;
use art::font;

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Main,
    Load,
    Create,
    Options,
    Erase(usize),
    Credits,
    Controls,
    /// Whether to go back to the settings afterwards.
    Updates(bool),
}

#[derive(Default)]
pub struct TitleMem {
    pub saves: Vec<Option<(String, String)>>,
    pub avatar: Avatar,
    pub name: String,
    pub farm: String,
    pub field: usize,
    pub dir: usize,
    pub pinch: f32,
    pub scroll: f32,
    pub carry: (bool, bool, bool),
    pub stuck: f32,
    pub ui_from: usize,
    pub seed: u64,
    pub dirty: bool,
    pub controls: usize,
    /** Controls were opened from the front page. */
    pub straight: bool,
}
impl TitleMem {
    pub fn refresh(&mut self, s: &dyn Store) {
        self.saves = (0..3)
            .map(|i| {
                let n = format!("save{i}");
                let w =
                    s.read(&n).and_then(|t| World::load(&t).ok()).or_else(|| s.backup(&n).and_then(|t| World::load(&t).ok()))?;
                Some((
                    format!("{}, {} Farm", w.p.name, w.p.farm),
                    format!("{} {}, Year {}   {}g", sim::data::SEASONS[w.season()], w.dom(), w.year(), commas(w.p.gold)),
                ))
            })
            .collect();
    }
}
/// Lantern Head at dusk, with the lantern lit.
pub fn backdrop() -> World {
    let mut w = World::new(7, "", "", Avatar::default());
    w.flags.insert("lantern_lit".into());
    w.finish_works(&[]);
    w.min = 1165.0;
    w.p.map = MapId::Town;
    let t = static_map(MapId::Town).props.iter().find(|p| p.kind == "lantern_tower").map(|p| (p.x, p.y)).unwrap_or((104, 64));
    w.p.x = t.0 as f32 * 16.0 - 100.0;
    w.p.y = t.1 as f32 * 16.0 - 72.0;
    w.ev.clear();
    w
}

fn logo(cx: &mut Cx, x: i32, y: i32) {
    let s = cx.sprite("logo", &[], || {
        // glyphs blown up threefold with a warm vertical gradient, outline and highlight
        let big = |t: &str, k: i32| {
            let w = font::text_w(t) * k;
            let mut im = Img::new(w + 6, 11 * k + 6);
            let mut x = 3;
            for c in t.chars() {
                if let Some(g) = font::GLYPHS.get(&c) {
                    for gy in 0..g.h {
                        for gx in 0..g.w {
                            if g.on(gx, gy) {
                                for b in 0..k {
                                    for a in 0..k {
                                        let yy = gy * k + b;
                                        let v = yy as f32 / (8 * k) as f32;
                                        let c = if v < 0.35 {
                                            0xfff4b8u32
                                        } else if v < 0.62 {
                                            0xffd458
                                        } else {
                                            0xf09830
                                        };
                                        im.set(x + gx * k + a, 3 + yy, rgb(c))
                                    }
                                }
                            }
                        }
                    }
                }
                x += font::char_w(c) * k
            }
            im.outline();
            let mut o = im.clone();
            o.outline();
            o
        };
        let (a, b) = (big("Lanterns of", 2), big("Wickmere", 5));
        let w = a.w.max(b.w) + 8;
        let mut im = Img::new(w, 78);
        for (g, x, y) in [(&a, (w - a.w) / 2, 0), (&b, (w - b.w) / 2, 21)] {
            for yy in 0..g.h {
                for xx in 0..g.w {
                    if g.on(xx, yy) {
                        im.set(x + xx + 2, y + yy + 3, 0x90180c20)
                    }
                }
            }
            im.blit(g, x, y)
        }
        im
    });
    cx.put(s, x - s.w as i32 / 2, y);
    // a moth that can't leave the light alone
    let a = (cx.t * 0.8).sin();
    let mf = (cx.t * 8.0) as u32 % 2;
    let m = cx.sprite("amb", &[2, mf], || art::critters::ambient("moth", mf as u8));
    cx.put(m, x + (a * 90.0) as i32, y + 14 + ((cx.t * 2.1).sin() * 9.0) as i32);
}

pub fn run(g: &mut Game, inp: &Input, ptr: Option<(i32, i32)>) {
    let Screen::Title(page) = g.screen.clone() else { return };
    let t = (g.clock * 8.0).floor() / 8.0;
    g.view.tick(inp.dt, &g.w);
    g.view.hide_player = true;
    g.view.draw(&g.w, &mut g.atlas, &mut g.frame, t, inp.dt, None);
    let (vw, vh) = (g.frame.w, g.frame.h);
    let mut next = page.clone();
    let mut act = None;
    let tm = &mut g.title;
    let mut save_set = false;
    {
        let mut c = Cx { atlas: &mut g.atlas, f: &mut g.frame, inp, focus: &mut g.focus, ptr, sfx: &mut g.sounds, t, tip: None };
        let cx = &mut c;
        cx.fill(r(0, 0, vw, vh), 0x38140c28);
        let x = vw / 2 - 60;
        match &page {
            Page::Main => {
                logo(cx, vw / 2, vh / 2 - 100);
                let any = tm.saves.iter().any(|s| s.is_some());
                let mut y = vh / 2 + 4;
                if any && cx.button("cont", r(x, y, 120, 19), "Continue") {
                    next = Page::Load
                }
                if any {
                    y += 23
                }
                if cx.button("new", r(x, y, 120, 19), "New farm") {
                    next = Page::Create;
                    tm.avatar = Avatar::default();
                    tm.name = "Robin".into();
                    tm.farm = "Wickfield".into();
                    tm.field = 0;
                    tm.dirty = true
                }
                y += 23;
                if cx.button("opt", r(x, y, 58, 19), "Settings") {
                    next = Page::Options
                }
                if cx.button("ctl", r(x + 62, y, 58, 19), "Controls") {
                    next = Page::Controls;
                    tm.straight = true
                }
                y += 23;
                if cx.button("quit", r(x, y, 58, 19), "Quit") {
                    g.quit = true
                }
                if cx.button("about", r(x + 62, y, 58, 19), "About") {
                    next = Page::Credits
                }
                // a quiet word in the corner when there is something newer
                let b = r(6, vh - 36, 132, 18);
                match &g.updates.state {
                    Update::Loading(n) => {
                        cx.text_out(8, vh - 28, &format!("Fetching the new version: {n}%"), CREAM);
                    }
                    Update::Ready(_) => {
                        if cx.button("upd", b, "Restart to update") {
                            g.restart = true;
                            g.quit = true
                        }
                    }
                    s => {
                        let label = match s {
                            Update::Offered(v) => format!("Get version {v}"),
                            Update::Failed(_) => "Updates".into(),
                            _ if g.updates.fresh => "What's new".into(),
                            _ => String::new(),
                        };
                        if !label.is_empty() && cx.button("upd", b, &label) {
                            next = Page::Updates(false)
                        }
                    }
                }
                cx.text_out(6, vh - 14, concat!("v", env!("CARGO_PKG_VERSION")), CREAM);
            }
            Page::Load | Page::Erase(_) => {
                let a = r(vw / 2 - 140, vh / 2 - 72, 280, 150);
                cx.window(a, "Your farms");
                for i in 0..3 {
                    let b = r(a.x + 20, a.y + 16 + i as i32 * 34, a.w - 32, 31);
                    match &tm.saves[i] {
                        Some((n, d)) => {
                            let row = r(b.x, b.y, b.w - 48, b.h);
                            let q = cx.row(key("sv", &[i as u32]), row);
                            cx.text(b.x + 8, b.y + 5, n, INK);
                            cx.text(b.x + 8, b.y + 17, d, SOFT);
                            if q.click {
                                act = Some((0, i))
                            }
                            if cx.button(
                                &format!("er{i}"),
                                r(b.x2() - 44, b.y + 7, 44, 16),
                                if page == Page::Erase(i) { "Sure?" } else { "Erase" },
                            ) {
                                if page == Page::Erase(i) {
                                    act = Some((1, i))
                                } else {
                                    next = Page::Erase(i)
                                }
                            }
                        }
                        None => {
                            cx.text(b.x + 8, b.y + 11, "Empty", FAINT);
                        }
                    }
                }
                if cx.button("bk", r(a.x + a.w / 2 - 40, a.y2() - 28, 80, 17), "Back") || inp.hit(Act::Back) {
                    next = Page::Main
                }
            }
            Page::Options => {
                let a = r(vw / 2 - 190, vh / 2 - 102, 380, 206);
                cx.window(a, "Settings");
                match menus::system(cx, a.inset(10), &mut g.settings, &g.updates, false) {
                    Out::Go(Menu::Updates) => next = Page::Updates(true),
                    Out::Go(_) => {
                        next = Page::Controls;
                        tm.straight = false
                    }
                    Out::Save => save_set = true,
                    Out::Quit => g.quit = true,
                    Out::Title => next = Page::Main,
                    _ => {}
                }
                if inp.hit(Act::Back) {
                    next = Page::Main
                }
            }
            Page::Updates(deep) => {
                let a = r(vw / 2 - 190, vh / 2 - 103, 380, 206);
                match menus::updates(cx, a, &mut g.updates, false) {
                    Out::Close => next = if *deep { Page::Options } else { Page::Main },
                    Out::Restart => {
                        g.restart = true;
                        g.quit = true
                    }
                    _ => {}
                }
            }
            Page::Controls => {
                let a = r(vw / 2 - 202, vh / 2 - 109, 404, 218);
                if menus::controls(cx, a, &mut tm.controls) {
                    next = if tm.straight { Page::Main } else { Page::Options }
                }
            }
            Page::Credits => {
                let a = r(vw / 2 - 170, vh / 2 - 100, 340, 200);
                cx.window(a, "About");
                let mut y = a.y + 18;
                for (t, c) in [("Lanterns of Wickmere", INK), ("A small farm, a forgetful village, and a light that went out thirty years ago.", SOFT), ("Every picture, sound and note of music is drawn or played by the program as it runs. There are no asset files.", SOFT), ("With love for Stardew Valley, by ConcernedApe, and Fields of Mistria, by NPC Studio. This is an independent work and contains nothing of theirs.", SOFT), ("Your farms are kept on this computer and nowhere else.", SOFT)] { y = cx.para(a.x + 16, y, a.w - 32, t, c) + 7 }
                if cx.button("bk", r(a.x + a.w / 2 - 40, a.y2() - 28, 80, 17), "Back") || inp.hit(Act::Back) {
                    next = Page::Main
                }
            }
            Page::Create => create(cx, tm, &mut g.settings.she, &mut next, &mut act),
        }
        cx.draw_tip();
    }
    if save_set {
        g.save_settings()
    }
    match act {
        Some((0, i)) => {
            if !g.load(i) {
                g.toast("That save can't be read.".into())
            }
            return;
        }
        Some((1, i)) => {
            g.store.remove(&format!("save{i}"));
            g.title.refresh(g.store.as_ref());
            next = if g.title.saves.iter().any(|s| s.is_some()) { Page::Load } else { Page::Main }
        }
        Some((2, _)) => {
            let slot = g.title.saves.iter().position(|s| s.is_none()).unwrap_or(0);
            let nm = g.title.name.trim().to_string();
            let fm = g.title.farm.trim().to_string();
            let seed = if g.title.seed != 0 { g.title.seed } else { key(&format!("{nm}{fm}{}", g.clock), &[]) };
            let w = World::new(
                seed,
                if nm.is_empty() { "Robin" } else { &nm },
                if fm.is_empty() { "Wickfield" } else { &fm },
                g.title.avatar.clone(),
            );
            g.start(w, slot);
            return;
        }
        _ => {}
    }
    if next != page {
        g.focus.reset();
        g.screen = Screen::Title(next)
    }
}

fn create(cx: &mut Cx, tm: &mut TitleMem, she: &mut bool, next: &mut Page, act: &mut Option<(u8, usize)>) {
    let (vw, vh) = (cx.w(), cx.h());
    let a = r(vw / 2 - 190, vh / 2 - 98, 380, 206);
    cx.window(a, "Who's moving in?");
    let b = a.inset(11);
    // preview
    cx.well(r(b.x, b.y + 4, 106, 138));
    let l = tm.avatar.look();
    let k = key(&format!("{l:?}"), &[]);
    cx.face(&l, "happy", b.x + 5, b.y + 6, true);
    let d = [Dir::Down, Dir::Right, Dir::Up, Dir::Left][((cx.t * 0.7) as usize) % 4];
    let f = (cx.t * 6.0) as u8 % 4;
    let s = cx.sprite("cc", &[k as u32, d as u32, f as u32], || art::chars::sprite(&l, d, art::chars::Pose::Walk(f)));
    cx.put(s, b.x + 37, b.y + 94);
    // names
    let x = b.x + 114;
    for (i, lab) in ["Name", "Farm"].iter().enumerate() {
        let f = r(x + 40, b.y + 4 + i as i32 * 19, 118, 16);
        cx.text(x, f.y + 4, lab, INK);
        let q = cx.area(key("fld", &[i as u32]), f);
        cx.well(f);
        if q.hot {
            cx.frame(f, 0xffe09030)
        }
        if q.click {
            tm.field = i;
            tm.dirty = true
        }
        let t = if i == 0 { &mut tm.name } else { &mut tm.farm };
        if tm.field == i {
            if tm.dirty && !cx.inp.text.is_empty() {
                t.clear()
            }
            for c in cx.inp.text.chars() {
                if t.chars().count() < 12 && (font::GLYPHS.contains_key(&c) || c == ' ') {
                    t.push(c);
                    tm.dirty = false
                }
            }
            for _ in 0..cx.inp.backspace {
                t.pop();
                tm.dirty = false
            }
        }
        let e = cx.raw(f.x + 5, f.y + 4, t, INK);
        if tm.field == i && (cx.t * 2.0) as i32 % 2 == 0 {
            cx.fill(r(e, f.y + 3, 1, 9), INK)
        }
        if cx.button(&format!("rn{i}"), r(f.x2() + 4, f.y, 44, 16), "Dice") {
            let v: &[&str] = if i == 0 {
                &[
                    "Robin", "Wren", "Alder", "Marlow", "Juno", "Tamsin", "Cass", "Ida", "Bo", "Odessa", "Fern", "Rafi", "Nico",
                    "Sunny",
                ]
            } else {
                &[
                    "Wickfield",
                    "Mossgate",
                    "Thistledown",
                    "Candlewick",
                    "Bramble",
                    "Larkrise",
                    "Honeycomb",
                    "Oxbow",
                    "Hollow",
                    "Firefly",
                ]
            };
            let k = v.iter().position(|n| *n == t.as_str()).map_or(0, |k| k + 1) % v.len();
            *t = v[k].into();
        }
    }
    let av = &mut tm.avatar;
    let rows: [(&str, &mut u8, u8); 8] = [
        ("Skin", &mut av.skin, SKINS.len() as u8),
        ("Hair", &mut av.hair, HAIRS.len() as u8),
        ("Hair colour", &mut av.haircol, HAIRCOLS.len() as u8),
        ("Eyes", &mut av.eye, EYECOLS.len() as u8),
        ("Outfit", &mut av.top, TOPS.len() as u8),
        ("Outfit colour", &mut av.topcol, CLOTHCOLS.len() as u8),
        ("Trousers", &mut av.bottom, BOTTOMCOLS.len() as u8),
        ("Extra", &mut av.acc, ACCS.len() as u8),
    ];
    for (i, (n, v, m)) in rows.into_iter().enumerate() {
        let y = b.y + 45 + i as i32 * 15;
        cx.text(x, y + 3, n, INK);
        if cx.button(&format!("l{i}"), r(x + 82, y, 22, 14), "<") {
            *v = (*v + m - 1) % m
        }
        let val = match i {
            1 => HAIRS[*v as usize].to_string(),
            4 => TOPS[*v as usize].into(),
            7 => ACCS[*v as usize].trim_start_matches("hat_").into(),
            _ => String::new(),
        };
        let col = match i {
            0 => SKINS[*v as usize],
            2 => HAIRCOLS[*v as usize],
            3 => EYECOLS[*v as usize],
            5 => CLOTHCOLS[*v as usize],
            6 => BOTTOMCOLS[*v as usize],
            _ => 0,
        };
        if val.is_empty() {
            cx.fill(r(x + 116, y + 1, 48, 12), INK);
            cx.fill(r(x + 117, y + 2, 46, 10), rgb(col))
        } else {
            cx.text_mid(x + 140, y + 3, &val, SOFT)
        }
        if cx.button(&format!("r{i}"), r(x + 176, y, 22, 14), ">") {
            *v = (*v + 1) % m
        }
    }
    if cx.button("rnd", r(b.x, b.y + 146, 106, 16), "Surprise me") {
        tm.seed = tm.seed.wrapping_add(1);
        let h = |k: u32, m: usize| (hash(tm.seed as i32, k as i32, 5) % m as u32) as u8;
        *av = Avatar {
            skin: h(1, 6),
            hair: h(2, HAIRS.len()),
            haircol: h(3, HAIRCOLS.len()),
            eye: h(4, EYECOLS.len()),
            top: h(5, TOPS.len()),
            topcol: h(6, CLOTHCOLS.len()),
            bottom: h(7, BOTTOMCOLS.len()),
            acc: h(8, ACCS.len()),
        };
        tm.seed = 0;
        tm.seed = tm
            .seed
            .max(hash(av.skin as i32, av.hair as i32 * 13 + av.acc as i32, av.haircol as u32 + av.topcol as u32 * 31) as u64);
    }
    if cx.button("bk", r(b.x, b.y2() - 18, 80, 18), "Back") || cx.inp.hit(Act::Back) {
        *next = Page::Main
    }
    if sim::lang::now() == sim::lang::Lang::Polish
        && cx.button("she", r(b.x + 86, b.y2() - 18, 148, 18), if *she { "a farmer (she)" } else { "a farmer (he)" })
    {
        *she ^= true
    }
    if cx.button("go", r(b.x2() - 120, b.y2() - 18, 118, 18), "Move to Wickmere") {
        *act = Some((2, 0))
    }
}
