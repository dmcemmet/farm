//! Title screen, save slots and the character creator.
use crate::input::*;
use crate::settings::*;
use crate::ui::*;
use crate::*;
use art::canvas::*;
use art::font;

/// A page of the title screen.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Main,
    Load,
    Create,
    Options,
    /// Asks before a save is thrown away.
    Erase(usize),
    Credits,
    /// Every scene in the story, to watch again or to check.
    Scenes,
    /// Any part of the mine, with the right things in the bag.
    Drill,
    Controls,
    /// Whether to go back to the settings afterwards.
    Updates(bool),
}

/// What the title screen remembers from one frame to the next.
#[derive(Default)]
pub struct TitleMem {
    /// The name and the state of each save, as shown.
    pub saves: Vec<Option<(String, String)>>,
    pub avatar: Avatar,
    pub dressing: crate::dress::Dressing,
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
    /// Which part of the story the list of scenes is open at.
    pub part: usize,
    /// What is in the bag for practice.
    pub kit: usize,
    /// There is a place left for another farm.
    pub room: bool,
}
impl TitleMem {
    /// A blank page for somebody new.
    pub fn begin(&mut self) {
        self.avatar = Avatar::fresh();
        self.dressing = Default::default();
        (self.name, self.farm) = ("Robin".into(), "Wickfield".into());
        self.field = 0;
        self.dirty = true
    }
    /// Looks at the saves again.
    pub fn refresh(&mut self, s: &dyn Store) {
        self.room = free_slot(s).is_some();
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
/// A place with nothing in it, not even a save that can't be read.
fn free_slot(s: &dyn Store) -> Option<usize> {
    (0..3).find(|i| s.read(&format!("save{i}")).is_none())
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

/// The name of the game, in letters three times as big.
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

/// Draws the page that is open over a farm nobody lives on, and does what the player asks.
pub fn run(g: &mut Game, inp: &Input, ptr: Option<(i32, i32)>) {
    let Screen::Title(page) = g.screen.clone() else { return };
    let t = (g.clock * 8.0).floor() / 8.0;
    g.view.tick(inp.dt, &g.w);
    g.view.hide_player = true;
    g.view.draw(&g.w, &mut g.atlas, &mut g.frame, t, inp.dt, None);
    let (vw, vh) = (g.frame.uw, g.frame.uh);
    let mut next = page.clone();
    let mut act = None;
    let tm = &mut g.title;
    let mut save_set = false;
    {
        let mut c = Cx {
            atlas: &mut g.atlas,
            f: &mut g.frame,
            inp,
            focus: &mut g.focus,
            ptr,
            sfx: &mut g.sounds,
            t,
            tip: None,
            grids: vec![],
            tip_grid: None,
        };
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
                    // never on top of a farm that is there already
                    if tm.room {
                        next = Page::Create;
                        tm.begin()
                    } else {
                        next = Page::Load;
                        act = Some((3, 0))
                    }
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
                if cx.button("drill", r(vw - 96, vh - 45, 90, 18), "Practice") {
                    next = Page::Drill
                }
                if cx.button("scenes", r(vw - 96, vh - 24, 90, 18), "Cutscenes") {
                    next = Page::Scenes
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
                let was = g.settings.layout;
                let done = menus::controls(cx, a, &mut tm.controls, &mut g.settings);
                save_set |= g.settings.layout != was;
                if done {
                    next = if tm.straight { Page::Main } else { Page::Options }
                }
            }
            Page::Credits => {
                let a = r(vw / 2 - 170, vh / 2 - 100, 340, 200);
                cx.window(a, "About");
                let mut y = a.y + 18;
                for (t, c) in [("Lanterns of Wickmere", INK), ("A small farm, a forgetful town, and a light that went out thirty years ago.", SOFT), ("Every picture, sound and note of music is drawn or played by the program as it runs. There are no asset files.", SOFT), ("With love for Stardew Valley, by ConcernedApe, and Fields of Mistria, by NPC Studio. This is an independent work and contains nothing of theirs.", SOFT), ("Your farms are kept on this computer and nowhere else.", SOFT)] { y = cx.para(a.x + 16, y, a.w - 32, t, c) + 7 }
                if cx.button("bk", r(a.x + a.w / 2 - 40, a.y2() - 28, 80, 17), "Back") || inp.hit(Act::Back) {
                    next = Page::Main
                }
            }
            Page::Scenes => {
                if let Some(i) = scenes(cx, &mut tm.part, &mut next) {
                    act = Some((4, i))
                }
            }
            Page::Drill => {
                if let Some(i) = drills(cx, &mut tm.kit, &mut next) {
                    act = Some((5, i))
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
        Some((4, i)) => {
            g.watch(&sim::DATA.events[i].id);
            return;
        }
        Some((5, i)) => {
            g.drill(i, g.title.kit);
            return;
        }
        Some((3, _)) => g.toast("There's room for three farms. Remove one to start another.".into()),
        Some((2, _)) => {
            let Some(slot) = free_slot(g.store.as_ref()) else { return };
            let nm = g.title.name.trim().to_string();
            let fm = g.title.farm.trim().to_string();
            let seed = if g.title.seed != 0 { g.title.seed } else { key(&format!("{nm}{fm}{}{}", g.clock, inp.luck), &[]) };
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
    use crate::dress::*;
    let a = r((cx.w() - W) / 2, (cx.h() - H) / 2 + 4, W, H);
    cx.window(a, "Who's moving in?");
    let b = a.inset(11);
    let names = Naming { words: [&mut tm.name, &mut tm.farm], field: &mut tm.field, dirty: &mut tm.dirty };
    pages(cx, b, &mut tm.dressing, &mut tm.avatar, she, Some(names));
    if cx.button("bk", r(b.x, b.y2() - 17, 106, 18), "Back") || cx.inp.hit(Act::Back) {
        *next = Page::Main
    }
    if cx.button("go", r(b.x2() - 130, b.y2() - 17, 130, 18), "Move to Wickmere") {
        *act = Some((2, 0))
    }
}

/// The parts of the story down the left, and the scenes in one of them on the right.
fn scenes(cx: &mut Cx, part: &mut usize, next: &mut Page) -> Option<usize> {
    use sim::reel;
    // as tall as the list of parts needs
    const ROW: i32 = 15;
    let n = reel::PARTS.len();
    let tall = n as i32 * ROW;
    let a = r(cx.w() / 2 - 196, (cx.h() - tall - 46) / 2, 392, tall + 46);
    cx.window(a, "Cutscenes");
    let b = a.inset(11);
    for (i, t) in reel::PARTS.iter().enumerate() {
        let row = r(b.x, b.y + 7 + i as i32 * ROW, 146, ROW - 1);
        let q = cx.row(key("part", &[i as u32]), row);
        if q.click {
            *part = i
        }
        if *part == i && !q.hot {
            cx.fill(row, 0x28d8c8a4)
        }
        cx.text_fit(row.x + 6, row.y + 3, row.w - 12, t, if *part == i { INK } else { SOFT })
    }
    let v: Vec<_> = sim::DATA.events.iter().enumerate().filter(|e| reel::part(e.1) == reel::PARTS[*part]).collect();
    let la = r(b.x + 156, b.y + 7, b.w - 158, tall);
    let mut pick = None;
    let s = cx.list(&format!("sc{part}"), la, v.len(), n);
    for (k, (i, e)) in v.iter().enumerate().skip(s).take(n) {
        let row = r(la.x, la.y + (k - s) as i32 * ROW, la.w - 8, ROW - 1);
        if cx.row(key(&format!("sc{part}"), &[k as u32]), row).click {
            pick = Some(*i)
        }
        cx.text_fit(row.x + 6, row.y + 3, row.w - 12, reel::title(&e.id), INK)
    }
    if cx.button("bk", r(b.x + b.w / 2 - 40, b.y2() - 15, 80, 17), "Back") || cx.inp.hit(Act::Back) {
        *next = Page::Main
    }
    pick
}

/// Which of them to try, or nothing yet.
fn drills(cx: &mut Cx, kit: &mut usize, next: &mut Page) -> Option<usize> {
    use sim::drill::*;
    let a = r(cx.w() / 2 - 196, cx.h() / 2 - 107, 392, 214);
    cx.window(a, "Practice");
    let b = a.inset(11);
    cx.text(b.x + 6, b.y + 11, "What's in the bag", SOFT);
    for (i, (t, _)) in KITS.iter().enumerate() {
        let row = r(b.x, b.y + 26 + i as i32 * 19, 146, 17);
        let q = cx.row(key("kit", &[i as u32]), row);
        if q.click {
            *kit = i
        }
        if *kit == i && !q.hot {
            cx.fill(row, 0x28d8c8a4)
        }
        cx.text_fit(row.x + 6, row.y + 5, row.w - 12, t, if *kit == i { INK } else { SOFT })
    }
    let y = cx.para(b.x + 6, b.y + 72, 138, KITS[*kit].1, SOFT);
    cx.para(b.x + 6, y + 8, 138, "Nothing that happens here is saved. Climb out of the mine to come back.", SOFT);
    let la = r(b.x + 156, b.y + 7, b.w - 158, 170);
    let mut pick = None;
    let s = cx.list("dr", la, DRILLS.len(), 10);
    for (k, (t, _)) in DRILLS.iter().enumerate().skip(s).take(10) {
        let row = r(la.x, la.y + (k - s) as i32 * 17, la.w - 8, 16);
        if cx.row(key("dr", &[k as u32]), row).click {
            pick = Some(k)
        }
        cx.text_fit(row.x + 6, row.y + 4, row.w - 12, t, INK)
    }
    if cx.button("bk", r(b.x + b.w / 2 - 40, b.y2() - 15, 80, 17), "Back") || cx.inp.hit(Act::Back) {
        *next = Page::Main
    }
    pick
}
