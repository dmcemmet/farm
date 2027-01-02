//! Moving the furniture about, and buying more of it. The house itself stays in view: a marker goes from tile to tile,
//! takes up what's under it and sets it down again.
use super::*;
use sim::home::*;

/// Where you are with it, from one frame to the next.
#[derive(Default)]
pub struct Plan {
    /// The tile being looked at; nought before the first frame.
    at: (i32, i32),
    hand: Option<Piece>,
    /// How what's in hand stood before it was taken up.
    from: Option<Piece>,
    /// The cupboard with everything that isn't standing anywhere, and which of its pages is open.
    open: bool,
    page: usize,
    /// Where the corner of the house is on the screen.
    pub eye: (i32, i32),
    wait: f32,
    last: (i32, i32),
    says: Option<(&'static str, f32)>,
}
impl Plan {
    /// Whatever is being carried goes back where it came from, or into the cupboard.
    pub fn let_go(&mut self, w: &mut World) {
        match (self.hand.take(), self.from.take()) {
            (Some(_), Some(f)) => w.return_piece(f),
            (Some(h), None) => w.stow_piece(h),
            _ => {}
        }
    }
    /// What the camera should look at: the marker, when it's moved by hand, and the middle of the room otherwise.
    pub fn gaze(&self, w: &World) -> (f32, f32) {
        if self.at == (0, 0) {
            return (w.p.x, w.p.y - 12.0);
        }
        (self.at.0 as f32 * 16.0 + 8.0, self.at.1 as f32 * 16.0 + 8.0)
    }
}

/// A piece as it's drawn in the house.
fn picture(cx: &mut Cx, kind: &Kind, suite: u8, turn: u8) -> Sp {
    let (w, h) = kind.size(turn);
    let t = turn as u32 % kind.turns.max(1) as u32;
    let var = match kind.prop {
        "table" => (w * 100 + h) as u32 + t * 10000,
        "rug" => (w * 100 + h) as u32,
        _ => t,
    };
    let k = [KINDS.iter().position(|k| k.id == kind.id).unwrap() as u32, suite as u32, var];
    cx.sprite("furn", &k, || art::props::prop(kind.prop, var, 0, 0, kind.prop == "lamp", SUITES[suite as usize].id))
}
fn called(k: &Owned) -> String {
    let d = kind(&k.0).unwrap();
    if d.suited {
        format!("{} ({})", d.name, SUITES[k.1 as usize].name)
    } else {
        sim::lang::tr(d.name).to_string()
    }
}

const BAR: i32 = 34;

/// Moving the furniture about: the room itself is the page, with a bar along the bottom.
pub(super) fn arrange(cx: &mut Cx, w: &mut World, p: &mut Plan) -> Out {
    if p.at == (0, 0) {
        p.at = w.p.tile();
    }
    if p.open {
        return cupboard(cx, w, p);
    }
    let (sw, sh) = (cx.w(), cx.h());
    let bar = r(6, sh - BAR - 4, sw - 12, BAR);
    let (mw, mh) = {
        let m = w.map(sim::map::MapId::FarmHouse);
        (m.w, m.h)
    };
    // the house is drawn at the world's size, and everything here at the interface's
    let (zoom, size) = (cx.f.scale.max(1), cx.f.ui_scale.max(1));
    let (eye, f) = (p.eye, (zoom, size));
    let on = move |x: i32, y: i32, w: i32, h: i32| {
        let to = |v: i32| (v * f.0).div_euclid(f.1);
        let (x0, y0) = (to(eye.0 + x), to(eye.1 + y));
        r(x0, y0, to(eye.0 + x + w) - x0, to(eye.1 + y + h) - y0)
    };
    // the marker: the pointer leads it, or the keys take it a tile at a time
    let over = cx.focus.mouse && cx.ptr.is_some_and(|q| bar.has(q));
    if cx.focus.mouse {
        if let Some(q) = cx.ptr.filter(|_| !over) {
            let q = (q.0 * size / zoom, q.1 * size / zoom);
            p.at = ((q.0 - eye.0).div_euclid(16).clamp(0, mw - 1), (q.1 - eye.1).div_euclid(16).clamp(0, mh - 1))
        }
    }
    let v = cx.inp.dir();
    let d = ((v.0.abs() > 0.5) as i32 * v.0.signum() as i32, (v.1.abs() > 0.5) as i32 * v.1.signum() as i32);
    p.wait -= cx.inp.dt;
    if d != (0, 0) && (d != p.last || p.wait <= 0.0) {
        p.wait = if d != p.last { 0.28 } else { 0.07 };
        p.at = ((p.at.0 + d.0).clamp(0, mw - 1), (p.at.1 + d.1).clamp(0, mh - 1));
        cx.focus.mouse = false
    }
    p.last = d;
    let click = cx.inp.hit(Act::Interact) || cx.inp.left_pressed && !over;
    let alt = cx.inp.hit(Act::Alt) || cx.inp.right_pressed && !over;
    let turn = alt || cx.inp.scroll.abs() > 0.9;
    let lay = |h: &Piece, at: (i32, i32)| {
        let (a, b) = h.size();
        (at.0 - (a - 1) / 2, at.1 - (b - 1) / 2)
    };
    let mut line = String::new();
    let mut sub: (&str, u32) = ("", SOFT);
    if let Some(mut h) = p.hand.take() {
        if turn && h.def().turns > 1 {
            h.turn = (h.turn + 1) % h.def().turns;
            cx.sfx.push("ui_move")
        }
        (h.x, h.y) = lay(&h, p.at);
        let ok = w.fits(&h);
        line = called(&h.key());
        if let Err(e) = ok {
            sub = (e, RED)
        }
        let (a, b) = h.size();
        for (x, y) in h.tiles() {
            let c = if ok.is_ok() { 0x6080c070 } else { 0x70d05040 };
            cx.fill(on(x * 16, y * 16, 16, 16), c)
        }
        cx.frame(on(h.x * 16, h.y * 16, a * 16, b * 16), if ok.is_ok() { 0xffd8ecc0 } else { 0xfff0a890 });
        let s = picture(cx, h.def(), h.suite, h.turn);
        let q = on(h.x * 16 + a * 8 - s.w as i32 / 2, (h.y + b) * 16 - s.h as i32, s.w as i32, s.h as i32);
        cx.f.ui.push(quad(s, q.x, q.y).size(q.w, q.h).tint(if ok.is_ok() { 0xe0ffffff } else { 0xa0ffb0a0 }));
        let away = cx.inp.hit(Act::TabPrev);
        if click {
            match w.set_piece(h.clone()) {
                Ok(()) => {
                    cx.sfx.push("place");
                    // and the next one like it, if it came out of the cupboard
                    if p.from.is_none() {
                        let turn = h.turn;
                        p.hand = w.take_stored(&h.key(), 0, 0).map(|n| Piece { turn, ..n })
                    }
                    p.from = None
                }
                Err(e) => {
                    cx.sfx.push("deny");
                    p.says = Some((e, 2.0));
                    p.hand = Some(h)
                }
            }
        } else if away && !w.may_stow(&h) {
            cx.sfx.push("deny");
            p.says = Some(("You need somewhere to sleep. Set up another bed first.", 2.5));
            p.hand = Some(h)
        } else if away || cx.inp.hit(Act::Back) {
            cx.sfx.push("ui_move");
            if away {
                p.from = None
            }
            p.hand = Some(h);
            p.let_go(w)
        } else {
            p.hand = Some(h)
        }
    } else {
        let there = w.home.at(p.at);
        match there.map(|i| (i, w.home.pieces[i].clone())) {
            Some((i, q)) => {
                let (a, b) = q.size();
                line = called(&q.key());
                cx.frame(on(q.x * 16 - 1, q.y * 16 - 1, a * 16 + 2, b * 16 + 2), 0xfff4dca0);
                cx.fill(on(q.x * 16, q.y * 16, a * 16, b * 16), 0x30fff0c0);
                if click {
                    p.hand = w.lift_piece(i);
                    p.from = p.hand.clone();
                    // it stays where it is until it's moved
                    p.at = (q.x + (a - 1) / 2, q.y + (b - 1) / 2);
                    cx.sfx.push("pickup")
                } else if alt {
                    if let Some(h) = w.lift_piece(i) {
                        if w.may_stow(&h) {
                            w.stow_piece(h);
                            cx.sfx.push("pickup")
                        } else {
                            w.return_piece(h);
                            cx.sfx.push("deny");
                            p.says = Some(("You need somewhere to sleep. Set up another bed first.", 2.5))
                        }
                    }
                }
            }
            None => {
                cx.frame(on(p.at.0 * 16, p.at.1 * 16, 16, 16), 0xc0f4ead0);
                sub = ("Point at something to move it, or take something out of the cupboard.", SOFT)
            }
        }
        if cx.inp.hit(Act::TabNext) || cx.inp.hit(Act::Use) && !cx.focus.mouse && there.is_none() {
            (p.open, p.page) = (true, 0);
            cx.focus.cur = None;
            cx.sfx.push("ui_ok")
        }
        if cx.inp.hit(Act::Back) {
            return Out::Close;
        }
    }
    if let Some((s, t)) = &mut p.says {
        *t -= cx.inp.dt;
        sub = (*s, RED);
        if *t <= 0.0 {
            p.says = None
        }
    }
    // what it is, what can be done with it, and buttons for those who have nothing but a pointer
    cx.panel_small(bar);
    let names = if line.is_empty() { ROOMS[room_of(p.at.0, p.at.1)].0.to_string() } else { line };
    cx.raw(bar.x + 8, bar.y + 6, &sim::lang::tr(&names), CREAM);
    let held = p.hand.is_some();
    if sub.0.is_empty() || sub.1 == SOFT && !held {
        let keys: Vec<(Act, &str)> = if held {
            let turns = p.hand.as_ref().is_some_and(|h| h.def().turns > 1);
            let mut v = vec![(Act::Interact, "Put Down")];
            if turns {
                v.push((Act::Alt, "Rotate"))
            }
            v.extend([(Act::TabPrev, "Put Away"), (Act::Back, "Cancel")]);
            v
        } else if w.home.at(p.at).is_some() {
            vec![(Act::Interact, "Move"), (Act::Alt, "Put Away"), (Act::TabNext, "Cupboard"), (Act::Back, "Done")]
        } else {
            vec![(Act::TabNext, "Cupboard"), (Act::Back, "Done")]
        };
        cx.prompts(bar.x + 8, bar.y + 19, &keys)
    } else {
        cx.text(bar.x + 8, bar.y + 19, sub.0, if sub.1 == RED { 0xfff0a890 } else { 0xffd8c8a8 });
    }
    if cx.focus.mouse {
        let b = |i: i32| r(bar.x2() - 8 - (i + 1) * 74, bar.y + 8, 70, 18);
        if held {
            if cx.knob("furn_away", b(0), "Put Away", false) {
                let h = p.hand.take().unwrap();
                if w.may_stow(&h) {
                    w.stow_piece(h);
                    p.from = None
                } else {
                    p.says = Some(("You need somewhere to sleep. Set up another bed first.", 2.5));
                    p.hand = Some(h)
                }
            }
        } else {
            if cx.knob("furn_done", b(0), "Done", false) {
                return Out::Close;
            }
            if cx.knob("furn_open", b(1), "Cupboard", false) {
                (p.open, p.page) = (true, 0);
                cx.focus.cur = None
            }
        }
    }
    Out::Stay
}

/// A row of names along the top of a window, of which one is open.
fn tabs(cx: &mut Cx, b: R, names: &[&str], on: &mut usize) {
    let n = names.len();
    let wide = (b.w - 8) / n as i32;
    if cx.inp.hit(Act::TabNext) {
        *on = (*on + 1) % n;
        cx.focus.cur = None;
        cx.sfx.push("ui_move")
    }
    if cx.inp.hit(Act::TabPrev) {
        *on = (*on + n - 1) % n;
        cx.focus.cur = None;
        cx.sfx.push("ui_move")
    }
    for (i, s) in names.iter().enumerate() {
        if cx.knob(s, r(b.x + 4 + i as i32 * wide, b.y + 2, wide - 3, 16), s, i == *on) {
            *on = i;
            cx.focus.cur = None
        }
    }
}

/// Everything you have that isn't standing anywhere, and what you have for the walls and the floors.
fn cupboard(cx: &mut Cx, w: &mut World, p: &mut Plan) -> Out {
    let a = mid(cx, 360, 206);
    cx.window(a, "Cupboard");
    let b = a.inset(10);
    tabs(cx, b, &["Furniture", "Walls", "Floors", "Fittings"], &mut p.page);
    let list = r(b.x + 4, b.y + 24, b.w - 130, b.h - 42);
    let side = r(list.x2() + 8, list.y, b.x2() - list.x2() - 12, list.h);
    cx.well(side);
    let mut shut = cx.inp.hit(Act::Back);
    let room = room_of(p.at.0, p.at.1).min(w.room_count() - 1);
    const H: i32 = 18;
    let vis = (list.h / H) as usize;
    if p.page == 0 {
        let store = w.home.store.clone();
        if store.is_empty() {
            cx.para(
                list.x + 4,
                list.y + 6,
                list.w - 12,
                "There's nothing put away. Bram makes furniture, and you can put away anything that's in your way.",
                SOFT,
            );
        }
        let top = cx.list("store", list, store.len(), vis);
        let mut shown = None;
        for (i, (k, n)) in store.iter().enumerate().skip(top).take(vis) {
            let c = r(list.x, list.y + (i - top) as i32 * H, list.w - 8, H - 1);
            let q = cx.row(key("store", &[i as u32]), c);
            cx.raw(c.x + 6, c.y + 4, &called(k), INK);
            if *n > 1 {
                cx.text_r(c.x2() - 6, c.y + 4, &format!("x{n}"), SOFT)
            }
            if q.hot {
                shown = Some(k.clone())
            }
            if q.click {
                p.hand = w.take_stored(k, 0, 0);
                p.from = None;
                shut = true
            }
        }
        if let Some(k) = shown {
            show(cx, side, kind(&k.0).unwrap(), k.1)
        }
    } else {
        let what = ["", "paper", "floor", "fitted"][p.page];
        let (n, now) = match p.page {
            1 => (PAPERS.len(), w.home.decor[room].paper),
            2 => (FLOORS.len(), w.home.decor[room].floor),
            _ => (SUITES.len(), w.home.fitted),
        };
        let mine: Vec<usize> = (0..n).filter(|k| w.look_price(what, *k) == 0).collect();
        let top = cx.list(what, list, mine.len(), vis);
        let mut shown = now as usize;
        for (i, &k) in mine.iter().enumerate().skip(top).take(vis) {
            let c = r(list.x, list.y + (i - top) as i32 * H, list.w - 8, H - 1);
            let q = cx.row(key(what, &[i as u32]), c);
            cx.text(c.x + 6, c.y + 4, look_name(what, k), INK);
            if k == now as usize {
                cx.text_r(c.x2() - 6, c.y + 4, "In use", GREEN)
            }
            if q.hot {
                shown = k
            }
            if q.click {
                w.redecorate(what, room, k)
            }
        }
        sample(cx, side, what, shown);
        if p.page < 3 {
            cx.text_mid(side.x + side.w / 2, side.y2() - 14, ROOMS[room].0, SOFT)
        }
        if mine.len() == 1 {
            cx.para(list.x + 6, list.y + 28, list.w - 16, "Bram sells others at the workshop.", SOFT);
        }
    }
    let o = foot(cx, a, b, &[(Act::Interact, if p.page == 0 { "Take Out" } else { "Use" }), (Act::Back, "Back")]);
    if shut || matches!(o, Out::Close) {
        p.open = false;
        // the press that chose it must not also set it down
        cx.focus.cur = None
    }
    Out::Stay
}

/// What the `k`th paper, floor, roof or colour is called.
pub(super) fn look_name(what: &str, k: usize) -> &'static str {
    match what {
        "paper" => PAPERS[k].1,
        "floor" => FLOORS[k].1,
        "roof" => ROOFS[k].0,
        "walls" => WALLS[k].0,
        "trim" => TRIMS[k].0,
        _ => SUITES[k].name,
    }
}

