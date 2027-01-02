//! Particles.
use super::*;

impl View {
    /// React to a particle event from the simulation.
    pub fn fx(&mut self, kind: &str, x: f32, y: f32, season: usize) {
        if self.fight_fx(kind, x, y) {
            return;
        }
        let tile = ((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
        match kind {
            "till" => {
                self.touch(tile, Stir::Tilled);
                self.crumbs(x, y + 2.0, 0x6a4430, 4)
            }
            "wet" => self.touch(tile, Stir::Wet),
            "pick" => {
                self.touch(tile, Stir::Picked);
                self.crumbs(x, y + 3.0, 0x8a5c3c, 3)
            }
            "sow" => {
                self.touch(tile, Stir::Sown);
                // out of the hand and down
                for i in 0..5 {
                    let (a, b, d) = (self.rnd(), self.rnd(), self.rnd());
                    self.bits.push(Bit {
                        x: x + a * 9.0 - 4.5,
                        y: y + b * 6.0 - 2.0,
                        z: 11.0 + d * 4.0,
                        vx: 0.0,
                        vy: 0.0,
                        vz: 14.0,
                        t: i as f32 * -0.018,
                        life: 0.42,
                        col: [0xf0dca8, 0xc89a5c, 0xe0c080][i % 3],
                        size: 1,
                        kind: 0,
                    })
                }
                return;
            }
            _ => {}
        }
        let (n, cols, sp, up, g, life, size): (i32, &[u32], f32, f32, f32, f32, i32) = match kind {
            "splash" => (10, &[0xffffff, 0xb8ecff, 0x68b8f0], 46.0, 90.0, 300.0, 0.5, 2),
            "ripple" => {
                self.bits.push(Bit {
                    x,
                    y,
                    z: 0.0,
                    vx: 0.0,
                    vy: 0.0,
                    vz: 0.0,
                    t: 0.0,
                    life: 0.7,
                    col: 0xffffff,
                    size: 1,
                    kind: 2,
                });
                return;
            }
            "dust" => (6, &[0xe8d8b8, 0xc8b090], 30.0, 20.0, 40.0, 0.35, 2),
            "dirt" | "till" => (8, &[0x8a5c3c, 0xb8845c, 0x6a4430], 34.0, 80.0, 320.0, 0.45, 2),
            "water" | "wet" => (7, &[0x88d0ff, 0xd8f4ff, 0x58a8e8], 22.0, 40.0, 260.0, 0.4, 1),
            "leaf" | "pick" => (8, &[0x68b848, 0x98d868, 0x4a9040], 40.0, 60.0, 180.0, 0.6, 2),
            "wood" => (8, &[0xd8a868, 0x9a6c44, 0xf0d098], 48.0, 80.0, 320.0, 0.5, 2),
            "rock" => (9, &[0xb8b8c8, 0x80808e, 0xe0e0ec], 52.0, 90.0, 340.0, 0.5, 2),
            "treehit" | "treefall" => {
                let c = rgb(art::props::leaf_col(0, season));
                for _ in 0..if kind == "treehit" { 6 } else { 26 } {
                    let (a, b, d) = (self.rnd(), self.rnd(), self.rnd());
                    self.bits.push(Bit {
                        x: x + a * 44.0 - 22.0,
                        y: y + 4.0,
                        z: 20.0 + b * 38.0,
                        vx: d * 20.0 - 10.0,
                        vy: 0.0,
                        vz: -14.0 - a * 14.0,
                        t: 0.0,
                        life: 1.3,
                        col: tone(c, d * 2.0 - 1.0),
                        size: 2,
                        kind: 1,
                    })
                }
                return;
            }
            "sparkle" => (9, &[0xfff8c0, 0xffffff, 0xffd860], 26.0, 34.0, -10.0, 0.7, 1),
            "magic" => (22, &[0xc8a8ff, 0xffffff, 0x88e8ff, 0xffe8a0], 60.0, 50.0, -20.0, 0.9, 2),
            "heart" => {
                for i in 0..3 {
                    let a = self.rnd();
                    self.bits.push(Bit {
                        x: x - 8.0 + i as f32 * 8.0,
                        y,
                        z: 14.0,
                        vx: a * 8.0 - 4.0,
                        vy: 0.0,
                        vz: 20.0,
                        t: i as f32 * -0.12,
                        life: 1.0,
                        col: 0xf05068,
                        size: 1,
                        kind: 3,
                    })
                }
                return;
            }
            _ => (12, &[0xffffff, 0xd8d0e8, 0xa8a0c0], 42.0, 24.0, -8.0, 0.5, 3),
        };
        for _ in 0..n {
            let (a, b, c, d) = (self.rnd() * TAU, self.rnd(), self.rnd(), self.rnd());
            self.bits.push(Bit {
                x,
                y,
                z: 4.0,
                vx: a.cos() * sp * b,
                vy: a.sin() * sp * b * 0.5,
                vz: up * (0.5 + c * 0.5),
                t: 0.0,
                life: life * (0.7 + d * 0.5),
                col: cols[(c * 97.0) as usize % cols.len()],
                size,
                kind: 0,
            });
            if let Some(q) = self.bits.last_mut() {
                if g < 0.0 {
                    q.kind = 4
                }
            }
        }
    }
    /// Moves on everything that flies off, falls or fades, and notes whether anything still moves, which the pace
    /// depends on.
    pub fn tick(&mut self, dt: f32, w: &World) {
        self.stir = false;
        // chimney smoke is slow enough to look right at any rate
        self.tick_plots(dt, w);
        let hand = !self.plots.is_empty() || w.p.stoop > 0.0;
        self.busy =
            hand || self.bits.iter().any(|b| b.kind != 5) || !self.nums.is_empty() || self.shake > 0.0 || self.flash > 0.0;
        self.tick_marks(dt);
        for b in &mut self.bits {
            b.t += dt;
            if b.t < 0.0 {
                continue;
            }
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.z += b.vz * dt;
            if b.kind == 0 {
                b.vz -= 300.0 * dt;
                if b.z < 0.0 {
                    b.z = 0.0;
                    b.vz *= -0.3;
                    b.vx *= 0.5
                }
            }
            if b.kind == 1 {
                b.x += (b.t * 7.0 + b.z).sin() * 14.0 * dt;
                if b.z < 0.0 {
                    b.z = 0.0;
                    b.vz = 0.0
                }
            }
        }
        self.bits.retain(|b| b.t < b.life);
        for n in &mut self.nums {
            n.t += dt
        }
        self.nums.retain(|n| n.t < 0.8);
        for e in &mut self.emotes {
            e.2 -= dt
        }
        self.emotes.retain(|e| e.2 > 0.0);
        self.shake = (self.shake - dt * 2.0).max(0.0);
        self.flash = (self.flash - dt * 2.0).max(0.0);
        let m = w.map(w.p.map);
        // chimney smoke and drifting leaves
        self.leaf_t -= dt;
        if self.leaf_t <= 0.0 && w.p.map.outdoor() {
            self.leaf_t = 0.55;
            let own = w.plotted().filter(|p| p.2 && w.p.map == MapId::Farm);
            let own = own.map(|(d, a, _)| sim::map::Prop {
                kind: d.id.into(),
                x: a.0,
                y: a.1,
                w: d.w,
                h: d.h,
                solid: true,
                var: 0,
                suite: 0,
            });
            for p in own.collect::<Vec<_>>().iter().chain(&m.props) {
                if w.prop_stage(w.p.map, &p.kind) != sim::works::Stage::Done {
                    continue;
                }
                let at = if p.kind == "reedhouse" {
                    art::build::reed_smoke(p.var).map(|(x, y)| (p.x * 16 + p.w * 8 + x, (p.y + p.h) * 16 - y))
                } else {
                    art::build::chimney_at(&p.kind)
                        .zip(art::build::height(&p.kind))
                        .map(|((x, y), high)| (p.x * 16 - 8 + x, (p.y + p.h) * 16 - high + y))
                };
                if let Some((x, y)) = at {
                    let (x, y) = (x as f32, y as f32);
                    if (x - self.cam.0).abs() < 300.0 && (y - self.cam.1).abs() < 200.0 && (w.season() != 1 || w.hour() > 17.0) {
                        let r = self.rnd();
                        self.bits.push(Bit {
                            x,
                            y,
                            z: 0.0,
                            vx: 5.0 + r * 4.0,
                            vy: -13.0,
                            vz: 0.0,
                            t: 0.0,
                            life: 2.4,
                            col: 0xe8e4ec,
                            size: 3,
                            kind: 5,
                        })
                    }
                }
            }
        }
    }
    /// Puffs, ripples, hearts and crumbs.
    pub(super) fn specks(&self, c: &mut Dc) {
        for b in &self.bits {
            if b.t < 0.0 {
                continue;
            }
            let k = b.t / b.life;
            let (x, y) = (b.x as i32, (b.y - b.z) as i32);
            match b.kind {
                2 => {
                    let n = (k * 4.0) as u32;
                    let sp = c.get("ripple", &[n], || {
                        let mut im = Img::new(26, 14);
                        let r = 4.0 + n as f32 * 2.6;
                        for i in 0..60 {
                            let a = i as f32 * 0.105;
                            im.set((13.0 + a.cos() * r) as i32, (7.0 + a.sin() * r * 0.45) as i32, 0xa0ffffff)
                        }
                        im
                    });
                    c.push(-28000, quad(sp, x - 13, y - 9))
                }
                3 => {
                    let sp = c.get("fxheart", &[], || {
                        let mut im = Img::new(9, 8);
                        art::chars::heart(&mut im, 1, 1, 0xf05068);
                        im
                    });
                    c.push(20000, quad(sp, x - 4, y))
                }
                5 => {
                    let n = (k * 4.0) as u32;
                    let sp = c.get("smoke", &[n], || {
                        let mut im = Img::new(12, 12);
                        im.ell(6.0, 6.0, 2.0 + n as f32, 1.8 + n as f32 * 0.9, (0xb0 - n * 0x24) << 24 | 0xf0ecf4);
                        im
                    });
                    c.push(20000, quad(sp, x - 6, y - 6))
                }
                _ => {
                    let w = c.a.white;
                    let s = if k > 0.7 { (b.size - 1).max(1) } else { b.size };
                    let z = b.y as i32 + 12;
                    c.push(z, quad(w, x, y).size(s, s).flat(rgb(b.col)))
                }
            }
        }
    }
    /// Damage and gains, floating up.
    pub(super) fn numbers(&self, a: &mut Atlas, f: &mut Frame) {
        for n in &self.nums {
            let (sx, sy) = self.world_to_ui(f, n.x, n.y - 14.0 - n.t * 26.0);
            let wd = art::font::text_w(&n.text);
            let mut x = sx - wd / 2;
            for ch in n.text.chars() {
                if let Some(g) = art::font::GLYPHS.get(&ch) {
                    let sp = a.get(key("g", &[ch as u32]), || g.clone());
                    for (dx, dy) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                        f.ui.push(quad(sp, x + dx, sy + dy).flat(0xff201028))
                    }
                    f.ui.push(quad(sp, x, sy).flat(rgb(n.col)))
                }
                x += art::font::char_w(ch)
            }
        }
    }
}
