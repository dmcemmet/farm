//! Overlay while walking around: clock, meters, hotbar, toasts, fishing, dialogue.
use crate::input::*;
use crate::ui::*;
use art::canvas::*;
use art::draw::*;
use art::font;
use sim::data::*;
use sim::fishing::*;
use sim::*;
use std::f32::consts::{PI, TAU};

/// Something worth stopping for: a job that has just been finished, or something new about a neighbour.
#[derive(Clone, Debug)]
pub struct Card {
    pub head: &'static str,
    pub title: String,
    pub line: &'static str,
    pub who: Option<usize>,
    pub t: f32,
}
/// How long it stays up, in seconds.
pub const CARD: f32 = 6.0;

/// A line of news in the corner, and how long it has been there.
#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub t: f32,
}
/// Something just picked up, shown for a moment.
#[derive(Clone, Debug)]
pub struct Got {
    pub s: Stack,
    pub t: f32,
}
/// Large words across the top: a new day, or a new place.
#[derive(Clone, Debug)]
pub struct Banner {
    pub title: String,
    pub sub: String,
    pub t: f32,
}

/// Something being said.
#[derive(Clone, Debug, Default)]
pub struct Talk {
    pub who: Option<String>,
    pub mood: String,
    pub text: String,
    pub choices: Vec<String>,
    pub shown: f32,
    pub page: usize,
    pub scene: bool,
    pub chat: bool,
}

/// Lines of a speech that fit in the box at once.
pub const TALK_LINES: usize = 5;

/// A little brass-rimmed disc of enamel, shaded from `top` to `foot`.
fn medal(top: u32, foot: u32, draw: impl Fn(&mut Img)) -> Img {
    let mut m = Img::new(17, 17);
    for y in 0..17 {
        for x in 0..17 {
            m.set(x, y, mix(rgb(top), rgb(foot), ((y as f32 - 2.0) / 12.0 + (bayer(x, y) - 0.5) * 0.12).clamp(0.0, 1.0)))
        }
    }
    draw(&mut m);
    let b = ramp(0xa48c62);
    for y in 0..17 {
        for x in 0..17 {
            let (dx, dy) = (x as f32 - 8.0, y as f32 - 8.0);
            let d = (dx * dx + dy * dy).sqrt();
            if d > 8.4 {
                m.set(x, y, 0)
            } else if d > 7.4 {
                m.set(x, y, rgb(0x1d1a18))
            } else if d > 6.4 {
                m.set(x, y, b[(2.0 - (dx + dy) / 7.0).round().clamp(1.0, 4.0) as usize])
            }
        }
    }
    m
}
/// Where the sun is: 0 up by day, 1 going down, 2 gone and the moon out.
fn sky_icon(phase: u32) -> Img {
    let (top, foot) = [(0x5c9cc8, 0xb8dce0), (0xb87c68, 0xecb878), (0x202c40, 0x46566c)][phase as usize];
    medal(top, foot, |m| match phase {
        0 => {
            for (x, y) in [(8, 3), (8, 13), (3, 8), (13, 8), (4, 4), (12, 4), (4, 12), (12, 12)] {
                m.set(x, y, rgb(0xf0b840))
            }
            m.ell(8.0, 8.0, 3.5, 3.5, rgb(0xf4bc3c));
            m.rect(6, 6, 3, 2, rgb(0xffeca0))
        }
        1 => {
            m.ell(8.0, 10.0, 4.4, 4.4, mix(rgb(0xffb878), rgb(foot), 0.4));
            m.ell(8.0, 10.0, 3.6, 3.6, rgb(0xe8783c));
            m.rect(6, 7, 3, 1, rgb(0xffc478));
            m.rect(1, 11, 15, 5, rgb(0x6c5848));
            m.rect(1, 11, 15, 1, rgb(0x9c8064))
        }
        _ => {
            m.ell(8.0, 8.0, 3.4, 3.4, rgb(0xf4ecc8));
            m.ell(9.8, 7.0, 2.8, 2.8, rgb(top));
            for (a, b) in [(4, 5), (12, 10), (11, 4)] {
                m.set(a, b, rgb(0xe8e4d0))
            }
        }
    })
}
/// What the sky is doing. Nothing at all on a clear day.
fn weather_icon(w: Weather, night: bool) -> Option<Img> {
    let (top, foot) = match (w, night) {
        (Weather::Sun, _) => return None,
        (_, true) => (0x202c40, 0x46566c),
        (Weather::Wind, _) => (0x5c8ca4, 0xa8c8c8),
        (Weather::Rain, _) => (0x56687c, 0x8a9ca8),
        (Weather::Storm, _) => (0x3c4454, 0x6c7480),
        (Weather::Snow, _) => (0x8498ac, 0xc4d0d8),
        (Weather::Heat, _) => (0xd07038, 0xf4c868),
    };
    Some(medal(top, foot, |m| {
        let cloud = |m: &mut Img, x: i32, y: i32, c: u32| {
            for (dx, dy, n) in [(2, 0, 3), (1, 1, 6), (0, 2, 8), (0, 3, 9)] {
                m.rect(x + dx, y + dy, n, 1, tone(rgb(c), [1.2, 0.6, 0.0, -1.0][dy as usize]))
            }
        };
        match w {
            Weather::Sun => {}
            Weather::Rain => {
                cloud(m, 4, 4, 0xc0ccd4);
                for (x, y) in [(5, 9), (8, 10), (11, 9), (6, 12), (9, 13)] {
                    m.set(x + 1, y, rgb(0xb8e0f4));
                    m.set(x, y + 1, rgb(0x7cbce0))
                }
            }
            Weather::Storm => {
                cloud(m, 4, 4, 0x8c94a4);
                for (x, y, n) in [(8, 8, 2), (7, 9, 2), (7, 10, 3), (8, 11, 1), (7, 12, 1)] {
                    m.rect(x, y, n, 1, rgb(0xffdc68))
                }
            }
            Weather::Snow => {
                cloud(m, 4, 4, 0xe8eef2);
                for (x, y) in [(5, 9), (8, 10), (11, 9), (6, 12), (10, 12), (8, 13)] {
                    m.set(x, y, 0xffff_ffff)
                }
            }
            Weather::Heat => {
                // a big sun, and the air over the road
                m.ell(8.0, 6.0, 3.2, 3.2, rgb(0xfff0a8));
                m.ell(7.6, 5.6, 2.0, 2.0, 0xffff_ffff);
                for x in [4, 8, 12] {
                    for (y, d) in [(10, 0), (11, 1), (12, 1), (13, 0)] {
                        m.set(x + d - 1, y, rgb(0xa83c20))
                    }
                }
            }
            Weather::Wind => {
                for (x, y, n) in [(4, 5, 7), (3, 8, 9), (6, 11, 7)] {
                    m.rect(x, y, n, 1, rgb(0xf4f8f8))
                }
                m.set(11, 4, rgb(0xf4f8f8));
                m.set(12, 7, rgb(0xf4f8f8));
                m.rect(4, 11, 2, 1, rgb(0xd88840));
                m.set(5, 12, rgb(0xd88840))
            }
        }
    }))
}
/// Blossom, leaf, maple, snowflake.
fn season_icon(s: usize) -> Img {
    let (top, foot) = [(0x7cac78, 0x4c7c5c), (0xe8c468, 0xc89444), (0x7c5444, 0x503430), (0x6c94b0, 0x40607c)][s];
    let rows: [&[&str]; 4] = [
        &["...aba...", "...aaa...", ".aa.a.aa.", "abaayaaba", ".aayyyaa.", "...aya...", "..aa.aa..", ".aba.aba.", "..a...a.."],
        &[".......gg", "....ggghg", "...gghhg.", "..ggehgg.", ".ggehggd.", ".gehgggd.", ".ehgggd..", ".edddd...", "e........"],
        &["....r....", "..r.r.r..", "..rrorr..", "r.rrorr.r", "rrrorrrrr", ".rrrorrd.", "..rrodd..", "...rod...", "....b...."],
        &["...w.w...", ".w..w..w.", "..w.w.w..", "w..www..w", ".wwwwwww.", "w..www..w", "..w.w.w..", ".w..w..w.", "...w.w..."],
    ];
    medal(top, foot, |m| {
        let im = Img::text(
            rows[s],
            &[
                ('a', 0xf8c4d0),
                ('b', if s == 0 { 0xfff4f4 } else { 0xc89060 }),
                ('y', 0xf4cc58),
                ('g', 0x4c8c44),
                ('h', 0x84bc5c),
                ('e', 0xd8e89c),
                ('d', if s == 1 { 0x2f6438 } else { 0xb84c28 }),
                ('r', 0xe87c38),
                ('o', 0xf8c060),
                ('w', 0xf0f8fc),
            ],
        );
        let mut dark = im.clone();
        for p in dark.px.iter_mut() {
            if *p != 0 {
                *p = tone(rgb(foot), -1.3)
            }
        }
        m.blit(&dark, 4, 5);
        m.blit(&im, 4, 4);
    })
}

