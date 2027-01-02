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
                } else if id.sea(x, y) {
                    1
                } else if id == MapId::Fen {
                    5 + (season == 3) as u32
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
        for &(x, y) in w.holes.iter().filter(|_| id == MapId::Fen) {
            let s = c.get("icehole", &[wf / 2], || art::terrain::ice_hole(wf as u8 / 2));
            f.world.push(quad(s, x * 16 - 2 - cx, y * 16 - 2 - cy))
        }
        for s in w.shadows.iter().filter(|_| !w.frozen(id)) {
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
    pub(super) fn field(&self, w: &World, c: &mut Dc, ticks: u32) {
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
            let lay = |c: &mut Dc, water: bool, dry: u32, part: f32| {
                let sp = c.get("soil", &[near, water as u32, dry, cell, s.fert.is_some() as u32], || {
                    art::props::soil(near as u8, water, dry as u8, cell as u8, s.fert.is_some())
                });
                c.push(-31000, quad(sp, x * 16, y * 16).tint((part.clamp(0.0, 1.0) * 255.0) as u32 * 0x100_0000 | 0xff_ffff))
            };
            // water soaks in, and turned sod shows through the grass
            let (soaks, turned) = (self.since((x, y), Stir::Wet), self.since((x, y), Stir::Tilled));
            if let Some(t) = soaks.filter(|_| s.water) {
                lay(c, false, 0, 1.0);
                lay(c, true, dry, t / 0.4)
            } else if s.wild > 0 {
                // the ground it was cut from shows through again
                lay(c, s.water, dry, [1.0, 0.94, 0.78, 0.5][s.wild.min(3) as usize]);
                let (v, season) = (hash(x, y, 23) % 6, w.season());
                let sp = c.get("overgrown", &[s.wild as u32, season as u32, v], || art::props::overgrown(s.wild, season, v));
                c.push(-30900, quad(sp, x * 16, y * 16 - 4))
            } else {
                lay(c, s.water, dry, turned.map_or(1.0, |t| 0.45 + t / 0.12))
            }
            if let Some(cr) = &s.crop {
                let d = cr.def();
                let stage = if cr.regrowing { d.stages.len() - 1 } else { cr.stage as usize };
                let look = hash(x, y, 41) % art::crops::LOOKS;
                let sp = c.get("crop", &[cr.item.0 as u32, stage as u32, cr.ripe() as u32, cr.dead as u32, look], || {
                    art::crops::crop(&d.form, d.item.key(), stage, d.stages.len(), cr.ripe(), cr.dead, d.a, d.b, look)
                });
                let pose = self.stance((x, y));
                // the wind goes over the field in a wave
                let wind = (stage > 1 && (ticks / 6 + x as u32) % 5 == 0) as i32;
                let h = (sp.h as f32 * pose.tall).round() as i32;
                let foot = y * 16 + 11 - 32 + sp.h as i32;
                let q = quad(sp, x * 16 - 2, foot - h).size(sp.w as i32, h).lean(pose.lean + wind);
                c.push(y * 16 + 13, q);
                // you can be seen among tall ones
                if (w.p.x - x as f32 * 16.0 - 8.0).abs() < 20.0 && (0.0..40.0).contains(&(y as f32 * 16.0 + 16.0 - w.p.y)) {
                    c.leaves(101, 26)
                }
                // now and then the light catches something ready to be picked
                let turn = ticks + hash(x, y, 7) % 56;
                if cr.ripe() && turn % 56 < 4 {
                    let h = hash(x, y, turn / 56);
                    let (a, b) = (x * 16 + 4 + (h % 9) as i32, y * 16 - 1 + (h / 16 % 8) as i32);
                    let far = [0, 1, 2, 1][(turn % 56) as usize];
                    let wh = c.a.white;
                    c.push(y * 16 + 14, quad(wh, a - far, b).size(far * 2 + 1, 1).flat(0xe0fff4c8));
                    c.push(y * 16 + 14, quad(wh, a, b - far).size(1, far * 2 + 1).flat(0xe0fff4c8))
                }
            }
        }
    }
    /// The tile the player is aiming at, and what a sprinkler there would reach.
    pub(super) fn marker(w: &World, c: &mut Dc, (tx, ty): (i32, i32), mark: Mark) {
        let id = w.p.map;
        let sp = c.get("target", &[mark as u32], || {
            let mut im = Img::new(16, 16);
            if mark == Mark::Hover {
                for (x, y) in (0..16).flat_map(|x| (0..16).map(move |y| (x, y))) {
                    let (a, b) = (x.min(15 - x), y.min(15 - y));
                    match a.min(b) {
                        0 if a + b > 1 => im.set(x, y, 0x78fff8e0),
                        0 => {}
                        _ => im.set(x, y, 0x1cfff8e0),
                    }
                }
                return im;
            }
            let k = if mark == Mark::Place { 0xe0fff0b0 } else { 0x80ffffff };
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
