//! What the Keepers Below left behind: pale limestone, and a little bronze.
use super::*;

const LIME: u32 = 0xb4aa94;
const BRONZE: u32 = 0xb08c48;

fn worn(x: i32, y: i32) -> f32 {
    (hash(x / 3, y / 2, 611) % 5) as f32 * 0.16 - 0.32
}

fn block(im: &mut Img, x: i32, y: i32, w: i32, h: i32) {
    for j in 0..h {
        for i in 0..w {
            let l = if j == 0 {
                1.5
            } else if j == h - 1 {
                -1.5
            } else if i == 0 {
                0.9
            } else if i == w - 1 {
                -1.0
            } else {
                0.0
            };
            im.set(x + i, y + j, tone(rgb(LIME), l + worn(x + i, y + j)))
        }
    }
}

/// A fluted column; the second kind has lost its top.
fn column(broken: bool) -> Img {
    let mut im = Img::new(24, 62);
    let top = if broken { 30 } else { 9 };
    for y in top..54 {
        for x in 5..19 {
            let jag = if broken { (hash(x / 2, 0, 612) % 6) as i32 } else { 0 };
            if y < top + jag {
                continue;
            }
            let u = (x as f32 - 11.5) / 7.0;
            let flute = if (x - 5) % 4 == 3 { -0.9 } else { 0.0 };
            let seam = if (y - 9) % 15 == 14 { -1.1 } else { 0.0 };
            im.set(x, y, tone(rgb(LIME), 1.1 - (u + 0.35).abs() * 2.0 + flute + seam + worn(x, y)))
        }
    }
    if !broken {
        block(&mut im, 2, 2, 20, 5);
        block(&mut im, 4, 7, 16, 3)
    }
    block(&mut im, 3, 53, 18, 4);
    block(&mut im, 1, 56, 22, 5);
    im
}

/// An archway cut in the rock, with wide steps going up through it, away from you and into the dark.
fn stair_up() -> Img {
    let (w, h) = (50, 66);
    let mut im = Img::new(w, h);
    let (mid, foot) = (w as f32 / 2.0 - 0.5, h - 1);
    for y in 0..foot {
        for x in 0..w {
            let off = (x as f32 - mid).abs();
            // round at the top: inside the opening, in the ring of stones, or out in the rock
            let r = if y < 24 { (off * off + (24.0 - y as f32).powi(2)).sqrt() } else { off };
            if r > 24.0 {
                continue;
            }
            if r > 17.0 {
                let seam = if y < 24 {
                    let a = (24.0 - y as f32).atan2(x as f32 - mid);
                    (a * 24.0) as i32 % 8 == 0
                } else {
                    (y - 24) % 9 == 8
                };
                let side = if x as f32 > mid { -0.5 } else { 0.4 };
                let l = if seam {
                    -1.2
                } else if r > 23.0 {
                    1.0
                } else if r < 18.2 {
                    -1.5
                } else {
                    side
                };
                im.set(x, y, tone(rgb(LIME), l + worn(x, y)));
                continue;
            }
            // seven steps, each narrower in the eye and darker than the one below it
            let mut low = foot;
            let mut p = rgb(0x0e080c);
            for k in 0..8 {
                let (rise, tread) = (4 - k / 4, 3 - k / 4);
                let dim = k as f32 * 0.52;
                let d = low - 1 - y;
                if d < rise + tread {
                    let wear = if off < 6.0 { 0.3 } else { 0.0 };
                    let l = if d < rise {
                        // the front of it, with a shadow along the foot
                        -1.1 - (d == 0) as i32 as f32 * 0.9 - ((x + k * 7) % 15 == 0) as i32 as f32 * 0.6
                    } else if d == rise {
                        1.5
                    } else {
                        0.5 + wear
                    };
                    let edge = if off > 14.5 { 0.9 } else { 0.0 };
                    p = mix(tone(rgb(LIME), l - dim - edge + worn(x, y) * 0.6), rgb(0x0e080c), k as f32 * 0.115);
                    break;
                }
                low -= rise + tread
            }
            im.set(x, y, p)
        }
    }
    im
}

/// A hole in the floor with steps in it, going down to the left and out of the light.
fn stair_down() -> Img {
    let floor = rgb(0xa2946f);
    let mut im = Img::new(48, 32);
    for y in 0..32 {
        for x in 0..48 {
            // the cut edge of the floor, and how thick it is on the far side
            if y < 1 || x > 46 || y > 29 || x < 1 {
                im.set(x, y, tone(floor, if y > 30 { -1.3 } else { 0.9 } + worn(x, y) * 0.5));
                continue;
            }
            if y < 5 {
                im.set(x, y, tone(floor, -1.3 - (y == 4) as i32 as f32 - ((x % 12) == 5) as i32 as f32 * 0.6));
                continue;
            }
            // each step is lower than the last, so more of the wall behind it shows
            let k = (46 - x) / 9;
            let u = (46 - x) % 9;
            let down = 6 + k * 3;
            let dim = k as f32 * 0.78;
            let p = if y < down {
                tone(floor, -2.2 - dim - ((y + k) % 5 == 0) as i32 as f32 * 0.5)
            } else if u > 6 {
                // the drop to the next one
                tone(floor, -2.4 - dim)
            } else if u == 6 {
                tone(floor, 1.0 - dim)
            } else if y == down {
                tone(floor, -1.1 - dim)
            } else {
                // worn in the middle, by one pair of feet after another
                let way = ((y - down) as f32 / (29 - down) as f32 - 0.5).abs();
                tone(floor, -0.2 - dim - if way < 0.22 { 0.45 } else { 0.0 } + worn(x, y) * 0.5)
            };
            // and the near edge throws its own shadow
            im.set(x, y, mix(p, rgb(0x0e0a0c), if y > 27 { 0.35 } else { (k as f32 * 0.13).min(0.7) }))
        }
    }
    im
}