/// Everything on the screen while you play that isn't a menu: clock, energy, the things at hand, hints and news.
pub fn draw(
    cx: &mut Cx,
    w: &World,
    gots: &[Got],
    banner: Option<&Banner>,
    card: Option<&Card>,
    hint: Option<(&str, &str)>,
    spell: usize,
    idle: f32,
    up: i32,
    quiet: bool,
) -> Option<usize> {
    let (vw, vh) = (cx.w(), cx.h());
    // date, time, purse, and a round clock face
    let up = -up;
    let late = w.min >= 1440.0;
    let c = r(vw - 125, 8 + up, 90, 41);
    cx.panel_small(c);
    let s = cx.sprite("season", &[w.season() as u32], || season_icon(w.season()));
    cx.put(s, c.x + 3, c.y + 4);
    cx.text(c.x + 23, c.y + 8, &format!("{} {}", DAYS[w.weekday()], w.dom()), INK);
    cx.gold_r(c.x2() - 15, c.y + 25, w.p.gold, GOLD);
    let face = cx.sprite("clockface", &[], || {
        let mut m = Img::new(44, 44);
        let b = ramp(0xa48c62);
        for y in 0..44 {
            for x in 0..44 {
                let (dx, dy) = (x as f32 - 21.5, y as f32 - 21.5);
                let d = (dx * dx + dy * dy).sqrt();
                let lit = (-dx - dy) / 30.0;
                let c = if d < 16.8 {
                    let k = 0.25 - d / 60.0 + (bayer(x, y) - 0.5) * 0.12;
                    tone(rgb(0xe9dfc8), k)
                } else if d < 17.8 {
                    rgb(0x4a4036)
                } else if d < 20.6 {
                    b[(2.0 + lit * 1.8).round().clamp(0.0, 4.0) as usize]
                } else if d < 21.6 {
                    rgb(0x1d1a18)
                } else {
                    continue;
                };
                m.set(x, y, c);
            }
        }
        for h in 0..12 {
            let a = h as f32 * TAU / 12.0;
            let (s, c) = a.sin_cos();
            if h % 3 == 0 {
                m.thick(21.5 + s * 12.6, 21.5 - c * 12.6, 21.5 + s * 14.8, 21.5 - c * 14.8, 0.8, rgb(0x4a4036))
            } else {
                m.set((21.5 + s * 14.6).round() as i32, (21.5 - c * 14.6).round() as i32, rgb(0x7a6c5a))
            }
        }
        m
    });
    let (fx, fy) = (vw - 49, 7 + up);
    cx.put(face, fx, fy);
    // the sun, the sun going down, or the moon
    let (up_at, down_at) = w.sun();
    let hour = w.min / 60.0;
    let night = hour < up_at || hour >= down_at;
    let sky = if night { 2 } else { (hour > down_at - 2.0) as u32 };
    // hands move every ten minutes
    let tick = (w.min as i32).rem_euclid(720) / 10;
    let hands = cx.sprite("hands", &[tick as u32, late as u32], || {
        // only as big as they reach
        let mut m = Img::new(28, 28);
        let ink = rgb(if late { 0xa84838 } else { 0x35302b });
        for (turn, len, wd) in [(tick as f32 / 72.0, 7.5, 1.1), ((tick % 6) as f32 / 6.0, 12.0, 0.5)] {
            let (s, c) = (turn * TAU).sin_cos();
            m.thick(13.5 - s * 2.0, 13.5 + c * 2.0, 13.5 + s * len, 13.5 - c * len, wd, ink)
        }
        m.rect(12, 12, 3, 3, rgb(0xa48c62));
        m.set(13, 13, rgb(0xf0e0b8));
        m
    });
    cx.put(hands, fx + 8, fy + 8);
    let si = cx.sprite("sky", &[sky], || sky_icon(sky));
    cx.put(si, c.x + 3, c.y + 21);
    if w.weather != Weather::Sun {
        let wi = cx.sprite("weather", &[w.weather as u32, night as u32], || {
            weather_icon(w.weather, night).unwrap_or_else(|| Img::new(1, 1))
        });
        cx.put(wi, c.x + 58, c.y + 4)
    }
    // the job being followed, and whatever is waiting to be collected
    let mut y = c.y2() + 7;
    if !quiet && up == 0 {
        let x2 = vw - 8;
        if !w.rewards.is_empty() {
            let t = format!("Rewards: {}", w.rewards.len());
            let wd = font::text_w(&t) + 27;
            cx.dark(r(x2 - wd, y, wd, 15));
            let k = cx.inp.icon(Act::Journal);
            cx.button_icon(x2 - wd + 4, y + 1, k);
            cx.text(x2 - wd + 21, y + 3, &t, GOLD);
            y += 18
        }
        if let Some(j) = w.follow.as_ref().and_then(|id| w.job(id)).filter(|j| !j.done) {
            let now = j.parts.iter().find(|p| !p.done);
            let mut lines = font::wrap(now.map_or(&j.text, |p| &p.text), 130);
            lines.truncate(3);
            let title = sim::lang::tr(&j.title).into_owned();
            let of = now.and_then(|p| p.of).or(j.of).map(|(h, n)| format!("{h}/{n}")).unwrap_or_default();
            let wd =
                lines.iter().map(|l| font::raw_w(l)).max().unwrap_or(0).max(font::raw_w(&title) + font::text_w(&of) + 8).min(146)
                    + 12;
            cx.dark(r(x2 - wd, y, wd, lines.len() as i32 * 10 + 17));
            cx.text_fit(x2 - wd + 6, y + 4, wd - 16 - font::text_w(&of), &j.title, GOLD);
            cx.text_r(x2 - 5, y + 4, &of, CREAM);
            for (i, l) in lines.iter().enumerate() {
                cx.raw(x2 - wd + 6, y + 14 + i as i32 * 10, l, CREAM);
            }
        }
    }
    let mut pick = None;
    // everything along the bottom gives way to whoever is talking
    if !quiet {
        // meters, bottom right
        let mut y = vh - 9;
        let long = |m: f32, tag: i32| (m * if tag == 2 { 5.0 } else { 0.62 }).min(110.0) as i32;
        // all as long as the longest, so the badges stand in one column
        let mana = if w.p.spells.is_empty() { 0 } else { long(w.p.max_mana, 2) };
        let bw = long(w.p.max_stamina, 0).max(long(w.p.max_health, 1)).max(mana);
        for (v, m, col, tag) in [
            (w.p.stamina, w.p.max_stamina, 0x68c848u32, 0),
            (w.p.health, w.p.max_health, 0xf05050, 1),
            (w.p.mana, w.p.max_mana, 0x7890f0, 2),
        ] {
            if tag == 2 && w.p.spells.is_empty() {
                continue;
            }
            let low = v / m < 0.2 && (cx.t * 3.0) as i32 % 2 == 0;
            let b = r(vw - 8 - bw, y - 8, bw, 8);
            cx.bar(b, v / m, if low { 0xffffff } else { col });
            if tag == 2 {
                for i in 1..m as i32 {
                    cx.fill(r(b.x + i * bw / m as i32, b.y + 1, 1, 6), 0xff1d1a18)
                }
            }
            let t = cx.sprite("mtr", &[tag as u32], || {
                let mut im = Img::new(15, 15);
                let br = ramp(0xa48c62);
                for y in 0i32..15 {
                    for x in 0i32..15 {
                        match (x - 7).abs() + (y - 7).abs() {
                            0..=5 => im.set(x, y, rgb(0x282421)),
                            6 => im.set(x, y, if y < 7 { br[3] } else { br[2] }),
                            7 => im.set(x, y, rgb(0x1d1a18)),
                            _ => {}
                        }
                    }
                }
                let g = match tag {
                    0 => Img::text(&["...w.", "..ww.", ".ww..", "wwwww", "..ww.", ".ww..", ".w..."], &[('w', 0xb8f088)]),
                    1 => Img::text(&["ww.ww", "wwwww", "wwwww", ".www.", "..w.."], &[('w', 0xff7080)]),
                    _ => Img::text(&["..w..", ".www.", "wwwww", ".www.", "..w.."], &[('w', 0xa8b8ff)]),
                };
                im.blit(&g, 7 - g.w / 2, 7 - g.h / 2);
                im
            });
            cx.put(t, b.x - 11, b.y - 3);
            y -= 15;
        }
        // hotbar
        let hw = 12 * 21 + 5;
        let (hx, hy) = ((vw - hw) / 2, vh - 27);
        let hx = hx.min(vw - 98 - hw).max(4);
        // a brass rail with the panes hung along it
        cx.fill(r(hx + 2, hy + 21, hw - 4, 4), 0xff1d1a18);
        cx.fill(r(hx + 3, hy + 22, hw - 6, 2), BRASS);
        cx.fill(r(hx + 3, hy + 22, hw - 6, 1), 0xfff0d088);
        for e in [hx, hx + hw - 5] {
            cx.fill(r(e, hy + 19, 5, 8), 0xff1d1a18);
            cx.fill(r(e + 1, hy + 20, 3, 6), BRASS);
            cx.fill(r(e + 1, hy + 20, 3, 1), 0xffffe8a8)
        }
        for i in 0..HOTBAR {
            let (x, y) = (hx + 3 + i as i32 * 21, hy + 3 - (i == w.p.sel) as i32 * 2);
            let hot = cx.focus.mouse && cx.ptr.is_some_and(|p| r(x, y, 20, 20).has(p));
            cx.slot_bg(x, y, i == w.p.sel, hot);
            if i == w.p.sel {
                cx.fill(r(x + 6, y + 21, 8, 2), 0xffe4cc98)
            }
            if let Some(s) = &w.p.inv[i] {
                cx.stack(w, s, x + 2, y + 2);
                if hot {
                    cx.tip = Some((describe(s, w).0, String::new()))
                }
            }
            if hot && cx.inp.left_pressed {
                pick = Some(i)
            }
        }
        if let Some(s) = w.p.held() {
            let n = sim::farm::label(s, &w.p);
            if idle < 2.5 {
                cx.text_out(
                    hx + 5 + w.p.sel as i32 * 21 - (font::text_w(&n) / 2 - 8).min(w.p.sel as i32 * 21),
                    hy - 13,
                    &n,
                    CREAM,
                )
            }
        }
        // spell
        if let Some(sp) = w.p.spells.get(spell) {
            let i = sim::player::spell_info(sp);
            let k = cx.inp.icon(Act::Spell);
            let e = cx.button_icon(6, vh - 17, k);
            cx.text_out(e + 4, vh - 15, i.0, 0xffd8c8ff)
        }
        for (i, b) in w.p.buffs.iter().enumerate() {
            cx.text_out(6, vh - 28 - i as i32 * 11, &format!("+{} {} {}m", b.amount, b.kind, b.left as i32), 0xffb8f0a0)
        }
        // what a press would do
        if let Some((h, k)) = hint {
            // or what's wrong, with nothing to press
            let kw = if k.is_empty() { -3 } else { cx.sprite("btn", &[key(k, &[]) as u32], || art::keys::icon(k)).w as i32 };
            let wd = kw + font::text_w(h) + 13;
            let (x, y) = ((hx + hw / 2) - wd / 2, hy - 28);
            cx.dark(r(x, y - 1, wd, 17));
            if !k.is_empty() {
                cx.button_icon(x + 4, y + 1, k);
            }
            cx.text(x + kw + 8, y + 3, h, CREAM);
        }
    }
    // place name and mine floor
    if let Some(m) = &w.mine {
        if w.p.map == MapId::Mine {
            let place = if m.kind == sim::mine::FloorKind::Under {
                "Under the Mausoleum".to_string()
            } else if m.kind == sim::mine::FloorKind::Sluice {
                "The Undersluice".to_string()
            } else {
                format!("Floor {}  {}", m.floor, sim::mine::BIOMES[sim::mine::biome(m.floor) as usize])
            };
            cx.text_out(8, 8, &place, CREAM);
            if let Some(b) = m.mons.iter().find(|b| b.looms((w.p.x, w.p.y))) {
                let bw = 190;
                // under her feet, and not over her face
                let top = if b.k().id == "unsaid" { vh - 64 } else { 10 };
                cx.text_out((vw - font::text_w(b.k().name)) / 2, top, b.k().name, 0xfff0d8b0);
                let a = r((vw - bw) / 2, top + 12, bw, 9);
                cx.fill(r(a.x - 1, a.y - 1, a.w + 2, a.h + 2), 0xff1c1414);
                cx.bar(a, b.hp as f32 / b.max as f32, 0xc06838);
                if b.k().id == "unsaid" {
                    // where her temper goes
                    for k in 1..3 {
                        cx.fill(r(a.x + a.w * k / 3, a.y, 1, a.h), 0xff1c1414)
                    }
                }
            }
        }
    }
    // festival
    if let Some(f) = &w.fest {
        if let Some(t) = f.active {
            let d = &DATA.fests[f.def];
            let s = match d.kind.as_str() {
                "hunt" | "maze" => format!("Found {}  Left {}  {}s", f.score, f.items.len(), t.ceil()),
                "stars" => format!("Caught {}   {}s", f.score, t.ceil()),
                "derby" => format!("Landed {}   {}s", f.score, t.ceil()),
                _ => format!("{}...", d.name),
            };
            let wd = font::text_w(&s) + 20;
            cx.panel_small(r((vw - wd) / 2, 6, wd, 21));
            cx.text_mid(vw / 2, 12, &s, INK);
        }
    }
    // pickups
    for (i, g) in gots.iter().rev().take(5).enumerate() {
        let y = vh - 52 - i as i32 * 20;
        let slide = if g.t < 0.12 { ((0.12 - g.t) * 160.0) as i32 } else { 0 };
        let n = g.s.name();
        let wd = font::text_w(&n) + 40;
        cx.dark(r(6 - slide, y, wd, 19));
        cx.stack(w, &Stack { n: 1, ..g.s.clone() }, 9 - slide, y + 1);
        cx.text(28 - slide, y + 5, &n, CREAM);
        cx.text(28 - slide + font::text_w(&n) + 3, y + 5, &format!("x{}", g.s.n), 0xfff0c860);
    }
    if let Some(c) = card.filter(|_| banner.is_none()) {
        // it drops in from the top edge, and goes back the same way
        let k = (c.t * 4.0).min(1.0).min((CARD - c.t).max(0.0) * 4.0);
        let wd = font::text_w(&c.title).max(font::text_w(c.line) + 20).max(font::text_w(c.head)) + 50;
        let a = r((vw - wd) / 2, 8 - ((1.0 - k) * 60.0) as i32, wd, 48);
        cx.panel_small(a);
        match c.who {
            Some(i) => crate::menus::people::face(cx, w, i, a.x + 6, a.y + 13),
            None => cx.icon(it("heat_scroll"), a.x + 9, a.y + 15),
        }
        let x = a.x + 32;
        cx.text(x, a.y + 7, c.head, GREEN);
        cx.text(x, a.y + 18, &c.title, GOLD);
        let e = if c.who.is_none() { cx.button_icon(x, a.y + 29, cx.inp.icon(Act::Journal)) + 4 } else { x };
        cx.text(e, a.y + 31, c.line, INK);
    }
    if let Some(b) = banner {
        let k = (b.t * 5.0).min(1.0).min((3.0 - b.t).max(0.0) * 4.0);
        let hh = (34.0 * k) as i32;
        let y = vh / 4;
        cx.fill(r(0, y - hh / 2, vw, hh), 0xd0282421);
        for (d, c) in [(0, BRASS), (2, 0xff5f564b)] {
            cx.fill(r(0, y - hh / 2 + d, vw, 1), c);
            cx.fill(r(0, y + hh / 2 - d, vw, 1), c)
        }
        if k > 0.9 {
            cx.text_mid(vw / 2, y - 11, &b.title, 0xfff8d870);
            cx.text_mid(vw / 2, y + 3, &b.sub, CREAM)
        }
    }
    pick
}

