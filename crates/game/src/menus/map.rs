//! The map page.
use super::*;

const AREAS: [MapId; 9] =
    [MapId::Farm, MapId::Town, MapId::Forest, MapId::Beach, MapId::Mountain, MapId::Cove, MapId::Hush, MapId::Fen, MapId::Hill];

/// Nobody has drawn what is past the thorns, or the hurdle, until somebody has been there.
fn drawn(w: &World, m: MapId) -> bool {
    match m {
        MapId::Hush => w.flag("hush_open"),
        MapId::Fen => w.flag("fen_open"),
        _ => true,
    }
}

/// Where each of them lies from the others, column and row: the ridge at the top, the sea on the right.
const LIES: [(i32, i32); 9] = [(2, 1), (4, 1), (2, 2), (4, 2), (4, 0), (6, 2), (0, 2), (2, 3), (2, 0)];
/// The roads between them.
const ROADS: [(usize, usize); 10] = [(4, 8), (8, 0), (4, 1), (0, 1), (0, 2), (1, 3), (2, 3), (3, 5), (2, 6), (2, 7)];

/// All of them at once, as they lie, to choose one from. Returns how far down that goes, with the name under it.
fn country(cx: &mut Cx, w: &World, a: R, mem: &mut Mem) -> i32 {
    // no gap for what hasn't been found: it would give it away
    let known = || LIES.iter().enumerate().filter(|(i, _)| drawn(w, AREAS[*i])).map(|(_, l)| *l);
    let (left, low) = (known().map(|l| l.0).min().unwrap_or(0), known().map(|l| l.1).max().unwrap_or(3));
    let x0 = a.x + (a.w - (8 - left) * 13 + 3) / 2;
    let card = |i: usize| r(x0 + (LIES[i].0 - left) * 13, a.y + 1 + LIES[i].1 * 18, 23, 15);
    for (p, q) in ROADS {
        if drawn(w, AREAS[p]) && drawn(w, AREAS[q]) {
            let ((x, y), (tx, ty)) = (card(p).mid(), card(q).mid());
            let n = (tx - x).abs().max((ty - y).abs());
            for k in (0..n).step_by(2) {
                cx.fill(r(x + (tx - x) * k / n, y + (ty - y) * k / n, 1, 1), 0xffb89c6c)
            }
        }
    }
    let goal = w.follow.as_ref().and_then(|j| w.job_at(j)).map(|g| g.0);
    let here = sim::quests::at_the_door((w.p.map, w.p.x, w.p.y)).map(|g| g.0);
    let mut name = AREAS[mem.area].title();
    for (i, id) in AREAS.iter().enumerate() {
        if !drawn(w, *id) {
            continue;
        }
        let c = card(i);
        let q = cx.area(key("ma", &[i as u32]), c);
        let sp = cx.sprite("card", &[*id as u32], || chart::card(*id));
        cx.put(sp, c.x, c.y);
        // with no pointer about, looking at one is choosing it
        if q.click || q.hot && !cx.focus.mouse && mem.area != i {
            mem.area = i;
            cx.sfx.push("ui_ok")
        }
        if q.hot {
            name = id.title()
        }
        if mem.area == i {
            cx.frame(r(c.x - 1, c.y - 1, c.w + 2, c.h + 2), 0xfff0d8a0);
            cx.frame(r(c.x - 2, c.y - 2, c.w + 4, c.h + 4), 0xff1d1a18)
        } else if !q.hot {
            cx.fill(r(c.x + 1, c.y + 1, c.w - 2, c.h - 2), 0x58262220)
        }
        // you, and the job you're following
        if here == Some(*id) {
            cx.fill(r(c.x + 1, c.y + 1, 5, 5), 0xff30202c);
            cx.fill(r(c.x + 2, c.y + 2, 3, 3), 0xffd8503c)
        }
        if goal == Some(*id) {
            cx.fill(r(c.x2() - 8, c.y + 2, 6, 5), 0xff30202c);
            cx.fill(r(c.x2() - 7, c.y + 3, 4, 3), 0xfff0c858)
        }
    }
    let y = a.y + 21 + low * 18;
    cx.text_mid(a.x + a.w / 2, y, name, CREAM);
    cx.fill(r(a.x + 4, y + 10, a.w - 8, 1), 0x60d8c8a4);
    y + 13
}

