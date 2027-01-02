//! Drawing context and a small immediate-mode widget kit. Every widget works with a pointer
//! and with directional focus; the same code path serves mouse, trackpad, keyboard and pad.
use crate::input::*;
use art::canvas::*;
use art::draw::*;
use art::font;
use sim::lang::tr;
use sim::*;

/// A rectangle in the interface's own pixels.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct R {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
pub fn r(x: i32, y: i32, w: i32, h: i32) -> R {
    R { x, y, w, h }
}
impl R {
    pub fn has(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x && p.1 >= self.y && p.0 < self.x + self.w && p.1 < self.y + self.h
    }
    pub fn inset(&self, n: i32) -> R {
        r(self.x + n, self.y + n, self.w - n * 2, self.h - n * 2)
    }
    pub fn mid(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
    pub fn x2(&self) -> i32 {
        self.x + self.w
    }
    pub fn y2(&self) -> i32 {
        self.y + self.h
    }
}

// The interface is quiet: smoked oak panes with cut corners in thin aged brass, so the world keeps the colour.
/// Main text on a pane.
pub const INK: u32 = 0xffefe6d4;
/// Colours for words. `INK` is the usual one.
pub const SOFT: u32 = 0xffb8ac9a;
pub const FAINT: u32 = 0xff857a6c;
pub const CREAM: u32 = 0xfffff4dc;
pub const RED: u32 = 0xffe08a78;
pub const GREEN: u32 = 0xffa4c494;
pub const BLUE: u32 = 0xffa0bccc;
pub const GOLD: u32 = 0xffdcbc7c;
/// Text on lit glass and key caps.
pub const DUSK: u32 = 0xff3a2030;
pub const BRASS: u32 = 0xffa48c62;

/// Rectangle with its corners cut off, the house shape for every pane.
fn cut_rect(im: &mut Img, x: i32, y: i32, w: i32, h: i32, k: i32, c: u32) {
    for j in 0..h {
        let e = (k - j).max(k - (h - 1 - j)).max(0);
        im.rect(x + e, y + j, w - e * 2, 1, c)
    }
}

/// What happened to a widget this frame.
#[derive(Copy, Clone, Debug, Default)]
pub struct Resp {
    pub hot: bool,
    pub click: bool,
    pub alt: bool,
}

/// Which button the keys or the stick are at, and everything else a page needs remembered between frames.
#[derive(Default)]
pub struct Focus {
    /// The one that is chosen, by its `key`.
    pub cur: Option<u64>,
    /// Everything that could be chosen last frame, and then this one. Moving goes by where they lie.
    prev: Vec<(u64, R)>,
    now: Vec<(u64, R)>,
    /// True while the pointer is what chooses the focus.
    pub mouse: bool,
    /// How far down each list is.
    pub scroll: std::collections::HashMap<u64, i32>,
    repeat: f32,
    last_dir: (i32, i32),
    /// Up or down was just pressed, or is repeating.
    pub step: i32,
    /// Rows where left and right change the value rather than move on: last frame's, and this one's.
    dials: (Vec<u64>, Vec<u64>),
    /// Which way the chosen row was just pushed.
    push: i32,
    /// Parts of a row that only a pointer can tell apart.
    spots: Vec<(u64, R)>,
    /// A text box was just pressed: bring up a keyboard if the machine hasn't a real one.
    pub keyboard: bool,
}

/// What a page draws with. Pages keep nothing: each frame they lay themselves out again, and asking for a button both
/// draws it and says whether it was pressed.
pub struct Cx<'a> {
    pub atlas: &'a mut Atlas,
    pub f: &'a mut Frame,
    pub inp: &'a Input,
    pub focus: &'a mut Focus,
    /// Pointer in virtual pixels.
    pub ptr: Option<(i32, i32)>,
    pub sfx: &'a mut Vec<&'static str>,
    /// Seconds on the quantised animation clock.
    pub t: f32,
    /// What to show beside whatever is pointed at.
    pub tip: Option<(String, String)>,
    /// The blocks of slots drawn so far, and which of them the tip is about.
    pub grids: Vec<R>,
    pub tip_grid: Option<usize>,
}

