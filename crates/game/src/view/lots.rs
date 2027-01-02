//! The buildings you've placed yourself, and the outline of one you're about to.
use super::*;
use sim::farm::Design;

/// A building held over the ground: which, where its corner would be, and what Bram would say to it.
pub struct Lay {
    pub what: &'static Design,
    pub at: (i32, i32),
    pub ok: Result<(), &'static str>,
    /// What that answer depends on.
    asked: ((i32, i32), (i32, i32), i32),
}

impl View {
    /// Work out where the plan in hand would go, when there is one.
    pub fn lay_out(&mut self, w: &World, aim: Option<(f32, f32)>) {
        let Some(d) = w.plan_in_hand().filter(|_| w.p.map == MapId::Farm) else {
            self.lay = None;
            return;
        };
        let at = w.plot_lay(d, aim);
        let asked = (at, w.p.tile(), w.min as i32);
        if self.lay.as_ref().is_none_or(|l| l.asked != asked || l.what.id != d.id) {
            self.lay = Some(Lay { what: d, at, ok: w.plot_fits(d, at), asked })
        }
    }
    /// The buildings you have chosen a place for, finished or pegged out.
    pub(super) fn lots(&mut self, w: &World, c: &mut Dc, season: usize, lit: bool, dusk: bool, t: f32) {
        for (d, (x, y), done) in w.plotted() {
            let foot = (y + d.h) * 16;
            if d.id == "fishpond" {
                let f = [0, 1, 2, 3, 2, 1][(t * 2.0) as usize % 6] * (season != 3 && done) as u32;
                let sp = c.get("pond", &[season as u32, done as u32, f], || art::build::pond(season, !done, f));
                c.push(-26000, quad(sp, x * 16, y * 16));
                if done && season != 3 {
                    self.shoal(w, c, (x, y), t)
                }
                continue;
            }
            if !done {
                let sp = c.get("raising", &[key(d.id, &[]) as u32, season as u32], || {
                    art::ruin::raising(d.id, 0, season, false, false).unwrap()
                });
                c.stand(sp, x, y, d.w, d.h, foot - 2, 0xffff_ffff);
                continue;
            }
            let sp = c.get("bld", &[key(d.id, &[]) as u32, 0, season as u32, lit as u32], || {
                art::build::building(d.id, 0, season, lit).unwrap().0
            });
            c.stand(sp, x, y, d.w, d.h, foot - 2, 0xffff_ffff);
            if lit {
                let (h, glass) = (art::build::height(d.id).unwrap(), d.id == "greenhouse");
                for (lx, ly) in c.a_lights(d.id, 0, season) {
                    let (r, a) = if glass { (64, 120) } else { (30, if dusk { 150 } else { 50 }) };
                    c.light(x * 16 - 8 + lx, foot - h + ly, r, 0xffc060, a)
                }
            }
        }
    }
    /// The fish in the pond, going round.
    fn shoal(&self, w: &World, c: &mut Dc, (x, y): (i32, i32), t: f32) {
        let n = w.plots.get("fishpond").map_or(0, |p| (p.n + p.spare).min(8));
        for i in 0..n {
            let way = if i % 3 == 0 { -1.0 } else { 1.0 };
            let a = t * (0.22 + hf(i as i32, 1, 401) * 0.2) * way + i as f32 * 2.4;
            let (rx, ry) = (12.0 + hf(i as i32, 2, 401) * 9.0, 7.0 + hf(i as i32, 3, 401) * 6.0);
            let (fx, fy) = (x * 16 + 40 + (a.cos() * rx) as i32, y * 16 + 34 + (a.sin() * ry) as i32);
            let head = (a.cos() * ry * way).atan2(-a.sin() * rx * way);
            let turn = ((head.rem_euclid(TAU) / TAU * 16.0).round() as u32) % 16;
            let wag = (t * 4.0) as u32 % 2;
            let sp = c.get("fshadow", &[0, turn, wag], || fish_shadow(0, turn, wag));
            c.push(-25990, quad(sp, fx - 12, fy - 12).tint(0xb0ff_ffff))
        }
    }
    /// The plan laid over the ground: squares where it would stand, and the building itself, half there.
    pub(super) fn ghost(&self, c: &mut Dc, season: usize) {
        let Some(l) = &self.lay else { return };
        let (d, (x, y)) = (l.what, l.at);
        let sp = c.get("plotsquare", &[l.ok.is_ok() as u32], || {
            let (edge, fill) = if l.ok.is_ok() { (0xc0d8f0a0, 0x50a8d868) } else { (0xc0f0a088, 0x58d85848) };
            let mut im = Img::new(16, 16);
            for (a, b) in (0..16).flat_map(|a| (0..16).map(move |b| (a, b))) {
                im.set(a, b, if a == 0 || b == 0 || a == 15 || b == 15 { edge } else { fill })
            }
            im
        });
        for (a, b) in (x..x + d.w).flat_map(|a| (y..y + d.h).map(move |b| (a, b))) {
            c.push(-25000, quad(sp, a * 16, b * 16))
        }
        let tint = if l.ok.is_ok() { 0x98ff_ffff } else { 0x70ff_a090 };
        if d.id == "fishpond" {
            let sp = c.get("pond", &[season as u32, 1, 0], || art::build::pond(season, false, 0));
            c.push(-24990, quad(sp, x * 16, y * 16).tint(tint));
            return;
        }
        let sp = c.get("bld", &[key(d.id, &[]) as u32, 0, season as u32, 0], || {
            art::build::building(d.id, 0, season, false).unwrap().0
        });
        c.push((y + d.h) * 16 - 2, quad(sp, x * 16 - 8, (y + d.h) * 16 - sp.h as i32).tint(tint))
    }
}
