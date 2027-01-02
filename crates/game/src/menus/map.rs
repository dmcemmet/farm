//! The map page.
use super::*;

const AREAS: [MapId; 8] =
    [MapId::Farm, MapId::Town, MapId::Forest, MapId::Beach, MapId::Mountain, MapId::Cove, MapId::Hush, MapId::Fen];

/// Nobody has drawn what is past the thorns, or the hurdle, until somebody has been there.
fn drawn(w: &World, m: MapId) -> bool {
    match m {
        MapId::Hush => w.flag("hush_open"),
        MapId::Fen => w.flag("fen_open"),
        _ => true,
    }
}

/// Which page of the map shows this place.
pub(super) fn area_of(m: MapId) -> usize {
    AREAS.iter().position(|a| *a == m).unwrap_or(0)
}

pub(super) fn map(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let here = AREAS.iter().position(|a| *a == w.p.map);
    if mem.sub == 0 {
        mem.area =
            here.unwrap_or_else(|| AREAS.iter().position(|a| static_map(*a).warps.iter().any(|k| k.to == w.p.map)).unwrap_or(0));
        mem.sub = 1
    }
    // laid out as a compass: mountain north, forest south, farm west, town, beach and the rocks east
    let mut rows = 0;
    for i in [4, 0, 1, 2, 3, 5, 6, 7] {
        let a = &AREAS[i];
        if !drawn(w, *a) {
            continue;
        }
        rows += 1;
        if cx.button_on(&format!("ma{i}"), r(b.x + 2, b.y + 4 + (rows - 1) * 18, 100, 17), a.title(), mem.area == i, true) {
            mem.area = i
        }
    }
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
    // who is about, as far as you know them
    let mut y = b.y + 8 + rows * 18;
    let about: Vec<usize> = (0..w.npcs.len()).filter(|i| w.npcs[*i].map == id && w.npcs[*i].met && !w.npc_hidden(*i)).collect();
    cx.text(b.x + 4, y, if about.is_empty() { "Nobody you know is here" } else { "Round here now" }, SOFT);
    y += 11;
    let vis = ((b.y2() - y) / 11).max(1) as usize;
    let la = r(b.x + 2, y, 102, vis as i32 * 11);
    let from = cx.list(&format!("who{}", mem.area), la, about.len(), vis);
    let mut find = None;
    for (row, i) in about.iter().enumerate().skip(from).take(vis) {
        let a = r(la.x, la.y + (row - from) as i32 * 11, la.w - 6, 11);
        if cx.row(key(&format!("who{}", mem.area), &[row as u32]), a).hot {
            find = Some(*i)
        }
        let l = &w.look(*i);
        cx.fill(r(a.x + 3, a.y + 2, 7, 7), 0xff30202c);
        cx.fill(r(a.x + 4, a.y + 3, 5, 2), l.haircol);
        cx.fill(r(a.x + 4, a.y + 5, 5, 3), l.skin);
        cx.text(a.x + 13, a.y + 1, &DATA.npcs[*i].first, INK);
    }
    // the one being pointed at in the list, or else where the job being followed leads: a ring and an arrow over it
    let goal = w.follow.as_ref().and_then(|j| w.job_at(j)).filter(|g| g.0 == id).map(|g| (g.1, g.2));
    if let Some((px, py)) = find.map(|i| (w.npcs[i].x, w.npcs[i].y)).or(goal) {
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