impl Focus {
    /// Where the widget called `name` was last drawn.
    pub fn place(&self, name: &str) -> Option<R> {
        self.nth(name, &[])
    }
    /// One of a row of widgets that share a name.
    pub fn nth(&self, name: &str, k: &[u32]) -> Option<R> {
        let id = key(name, k);
        self.now.iter().chain(&self.prev).chain(&self.spots).find(|w| w.0 == id).map(|w| w.1)
    }
    pub fn reset(&mut self) {
        self.cur = None;
        self.prev.clear();
        self.now.clear()
    }
    /// Resolve directional navigation against last frame's widgets.
    pub fn begin(&mut self, inp: &Input, ptr: Option<(i32, i32)>, sfx: &mut Vec<&'static str>) {
        self.prev = std::mem::take(&mut self.now);
        self.dials = (std::mem::take(&mut self.dials.1), vec![]);
        self.push = 0;
        self.spots.clear();
        if inp.pointer_moved || inp.left_pressed || inp.right_pressed {
            self.mouse = true
        }
        let v = inp.dir();
        let d = if v.0.abs() > 0.5 && v.0.abs() >= v.1.abs() {
            (v.0.signum() as i32, 0)
        } else if v.1.abs() > 0.5 {
            (0, v.1.signum() as i32)
        } else {
            (0, 0)
        };
        let mut step = false;
        if d != self.last_dir {
            step = d != (0, 0);
            self.repeat = 0.32
        } else if d != (0, 0) {
            self.repeat -= inp.dt;
            if self.repeat <= 0.0 {
                step = true;
                self.repeat = 0.09
            }
        }
        self.last_dir = d;
        self.step = if step { d.1 } else { 0 };
        if step || inp.hit(Act::Interact) && !self.mouse {
            self.mouse = false
        }
        if self.mouse {
            if let Some(p) = ptr {
                self.cur = self.prev.iter().rev().find(|w| w.1.has(p)).map(|w| w.0)
            }
            return;
        }
        let here = self.cur.and_then(|c| self.prev.iter().find(|w| w.0 == c)).copied();
        let Some((id, a)) = here else {
            self.cur = self.prev.iter().min_by_key(|w| (w.1.y / 6, w.1.x)).map(|w| w.0);
            return;
        };
        if !step {
            return;
        }
        if d.0 != 0 && self.dials.0.contains(&id) {
            self.push = d.0;
            return;
        }
        let (ax, ay) = a.mid();
        let best = self
            .prev
            .iter()
            .filter(|w| w.0 != id)
            .filter_map(|w| {
                let (bx, by) = w.1.mid();
                let (dx, dy) = (bx - ax, by - ay);
                let (along, across, gap) = if d.0 != 0 {
                    (dx * d.0, dy.abs(), (w.1.y - a.y2()).max(a.y - w.1.y2()).max(0))
                } else {
                    (dy * d.1, dx.abs(), (w.1.x - a.x2()).max(a.x - w.1.x2()).max(0))
                };
                if along <= 0 {
                    return None;
                }
                if d.0 != 0 && gap > along {
                    return None;
                }
                Some((along + across / 3 + gap * 4, w.0))
            })
            .min_by_key(|b| b.0);
        if let Some((_, w)) = best {
            self.cur = Some(w);
            sfx.push("ui_move")
        }
    }
}