fn tablet(k: u32) -> Img {
    let mut im = Img::new(34, 42);
    for y in 2..36 {
        for x in 3..31 {
            let arch = ((x as f32 + 0.5 - 17.0).abs() / 14.0).powi(2) * 9.0;
            if (y as f32) < 2.0 + arch {
                continue;
            }
            let rim = x < 6 || x > 27 || (y as f32) < 5.0 + arch;
            let l = if rim { 0.9 } else { -0.5 } + if x > 27 { -1.6 } else { 0.0 };
            im.set(x, y, tone(rgb(LIME), l + worn(x, y)))
        }
    }
    // rows of small cut letters, and one lamp at the head of them
    for row in 0..4 {
        let y = 15 + row * 5;
        let mut x = 8;
        while x < 25 {
            let s = hash(x, row, 613 + k);
            im.rect(x, y, 1, 3, tone(rgb(LIME), -2.3));
            match s % 4 {
                0 => im.rect(x, y, 3, 1, tone(rgb(LIME), -2.3)),
                1 => im.rect(x, y + 2, 2, 1, tone(rgb(LIME), -2.3)),
                2 => im.set(x + 2, y + 1, tone(rgb(LIME), -2.3)),
                _ => {}
            }
            x += 4
        }
    }
    im.ell(17.0, 10.0, 2.4, 1.8, tone(rgb(BRONZE), 0.0));
    im.rect(16, 6, 1, 3, tone(rgb(BRONZE), 1.6));
    block(&mut im, 1, 35, 32, 6);
    if k == 1 {
        im.line(24, 6, 20, 17, tone(rgb(LIME), -2.6));
        im.line(20, 17, 23, 30, tone(rgb(LIME), -2.6))
    }
    im
}

fn bell(im: &mut Img, x: i32, y: i32) {
    for (j, half) in [1, 2, 3, 3, 3, 4, 4, 5].into_iter().enumerate() {
        for i in -half..=half {
            let l = 1.2 - (i as f32 + 1.5).abs() * 0.5 - if j == 6 { 0.9 } else { 0.0 };
            im.set(x + i, y + j as i32, tone(rgb(BRONZE), l))
        }
    }
    im.set(x, y - 1, tone(rgb(BRONZE), -0.6));
    im.set(x - 2, y + 2, rgb(0xfff0c0))
}

/// Three steps and a slab, with a small bell under a stone hood.
fn shrine(empty: bool) -> Img {
    let mut im = Img::new(56, 66);
    block(&mut im, 1, 58, 54, 7);
    block(&mut im, 5, 51, 46, 8);
    for x in [9, 39] {
        block(&mut im, x, 20, 8, 32);
        block(&mut im, x - 2, 17, 12, 4)
    }
    for y in 4..18 {
        let half = (y - 3) * 2 - 2;
        for x in 28 - half.min(24)..28 + half.min(24) {
            let edge = y < 6 || (x - 28i32).abs() > half - 4;
            im.set(x, y, tone(rgb(LIME), if edge { 1.1 } else { -0.4 } + worn(x, y)))
        }
    }
    im.ell(28.0, 12.0, 3.0, 2.2, tone(rgb(BRONZE), -0.4));
    im.rect(27, 8, 2, 3, tone(rgb(BRONZE), 1.2));
    for y in 21..51 {
        im.rect(17, y, 22, 1, tone(rgb(0x4a4640), -0.6 + (y - 21) as f32 * 0.03))
    }
    block(&mut im, 17, 40, 22, 11);
    if empty {
        im.ell(28.0, 41.5, 4.5, 1.2, tone(rgb(LIME), -1.4))
    } else {
        bell(&mut im, 28, 32)
    }
    im
}

/// The same bell, hung by the gate of the mine on a bracket.
fn hung() -> Img {
    let mut im = Img::new(20, 38);
    for y in 4..37 {
        for (i, l) in [0.8f32, 0.0, -1.0].iter().enumerate() {
            im.set(4 + i as i32, y, tone(rgb(0x7c5c40), *l + worn(i as i32, y)))
        }
    }
    im.rect(3, 5, 13, 2, tone(rgb(0x7c5c40), 0.6));
    im.rect(3, 7, 13, 1, tone(rgb(0x7c5c40), -1.2));
    im.line(7, 12, 11, 8, tone(rgb(0x7c5c40), -0.4));
    im.rect(13, 8, 1, 3, rgb(0x6c6058));
    bell(&mut im, 13, 12);
    im
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let im = match a.kind {
        "column" => column(a.var % 12 == 1),
        "stairup" => stair_up(),
        "stairdown" => stair_down(),
        "tablet" => tablet(a.var % 3),
        "bellshrine" => shrine(a.var == 1),
        "quietbell" => hung(),
        _ => return None,
    };
    Some(finish(im, false))
}