/// A piece, twice as large, in the middle of a frame.
fn show(cx: &mut Cx, a: R, k: &'static Kind, suite: u8) {
    let s = picture(cx, k, suite, 0);
    let (sw, sh) = (s.w as i32, s.h as i32);
    let big = if sw * 2 <= a.w - 8 && sh * 2 <= a.h - 16 { 2 } else { 1 };
    cx.f.ui.push(quad(s, a.x + (a.w - sw * big) / 2, a.y + (a.h - sh * big) / 2).size(sw * big, sh * big))
}
/// A corner of a room done in this paper, or on this floor.
fn sample(cx: &mut Cx, a: R, what: &str, k: usize) {
    if what == "fitted" {
        let st = SUITES[k].id;
        let x = a.x + a.w / 2 - 40;
        for (i, kind) in ["window", "kitchen", "stove", "kitchen"].into_iter().enumerate() {
            let s = cx.sprite("fit", &[k as u32, i as u32], || art::props::prop(kind, i as u32, 0, 0, false, st));
            cx.put(s, x + if i == 0 { 0 } else { 14 + i as i32 * 16 }, a.y + 62 - s.h as i32)
        }
        let s = cx.sprite("fit", &[k as u32, 9], || art::room::hearth(if k == 0 { "cottage" } else { st }, 2, 0));
        cx.put(s, a.x + (a.w - s.w as i32) / 2, a.y + a.h - 12 - s.h as i32);
        return;
    }
    let s = cx.sprite("decor", &[(what == "floor") as u32, k as u32], || {
        let mut m = sim::map::farmhouse_shell(0);
        m.props.clear();
        let mut d = Decor::default();
        if what == "floor" {
            d.floor = k as u8
        } else {
            d.paper = k as u8
        }
        m.decor = vec![d];
        art::terrain::bake(&m, 0).crop(20, 2, 92, 74)
    });
    cx.put(s, a.x + (a.w - s.w as i32) / 2, a.y + 12)
}

