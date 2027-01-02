//! Brushes for laying out a map.
use super::*;

impl Map {
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, g: G) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, g);
            }
        }
    }

    /// A round patch with an uneven edge.
    pub fn blob(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, g: G) {
        for y in cy - ry - 1..=cy + ry + 1 {
            for x in cx - rx - 1..=cx + rx + 1 {
                let (dx, dy) = ((x - cx) as f32 / rx as f32, (y - cy) as f32 / ry as f32);
                let wob = (hash2(x / 2, y / 2, 7) % 100) as f32 / 500.0;
                if dx * dx + dy * dy <= 1.0 + wob - 0.1 {
                    self.set(x, y, g);
                }
            }
        }
    }

    /// Polyline of the given width.
    pub fn path(&mut self, pts: &[(i32, i32)], w: i32, g: G) {
        // roads on the farm and in the town run dead straight, which leaves square plots to build on
        let bent = if matches!(self.id, Farm | Town) && g != G::Water { pts.to_vec() } else { wander(pts, g) };
        let pts = &bent[..];
        for p in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (p[0], p[1]);
            let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
            for i in 0..=n {
                let x = x0 + (x1 - x0) * i / n;
                let y = y0 + (y1 - y0) * i / n;
                self.rect(x - (w - 1) / 2, y - (w - 1) / 2, w, w, g);
            }
        }
    }

    /// Puts up a piece of scenery with its top left corner here, and hands it back so that it can be changed.
    pub fn prop(&mut self, kind: &str, x: i32, y: i32, w: i32, h: i32, solid: bool) -> &mut Prop {
        if solid {
            for j in y..y + h {
                for i in x..x + w {
                    if self.inside(i, j) {
                        let k = (j * self.w + i) as usize;
                        self.solid[k] = true;
                        self.low[k] = kind.starts_with("rail");
                    }
                }
            }
        }
        let var = hash2(x, y, 99) % 1000;
        self.props.push(Prop { kind: kind.into(), x, y, w, h, solid, var, suite: 0 });
        self.props.last_mut().unwrap()
    }

    /// Where the builders stand at each job.
    pub(super) fn building_sites<'a>(&mut self, sites: impl Iterator<Item = &'a crate::works::Site>) {
        for s in sites {
            let (x, y) = s.sign;
            self.spot(&format!("work_{}_a", s.id), x - 1, y + 1);
            self.spot(&format!("work_{}_b", s.id), x + 1, y + 1);
        }
    }

    pub fn spot(&mut self, n: &str, x: i32, y: i32) {
        self.spots.insert(n.into(), (x, y));
    }

    /// Building with a door on the bottom row leading to an interior.
    pub(super) fn building(&mut self, kind: &str, x: i32, y: i32, w: i32, h: i32, door: i32, to: MapId) {
        self.prop(kind, x, y, w, h, true);
        let (dx, dy) = (x + door, y + h - 1);
        let k = (dy * self.w + dx) as usize;
        self.solid[k] = false;
        let (ix, iy) = interior_entry(to);
        self.warps.push(Warp { x: dx, y: dy, to, tx: ix, ty: iy });
        self.spot(&format!("door_{}", to.key()), dx, dy + 1);
    }

    /// Double doors: the tile right of a door leads the same way.
    pub(super) fn second_leaf(&mut self, x: i32, y: i32) {
        let to = self.warps.iter().find(|w| (w.x, w.y) == (x - 1, y)).cloned();
        self.solid[(y * self.w + x) as usize] = false;
        self.warps.extend(to.map(|w| Warp { x, ..w }))
    }

    /// The graveyard: sixteen tiles by eleven inside its railings, with a roofed gate in the middle of the south side
    /// and the Quills' vault at the head of the path.
    pub(super) fn graveyard(&mut self, x: i32, y: i32) {
        self.rect(x, y, 16, 11, G::Grass);
        self.rect(x + 7, y + 3, 2, 8, G::Dirt);
        for i in 0..16 {
            self.prop("railing", x + i, y, 1, 1, true);
        }
        for i in (0..6).chain(10..16) {
            self.prop("railing", x + i, y + 10, 1, 1, true);
        }
        for j in 1..10 {
            self.prop("hedge", x, y + j, 1, 1, true);
            self.prop("hedge", x + 15, y + j, 1, 1, true);
        }
        self.prop("lychgate", x + 6, y + 10, 4, 1, false);
        for i in [6, 9] {
            self.solid[((y + 10) * self.w + x + i) as usize] = true
        }
        // side by side, two and two, with room to walk between
        for (i, (gx, gy)) in [
            (5, 4),
            (3, 4),
            (1, 1),
            (12, 1),
            (3, 1),
            (10, 4),
            (1, 7),
            (1, 4),
            (14, 1),
            (3, 7),
            (12, 4),
            (14, 4),
            (12, 7),
            (10, 7),
            (14, 7),
        ]
        .into_iter()
        .enumerate()
        {
            self.prop("grave", x + gx, y + gy, 1, 2, true).var = i as u32
        }
        self.prop("keeper", x + 5, y + 8, 2, 1, true);
        self.building("crypt", x + 6, y + 1, 3, 2, 1, Crypt);
    }

    /// A belt of trees and brambles too thick to push through, two tiles deep, along a line.
    pub(super) fn thicket(&mut self, pts: &[(i32, i32)]) {
        for k in pts.windows(2) {
            let ((ax, ay), (bx, by)) = (k[0], k[1]);
            let n = (bx - ax).abs().max((by - ay).abs()).max(1);
            for i in 0..=n {
                let (x, y) = (ax + (bx - ax) * i / n, ay + (by - ay) * i / n);
                for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (x, y) = (x + a, y + b);
                    // whoever set out the toadstools kept a way open between them
                    let way = outdoors::TRAIL.windows(2).any(|t| {
                        (0..=10).any(|i| {
                            let at = |a: i32, b: i32| a as f32 + (b - a) as f32 * i as f32 / 10.0;
                            (at(t[0].0, t[1].0) - x as f32).abs() < 1.6 && (at(t[0].1, t[1].1) - y as f32).abs() < 1.6
                        })
                    });
                    let clear = !way && matches!(self.at(x, y), G::Grass | G::Meadow) && !self.is_solid(x, y);
                    if !clear {
                        continue;
                    }
                    let kind = match hash2(x, y, 57) % 7 {
                        0 | 1 if a == 0 => "bigtree",
                        2 => "fern",
                        _ => "bush",
                    };
                    self.prop(kind, x, y, 1, 1, true);
                }
            }
        }
    }

    /// Woods all the way round, too thick to walk through: trees here and there, and scrub between them.
    pub(super) fn border(&mut self, kind: &str, under: &str, thick: i32) {
        // one trunk to a block of tiles, somewhere in it, so that they never line up; palms need more room
        let b = if kind == "palm" { 3 } else { 2 };
        let trunk = |x: i32, y: i32| {
            let h = hash2(x.div_euclid(b), y.div_euclid(b), 51) as i32;
            (h % b, h / 7 % b) == (x.rem_euclid(b), y.rem_euclid(b))
        };
        // rows past the edge of the map hide where it stops: down there you only see their crowns
        const PAST: i32 = 3;
        for y in -1..self.h + PAST {
            for x in -1..self.w + 1 {
                let green = |m: &Map, x: i32, y: i32| matches!(m.at(x, y), G::Grass | G::Meadow);
                if !self.inside(x, y) {
                    let (ex, ey) = (x.clamp(0, self.w - 1), y.clamp(0, self.h - 1));
                    let clear = (-1..=1).all(|d| green(self, (ex + d).clamp(0, self.w - 1), ey));
                    if clear && (trunk(x, y) || y >= self.h && hash2(x, y, 52) % 4 == 0) {
                        self.prop(kind, x, y, 1, 1, false);
                    }
                    continue;
                }
                let d = x.min(y).min(self.w - 1 - x).min(self.h - 1 - y);
                let t = thick + (hash2(x / 3, y / 3, 5) % 2) as i32;
                if d >= t || !green(self, x, y) || self.is_solid(x, y) {
                    continue;
                }
                if trunk(x, y) {
                    self.prop(kind, x, y, 1, 1, true);
                } else if hash2(x, y, 53) % 5
                    < if kind == "palm" {
                        2
                    } else if d + 1 >= t {
                        5
                    } else {
                        2
                    }
                {
                    let k = match hash2(x, y, 54) % 6 {
                        0 => "rocks",
                        1 | 2 if kind != "palm" => "fern",
                        _ => under,
                    };
                    self.prop(k, x, y, 1, 1, true);
                } else {
                    let k = (y * self.w + x) as usize;
                    self.solid[k] = true
                }
            }
        }
    }

    /// Water further than `reach` from a bank is too deep to stand in, except along the `shoals`.
    pub(super) fn sound(&mut self, reach: i32, shoals: &[&[(i32, i32)]]) {
        let near = -reach..=reach;
        let bank = |g: G| !matches!(g, G::Water | G::Plank | G::Void | G::Cliff | G::Cobble);
        let shelf: Vec<(i32, i32)> = shoals
            .iter()
            .flat_map(|s| s.windows(2))
            .flat_map(|k| (0..=8).map(move |i| (k[0].0 + (k[1].0 - k[0].0) * i / 8, k[0].1 + (k[1].1 - k[0].1) * i / 8)))
            .collect();
        self.deep = (0..self.w * self.h)
            .map(|i| {
                let (x, y) = (i % self.w, i / self.w);
                self.at(x, y) == G::Water
                    && !near.clone().any(|a| near.clone().any(|b| bank(self.at(x + a, y + b))))
                    && !shelf.iter().any(|s| (s.0 - x).abs() <= 1 && (s.1 - y).abs() <= 1)
            })
            .collect()
    }

    /// Makes a strip along the edge lead to another map, tile for tile, so that you come out where you went in.
    pub(super) fn exit(
        &mut self,
        xs: std::ops::RangeInclusive<i32>,
        ys: std::ops::RangeInclusive<i32>,
        to: MapId,
        tx: i32,
        ty: i32,
    ) {
        let (x0, y0) = (*xs.start(), *ys.start());
        let horiz = xs.end() - xs.start() > ys.end() - ys.start();
        for y in ys {
            for x in xs.clone() {
                let (ax, ay) = if horiz { (tx + x - x0, ty) } else { (tx, ty + y - y0) };
                self.warps.push(Warp { x, y, to, tx: ax, ty: ay });
            }
        }
    }

    /// Wherever nobody can walk to from here stops being wild.
    pub(super) fn tame_pockets(&mut self, from: (i32, i32)) {
        let mut seen = vec![false; self.wild.len()];
        let mut todo = vec![from];
        while let Some((x, y)) = todo.pop() {
            if !self.inside(x, y) || self.is_solid(x, y) || self.is_deep(x, y) {
                continue;
            }
            if !std::mem::replace(&mut seen[(y * self.w + x) as usize], true) {
                todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)])
            }
        }
        for (w, s) in self.wild.iter_mut().zip(seen) {
            *w &= s
        }
    }
    /// Lets wild things grow in this part, wherever the ground allows and no path is near.
    pub(super) fn mark_wild(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for j in y..y + h {
            for i in x..x + w {
                if self.inside(i, j) {
                    let near_path =
                        (-1..=1).any(|a| (-1..=1).any(|b| matches!(self.at(i + a, j + b), G::Dirt | G::Cobble | G::Plank)));
                    let k = (j * self.w + i) as usize;
                    let ok = matches!(self.g[k], G::Grass | G::Meadow | G::Rock | G::Sand);
                    self.wild[k] = ok && !near_path && !self.solid[k];
                }
            }
        }
    }

    /// Place set dressing, but only where it blocks neither a road, a door nor a meeting place.
    pub(super) fn dress(&mut self, kind: &str, x: i32, y: i32, w: i32, h: i32, solid: bool) -> bool {
        // only shore things grow out of sand and stone
        let leafy = matches!(kind, "wildflowers" | "flowers" | "tallgrass" | "fern" | "bush" | "hydrangea");
        let bare = leafy && !self.verdant(x, y);
        if bare && !solid {
            return false;
        }
        let (kind, w) = if bare { ("rocks", 1) } else { (kind, w) };
        let gap = solid as i32;
        for ty in y - gap..y + h + gap {
            for tx in x - gap..x + w + gap {
                let own = tx >= x && ty >= y && tx < x + w && ty < y + h;
                if !self.inside(tx, ty) || own && self.is_solid(tx, ty) {
                    return false;
                }
                if own && !matches!(self.at(tx, ty), G::Grass | G::Meadow | G::Sand | G::Rock) {
                    return false;
                }
                if solid
                    && (matches!(self.at(tx, ty), G::Plank)
                        || self.warp_at(tx, ty).is_some()
                        || self.spots.values().any(|s| (s.0 - tx).abs() < 2 && (s.1 - ty).abs() < 2))
                {
                    return false;
                }
            }
        }
        if self.props.iter().any(|p| x < p.x + p.w && x + w > p.x && y < p.y + p.h && y + h > p.y) {
            return false;
        }
        self.prop(kind, x, y, w, h, solid);
        for ty in y..y + h {
            for tx in x..x + w {
                let k = (ty * self.w + tx) as usize;
                self.wild[k] = false
            }
        }
        true
    }

    /// Groves, shrubs and rocks in the empty parts. `kinds` are (name, width, solid, weight).
    pub(super) fn landscape(&mut self, seed: u32, one_in: u32, kinds: &[(&str, i32, bool, u32)]) {
        let total: u32 = kinds.iter().map(|k| k.3).sum();
        for y in 2..self.h - 2 {
            for x in 2..self.w - 2 {
                // clumpy: some neighbourhoods are thick, others open
                let thick = hash2(x / 7, y / 6, seed) % 3;
                if hash2(x, y, seed + 1) % (one_in * (1 + thick * 2)) != 0 {
                    continue;
                }
                let mut r = hash2(x, y, seed + 2) % total;
                for k in kinds {
                    if r < k.3 {
                        self.dress(k.0, x, y, k.1, 1, k.2);
                        break;
                    }
                    r -= k.3
                }
            }
        }
    }

    /// No tree stands in rock, sand or a road, or with its roots over the edge of one: it moves to the nearest soil, or
    /// makes way for a bush.
    pub(super) fn root_trees(&mut self) {
        let bad = |p: &Prop| p.kind.ends_with("tree") && p.kind != "palmtree";
        for i in 0..self.props.len() {
            let (x, y, w) = (self.props[i].x, self.props[i].y, self.props[i].w);
            if !bad(&self.props[i]) || !self.inside(x, y) || (x..x + w).all(|x| self.verdant(x, y)) {
                continue;
            }
            for a in x..x + w {
                let k = (y * self.w + a) as usize;
                self.solid[k] = false
            }
            let free = |m: &Map, a: i32, b: i32| {
                (a..a + w).all(|a| m.verdant(a, b) && !m.is_solid(a, b) && m.warp_at(a, b).is_none())
                    && m.spots.values().all(|s| (s.0 - a).abs() + (s.1 - b).abs() > 2)
                    && m.props.iter().all(|p| !((a - 1..=a + w).any(|a| p.covers(a, b))))
            };
            let to = (self.props[i].kind != "bigtree")
                .then(|| {
                    (-5..=5)
                        .flat_map(|b| (-5..=5).map(move |a| (x + a, y + b)))
                        .filter(|t| free(self, t.0, t.1))
                        .min_by_key(|t| ((t.0 - x).pow(2) + (t.1 - y).pow(2), t.0, t.1))
                })
                .flatten();
            if let Some((a, b)) = to {
                (self.props[i].x, self.props[i].y) = (a, b);
                for a in a..a + w {
                    let k = (b * self.w + a) as usize;
                    self.solid[k] = true
                }
            } else if matches!(self.at(x, y), G::Grass | G::Meadow) {
                self.props[i].kind = "bush".into();
                let k = (y * self.w + x) as usize;
                self.solid[k] = true
            } else {
                self.props[i].kind.clear()
            }
        }
        self.props.retain(|p| !p.kind.is_empty())
    }

    /// Keep a clear radius around every named spot so neighbours never get walled in.
    pub(super) fn clear_spots(&mut self) {
        let s: Vec<_> = self.spots.values().copied().collect();
        for (sx, sy) in s {
            for y in sy - 2..=sy + 2 {
                for x in sx - 2..=sx + 2 {
                    if self.inside(x, y) {
                        let k = (y * self.w + x) as usize;
                        self.wild[k] = false;
                    }
                }
            }
        }
        // nor does anything take root beside a waterfall
        for p in self.props.clone().iter().filter(|p| p.kind == "waterfall") {
            for y in p.y - 3..p.y + p.h + 7 {
                for x in p.x - 4..p.x + p.w + 4 {
                    if self.inside(x, y) {
                        self.wild[(y * self.w + x) as usize] = false
                    }
                }
            }
        }
    }
}