impl<'a> Cx<'a> {
    // the interface has a size of its own
    #[allow(clippy::misnamed_getters)]
    pub fn w(&self) -> i32 {
        self.f.uw
    }
    #[allow(clippy::misnamed_getters)]
    pub fn h(&self) -> i32 {
        self.f.uh
    }
    // ---- primitives ----
    pub fn sprite(&mut self, tag: &str, n: &[u32], f: impl FnOnce() -> Img) -> Sp {
        self.atlas.get(key(tag, n), f)
    }
    /// An illustrated bust, painted at the density of the screen. `arch` trims it to a portrait frame.
    pub fn face(&mut self, look: &sim::data::Look, mood: &str, x: i32, y: i32, arch: bool) {
        let d = density(self.f.ui_scale);
        let k = key("face", &[key(&format!("{look:?}"), &[]) as u32, key(mood, &[]) as u32, d as u32, arch as u32]);
        let s = self.atlas.get(k, || {
            let mut m = art::bust::portrait(look, mood, d);
            if arch {
                crate::hud::arch(&mut m)
            }
            m
        });
        self.f.ui.push(quad(s, x, y).size(art::bust::SIZE, art::bust::SIZE));
    }
    pub fn put(&mut self, s: Sp, x: i32, y: i32) {
        self.f.ui.push(quad(s, x, y))
    }
    pub fn fill(&mut self, a: R, c: u32) {
        let w = self.atlas.white;
        self.f.ui.push(quad(w, a.x, a.y).size(a.w, a.h).flat(if c >> 24 == 0 { c | 0xff00_0000 } else { c }))
    }
    /// A shadow `a`, drawn only where `lid`, which will lie on top of it, leaves it showing.
    pub fn under(&mut self, a: R, lid: R, c: u32) {
        let (x, y) = (lid.x.clamp(a.x, a.x2()), lid.y.clamp(a.y, a.y2()));
        let (x2, y2) = (lid.x2().clamp(x, a.x2()), lid.y2().clamp(y, a.y2()));
        for part in
            [r(a.x, a.y, a.w, y - a.y), r(a.x, y2, a.w, a.y2() - y2), r(a.x, y, x - a.x, y2 - y), r(x2, y, a.x2() - x2, y2 - y)]
        {
            if part.w > 0 && part.h > 0 {
                self.fill(part, c)
            }
        }
    }
    pub fn frame(&mut self, a: R, c: u32) {
        self.fill(r(a.x, a.y, a.w, 1), c);
        self.fill(r(a.x, a.y2() - 1, a.w, 1), c);
        self.fill(r(a.x, a.y + 1, 1, a.h - 2), c);
        self.fill(r(a.x2() - 1, a.y + 1, 1, a.h - 2), c)
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        self.raw(x, y, &tr(s), c)
    }
    /// Words that must be shown exactly as they are: names, and lines already translated.
    pub fn raw(&mut self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        let mut x = x;
        for ch in s.chars() {
            if ch != ' ' {
                let ch = font::norm(ch);
                if let Some(g) = font::GLYPHS.get(&ch) {
                    let sp = self.atlas.get(key("g", &[ch as u32]), || g.clone());
                    self.f.ui.push(quad(sp, x, y - font::lift(ch)).flat(c))
                }
            }
            x += font::char_w(ch);
        }
        x
    }
    pub fn text_mid(&mut self, x: i32, y: i32, s: &str, c: u32) {
        let s = tr(s);
        self.raw(x - font::raw_w(&s) / 2, y, &s, c);
    }
    pub fn text_r(&mut self, x: i32, y: i32, s: &str, c: u32) {
        let s = tr(s);
        self.raw(x - font::raw_w(&s), y, &s, c);
    }
    /// Text with a dark outline, for use straight on top of the world.
    pub fn text_out(&mut self, x: i32, y: i32, s: &str, c: u32) {
        let s = &*tr(s);
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)] {
            self.raw(x + dx, y + dy, s, 0xff24182c);
        }
        self.raw(x, y, s, c);
    }
    /// The same, about a middle.
    pub fn text_out_mid(&mut self, x: i32, y: i32, s: &str, c: u32) {
        let w = font::raw_w(&tr(s));
        self.text_out(x - w / 2, y, s, c)
    }
    /// A line of words, cut short with dots if it is too wide.
    pub fn text_fit(&mut self, x: i32, y: i32, w: i32, s: &str, c: u32) {
        let s = &*tr(s);
        if font::raw_w(s) <= w {
            self.raw(x, y, s, c);
            return;
        }
        let mut t = String::new();
        for ch in s.chars() {
            if font::raw_w(&t) + font::char_w(ch) + 6 > w {
                break;
            }
            t.push(ch)
        }
        self.raw(x, y, &format!("{}..", t.trim_end()), c);
    }
    /// Words over as many lines as they need. Gives back where the next line would go.
    pub fn para(&mut self, x: i32, y: i32, w: i32, s: &str, c: u32) -> i32 {
        let mut y = y;
        for l in font::wrap(s, w) {
            self.raw(x, y, &l, c);
            y += font::LINE
        }
        y
    }
    fn nine(&mut self, s: Sp, a: R, b: i32) {
        let (xs, ws) = ([a.x, a.x + b, a.x2() - b], [b, a.w - b * 2, b]);
        let (ys, hs) = ([a.y, a.y + b, a.y2() - b], [b, a.h - b * 2, b]);
        let sx = [0, b, s.w as i32 - b];
        let sw = [b, s.w as i32 - b * 2, b];
        let sy = [0, b, s.h as i32 - b];
        let sh = [b, s.h as i32 - b * 2, b];
        for j in 0..3 {
            for i in 0..3 {
                if ws[i] <= 0 || hs[j] <= 0 {
                    continue;
                }
                let t = Sp { x: s.x + sx[i] as i16, y: s.y + sy[j] as i16, w: sw[i] as i16, h: sh[j] as i16 };
                self.f.ui.push(quad(t, xs[i], ys[j]).size(ws[i], hs[j]));
            }
        }
    }
    // ---- skin ----
    pub fn panel(&mut self, a: R) {
        self.under(r(a.x + 4, a.y + 5, a.w - 4, a.h - 2), r(a.x, a.y + 9, a.w, a.h - 18), 0x600c0a08);
        let s = self.sprite("panel", &[], || {
            let mut im = Img::new(48, 48);
            let br = ramp(0xa48c62);
            cut_rect(&mut im, 0, 0, 48, 48, 9, rgb(0x1d1a18));
            cut_rect(&mut im, 1, 1, 46, 46, 9, br[2]);
            cut_rect(&mut im, 2, 2, 44, 44, 9, rgb(0x1d1a18));
            cut_rect(&mut im, 3, 3, 42, 42, 9, rgb(0x4a433c));
            cut_rect(&mut im, 4, 4, 40, 40, 9, rgb(0x342f2b));
            // light catches the upper left of the metal
            for i in 10..38 {
                im.set(i, 1, br[4]);
                im.set(1, i, br[3]);
                im.set(46, i, br[1]);
                im.set(i, 46, br[1])
            }
            for i in 0..9 {
                im.set(1 + i, 10 - i, br[4])
            }
            // scrollwork: a curl growing inward from each corner, with a bead of glass
            for (fx, fy) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut p = |x: i32, y: i32, c: u32| im.set(if fx { 47 - x } else { x }, if fy { 47 - y } else { y }, c);
                for (x, y) in [
                    (5, 14),
                    (6, 15),
                    (7, 15),
                    (8, 14),
                    (8, 13),
                    (7, 12),
                    (14, 5),
                    (15, 6),
                    (15, 7),
                    (14, 8),
                    (13, 8),
                    (12, 7),
                    (9, 11),
                    (10, 10),
                    (11, 9),
                    (5, 16),
                    (16, 5),
                    (5, 17),
                    (17, 5),
                    (5, 18),
                    (18, 5),
                ] {
                    p(x, y, br[2])
                }
                for (x, y, c) in [
                    (3, 3, 0x120f28u32),
                    (4, 3, 0x1d1a18),
                    (3, 4, 0x1d1a18),
                    (5, 3, 0x1d1a18),
                    (3, 5, 0x1d1a18),
                    (4, 5, 0x1d1a18),
                    (5, 4, 0x1d1a18),
                    (4, 4, 0xffc860),
                ] {
                    p(x, y, rgb(c))
                }
            }
            im
        });
        self.nine(s, a, 20);
    }
    /// Panel with its title on a lit glass plate, hung from chains.
    pub fn window(&mut self, a: R, title: &str) {
        self.panel(a);
        let w = (font::text_w(title) + 36).max(70);
        let x = a.x + (a.w - w) / 2;
        let s = self.sprite("plate", &[], || {
            let mut im = Img::new(48, 21);
            let br = ramp(0xa48c62);
            cut_rect(&mut im, 0, 2, 48, 17, 8, rgb(0x1d1a18));
            cut_rect(&mut im, 1, 3, 46, 15, 7, br[2]);
            cut_rect(&mut im, 2, 4, 44, 13, 6, rgb(0x4a3a2c));
            for j in 0..11 {
                let e = (5 - j).max(j - 5).max(0);
                for i in 3 + e..45 - e {
                    let k = 1.0 - ((j as f32 - 5.0) / 6.0).abs();
                    im.set(i, 5 + j, mix(rgb(0xc8b083), rgb(0xe6d6b0), k))
                }
            }
            for i in 9..39 {
                im.set(i, 3, br[4]);
                im.set(i, 17, br[1])
            }
            for x in [7, 40] {
                im.rect(x, 0, 1, 4, br[3]);
                im.rect(x - 1, 1, 3, 1, br[1])
            }
            im
        });
        self.fill(r(x + 6, a.y - 13, w - 12, 23), 0x10ffe8c0);
        self.nine_h(s, r(x, a.y - 10, w, 21), 14);
        self.text_mid(a.x + a.w / 2, a.y - 4, title, DUSK);
    }
    fn nine_h(&mut self, s: Sp, a: R, b: i32) {
        for (sx, sw, x, w) in [(0, b, a.x, b), (b, s.w as i32 - b * 2, a.x + b, a.w - b * 2), (s.w as i32 - b, b, a.x2() - b, b)]
        {
            self.f.ui.push(quad(Sp { x: s.x + sx as i16, y: s.y, w: sw as i16, h: s.h }, x, a.y).size(w, a.h));
        }
    }
    /// A sunken box, for lists and slots.
    pub fn well(&mut self, a: R) {
        let s = self.sprite("well", &[], || {
            let mut im = Img::new(16, 16);
            cut_rect(&mut im, 0, 0, 16, 16, 3, rgb(0x5f564b));
            cut_rect(&mut im, 1, 1, 14, 14, 3, rgb(0x24201e));
            cut_rect(&mut im, 2, 2, 12, 12, 2, rgb(0x282421));
            for i in 4..12 {
                im.set(i, 15, rgb(0x6a6156))
            }
            im
        });
        self.nine(s, a, 5);
    }
    /// A dark plate with a brass edge, for words on top of the world.
    pub fn dark(&mut self, a: R) {
        let s = self.sprite("dark", &[], || {
            let mut im = Img::new(16, 16);
            cut_rect(&mut im, 0, 0, 16, 16, 3, 0xe81d1a18);
            cut_rect(&mut im, 1, 1, 14, 14, 3, 0xe02e2a27);
            for i in 4..12 {
                im.set(i, 1, 0xf06f665a)
            }
            im.set(1, 7, 0xffa48c62);
            im.set(1, 8, 0xffa48c62);
            im
        });
        self.nine(s, a, 5);
    }
    /// The gabled shape behind a tab.
    pub fn tab_bg(&mut self, a: R, on: bool, hot: bool) {
        let s = self.sprite("tabbg", &[on as u32, hot as u32, a.h as u32], || {
            let mut im = Img::new(a.w, a.h);
            let br = ramp(if on || hot { 0xc4a874 } else { 0x6e604a });
            // a little gabled lantern
            for (k, c) in [(0, rgb(0x1d1a18)), (1, br[2]), (2, rgb(0x1d1a18))] {
                for j in k..a.h {
                    let e = (8 - (j - k) * 2).max(k);
                    im.rect(e.max(k), j, a.w - e.max(k) * 2, 1, c)
                }
            }
            for j in 3..a.h {
                let e = (8 - (j - 3) * 2).max(3);
                im.rect(
                    e,
                    j,
                    a.w - e * 2,
                    1,
                    if on {
                        mix(rgb(0xe6d6b0), rgb(0xbfa678), j as f32 / a.h as f32)
                    } else if hot {
                        rgb(0x6c5f4b)
                    } else {
                        rgb(0x3d3731)
                    },
                )
            }
            im
        });
        self.put(s, a.x, a.y);
    }
    /// Lozenge of glass; `hot` lights it.
    fn cap(&mut self, a: R, hot: bool, on: bool) {
        let s = self.sprite("cap", &[hot as u32, on as u32], || {
            let mut im = Img::new(20, 20);
            let br = ramp(if hot || on { 0xc4a874 } else { 0x786850 });
            cut_rect(&mut im, 0, 0, 20, 20, 5, rgb(0x1d1a18));
            cut_rect(&mut im, 1, 1, 18, 18, 5, br[2]);
            for i in 6..14 {
                im.set(i, 1, br[4]);
                im.set(i, 18, br[1])
            }
            let (a, b) = if hot {
                (0xecdfc0, 0xcdb68c)
            } else if on {
                (0x657868, 0x4a5a4e)
            } else {
                (0x554c43, 0x3b352f)
            };
            for j in 0..16 {
                let e = (4 - j).max(j - 11).max(0);
                im.rect(2 + e, 2 + j, 16 - e * 2, 1, mix(rgb(a), rgb(b), j as f32 / 15.0))
            }
            im
        });
        self.nine(s, a, 6);
    }
    /// A small moth of light keeps beside whatever is chosen when no pointer is in use.
    pub fn hand(&mut self, a: R) {
        if self.focus.mouse {
            return;
        }
        let f = (self.t * 4.0) as i32 % 2;
        let s = self.sprite("moth", &[f as u32], || {
            if f == 0 {
                Img::text(
                    &[
                        ".#.......#.",
                        "#o#.b.b.#o#",
                        "#ow#.b.#wo#",
                        "#oww#b#wwo#",
                        ".#owwbwwo#.",
                        "..#owbwo#..",
                        ".#oo#b#oo#.",
                        ".#o#.b.#o#.",
                        "..#.....#..",
                    ],
                    &[('#', 0x7a4a28), ('w', 0xfff8d8), ('o', 0xffc860), ('b', 0x4a3a2c)],
                )
            } else {
                Img::text(
                    &[
                        "...........",
                        "..#.b.b.#..",
                        "..##.b.##..",
                        "..#w#b#w#..",
                        "..#owbwo#..",
                        "..#owbwo#..",
                        "...#obo#...",
                        "...#.b.#...",
                        "...........",
                    ],
                    &[('#', 0x7a4a28), ('w', 0xfff8d8), ('o', 0xffc860), ('b', 0x4a3a2c)],
                )
            }
        });
        let (x, y) = (a.x - 12, a.y + a.h / 2 - 5 + (self.t * 2.0) as i32 % 2);
        let g = self.sprite("mglow", &[], || {
            let mut im = Img::new(21, 21);
            for y in 0..21 {
                for x in 0..21 {
                    let d = (((x - 10) * (x - 10) + (y - 10) * (y - 10)) as f32).sqrt() / 10.5;
                    if d < 1.0 {
                        im.set(x, y, ((((1.0 - d) * 6.0).ceil() / 6.0 * 70.0) as u32 * 0x1000000) | 0xffc860)
                    }
                }
            }
            im
        });
        self.put(g, x - 5, y - 6);
        self.put(s, x, y);
    }
    // ---- widgets ----
    pub fn area(&mut self, id: u64, a: R) -> Resp {
        self.focus.now.push((id, a));
        let hot = self.focus.cur == Some(id);
        let over = self.focus.mouse && self.ptr.is_some_and(|p| a.has(p));
        let click = over && self.inp.left_pressed || hot && self.inp.hit(Act::Interact);
        let alt = over && self.inp.right_pressed || hot && self.inp.hit(Act::Alt);
        if click {
            self.focus.cur = Some(id)
        }
        Resp { hot: hot || over, click, alt }
    }
    /// A row that is one stop on the way up or down, and whose value goes left and right.
    /// Returns whether it's chosen, and -1 or 1 when it is turned.
    pub fn dial(&mut self, name: &str, a: R) -> (bool, i32) {
        let id = key(name, &[]);
        self.focus.now.push((id, a));
        self.focus.dials.1.push(id);
        let keys = self.focus.cur == Some(id) && !self.focus.mouse;
        if !keys {
            return (false, 0);
        }
        self.lit(a);
        self.hand(a);
        let d = if self.inp.hit(Act::Interact) { 1 } else { self.focus.push };
        if d != 0 {
            self.sfx.push("ui_ok")
        }
        (true, d)
    }
    /// Part of a dial, for the pointer alone: whether it's over it, and whether it was clicked.
    pub fn spot(&mut self, name: &str, a: R) -> (bool, bool) {
        self.focus.spots.push((key(name, &[]), a));
        let over = self.focus.mouse && self.ptr.is_some_and(|p| a.has(p));
        let click = over && self.inp.left_pressed;
        if click {
            self.sfx.push("ui_ok")
        }
        (over, click)
    }
    /// A button that is part of a dial.
    pub fn knob(&mut self, name: &str, a: R, label: &str, on: bool) -> bool {
        let (over, click) = self.spot(name, a);
        self.cap(a, over, on);
        self.text_mid(a.x + a.w / 2, a.y + (a.h - 9) / 2, label, if over { DUSK } else { INK });
        click
    }
    pub fn button(&mut self, name: &str, a: R, label: &str) -> bool {
        self.button_on(name, a, label, false, true)
    }
    /// A button that can be lit, as one of several, or switched off.
    pub fn button_on(&mut self, name: &str, a: R, label: &str, on: bool, enabled: bool) -> bool {
        let q = self.area(key(name, &[]), a);
        self.cap(a, q.hot, on);
        self.text_mid(
            a.x + a.w / 2,
            a.y + (a.h - 9) / 2,
            label,
            if !enabled {
                if q.hot {
                    0xffa07848
                } else {
                    FAINT
                }
            } else if q.hot {
                DUSK
            } else {
                INK
            },
        );
        if q.hot {
            self.hand(a)
        }
        if q.click {
            self.sfx.push(if enabled { "ui_ok" } else { "deny" })
        }
        q.click && enabled
    }
    /// Lamplight falling across a row.
    pub fn lit(&mut self, a: R) {
        let s = self.sprite("litrow", &[], || {
            let mut im = Img::new(64, 4);
            for x in 0..64 {
                for y in 0..4 {
                    im.set(x, y, (((1.0 - x as f32 / 72.0) * 70.0) as u32) << 24 | 0xd8c090)
                }
            }
            im
        });
        self.f.ui.push(quad(s, a.x, a.y).size(a.w, a.h));
        self.fill(r(a.x, a.y, 2, a.h), 0xffd8bc84);
        self.fill(r(a.x + 2, a.y, a.w - 2, 1), 0x60d8c8a4);
        self.fill(r(a.x + 2, a.y2() - 1, a.w - 2, 1), 0x60d8c8a4);
    }
    /// One line in a list.
    pub fn row(&mut self, id: u64, a: R) -> Resp {
        let q = self.area(id, a);
        if q.hot {
            self.lit(a);
            self.hand(a)
        }
        if q.click {
            self.sfx.push("ui_ok")
        }
        q
    }
    /// Lines to read rather than choose from: up, down and the wheel move them. Returns the first in view.
    pub fn reel(&mut self, name: &str, a: R, rows: usize, vis: usize) -> usize {
        let id = key(name, &[]);
        let max = rows.saturating_sub(vis) as i32;
        let by = self.focus.step + self.inp.scroll.round() as i32;
        let s = (self.focus.scroll.get(&id).unwrap_or(&0) + by).clamp(0, max);
        self.focus.scroll.insert(id, s);
        self.reel_bar(a, rows, vis, s, max);
        s as usize
    }
    fn reel_bar(&mut self, a: R, rows: usize, vis: usize, s: i32, max: i32) {
        if max > 0 {
            let h = (a.h * vis as i32 / rows as i32).max(10);
            let y = a.y + (a.h - h) * s / max;
            self.fill(r(a.x2() - 4, a.y, 3, a.h), 0xff24201e);
            self.fill(r(a.x2() - 4, y, 3, h), BRASS);
        }
    }
    /// Scrolling list bookkeeping: returns the first visible row. Focus drags the view along.
    pub fn list(&mut self, name: &str, a: R, rows: usize, vis: usize) -> usize {
        let id = key(name, &[]);
        let max = rows.saturating_sub(vis) as i32;
        let mut s = *self.focus.scroll.get(&id).unwrap_or(&0);
        if self.ptr.is_none_or(|p| a.has(p)) || !self.focus.mouse {
            s += self.inp.scroll.round() as i32
        }
        if !self.focus.mouse {
            if let Some(c) = self.focus.cur {
                for i in 0..rows {
                    if key(name, &[i as u32]) == c {
                        s = s.clamp(i as i32 - vis as i32 + 1, i as i32)
                    }
                }
            }
        }
        s = s.clamp(0, max);
        self.focus.scroll.insert(id, s);
        self.reel_bar(a, rows, vis, s, max);
        // rows just outside stay reachable by pad
        if !self.focus.mouse {
            let rh = a.h / vis.max(1) as i32;
            if s > 0 {
                self.focus.now.push((key(name, &[s as u32 - 1]), r(a.x, a.y - rh, a.w - 8, rh)))
            }
            if (s as usize + vis) < rows {
                self.focus.now.push((key(name, &[(s as usize + vis) as u32]), r(a.x, a.y2(), a.w - 8, rh)))
            }
        }
        s as usize
    }
    pub fn icon(&mut self, id: ItemId, x: i32, y: i32) {
        let s = self.sprite("item", &[id.0 as u32], || art::items::icon(id));
        self.put(s, x, y)
    }
    /// Something not found yet: its outline, filled in.
    pub fn shade(&mut self, id: ItemId, x: i32, y: i32) {
        let s = self.sprite("shade", &[id.0 as u32], || {
            let mut im = art::items::icon(id);
            for p in im.px.iter_mut().filter(|p| **p >> 24 > 0) {
                *p = rgb(0x221e1b)
            }
            im
        });
        self.put(s, x, y)
    }
    pub fn tool_icon(&mut self, id: &str, tier: u8, x: i32, y: i32) {
        let k = it(id).0 as u32;
        let s = self.sprite("tool", &[k, tier as u32], || art::items::tool(id, tier));
        self.put(s, x, y)
    }
    /// The star in the corner for quality.
    pub fn star(&mut self, q: u8, x: i32, y: i32) {
        if q == 0 {
            return;
        }
        let s = self.sprite("star", &[q as u32], || {
            let c = [0, 0xd0d8e8, 0xffc830, 0xb880f8][q.min(3) as usize];
            Img::text(
                &["...#...", "..#w#..", "###w###", "#wwwww#", ".#www#.", ".#w#w#.", ".#...#."],
                &[('#', 0x4a3040), ('w', c)],
            )
        });
        self.put(s, x, y);
    }
    /// An item with its count and quality.
    pub fn stack(&mut self, w: &World, s: &Stack, x: i32, y: i32) {
        if s.id.def().cat == Cat::Tool {
            self.tool_icon(s.id.key(), w.p.tier(s.id.key()), x, y);
            if s.id.key() == "can" {
                // how much is left in it
                let (n, of) = (w.p.water as i32, w.can_holds() as i32);
                let (long, low) = ((n * 14 + of - 1) / of, n * 4 <= of);
                self.fill(r(x, y + 13, 16, 4), if n == 0 { 0xffb84838 } else { 0xff1d1a18 });
                self.fill(r(x + 1, y + 14, 14, 2), 0xff3a4a54);
                self.fill(r(x + 1, y + 14, long, 2), if low { 0xffe0a040 } else { 0xff68b4e0 });
                self.fill(r(x + 1, y + 14, long, 1), if low { 0xfff4cc78 } else { 0xffa8dcf4 })
            }
        } else {
            self.icon(s.id, x, y)
        }
        if let Some(o) = s.of {
            let sp = self.sprite("item", &[o.0 as u32], || art::items::icon(o));
            self.f.ui.push(quad(sp, x + 8, y + 1).size(8, 8))
        }
        self.star(s.q, x - 1, y + 10);
        if s.n > 1 {
            let t = s.n.to_string();
            let tw = font::text_w(&t);
            self.text_out(x + 17 - tw, y + 9, &t, CREAM)
        }
    }
    /// An empty slot.
    pub fn slot_bg(&mut self, x: i32, y: i32, on: bool, hot: bool) {
        let s = self.sprite("slot", &[on as u32, hot as u32], || {
            let mut im = Img::new(20, 20);
            cut_rect(
                &mut im,
                0,
                0,
                20,
                20,
                3,
                rgb(if on {
                    0xe4cc98
                } else if hot {
                    0xb89c6c
                } else {
                    0x5f564b
                }),
            );
            cut_rect(&mut im, 1, 1, 18, 18, 3, rgb(if on || hot { 0x302a26 } else { 0x24201e }));
            for y in 2..18 {
                for x in 2..18 {
                    if !im.on(x, y) || !(4..=15).contains(&x) && !(4..=15).contains(&y) && (x.min(19 - x) + y.min(19 - y)) < 6 {
                        continue;
                    }
                    let d = (((x as f32 - 9.5).powi(2) + (y as f32 - 9.5).powi(2)).sqrt() / 11.0).min(1.0);
                    let c = if on {
                        mix(rgb(0xcdb486), rgb(0x7d6c50), d)
                    } else if hot {
                        mix(rgb(0x857660), rgb(0x544b40), d)
                    } else {
                        mix(rgb(0x4b443c), rgb(0x37322c), d)
                    };
                    im.set(x, y, c)
                }
            }
            // a glint across the glass
            for k in 0..5 {
                im.over(4 + k, 8 - k, if on { 0x60ffffff } else { 0x30ffffff })
            }
            im
        });
        self.put(s, x, y);
    }
    /// Count a slot into the block it belongs to, so that a tip about it can keep clear of its neighbours.
    pub fn in_grid(&mut self, a: R, hot: bool) {
        match self.grids.last_mut() {
            Some(g) if a.y >= g.y && a.y <= g.y2() + 6 && a.x <= g.x2() + 6 => {
                let (x, y) = (g.x.min(a.x), g.y.min(a.y));
                *g = r(x, y, g.x2().max(a.x2()) - x, g.y2().max(a.y2()) - y)
            }
            _ => self.grids.push(a),
        }
        if hot {
            self.tip_grid = Some(self.grids.len() - 1)
        }
    }
    /// Inventory slot widget, 20x20.
    pub fn slot(&mut self, w: &World, id: u64, x: i32, y: i32, s: Option<&Stack>, on: bool, dim: bool) -> Resp {
        let a = r(x, y, 20, 20);
        let q = self.area(id, a);
        self.slot_bg(x, y, on, q.hot);
        self.in_grid(a, q.hot);
        if let Some(s) = s {
            self.stack(w, s, x + 2, y + 2);
            if q.hot {
                self.tip = Some(describe(s, w))
            }
        }
        if dim {
            self.fill(r(x + 2, y + 2, 16, 16), 0xa0302b27)
        }
        if q.hot {
            self.hand(a)
        }
        q
    }
    /// A glass tube between brass caps, with a bright wick where the level stands.
    pub fn bar(&mut self, a: R, k: f32, c: u32) {
        self.fill(r(a.x + 1, a.y, a.w - 2, a.h), 0xff1d1a18);
        self.fill(r(a.x, a.y + 1, 2, a.h - 2), BRASS);
        self.fill(r(a.x2() - 2, a.y + 1, 2, a.h - 2), BRASS);
        let b = r(a.x + 2, a.y + 1, a.w - 4, a.h - 2);
        self.fill(b, 0xff3a342f);
        let w = (b.w as f32 * k.clamp(0.0, 1.0)).round() as i32;
        let c = c | 0xff00_0000;
        self.fill(r(b.x, b.y, w, b.h), c);
        self.fill(r(b.x, b.y + b.h - b.h / 3, w, b.h / 3), 0x38180838);
        self.fill(r(b.x, b.y, w, 1), 0x80ffffff);
        if w > 1 && w < b.w {
            self.fill(r(b.x + w - 1, b.y, 1, b.h), 0xfffff4c8)
        }
    }
    /// So many hearts out of so many.
    pub fn hearts(&mut self, x: i32, y: i32, n: u32, max: u32) {
        for i in 0..max {
            let on = i < n;
            let s = self.sprite("hrt", &[on as u32], || {
                Img::text(
                    &[".##.##.", "#ww#ww#", "#wwwww#", "#wwwww#", ".#www#.", "..#w#..", "...#..."],
                    &[('#', if on { 0x8a2048 } else { 0x5f564b }), ('w', if on { 0xff6880 } else { 0x3b352f })],
                )
            });
            self.put(s, x + i as i32 * 8, y)
        }
    }
    /// The little coin beside a price.
    pub fn coin(&mut self, x: i32, y: i32) {
        let s = self.sprite("coin", &[], || {
            Img::text(
                &["..ooo..", ".ohhgo.", "ohgggdo", "ohgdgdo", "ohgggdo", ".ogddo.", "..ooo.."],
                &[('o', 0x7a5420), ('h', 0xfff0a8), ('g', 0xf0c048), ('d', 0xc08828)],
            )
        });
        self.put(s, x, y)
    }
    pub fn gold(&mut self, x: i32, y: i32, g: i64, c: u32) {
        let e = self.text(x, y, &commas(g), c);
        self.coin(e + 2, y + 1)
    }
    pub fn gold_r(&mut self, x: i32, y: i32, g: i64, c: u32) {
        self.text_r(x - 10, y, &commas(g), c);
        self.coin(x - 8, y + 1)
    }
    /// `[A] Label` prompts along the bottom of a window.
    pub fn prompts(&mut self, x: i32, y: i32, v: &[(Act, &str)]) {
        let mut x = x;
        for (a, t) in v {
            x = self.prompt(x, y, *a, t) + 8
        }
    }
    pub fn prompt(&mut self, x: i32, y: i32, a: Act, t: &str) -> i32 {
        let k = self.button_for(a);
        let e = self.button_icon(x, y - 2, k);
        self.text(e + 3, y, t, SOFT)
    }
    /// The button that does this in a menu. With a keyboard it is a key or a mouse button, whichever is in use, never one of
    /// each.
    fn button_for(&self, a: Act) -> &'static str {
        match (self.inp.device, self.focus.mouse, a) {
            (Device::Keys, true, Act::Interact) => "lmb",
            (Device::Keys, false, Act::Alt) => "X",
            (Device::Touchpad, true, Act::Interact) => "tap",
            (Device::Touchpad, false, Act::Interact) => "E",
            (Device::Touchpad, false, Act::Alt) => "X",
            _ => self.inp.icon(a),
        }
    }
    /// A button's picture with its top at `y`. Returns where it ends.
    pub fn button_icon(&mut self, x: i32, y: i32, name: &str) -> i32 {
        if name.is_empty() {
            return x;
        }
        let s = self.sprite("btn", &[key(name, &[]) as u32], || art::keys::icon(name));
        self.put(s, x, y);
        x + s.w as i32
    }
    /// Draws the tip last of all, where it stays on the screen.
    pub fn draw_tip(&mut self) {
        let Some((t, body)) = self.tip.take() else { return };
        let lines = if body.is_empty() { vec![] } else { font::wrap(&body, 150) };
        let w = lines.iter().map(|l| font::raw_w(l)).max().unwrap_or(0).max(font::text_w(&t)) + 16;
        let h = lines.len() as i32 * font::LINE + if body.is_empty() { 20 } else { 28 };
        let anchor = if self.focus.mouse {
            self.ptr.map(|p| (p.0 + 10, p.1 + 8))
        } else {
            self.focus.cur.and_then(|c| self.focus.now.iter().find(|w| w.0 == c)).map(|w| (w.1.x2() + 4, w.1.y + 4))
        };
        let Some((mut x, mut y)) = anchor else { return };
        // going from slot to slot without a pointer, the ones around must stay in sight
        if let (false, Some(g)) = (self.focus.mouse, self.tip_grid.map(|i| self.grids[i])) {
            // low down there are button hints on the left
            x = if g.y2() * 5 > self.h() * 3 { (g.x2() - w).max(4) } else { (x - 24).min(g.x2() - w).max(g.x) };
            y = if g.y2() + 4 + h <= self.h() - 4 { g.y2() + 4 } else { g.y - 4 - h }
        }
        let x = if x + w > self.w() - 4 { (x - w - 26).max(4) } else { x };
        let y = y.min(self.h() - h - 4).max(4);
        self.panel_small(r(x, y, w, h));
        self.text(x + 8, y + 6, &t, INK);
        let mut yy = y + 19;
        for l in lines {
            self.raw(x + 8, yy, &l, SOFT);
            yy += font::LINE
        }
    }
    /// A small raised panel.
    pub fn panel_small(&mut self, a: R) {
        self.under(r(a.x + 2, a.y + 2, a.w, a.h), r(a.x, a.y + 4, a.w, a.h - 8), 0x600c0a08);
        let s = self.sprite("psm", &[], || {
            let mut im = Img::new(20, 20);
            let br = ramp(0xa48c62);
            cut_rect(&mut im, 0, 0, 20, 20, 4, rgb(0x1d1a18));
            cut_rect(&mut im, 1, 1, 18, 18, 4, br[2]);
            cut_rect(&mut im, 2, 2, 16, 16, 4, rgb(0x1d1a18));
            cut_rect(&mut im, 3, 3, 14, 14, 3, rgb(0x352f2b));
            for i in 5..15 {
                im.set(i, 1, br[4]);
                im.set(i, 18, br[1])
            }
            im
        });
        self.nine(s, a, 6);
    }
}

