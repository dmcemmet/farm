//! The map page's chart: each area drawn like an inked and washed map on old paper.
use art::canvas::*;
use sim::map::*;
use sim::world::*;

const INK: u32 = 0xff4a3a30;
/// Pixels per tile, chosen so every area fills the sheet.
pub fn scale(id: MapId) -> f32 {
    let m = static_map(id);
    (262.0 / m.w as f32).min(188.0 / m.h as f32)
}

/// The label for a prop, if it is a place worth marking: (written on the chart, said in full).
pub fn place(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "farmhouse" => "Your farmhouse",
        "inn" => "The Lantern Rest",
        "store" => "General store",
        "museum" => "Museum",
        "clinic" => "Clinic",
        "smithy" => "Emeric's smithy",
        "carpenter" => "Bram's workshop",
        "ranch" => "Hollis's ranch",
        "manor" => "The Quills' house",
        "beachhut" => "Fishing hut",
        "witchhut" => "Sable's cottage",
        "hermitage" => "The hermitage",
        "presshouse" => "The press house",
        "oldvine" => "The old vine",
        "stilthouse" => "The Sallows' house",
        "steeple" => "The drowned chapel",
        "mudchapel" | "raisechapel" | "reedchapel" => "Reedmere chapel",
        "fenbell" => "Hobb's bell",
        "listening" => "The Mausoleum",
        "lantern_tower" => "The Long Lantern",
        "flame_shrine" => "Shrine of the four flames",
        "vesper_shrine" => "Moth shrine",
        "mine_gate" => "The Underglow (mine)",
        "lychgate" => "The graveyard",
        "tearoom" => "The Dog-Eared Page, tea and books",
        "school" => "The schoolhouse",
        "harbour" => "Crane's Chandlery",
        "netloft" => "The Net Loft, home of the Rudds",
        "gablehouse" => "Gable House, home of the Linds",
        "lamphouse" => "The Lamp House",
        "lodge" => "Garrow's lodge",
        "florist" => "In Season, flowers",
        "tent" => "Gideon's tent",
        "hulk" => "The wreck",
        "bakery" => "Fennick & Fell, bakers",
        "postoffice" => "The post office",
        "bandstand" => "The bandstand",
        "fountain" => "The square",
        "ship" => "The 'Second Thoughts'",
        "telescope" => "Telescope",
        "board" => "Notice board",
        "stall" => "Saturday market",
        "shipbin" => "Shipping bin",
        _ => return None,
    })
}

/// Deterministic soft noise, 0 to 1.
fn cloud(x: f32, y: f32, s: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let e = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (e(x - ix), e(y - iy));
    let (i, j) = (ix as i32, iy as i32);
    let a = hf(i, j, s) + (hf(i + 1, j, s) - hf(i, j, s)) * u;
    let b = hf(i, j + 1, s) + (hf(i + 1, j + 1, s) - hf(i, j + 1, s)) * u;
    a + (b - a) * v
}
fn ink(im: &mut Img, x: i32, y: i32, a: f32) {
    let b = im.get(x, y);
    if b >> 24 != 0 {
        im.set(x, y, mix(b, INK, a))
    }
}

