//! Digging out a floor: caverns, warrens of winding passages, lakes, rivers, rifts and halls.
//!
//! Whatever is dug, the whole of it that anything is put on can be walked to from the way in: rivers and rifts get
//! bridges until it can, and a floor that still can't be is dug again. `tests/floors.rs` goes round thousands of them.
use super::*;

/// What a floor is built around.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plan {
    /// One big ragged cave.
    Cavern,
    /// Chambers, and passages that take their time getting from one to the next.
    Warren,
    /// Water (or worse) in the middle, with an island.
    Lake,
    River,
    /// A crack right through the floor. Somebody has put planks across.
    Rift,
    /// A cave with holes in it.
    Pits,
    /// Rooms that were built, once.
    Halls,
}
use Plan::*;

/// How often each stretch of the mine is dug in each way.
const PLANS: [&[(Plan, usize)]; 5] = [
    &[(Cavern, 26), (Warren, 34), (Lake, 14), (Rift, 16), (Pits, 10)],
    &[(Lake, 34), (River, 32), (Warren, 18), (Cavern, 16)],
    &[(Warren, 44), (River, 16), (Rift, 14), (Cavern, 14), (Pits, 12)],
    &[(River, 30), (Rift, 26), (Lake, 14), (Warren, 16), (Pits, 14)],
    &[(Halls, 44), (Rift, 26), (Pits, 12), (Warren, 18)],
];
/// The Underglow is open to the sky of the mountain by this door only.
const OUT: (i32, i32) = (33, 11);
const AROUND: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

type Spot = (i32, i32);

/// Can be walked on, whatever may be lying there.
pub fn firm(m: &Map, x: i32, y: i32) -> bool {
    m.inside(x, y) && matches!(m.at(x, y), G::CaveFloor | G::Plank) && !m.is_solid(x, y)
}

/// How many steps it is to everywhere from one place; -1 where there is no walking.
pub fn steps(m: &Map, from: Spot) -> Vec<i32> {
    let mut d = vec![-1; (m.w * m.h) as usize];
    let mut q = std::collections::VecDeque::from([from]);
    d[(from.1 * m.w + from.0) as usize] = 0;
    while let Some(p) = q.pop_front() {
        let n = d[(p.1 * m.w + p.0) as usize];
        for a in AROUND {
            let t = (p.0 + a.0, p.1 + a.1);
            if firm(m, t.0, t.1) && d[(t.1 * m.w + t.0) as usize] < 0 {
                d[(t.1 * m.w + t.0) as usize] = n + 1;
                q.push_back(t)
            }
        }
    }
    d
}

/// Something could stand here for good without cutting off what is behind it.
pub fn spare(m: &Map, t: Spot) -> bool {
    const RING: [Spot; 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];
    let on: Vec<bool> = RING.iter().map(|a| firm(m, t.0 + a.0, t.1 + a.1)).collect();
    // going round it, the open ground begins once at most; corners don't count by themselves
    let on: Vec<bool> = (0..8).map(|i| on[i] && (i % 2 == 0 || on[(i + 1) % 8] || on[(i + 7) % 8])).collect();
    (0..8).filter(|&i| on[i] && !on[(i + 7) % 8]).count() <= 1
}

/// Digs a floor, and the spot where you come in. It tries until it gets one that can be finished.
pub(crate) fn generate(seed: u64, floor: u32, kind: FloorKind) -> (Map, Spot) {
    for attempt in 0..60 {
        let mut r = Rng::mix(&[seed, floor as u64, attempt, 5]);
        let plan = choose(&mut r, floor, kind);
        if let Some(v) = dig(&mut r, floor, kind, plan) {
            return v;
        }
    }
    // Practically unreachable fallback: one plain chamber.
    let mut m = Map::blank(MapId::Mine, 24, 18, G::CaveWall);
    m.biome = biome(floor);
    m.rect(3, 4, 18, 11, G::CaveFloor);
    finish(&mut m, (12, 4), floor);
    (m, (12, 4))
}

fn choose(r: &mut Rng, floor: u32, kind: FloorKind) -> Plan {
    // nobody wants to look for the last bat in a warren, or for the lift
    if floor == 100 || floor < 3 || matches!(kind, FloorKind::Arena | FloorKind::Lift | FloorKind::Fountain) {
        return Cavern;
    }
    let v = PLANS[biome(floor) as usize];
    let mut n = r.below(v.iter().map(|p| p.1).sum());
    for (p, k) in v {
        if n < *k {
            return *p;
        }
        n -= k
    }
    Cavern
}