/// Messages down the left-hand side.
pub fn toasts(cx: &mut Cx, w: &World, toasts: &[Toast]) {
    let vw = cx.w();
    // below the floor's number, and below the bar when something big is down there
    let mut y = match &w.mine {
        Some(m) if w.p.map == MapId::Mine => {
            if m.mons.iter().any(|b| b.looms((w.p.x, w.p.y))) {
                36
            } else {
                24
            }
        }
        _ => 8,
    };
    for t in toasts.iter().rev().take(4) {
        let lines = font::wrap(&t.text, (vw - 230).min(230));
        let wd = lines.iter().map(|l| font::raw_w(l)).max().unwrap_or(0) + 14;
        cx.dark(r(6, y, wd, lines.len() as i32 * 10 + 8));
        for (i, l) in lines.iter().enumerate() {
            cx.raw(13, y + 4 + i as i32 * 10, l, CREAM);
        }
        y += lines.len() as i32 * 10 + 10;
    }
}

/// The spring gauge: a brass half-ring with an enamel scale, lit as far as `step` of `STEPS`, round a porthole.
const STEPS: u32 = 28;
/// The dial that says how hard the rod is bent, a step at a time.
fn gauge(step: u32) -> Img {
    let (gx, gy) = (41.5f32, 40.5f32);
    let mut im = Img::new(84, 66);
    let brass = ramp(0xb08a48);
    let wood = ramp(0x5a3a26);
    let shade = |dx: f32, dy: f32, r: f32| (-(dx + dy * 1.3) / r / 1.3).clamp(-1.0, 1.0);
    for y in 0..66 {
        for x in 0..84 {
            let (dx, dy) = (x as f32 - gx, y as f32 - gy);
            let d = dx.hypot(dy);
            // 0 at the left end of the scale, 1 at the right
            let turn = (dy.atan2(dx) + PI * 1.5).rem_euclid(TAU) - PI * 0.5;
            let k = (turn + 0.32) / (PI + 0.64);
            let on = (0.0..=1.0).contains(&k);
            let l = shade(dx, dy, d.max(1.0));
            let metal = |l: f32| brass[(2.0 + l * 1.9).round().clamp(0.0, 4.0) as usize];
            let c = if d < 14.5 {
                continue; // the porthole is drawn behind
            } else if d < 17.5 {
                metal(if d < 15.5 { -l } else { l })
            } else if !on && d < 19.5 {
                metal(l - 0.4)
            } else if !on {
                continue;
            } else if d < 23.0 {
                wood[if d < 22.0 { 2 } else { 1 }]
            } else if d < 32.0 {
                let zone = if k > TAUT {
                    0xc8462f
                } else if k > 0.45 {
                    0xdba438
                } else {
                    0x7fae54
                };
                let v = ramp(zone);
                let lit = k * STEPS as f32 <= step as f32;
                let cell = (k * STEPS as f32).fract();
                if !(0.12..0.94).contains(&cell) {
                    wood[1]
                } else if lit {
                    v[if d > 30.0 {
                        4
                    } else if d > 25.0 {
                        3
                    } else {
                        2
                    }]
                } else {
                    mix(v[1], wood[1], 0.62)
                }
            } else if d < 33.0 {
                wood[1]
            } else if d < 37.0 {
                metal(if d < 34.0 { -l } else { l })
            } else {
                continue;
            };
            im.set(x, y, c)
        }
    }
    // the ends are capped with a stud
    for s in [-1.0f32, 1.0] {
        let a = 0.32f32 + 0.06;
        let (x, y) = (gx + s * a.cos() * 27.5, gy + a.sin() * 27.5);
        im.ell(x, y, 5.4, 4.0, brass[1]);
        im.ell(x - 0.4, y - 0.6, 4.4, 3.0, brass[3]);
        im.ell(x, y, 1.6, 1.3, wood[1]);
        im.set(x as i32 - 2, y as i32 - 2, brass[4])
    }
    im.outline();
    // the needle, over the outline
    let a = PI + 0.32 - (step as f32 / STEPS as f32) * (PI + 0.64);
    let (c, s) = (a.cos(), -a.sin());
    im.thick(gx + c * 20.0, gy + s * 20.0, gx + c * 33.0, gy + s * 33.0, 1.5, rgb(0x2a1c14));
    im.thick(gx + c * 20.5, gy + s * 20.5, gx + c * 32.5, gy + s * 32.5, 0.6, rgb(0xfff4d8));
    im
}