/// The map page's picture of a place, drawn afresh from its tiles like a map on paper.
pub fn draw(w: &World, id: MapId) -> Img {
    let m = w.ground(id);
    let (s, k) = (w.season(), scale(id));
    let (iw, ih) = ((m.w as f32 * k) as i32, (m.h as f32 * k) as i32);
    let mut im = Img::new(iw, ih);
    // how much of a kind of ground lies round a point, smoothed so that no tile corner shows
    let at = |x: i32, y: i32| m.g[(y.clamp(0, m.h - 1) * m.w + x.clamp(0, m.w - 1)) as usize];
    let near = |px: i32, py: i32, f: &dyn Fn(G) -> bool| {
        let (x, y) = (
            (px as f32 + 0.5) / k - 0.5 + (cloud(px as f32 / 5.0, py as f32 / 5.0, 3) - 0.5) * 0.7,
            (py as f32 + 0.5) / k - 0.5 + (cloud(px as f32 / 5.0, py as f32 / 5.0, 4) - 0.5) * 0.7,
        );
        let (ix, iy) = (x.floor() as i32, y.floor() as i32);
        let (mut t, mut n) = (0.0f32, 0.0f32);
        for j in -1..=2 {
            for i in -1..=2 {
                let (dx, dy) = (x - (ix + i) as f32, y - (iy + j) as f32);
                let g = (-(dx * dx + dy * dy) * 0.9).exp();
                n += g;
                if f(at(ix + i, iy + j)) {
                    t += g
                }
            }
        }
        t / n
    };
    let layer = |f: &dyn Fn(G) -> bool| -> Vec<f32> { (0..iw * ih).map(|i| near(i % iw, i / iw, f)).collect() };
    let water = layer(&|g| g == G::Water || g == G::Plank);
    let path = layer(&|g| g == G::Dirt);
    let cobble = layer(&|g| g == G::Cobble);
    let sand = layer(&|g| g == G::Sand);
    let rock = layer(&|g| matches!(g, G::Rock | G::Cliff));
    let cliff = layer(&|g| g == G::Cliff);
    let paper = rgb(0xe6d6b0);
    let wash = rgb([0xa8b878, 0x9cb070, 0xc8a866, 0xdcdcd0][s]);
    let at_px = |v: &Vec<f32>, x: i32, y: i32| v[(y.clamp(0, ih - 1) * iw + x.clamp(0, iw - 1)) as usize];
    let rim = |v: &Vec<f32>, x: i32, y: i32, t: f32| {
        at_px(v, x, y) > t && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| at_px(v, x + a, y + b) <= t)
    };
    for y in 0..ih {
        for x in 0..iw {
            let i = (y * iw + x) as usize;
            let grain = cloud(x as f32 / 17.0, y as f32 / 15.0, 9) * 0.6
                + cloud(x as f32 / 5.0, y as f32 / 5.0, 10) * 0.25
                + bayer(x, y) * 0.15;
            // a wash laid on unevenly, in three steps
            let mut c = mix(paper, wash, ([0.55, 0.72, 0.9][((grain - 0.2) * 5.0).clamp(0.0, 2.0) as usize]) as f32);
            if rock[i] > 0.5 {
                c = mix(paper, rgb([0xb4a88c, 0xb0a488, 0xb49c78, 0xc8c8c4][s]), if grain > 0.5 { 0.9 } else { 0.65 })
            }
            if sand[i] > 0.5 {
                c = mix(paper, rgb(0xecd49c), 0.75);
                if hash(x, y, 5) % 23 == 0 {
                    c = mix(c, INK, 0.3)
                }
            }
            if path[i] > 0.42 {
                c = rgb([0xe4c690, 0xe4c690, 0xf2e2bc, 0xd0bc98][s]);
            }
            if cobble[i] > 0.45 {
                c = rgb(0xd8ccb4);
                let (cx, cy) = (x + (y / 3 % 2) * 2, y);
                if cy % 3 == 0 || cx % 4 == 0 {
                    c = tone(c, -0.45)
                }
            }
            if rim(&path, x, y, 0.42) && cobble[i] < 0.4 && sand[i] < 0.45 && (x + y) % 5 != 0 {
                c = mix(c, INK, 0.42)
            }
            if rim(&cobble, x, y, 0.45) {
                c = mix(c, INK, 0.45)
            }
            if water[i] > 0.5 {
                // paler towards the middle, with the shoreline echoed twice as engravers do
                let d = water[i];
                c = rgb(if s == 3 { 0xa8c4cc } else { 0x88b0b4 });
                if d < 0.93 {
                    c = tone(c, -0.35)
                }
                if d >= 0.999 && y % 7 == 3 && cloud(x as f32 / 9.0, y as f32, 12) > 0.68 {
                    c = tone(c, -0.6)
                }
                if rim(&water, x, y, 0.93) && (x + y) % 3 != 0 {
                    c = tone(c, -0.8)
                }
            }
            if rim(&water, x, y, 0.5) {
                c = mix(c, INK, 0.85)
            }
            im.set(x, y, c);
        }
    }
    // cliffs: a firm brow and short strokes falling from it
    for y in 0..ih {
        for x in 0..iw {
            if at_px(&cliff, x, y) > 0.5 {
                let c = im.get(x, y);
                im.set(x, y, tone(c, -0.5));
                if at_px(&cliff, x, y - 1) <= 0.5 {
                    ink(&mut im, x, y, 0.9);
                    let n = 3 + (hash(x, y, 7) % 5) as i32;
                    if x % 2 == 0 {
                        for d in 1..n {
                            if at_px(&cliff, x, y + d) > 0.4 {
                                ink(&mut im, x, y + d, 0.6 - d as f32 * 0.05)
                            }
                        }
                    }
                } else if at_px(&cliff, x, y + 1) <= 0.5 && x % 4 != 0 {
                    ink(&mut im, x, y, 0.4)
                }
            }
        }
    }
    let q = |v: i32| (v as f32 * k).round() as i32;
    // the high ground beyond the ridge, as ranges of peaks
    if id == MapId::Mountain {
        for (row, (y, n, h)) in [(11, 9, 11), (20, 8, 15), (30, 7, 17)].into_iter().enumerate() {
            for i in 0..=n {
                let j = |k: i32| hash(i, row as i32, k as u32) as i32;
                let x = iw * i / n + (row as i32 % 2) * iw / n / 2 + j(1) % 9 - 4;
                let h = h + j(2) % 6 - 2;
                let foot = y + j(3) % 3;
                if x < 6 || x > iw - 6 || (x - q(33)).abs() < 24 && row == 2 {
                    continue;
                }
                for d in 0..h {
                    let jag = (hash(x + i, d / 2, 6) % 3) as i32 - 1;
                    let (a, b) = (d * 9 / 10 + jag.min(d), d * 11 / 10 + (hash(x, d / 3, 7) % 2) as i32);
                    let py = foot - h + d;
                    let ridge = (hash(i, d / 3, 9) % 3) as i32 - 1;
                    for px in x - a..=x + b {
                        let c = if px == x - a || px == x + b {
                            mix(rgb(0xb8ac94), INK, 0.85)
                        } else if d < h / 3 + (px * 7 % 3) || s == 3 && px < x + ridge {
                            rgb(0xf4f0e4)
                        } else if px < x + ridge {
                            rgb(0xcfc3a8)
                        } else if (px + py) % 3 == 0 {
                            mix(rgb(0xa89c88), INK, 0.35)
                        } else {
                            rgb(0xa89c88)
                        };
                        im.set(px, py, c)
                    }
                }
            }
        }
    }
    // bridges and jetties
    for ty in 0..m.h {
        for tx in 0..m.w {
            if at(tx, ty) == G::Plank {
                let (x, y, x1, y1) = (q(tx), q(ty), q(tx + 1), q(ty + 1));
                im.rect(x, y, x1 - x, y1 - y, rgb(0xb88c5c));
                im.rect(x, y1 - 1, x1 - x, 1, rgb(0x8c6844));
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    if at(tx + dx, ty + dy) == G::Water {
                        match (dx, dy) {
                            (-1, _) => im.rect(x, y, 1, y1 - y, INK),
                            (1, _) => im.rect(x1 - 1, y, 1, y1 - y, INK),
                            (_, -1) => im.rect(x, y, x1 - x, 1, INK),
                            _ => im.rect(x, y1 - 1, x1 - x, 1, INK),
                        }
                    }
                }
            }
        }
    }
    // tilled ground in furrows, green where something grows
    if id == MapId::Farm {
        // not the beds under glass, when that's where you are
        let field = if w.in_glass { &w.beds } else { &w.soil };
        for (p, t) in field {
            let (x, y, x1, y1) = (q(p.0), q(p.1), q(p.0 + 1), q(p.1 + 1));
            im.rect(x, y, x1 - x, y1 - y, rgb(0xb89468));
            im.rect(x, y1 - 1, x1 - x, 1, rgb(0x94704c));
            if t.crop.is_some() {
                im.rect(x, y, 2, 2, rgb(0x6c8848));
                im.set(x, y, rgb(0x98ac60))
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                if !field.contains_key(&(p.0 + dx, p.1 + dy)) {
                    match (dx, dy) {
                        (-1, _) => im.rect(x - 1, y, 1, y1 - y, INK),
                        (1, _) => im.rect(x1, y, 1, y1 - y, INK),
                        (_, -1) => im.rect(x, y - 1, x1 - x, 1, INK),
                        _ => im.rect(x, y1, x1 - x, 1, INK),
                    }
                }
            }
        }
    }

    // everything that stands up, from the back forwards
    #[derive(Clone)]
    enum Mark {
        Tree(u8),
        Prop(String, i32),
    }
    let mut marks: Vec<(i32, i32, Mark)> = vec![];
    for p in m.props.iter().filter(|p| id != MapId::Farm || !w.cleared.contains(&(p.x, p.y))) {
        match p.kind.as_str() {
            // the woods round the edge: every other tree is plenty
            "bigtree" => {
                if (p.x + p.y) % 2 == 0 {
                    marks.push((p.y + 1, p.x, Mark::Tree(if hash(p.x, p.y, 8) % 4 == 0 { 1 } else { 0 })))
                }
            }
            "pinetree" => {
                if (p.x + p.y) % 2 == 0 {
                    marks.push((p.y + 1, p.x, Mark::Tree(1)))
                }
            }
            "oaktree" | "ancienttree" | "appletree" => marks.push((p.y + 1, p.x, Mark::Tree(0))),
            "birchtree" => marks.push((p.y + 1, p.x, Mark::Tree(2))),
            "mapletree" => marks.push((p.y + 1, p.x, Mark::Tree(3))),
            "palm" => marks.push((p.y + 1, p.x, Mark::Tree(200))),
            "palmbush" => {
                if (p.x + p.y) % 2 == 0 {
                    marks.push((p.y + 1, p.x, Mark::Tree(201)))
                }
            }
            n if w.prop_stage(id, n) != sim::works::Stage::Done && n != "lamppost" => {
                let s = sim::works::site_of(id, n).unwrap();
                marks.push((
                    p.y + p.h,
                    p.x,
                    Mark::Prop(
                        if s.fresh {
                            "plot"
                        } else if s.ruin() {
                            "ruin"
                        } else {
                            n
                        }
                        .into(),
                        p.w,
                    ),
                ))
            }
            // the side of a fence, which only runs up and down
            "rail" if p.var & 3 == 0 => marks.push((p.y + p.h, p.x, Mark::Prop("railv".into(), p.w))),
            n => marks.push((p.y + p.h, p.x, Mark::Prop(n.into(), p.w))),
        }
    }
    if let Some(o) = w.objs.get(&id) {
        for (p, o) in o {
            if let Obj::Tree { stage: 3.., kind, .. } = o {
                marks.push((p.1 + 1, p.0, Mark::Tree(*kind)))
            }
        }
    }
    if id == MapId::Farm {
        for (lv, x, y, ww, h, n) in [(w.coop, 55, 13, 6, 4, "coop"), (w.barn, 63, 12, 8, 5, "barn")] {
            marks.push((y + h, x, Mark::Prop(if lv > 0 { n } else { "ruin" }.into(), ww)))
        }
        for (d, (x, y), done) in w.plotted() {
            marks.push((y + d.h, x, Mark::Prop(if done { d.id } else { "plot" }.into(), d.w)))
        }
    }
    let rank = |m: &Mark| match m {
        Mark::Tree(n) => *n as u32,
        Mark::Prop(n, ..) => 1000 + n.len() as u32,
    };
    marks.sort_by_key(|t| (t.0, t.1, rank(&t.2)));
    for (ty, tx, mark) in marks {
        match mark {
            Mark::Tree(n) => tree(&mut im, q(tx) + 2 + (hash(tx, ty, 1) % 2) as i32, q(ty) - (hash(tx, ty, 2) % 2) as i32, n, s),
            Mark::Prop(n, pw) => {
                let c = ((tx as f32 + pw as f32 / 2.0) * k).round() as i32;
                building(&mut im, &n, c, q(ty), (pw as f32 * k) as i32, s, w.flag("lantern_lit"))
            }
        }
    }

    // the sheet itself: folds, foxed corners, a worn edge
    for y in 0..ih {
        for x in 0..iw {
            let e = x.min(iw - 1 - x).min(y).min(ih - 1 - y);
            for f in [iw / 3, iw * 2 / 3] {
                if x == f {
                    let c = im.get(x, y);
                    im.set(x, y, tone(c, -0.35))
                } else if x == f + 1 {
                    let c = im.get(x, y);
                    im.set(x, y, tone(c, 0.3))
                }
            }
            if y == ih / 2 {
                let c = im.get(x, y);
                im.set(x, y, tone(c, -0.35))
            } else if y == ih / 2 + 1 {
                let c = im.get(x, y);
                im.set(x, y, tone(c, 0.3))
            }
            let worn = cloud(x as f32 / 6.0, y as f32 / 6.0, 21) * 2.6;
            if (e as f32) < worn - 0.9 {
                im.set(x, y, 0)
            } else if (e as f32) < worn + 0.3 {
                im.set(x, y, rgb(0xa88c60))
            } else if (e as f32) < 5.0 + worn {
                let c = im.get(x, y);
                im.set(x, y, mix(c, paper, 0.75 - (e as f32) * 0.09))
            }
        }
    }
    im
}