/// Dig one the way asked for. None if it came out cramped, or in pieces.
pub fn dig(r: &mut Rng, floor: u32, kind: FloorKind, plan: Plan) -> Option<(Map, Spot)> {
    let small = floor < 3 || matches!(kind, FloorKind::Arena | FloorKind::Lift | FloorKind::Fountain);
    // the first stretch starts close and opens out: a new arm is tired after fifteen stones
    let t = ((floor as f32 - 3.0) / 17.0).clamp(0.0, 1.0);
    let part = |n: i32| (n as f32 * (0.66 + 0.34 * t)).round() as i32;
    let (w, h) = if floor == 100 {
        (27, 20)
    } else if small {
        (30 + r.below(7) as i32, 23 + r.below(5) as i32)
    } else if plan == Warren {
        (part(52 + r.below(11) as i32), part(40 + r.below(9) as i32))
    } else {
        (part(44 + r.below(13) as i32), part(34 + r.below(9) as i32))
    };
    let mut m = Map::blank(MapId::Mine, w, h, G::CaveWall);
    m.biome = biome(floor);
    let hot = m.biome == 3;
    let wet = if hot { G::Lava } else { G::Water };
    match plan {
        _ if floor == 100 => m.blob(13, 10, 11, 7, G::CaveFloor),
        Cavern | Pits => cave(&mut m, r, 0.43),
        Lake | River | Rift => cave(&mut m, r, 0.38),
        Warren => warren(&mut m, r),
        Halls => halls(&mut m, r),
    }
    square_up(&mut m);
    // what runs through it, or lies in it
    match plan {
        Lake => lake(&mut m, r, wet),
        River => stream(&mut m, r, wet, 1.15),
        Rift => stream(&mut m, r, G::Chasm, 1.45),
        Pits => {
            for _ in 0..3 + r.below(4) {
                hole(&mut m, r, G::Chasm, (2, 4), (1, 3))
            }
        }
        _ => {}
    }
    if floor != 100 && !matches!(plan, Lake | River) && r.chance([0.3, 0.8, 0.35, 0.75, 0.2][m.biome as usize]) {
        for _ in 0..1 + r.below(if small { 2 } else { 4 }) {
            hole(&mut m, r, wet, (2, 4), (1, 2))
        }
    }
    square_up(&mut m);
    let least = if floor == 100 || small { 150 } else { 170 + (250.0 * t) as usize };
    join_up(&mut m, r)?;
    // the way in: wall above, room to stand, and as near the top as it comes
    let start = way_in(&m)?;
    let d = steps(&m, start);
    if d.iter().filter(|d| **d >= 0).count() < least {
        return None;
    }
    finish(&mut m, start, floor);
    Some((m, start))
}

/// Ragged caves, the way water would leave them.
fn cave(m: &mut Map, r: &mut Rng, p: f32) {
    let (w, h) = (m.w, m.h);
    for y in 3..h - 2 {
        for x in 2..w - 2 {
            if !r.chance(p) {
                m.set(x, y, G::CaveFloor)
            }
        }
    }
    for k in 0..5 {
        let old = m.g.clone();
        for y in 3..h - 2 {
            for x in 2..w - 2 {
                let near = |d: i32| {
                    (-d..=d)
                        .flat_map(|a| (-d..=d).map(move |b| (a, b)))
                        .filter(|(a, b)| {
                            let (x, y) = (x + a, y + b);
                            x < 0 || y < 0 || x >= w || y >= h || old[(y * w + x) as usize] == G::CaveWall
                        })
                        .count()
                };
                // at first, somewhere wide open gets a pillar
                let wall = near(1) >= 5 || k < 2 && near(2) <= 2;
                m.set(x, y, if wall { G::CaveWall } else { G::CaveFloor });
            }
        }
    }
}

