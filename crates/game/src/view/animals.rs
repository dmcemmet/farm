//! Pets, livestock, monsters and the small wild things.
use super::*;

impl View {
    pub(super) fn pets(&mut self, w: &World, c: &mut Dc, t: f32) {
        let id = w.p.map;
        for (i, a) in w.animals.iter().enumerate() {
            if a.map != Some(id) {
                continue;
            }
            let (x, y) = (a.x as i32, a.y as i32);
            if !c.seen(x - 20, y - 30, 40, 36) {
                continue;
            }
            if a.moving {
                self.stir = true
            }
            let f = if a.eating > 0.0 {
                4
            } else if a.moving {
                (t * 6.0) as u32 % 4
            } else {
                0
            };
            let k = sim::farm::ANIMALS.iter().position(|k| k.id == a.kind).unwrap_or(0) as u32;
            let left = a.dir == Dir::Left;
            let d = if left { Dir::Right } else { a.dir };
            let sp = c.get("pet", &[k, a.coat as u32, !a.adult() as u32, d as u32, f], || {
                art::critters::animal(&a.kind, a.coat, !a.adult(), d, f as u8)
            });
            c.shadow(x, y, if a.k().barn { 22 } else { 12 });
            c.push(y, quad(sp, x - 16, y - 26).flip(left));
            if a.ready && a.adult() && a.k().barn {
                let b = c.get("item", &[it(a.k().product).0 as u32], || art::items::icon(it(a.k().product)));
                let bb = c.get("bubble", &[], || bubble(20, 22));
                let u = ((t * 1.6) as u32 / 2 % 2) as i32;
                c.push(y + 40, quad(bb, x - 10, y - 50 - u));
                c.push(y + 40, quad(b, x - 8, y - 49 - u))
            }
            if let Some(e) = self.emotes.iter().find(|e| e.0 == 1000 + i) {
                emote(c, e.1, x, y - 42)
            }
        }
    }
    pub(super) fn monsters(&mut self, m: &sim::mine::Mine, c: &mut Dc, t: f32) {
        for q in &m.mons {
            let (x, y) = (q.x as i32, q.y as i32);
            if !c.seen(x - 40, y - 76, 80, 80) {
                continue;
            }
            self.busy = true;
            let k = q.k();
            let boss = k.ai == Ai::Boss;
            let f = if k.ai == Ai::Ambush && q.state == 0 { 9 } else { ((t * 6.0 + q.anim) as u32) % 4 };
            let sp = c.get("mon", &[q.kind as u32, f], || art::critters::monster(k.id, f as u8));
            let (w, h) = (sp.w as i32, sp.h as i32);
            if f != 9 {
                c.shadow(x, y, if boss { 44 } else { 16 })
            }
            let fly = if matches!(k.ai, Ai::Fly) || matches!(k.ai, Ai::Shade) { 8 } else { 0 };
            let base = quad(sp, x - w / 2, y - h + 3 - q.z as i32 - fly).flip(q.vx < -1.0 && !boss);
            if q.dead {
                let a = (q.flash * 500.0).clamp(0.0, 200.0) as u32;
                c.push(y, base.flat(a << 24 | 0xffffff))
            } else {
                c.push(y, base);
                if q.flash > 0.0 {
                    c.push(y, base.flat(0xe0ffffff))
                }
                if q.hp < q.max && !boss {
                    let wh = c.a.white;
                    c.push(y + 60, quad(wh, x - 9, y + 3).size(18, 3).flat(0xff201028));
                    c.push(y + 60, quad(wh, x - 8, y + 4).size((16 * q.hp / q.max).max(1), 1).flat(0xfff05858))
                }
            }
            if matches!(k.id, "ember" | "magslime" | "cinderbat") {
                c.light(x, y - 10, 36, 0xff8040, 150)
            }
            if matches!(k.id, "crab" | "bonelamp" | "jelly") {
                c.light(x, y - 12, 34, k.col.1, 130)
            }
        }
        for s in &m.shots {
            self.busy = true;
            let (x, y) = (s.x as i32, s.y as i32);
            let sp = c.get("shot", &[s.col, (t * 8.0) as u32 % 2], || {
                let mut im = Img::new(10, 10);
                let r = if (t * 8.0) as u32 % 2 == 0 { 4.0 } else { 3.4 };
                im.ell(4.5, 4.5, r, r, rgb(s.col));
                im.ell(4.0, 4.0, 2.0, 2.0, rgb(0xffffff));
                im.outline();
                im
            });
            c.push(y + 10, quad(sp, x - 5, y - 5));
            c.light(x, y, 28, s.col, 170);
        }
    }
    pub(super) fn critters(&mut self, w: &World, c: &mut Dc, t: f32, season: usize, dusk: bool) {
        let id = w.p.map;
        if !id.outdoor() || w.raining() {
            return;
        }
        let m = w.map(id);
        let wt = (t * 8.0).floor() / 8.0;
        // butterflies by day, fireflies and moths after dark
        let n = if season == 3 {
            if dusk {
                6
            } else {
                0
            }
        } else {
            22
        };
        for i in 0..n {
            let (hx, hy) = (hf(i, 1, 91) * m.w as f32 * 16.0, hf(i, 2, 91) * m.h as f32 * 16.0);
            let a = wt * (0.3 + hf(i, 3, 91) * 0.4) + i as f32;
            let (x, y) = ((hx + a.sin() * 34.0 + (a * 2.3).sin() * 9.0) as i32, (hy + (a * 1.7).cos() * 18.0) as i32);
            if !c.seen(x - 8, y - 8, 16, 16) {
                continue;
            }
            if dusk {
                if (wt * 1.5 + i as f32 * 1.3).sin() > -0.2 && season != 3 {
                    let wh = c.a.white;
                    c.push(15000, quad(wh, x, y).size(2, 2).flat(0xfff0ffa0));
                    c.light(x, y, 14, 0xe0ff80, 150)
                }
            } else {
                let f = (wt * 8.0) as u32 % 2 + (i as u32 % 3) * 2;
                let sp = c.get("amb", &[0, f], || art::critters::ambient("butterfly", f as u8));
                c.push(15000, quad(sp, x, y));
            }
        }
        // sparrows that take off when approached
        for i in 0..14 {
            let (x, y) = ((hf(i, 5, 93 + w.day) * m.w as f32 * 16.0) as i32, (hf(i, 6, 93 + w.day) * m.h as f32 * 16.0) as i32);
            if m.is_solid(x / 16, y / 16) || m.at(x / 16, y / 16) == G::Water || dusk {
                continue;
            }
            let d = ((w.p.x - x as f32).powi(2) + (w.p.y - y as f32).powi(2)).sqrt();
            if d < 44.0 || !c.seen(x - 8, y - 60, 16, 70) {
                continue;
            }
            let hop = ((wt * 2.0) as u32 + i as u32) % 7 == 0;
            let fly = if d < 74.0 { (74.0 - d) as i32 * 2 } else { 0 };
            let f = if fly > 0 { (wt * 8.0) as u32 % 2 } else { (((wt * 1.5) as u32 + i as u32) % 3 == 0) as u32 };
            let sp = c.get("amb", &[1, f], || art::critters::ambient("bird", f as u8));
            c.push(if fly > 0 { 16000 } else { y }, quad(sp, x + fly, y - 8 - fly - hop as i32 * 2).flip(i % 2 == 0 && fly == 0));
        }
    }
}
