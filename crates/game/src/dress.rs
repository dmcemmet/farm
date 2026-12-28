//! Choosing how you look: the creator on the title screen, and the wardrobe at home.
use crate::ui::*;
use crate::*;
use art::font;
use sim::world::avatar::*;

/// What the page remembers between frames.
#[derive(Default)]
pub struct Dressing {
    pub page: usize,
    /// Turned by hand; it turns by itself until then.
    pub turn: Option<usize>,
    pub seed: u32,
    /// The wardrobe has been opened at the clothes.
    pub open: bool,
}

pub const W: i32 = 398;
pub const H: i32 = 214;
/// Rows of choices start this far down a page.
const TOP: i32 = 24;
const ROW: i32 = 18;

const NAMES: &[&str] =
    &["Robin", "Wren", "Alder", "Marlow", "Juno", "Tamsin", "Cass", "Ida", "Bo", "Odessa", "Fern", "Rafi", "Nico", "Sunny"];
const FARMS: &[&str] =
    &["Wickfield", "Mossgate", "Thistledown", "Candlewick", "Bramble", "Larkrise", "Honeycomb", "Oxbow", "Hollow", "Firefly"];

/// The names being typed on the first page: name, farm, which has the cursor, and whether it is still untouched.
pub struct Naming<'a> {
    pub words: [&'a mut String; 2],
    pub field: &'a mut usize,
    pub dirty: &'a mut bool,
}

/// Everything but the buttons along the bottom, inside `b`. `she` is asked for only where it can't be told.
pub fn pages(cx: &mut Cx, b: R, d: &mut Dressing, av: &mut Avatar, she: &mut bool, names: Option<Naming>) {
    let l = av.look();
    // the portrait, and the same person on foot
    hud::bust(cx, &l, "", b.x + 5, b.y + 2);
    let k = key(&format!("{l:?}"), &[]);
    let way = d.turn.unwrap_or((cx.t * 0.7) as usize) % 4;
    let dir = [Dir::Down, Dir::Right, Dir::Up, Dir::Left][way];
    let f = (cx.t * 6.0) as u8 % 4;
    let s = cx.sprite("cc", &[k as u32, dir as u32, f as u32], || art::chars::sprite(&l, dir, art::chars::Pose::Walk(f)));
    cx.well(r(b.x + 28, b.y + 102, 50, 52));
    cx.put(s, b.x + 37, b.y + 104);
    for (n, x, by) in [("<", b.x + 2, 3), (">", b.x + 82, 1)] {
        if cx.button(&format!("turn{n}"), r(x, b.y + 120, 22, 16), n) {
            d.turn = Some((way + by) % 4)
        }
    }
    if cx.button("rnd", r(b.x, b.y + 158, 106, 16), "Surprise me") {
        d.seed = d.seed.wrapping_add(1).wrapping_mul(0x9e37_79b1) ^ (cx.t * 1000.0) as u32;
        let mut n = 0;
        *av = Avatar::chance(|m| {
            n += 1;
            art::canvas::hash(d.seed as i32, n, 5) as usize % m
        })
    }

    let x = b.x + 116;
    let w = b.x2() - x;
    // up and down go from row to row, left and right change the row
    let (_, turn) = cx.dial("pages", r(x - 4, b.y - 1, w + 4, 19));
    let turn = turn + cx.inp.hit(Act::TabNext) as i32 - cx.inp.hit(Act::TabPrev) as i32;
    d.page = (d.page as i32 + turn).rem_euclid(PAGES.len() as i32) as usize;
    for (i, p) in PAGES.iter().enumerate() {
        let tw = (w - 8) / 3;
        if cx.knob(&format!("pg{i}"), r(x + i as i32 * (tw + 4), b.y, tw, 17), p, d.page == i) {
            d.page = i
        }
    }
    let mut y = b.y + TOP;
    if d.page == 0 {
        if let Some(n) = names {
            typing(cx, x, y, w, n);
            y += ROW * 2
        }
    }
    let vx = x + 74;
    let vw = b.x2() - vx;
    for c in CHOICES.iter().filter(|c| c.page == d.page) {
        let (_, turn) = cx.dial(c.name, r(x - 4, y - 1, w + 4, ROW));
        cx.text(x, y + 4, c.name, INK);
        let v = (c.at)(av);
        let n = c.range.len() as i32;
        // in the order they are shown: lists grow at the end, but skin reads best from light to dark
        let mut order: Vec<u8> = (0..n as u8).collect();
        if let (Range::Colours(cols), "Skin") = (&c.range, c.name) {
            order.sort_by_key(|i| std::cmp::Reverse(cols[*i as usize] >> 8 & 255))
        }
        let mut step = |by: i32| {
            let at = order.iter().position(|i| i == v).map_or(if by > 0 { -1 } else { 0 }, |k| k as i32);
            *v = order[(at + by).rem_euclid(n) as usize]
        };
        if turn != 0 {
            step(turn)
        }
        match &c.range {
            // few enough to show side by side
            Range::Names(names) if n == 3 => {
                let bw = (vw - 8) / 3;
                for (i, a) in names.iter().enumerate() {
                    let b = r(vx + i as i32 * (bw + 4), y, bw, 16);
                    if cx.knob(&format!("{}{i}", c.name), b, a.0, *v as usize == i) {
                        *v = i as u8
                    }
                }
            }
            Range::Names(names) => {
                if cx.knob(&format!("{}<", c.name), r(vx, y, 24, 16), "<", false) {
                    step(-1)
                }
                if cx.knob(&format!("{}>", c.name), r(b.x2() - 24, y, 24, 16), ">", false) {
                    step(1)
                }
                cx.text_mid(vx + vw / 2, y + 4, names[*v as usize % names.len()].0, SOFT);
            }
            Range::Colours(cols) => {
                let sw = (vw / n).min(17);
                for (at, i) in order.iter().enumerate() {
                    let a = r(vx + at as i32 * sw, y + 1, sw - 2, 14);
                    let (over, click) = cx.spot(&format!("{}{i}", c.name), a);
                    let on = v == i;
                    cx.fill(a, if on || over { art::canvas::rgb(0xf4e4bc) } else { 0xff14110f });
                    cx.fill(a.inset(if on { 2 } else { 1 }), art::canvas::rgb(cols[*i as usize]));
                    if click {
                        *v = *i
                    }
                }
            }
        }
        y += ROW
    }
    if d.page == 0
        && av.she().is_none()
        && sim::lang::now() == sim::lang::Lang::Polish
        && cx.button("she", r(vx, y, vw, 16), if *she { "a farmer (she)" } else { "a farmer (he)" })
    {
        *she ^= true
    }
}