/// From one place to another by no means straight, leaving something behind.
fn wander(m: &mut Map, r: &mut Rng, a: Spot, b: Spot, wide: f32, g: G) {
    let (mut x, mut y) = (a.0 as f32 + 0.5, a.1 as f32 + 0.5);
    let (gx, gy) = (b.0 as f32 + 0.5, b.1 as f32 + 0.5);
    let (mut phase, bend) = (r.f() * std::f32::consts::TAU, 0.9 + r.f() * 0.45);
    for _ in 0..600 {
        let (dx, dy) = (gx - x, gy - y);
        let d = dx.hypot(dy);
        // it settles down as it gets there
        let turn = phase.sin() * bend * (d / 8.0).min(1.0);
        phase += 0.1 + r.f() * 0.14;
        let to = dy.atan2(dx) + turn;
        x = (x + to.cos() * 0.6).clamp(3.5, m.w as f32 - 3.5);
        y = (y + to.sin() * 0.6).clamp(4.5, m.h as f32 - 3.5);
        brush(m, x, y, wide, g);
        if d < 1.0 {
            break;
        }
    }
}
fn brush(m: &mut Map, x: f32, y: f32, wide: f32, g: G) {
    let k = wide.ceil() as i32 + 1;
    for b in -k..=k {
        for a in -k..=k {
            let (tx, ty) = (x as i32 + a, y as i32 + b);
            let (dx, dy) = (tx as f32 + 0.5 - x, ty as f32 + 0.5 - y);
            if dx.hypot(dy) <= wide && tx > 1 && ty > 2 && tx < m.w - 2 && ty < m.h - 2 {
                m.set(tx, ty, g)
            }
        }
    }
}

/// Chambers joined by winding passages.
fn warren(m: &mut Map, r: &mut Rng) {
    let mut rooms: Vec<Spot> = vec![];
    for _ in 0..200 {
        let p = (r.range(7, m.w - 8), r.range(7, m.h - 7));
        if rooms.iter().all(|q| ((q.0 - p.0) as f32).hypot((q.1 - p.1) as f32 * 1.3) > 13.0) {
            rooms.push(p)
        }
        if rooms.len() == 11 {
            break;
        }
    }
    for p in rooms.clone() {
        // two or three overlapping rounds, so that no chamber is an egg
        for _ in 0..2 + r.below(2) {
            let (a, b) = (r.range(-2, 2), r.range(-1, 1));
            m.blob(p.0 + a, p.1 + b, r.range(2, 4), r.range(2, 3), G::CaveFloor)
        }
    }
    // each to the nearest that is already joined on, and then a couple of ways round
    let far = |a: Spot, b: Spot| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
    let mut on = vec![rooms[0]];
    let mut off = rooms[1..].to_vec();
    while !off.is_empty() {
        let (i, j) =
            (0..off.len()).flat_map(|i| (0..on.len()).map(move |j| (i, j))).min_by_key(|(i, j)| far(off[*i], on[*j])).unwrap();
        let p = off.swap_remove(i);
        let wide = 1.02 + r.f() * 0.3;
        wander(m, r, on[j], p, wide, G::CaveFloor);
        on.push(p)
    }
    for _ in 0..3 {
        let (a, b) = (r.pick(&rooms), r.pick(&rooms));
        if a != b {
            wander(m, r, a, b, 1.05, G::CaveFloor)
        }
    }
}

/// Rooms with corners, and passages that turn at right angles.
fn halls(m: &mut Map, r: &mut Rng) {
    let mut rooms: Vec<(i32, i32, i32, i32)> = vec![];
    for _ in 0..300 {
        let (w, h) = (r.range(6, 12), r.range(4, 7));
        let (x, y) = (r.range(3, m.w - w - 3), r.range(5, m.h - h - 3));
        // four rows between them, so that a wall has a face and a top
        if rooms.iter().all(|q| x > q.0 + q.2 + 2 || q.0 > x + w + 2 || y > q.1 + q.3 + 3 || q.1 > y + h + 3) {
            rooms.push((x, y, w, h))
        }
    }
    for q in &rooms {
        m.rect(q.0, q.1, q.2, q.3, G::CaveFloor)
    }
    let mid = |q: &(i32, i32, i32, i32)| (q.0 + q.2 / 2, q.1 + q.3 / 2);
    let lane = |m: &mut Map, a: Spot, b: Spot, first: bool| {
        let c = if first { (b.0, a.1) } else { (a.0, b.1) };
        for (p, q) in [(a, c), (c, b)] {
            m.rect(p.0.min(q.0) - 1, p.1.min(q.1) - 1, (p.0 - q.0).abs() + 2, (p.1 - q.1).abs() + 2, G::CaveFloor)
        }
    };
    let far = |a: Spot, b: Spot| (a.0 - b.0).abs() + (a.1 - b.1).abs();
    let mut off: Vec<Spot> = rooms.iter().map(mid).collect();
    let all = off.clone();
    let mut on = vec![off.remove(0)];
    while !off.is_empty() {
        let (i, j) =
            (0..off.len()).flat_map(|i| (0..on.len()).map(move |j| (i, j))).min_by_key(|(i, j)| far(off[*i], on[*j])).unwrap();
        let p = off.swap_remove(i);
        lane(m, on[j], p, r.chance(0.5));
        on.push(p)
    }
    for _ in 0..2 {
        let (a, b) = (r.pick(&all), r.pick(&all));
        lane(m, a, b, r.chance(0.5))
    }
    // it has been standing empty for a long time
    for _ in 0..m.w / 5 {
        let p = (r.range(4, m.w - 5), r.range(6, m.h - 5));
        if m.at(p.0, p.1) == G::CaveWall && AROUND.iter().any(|a| m.at(p.0 + a.0, p.1 + a.1) == G::CaveFloor) {
            m.blob(p.0, p.1, r.range(1, 3), r.range(1, 2), G::CaveFloor)
        }
    }
}

