//! Tools at work, a moment at a time.
use crate::*;

/// On the farm, `at` ticks after the button went down on the `blow`th go. The hoe and the can are held for their `tier`.
pub fn swing(key: &'static str, tier: u8, dir: Dir, blow: usize, at: usize) -> Rig {
    let mut r = Rig::world(0, 9, 10.0).at(MapId::Farm, 46, 28, dir);
    let (dx, dy) = dir.v();
    let t = (46 + dx, 28 + dy);
    let w = &mut r.g.w;
    for (x, y) in (40..53).flat_map(|x| (22..35).map(move |y| (x, y))) {
        w.remove(MapId::Farm, x, y);
    }
    match key {
        "axe" => w.put(MapId::Farm, t.0, t.1, Obj::Tree { kind: 0, stage: 4, hp: 40, fruit: 0, age: 40 }),
        "pick" => w.put(MapId::Farm, t.0, t.1, Obj::Rock { kind: 0, hp: 60 }),
        "scythe" => {
            for k in -1..2 {
                w.put(MapId::Farm, t.0 + dy * k, t.1 + dx * k, Obj::Grass(0))
            }
        }
        "can" => {
            for (x, y) in sim::player::charge_area(tier, t, dir) {
                w.soil.insert((x, y), Default::default());
            }
        }
        _ => {}
    }
    w.p.tiers.insert(key.into(), tier);
    w.p.inv[0] = Some(Stack::new(sim::data::it(key), 1));
    w.p.sel = 0;
    r.settle();
    let hold = if matches!(key, "hoe" | "can") { 28 * tier as usize } else { 0 };
    for n in 0..blow {
        r.i.press(Act::Use);
        r.run(1 + hold);
        r.i.release(Act::Use);
        r.run(if n + 1 == blow { at } else { 45 })
    }
    r
}

/// Every tool, each way, frame by frame.
pub fn sheet() -> Img {
    let (w, h) = (80, 84);
    let ats = [4, 9, 12, 14, 18, 23];
    let rows = [("axe", 1, 0), ("axe", 3, 2), ("pick", 3, 4), ("hoe", 1, 1), ("scythe", 1, 0), ("can", 1, 0)];
    let mut o = Img::new(w * 18, h * rows.len() as i32);
    for (j, (key, blow, tier)) in rows.into_iter().enumerate() {
        for (d, dir) in [Dir::Right, Dir::Down, Dir::Up].into_iter().enumerate() {
            for (i, at) in ats.into_iter().enumerate() {
                let im = swing(key, tier, dir, blow, at).picture();
                for (x, y) in (0..w).flat_map(|x| (0..h).map(move |y| (x, y))) {
                    let c = im.get(im.w / 2 + (x - w / 2) * 3, im.h / 2 + (y - h / 2 - 4) * 3);
                    o.set((d * 6 + i) as i32 * w + x, j as i32 * h + y, c)
                }
            }
        }
    }
    o
}

/// Work in the field with the button held, frame by frame: a row for each job, going right, down and up.
pub fn field() -> Img {
    let (w, h) = (96, 72);
    let ats = [2, 5, 8, 11, 15, 19, 24, 30];
    let jobs = [("hoe", Act::Use), ("tomato_seeds", Act::Use), ("can", Act::Use), ("pepper", Act::Interact), ("corn", Act::Walk)];
    let ways = [(Dir::Right, Act::Right), (Dir::Down, Act::Down), (Dir::Up, Act::Up)];
    let mut o = Img::new(w * ats.len() as i32, h * (jobs.len() * ways.len()) as i32);
    for (j, (job, act)) in jobs.into_iter().enumerate() {
        for (d, (dir, go)) in ways.into_iter().enumerate() {
            let mut r = Rig::world(1, 9, 10.0).at(MapId::Farm, 45, 25, dir);
            let g = &mut r.g.w;
            for (x, y) in (41..53).flat_map(|x| (19..34).map(move |y| (x, y))) {
                g.remove(MapId::Farm, x, y);
                if job != "hoe" && (x == 45 || y == 25) && (x, y) != (45, 25) {
                    let mut s = Soil::default();
                    let (kind, stage) = match job {
                        "can" => ("melon", 2),
                        _ => (job, 9),
                    };
                    if job != "tomato_seeds" {
                        s.crop = Some(Crop { item: it(kind), stage, day: 0, regrowing: false, dead: false })
                    }
                    g.soil.insert((x, y), s);
                }
            }
            g.p.inv[0] = Some(Stack::new(it(if matches!(job, "pepper" | "corn") { "hoe" } else { job }), 9));
            g.p.sel = 0;
            r.settle();
            r.i.press(act);
            if act != Act::Interact {
                r.i.press(go)
            }
            let mut n = 0;
            for (i, at) in ats.into_iter().enumerate() {
                r.run(at - n);
                n = at;
                let im = r.picture();
                for (x, y) in (0..w).flat_map(|x| (0..h).map(move |y| (x, y))) {
                    let c = im.get(im.w / 2 + (x - w / 2) * 3, im.h / 2 + (y - h / 2) * 3);
                    o.set(i as i32 * w + x, (j * ways.len() + d) as i32 * h + y, c)
                }
            }
        }
    }
    o
}

/// Everything the neighbours do on their feet: a second and a half of each, from the side and from the front.
pub fn works() -> Img {
    use art::{chars, life};
    use sim::life::Doing::*;
    let all = [
        Hammer, Saw, Chop, Dig, Knead, Serve, Stir, Cook, Weave, Dust, Sweep, Coil, Net, Fish, Water, Rake, Gather, Feed, Paint,
        Pipe, Keys, Skim, Catch, Kite, Pray, Spyglass, Cheer, Warm,
    ];
    let (w, h, n) = (56, 66, 12);
    let mut o = Img::new(w * n * 2, h * all.len() as i32);
    o.px.fill(0xff88b060);
    for (j, d) in all.into_iter().enumerate() {
        let l = &sim::data::DATA.npcs[j % sim::data::DATA.npcs.len()].look;
        for (f, dir) in [Dir::Right, Dir::Down].into_iter().enumerate() {
            for i in 0..n {
                let a = life::act(d, dir, false, 60.0 * 7.5 + i as f32 / 8.0);
                let (x, y) = ((f as i32 * n + i) * w + 20, (j as i32 + 1) * h - 6);
                let top = y - life::shoulder(l, false) - a.lift;
                let mut bits: Vec<(i32, Img, i32, i32)> = a
                    .items
                    .iter()
                    .map(|it| {
                        let s = life::tool(it.kind, it.f);
                        let at = (x + it.x - s.w / 2, top + it.y - s.h / 2);
                        (it.z, s, at.0, at.1)
                    })
                    .collect();
                bits.push((0, chars::sprite(l, a.dir, a.pose), x - 16 + chars::set_back(a.dir, a.pose), y - 45 - a.lift));
                bits.sort_by_key(|b| b.0);
                for (_, s, x, y) in bits {
                    o.blit(&s, x, y)
                }
            }
        }
    }
    o
}