/// Which page of the map shows this place.
pub(super) fn area_of(m: MapId) -> usize {
    AREAS.iter().position(|a| *a == m).unwrap_or(0)
}

/// The map page: the places down the left, the chosen one on the right, and who is there.
pub(super) fn map(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let here = AREAS.iter().position(|a| *a == w.p.map);
    if mem.sub == 0 {
        mem.area =
            here.unwrap_or_else(|| AREAS.iter().position(|a| static_map(*a).warps.iter().any(|k| k.to == w.p.map)).unwrap_or(0));
        mem.sub = 1;
        cx.focus.cur = Some(key("ma", &[mem.area as u32]))
    }
    let col = r(b.x + 2, b.y, 102, b.h);
    let under = country(cx, w, col, mem);
    let id = AREAS[mem.area];
    let m = w.map(id);
    let stamp = w.lifted.len() as u32 * 1000
        + w.cleared.len() as u32 * 331
        + w.day * 8
        + w.objs.get(&id).map_or(0, |o| o.len() as u32)
        + w.soil.len() as u32 * 977
        + w.coop as u32
        + w.barn as u32
        + w.flag("lantern_lit") as u32 * 7
        + w.flag("fen_low") as u32 * 13
        + w.reed as u32 * 7919;
    let sp = cx.sprite("mini", &[id as u32, stamp], || chart::draw(w, id));
    let area = r(b.x + 108, b.y, b.w - 110, b.h);
    let k = chart::scale(id);
    let q = |v: f32| (v * k) as i32;
    cx.well(area);
    let (ox, oy) = (area.x + (area.w - sp.w as i32) / 2, area.y + ((area.h - sp.h as i32) / 2).max(1));
    cx.put(sp, ox, oy);
    // written on the sheet: names in ink on a breath of bare paper
    let mut used: Vec<R> = vec![];
    let mut note = |cx: &mut Cx, x: i32, y: i32, t: &str, c: u32| {
        let n = art::font::text_w(t);
        let x = (x - n / 2).clamp(ox + 7, ox + sp.w as i32 - n - 7);
        // names that would run into each other step down a line
        let mut y = y;
        for _ in 0..3 {
            if used.iter().any(|u| x < u.x + u.w && x + n > u.x && y < u.y + u.h && y + 8 > u.y) {
                y += 8
            }
        }
        used.push(r(x - 1, y, n + 2, 8));
        cx.fill(r(x - 2, y + 1, n + 4, 7), 0xb0ecdfbe);
        cx.fill(r(x - 1, y, n + 2, 9), 0x70ecdfbe);
        cx.text(x, y, t, c);
    };
    let mut flags = vec![];
    for p in &m.props {
        let Some(name) = chart::place(&p.kind) else { continue };
        let (mut name, mut wanted) = (name.to_string(), false);
        if let Some(s) = sim::works::site_of(id, &p.kind).filter(|s| w.stage(s.id) != sim::works::Stage::Done) {
            let asked = w.works.contains_key(s.id);
            if s.shut.is_some() || s.fresh {
                name = if s.fresh { "An empty plot" } else { "An empty house" }.into()
            }
            if asked {
                wanted = true;
                name = format!(
                    "{}: {}",
                    s.title,
                    if w.stage(s.id) == sim::works::Stage::Raising { "being built" } else { "materials needed" }
                )
            }
        }
        let (mx, foot) = (ox + q(p.x as f32 + p.w as f32 / 2.0), oy + q((p.y + p.h) as f32));
        let (hw, up) =
            (q(p.w as f32 * 0.8).max(14) / 2 + 1, if p.kind == "lantern_tower" { 26 } else { q(p.h as f32).clamp(14, 17) });
        let resp = cx.area(key("mp", &[p.x as u32, p.y as u32]), r(mx - hw, foot - up, hw * 2, up + 2));
        if wanted {
            flags.push((mx + 3, foot - up - 6))
        }
        if resp.hot {
            cx.frame(r(mx - hw - 1, foot - up - 1, hw * 2 + 2, up + 4), 0xff9c3c30);
            cx.tip = Some((name, String::new()))
        }
    }
    // a pennant over every place where hands are wanted
    for (x, y) in flags {
        cx.fill(r(x - 1, y - 1, 3, 13), 0xff30202c);
        cx.fill(r(x, y, 1, 11), 0xffe8d8b8);
        for j in 0..7i32 {
            let n = 8 - (j - 3).abs() * 2;
            cx.fill(r(x + 2, y - 1 + j, n + 1, 1), 0xff30202c);
            if j > 0 && j < 6 {
                cx.fill(r(x + 1, y - 1 + j, n, 1), 0xffc4503c)
            }
        }
    }
    // where the roads go
    let mut seen = vec![];
    for g in &m.warps {
        if g.to.outdoor() && !seen.contains(&g.to) && drawn(w, g.to) {
            seen.push(g.to);
            let v: Vec<_> = m.warps.iter().filter(|o| o.to == g.to).collect();
            let n = v.len() as f32;
            let (x, y) = (
                ox + q(v.iter().map(|o| o.x as f32 + 0.5).sum::<f32>() / n),
                oy + q(v.iter().map(|o| o.y as f32 + 0.5).sum::<f32>() / n),
            );
            let t = match g.to {
                MapId::Farm => "Farm",
                MapId::Town => "Town",
                MapId::Forest => "Whisperwood",
                MapId::Beach => "Beach",
                MapId::Cove => "The Teeth",
                MapId::Hush => "The Hush",
                MapId::Fen => "Reedmere",
                MapId::Hill => "Ladder Hill",
                _ => "Hollow Ridge",
            };
            let c = 0xff7a3a2c;
            let (ax, ay, side) = if g.x <= 1 {
                (ox + 8, y, 0)
            } else if g.x >= m.w - 2 {
                (ox + sp.w as i32 - 9, y, 1)
            } else if g.y <= 1 {
                (x, oy + 7, 2)
            } else {
                (x, oy + sp.h as i32 - 8, 3)
            };
            for i in 0..4 {
                match side {
                    0 => cx.fill(r(ax - 3 + i, ay - i, 1, i * 2 + 1), c),
                    1 => cx.fill(r(ax + 3 - i, ay - i, 1, i * 2 + 1), c),
                    2 => cx.fill(r(ax - i, ay - 3 + i, i * 2 + 1, 1), c),
                    _ => cx.fill(r(ax - i, ay + 3 - i, i * 2 + 1, 1), c),
                }
            }
            let n = art::font::text_w(t);
            match side {
                0 => note(cx, ax + 5 + n / 2, ay - 4, t, c),
                1 => note(cx, ax - 5 - n / 2, ay - 4, t, c),
                2 => note(cx, ax + 8 + n / 2, ay - 4, t, c),
                _ => note(cx, ax + 8 + n / 2, ay - 4, t, c),
            }
        }
    }
    for (i, n) in w.npcs.iter().enumerate() {
        if n.map == id && n.met && !w.npc_hidden(i) {
            let (x, y) = (ox + q(n.x / 16.0), oy + q(n.y / 16.0));
            let l = &w.look(i);
            cx.fill(r(x - 2, y - 2, 5, 5), 0xff30202c);
            cx.fill(r(x - 1, y - 1, 3, 1), l.haircol);
            cx.fill(r(x - 1, y, 3, 2), l.skin);
            let q = cx.ptr.is_some_and(|p| cx.focus.mouse && r(x - 3, y - 3, 7, 7).has(p));
            if q {
                cx.tip = Some((DATA.npcs[i].first.clone(), String::new()))
            }
        }
    }
    if here == Some(mem.area) {
        let (x, y) = (ox + q(w.p.x / 16.0), oy + q(w.p.y / 16.0));
        let up = (cx.t * 2.0) as i32 % 2;
        let pin = cx.sprite("pin", &[], chart::pin);
        cx.fill(r(x - 2, y, 5, 1), 0x60302018);
        cx.put(pin, x - 3, y - 9 - up);
    }
    // who is about, as far as you know them: first those out of doors, and then those behind one
    let mut about: Vec<(usize, (f32, f32))> = (0..w.npcs.len())
        .filter(|i| w.npcs[*i].met && !w.npc_hidden(*i))
        .filter_map(|i| {
            let n = &w.npcs[i];
            sim::quests::at_the_door((n.map, n.x, n.y)).filter(|g| g.0 == id).map(|g| (i, (g.1, g.2)))
        })
        .collect();
    about.sort_by_key(|(i, _)| (!w.npcs[*i].map.outdoor(), w.npcs[*i].map as u32));
    const ROW: i32 = 12;
    let y = under;
    if about.is_empty() {
        cx.text_mid(col.x + col.w / 2, y + 2, "Nobody you know is here", SOFT)
    }
    let vis = ((b.y2() - y) / ROW).max(1) as usize;
    let la = r(col.x, y, col.w, vis as i32 * ROW);
    let from = cx.list(&format!("who{}", mem.area), la, about.len(), vis);
    let mut find = None;
    for (row, (i, at)) in about.iter().enumerate().skip(from).take(vis) {
        let a = r(la.x, la.y + (row - from) as i32 * ROW, la.w - 6, ROW);
        let n = &w.npcs[*i];
        let indoors = !n.map.outdoor();
        if cx.row(key(&format!("who{}", mem.area), &[row as u32]), a).hot {
            find = Some(*at);
            if indoors {
                cx.tip = Some((n.map.title().into(), String::new()))
            }
        }
        let l = &w.look(*i);
        cx.fill(r(a.x + 3, a.y + 2, 8, 8), 0xff30202c);
        cx.fill(r(a.x + 4, a.y + 3, 6, 2), l.haircol);
        cx.fill(r(a.x + 4, a.y + 5, 6, 4), l.skin);
        cx.fill(r(a.x + 4, a.y + 5, 1, 2), l.haircol);
        cx.fill(r(a.x + 9, a.y + 5, 1, 2), l.haircol);
        cx.fill(r(a.x + 5, a.y + 6, 1, 1), 0xff30202c);
        cx.fill(r(a.x + 8, a.y + 6, 1, 1), 0xff30202c);
        cx.text(a.x + 15, a.y + 2, &DATA.npcs[*i].first, if indoors { SOFT } else { INK });
        if indoors {
            // a door, for whoever is behind one
            let x = a.x2() - 8;
            cx.fill(r(x, a.y + 2, 6, 8), 0xff30202c);
            cx.fill(r(x + 1, a.y + 3, 4, 7), 0xffa87048);
            cx.fill(r(x + 3, a.y + 6, 1, 1), 0xfff0d078)
        }
    }
    // the one being pointed at in the list, or else where the job being followed leads: a ring and an arrow over it
    let goal = w.follow.as_ref().and_then(|j| w.job_at(j)).filter(|g| g.0 == id).map(|g| (g.1, g.2));
    if let Some((px, py)) = find.or(goal) {
        let (x, y) = (ox + q(px / 16.0), oy + q(py / 16.0));
        cx.frame(r(x - 5, y - 5, 11, 11), 0xff30202c);
        cx.frame(r(x - 4, y - 4, 9, 9), 0xfff8e8b8);
        // from below where there is no room above
        let (bob, below) = ((cx.t * 3.0) as i32 % 2, y - 18 < oy);
        for k in 0..7 {
            let at = |d: i32| if below { y + 7 + bob + d } else { y - 7 - bob - d };
            cx.fill(r(x - k - 1, at(k), k * 2 + 3, 1), 0xff30202c);
            if k > 0 && k < 6 {
                cx.fill(r(x - k + 1, at(k), k * 2 - 1, 1), 0xffc4503c)
            }
        }
    }
    Out::Stay
}

#[cfg(test)]
#[test]
fn no_two_places_lie_on_top_of_each_other() {
    for (i, a) in LIES.iter().enumerate() {
        for (j, b) in LIES.iter().enumerate().skip(i + 1) {
            // each is two columns wide
            assert!(a.1 != b.1 || (a.0 - b.0).abs() >= 2, "{:?} and {:?}", AREAS[i], AREAS[j])
        }
    }
}