/// A wall needs a face and a top: nothing thinner than two rows, and no single posts.
fn square_up(m: &mut Map) {
    for _ in 0..3 {
        for y in 3..m.h - 2 {
            for x in 2..m.w - 2 {
                if m.at(x, y) != G::CaveWall {
                    continue;
                }
                let thin = m.at(x, y - 1) != G::CaveWall && m.at(x, y + 1) != G::CaveWall;
                let post = m.at(x - 1, y) != G::CaveWall && m.at(x + 1, y) != G::CaveWall;
                if thin || post {
                    // it is filled with whatever is beside it
                    let g = m.at(x, y + 1);
                    m.set(x, y, if g == G::CaveWall || g == G::Plank { G::CaveFloor } else { g })
                }
            }
        }
    }
}

/// A hole with a rim to walk round on.
fn hole(m: &mut Map, r: &mut Rng, g: G, rx: (i32, i32), ry: (i32, i32)) {
    for _ in 0..12 {
        let (cx, cy) = (r.range(6, m.w - 7), r.range(7, m.h - 6));
        if m.at(cx, cy) != G::CaveFloor {
            continue;
        }
        let (rx, ry) = (r.range(rx.0, rx.1), r.range(ry.0, ry.1));
        let lean = r.f() - 0.5;
        let mut put = vec![];
        for y in cy - ry..=cy + ry {
            for x in cx - rx - 1..=cx + rx + 1 {
                let u = (x - cx) as f32 - (y - cy) as f32 * lean;
                let e = (u / (rx as f32 + 0.5)).powi(2) + ((y - cy) as f32 / (ry as f32 + 0.5)).powi(2);
                let rim = (-1..=1).all(|a| (-1..=1).all(|b| matches!(m.at(x + a, y + b), G::CaveFloor)));
                if e < 1.0 && rim {
                    put.push((x, y))
                }
            }
        }
        if put.len() >= 4 {
            for p in put {
                m.set(p.0, p.1, g)
            }
            return;
        }
    }
}

fn lake(m: &mut Map, r: &mut Rng, g: G) {
    let c = (m.w / 2 + r.range(-4, 4), m.h / 2 + r.range(-1, 3));
    let (rx, ry) = (m.w as f32 * (0.2 + r.f() * 0.07), m.h as f32 * (0.17 + r.f() * 0.07));
    let p = r.f() * 6.0;
    let rim = |x: i32, y: i32, k: f32| {
        let (dx, dy) = ((x - c.0) as f32 / rx, (y - c.1) as f32 / ry);
        let a = dy.atan2(dx);
        dx.hypot(dy) < k * (1.0 + 0.16 * (a * 3.0 + p).sin() + 0.1 * (a * 5.0 + p * 2.0).sin())
    };
    for y in 4..m.h - 3 {
        for x in 3..m.w - 3 {
            // a beach all the way round, and then the water
            if rim(x, y, 1.0) {
                m.set(x, y, g)
            } else if rim(x, y, 1.34) {
                m.set(x, y, G::CaveFloor)
            }
        }
    }
    // somewhere to get to
    let isle = (c.0 + r.range(-3, 3), c.1 + r.range(-1, 1));
    m.blob(isle.0, isle.1, r.range(3, 4), 2, G::CaveFloor)
}

