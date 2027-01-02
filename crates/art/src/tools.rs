//! Tools: one drawing of each, made afresh at whatever angle it is swung to, so that they stay crisp.
use crate::canvas::*;
use crate::items::TIER_COL;
use std::f32::consts::PI;

/// Which way a tool lies.
#[derive(Clone, Copy)]
struct Lie {
    /// Where the hand is.
    at: (f32, f32),
    /// Along the shaft, and out along the blade.
    u: (f32, f32),
    v: (f32, f32),
}
impl Lie {
    fn p(&self, u: f32, v: f32) -> (f32, f32) {
        (self.at.0 + self.u.0 * u + self.v.0 * v, self.at.1 + self.u.1 * u + self.v.1 * v)
    }
    fn poly(&self, im: &mut Img, pts: &[(f32, f32)], c: u32) {
        let v: Vec<_> = pts.iter().map(|q| self.p(q.0, q.1)).collect();
        im.poly(&v, c)
    }
    fn line(&self, im: &mut Img, a: (f32, f32), b: (f32, f32), c: u32) {
        let (a, b) = (self.p(a.0, a.1), self.p(b.0, b.1));
        im.line(a.0.floor() as i32, a.1.floor() as i32, b.0.floor() as i32, b.1.floor() as i32, c)
    }
}

