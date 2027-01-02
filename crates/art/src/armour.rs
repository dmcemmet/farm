//! Armour, as it lies in the bag. It isn't drawn on whoever is wearing it.
use crate::canvas::*;
use sim::wear::*;

struct Piece {
    id: &'static str,
    a: u32,
    b: u32,
}
fn piece(w: &Wear) -> Piece {
    let (a, b) = match w.id {
        "copper_helm" | "copper_mail" | "copper_boots" => (0xb8683c, 0xe8a878),
        "iron_helm" | "iron_mail" | "iron_boots" => (0x747c90, 0xa8b0c0),
        "silver_helm" | "silver_mail" | "silver_boots" => (0xb4c0d4, 0xf0f6ff),
        "gold_helm" | "gold_mail" | "gold_boots" => (0xd09c30, 0xf8e080),
        "glimmer_helm" | "glimmer_mail" | "glimmer_boots" => (0x48b0a4, 0xb8f4e8),
        "canary_cap" => (0xd8a838, 0xfff0a0),
        "bell_helm" => (0xb08848, 0x9cd0d8),
        "bark_mail" => (0x80603c, 0x88b850),
        "cinder_boots" => (0x54383a, 0xff9040),
        "lantern_mail" => (0xb89048, 0xffe0a0),
        "pale_hood" => (0xb4bcc4, 0x58d8c8),
        "moss_slippers" => (0x5c7c44, 0xb8c878),
        "bone_skates" => (0x7c5438, 0xf0e8d4),
        "trophy_helm" => (0xa0907c, 0xece0cc),
        _ => (0x405468, 0xe8c060),
    };
    Piece { id: w.id, a, b }
}
impl Piece {
    /// Round the body, between the shoulders and the hips.
    fn mail(&self, im: &mut Img, (x0, x1): (i32, i32), (top, hip): (i32, i32), c: i32) {
        let (a, b) = (ramp(self.a), ramp(self.b));
        let (w, h) = (x1 - x0, hip - top);
        for y in top..hip + 2 {
            let v = y - top;
            for x in x0 - 1..x1 + 1 {
                let u = (x - x0) as f32 / w as f32;
                if y < hip && !im.on(x, y) || y >= hip && !(0.0..1.0).contains(&u) {
                    continue;
                }
                let k = if u < 0.2 {
                    3
                } else if u > 0.72 {
                    1
                } else {
                    2
                };
                let p = match self.id {
                    "bark_mail" => a[if (x * 3 + v / 3) % 5 == 0 { k - 1 } else { k }],
                    "keepers_mantle" => a[if (x - x0) % 4 == 3 { k - 1 } else { k }],
                    // a skirt of plates under the breast
                    _ if v >= h - 3 => a[if (x - x0) % 3 == 2 || v == h - 3 { k - 1 } else { k }],
                    _ => a[k],
                };
                im.set(x, y, p)
            }
        }
        match self.id {
            "bark_mail" => {
                for (x, y) in [(-4, 2), (2, 1), (-2, 6), (3, 7), (-5, 9)] {
                    if im.on(c + x, top + y) {
                        im.set(c + x, top + y, b[3]);
                        im.set(c + x, top + y + 1, b[1])
                    }
                }
            }
            "keepers_mantle" => {
                im.rect(c - 1, top, 2, h + 2, a[0]);
                for y in [2, 5, 8] {
                    im.set(c - 2, top + y, b[3])
                }
            }
            _ => {
                // light along the top of the breast, and a ridge down the front of it
                let half = w / 2 - 2;
                im.rect(c - half, top + 1, half * 2 - 1, 1, b[3]);
                im.rect(c - half + 1, top + 2, 2, 2, a[4]);
                im.rect(c, top + 2, 1, h - 5, a[1]);
                if self.id == "lantern_mail" {
                    im.rect(c - 2, top + 3, 4, 4, a[0]);
                    im.rect(c - 1, top + 3, 2, 4, b[4]);
                    im.rect(c - 1, top + 4, 2, 2, rgb(0xffffff))
                }
            }
        }
    }
    /// A cap of it over each shoulder.
    fn shoulders(&self, im: &mut Img, c: i32, top: i32, sh: i32) {
        let (a, b) = (ramp(self.a), ramp(self.b));
        let cap = |im: &mut Img, x: i32, k: usize| {
            im.rect(x, top, 4, 3, a[k]);
            im.rect(x, top, 3, 1, if self.id == "bark_mail" { b[k] } else { a[k + 1] });
            im.rect(x, top + 3, 4, 1, a[k - 1])
        };
        cap(im, c - sh - 2, 3);
        cap(im, c + sh - 2, 2)
    }
    /// On the head: `hx` is its middle and `hy` its crown.
    fn helm(&self, im: &mut Img, hx: i32, hy: i32) {
        let (a, b) = (ramp(self.a), ramp(self.b));
        let at = |v: f32| -> i32 { (10.3 * (1.0 - v * v).max(0.0).sqrt()).round() as i32 };
        // how far down it comes, and how much of the front of it is open
        let low = match self.id {
            "canary_cap" => 4,
            "bell_helm" => 11,
            "pale_hood" => 11,
            _ => 5,
        };
        for y in -3..low {
            let w = if y < 6 { at((6 - y) as f32 / 9.6) } else { 10 };
            for x in -w..w {
                let face = y > 3 && (-7..7).contains(&x);
                if face {
                    continue;
                }
                let k = match (x + w) as f32 / (w * 2) as f32 {
                    u if u < 0.28 => 3,
                    u if u > 0.72 => 1,
                    _ => 2,
                };
                let weave = self.id == "pale_hood" && (x + y * 2) % 5 == 0;
                im.set(hx + x, hy + y, a[k - weave as usize])
            }
        }
        // where the light falls on it
        if self.id != "pale_hood" {
            im.rect(hx - 5, hy, 3, 2, a[4]);
            im.set(hx - 6, hy + 2, a[4])
        }
        let brim = |im: &mut Img, y: i32, x0: i32, x1: i32| {
            im.rect(hx + x0, hy + y, x1 - x0, 1, b[3]);
            im.rect(hx + x0, hy + y + 1, x1 - x0, 1, a[0])
        };
        match self.id {
            "canary_cap" => {
                brim(im, 3, -10, 10);
                im.rect(hx - 2, hy - 1, 4, 4, rgb(0x6c5430));
                im.rect(hx - 1, hy - 1, 2, 3, rgb(0xfff4c0));
                im.line(hx - 7, hy + 1, hx - 9, hy - 5, rgb(0xf8d848));
                im.line(hx - 8, hy + 1, hx - 10, hy - 4, rgb(0xc89828))
            }
            "bell_helm" => {
                // a cage of brass round a window
                for y in 3..11 {
                    for x in -7..7 {
                        let edge = y == 3 || y == 10 || x == -7 || x == 6;
                        if edge {
                            im.set(hx + x, hy + y, a[if y == 3 { 4 } else { 1 }])
                        } else if (x + y) % 9 == 0 {
                            im.set(hx + x, hy + y, mix(im.get(hx + x, hy + y), rgb(self.b), 0.6))
                        } else {
                            im.set(hx + x, hy + y, mix(im.get(hx + x, hy + y), rgb(self.b), 0.18))
                        }
                    }
                }
                im.rect(hx - 2, hy - 4, 4, 2, a[3]);
                im.rect(hx - 9, hy + 11, 18, 1, a[1])
            }
            "pale_hood" => {
                im.rect(hx - 1, hy - 3, 3, 1, a[2]);
                im.set(hx, hy + 2, b[3]);
                im.set(hx, hy + 3, b[2])
            }
            "trophy_helm" => {
                brim(im, 3, -10, 10);
                for s in [-1, 1] {
                    // horns that weren't all on the same animal
                    let (x, y) = (hx + s * 8 - (s < 0) as i32, hy + 1);
                    im.thick(x as f32, y as f32, (x + s * 3) as f32, y as f32 - 2.0, 1.4, b[2]);
                    im.thick(
                        (x + s * 3) as f32,
                        y as f32 - 2.0,
                        (x + s * 4) as f32,
                        y as f32 - 6.0 - (s > 0) as i32 as f32,
                        0.9,
                        b[3],
                    )
                }
                for x in [-4, -1, 2] {
                    im.rect(hx + x, hy + 5, 1, 2, b[4])
                }
            }
            _ => {
                brim(im, 3, -10, 10);
                // a bar down over the nose
                im.rect(hx - 1, hy + 4, 2, 4, a[2]);
                im.rect(hx - 1, hy + 4, 1, 4, b[3]);
                im.rect(hx - 1, hy - 3, 2, 5, b[2]);
                im.rect(hx - 1, hy - 3, 1, 5, b[3]);
                if self.id == "gold_helm" || self.id == "glimmer_helm" {
                    for y in 0..4 {
                        im.rect(
                            hx - 2 + (y == 0) as i32,
                            hy - 7 + y,
                            4 - (y == 0) as i32 * 2,
                            1,
                            rgb(if y % 2 == 0 { 0xb84838 } else { 0xd86850 }),
                        )
                    }
                }
            }
        }
    }
}