/// From one side to the other. It doesn't mind what is in the way.
fn stream(m: &mut Map, r: &mut Rng, g: G, wide: f32) {
    let across = r.chance(0.6);
    let (a, b) = if across {
        ((3, r.range(m.h / 3, m.h * 2 / 3)), (m.w - 4, r.range(m.h / 3, m.h * 2 / 3)))
    } else {
        ((r.range(m.w / 3, m.w * 2 / 3), 5), (r.range(m.w / 3, m.w * 2 / 3), m.h - 4))
    };
    wander(m, r, a, b, wide, g);
    if g != G::Chasm && r.chance(0.5) {
        // it widens somewhere
        let c = (r.range(m.w / 3, m.w * 2 / 3), r.range(m.h / 3, m.h * 2 / 3));
        let to = if r.chance(0.5) { a } else { b };
        wander(m, r, c, to, wide * 0.9, g);
        brush(m, c.0 as f32, c.1 as f32, 2.6, g)
    }
}

/// Pieces of open ground, biggest first.
fn pieces(m: &Map) -> Vec<Vec<Spot>> {
    let mut seen = vec![false; (m.w * m.h) as usize];
    let mut v = vec![];
    for y in 0..m.h {
        for x in 0..m.w {
            if seen[(y * m.w + x) as usize] || !firm(m, x, y) {
                continue;
            }
            let (mut st, mut all) = (vec![(x, y)], vec![]);
            seen[(y * m.w + x) as usize] = true;
            while let Some(p) = st.pop() {
                all.push(p);
                for a in AROUND {
                    let t = (p.0 + a.0, p.1 + a.1);
                    if firm(m, t.0, t.1) && !std::mem::replace(&mut seen[(t.1 * m.w + t.0) as usize], true) {
                        st.push(t)
                    }
                }
            }
            v.push(all)
        }
    }
    v.sort_by_key(|p| std::cmp::Reverse(p.len()));
    v
}

/// Planks over whatever keeps the big pieces apart, a passage where it is only rock, and the scraps filled in.
fn join_up(m: &mut Map, r: &mut Rng) -> Option<()> {
    for _ in 0..24 {
        let v = pieces(m);
        let main = v.first()?;
        let Some(next) = v.get(1).filter(|p| p.len() >= 12) else { break };
        let id = |p: Spot, k: &Vec<Spot>| k.contains(&p);
        let small: std::collections::HashSet<Spot> = next.iter().copied().collect();
        let big: std::collections::HashSet<Spot> = v.iter().filter(|q| !std::ptr::eq(*q, next)).flatten().copied().collect();
        if let Some(b) = spans(m, 7).into_iter().filter(|b| b.links(&small, &big)).min_by_key(|b| (b.n * 3 + b.off(m), b.at)) {
            b.build(m);
            continue;
        }
        // through the rock, then
        let (a, b) = (next[r.below(next.len())], main[r.below(main.len())]);
        debug_assert!(id(a, next));
        let old = m.g.clone();
        wander(m, r, a, b, 1.05, G::CaveFloor);
        // what was water or nothing at all stays so, and gets its bridge the next time round
        for (i, g) in old.iter().enumerate() {
            if matches!(g, G::Water | G::Lava | G::Chasm | G::Plank) {
                m.g[i] = *g
            }
        }
        square_up(m)
    }
    let v = pieces(m);
    if v.get(1).is_some_and(|p| p.len() >= 12) {
        return None;
    }
    for p in v.iter().skip(1).flatten() {
        m.set(p.0, p.1, G::CaveWall)
    }
    // one more way over, as far as can be from the others
    if r.chance(0.7) {
        let all = spans(m, 6);
        let decks: Vec<Spot> = (0..m.w * m.h).map(|i| (i % m.w, i / m.w)).filter(|p| m.at(p.0, p.1) == G::Plank).collect();
        let away = |b: &Span| decks.iter().map(|p| (p.0 - b.at.0).abs() + (p.1 - b.at.1).abs()).min().unwrap_or(99);
        if let Some(b) = all.iter().max_by_key(|b| (away(b), -b.n)).filter(|b| !decks.is_empty() && away(b) > 9) {
            b.build(m)
        }
    }
    square_up(m);
    // planks with nothing under them are only floor
    for y in 1..m.h - 1 {
        for x in 1..m.w - 1 {
            let deck = |x: i32, y: i32| m.at(x, y) == G::Plank;
            let gap = |x: i32, y: i32| matches!(m.at(x, y), G::Water | G::Lava | G::Chasm);
            if deck(x, y) && !(-2..=2).any(|a| (-2..=2).any(|b| gap(x + a, y + b))) {
                m.set(x, y, G::CaveFloor)
            }
        }
    }
    (pieces(m).len() == 1).then_some(())
}