/// `s`: the length of a shaft, from the grip to the head.
fn draw(im: &mut Img, id: &str, tier: u8, l: Lie, s: f32, butt: f32) {
    let tier = tier.min(5);
    let m = ramp(TIER_COL[tier as usize]);
    let w = ramp([0x94683c, 0x9c6a3a, 0x8c5c38, 0x7c5238, 0x6c4834, 0x5a4038][tier as usize]);
    // the shaft: a light edge, a dark one, and a wrap where the hand goes
    let wrap = ramp([0x7c6a50, 0x8c5040, 0x50687c, 0x486858, 0x8c3c34, 0x3c5c6c][tier as usize]);
    l.poly(im, &[(-butt, -1.0), (s + 1.0, -1.0), (s + 1.0, 1.0), (-butt, 1.0)], w[2]);
    l.line(im, (-butt, -0.7), (s, -0.7), w[3]);
    l.poly(im, &[(-butt + 1.0, -1.2), (-butt + 5.0, -1.2), (-butt + 5.0, 1.2), (-butt + 1.0, 1.2)], wrap[2]);
    l.line(im, (-butt + 2.0, -1.0), (-butt + 2.0, 1.0), wrap[1]);
    l.line(im, (-butt + 4.0, -1.0), (-butt + 4.0, 1.0), wrap[1]);
    match id {
        "axe" => {
            // a bearded head, with the poll behind it
            l.poly(im, &[(s - 3.6, -2.6), (s + 1.6, -2.6), (s + 1.6, 1.0), (s - 3.6, 1.0)], m[1]);
            l.poly(im, &[(s - 3.4, 0.5), (s + 1.4, 0.5), (s + 3.2, 7.0), (s - 1.0, 8.4), (s - 6.4, 7.0), (s - 4.0, 3.4)], m[2]);
            l.poly(im, &[(s + 2.4, 5.4), (s + 3.4, 7.0), (s - 1.0, 8.8), (s - 6.8, 7.2), (s - 5.4, 5.6), (s - 1.2, 7.0)], m[4]);
            l.line(im, (s + 0.8, 1.0), (s + 2.2, 5.0), m[3]);
            l.line(im, (s - 3.0, 1.6), (s - 4.6, 5.0), m[1])
        }
        "pick" => {
            // one long curve, a point at each end
            l.poly(
                im,
                &[
                    (s + 1.8, 0.0),
                    (s + 1.0, 4.6),
                    (s - 3.2, 10.0),
                    (s - 1.4, 4.0),
                    (s - 1.4, -4.0),
                    (s - 3.2, -10.0),
                    (s + 1.0, -4.6),
                ],
                m[2],
            );
            l.line(im, (s + 1.4, 0.0), (s + 0.6, 4.6), m[4]);
            l.line(im, (s + 0.6, 4.6), (s - 2.8, 9.4), m[3]);
            l.line(im, (s + 1.4, 0.0), (s + 0.4, -4.6), m[3]);
            l.line(im, (s - 0.8, -4.0), (s - 3.0, -9.4), m[1]);
            l.poly(im, &[(s - 2.6, -1.7), (s + 1.9, -1.7), (s + 1.9, 1.7), (s - 2.6, 1.7)], m[1]);
            l.line(im, (s + 1.0, -1.0), (s + 1.0, 1.0), m[2])
        }
        "hoe" => {
            // a socket, a bent neck and a broad blade
            l.poly(im, &[(s - 2.4, -1.6), (s + 1.8, -1.6), (s + 1.8, 1.6), (s - 2.4, 1.6)], m[1]);
            l.poly(im, &[(s + 1.4, 1.0), (s + 1.4, 6.4), (s - 0.4, 6.4), (s - 0.4, 1.0)], m[1]);
            l.poly(im, &[(s + 2.4, 6.0), (s + 2.0, 8.8), (s - 6.6, 9.6), (s - 6.2, 7.2)], m[2]);
            l.line(im, (s + 1.8, 8.4), (s - 6.0, 9.2), m[4])
        }
        "net" => {
            // a hoop on the end of the pole, and the bag hanging off it
            let hoop = |k: f32, r: f32| {
                let a = k * std::f32::consts::TAU / 12.0;
                (s + 4.6 + a.cos() * r, a.sin() * r)
            };
            let bag: Vec<(f32, f32)> = (0..12).map(|k| hoop(k as f32, 5.0)).collect();
            l.poly(im, &bag, rgb(0xe4e0d0));
            for k in [-2.6, 0.0, 2.6] {
                l.line(im, (s + 0.8, k), (s + 8.4, k), rgb(0xb8b4a4));
                l.line(im, (s + 4.6 + k, -4.2), (s + 4.6 + k, 4.2), rgb(0xb8b4a4))
            }
            for k in 0..12 {
                l.line(im, hoop(k as f32, 5.2), hoop(k as f32 + 1.0, 5.2), if k > 5 { m[3] } else { m[1] })
            }
            l.line(im, (s - 1.4, -0.6), (s - 1.4, 0.8), wrap[2])
        }
        "scythe" => {
            // the blade comes off the end and curls back
            l.poly(
                im,
                &[
                    (s + 1.6, -1.6),
                    (s + 3.0, 5.0),
                    (s + 1.0, 11.0),
                    (s - 5.4, 15.6),
                    (s - 1.4, 9.4),
                    (s - 0.2, 4.6),
                    (s - 1.6, -1.4),
                ],
                m[2],
            );
            l.line(im, (s + 2.4, 4.6), (s + 0.6, 10.6), m[3]);
            l.line(im, (s - 0.2, 5.0), (s - 1.8, 9.6), m[4]);
            l.line(im, (s - 1.8, 9.6), (s - 4.8, 14.6), m[4]);
            l.poly(im, &[(s - 2.6, -1.6), (s + 1.4, -1.6), (s + 1.4, 1.6), (s - 2.6, 1.6)], m[1]);
            // the second grip, halfway down
            l.poly(im, &[(s * 0.45, 1.0), (s * 0.45 + 2.0, 1.0), (s * 0.45 + 2.0, 3.6), (s * 0.45, 3.6)], wrap[2])
        }
        _ => {}
    }
    // finer work on the finer ones
    if tier > 0 {
        l.line(im, (s - 4.4, -1.0), (s - 4.4, 1.0), m[3])
    }
    if tier > 3 {
        let (x, y) = l.p(s - 0.4, 0.0);
        im.set(x.floor() as i32, y.floor() as i32, rgb(if tier == 5 { 0xfff0b0 } else { 0xc84838 }));
        l.line(im, (-butt, -1.0), (-butt, 1.0), m[3])
    }
}

/// How wide the picture of a tool in the hand is. The hand is in the middle of it.
pub const SPAN: i32 = 64;
/// A tool in the hand, pointing along `a`. `long`: how much of its length shows, for one swung towards you or away.
/// `side`: which side of the shaft the blade is on. `flat`: how much of the blade shows.
pub fn swung(id: &str, tier: u8, a: f32, long: f32, side: f32, flat: f32) -> Img {
    let mut im = Img::new(SPAN, SPAN);
    let (s, c) = a.sin_cos();
    let mid = SPAN as f32 / 2.0 + 0.01;
    let l = Lie { at: (mid, mid), u: (c * long, s * long), v: (-s * side * flat, c * side * flat) };
    draw(&mut im, id, tier, l, 17.0, 6.0);
    im.outline();
    im
}