/// A tree as the map shows it: a dot or two, in the colour of its kind and the season.
fn tree(im: &mut Img, x: i32, y: i32, kind: u8, s: usize) {
    let c = rgb(match kind {
        1 | 6 => [0x5c8468u32, 0x527c60, 0x587c60, 0x94aca4][s],
        200 | 201 => 0x7c9c5c,
        10.. => [0xd8a8a0, 0x7c9c54, 0xa89c50, 0xc0b8a4][s],
        2 | 4 | 5 => [0x98ac5c, 0x88a454, 0xccac54, 0xc8c4b4][s],
        3 | 7 | 9 => [0x90a45c, 0x7c9850, 0xb87048, 0xc0b8a8][s],
        _ => [0x809c58, 0x6c904c, 0xb88c4c, 0xbcb8a8][s],
    });
    if y < 6 || x < 2 || x >= im.w - 3 || y >= im.h {
        return;
    }
    let rows: &[&str] = match kind {
        1 | 6 => &["..#..", ".#l#.", ".#c#.", "#lcd#", "#ccd#", ".###."],
        200 => &[".##.##.", "#lc#cd#", "#.#t#.#", "...t...", "..t....", "..t...."],
        201 => &[".###.", "#lcd#", ".###."],
        _ => &["..###..", ".#llc#.", "#llccd#", "#lccdd#", ".#ccd#.", "..#t#.."],
    };
    let t =
        Img::text(rows, &[('#', mix(c, INK, 0.62)), ('l', tone(c, 0.9)), ('c', c), ('d', tone(c, -0.7)), ('t', rgb(0x7a5c40))]);
    im.rect(x - t.w / 2 + 1, y, t.w - 1, 1, mix(im.get(x, y), INK, 0.3));
    im.blit(&t, x - t.w / 2, y - t.h);
    if (10..200).contains(&kind) {
        im.set(x, y - 3, rgb(0xb84c3c))
    }
}