fn typing(cx: &mut Cx, x: i32, y: i32, w: i32, n: Naming) {
    for (i, t) in n.words.into_iter().enumerate() {
        let f = r(x + 74, y + i as i32 * ROW, w - 74 - 50, 16);
        cx.text(x, f.y + 4, ["Name", "Farm"][i], INK);
        let q = cx.area(key("fld", &[i as u32]), f);
        cx.well(f);
        if q.hot {
            cx.frame(f, 0xffe09030)
        }
        // walking onto a name is enough to type it
        if q.click || q.hot && !cx.focus.mouse && *n.field != i {
            *n.field = i;
            *n.dirty = true
        }
        if *n.field == i {
            if *n.dirty && !cx.inp.text.is_empty() {
                t.clear()
            }
            for c in cx.inp.text.chars() {
                if t.chars().count() < 12 && (font::GLYPHS.contains_key(&c) || c == ' ') {
                    t.push(c);
                    *n.dirty = false
                }
            }
            for _ in 0..cx.inp.backspace {
                t.pop();
                *n.dirty = false
            }
        }
        let e = cx.raw(f.x + 5, f.y + 4, t, INK);
        if *n.field == i && (cx.t * 2.0) as i32 % 2 == 0 {
            cx.fill(r(e, f.y + 3, 1, 9), INK)
        }
        if cx.button(&format!("rn{i}"), r(f.x2() + 4, f.y, 46, 16), "Dice") {
            let v = [NAMES, FARMS][i];
            let k = v.iter().position(|n| *n == t.as_str()).map_or(0, |k| k + 1) % v.len();
            *t = v[k].into();
        }
    }
}
