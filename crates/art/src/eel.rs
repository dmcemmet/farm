//! The Bellkeeper: an eel as long as a street, put together out of slices so that she can lie any way she likes.
use crate::canvas::*;
use std::f32::consts::TAU;

const BACK: u32 = 0x4c5a4c;
const BELLY: u32 = 0xb8b088;
/// How many ways she can be heading.
pub const WAYS: u32 = 32;
/// How thick she is, from the neck to the end of her tail.
pub fn girth(k: usize, n: usize) -> u32 {
    let u = k as f32 / n.max(1) as f32;
    (4.0 + 6.0 * (1.0 - u * u) - 2.0 * (0.15 - u).max(0.0) / 0.15).round().max(2.0) as u32
}

/// A slice of her lying in one of `WAYS` directions.
pub fn slice(r: u32, way: u32, odd: bool) -> Img {
    let n = r as i32 * 2 + 8;
    let mut im = Img::new(n, n);
    let a = way as f32 / WAYS as f32 * TAU;
    let (ux, uy) = (a.cos(), a.sin());
    let (c, r) = (n as f32 / 2.0, r as f32);
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let (al, ac) = (dx * ux + dy * uy, -dx * uy + dy * ux);
            if al.abs() > 3.6 || ac.abs() > r {
                continue;
            }
            // which way that bit of her faces, seen from above and a little in front
            let v = ac / r;
            let down = v * ux;
            let left = v * uy;
            let px = if ac.abs() > r - 1.0 {
                rgb(0x1c2020)
            } else if down > 0.52 {
                tone(rgb(BELLY), 0.3 - (down - 0.52) * 2.6)
            } else if (v + ux * 0.28).abs() < 1.3 / r && r > 3.0 {
                // the long low fin
                tone(rgb(BACK), if odd { 1.9 } else { 1.1 })
            } else {
                let spot = if odd && (v - ux * 0.2).abs() < 0.22 && al.abs() < 1.6 { 0.9 } else { 0.0 };
                tone(rgb(BACK), 0.5 - down * 1.5 + left * 0.5 + spot + (bayer(x, y) - 0.5) * 0.5)
            };
            im.set(x, y, px)
        }
    }
    im
}

/// Her head from the side, looking right: 0 shut, 1 half open, 2 wide open, 3 seeing stars.
pub fn head(mood: u32) -> Img {
    let mut im = Img::new(44, 40);
    let (b, w) = (ramp(BACK), ramp(BELLY));
    let gape = [0.0, 4.0, 9.0, 2.0][mood as usize];
    let y = 20.0;
    // the bottom jaw first
    im.poly(
        &[
            (8.0, y + 1.0),
            (24.0, y + 2.0),
            (37.0, y + 3.0 + gape),
            (35.0, y + 6.0 + gape),
            (20.0, y + 9.0 + gape * 0.4),
            (7.0, y + 9.0),
        ],
        w[2],
    );
    im.poly(
        &[(9.0, y + 6.0), (24.0, y + 7.0 + gape * 0.5), (34.0, y + 5.0 + gape), (20.0, y + 9.0 + gape * 0.4), (8.0, y + 9.0)],
        w[1],
    );
    if gape > 1.0 {
        im.poly(&[(19.0, y + 2.0), (38.0, y), (36.0, y + 3.0 + gape)], rgb(0x6c3038));
        im.poly(&[(19.0, y + 2.0), (30.0, y + 1.0), (28.0, y + 2.0 + gape * 0.6)], rgb(0x2c1418));
        for k in 0..5 {
            let x = 23 + k * 3;
            let t = (x - 19) as f32 / 18.0;
            im.rect(x, (y + 2.0 + gape * t) as i32 - 1, 1, 2, rgb(0xf4ecd8))
        }
    }
    // the top of it, blunt at the nose
    im.poly(
        &[
            (4.0, y - 8.0),
            (16.0, y - 11.0),
            (28.0, y - 8.0),
            (38.0, y - 4.0),
            (41.0, y),
            (38.0, y + 2.0),
            (22.0, y + 3.0),
            (4.0, y + 5.0),
        ],
        b[2],
    );
    im.poly(&[(4.0, y - 8.0), (16.0, y - 11.0), (28.0, y - 8.0), (37.0, y - 4.0), (26.0, y - 5.5), (14.0, y - 7.5)], b[3]);
    im.poly(&[(5.0, y + 1.0), (22.0, y), (39.0, y), (38.0, y + 2.0), (22.0, y + 3.0), (4.0, y + 5.0)], b[1]);
    for k in 0..5 {
        if gape > 1.0 {
            im.rect(24 + k * 3, y as i32 + 2, 1, 2, rgb(0xf4ecd8))
        }
    }
    im.rect(38, y as i32 - 3, 2, 1, rgb(0x1c2020));
    // gill, and the small fin behind it
    im.line(10, y as i32 - 5, 8, y as i32 + 4, b[0]);
    im.line(13, y as i32 - 5, 11, y as i32 + 4, b[0]);
    im.poly(&[(9.0, y + 2.0), (0.0, y + 9.0), (2.0, y + 12.0), (12.0, y + 6.0)], b[3]);
    im.line(8, y as i32 + 4, 1, y as i32 + 10, b[1]);
    // an old, pale eye
    let (ex, ey) = (25, y as i32 - 5);
    im.ell(ex as f32, ey as f32, 3.6, 3.2, b[0]);
    if mood == 3 {
        im.line(ex - 2, ey, ex + 2, ey, w[4])
    } else {
        im.ell(ex as f32, ey as f32, 2.6, 2.3, rgb(0xe0c860));
        im.rect(ex, ey - 1, 1, 3, rgb(0x1c1810));
        im.set(ex - 1, ey - 1, rgb(0xffffff))
    }
    // moss, and a limpet or two
    for (x, yy) in [(9, -9), (14, -10), (19, -9)] {
        im.rect(x, y as i32 + yy, 3, 1, rgb(0x7c9458))
    }
    im.outline();
    im
}