/// Bram's furniture: a set at a time.
pub(super) fn buy(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) {
    let n = SUITES.len() + 1;
    let dial = r(b.x + 8, b.y, b.w - 16, 16);
    let step = cx.dial("set", dial).1;
    mem.area = (mem.area as i32 + step).rem_euclid(n as i32) as usize;
    let wide = dial.w / n as i32;
    for i in 0..n {
        let name = if i < SUITES.len() { SUITES[i].name } else { "By Itself" };
        if cx.knob(&format!("set{i}"), r(dial.x + i as i32 * wide, dial.y, wide - 2, 15), name, i == mem.area) {
            mem.area = i;
            mem.sel = 0
        }
    }
    let set = mem.area.min(SUITES.len());
    let (suited, suite) = (set < SUITES.len(), if set < SUITES.len() { set } else { 0 });
    let about = if suited { SUITES[suite].about } else { "Things there's only one way to make." };
    cx.text(b.x + 12, b.y + 20, about, SOFT);
    let list = r(b.x + 8, b.y + 33, b.w - 136, b.h - 50);
    let side = r(list.x2() + 8, list.y, b.x2() - list.x2() - 16, list.h);
    cx.well(side);
    if suited && !w.suite_open(suite) {
        cx.para(list.x + 6, list.y + 10, list.w - 16, SUITES[suite].wait, SOFT);
        show(cx, side, kind("armchair").unwrap(), suite as u8);
        return;
    }
    const H: i32 = 16;
    let vis = (list.h / H) as usize;
    let all: Vec<&'static Kind> = World::catalogue(suited).collect();
    let name = format!("buy{set}");
    let top = cx.list(&name, list, all.len(), vis);
    let owned = w.pieces_owned();
    for (i, k) in all.iter().enumerate().skip(top).take(vis) {
        let c = r(list.x, list.y + (i - top) as i32 * H, list.w - 8, H - 1);
        let q = cx.row(key(&name, &[i as u32]), c);
        let g = w.piece_price(k, suite);
        let x = cx.text(c.x + 6, c.y + 3, k.name, INK);
        let have = owned.get(&(k.id.to_string(), suite as u8)).copied().unwrap_or(0);
        if have > 0 {
            cx.text(x + 6, c.y + 3, &format!("x{have}"), FAINT);
        }
        cx.gold_r(c.x2() - 4, c.y + 3, g, if w.p.gold >= g { INK } else { RED });
        if q.hot {
            mem.sel = i
        }
        if q.click && w.buy_piece(k, suite) {
            w.toast(format!("{}: it will be in the cupboard at home.", k.name))
        }
    }
    show(cx, side, all[mem.sel.min(all.len() - 1)], suite as u8)
}

