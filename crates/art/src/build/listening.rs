//! The Mausoleum, in its clearing past the Whisperwood: honey-coloured stone, moss, and doors with no lock.
use super::*;

const SAND: u32 = 0xb8a684;

fn worn(x: i32, y: i32) -> f32 {
    (hash(x / 4, y / 3, 733) % 5) as f32 * 0.14 - 0.28
}

/// Coursed stone, with the light on its upper left.
fn slab(im: &mut Img, x: i32, y: i32, w: i32, h: i32) {
    for j in 0..h {
        for i in 0..w {
            let l = match (i, j) {
                (_, 0) => 1.5,
                (_, j) if j == h - 1 => -1.5,
                (0, _) => 0.9,
                (i, _) if i == w - 1 => -1.0,
                _ => 0.0,
            };
            im.set(x + i, y + j, tone(rgb(SAND), l + worn(x + i, y + j)))
        }
    }
}

pub(super) fn listening(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, .. } = lot;
    let cx = dx + 8;
    let half = w / 2 - 8;
    let wy = h - 72;
    // the dome behind, with a bite out of it where a tree once fell
    for y in 6..wy {
        let u = (wy - y) as f32 / (wy - 6) as f32;
        let r = ((1.0 - u * u).sqrt() * 56.0) as i32;
        for x in cx - r..=cx + r {
            if x > cx + 18 && y < 22 + (hash(x / 3, 1, 734) % 5) as i32 {
                continue;
            }
            let v = (x - cx) as f32 / 56.0;
            let rib = (x - cx).rem_euclid(14) == 0 || (y - 6) % 11 == 10;
            b.im.set(x, y, tone(rgb(0xa49674), 1.2 - (v + 0.45).abs() * 1.9 - if rib { 0.9 } else { 0.0 } + worn(x, y)))
        }
    }
    // the front wall
    for y in wy..h {
        for x in cx - half..=cx + half {
            let row = (y - wy) / 9;
            let joint = (y - wy) % 9 == 8 || (x + row * 11).rem_euclid(22) == 0;
            let shade = if y > h - 5 {
                -0.9
            } else if y < wy + 13 {
                -1.0
            } else {
                -0.3
            };
            b.im.set(x, y, tone(rgb(SAND), shade - if joint { 0.9 } else { 0.0 } + worn(x, y)))
        }
    }
    slab(&mut b.im, cx - half - 4, wy, half * 2 + 9, 6);
    slab(&mut b.im, cx - half - 2, wy - 5, half * 2 + 5, 5);
    // little niches, a bowl in each
    for side in [-1, 1] {
        for k in 0..2 {
            for row in 0..2 {
                let (x, y) = (cx + side * (35 + k * 15) - 4, wy + 18 + row * 19);
                b.im.rect(x, y + 2, 9, 10, rgb(0x4c4438));
                b.im.rect(x + 1, y, 7, 2, rgb(0x4c4438));
                b.im.rect(x + 2, y + 8, 5, 3, tone(rgb(SAND), 0.9));
                b.im.rect(x + 2, y + 10, 5, 1, tone(rgb(SAND), -1.2));
                b.im.rect(x - 1, y + 12, 11, 1, tone(rgb(SAND), 1.3))
            }
        }
    }
    // columns either side of the way in
    for x in [cx - 27, cx + 19, cx - half, cx + half - 8] {
        for y in wy + 6..h - 5 {
            for i in 0..9 {
                let flute = if i % 3 == 2 { -0.8 } else { 0.0 };
                b.im.set(x + i, y, tone(rgb(0xc4b490), 1.1 - (i - 2).abs() as f32 * 0.36 + flute + worn(x + i, y)))
            }
        }
        slab(&mut b.im, x - 2, wy + 6, 13, 5);
        slab(&mut b.im, x - 2, h - 6, 13, 6)
    }
    // the way in: an arch, and the dark
    for y in wy + 24..h {
        let up = (wy + 37 - y).max(0) as f32 / 13.0;
        let r = ((1.0 - up * up).max(0.0).sqrt() * 12.0) as i32;
        b.im.rect(cx - r - 3, y, r * 2 + 7, 1, tone(rgb(SAND), 1.0));
        if y > wy + 26 {
            b.im.rect(cx - r, y, r * 2 + 1, 1, tone(rgb(0x3c362e), (y - h) as f32 * 0.02))
        }
    }
    // two tall leaves of grey oak with iron across them; no handle, no lock, and they never quite close
    for y in wy + 27..h - 2 {
        let up = (wy + 37 - y).max(0) as f32 / 13.0;
        let r = ((1.0 - up * up).max(0.0).sqrt() * 12.0) as i32;
        for x in cx - r..=cx + r {
            if x == cx {
                continue;
            }
            let u = (x - cx).abs();
            let band = matches!(y - wy, 39 | 40 | 60 | 61);
            let c = if band {
                tone(rgb(0x4a4640), if (y - wy) % 2 == 1 && y - wy != 61 || y - wy == 60 { 0.9 } else { -0.6 })
            } else {
                let plank = if u % 4 == 0 {
                    -1.1
                } else if u % 4 == 1 && x < cx || u % 4 == 3 && x > cx {
                    0.7
                } else {
                    0.0
                };
                tone(rgb(0x84705a), plank + if x > cx { -0.3 } else { 0.2 } - if y < wy + 31 { 0.9 } else { 0.0 })
            };
            b.im.set(x, y, c);
            if band && u % 4 == 2 && y - wy != 40 && y - wy != 61 {
                b.im.set(x, y, rgb(0xa49c8c))
            }
        }
    }
    b.im.rect(cx - 14, h - 2, 29, 2, tone(rgb(SAND), 1.2));
    b.im.rect(cx - 14, h - 1, 29, 1, tone(rgb(SAND), -0.8));
    if b.lit {
        b.im.rect(cx, wy + 28, 1, h - wy - 30, rgb(0xf0b858))
    }
    // an ear over the door, cut as three rings
    for (r, l) in [(9.0, 1.4f32), (7.4, -1.6), (5.6, 1.0), (4.0, -1.8), (2.2, 0.8)] {
        b.im.ell(cx as f32, wy as f32 + 9.0, r * 0.8, r, tone(rgb(SAND), l))
    }
    b.ivy(cx - half - 2, wy - 6, 40, 62, 735);
    b.ivy(cx + 26, wy - 12, 26, 30, 736);
    // moss, or snow, along everything flat
    let m = [0x7c9c50u32, 0x6c8c48, 0x94884c, 0xf0f4f8][b.season];
    for (y, x0, x1) in [(wy - 5, cx - half - 2, cx + half + 2), (wy, cx - half - 4, cx + half + 4)] {
        for x in x0..x1 {
            let n = (hash(x / 3, y, 737) % 4) as i32 - 1;
            for j in 0..n {
                b.im.set(x, y + j, tone(rgb(m), 0.6 - j as f32 * 0.7))
            }
        }
    }
    for x in cx - 50..cx + 18 {
        for y in 6..wy - 6 {
            if b.im.on(x, y) && !b.im.on(x, y - 2 - (hash(x / 2, 3, 738) % 3) as i32) {
                b.im.set(x, y, tone(rgb(m), 0.3))
            }
        }
    }
}