/// Playing a fish: the gauge over the angler, and which way to lean, beside the float.
pub fn fishing(cx: &mut Cx, w: &World, f: &Fishing, at: (i32, i32), float: (i32, i32)) {
    if f.phase != Phase::Reel {
        return;
    }
    let up = f.cast.1 < f.from.1 - 20.0;
    // it slides out as the hook goes in, and keeps clear of the float
    let out = 1.0 - (1.0 - (f.t * 5.0).min(1.0)).powi(2);
    let shake = if f.strain > TAUT { ((cx.t * 40.0).sin() * 1.5) as i32 } else { 0 };
    let ox = if up { at.0 + if at.0 > cx.w() / 2 { -62 } else { 62 } } else { at.0 } + shake;
    let oy = (if up { at.1 - 14 } else { at.1 - 58 } + ((1.0 - out) * 10.0) as i32).max(44);
    // what's on the other end, as far as anybody knows
    let glass = cx.sprite("porthole", &[], || {
        let mut im = Img::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                if (x as f32 - 15.5).hypot(y as f32 - 15.5) < 16.0 {
                    let k = y as f32 / 32.0;
                    im.set(x, y, mix(rgb(0x5a9cbc), rgb(0x1f4a66), k + (((x + y) & 1) as f32 - 0.5) * 0.08))
                }
            }
        }
        // light coming down through the water
        for i in 0..11 {
            im.set(9 + i / 3, 4 + i, rgb(0x8cc4d4));
            im.set(10 + i / 3, 4 + i, rgb(0x78b4c8))
        }
        im
    });
    cx.put(glass, ox - 16, oy - 16);
    let fi = &DATA.fish[f.fish];
    let known = w.collection.contains_key(fi.item.key());
    let s = cx.sprite("item", &[fi.item.0 as u32], || art::items::icon(fi.item));
    // it swims about in there, and thrashes when it runs
    let wild = !matches!(f.act, Move::Rest);
    let bob = (cx.t * if wild { 14.0 } else { 2.5 }).sin();
    let q = quad(s, ox - 8 + if wild { (bob * 2.0) as i32 } else { 0 }, oy - 8 + bob as i32);
    cx.f.ui.push(if known { q } else { q.flat(0xff16303f) });
    let step = (f.strain.clamp(0.0, 1.0) * STEPS as f32).round() as u32;
    let g = cx.sprite("gauge", &[step], || gauge(step));
    cx.put(g, ox - 42, oy - 41);
    // how much fight it has left: beads along the bottom of the porthole
    let left = (f.vigour * 5.0).ceil() as i32;
    for i in 0..5 {
        let a = PI * (0.5 + (2 - i) as f32 * 0.115);
        let (x, y) = (ox as f32 + a.cos() * 24.0, oy as f32 + a.sin() * 24.0);
        let b = cx.sprite("bead", &[(i < left) as u32], || {
            let mut im = Img::new(7, 7);
            let c = if i < left { 0xd8705c } else { 0x4a3a30 };
            im.ball(3.0, 3.0, 2.4, 2.4, c);
            im.outline();
            im
        });
        cx.put(b, x as i32 - 3, y as i32 - 3)
    }
    if f.perfect {
        cx.star(2, ox - 5, oy - 53)
    }
    let (ax, ay) = f.across();
    let (bx, by) = float;
    let beat = (cx.t * 7.0).sin() * 2.0;
    match f.act {
        Move::Tell(0) | Move::Leap => cx.text_out_mid(bx, by - 34, "Ease off!", 0xffffe0a0),
        Move::Tell(_) | Move::Run(_) => {
            let way = f.against();
            let right = f.lean * way > 0.4;
            let n = if ax != 0.0 { (way > 0.0) as u32 } else { 2 + (way > 0.0) as u32 };
            let s = cx.sprite("lean", &[n, right as u32], || lean_arrow(n, right));
            let d = way * (27.0 + beat);
            cx.put(s, bx + (ax * d) as i32 - 11, by + (ay * d) as i32 - 11)
        }
        Move::Rest if !cx.inp.is(Act::Use) => cx.text_out_mid(bx, by - 34, "Reel!", 0xffe8f0c8),
        _ => {}
    }
}
/// A brass arrow: `n` is left, right, up or down, and it shines while the rod is held over that way.
fn lean_arrow(n: u32, right: bool) -> Img {
    let mut im = Img::new(22, 22);
    let v = ramp(if right { 0x8cc05c } else { 0xe0b450 });
    for y in -7i32..=7 {
        for x in -8i32..=8 {
            // a broad head and a short feathered tail
            let head = x >= 0 && y.abs() <= 7 - x;
            let tail = x < 0 && y.abs() <= 3 && x >= -7 + (y.abs() == 0) as i32 * 2 && (x + 8) % 3 != 0;
            if !head && !tail {
                continue;
            }
            let (px, py) = match n {
                0 => (10 - x, 10 + y),
                1 => (11 + x, 10 + y),
                2 => (10 + y, 10 - x),
                _ => (10 + y, 11 + x),
            };
            im.set(
                px,
                py,
                v[if y < -1 {
                    4
                } else if y < 2 {
                    3
                } else {
                    2
                }],
            )
        }
    }
    im.outline();
    im
}