/// Two planks wide, `n` long, from firm ground to firm ground.
struct Span {
    at: Spot,
    n: i32,
    down: bool,
}
impl Span {
    fn tile(&self, k: i32, side: i32) -> Spot {
        if self.down {
            (self.at.0 + side, self.at.1 + k)
        } else {
            (self.at.0 + k, self.at.1 + side)
        }
    }
    fn links(&self, a: &std::collections::HashSet<Spot>, b: &std::collections::HashSet<Spot>) -> bool {
        let (p, q) = (self.tile(-1, 0), self.tile(self.n, 0));
        a.contains(&p) && b.contains(&q) || a.contains(&q) && b.contains(&p)
    }
    /// How far from the middle of things.
    fn off(&self, m: &Map) -> i32 {
        ((self.at.0 - m.w / 2).abs() + (self.at.1 - m.h / 2).abs()) / 2
    }
    fn build(&self, m: &mut Map) {
        for k in 0..self.n {
            for s in 0..2 {
                let t = self.tile(k, s);
                m.set(t.0, t.1, G::Plank)
            }
        }
    }
}
/// Everywhere that a bridge no longer than that could go.
fn spans(m: &Map, most: i32) -> Vec<Span> {
    let gap = |t: Spot| matches!(m.at(t.0, t.1), G::Water | G::Lava | G::Chasm);
    let mut v = vec![];
    for y in 3..m.h - 3 {
        for x in 2..m.w - 3 {
            for down in [true, false] {
                let b = Span { at: (x, y), n: 0, down };
                let ends = |k: i32| {
                    (0..2).all(|s| {
                        let t = b.tile(k, s);
                        firm(m, t.0, t.1)
                    })
                };
                if !ends(-1) {
                    continue;
                }
                let open = |k: i32| (0..2).all(|s| gap(b.tile(k, s)) || firm(m, b.tile(k, s).0, b.tile(k, s).1));
                let n = (0..=most).find(|k| ends(*k) || !open(*k)).unwrap_or(0);
                if n > 0 && ends(n) && (0..n).all(|k| gap(b.tile(k, 0)) || gap(b.tile(k, 1))) {
                    v.push(Span { n, ..b })
                }
            }
        }
    }
    v
}

fn way_in(m: &Map) -> Option<Spot> {
    for y in 3..m.h - 3 {
        for k in 0..m.w / 2 - 2 {
            for x in [m.w / 2 + k, m.w / 2 - k] {
                let rock = (-1..=1).all(|a| m.at(x + a, y - 1) == G::CaveWall) && m.at(x, y - 2) == G::CaveWall;
                if rock && (-1..=1).all(|a| (0..=1).all(|b| m.at(x + a, y + b) == G::CaveFloor)) {
                    return Some((x, y));
                }
            }
        }
    }
    None
}

fn finish(m: &mut Map, start: Spot, floor: u32) {
    m.warps.push(Warp { x: start.0, y: start.1 - 1, to: MapId::Mountain, tx: OUT.0, ty: OUT.1 });
    m.set(start.0, start.1 - 1, G::CaveFloor);
    m.prop("mineexit", start.0, start.1 - 1, 1, 1, false);
    for i in 0..m.g.len() {
        // you can get over it, but not on foot
        m.low[i] = m.g[i] == G::Chasm
    }
    for y in 1..m.h - 1 {
        for x in 1..m.w - 1 {
            if m.at(x, y) == G::CaveFloor
                && m.at(x, y - 1) == G::CaveWall
                && (x, y - 1) != (start.0, start.1 - 1)
                && hash2(x, y, floor) % 9 == 0
            {
                m.prop("cavelight", x, y - 1, 1, 1, false);
            }
        }
    }
}

/// One to look at.
pub fn dug(seed: u64, floor: u32) -> (Map, Spot) {
    generate(seed, floor, FloorKind::Normal)
}