/// Reedmere's chapel. Before the water dropped, only the top of it showed.
const CHAPEL: [&str; 14] = [
    "....#....",
    "...#r#...",
    "...#r#...",
    "..#rrd#..",
    "..#rrd#..",
    ".#rrrdd#.",
    ".#######.",
    "..#g##d#.",
    "..#g##d#.",
    "..#gggd#.",
    "..#g#gd#.",
    "..#gggd#.",
    "..#g#gd#.",
    "..######.",
];
const TOWER: [(char, u32); 4] = [('#', 0x4a3a30), ('r', 0x8c8478), ('d', 0x9c9484), ('g', 0xccc4b4)];

/// One of the manor's two corner turrets.
fn mark_tower(im: &mut Img, x: i32, base: i32) {
    im.rect(x, base - 11, 4, 11, INK);
    im.rect(x + 1, base - 10, 2, 9, rgb(0xf0e6d0));
    im.rect(x + 1, base - 8, 1, 2, INK);
    for j in 0..3 {
        im.rect(x + 1 - j.min(2), base - 14 + j, 2 + j * 2, 1, INK)
    }
    im.rect(x + 1, base - 13, 2, 1, rgb(0x7c8898));
}

/// Little front views, `cx` the middle and `base` the foot.
fn building(im: &mut Img, kind: &str, cx: i32, base: i32, wide: i32, s: usize, lit: bool) {
    let house = |im: &mut Img, w: i32, wall_h: i32, roof_h: i32, roof: u32, wall: u32, gable: bool| {
        let (x, y) = (cx - w / 2, base - wall_h);
        let roof = if s == 3 { mix(rgb(roof), rgb(0xf0f0ec), 0.55) } else { rgb(roof) };
        im.rect(x, base, w + 2, 1, mix(im.get(x, base), INK, 0.35));
        im.rect(x, y, w, wall_h, INK);
        im.rect(x + 1, y, w - 2, wall_h - 1, rgb(wall));
        im.rect(x + w - 3, y, 2, wall_h - 1, tone(rgb(wall), -0.6));
        // chimney behind the ridge
        im.rect(x + w - 6, y - roof_h - 2, 3, 5, INK);
        im.rect(x + w - 5, y - roof_h - 1, 1, 4, rgb(0xb08c74));
        for j in 0..roof_h {
            let inset = (roof_h - 1 - j) / 2 - 1;
            let (a, b) = (x + inset, w - inset * 2);
            im.rect(a, y - roof_h + j, b, 1, INK);
            if j > 0 {
                im.rect(
                    a + 1,
                    y - roof_h + j,
                    b - 2,
                    1,
                    tone(
                        roof,
                        if j == 1 {
                            0.9
                        } else if j % 3 == 0 {
                            -0.7
                        } else {
                            0.0
                        },
                    ),
                )
            }
        }
        im.rect(x - 1, y, w + 2, 1, INK);
        if gable {
            for j in 0..4 {
                im.rect(cx - 1 - j, y - 5 + j, 3 + j * 2, 1, INK);
                if j > 0 {
                    im.rect(cx - j, y - 5 + j, 1 + j * 2, 1, rgb(wall))
                }
            }
            im.set(cx, y - 2, rgb(0x5c7c88))
        }
        im.rect(cx - 1, base - 4, 3, 4, INK);
        im.rect(cx, base - 3, 1, 3, rgb(0xa87048));
        let mut wx = 2;
        while wx + 2 < w / 2 - 1 {
            for a in [x + wx, x + w - wx - 2] {
                im.rect(a, y + 2, 2, 2, INK);
                im.set(a, y + 2, rgb(0xf0d078))
            }
            wx += 4
        }
    };
    // one of a row: as wide as its plot and no wider, so that it meets its neighbours
    let narrow = |im: &mut Img, up: i32, roof: u32, wall: u32| {
        let x = cx - wide / 2;
        let roof = if s == 3 { mix(rgb(roof), rgb(0xf0f0ec), 0.55) } else { rgb(roof) };
        im.rect(x, base, wide + 1, 1, mix(im.get(x, base), INK, 0.35));
        im.rect(x, base - up - 5, wide + 1, up + 5, INK);
        im.rect(x + 1, base - up - 4, wide - 1, 3, roof);
        im.rect(x + 1, base - up - 4, wide - 1, 1, tone(roof, 0.9));
        im.rect(x + 1, base - up, wide - 1, up - 1, rgb(wall));
        for a in (x + 2..x + wide - 1).step_by(3) {
            im.rect(a, base - up + 1, 2, 2, INK);
            im.set(a, base - up + 1, rgb(0xf0d078))
        }
        im.rect(cx - 1, base - 4, 3, 4, INK);
        im.rect(cx, base - 3, 1, 3, rgb(0xa87048))
    };
    // the thing each is known by, small enough to sit on the front or the ridge
    let mark = |im: &mut Img, rows: &[&str], c: &[(char, u32)], up: i32| {
        let t = Img::text(rows, c);
        im.blit(&t, cx - t.w / 2, base - up)
    };
    let awning = |im: &mut Img, w: i32, up: i32, c: u32| {
        for i in 0..w {
            im.rect(cx - w / 2 + i, base - up, 1, 2, rgb(if i / 2 % 2 == 0 { c } else { 0xf8f0dc }))
        }
    };
    match kind {
        "farmhouse" => house(im, 19, 6, 6, 0xb4584c, 0xf0e2c4, true),
        "coop" => house(im, 12, 5, 5, 0xc49858, 0xe8d8b8, false),
        "greenhouse" => {
            house(im, 17, 6, 6, 0xa8ccc8, 0xc8e0d8, false);
            for i in [-6, -2, 3, 7] {
                im.rect(cx + i, base - 11, 1, 10, rgb(0xf0f4ec))
            }
            im.rect(cx - 7, base - 3, 3, 2, rgb(0x6c9c54));
            im.rect(cx + 4, base - 3, 3, 2, rgb(0x6c9c54))
        }
        "terrace" => {
            for i in 0..=wide {
                let x = cx - wide / 2 + i;
                im.set(x, base, mix(im.get(x, base), INK, 0.6));
                if i % 3 == 0 {
                    im.set(x, base + 1, mix(im.get(x, base + 1), INK, 0.35))
                }
            }
        }
        "vines" => {
            for i in (1..wide).step_by(4) {
                im.rect(cx - wide / 2 + i, base - 2, 3, 2, rgb([0x8ca05c, 0x748c50, 0xb87848, 0xa49884][s]));
                im.rect(cx - wide / 2 + i + 1, base, 1, 2, rgb(0x7a5438))
            }
        }
        "presshouse" => house(im, 20, 6, 6, 0xb8684c, 0xc4b89c, true),
        "oldvine" => {
            mark(im, &[".#####.", "#lllll#", "#.#b#.#", "#..b..#"], &[('#', 0x4a3a30), ('l', 0x8ca05c), ('b', 0x7a5438)], 4)
        }
        "storehouse" => house(im, 14, 6, 5, 0x6c8070, 0xa08c70, false),
        "workshed" => house(im, 12, 5, 5, 0xa4684c, 0x9cac98, true),
        "fishpond" => {
            im.ell(cx as f32, base as f32 - 5.0, 7.5, 5.0, INK);
            im.ell(cx as f32, base as f32 - 5.0, 6.5, 4.0, rgb(0xa8a090));
            im.ell(cx as f32, base as f32 - 5.0, 5.0, 2.9, rgb(0x6ca4b0))
        }
        "barn" => {
            house(im, 17, 7, 6, 0x7c6c68, 0xb85c4c, false);
            im.rect(cx - 3, base - 6, 7, 6, INK);
            im.rect(cx - 2, base - 5, 5, 5, rgb(0x9c4438));
            im.line(cx - 2, base - 5, cx + 2, base - 1, rgb(0xf0e2c4));
            im.line(cx + 2, base - 5, cx - 2, base - 1, rgb(0xf0e2c4))
        }
        "inn" => {
            house(im, 21, 8, 6, 0x5c7c88, 0xecd8b0, true);
            awning(im, 7, 6, 0xb4584c)
        }
        "store" => narrow(im, 8, 0x7c6a50, 0xb8c8a8),
        "museum" => {
            house(im, 19, 7, 4, 0x6c9084, 0xd8d0c0, false);
            for i in [-8, -5, 4, 7] {
                im.rect(cx + i, base - 6, 2, 5, rgb(0xf8f4e8));
                im.rect(cx + i + 1, base - 6, 1, 5, rgb(0xa8a090))
            }
            mark(im, &["....#....", "..##w##..", "##wwwww##", "#########"], &[('#', INK), ('w', 0xf0e8d8)], 11)
        }
        "clinic" => narrow(im, 11, 0x74a4a8, 0xf4f0e4),
        "smithy" => {
            house(im, 16, 6, 5, 0x706864, 0xc0b4a4, false);
            im.rect(cx + 3, base - 4, 4, 4, INK);
            im.rect(cx + 4, base - 3, 2, 2, rgb(0xe88840));
            for (a, b) in [(3, 15), (4, 17), (3, 19)] {
                im.rect(cx + a, base - b, 2, 1, rgb(0x9c948c))
            }
        }
        "carpenter" => {
            house(im, 16, 6, 5, 0x7c9458, 0xdcbc8c, true);
            im.rect(cx + 8, base - 3, 5, 3, INK);
            for a in [8, 10, 12] {
                im.set(cx + a, base - 2, rgb(0xd8a868))
            }
        }
        "ranch" => {
            house(im, 16, 6, 5, 0xa87c50, 0xf0e0c0, true);
            im.rect(cx + 8, base - 4, 5, 4, INK);
            im.rect(cx + 9, base - 3, 3, 2, rgb(0xe0b850))
        }
        "tearoom" => narrow(im, 8, 0xa8584a, 0xf0dcc0),
        "school" => {
            house(im, 16, 6, 5, 0x6c7888, 0xc88a70, false);
            mark(im, &["..#..", ".###.", "#ggg#", "#ggg#", "#####"], &[('#', INK), ('g', 0xe8c058)], 16)
        }
        "harbour" => {
            house(im, 16, 6, 5, 0x706864, 0x8aa4a8, false);
            mark(im, &["..w..", ".www.", "..w..", "w.w.w", ".www."], &[('w', 0xf4ead0)], 12)
        }
        "netloft" => {
            house(im, 12, 5, 5, 0x7c7470, 0xd08a68, false);
            mark(im, &["ww.w", ".www", "ww.w"], &[('w', 0xa8c4c8)], 9)
        }
        "gablehouse" => house(im, 12, 5, 5, 0x6c9084, 0xf0e4c8, true),
        "bakery" => {
            house(im, 14, 6, 5, 0xc08a48, 0xf4e2c0, false);
            awning(im, 12, 5, 0xc86850);
            mark(im, &[".www.", "wbwbw"], &[('w', 0xf8dca0), ('b', 0x8c5c34)], 10)
        }
        "ruin" if wide < 14 => narrow(im, 8, 0x8c8478, 0xb8ac98),
        "ruin" => {
            house(im, 13, 5, 5, 0x8c8478, 0xb8ac98, false);
            im.rect(cx - 4, base - 9, 3, 2, INK);
            im.rect(cx + 3, base - 8, 2, 2, INK);
            im.line(cx - 2, base - 4, cx + 2, base - 1, rgb(0xd8c8a8))
        }
        "plot" => {
            let (x0, x1, y0) = (cx - wide / 2, cx + wide / 2, base - 8);
            for x in (x0..x1).step_by(3) {
                im.set(x, y0, INK);
                im.set(x, base, INK)
            }
            for y in (y0..base).step_by(3) {
                im.set(x0, y, INK);
                im.set(x1, y, INK)
            }
        }
        "bandstand" => {
            let t = Img::text(
                &[
                    ".....#.....",
                    "...##g##...",
                    ".##ggggg##.",
                    "###########",
                    ".#.#...#.#.",
                    ".#.#...#.#.",
                    "###########",
                    ".#wwwwwww#.",
                    "..#######..",
                ],
                &[('#', INK), ('g', 0x6c9084), ('w', 0xe4dccc)],
            );
            im.blit(&t, cx - 5, base - 9)
        }
        "postoffice" => narrow(im, 9, 0x64746c, 0xc88468),
        "florist" => {
            house(im, 12, 5, 5, 0x6c8a74, 0xf0e8d8, true);
            mark(im, &[".w.", "wyw", ".w."], &[('w', 0xf4ead0), ('y', 0xe8b430)], 9)
        }
        "tent" => {
            let t = Img::text(
                &["....#....", "...#c#...", "...#c#...", "..#ccd#..", ".#cc#dd#.", ".#c###d#.", "#cc###dd#"],
                &[('#', INK), ('c', 0xe4d0a0), ('d', 0xb89c6c)],
            );
            im.blit(&t, cx - 4, base - 7)
        }
        "lodge" => house(im, 9, 5, 4, 0x7c6c60, 0xc8bca4, false),
        "hulk" => {
            let t = Img::text(
                &[
                    "........#........",
                    "........#w.......",
                    "........#ww......",
                    "##......#........",
                    "#bb#....#.....###",
                    "#bbb#########bb#.",
                    "#bbbbbbbbbdbbbb#.",
                    ".#bbbbbbbddbbb#..",
                    "..############...",
                ],
                &[('#', INK), ('w', 0xe4dcc4), ('b', 0x9c8468), ('d', 0x4c3e38)],
            );
            im.blit(&t, cx - 8, base - 9)
        }
        "lamphouse" => house(im, 12, 5, 4, 0x5a8078, 0xd8ccb8, false),
        "fountain" => {
            im.ell(cx as f32 + 0.5, base as f32 - 2.0, 4.5, 3.2, INK);
            im.ell(cx as f32 + 0.5, base as f32 - 2.4, 3.5, 2.2, rgb(0xa8ccd0));
            im.rect(cx, base - 7, 1, 5, INK);
            im.set(cx - 1, base - 7, rgb(0xe8f0f0));
            im.set(cx + 1, base - 7, rgb(0xe8f0f0))
        }
        "ship" => {
            let t = Img::text(
                &[
                    "......#........",
                    "......#w...#...",
                    ".....w#ww..#w..",
                    "....ww#www.#ww.",
                    "...www#www.#ww.",
                    "......#....#...",
                    "###############",
                    "#bbbbbbbbbbbbb#",
                    ".#rrrrrrrrrrr#.",
                    "..###########..",
                ],
                &[('#', INK), ('w', 0xf4ead0), ('b', 0x7a949c), ('r', 0xb4584c)],
            );
            im.blit(&t, cx - 7, base - 10)
        }
        "manor" => {
            house(im, 25, 8, 6, 0x6c7888, 0xe8dcc4, true);
            for a in [-11, 9] {
                mark_tower(im, cx + a, base)
            }
        }
        "stilthouse" => {
            house(im, 13, 5, 5, 0xb09860, 0x8c8478, true);
            for x in [-6, -2, 2, 6] {
                im.rect(cx + x, base, 1, 3, INK)
            }
        }
        "reedhouse" => house(im, 14, 6, 5, 0xd0a458, 0xf4ead4, true),
        "raisehouse" => {
            house(im, 14, 6, 5, 0xb89c68, 0xdccfae, false);
            // poles and a plank, while the builders are in
            for x in [-8, 8] {
                im.rect(cx + x, base - 12, 1, 12, rgb(0x8c5c34))
            }
            im.rect(cx - 8, base - 6, 17, 1, rgb(0x8c5c34))
        }
        "mudhouse" => {
            house(im, 13, 5, 5, 0x9c8c64, 0xb0a488, false);
            // nobody has lit those windows for thirty years
            for x in [-4, 3] {
                im.rect(cx + x, base - 3, 2, 2, INK)
            }
        }
        "mudchapel" | "raisechapel" | "reedchapel" => mark(im, &CHAPEL, &TOWER, 14),
        "sunkroof" => mark(
            im,
            &["...#####...", "..#lllll#..", ".#rrrrrrr#.", "#rrrrrrrrr#", "###########"],
            &[('#', 0x4a3a30), ('r', 0xa89468), ('l', 0xc4b084)],
            5,
        ),
        "steeple" => mark(im, &CHAPEL[..9], &TOWER, 9),
        "fenbell" => mark(im, &["#####", ".#y#.", "#yyy#", "#####"], &[('#', 0x4a3a30), ('y', 0xd0a048)], 4),
        "beachhut" => house(im, 17, 6, 5, 0x6ca0a0, 0xe0c898, false),
        "witchhut" => house(im, 15, 6, 9, 0x7c6484, 0xc8b498, true),
        "listening" => {
            im.ell(cx as f32, base as f32 - 9.0, 10.0, 8.0, INK);
            im.ell(cx as f32, base as f32 - 9.0, 9.0, 7.0, rgb(0xb8a684));
            im.rect(cx - 12, base - 8, 25, 8, INK);
            im.rect(cx - 11, base - 7, 23, 6, rgb(0xd0c09c));
            im.rect(cx - 1, base - 5, 3, 5, INK)
        }
        "hermitage" => house(im, 15, 6, 5, 0xa08860, 0xc4b8a4, false),
        "lantern_tower" => {
            im.ell(cx as f32 + 0.5, base as f32 - 1.0, 7.0, 2.6, INK);
            im.ell(cx as f32 + 0.5, base as f32 - 1.6, 6.0, 1.8, rgb(0xb8ac98));
            for j in 0..13 {
                let h = 4 - j / 6;
                im.rect(cx - h, base - 2 - j, h * 2 + 1, 1, INK);
                im.rect(cx - h + 1, base - 2 - j, h * 2 - 1, 1, rgb(0xe8dcc0));
                im.rect(cx + h - 2, base - 2 - j, 2, 1, rgb(0xb09c80))
            }
            im.rect(cx - 4, base - 15, 9, 1, INK);
            im.rect(cx - 3, base - 20, 7, 5, INK);
            im.rect(cx - 2, base - 19, 5, 4, rgb(if lit { 0xf8d468 } else { 0x9cb0b0 }));
            im.rect(cx, base - 19, 1, 4, INK);
            for j in 0..4 {
                im.rect(cx - 4 + j, base - 20 - j, 9 - j * 2, 1, INK);
                if j < 3 {
                    im.rect(cx - 3 + j, base - 20 - j, 7 - j * 2, 1, rgb(0x6c9084))
                }
            }
            im.rect(cx, base - 5, 1, 3, INK);
            im.set(cx, base - 10, INK);
        }
        "mine_gate" => {
            im.ell(cx as f32 + 0.5, base as f32 - 3.0, 9.0, 9.0, INK);
            im.ell(cx as f32 + 0.5, base as f32 - 3.0, 8.0, 8.0, rgb(0xa89c88));
            im.ell(cx as f32 + 0.5, base as f32 - 2.0, 5.0, 6.5, INK);
            im.rect(cx - 9, base, 20, 7, im.get(cx, base + 7));
            im.rect(cx - 5, base - 8, 11, 2, rgb(0xa87c50));
            im.rect(cx - 5, base - 7, 2, 7, rgb(0xa87c50));
            im.rect(cx + 4, base - 7, 2, 7, rgb(0x8c6844))
        }
        "flame_shrine" | "vesper_shrine" => {
            im.rect(cx - 6, base - 3, 13, 3, INK);
            im.rect(cx - 5, base - 3, 11, 2, rgb(0xc8bca8));
            for a in [-5, 3] {
                im.rect(cx + a, base - 11, 3, 8, INK);
                im.rect(cx + a + 1, base - 11, 1, 8, rgb(0xe0d4c0))
            }
            im.rect(cx - 6, base - 13, 13, 3, INK);
            im.rect(cx - 5, base - 12, 11, 1, rgb(0xd8ccb8));
            im.rect(cx - 1, base - 8, 3, 4, rgb(0xe8a848));
            im.set(cx, base - 9, rgb(0xf8dc80));
            im.set(cx, base - 6, rgb(0xf8f0c0));
        }
        "stall" => {
            im.rect(cx - 4, base - 6, 9, 6, INK);
            im.rect(cx - 3, base - 3, 7, 2, rgb(0xc49858));
            for i in 0..7 {
                im.rect(cx - 3 + i, base - 6, 1, 3, rgb(if i % 2 == 0 { 0xb85c4c } else { 0xf0e2c4 }))
            }
        }
        "umbrella" => {
            im.ell(cx as f32, base as f32 - 4.0, 4.0, 3.0, INK);
            im.ell(cx as f32, base as f32 - 4.2, 3.0, 2.0, rgb(0xb8685c));
            im.set(cx, base - 5, rgb(0xf0e2c4));
            im.rect(cx, base - 2, 1, 3, INK)
        }
        "boat" | "rowboat" => {
            let t = Img::text(
                if kind == "boat" {
                    &["....#....", "...w#r...", "..ww#rr..", ".www#rrr.", "....#....", "#########", "#bbbbbbb#", ".#######."]
                } else {
                    &["#######", "#bbbbb#", ".#####."]
                },
                &[('#', INK), ('w', 0xf4ead0), ('r', 0xc87858), ('b', 0xa87c50)],
            );
            im.blit(&t, cx - t.w / 2, base - t.h)
        }
        "well" => {
            let t = Img::text(
                &["..###..", ".#rrr#.", "#######", ".#...#.", ".#####.", ".#ggg#.", "..###.."],
                &[('#', INK), ('r', 0xb4584c), ('g', 0xb8b0a0)],
            );
            im.blit(&t, cx - 3, base - 7)
        }
        "telescope" => {
            im.line(cx - 3, base - 3, cx + 3, base - 7, INK);
            im.line(cx, base - 5, cx - 2, base, INK);
            im.line(cx, base - 5, cx + 2, base, INK)
        }
        "standing_stone" | "searock" | "boulder" | "memorial" => {
            im.ell(cx as f32, base as f32 - 2.0, 3.0, 3.2, INK);
            im.ell(cx as f32, base as f32 - 2.2, 2.0, 2.2, rgb(0xb4aa98))
        }
        "grave" => {
            im.rect(cx - 1, base - 5, 3, 4, INK);
            im.set(cx, base - 4, rgb(0xd0c8b8));
            im.set(cx, base - 3, rgb(0xb4aa98))
        }
        "crypt" => {
            im.rect(cx - 4, base - 6, 9, 6, INK);
            im.rect(cx - 3, base - 5, 7, 4, rgb(0xc4baa8));
            im.rect(cx, base - 4, 1, 3, INK)
        }
        "shipbin" | "board" => {
            im.rect(cx - 3, base - 5, 7, 5, INK);
            im.rect(cx - 2, base - 4, 5, 3, rgb(0xc49858))
        }
        "railv" => im.rect(cx, base - 4, 1, 4, mix(INK, rgb(0xa87c50), 0.5)),
        "rail" | "picket" => im.rect(cx - wide / 2, base - 2, wide.max(3), 1, mix(INK, rgb(0xa87c50), 0.5)),
        "tallgrass" | "beachgrass" => {
            ink(im, cx - 1, base - 2, 0.35);
            ink(im, cx, base - 1, 0.35);
            ink(im, cx + 1, base - 2, 0.35)
        }
        "vegbed" | "herbbed" => {
            im.rect(cx - 4, base - 3, 8, 3, rgb(0xb89468));
            for i in 0..3 {
                im.rect(cx - 3 + i * 3, base - 3, 1, 2, rgb(0x6c8848))
            }
        }
        _ => {}
    }
}

