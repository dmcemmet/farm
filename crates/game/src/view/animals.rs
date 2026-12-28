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
