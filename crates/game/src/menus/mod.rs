//! Every in-game screen. Each is a plain function over the widget context and the world.
use crate::chart;
use crate::input::*;
use crate::settings::*;
use crate::ui::*;
use art::canvas::*;
use art::draw::*;
use art::font;
use sim::data::*;
use sim::town::*;
use sim::*;
use std::f32::consts::FRAC_PI_4;

mod bag;
mod craft;
mod days;
mod map;
mod people;
mod progress;
mod system;
mod trade;
mod village;
use bag::*;
use craft::*;
use days::*;
use map::*;
use people::*;
use progress::*;
pub use system::{controls, system, updates};

use trade::*;
use village::*;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Tab {
    Items,
    Craft,
    Skills,
    People,
    Journal,
    Finds,
    Map,
    System,
}

pub const TABS: [(Tab, &str); 8] = [
    (Tab::Items, "Bag"),
    (Tab::Craft, "Crafting"),
    (Tab::Skills, "Skills"),
    (Tab::People, "Neighbours"),
    (Tab::Journal, "Journal"),
    (Tab::Finds, "Collection"),
    (Tab::Map, "Map"),
    (Tab::System, "Settings"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    Bag(Tab),
    Of(Ui),
    Note(String),
    Pick(Pick),
    Controls,
    Updates,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Dance,
    Potluck,
    Gifts,
}

/// Menu-local memory that outlives a frame.
#[derive(Default)]
pub struct Mem {
    pub hand: Option<Stack>,
    pub sel: usize,
    pub sub: usize,
    pub qty: u32,
    pub area: usize,
    pub dressing: crate::dress::Dressing,
}

pub enum Out {
    Stay,
    Close,
    Go(Menu),
    Title,
    Quit,
    Save,
    Restart,
}

fn mid(cx: &Cx, w: i32, h: i32) -> R {
    let w = w.min(cx.w() - 14);
    let h = h.min(cx.h() - 26);
    r((cx.w() - w) / 2, (cx.h() - h) / 2 + 5, w, h)
}

pub fn run(cx: &mut Cx, w: &mut World, m: &Menu, mem: &mut Mem, st: &mut Settings, up: &mut crate::Updates) -> Out {
    let back = cx.inp.hit(Act::Back) || matches!(m, Menu::Bag(_)) && cx.inp.hit(Act::Menu);
    let o = match m {
        Menu::Bag(t) => bag(cx, w, *t, mem, st, up),
        Menu::Note(s) => note(cx, s),
        Menu::Controls => {
            let a = mid(cx, 404, 218);
            if controls(cx, a, &mut mem.sub) {
                return Out::Go(Menu::Bag(Tab::System));
            }
            Out::Stay
        }
        Menu::Updates => {
            let a = mid(cx, 380, 206);
            match updates(cx, a, up, true) {
                Out::Close => return Out::Go(Menu::Bag(Tab::System)),
                o => o,
            }
        }
        Menu::Pick(p) => pick(cx, w, p),
        Menu::Of(u) => match u {
            Ui::Shop(s) => shop(cx, w, s, mem),
            Ui::Chest(m, x, y) => chest(cx, w, (*m, *x, *y)),
            Ui::Cook => recipes(cx, w, true, mem, None),
            Ui::Board => board(cx, w, mem),
            Ui::Works(s) => works(cx, w, s),
            Ui::Ship => ship(cx, w),
            Ui::Museum => museum(cx, w),
            Ui::Perks => perks(cx, w, mem),
            Ui::Shrine => shrine(cx, w),
            Ui::Lift => lift(cx, w),
            Ui::Sleep => sleep(cx, w),
            Ui::Festival => festival(cx, w),
            Ui::Wardrobe => wardrobe(cx, w, mem, st),
            Ui::Smith => smith(cx, w),
            Ui::Build => build(cx, w),
            Ui::Ranch => ranch(cx, w),
            Ui::DaySummary => summary(cx, w),
        },
    };
    if back && matches!(o, Out::Stay) {
        if let Some(h) = mem.hand.take() {
            w.p.give(h);
        }
        return Out::Close;
    }
    if !matches!(o, Out::Stay) {
        if let Some(h) = mem.hand.take() {
            w.p.give(h);
        }
    }
    o
}

/// A change of clothes, or of anything else about you.
fn wardrobe(cx: &mut Cx, w: &mut World, mem: &mut Mem, st: &mut Settings) -> Out {
    use crate::dress::*;
    let a = mid(cx, W, H);
    cx.window(a, "Wardrobe");
    let b = a.inset(11);
    if !mem.dressing.open {
        mem.dressing = Dressing { page: 2, open: true, ..Default::default() }
    }
    let she = st.she;
    pages(cx, b, &mut mem.dressing, &mut w.p.avatar, &mut st.she, None);
    if cx.button("done", r(b.x, b.y2() - 17, 106, 18), "Done") {
        return Out::Close;
    }
    if st.she != she {
        return Out::Save;
    }
    Out::Stay
}

fn close_x(cx: &mut Cx, a: R) -> bool {
    let b = r(a.x2() - 14, a.y - 6, 16, 16);
    if !cx.focus.mouse {
        return false;
    }
    let hot = cx.ptr.is_some_and(|p| b.has(p));
    cx.button_on("close", b, "", hot, true) || {
        cx.text(b.x + 5, b.y + 3, "x", INK);
        false
    }
}

/// What the player has to spend, in the lower right corner.
fn purse(cx: &mut Cx, w: &World, b: R) {
    cx.gold_r(b.x2() - 4, b.y2() - 9, w.p.gold, INK);
}
/// The last line of a screen: what the buttons do, and a cross in the corner of its frame `a` for the mouse.
fn foot(cx: &mut Cx, a: R, b: R, keys: &[(Act, &str)]) -> Out {
    cx.prompts(b.x + 4, b.y2() - 9, keys);
    if close_x(cx, a) {
        Out::Close
    } else {
        Out::Stay
    }
}

fn bag(cx: &mut Cx, w: &mut World, tab: Tab, mem: &mut Mem, st: &mut Settings, up: &crate::Updates) -> Out {
    let a = mid(cx, 404, 218);
    let ti = TABS.iter().position(|t| t.0 == tab).unwrap();
    let mut go = None;
    if cx.inp.hit(Act::TabNext) {
        go = Some((ti + 1) % 8)
    }
    if cx.inp.hit(Act::TabPrev) {
        go = Some((ti + 7) % 8)
    }
    // tabs along the top edge
    for i in 0..8 {
        let on = i == ti;
        let b = r(a.x + 14 + i as i32 * 26, a.y - 16 - on as i32 * 2, 24, 22);
        let hot = cx.focus.mouse && cx.ptr.is_some_and(|p| b.has(p));
        cx.tab_bg(b, on, hot);
        let s = cx.sprite("tab", &[i as u32], || tab_icon(i));
        cx.put(s, b.x + 4, b.y + 2);
        if hot {
            cx.tip = Some((TABS[i].1.into(), String::new()));
            if cx.inp.left_pressed {
                go = Some(i)
            }
        }
    }
    cx.panel(a);
    if cx.inp.device.pad() {
        let k = (cx.inp.device.icon(Act::TabPrev), cx.inp.device.icon(Act::TabNext));
        cx.button_icon(a.x - 8, a.y - 14, k.0);
        cx.button_icon(a.x + 226, a.y - 14, k.1);
    }
    cx.text_out(a.x2() - 8 - font::text_w(TABS[ti].1), a.y - 11, TABS[ti].1, CREAM);
    let b = a.inset(10);
    let out = match tab {
        Tab::Items => items(cx, w, b, mem),
        Tab::Craft => recipes(cx, w, false, mem, Some(b)),
        Tab::Skills => skills(cx, w, b),
        Tab::People => people(cx, w, b, mem),
        Tab::Journal => journal(cx, w, b),
        Tab::Finds => finds(cx, w, b, mem),
        Tab::Map => map(cx, w, b, mem),
        Tab::System => system(cx, b, st, up, true),
    };
    if let Some(i) = go {
        cx.sfx.push("ui_move");
        cx.focus.cur = None;
        mem.sel = 0;
        mem.sub = 0;
        return Out::Go(Menu::Bag(TABS[i].0));
    }
    if close_x(cx, a) {
        return Out::Close;
    }
    out
}