/// A pin for where you are.
/// A card with the look of one area on it, for the little chart of them all.
pub fn card(id: MapId) -> Img {
    let (ground, rows): (u32, &[&str]) = match id {
        MapId::Mountain => (
            0xc8bca4,
            &[
                "......#..........",
                ".....#w#....#....",
                "....#www#..#w#...",
                "...#ggwgd##wgw#..",
                "..#gggggdd#ggdd#.",
                ".#ggggggddd#gddd#",
                "#gggggggdddd#dddd",
                "#################",
            ],
        ),
        MapId::Farm => (
            0xb4bc80,
            &[
                "...#####.........",
                "..#rrrrr#........",
                ".#rrrrrrr#.b.b.b.",
                ".#########.l.l.l.",
                "..#wywyw#..b.b.b.",
                "..#wwbww#..l.l.l.",
                "..#######.........",
            ],
        ),
        MapId::Hill => (
            0xb4bc80,
            &[
                "......#######....",
                ".....#l.l.s.l#...",
                "...####.###s####.",
                "...#.l.l.l.s.l.l#",
                ".#######.###s####",
                ".#l.l.l.l.l.s.l.l",
                "##############s##",
            ],
        ),
        MapId::Town => (
            0xd8c89c,
            &[
                "..........#####..",
                "..#####..#ttttt#.",
                ".#rrrrr#.#######.",
                "#########.#wywy#.",
                ".#wywyw#..#wwww#.",
                ".#wwbww#..#wbyw#.",
                ".#######..######.",
            ],
        ),
        MapId::Forest => (
            0xa4b078,
            &[
                "...###.....###...",
                "..#lle#...#lle#..",
                ".#lleee#.#lleee#.",
                ".#leeeE###leeeE#.",
                "..#eeE#lee##eE#..",
                "...#b##eeE#.b#...",
                "....b..#b#..b....",
            ],
        ),
        MapId::Beach => (
            0xe4cc98,
            &[
                "......#####......",
                ".....#rwrwr#.....",
                "....#rrwrwrr#....",
                "....####b####....",
                "........b........",
                "ssss....b...ssss.",
                "sSSsssssssssSSsss",
                "SSSSssSSSSssSSSSS",
            ],
        ),
        MapId::Cove => (
            0x94b4b8,
            &[
                ".....#...........",
                "....#g#.....#....",
                "....#gd#...#g#...",
                "...#ggd#...#gd#..",
                "...#gggd#.#ggd#..",
                "..#ggggd#.#gggd#.",
                ".s########s#####s",
                "ss..sss..sss..ss.",
            ],
        ),
        MapId::Hush => (
            0xa8a890,
            &[
                "....#########....",
                "...#ggggggggd#...",
                "...#gg#####gd#...",
                "...#g#.....#d#...",
                "...#g#.....#d#...",
                "...#g#.....#d#...",
                "..####.....####..",
            ],
        ),
        _ => (
            0x94b4b8,
            &[
                "b......####......",
                "b.b...#tttt#...b.",
                "l.b..#tttttt#..b.",
                "l.l..########.bl.",
                "l.l...#wyyw#..bl.",
                "l.ls..#wwww#.sll.",
                "ssss..######.ssss",
            ],
        ),
    };
    let mut im = Img::new(23, 15);
    for y in 0..15 {
        for x in 0..23 {
            let edge = x == 0 || y == 0 || x == 22 || y == 14;
            if !((x == 0 || x == 22) && (y == 0 || y == 14)) {
                let c = tone(rgb(ground), (cloud(x as f32 / 4.0, y as f32 / 4.0, id as u32) - 0.5) * 0.7);
                im.set(x, y, if edge { rgb(0x8c7450) } else { c })
            }
        }
    }
    let t = Img::text(
        rows,
        &[
            ('#', INK),
            ('w', 0xf4ead4),
            ('g', 0xb4aca0),
            ('d', 0x8c8478),
            ('r', 0xb4584c),
            ('t', 0xc8a058),
            ('y', 0xe8b850),
            ('b', 0x7a5438),
            ('l', 0x8ca05c),
            ('e', 0x748c50),
            ('E', 0x5c7444),
            ('s', 0x7ca0a8),
            ('S', 0x648c98),
        ],
    );
    im.blit(&t, 3, 13 - t.h);
    im
}

pub fn pin() -> Img {
    Img::text(
        &["..###..", ".#hrr#.", "#hrwrr#", "#rwwwd#", "#rrwrd#", ".#rrd#.", ".#rrd#.", "..#r#..", "..#d#..", "...#..."],
        &[('#', 0x3c2420), ('h', 0xf0a08c), ('r', 0xc8483c), ('d', 0x94302c), ('w', 0xf8ecd0)],
    )
}