/// In the bag.
pub fn icon(w: &Wear) -> Img {
    let p = piece(w);
    let (a, b) = (ramp(p.a), ramp(p.b));
    let mut im = Img::new(16, 16);
    match w.slot {
        Slot::Head => {
            let mut big = Img::new(40, 40);
            p.helm(&mut big, 20, 14);
            // open at the front, so the dark inside shows
            let mut o = Img::new(40, 40);
            for y in 17..24 {
                o.rect(12, y, 16, 1, rgb(0x2a2028))
            }
            o.blit(&big, 0, 0);
            let (x0, y0) = (11, 7);
            for y in 0..14 {
                for x in 0..14 {
                    // 18 across to 14: near enough, one in four goes
                    im.set(1 + x, 1 + y, o.get(x0 + x * 9 / 7, y0 + y * 9 / 7))
                }
            }
        }
        Slot::Body => {
            let mut big = Img::new(32, 32);
            for y in 0..12 {
                let k = if y > 5 { 1 } else { 0 };
                big.rect(11 + k, 8 + y, 10 - k * 2, 1, a[2])
            }
            p.mail(&mut big, (11, 21), (8, 20), 16);
            p.shoulders(&mut big, 16, 8, 5);
            big.rect(14, 7, 4, 1, a[0]);
            im.blit(&big.crop(8, 7, 16, 16), 0, 1)
        }
        Slot::Feet => {
            for (x, k) in [(1, 0), (8, 1)] {
                im.rect(x + 1, 3, 4, 8, a[2]);
                im.rect(x + 1, 3, 1, 8, a[3]);
                im.rect(x + 4, 3, 1, 8, a[1]);
                im.rect(x + 1, 3, 4, 1, b[3]);
                im.rect(x + 1, 10, 6 - k, 3, a[2]);
                im.rect(x + 2, 10, 3, 1, a[3]);
                im.rect(x + 1, 13, 6 - k, 1, a[0]);
                im.set(x + 5 - k, 11, b[3]);
                if w.id == "cinder_boots" {
                    im.rect(x + 2, 12, 2, 1, b[3]);
                    im.set(x + 3, 7, b[2])
                }
                if w.trick == Trick::Skate {
                    // a bone runner under the sole, turned up at the toe
                    im.rect(x + 1, 14, 7 - k, 1, b[3]);
                    im.rect(x + 2, 13, 1, 1, b[2]);
                    im.rect(x + 5 - k, 13, 1, 1, b[2]);
                    im.set(x + 8 - k, 13, b[3])
                }
                if w.trick == Trick::Hush {
                    im.rect(x + 1, 3, 4, 5, 0);
                    im.rect(x + 1, 8, 4, 1, b[3])
                }
            }
        }
    }
    im
}
