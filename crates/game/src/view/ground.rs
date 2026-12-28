//! What lies flat: water, tilled soil and the marker on the tile being aimed at.
use super::*;

impl View {
    /// Water and lava, and the fish in it, under the baked ground.
    pub(super) fn liquid(&self, w: &World, c: &mut Dc, f: &mut Frame, season: usize, t: f32) {
        let (id, m) = (w.p.map, w.map(w.p.map));
        let (cx, cy) = (c.cx, c.cy);
        let (x0, y0) = (cx.div_euclid(16).max(0), cy.div_euclid(16).max(0));
        let (x1, y1) = (((cx + f.w) / 16).min(m.w - 1), ((cy + f.h) / 16).min(m.h - 1));
        let wf = (t * 2.6) as u32 % 8;
        for y in y0..=y1 {
            for x in x0..=x1 {
                // shorelines wander off the grid, so the bake says where water shows
                let g = match self.wet[(y * m.w + x) as usize] {
                    0 => continue,
                    1 => G::Water,
                    _ => G::Lava,
                };
                let kind = if g == G::Lava {
                    3
                } else if id == MapId::Mine {
                    2
                } else if id == MapId::Beach || id == MapId::Town && x > 80 {
                    1
                } else if season == 3 {
                    4
                } else {
                    0
                };
                let s = c.get("liq", &[kind, wf], || art::terrain::liquid(kind as u8, wf as u8));
                let s = Sp { x: s.x + (x % 4) as i16 * 16, y: s.y + (y % 4) as i16 * 16, w: 16, h: 16 };
                f.world.push(quad(s, x * 16 - cx, y * 16 - cy));
                if g == G::Lava && (x + y) % 3 == 0 {
                    c.light(x * 16 + 8, y * 16 + 8, 40, 0xff7030, 120)
                }
            }
        }
        for s in &w.shadows {
            let (sx, sy) = (s.x as i32, s.y as i32);
            if !c.seen(sx - 12, sy - 12, 24, 24) {
                continue;
            }
            let a = ((s.a.rem_euclid(TAU) / TAU * 16.0).round() as u32) % 16;
            let wag = (t * 5.0 + s.x) as u32 % 2;
            let sp = c.get("fshadow", &[s.size as u32, a, wag], || fish_shadow(s.size, a, wag));
            f.world.push(quad(sp, sx - 12 - cx, sy - 12 - cy));
        }
    }
    /// Tilled soil and what grows in it.
    pub(super) fn field(w: &World, c: &mut Dc, ticks: u32) {
        let has = |x: i32, y: i32| w.soil.contains_key(&(x, y));
        for (&(x, y), s) in &w.soil {
            if !c.seen(x * 16 - 16, y * 16 - 32, 48, 64) {
                continue;
            }
            const ROUND: [(i32, i32); 8] = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];
            let mut near = 0u32;
            for (i, (dx, dy)) in ROUND.iter().enumerate() {
                near |= (has(x + dx, y + dy) as u32) << i
            }
            // a corner only shows between two sides that are tilled
            for i in [1, 3, 5, 7] {
                if near >> (i - 1) & 1 == 0 || near >> ((i + 1) % 8) & 1 == 0 {
                    near &= !(1 << i)
                }
            }
            let mut dry = 0u32;
            if s.water {
                for i in 0..4 {
                    let (dx, dy) = ROUND[i * 2];
                    dry |= (w.soil.get(&(x + dx, y + dy)).is_some_and(|n| !n.water) as u32) << i
                }
            }
            let cell = (x.rem_euclid(2) + y.rem_euclid(2) * 2) as u32;
            let sp = c.get("soil", &[near, s.water as u32, dry, cell, s.fert.is_some() as u32], || {
                art::props::soil(near as u8, s.water, dry as u8, cell as u8, s.fert.is_some())
            });
            c.push(-31000, quad(sp, x * 16, y * 16));
            if let Some(cr) = &s.crop {
                let d = cr.def();
                let stage = if cr.regrowing { d.stages.len() - 1 } else { cr.stage as usize };
                let look = hash(x, y, 41) % art::crops::LOOKS;
                let sp = c.get("crop", &[cr.item.0 as u32, stage as u32, cr.ripe() as u32, cr.dead as u32, look], || {
                    art::crops::crop(&d.form, d.item.key(), stage, d.stages.len(), cr.ripe(), cr.dead, d.a, d.b, look)
                });
                let near =
                    (w.p.x - x as f32 * 16.0 - 8.0).abs() < 10.0 && (w.p.y - y as f32 * 16.0 - 10.0).abs() < 8.0 && w.p.moving;
                let sway = if near {
                    (ticks % 2) as i32 * 2 - 1
                } else if stage > 1 && (ticks / 6 + x as u32) % 5 == 0 {
                    1
                } else {
                    0
                };
                c.push(y * 16 + 13, quad(sp, x * 16 - 2 + sway, y * 16 + 11 - 32));
            }
        }
    }
    /// The tile the player is aiming at, and what a sprinkler there would reach.
    pub(super) fn marker(w: &World, c: &mut Dc, (tx, ty): (i32, i32), good: bool) {
        let id = w.p.map;
        let sp = c.get("target", &[good as u32], || {
            let mut im = Img::new(16, 16);
            let k = if good { 0xe0fff0b0 } else { 0x80ffffff };
            for (x, y, a, b) in [(0, 0, 1, 1), (15, 0, -1, 1), (0, 15, 1, -1), (15, 15, -1, -1)] {
                for i in 0..5 {
                    im.set(x + a * i, y, k);
                    im.set(x, y + b * i, k)
                }
            }
            im
        });
        c.push(-29000, quad(sp, tx * 16, ty * 16));
        // which tiles this sprinkler would reach, or the one already standing there does
        let held = w.p.held().filter(|_| id == MapId::Farm).map(|s| s.id.key()).filter(|k| k.starts_with("sprinkler"));
        let there = match w.obj(id, tx, ty) {
            Some(Obj::Machine { id, .. }) if id.key().starts_with("sprinkler") => Some(id.key()),
            _ => None,
        };
        if let Some(k) = there.or(held) {
            let sp = c.get("reach", &[], || {
                let mut im = Img::new(16, 16);
                for i in 1..15 {
                    for j in 1..15 {
                        let edge = i == 1 || j == 1 || i == 14 || j == 14;
                        im.set(i, j, if edge { 0x90f0e0b8 } else { 0x40e8d098 })
                    }
                }
                im
            });
            for (x, y) in sim::farm::sprinkled(k, (tx, ty)) {
                c.push(-29500, quad(sp, x * 16, y * 16))
            }
        }
    }
}