/// The same as a picture for the bag. The business end points up and to the right.
pub fn icon(id: &str, tier: u8) -> Img {
    let mut im = Img::new(16, 16);
    if id == "can" {
        can(&mut im, tier);
        return crate::items::framed(&im);
    }
    let (s, c) = (-PI / 4.0).sin_cos();
    let k = 0.86;
    let l = |at, k: f32| Lie { at, u: (c * k, s * k), v: (-s * k, c * k) };
    match id {
        "scythe" => {
            // the blade folds back over the shaft
            let mut f = l((4.2, 12.2), 0.74);
            f.v = (-f.v.0, -f.v.1);
            draw(&mut im, id, tier, f, 13.0, 4.4)
        }
        "pick" => draw(&mut im, id, tier, l((4.0, 12.0), 0.8), 11.0, 4.0),
        "net" => draw(&mut im, id, tier, l((3.6, 12.4), 0.8), 6.6, 3.0),
        _ => draw(&mut im, id, tier, l((4.0, 12.0), k), 9.6, 4.0),
    }
    crate::items::framed(&im)
}

/// The watering can, spout to the right.
fn can(im: &mut Img, tier: u8) {
    let m = ramp(TIER_COL[tier.min(5) as usize]);
    // handle over the top, and one behind
    im.line(3, 6, 4, 3, m[1]);
    im.line(4, 3, 8, 3, m[2]);
    im.line(8, 3, 9, 6, m[1]);
    im.line(2, 8, 1, 10, m[1]);
    im.line(1, 10, 2, 12, m[1]);
    // body: round, lit from the left, with two hoops
    im.rect(3, 7, 7, 7, m[2]);
    im.rect(3, 7, 1, 7, m[3]);
    im.rect(4, 8, 1, 5, m[4]);
    im.rect(8, 7, 2, 7, m[1]);
    im.rect(3, 6, 7, 1, m[3]);
    im.rect(4, 6, 5, 1, m[0]);
    im.rect(3, 9, 7, 1, if tier == 0 { m[1] } else { m[3] });
    im.rect(3, 13, 7, 1, m[1]);
    // spout and rose
    im.line(10, 11, 13, 7, m[2]);
    im.line(10, 12, 13, 8, m[1]);
    im.line(12, 5, 15, 8, m[3]);
    im.line(12, 6, 14, 8, m[1]);
    if tier > 3 {
        im.set(6, 11, rgb(if tier == 5 { 0xfff0b0 } else { 0xc84838 }))
    }
}

/// How far a rock has cracked: 1 to 3.
pub fn cracks(n: u8) -> Img {
    let mut im = Img::new(16, 14);
    let (d, l) = (0xd0302828, 0x70ffffff);
    let mut go = |pts: &[(i32, i32)]| {
        for p in pts.windows(2) {
            im.line(p[0].0 + 1, p[0].1, p[1].0 + 1, p[1].1, l);
        }
        for p in pts.windows(2) {
            im.line(p[0].0, p[0].1, p[1].0, p[1].1, d);
        }
    };
    go(&[(7, 2), (8, 5), (6, 7), (8, 10)]);
    if n > 1 {
        go(&[(8, 5), (11, 6), (12, 9)]);
        go(&[(6, 7), (3, 8)])
    }
    if n > 2 {
        go(&[(8, 10), (6, 12)]);
        go(&[(3, 8), (2, 11)]);
        go(&[(11, 6), (13, 4)])
    }
    im
}
/// The notch an axe has made in a trunk: 1 to 4.
pub fn notch(n: u8) -> Img {
    let mut im = Img::new(10, 8);
    let k = n as i32 + 1;
    for j in 0..k + 2 {
        let deep = k + 1 - (j - (k + 1) / 2).abs();
        im.rect(0, 1 + j, deep, 1, rgb(if j < (k + 2) / 2 { 0xb88850 } else { 0xf0d098 }));
        im.set(deep, 1 + j, rgb(0x4a3020))
    }
    im
}