/// Detail to paint portraits at: the screen's own, or an even fraction of it on very large ones.
pub fn density(scale: i32) -> i32 {
    match scale {
        ..=4 => scale.max(1),
        s => (2..=4).rev().find(|d| s % d == 0).unwrap_or(4),
    }
}
/// A number with commas between the thousands.
pub fn commas(g: i64) -> String {
    let s = g.abs().to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',')
        }
        o.push(c)
    }
    if g < 0 {
        format!("-{o}")
    } else {
        o
    }
}

/// Tooltip text for an item.
pub fn describe(s: &Stack, w: &World) -> (String, String) {
    let d = s.id.def();
    let name = sim::farm::label(s, &w.p);
    // descriptions carry what makes a thing particular; only plain numbers are added here
    let mut b = d.desc.clone();
    if d.cat == Cat::Tool && w.p.tier(s.id.key()) > 0 {
        b = b.replace(" once upgraded", "")
    }
    if s.id.key() == "can" {
        b += &format!("\nWater for {} tiles of {}", w.p.water, w.can_holds())
    }
    if let Some(k) = sim::loot::arm(s.id.key()) {
        let pace = match k.dur {
            d if d < 0.25 => "very quick",
            d if d < 0.35 => "quick",
            d if d < 0.6 => "steady",
            _ => "slow",
        };
        let crit = (w.blade_crit(k) * 100.0).round() as i32;
        b += &format!("\n{} damage, {pace}, {crit}% telling blows", w.blade_damage(s.id.key()));
        for l in [k.knack.about(), k.style.charged()] {
            if !l.is_empty() {
                b += "\n";
                b += l
            }
        }
    }
    if let Some(k) = sim::wear::wear(s.id.key()) {
        b += &format!("\nBlows do {}% less harm", k.guard);
        if !k.trick.about().is_empty() {
            b += "\n";
            b += k.trick.about()
        }
    }
    let e = s.energy();
    if e != 0 && !matches!(s.id.key(), "starlight_jelly" | "stamina_fruit") {
        b += &format!("\n{e:+} stamina")
    }
    let p = s.price() as i64;
    if p > 0 && d.cat != Cat::Tool {
        b += &if s.n > 1 {
            format!("\nSells for {}g each, {}g in all", commas(p), commas(p * s.n as i64))
        } else {
            format!("\nSells for {}g", commas(p))
        }
    }
    (name, b.trim().to_string())
}
