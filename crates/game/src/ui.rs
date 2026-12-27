//! Drawing context and a small immediate-mode widget kit. Every widget works with a pointer
//! and with directional focus; the same code path serves mouse, trackpad, keyboard and pad.
use crate::input::*;
use art::canvas::*;
use art::draw::*;
use art::font;
use sim::*;

#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct R { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
pub fn r(x: i32, y: i32, w: i32, h: i32) -> R { R { x, y, w, h } }
impl R {
    pub fn has(&self, p: (i32, i32)) -> bool { p.0 >= self.x && p.1 >= self.y && p.0 < self.x + self.w && p.1 < self.y + self.h }
    pub fn inset(&self, n: i32) -> R { r(self.x + n, self.y + n, self.w - n * 2, self.h - n * 2) }
    pub fn mid(&self) -> (i32, i32) { (self.x + self.w / 2, self.y + self.h / 2) }
    pub fn x2(&self) -> i32 { self.x + self.w }
    pub fn y2(&self) -> i32 { self.y + self.h }
}

pub const INK: u32 = 0xff4a2c34;
pub const SOFT: u32 = 0xff8a6450;
pub const FAINT: u32 = 0xffb8946c;
pub const CREAM: u32 = 0xfffff4dc;
pub const RED: u32 = 0xffc03c40;
pub const GREEN: u32 = 0xff3c8048;
pub const BLUE: u32 = 0xff3c64a0;
pub const GOLD: u32 = 0xffa86c10;

/// What happened to a widget this frame.
#[derive(Copy, Clone, Debug, Default)]
pub struct Resp { pub hot: bool, pub click: bool, pub alt: bool }

#[derive(Default)]
pub struct Focus {
    pub cur: Option<u64>,
    prev: Vec<(u64, R)>,
    now: Vec<(u64, R)>,
    /// True while the pointer is what chooses the focus.
    pub mouse: bool,
    pub scroll: std::collections::HashMap<u64, i32>,
    repeat: f32,
    last_dir: (i32, i32),
}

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
    pub tip: Option<(String, String)>,
}

impl Focus {
    pub fn reset(&mut self) { self.cur = None; self.prev.clear(); self.now.clear() }
    /// Resolve directional navigation against last frame's widgets.
    pub fn begin(&mut self, inp: &Input, ptr: Option<(i32, i32)>, sfx: &mut Vec<&'static str>) {
        self.prev = std::mem::take(&mut self.now);
        if inp.pointer_moved || inp.left_pressed || inp.right_pressed { self.mouse = true }
        let v = inp.dir();
        let d = if v.0.abs() > 0.5 && v.0.abs() >= v.1.abs() { (v.0.signum() as i32, 0) } else if v.1.abs() > 0.5 { (0, v.1.signum() as i32) } else { (0, 0) };
        let mut step = false;
        if d != self.last_dir { step = d != (0, 0); self.repeat = 0.32 } else if d != (0, 0) { self.repeat -= inp.dt; if self.repeat <= 0.0 { step = true; self.repeat = 0.09 } }
        self.last_dir = d;
        if step || inp.hit(Act::Interact) && !self.mouse { self.mouse = false }
        if self.mouse {
            if let Some(p) = ptr { self.cur = self.prev.iter().rev().find(|w| w.1.has(p)).map(|w| w.0) }
            return;
        }
        let here = self.cur.and_then(|c| self.prev.iter().find(|w| w.0 == c)).copied();
        let Some((id, a)) = here else { self.cur = self.prev.first().map(|w| w.0); return };
        if !step { return }
        let (ax, ay) = a.mid();
        let best = self.prev.iter().filter(|w| w.0 != id).filter_map(|w| {
            let (bx, by) = w.1.mid();
            let (dx, dy) = (bx - ax, by - ay);
            let (along, across, gap) = if d.0 != 0 { (dx * d.0, dy.abs(), (w.1.y - a.y2()).max(a.y - w.1.y2()).max(0)) } else { (dy * d.1, dx.abs(), (w.1.x - a.x2()).max(a.x - w.1.x2()).max(0)) };
            if along <= 0 { return None }
            if d.0 != 0 && gap > along { return None }
            Some((along + across / 3 + gap * 4, w.0))
        }).min_by_key(|b| b.0);
        if let Some((_, w)) = best { self.cur = Some(w); sfx.push("ui_move") }
    }
}

