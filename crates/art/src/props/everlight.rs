//! What Varley Light and Power brings along: pegs, a painted promise, and a lamp on a mast.
use super::*;

const STEEL: u32 = 0x747c7c;

fn peg(var: u32) -> Img {
    let mut im = Img::new(18, 24);
    let (wood, cloth) = (rgb(0xb08a58), rgb(0xe8b83c));
    let lean = (var % 3) as i32 - 1;
    for k in 0..15 {
        let x = 8 + (lean * k + 7 * lean.signum()) / 15;
        let y = 22 - k;
        im.set(x, y, tone(wood, 0.9));
        im.set(x + 1, y, tone(wood, -0.1));
        im.set(x + 2, y, tone(wood, -1.2))
    }
    let x = 8 + lean;
    im.rect(x, 7, 3, 1, tone(wood, 1.6));
    // tied on, with two tails in the wind
    im.rect(x - 1, 9, 5, 2, tone(cloth, 0.4));
    im.rect(x - 1, 11, 5, 1, tone(cloth, -1.1));
    for (k, (a, b)) in [(4, 10), (5, 10), (6, 11), (7, 11)].into_iter().enumerate() {
        im.rect(x + a, b, 1, 2, tone(cloth, 0.6 - (k % 2) as f32 * 0.9));
        im.set(x + a - 1, b + 3, tone(cloth, -0.6))
    }
    im
}

fn billboard() -> Img {
    let mut im = Img::new(44, 48);
    let post = rgb(0x84643e);
    for x in [6, 35] {
        im.rect(x, 28, 3, 18, post);
        im.rect(x, 28, 1, 18, tone(post, 1.0));
        im.rect(x + 2, 28, 1, 18, tone(post, -1.2))
    }
    // the board, with its top edge seen from above
    im.rect(2, 2, 40, 2, tone(post, 1.6));
    im.rect(2, 4, 40, 28, tone(post, 0.2));
    im.rect(2, 31, 40, 1, tone(post, -1.4));
    let sky = rgb(0x35504c);
    im.rect(4, 6, 36, 24, sky);
    // one great lamp, and rays from it over everything
    let (cx, cy) = (22.0f32, 14.0f32);
    for y in 6..30 {
        for x in 4..40 {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let d = (dx * dx + dy * dy).sqrt();
            let ray = ((dy.atan2(dx) / TAU * 14.0).rem_euclid(1.0)) < 0.5;
            if d < 4.2 {
                im.set(x, y, tone(rgb(0xf6dc84), if d < 2.6 { 1.4 } else { 0.2 }))
            } else if d < 5.4 {
                im.set(x, y, rgb(0x8a5a30))
            } else if ray {
                im.set(x, y, tone(rgb(0xc89c48), 0.6 - d / 16.0))
            }
        }
    }
    // the works below it, and small neat houses all the same
    let brick = rgb(0x9c5440);
    im.rect(8, 21, 10, 7, brick);
    im.rect(8, 21, 10, 1, tone(brick, 1.4));
    im.rect(9, 13, 3, 8, tone(brick, 0.4));
    im.rect(11, 13, 1, 8, tone(brick, -1.0));
    for x in [10, 13, 16] {
        im.rect(x, 24, 1, 2, rgb(0xf6dc84))
    }
    for x in [22, 28, 34] {
        im.rect(x, 25, 4, 3, rgb(0xe4d8bc));
        im.rect(x, 24, 4, 1, brick);
        im.rect(x + 1, 23, 2, 1, brick);
        im.set(x + 1, 26, rgb(0x604838))
    }
    im.rect(4, 28, 36, 2, rgb(0x5c7848));
    // pasted a little crookedly, so one corner has come away
    im.rect(37, 6, 3, 1, tone(rgb(0xe4d8bc), 0.4));
    im.rect(38, 7, 2, 1, tone(rgb(0xe4d8bc), -0.6));
    im.set(39, 8, tone(rgb(0xe4d8bc), -0.9));
    im
}