/// Water everywhere, and trails out in the wilds, bend: long straight stretches become gentle S-bends that still start and end where they should.
pub(super) fn wander(pts: &[(i32, i32)], g: G) -> Vec<(i32, i32)> {
    let mut v = vec![pts[0]];
    for k in pts.windows(2) {
        let ((ax, ay), (bx, by)) = (k[0], k[1]);
        let (dx, dy) = ((bx - ax) as f32, (by - ay) as f32);
        let len = (dx * dx + dy * dy).sqrt();
        if len >= 14.0 && matches!(g, G::Dirt | G::Cobble | G::Water) {
            let n = (len / 2.0) as i32;
            let waves = (len / 17.0).round().max(1.0);
            let amp = if g == G::Cobble { 1.15 } else { 1.7 };
            let side = if hash2(ax, by, 3) % 2 == 0 { 1.0 } else { -1.0 };
            for i in 1..n {
                let t = i as f32 / n as f32;
                let o = (t * TAU * waves / 2.0).sin() * (t * PI).sin().min(0.6) / 0.6 * amp * side;
                v.push(((ax as f32 + dx * t - dy / len * o).round() as i32, (ay as f32 + dy * t + dx / len * o).round() as i32));
            }
        }
        v.push((bx, by));
    }
    v
}