/// Words overheard: a small paper bubble with its tail over the speaker.
pub fn bubble(cx: &mut Cx, x: i32, y: i32, s: &str) {
    let (vw, vh) = (cx.f.uw, cx.f.uh);
    if x < -20 || y < -10 || x > vw + 20 || y > vh + 20 {
        return;
    }
    let ls = font::fold(s, 118);
    let w = ls.iter().map(|l| font::raw_w(l)).max().unwrap_or(0) + 10;
    let h = ls.len() as i32 * 10 + 6;
    let bx = (x - w / 2).clamp(3, (vw - w - 3).max(3));
    let by = (y - h - 4).clamp(3, (vh - h - 34).max(3));
    let (ink, paper) = (0xf0382a28, 0xf0f8f0dc);
    cx.fill(r(bx + 1, by - 1, w - 2, h + 2), ink);
    cx.fill(r(bx - 1, by + 1, w + 2, h - 2), ink);
    cx.fill(r(bx, by, w, h), ink);
    cx.fill(r(bx + 1, by, w - 2, h), paper);
    cx.fill(r(bx, by + 1, w, h - 2), paper);
    let tx = x.clamp(bx + 5, bx + w - 6);
    for k in 0..4 {
        cx.fill(r(tx - 4 + k, by + h + k, 9 - k * 2, 1), ink);
        if k < 3 {
            cx.fill(r(tx - 3 + k, by + h + k, 7 - k * 2, 1), paper)
        }
    }
    for (i, l) in ls.iter().enumerate() {
        cx.raw(bx + 5, by + 4 + i as i32 * 10, l, 0xff382a28);
    }
}