fn mast(lit: bool) -> Img {
    let mut im = Img::new(40, 116);
    let s = rgb(STEEL);
    // concrete foot
    let c = rgb(0xa09c94);
    im.rect(9, 105, 22, 4, tone(c, 1.0));
    im.rect(9, 109, 22, 5, tone(c, -0.5));
    im.rect(9, 109, 22, 1, tone(c, 0.2));
    // two legs that draw together, crossed all the way up
    let half = |y: i32| 2.5 + (y - 26) as f32 / 80.0 * 6.0;
    for y in 26..107 {
        let h = half(y);
        let (a, b) = ((20.0 - h).round() as i32, (20.0 + h).round() as i32);
        let u = ((y - 26) as f32 / 13.0).fract();
        for x in [20.0 - h + u * 2.0 * h, 20.0 + h - u * 2.0 * h] {
            im.set(x.round() as i32, y, tone(s, -0.9))
        }
        if (y - 26) % 13 == 0 {
            im.rect(a, y, b - a + 1, 1, tone(s, 0.6))
        }
        im.rect(a, y, 2, 1, tone(s, 0.9));
        im.rect(b - 1, y, 2, 1, tone(s, -0.6))
    }
    // the lever, at the height of a hand
    im.rect(11, 92, 6, 7, rgb(0x5c4a3a));
    im.rect(11, 92, 6, 1, rgb(0x84694c));
    im.rect(12, 88, 1, 6, tone(s, 1.6));
    im.rect(11, 87, 3, 2, rgb(0xb84c3c));
    // the lamp: a drum seen from the front, a little from above
    for y in 2..30 {
        for x in 4..38 {
            let (dx, dy) = ((x as f32 - 20.0) / 13.5, (y as f32 - 15.0) / 12.5);
            let d = (dx * dx + dy * dy).sqrt();
            let back = (((x as f32 - 23.0) / 13.5).powi(2) + ((y as f32 - 13.5) / 12.5).powi(2)).sqrt();
            if d <= 0.8 {
                let rib = (x - 20) % 5 == 0;
                let g = if lit { rgb(0xfff2c0) } else { rgb(0x9cb0a8) };
                let l = if lit { 1.0 - d } else { 0.8 - dx * 0.8 - dy * 1.2 };
                im.set(x, y, tone(g, l - rib as i32 as f32 * if lit { 0.5 } else { 0.9 }))
            } else if d <= 1.0 {
                im.set(x, y, tone(rgb(0xb88a48), 0.5 - dx * 0.7 - dy * 0.9))
            } else if back <= 1.0 {
                im.set(x, y, tone(s, -0.6 - dy * 0.6))
            }
        }
    }
    if !lit {
        for (x, y) in [(13, 8), (14, 7), (15, 7), (12, 9), (12, 10)] {
            im.set(x, y, 0xffeef4ec)
        }
    }
    im
}

/// A hole in the paving of the square, three feet by two, with a rope round it on four pegs.
fn square_hole() -> Img {
    let mut im = Img::new(40, 30);
    let (stone, earth) = (rgb(0xa8a08c), rgb(0x6a4c34));
    // the cut edge of the slabs, and then straight down
    im.rect(4, 10, 32, 17, tone(stone, -0.9));
    im.rect(5, 11, 30, 15, tone(earth, -0.2));
    for y in 11..26 {
        for x in 5..35 {
            let side = (x - 5).min(34 - x);
            let d = if y < 18 { (y - 11) as f32 * 0.34 } else { 2.6 };
            let d = if side < 2 && y >= 13 { d.min(1.7) } else { d };
            let speck = hash(x, y, 71) % 7 == 0;
            im.set(x, y, tone(earth, 0.3 - d + if speck { 0.45 } else { 0.0 }))
        }
    }
    im.rect(4, 26, 32, 1, tone(stone, 0.9));
    im.rect(4, 10, 32, 1, tone(stone, 0.5));
    // somebody's biscuit
    im.rect(23, 21, 3, 2, rgb(0xc89450));
    im.set(24, 21, rgb(0xe0b878));
    let (wood, rope) = (rgb(0x9a744a), rgb(0xd8c49a));
    for x0 in [1, 37] {
        for y in 4..28 {
            if (4..11).contains(&y) || y >= 20 {
                im.set(x0, y, tone(wood, 0.6));
                im.set(x0 + 1, y, tone(wood, -0.8))
            }
        }
    }
    for (y0, sag) in [(5, 3.0f32), (21, 3.0)] {
        for x in 3..37 {
            let u = (x as f32 - 20.0) / 17.0;
            let y = y0 + (sag * (1.0 - u * u)) as i32;
            im.set(x, y, tone(rope, if x % 3 == 0 { -0.9 } else { 0.2 }));
            im.set(x, y + 1, tone(rope, -1.4))
        }
    }
    im
}
/// The sign that it was dug for.
fn hole_sign() -> Img {
    let mut im = Img::new(34, 34);
    let (oak, ink) = (rgb(0x9a7044), rgb(0x3a2c20));
    im.rect(15, 16, 4, 16, oak);
    im.rect(15, 16, 1, 16, tone(oak, 0.9));
    im.rect(18, 16, 1, 16, tone(oak, -1.2));
    im.rect(2, 3, 30, 15, tone(oak, 0.3));
    im.rect(2, 3, 30, 1, tone(oak, 1.5));
    im.rect(2, 17, 30, 1, tone(oak, -1.5));
    im.rect(4, 5, 26, 11, rgb(0xe8dcbc));
    // two lines of good lettering, and a small oblong
    for (x, w) in [(6, 2), (9, 3), (13, 3), (17, 2)] {
        im.rect(x, 7, w, 2, ink)
    }
    for (x, w) in [(6, 3), (10, 2), (13, 4)] {
        im.rect(x, 11, w, 2, ink)
    }
    im.rect(21, 7, 7, 7, tone(ink, 0.6));
    im.rect(22, 8, 5, 5, ink);
    im
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let im = match a.kind {
        "peg" => peg(a.var),
        "billboard" => billboard(),
        "squarehole" => square_hole(),
        "holesign" => hole_sign(),
        "mast" => mast(a.lit),
        _ => return None,
    };
    Some(finish(im, a.season == 3))
}