impl<'a> Cx<'a> {
    pub fn w(&self) -> i32 { self.f.w }
    pub fn h(&self) -> i32 { self.f.h }
    // ---- primitives ----
    pub fn sprite(&mut self, tag: &str, n: &[u32], f: impl FnOnce() -> Img) -> Sp { self.atlas.get(key(tag, n), f) }
    pub fn put(&mut self, s: Sp, x: i32, y: i32) { self.f.ui.push(quad(s, x, y)) }
    pub fn fill(&mut self, a: R, c: u32) { let w = self.atlas.white; self.f.ui.push(quad(w, a.x, a.y).size(a.w, a.h).flat(if c >> 24 == 0 { c | 0xff00_0000 } else { c })) }
    pub fn frame(&mut self, a: R, c: u32) { self.fill(r(a.x, a.y, a.w, 1), c); self.fill(r(a.x, a.y2() - 1, a.w, 1), c); self.fill(r(a.x, a.y + 1, 1, a.h - 2), c); self.fill(r(a.x2() - 1, a.y + 1, 1, a.h - 2), c) }
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        let mut x = x;
        for ch in s.chars() {
            if ch != ' ' {
                let ch = font::norm(ch);
                if let Some(g) = font::GLYPHS.get(&ch) { let sp = self.atlas.get(key("g", &[ch as u32]), || g.clone()); self.f.ui.push(quad(sp, x, y).flat(c)) }
            }
            x += font::char_w(ch);
        }
        x
    }
    pub fn text_mid(&mut self, x: i32, y: i32, s: &str, c: u32) { self.text(x - font::text_w(s) / 2, y, s, c); }
    pub fn text_r(&mut self, x: i32, y: i32, s: &str, c: u32) { self.text(x - font::text_w(s), y, s, c); }
    /// Text with a dark outline, for use straight on top of the world.
    pub fn text_out(&mut self, x: i32, y: i32, s: &str, c: u32) { for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)] { self.text(x + dx, y + dy, s, 0xff24182c); } self.text(x, y, s, c); }
    pub fn text_fit(&mut self, x: i32, y: i32, w: i32, s: &str, c: u32) {
        if font::text_w(s) <= w { self.text(x, y, s, c); return }
        let mut t = String::new();
        for ch in s.chars() { if font::text_w(&t) + font::char_w(ch) + 6 > w { break } t.push(ch) }
        self.text(x, y, &format!("{}..", t.trim_end()), c);
    }
    pub fn para(&mut self, x: i32, y: i32, w: i32, s: &str, c: u32) -> i32 { let mut y = y; for l in font::wrap(s, w) { self.text(x, y, &l, c); y += font::LINE } y }
    fn nine(&mut self, s: Sp, a: R, b: i32) {
        let (xs, ws) = ([a.x, a.x + b, a.x2() - b], [b, a.w - b * 2, b]);
        let (ys, hs) = ([a.y, a.y + b, a.y2() - b], [b, a.h - b * 2, b]);
        let sx = [0, b, s.w as i32 - b]; let sw = [b, s.w as i32 - b * 2, b];
        let sy = [0, b, s.h as i32 - b]; let sh = [b, s.h as i32 - b * 2, b];
        for j in 0..3 { for i in 0..3 {
            if ws[i] <= 0 || hs[j] <= 0 { continue }
            let t = Sp { x: s.x + sx[i] as i16, y: s.y + sy[j] as i16, w: sw[i] as i16, h: sh[j] as i16 };
            self.f.ui.push(quad(t, xs[i], ys[j]).size(ws[i], hs[j]));
        } }
    }
    // ---- skin ----
    pub fn panel(&mut self, a: R) {
        self.fill(r(a.x + 3, a.y + 4, a.w, a.h), 0x50140c20);
        let s = self.sprite("panel", &[], || {
            let mut im = Img::new(28, 28);
            let wood = ramp(0xa8683c);
            im.rect(1, 0, 26, 28, wood[0]); im.rect(0, 1, 28, 26, wood[0]);
            im.rect(1, 1, 26, 26, wood[2]); im.rect(1, 1, 26, 1, wood[4]); im.rect(1, 1, 1, 26, wood[3]); im.rect(1, 26, 26, 1, wood[1]); im.rect(26, 1, 1, 26, wood[1]);
            im.rect(4, 4, 20, 20, wood[0]); im.rect(5, 5, 18, 18, rgb(0xfbe9c4)); im.rect(5, 5, 18, 1, rgb(0xe0c090)); im.rect(5, 5, 1, 18, rgb(0xe8cca0)); im.rect(5, 22, 18, 1, rgb(0xfff8e4));
            // brass corners
            for (cx, cy) in [(0, 0), (22, 0), (0, 22), (22, 22)] { im.rect(cx, cy, 6, 6, rgb(0x6a3c20)); im.rect(cx + 1, cy + 1, 4, 4, rgb(0xe8b048)); im.rect(cx + 1, cy + 1, 4, 1, rgb(0xffe8a0)); im.set(cx + 2, cy + 3, rgb(0x9a6420)); im.set(cx + 3, cy + 3, rgb(0xb87c28)) }
            for (x, y) in [(0, 0), (27, 0), (0, 27), (27, 27)] { im.set(x, y, 0) }
            im
        });
        self.nine(s, a, 7);
    }
    /// Panel with a ribbon title.
    pub fn window(&mut self, a: R, title: &str) {
        self.panel(a);
        let w = font::text_w(title) + 30;
        let x = a.x + (a.w - w) / 2;
        let s = self.sprite("ribbon", &[], || {
            let mut im = Img::new(36, 19);
            let c = ramp(0xb8443c); let d = ramp(0x8a2c34);
            im.poly(&[(0.0, 5.0), (12.0, 5.0), (12.0, 19.0), (0.0, 19.0), (4.0, 12.0)], d[2]); im.poly(&[(24.0, 5.0), (36.0, 5.0), (32.0, 12.0), (36.0, 19.0), (24.0, 19.0)], d[1]);
            im.rect(6, 1, 24, 15, c[2]); im.rect(6, 1, 24, 1, c[4]); im.rect(6, 3, 24, 1, rgb(0xf0c060)); im.rect(6, 13, 24, 1, rgb(0xf0c060)); im.rect(6, 15, 24, 1, c[1]);
            im.outline(); im
        });
        self.nine_h(s, r(x, a.y - 9, w, 19), 12);
        self.text_mid(a.x + a.w / 2, a.y - 5, title, CREAM);
    }
    fn nine_h(&mut self, s: Sp, a: R, b: i32) {
        for (sx, sw, x, w) in [(0, b, a.x, b), (b, s.w as i32 - b * 2, a.x + b, a.w - b * 2), (s.w as i32 - b, b, a.x2() - b, b)] {
            self.f.ui.push(quad(Sp { x: s.x + sx as i16, y: s.y, w: sw as i16, h: s.h }, x, a.y).size(w, a.h));
        }
    }
    pub fn well(&mut self, a: R) {
        let s = self.sprite("well", &[], || { let mut im = Img::new(12, 12); im.rect(0, 0, 12, 12, rgb(0xb8895c)); im.rect(1, 1, 10, 10, rgb(0xf0d4a4)); im.rect(1, 1, 10, 1, rgb(0xd4ac7c)); im.rect(1, 1, 1, 10, rgb(0xdcb888)); for p in [(0, 0), (11, 0), (0, 11), (11, 11)] { im.set(p.0, p.1, 0) } im });
        self.nine(s, a, 3);
    }
    pub fn dark(&mut self, a: R) {
        let s = self.sprite("dark", &[], || { let mut im = Img::new(12, 12); im.rect(0, 0, 12, 12, 0xe0241828); im.rect(1, 1, 10, 10, 0xd03a2a40); im.rect(1, 1, 10, 1, 0xd05a4664); for p in [(0, 0), (11, 0), (0, 11), (11, 11)] { im.set(p.0, p.1, 0) } im });
        self.nine(s, a, 3);
    }
    fn cap(&mut self, a: R, hot: bool, on: bool) {
        let s = self.sprite("cap", &[hot as u32, on as u32], || {
            let mut im = Img::new(14, 14);
            let c = ramp(if on { 0xe8b048 } else if hot { 0xf8d890 } else { 0xe4bc84 });
            im.rect(0, 0, 14, 14, rgb(0x6a3c2c)); im.rect(1, 1, 12, 12, c[2]); im.rect(1, 1, 12, 1, c[4]); im.rect(1, 11, 12, 2, c[1]);
            for p in [(0, 0), (13, 0), (0, 13), (13, 13)] { im.set(p.0, p.1, 0) }
            im
        });
        self.nine(s, a, 4);
    }
    /// Pointing hand, bobbing gently beside the focused widget when no pointer is in use.
    fn hand(&mut self, a: R) {
        if self.focus.mouse { return }
        let s = self.sprite("hand", &[], || Img::text(&["..####.........", ".#wwww######...", "#wwwwwwwwwww#..", "#wwwwwwwwwww#..", "#wwwww######...", "#wwwwww#.......", "#wwwww##.......", ".#wwww#........", "..####........."], &[('#', 0x3a2030), ('w', 0xfff4e0)]));
        let bob = (self.t * 3.0) as i32 % 2;
        self.put(s, a.x - 12 + bob, a.y + a.h / 2 - 4);
    }
    // ---- widgets ----
    pub fn area(&mut self, id: u64, a: R) -> Resp {
        self.focus.now.push((id, a));
        let hot = self.focus.cur == Some(id);
        let over = self.focus.mouse && self.ptr.is_some_and(|p| a.has(p));
        let click = over && self.inp.left_pressed || hot && !self.focus.mouse && self.inp.hit(Act::Interact);
        let alt = over && self.inp.right_pressed || hot && self.inp.hit(Act::Alt);
        if click { self.focus.cur = Some(id) }
        Resp { hot: hot || over, click, alt }
    }
    pub fn button(&mut self, name: &str, a: R, label: &str) -> bool { self.button_on(name, a, label, false, true) }
    pub fn button_on(&mut self, name: &str, a: R, label: &str, on: bool, enabled: bool) -> bool {
        let q = self.area(key(name, &[]), a);
        self.cap(a, q.hot, on);
        self.text_mid(a.x + a.w / 2, a.y + (a.h - 9) / 2, label, if enabled { INK } else { FAINT });
        if q.hot { self.hand(a) }
        if q.click { self.sfx.push(if enabled { "ui_ok" } else { "deny" }) }
        q.click && enabled
    }
    /// One line in a list.
    pub fn row(&mut self, id: u64, a: R) -> Resp {
        let q = self.area(id, a);
        if q.hot { self.fill(a, 0x60f0a840); self.frame(a, 0xffc07830); self.hand(a) }
        if q.click { self.sfx.push("ui_ok") }
        q
    }
    /// Scrolling list bookkeeping: returns the first visible row. Focus drags the view along.
    pub fn list(&mut self, name: &str, a: R, rows: usize, vis: usize) -> usize {
        let id = key(name, &[]);
        let max = rows.saturating_sub(vis) as i32;
        let mut s = *self.focus.scroll.get(&id).unwrap_or(&0);
        if self.ptr.is_none_or(|p| a.has(p)) || !self.focus.mouse { s += self.inp.scroll.round() as i32 }
        if !self.focus.mouse {
            if let Some(c) = self.focus.cur { for i in 0..rows { if key(name, &[i as u32]) == c { s = s.clamp(i as i32 - vis as i32 + 1, i as i32) } } }
        }
        s = s.clamp(0, max);
        self.focus.scroll.insert(id, s);
        if max > 0 {
            let h = (a.h * vis as i32 / rows as i32).max(10);
            let y = a.y + (a.h - h) * s / max;
            self.fill(r(a.x2() - 4, a.y, 3, a.h), 0xffd8b484);
            self.fill(r(a.x2() - 4, y, 3, h), 0xffa06c44);
        }
        // rows just outside stay reachable by pad
        if !self.focus.mouse {
            let rh = a.h / vis.max(1) as i32;
            if s > 0 { self.focus.now.push((key(name, &[s as u32 - 1]), r(a.x, a.y - rh, a.w - 8, rh))) }
            if (s as usize + vis) < rows { self.focus.now.push((key(name, &[(s as usize + vis) as u32]), r(a.x, a.y2(), a.w - 8, rh))) }
        }
        s as usize
    }
    pub fn icon(&mut self, id: ItemId, x: i32, y: i32) { let s = self.sprite("item", &[id.0 as u32], || art::items::icon(id)); self.put(s, x, y) }
    pub fn tool_icon(&mut self, id: &str, tier: u8, x: i32, y: i32) { let k = it(id).0 as u32; let s = self.sprite("tool", &[k, tier as u32], || art::items::tool(id, tier)); self.put(s, x, y) }
    pub fn star(&mut self, q: u8, x: i32, y: i32) {
        if q == 0 { return }
        let s = self.sprite("star", &[q as u32], || { let c = [0, 0xd0d8e8, 0xffc830, 0xb880f8][q.min(3) as usize]; Img::text(&["...#...", "..#w#..", "###w###", "#wwwww#", ".#www#.", ".#w#w#.", ".#...#."], &[('#', 0x4a3040), ('w', c)]) });
        self.put(s, x, y);
    }
    /// An item with its count and quality.
    pub fn stack(&mut self, w: &World, s: &Stack, x: i32, y: i32) {
        if s.id.def().cat == Cat::Tool { self.tool_icon(s.id.key(), w.p.tier(s.id.key()), x, y) } else { self.icon(s.id, x, y) }
        if let Some(o) = s.of { let sp = self.sprite("item", &[o.0 as u32], || art::items::icon(o)); self.f.ui.push(quad(sp, x + 8, y + 1).size(8, 8)) }
        self.star(s.q, x - 1, y + 10);
        if s.n > 1 { let t = s.n.to_string(); let tw = font::text_w(&t); self.text_out(x + 17 - tw, y + 9, &t, CREAM) }
    }
    pub fn slot_bg(&mut self, x: i32, y: i32, on: bool, hot: bool) {
        let s = self.sprite("slot", &[on as u32, hot as u32], || { let mut im = Img::new(20, 20); im.rect(0, 0, 20, 20, rgb(if on { 0xc83c34 } else if hot { 0xe89830 } else { 0x9a6c48 })); im.rect(1, 1, 18, 18, rgb(if on || hot { 0xfff0c8 } else { 0xe8c898 })); im.rect(2, 2, 16, 16, rgb(if hot || on { 0xf8dcac } else { 0xdcb684 })); im.rect(2, 2, 16, 1, rgb(0xc49a6c)); im.rect(2, 2, 1, 16, rgb(0xcca476)); for p in [(0, 0), (19, 0), (0, 19), (19, 19)] { im.set(p.0, p.1, 0) } im });
        self.put(s, x, y);
    }
    /// Inventory slot widget, 20x20.
    pub fn slot(&mut self, w: &World, id: u64, x: i32, y: i32, s: Option<&Stack>, on: bool, dim: bool) -> Resp {
        let a = r(x, y, 20, 20);
        let q = self.area(id, a);
        self.slot_bg(x, y, on, q.hot);
        if let Some(s) = s { self.stack(w, s, x + 2, y + 2); if q.hot { self.tip = Some(describe(s, w)) } }
        if dim { self.fill(r(x + 1, y + 1, 18, 18), 0x90dcb684) }
        if q.hot { self.hand(a) }
        q
    }
    pub fn bar(&mut self, a: R, k: f32, c: u32) {
        self.fill(a, 0xff4a2c34);
        let b = a.inset(1);
        self.fill(b, 0xff7a5a50);
        let w = (b.w as f32 * k.clamp(0.0, 1.0)).round() as i32;
        self.fill(r(b.x, b.y, w, b.h), c | 0xff00_0000);
        self.fill(r(b.x, b.y, w, 1), 0x70ffffff);
    }
    pub fn hearts(&mut self, x: i32, y: i32, n: u32, max: u32) {
        for i in 0..max { let on = i < n; let s = self.sprite("hrt", &[on as u32], || Img::text(&[".##.##.", "#ww#ww#", "#wwwww#", "#wwwww#", ".#www#.", "..#w#..", "...#..."], &[('#', if on { 0x8a2038 } else { 0xb8946c }), ('w', if on { 0xf05068 } else { 0xe8cca0 })])); self.put(s, x + i as i32 * 8, y) }
    }
    pub fn coin(&mut self, x: i32, y: i32) { let s = self.sprite("coin", &[], || Img::text(&["..###..", ".#www#.", "#wwoww#", "#wowow#", "#wwoww#", ".#www#.", "..###.."], &[('#', 0x8a5010), ('w', 0xffd048), ('o', 0xd89020)])); self.put(s, x, y) }
    pub fn gold(&mut self, x: i32, y: i32, g: i64, c: u32) { let e = self.text(x, y, &commas(g), c); self.coin(e + 2, y + 1) }
    pub fn gold_r(&mut self, x: i32, y: i32, g: i64, c: u32) { self.text_r(x - 10, y, &commas(g), c); self.coin(x - 8, y + 1) }
    /// `[A] Label` prompts along the bottom of a window.
    pub fn prompts(&mut self, x: i32, y: i32, v: &[(Act, &str)]) {
        let mut x = x;
        for (a, t) in v { x = self.prompt(x, y, *a, t) + 8 }
    }
    pub fn prompt(&mut self, x: i32, y: i32, a: Act, t: &str) -> i32 {
        let k = self.inp.device.prompt(a);
        let w = font::text_w(k) + 6;
        self.fill(r(x + 1, y - 2, w - 2, 12), 0xff3a2434); self.fill(r(x, y - 1, w, 10), 0xff3a2434); self.fill(r(x + 1, y - 1, w - 2, 9), 0xfff4e4c8);
        self.text(x + 3, y - 1, k, INK);
        self.text(x + w + 3, y, t, SOFT)
    }
    pub fn draw_tip(&mut self) {
        let Some((t, body)) = self.tip.take() else { return };
        let lines = font::wrap(&body, 150);
        let w = lines.iter().map(|l| font::text_w(l)).max().unwrap_or(0).max(font::text_w(&t)) + 16;
        let h = lines.len() as i32 * font::LINE + if body.is_empty() { 17 } else { 28 };
        let anchor = if self.focus.mouse { self.ptr.map(|p| (p.0 + 10, p.1 + 8)) } else { self.focus.cur.and_then(|c| self.focus.now.iter().find(|w| w.0 == c)).map(|w| (w.1.x2() + 4, w.1.y + 4)) };
        let Some((x, y)) = anchor else { return };
        let x = if x + w > self.w() - 4 { (x - w - 26).max(4) } else { x };
        let y = y.min(self.h() - h - 4).max(4);
        self.panel_small(r(x, y, w, h));
        self.text(x + 8, y + 6, &t, INK);
        let mut yy = y + 19;
        for l in lines { self.text(x + 8, yy, &l, SOFT); yy += font::LINE }
    }
    pub fn panel_small(&mut self, a: R) {
        self.fill(r(a.x + 2, a.y + 2, a.w, a.h), 0x50140c20);
        let s = self.sprite("psm", &[], || { let mut im = Img::new(16, 16); let w = ramp(0xa8683c); im.rect(0, 0, 16, 16, w[0]); im.rect(1, 1, 14, 14, w[2]); im.rect(1, 1, 14, 1, w[4]); im.rect(3, 3, 10, 10, w[0]); im.rect(4, 4, 8, 8, rgb(0xfbe9c4)); for p in [(0, 0), (15, 0), (0, 15), (15, 15)] { im.set(p.0, p.1, 0) } im });
        self.nine(s, a, 5);
    }
}