/// Bram's patterns for the walls and floors, and paint for the outside.
pub(super) fn looks(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem, outside: bool) {
    let pages: &[(&str, &str)] = if outside {
        &[("roof", "Roof"), ("walls", "Outside Walls"), ("trim", "Doors and Shutters")]
    } else {
        &[("paper", "Walls"), ("floor", "Floors"), ("fitted", "Fittings")]
    };
    let n = pages.len();
    let dial = r(b.x + 8, b.y, b.w - 16, 16);
    let step = cx.dial("look", dial).1;
    mem.area = (mem.area as i32 + step).rem_euclid(n as i32) as usize;
    let wide = dial.w / n as i32;
    for (i, p) in pages.iter().enumerate() {
        if cx.knob(p.0, r(dial.x + i as i32 * wide, dial.y, wide - 2, 15), p.1, i == mem.area) {
            mem.area = i;
            mem.sel = 0
        }
    }
    let what = pages[mem.area].0;
    cx.text(
        b.x + 12,
        b.y + 20,
        if outside {
            "Pay for a colour once. After that, changing back costs nothing."
        } else {
            "Pay for a pattern once, and use it in any room. Hang it from your cupboard at home."
        },
        SOFT,
    );
    let list = r(b.x + 8, b.y + 33, b.w - if outside { 190 } else { 136 }, b.h - 50);
    let side = r(list.x2() + 8, list.y, b.x2() - list.x2() - 16, list.h);
    cx.well(side);
    const H: i32 = 16;
    let vis = (list.h / H) as usize;
    let count = match what {
        "paper" => PAPERS.len(),
        "floor" => FLOORS.len(),
        "roof" => ROOFS.len(),
        "walls" => WALLS.len(),
        "trim" => TRIMS.len(),
        _ => SUITES.len(),
    };
    let top = cx.list(what, list, count, vis);
    let slot = ["roof", "walls", "trim"].iter().position(|s| *s == what);
    for i in top..(top + vis).min(count) {
        let c = r(list.x, list.y + (i - top) as i32 * H, list.w - 8, H - 1);
        let q = cx.row(key(what, &[i as u32]), c);
        let g = w.look_price(what, i);
        let shut = what == "fitted" && !w.suite_open(i);
        cx.text(c.x + 6, c.y + 3, look_name(what, i), if shut { FAINT } else { INK });
        let now = slot.is_some_and(|s| w.home.outside[s] as usize == i);
        if shut {
            cx.text_r(c.x2() - 4, c.y + 3, "Not yet", FAINT)
        } else if now {
            cx.text_r(c.x2() - 4, c.y + 3, "In use", GREEN)
        } else if g == 0 {
            cx.text_r(c.x2() - 4, c.y + 3, if outside { "Use" } else { "Yours" }, GREEN)
        } else {
            cx.gold_r(c.x2() - 4, c.y + 3, g, if w.p.gold >= g { INK } else { RED })
        }
        if q.hot {
            mem.sel = i
        }
        if q.click && !shut && w.buy_look(what, i) {
            if outside {
                w.redecorate(what, 0, i)
            } else if g > 0 {
                w.toast(format!("{}: use it from the cupboard at home.", look_name(what, i)))
            }
        }
    }
    let sel = mem.sel.min(count - 1);
    if let Some(s) = slot {
        // the house as it would look
        let mut o = w.home.outside;
        o[s] = sel as u8;
        let var = house_look(w.p.house, o);
        let sp = cx.sprite("houselook", &[var], || art::build::building("farmhouse", var, 0, false).unwrap().0);
        let (sw, sh) = (sp.w as i32, sp.h as i32);
        let y = side.y + (side.h - sh).max(0) / 2;
        cx.put(sp, side.x + (side.w - sw) / 2, y)
    } else {
        sample(cx, side, what, sel)
    }
}

pub(super) fn build_tabs(cx: &mut Cx, b: R, on: &mut usize) {
    tabs(cx, b, &["Building", "Furniture", "Decorating", "Outside", "Plots"], on)
}
