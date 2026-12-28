//! Pets, livestock, monsters and the small wild things.
use super::*;

impl View {
    /// Where an animal sorts: at the back of its own row when it stands in anything that grows, so the leaves close in front of it.
    fn among(w: &World, x: i32, y: i32) -> i32 {
        let (id, ty) = (w.p.map, y.div_euclid(16));
        let leafy = |tx: i32| {
            matches!(w.obj(id, tx, ty), Some(Obj::Grass(_) | Obj::Weed(_) | Obj::Forage(_) | Obj::Tree { .. }))
                || id == MapId::Farm && w.soil.get(&(tx, ty)).is_some_and(|s| s.crop.is_some())
        };
        let plant = |k: &str| {
            matches!(k, "tallgrass" | "beachgrass" | "fern" | "wildflowers" | "bush" | "hydrangea" | "flowerbed" | "reeds")
        };
        let (a, b) = ((x - 11).div_euclid(16), (x + 11).div_euclid(16));
        let grown = (a..=b).any(leafy)
            || w.map(id).props.iter().any(|p| p.x <= b && p.x + p.w > a && p.y <= ty && p.y + p.h > ty && plant(&p.kind));
        if grown {
            ty * 16
        } else {
            y
        }
    }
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
            c.push(Self::among(w, x, y), quad(sp, x - 16, y - 26).flip(left));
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
        // now and then somebody is at the birdbath when you arrive
        for p in m.props.iter().filter(|p| p.kind == "birdbath" && !dusk) {
            let h = hash(p.x, p.y, 97 + self.visit as u32);
            let (x, y) = (p.x * 16 + p.w * 8, (p.y + p.h) * 16);
            if h % 5 > 1 || !c.seen(x - 60, y - 120, 200, 130) {
                continue;
            }
            let near = (w.p.x - x as f32).powi(2) + (w.p.y - y as f32).powi(2) < 46.0f32.powi(2);
            let gone = match self.flown.iter().find(|f| f.0 == (p.x, p.y)) {
                Some(f) => t - f.1,
                None if near => {
                    self.flown.push(((p.x, p.y), t));
                    0.0
                }
                None => -1.0,
            };
            if gone > 1.8 {
                continue;
            }
            let left = h / 5 % 2 == 0;
            let (f, dx, dy) = if gone >= 0.0 {
                self.busy = true;
                (3 + (t * 12.0) as u32 % 2, (gone * 70.0) as i32, (gone * 26.0 + gone * gone * 22.0) as i32)
            } else {
                let beat = (wt * 1.4) as u32 + h % 9;
                ([0, 0, 1, 0, 2, 2, 0, 1, 2][beat as usize % 9], 0, 0)
            };
            let sp = c.get("bather", &[h / 10 % 3, f], || art::critters::bather(h / 10 % 3, f));
            let side = if left { -1 } else { 1 };
            c.push(if gone >= 0.0 { 16000 } else { y + 1 }, quad(sp, x - 8 - side * 5 + side * dx, y - 35 - dy).flip(left));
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