pub fn commas(g: i64) -> String {
    let s = g.abs().to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push(',') } o.push(c) }
    if g < 0 { format!("-{o}") } else { o }
}

/// Tooltip text for an item.
pub fn describe(s: &Stack, w: &World) -> (String, String) {
    let d = s.id.def();
    let name = if d.cat == Cat::Tool { sim::farm::tool_name(s.id.key(), w.p.tier(s.id.key())) } else { s.name() };
    let mut b = d.desc.clone();
    if d.cat == Cat::Seed {
        if let Some(c) = sim::data::crop_by_seed(s.id) {
            let c = &DATA.crops[c];
            let ss: Vec<_> = (0..4).filter(|i| c.seasons[*i]).map(|i| sim::data::SEASONS[i]).collect();
            b += &format!("\n{}. {} days{}", ss.join(", "), c.days(), if c.regrow > 0 { format!(", then every {}", c.regrow) } else { String::new() });
        }
    }
    if s.energy() > 0 { b += &format!("\n+{} stamina", s.energy()) } else if s.energy() < 0 { b += "\nNot good to eat" }
    if s.price() > 0 && d.cat != Cat::Tool { b += &format!("\nSells for {}g", commas(s.price() as i64)); if s.n > 1 { b += &format!(" ({}g)", commas(s.price() as i64 * s.n as i64)) } }
    (name, b.trim().to_string())
}