/// Dialogue box. Returns Some(choice) once dismissed (usize::MAX for plain text).
pub fn talk(cx: &mut Cx, w: &World, t: &mut Talk, speed: u8) -> Option<usize> {
    let (vw, vh) = (cx.w(), cx.h());
    let bw = (vw - 16).min(420);
    let who = t.who.clone();
    let portrait = who.is_some();
    let a = r((vw - bw) / 2, vh - 82, bw, 76);
    let tx = if portrait { a.x + 112 } else { a.x + 16 };
    let tw = a.x2() - tx - 14;
    cx.panel(a);
    if let Some(id) = &who {
        let (look, name, ix) = if id == "player" {
            (w.p.avatar.look(), w.p.name.clone(), 900)
        } else if let Some((k, s)) = sim::event::STRANGERS.iter().enumerate().find(|(_, s)| s.0 == id) {
            (w.stranger_look(sim::data::parse_look(s.2)), s.1.to_string(), 901 + k as u32)
        } else {
            let i = npc_ix(id).unwrap_or(0);
            (w.look(i), DATA.npcs[i].first.clone(), i as u32)
        };
        let p = r(a.x + 5, a.y - 30, 102, 102);
        let back = key(&format!("{:?}", look.topcol), &[]) as u32 % 4;
        // each speaker sits before one plain colour
        let bg = backdrop(cx, back);
        let (mood, air) = t.mood.split_once('+').unwrap_or((&t.mood, ""));
        cx.f.ui.push(quad(bg, p.x + 3, p.y + 3).tint(crate::air::wash(air)));
        crate::air::draw(cx, air, p.x + 3, p.y + 3);
        cx.face(&look, mood, p.x + 3, p.y + 3, true);
        let fr = cx.sprite("pframe", &[], || {
            let mut m = Img::new(102, 102);
            let br = ramp(0xa48c62);
            // arched brass window
            for y in 0..102 {
                for x in 0..102 {
                    let (fx, fy) = (x as f32 - 50.5, y as f32);
                    let edge = |r: f32, top: f32, side: f32, bot: f32| {
                        fx.abs() <= side
                            && fy <= bot
                            && (fy >= top + r || (fx / side).powi(2) + ((top + r - fy) / r).powi(2) <= 1.0)
                    };
                    let (a, b, c, d) = (
                        edge(26.0, 0.0, 50.5, 101.0),
                        edge(25.0, 1.0, 49.5, 100.0),
                        edge(25.0, 3.0, 47.5, 98.0),
                        edge(24.0, 4.0, 46.5, 97.0),
                    );
                    if !a {
                        continue;
                    }
                    if !b {
                        m.set(x, y, rgb(0x1d1a18))
                    } else if !c {
                        m.set(
                            x,
                            y,
                            if fx + fy < 20.0 {
                                br[4]
                            } else if fx > 30.0 || y > 96 {
                                br[1]
                            } else {
                                br[2]
                            },
                        )
                    } else if !d {
                        m.set(x, y, rgb(0x1d1a18))
                    }
                }
            }
            for (x, y) in [(3, 26), (96, 26), (3, 92), (96, 92), (49, 0)] {
                m.rect(x - 1, y - 1, 5, 5, rgb(0x1d1a18));
                m.rect(x, y, 3, 3, br[3]);
                m.set(x + 1, y + 1, rgb(0xffe8a0))
            }
            m
        });
        cx.put(fr, p.x, p.y);
        let name = if id == "player" { name } else { sim::lang::tr(&name).into_owned() };
        let nw = (font::raw_w(&name) + 22).max(60);
        let n = r(tx - 4, a.y - 11, nw, 17);
        cx.panel_small(n);
        cx.raw(n.x + (nw - font::raw_w(&name)) / 2, n.y + 4, &name, INK);
        if ix < 900 && w.npcs[ix as usize].met && !t.scene {
            let h = w.npcs[ix as usize].hearts();
            cx.fill(r(n.x2() + 3, n.y + 4, 84, 11), 0xe0282421);
            cx.hearts(n.x2() + 6, n.y + 6, h, 10)
        }
    }
    let lines = font::fold(&t.text, tw);
    let pages = lines.len().div_ceil(TALK_LINES).max(1);
    let page: Vec<&String> = lines.iter().skip(t.page * TALK_LINES).take(TALK_LINES).collect();
    let total: usize = page.iter().map(|l| l.chars().count()).sum();
    if speed == 2 {
        t.shown = total as f32
    } else {
        t.shown = (t.shown + cx.inp.dt * [38.0, 75.0][speed as usize]).min(total as f32)
    }
    let mut left = t.shown as usize;
    let voice = (t.shown / 4.0) as i32 != ((t.shown - cx.inp.dt * 60.0) / 4.0) as i32 && left < total;
    if voice && portrait {
        cx.sfx.push("voice")
    }
    for (i, l) in page.iter().enumerate() {
        let n = l.chars().count().min(left);
        left -= n;
        let s: String = l.chars().take(n).collect();
        cx.raw(tx, a.y + 13 + i as i32 * 11, &s, INK);
    }
    let full = t.shown as usize >= total;
    let i = cx.inp;
    let last = t.page + 1 >= pages;
    if full && last && !t.choices.is_empty() {
        let cw = t.choices.iter().map(|c| font::raw_w(c)).max().unwrap_or(0) + 26;
        let ch = t.choices.len() as i32 * 17 + 10;
        let c = r(a.x2() - cw - 4, a.y - ch - 6, cw, ch);
        cx.panel_small(c);
        let mut out = None;
        for (k, s) in t.choices.clone().iter().enumerate() {
            let q = cx.row(key("choice", &[k as u32]), r(c.x + 6, c.y + 5 + k as i32 * 17, cw - 12, 16));
            cx.raw(c.x + 12, c.y + 9 + k as i32 * 17, s, INK);
            if q.click {
                out = Some(k)
            }
        }
        return out;
    }
    if full {
        let b = (cx.t * 3.0) as i32 % 2;
        cx.text(a.x2() - 18, a.y2() - 17 + b, "▼", GOLD);
    }
    if i.left_pressed || i.hit(Act::Interact) || i.hit(Act::Use) || i.hit(Act::Jump) || i.hit(Act::Back) {
        if !full {
            t.shown = 9999.0;
            return None;
        }
        if !last {
            t.page += 1;
            t.shown = 0.0;
            return None;
        }
        if t.choices.is_empty() {
            return Some(usize::MAX);
        }
    }
    None
}

/// Trim a 96x96 picture to the shape of the portrait window.
pub fn arch(m: &mut Img) {
    let k = m.w as f32 / 96.0;
    for y in 0..(26.0 * k) as i32 {
        for x in 0..m.w {
            let (fx, fy) = ((x as f32 + 0.5) / k - 48.0, (y as f32 + 0.5) / k + 2.5);
            if fy < 29.0 && (fx / 48.5).powi(2) + ((29.0 - fy) / 25.5).powi(2) > 1.0 {
                m.set(x, y, 0)
            }
        }
    }
}

/// The plain colour behind a portrait.
pub fn backdrop(cx: &mut Cx, back: u32) -> Sp {
    cx.sprite("pbg", &[back], || {
        let mut m = Img::new(96, 96);
        m.px.fill(rgb([0x94a69a, 0xb8a684, 0x98a2aa, 0xb29a88][back as usize]));
        arch(&mut m);
        m
    })
}
/// Portrait on its backdrop, for menus.
pub fn bust(cx: &mut Cx, look: &sim::data::Look, mood: &str, x: i32, y: i32) {
    let bg = backdrop(cx, key(&format!("{:?}", look.topcol), &[]) as u32 % 4);
    cx.put(bg, x, y);
    cx.face(look, mood, x, y, true);
}
