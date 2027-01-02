//! Reedmere: reeds, peat, what Hobb Sallow works with, and nine roofs standing out of the water.
use super::*;
use std::f32::consts::PI;

const GREY: u32 = 0x8c8478;
const THATCH: u32 = 0xa89460;

/// Where something stands in water: a dark line, and a paler one that breaks off.
fn waterline(im: &mut Img, x: i32, y: i32, w: i32, season: usize) {
    let (dark, light) = if season == 3 { (0xa8bcc8, 0xe8f0f4) } else { (0x2c4448, 0x7c9c9c) };
    for i in 0..w {
        let dip = rise(i, w, 2);
        im.rect(x + i, y - dip, 1, 2, rgb(dark));
        if hash(x + i, w, 801) % 5 > 1 {
            im.set(x + i, y + 2 - dip, rgb(light))
        }
    }
}

/// Old thatch over rafters, going bald: the ridge, and as much of the slope as the water has left.
fn sunkroof(var: u32, season: usize) -> Img {
    let (w, h) = (72, 46);
    let mut im = Img::new(w, h);
    // how far up the water comes, and which end has given way
    let depth = 26 + (hash(var as i32, 1, 802) % 8) as i32;
    let broken = hash(var as i32, 2, 802) % 3;
    let moss = rgb([0x7c9450u32, 0x708848, 0x8c8048, 0xe8eef4][season]);
    let top = 44 - depth;
    for y in top..44 {
        let t = (y - top) as f32;
        let inset = (9.0 - t * 0.32).max(0.0) as i32 + 2;
        for x in inset..w - inset {
            let d = (x - w / 2) as f32 / (w / 2) as f32;
            let hole = noise(x as f32 / 9.0 + var as f32 * 3.0, y as f32 / 6.0, 803);
            let gone = t > 4.0 && (broken == 1 && hole > 0.68 || broken == 2 && hole + (x - w + 30).max(0) as f32 * 0.018 > 0.84);
            let c = if gone {
                // laths, with the dark between them
                if x % 9 < 2 {
                    tone(rgb(GREY), -0.6)
                } else if y % 5 == 0 {
                    tone(rgb(GREY), -1.3)
                } else {
                    rgb(0x2a2a2c)
                }
            } else {
                let strand = (hf(x, y / 7, 805) - 0.5) * 1.5;
                let course = if (y - top) % 8 == 7 { -1.5 } else { ((y - top) % 8) as f32 * -0.1 };
                let c = tone(rgb(THATCH), 0.5 - d * 0.5 + strand + course - t * 0.03);
                if noise(x as f32 / 8.0, y as f32 / 5.0, var + 806) + t * 0.008 > 0.6 {
                    mix(c, tone(moss, strand), 0.75)
                } else {
                    c
                }
            };
            im.set(x, y, c)
        }
    }
    // the ridge, sewn down with hazel
    for x in 9..w - 9 {
        let sag = (((x - 9) as f32 / (w - 18) as f32 * PI).sin() * (1.0 + (var % 3) as f32)) as i32;
        for k in 0..5 {
            im.set(x, top - 2 + sag + k, tone(rgb(0x94825a), [1.5, 0.7, 0.0, -0.6, -1.4][k as usize]))
        }
        if x % 8 < 2 {
            im.rect(x, top - 1 + sag + (x % 8), 1, 2, rgb(0x5c4c38))
        }
    }
    // most of them still have a chimney
    if var % 3 != 1 {
        let x = if var % 2 == 0 { 14 } else { 46 };
        for j in 0..19 {
            for i in 0..11 {
                let brick = (i + (j / 4 % 2) * 3) % 6 == 0 || j % 4 == 3;
                let l = if i < 3 {
                    0.8
                } else if i > 8 {
                    -1.0
                } else {
                    0.0
                };
                im.set(x + i, top - 11 + j, tone(rgb(0x94685a), if brick { l - 1.1 } else { l + hf(i / 3, j / 4, var) - 0.5 }))
            }
        }
        im.rect(x - 1, top - 13, 13, 3, rgb(0x80786c));
        im.rect(x - 1, top - 13, 13, 1, rgb(0xa49c8c));
        im.rect(x + 3, top - 13, 5, 1, rgb(0x242226));
        if season == 3 {
            im.rect(x - 1, top - 15, 13, 3, rgb(0xf0f4f8))
        }
    }
    let mut im = im.outlined();
    if season == 3 {
        snow(&mut im, 4)
    }
    // the outline closes it off at the foot, and the water has to open it again
    let (w, h) = (im.w, im.h);
    for y in h - 3..h {
        im.rect(0, y, w, 1, 0)
    }
    waterline(&mut im, 2, h - 6, w - 4, season);
    im
}

/// The top of the chapel tower, with a slatted window where the bell used to speak.
fn steeple(season: usize) -> Img {
    let (w, h) = (52, 96);
    let mut im = Img::new(w, h);
    let stone = rgb(0x9c968a);
    for y in 46..94 {
        for x in 8..44 {
            let (row, off) = (y / 6, (y / 6 % 2) * 5);
            let joint = y % 6 == 5 || (x + off) % 10 == 0;
            let l = if x < 13 {
                0.9
            } else if x > 38 {
                -1.1
            } else {
                0.1
            };
            let l = l + (hf((x + off) / 10, row, 811) - 0.5) * 1.1 + if joint { -1.0 } else { 0.0 };
            let damp = (y - 74).max(0) as f32 / 26.0;
            im.set(x, y, mix(tone(stone, l), rgb(0x54644c), damp * 0.7))
        }
    }
    // a cap of split oak, with a lean on it
    for y in 4..48 {
        let t = (y - 4) as f32 / 44.0;
        let half = 1.0 + t * 20.0;
        let cx = 26.0 + (1.0 - t) * 3.0;
        for x in (cx - half) as i32..=(cx + half) as i32 {
            let d = (x as f32 - cx) / half;
            let shingle = (y % 5 == 4) as i32 as f32 * -1.2 + if (x + y / 5 * 3) % 6 == 0 { -0.7 } else { 0.0 };
            im.set(x, y, tone(rgb(0x74706c), 0.9 - d * 1.5 + shingle + (hf(x / 6, y / 5, 812) - 0.5) * 1.2))
        }
    }
    im.rect(5, 47, 42, 2, rgb(0x54504e));
    // iron at the top, bent
    im.rect(28, 0, 1, 6, rgb(0x3c3a40));
    im.rect(26, 2, 6, 1, rgb(0x3c3a40));
    for (x, y, hgt) in [(19, 54, 22)] {
        for j in 0..hgt {
            let half = if j < 5 { (j as f32 * 1.6) as i32 + 1 } else { 7 };
            for i in -half..half {
                let c = if j % 4 == 0 {
                    0x8c8272
                } else if j % 4 == 1 {
                    0x6c6456
                } else {
                    0x26282c
                };
                im.set(x + 7 + i, y + j, rgb(c))
            }
        }
        im.rect(x - 2, y + hgt, 18, 2, tone(stone, 1.3));
        im.rect(x - 2, y + hgt + 2, 18, 1, tone(stone, -1.6))
    }
    let mut im = im.outlined();
    if season == 3 {
        snow(&mut im, 4)
    }
    let (w, h) = (im.w, im.h);
    im.rect(0, h - 3, w, 3, 0);
    waterline(&mut im, 9, h - 6, w - 18, season);
    im
}

/// Woven hazel between stakes, across the whole of the way. `var` 1 is pulled aside.
fn hurdle(open: bool) -> Img {
    let mut im = Img::new(56, 28);
    if open {
        // leaning on a stake at the side
        for y in 2..26 {
            for x in 0..13 {
                let c = if (x / 2 + y / 3) % 2 == 0 { 0xb08c58 } else { 0x86683f };
                im.set(x + 1 + (26 - y) / 8, y, tone(rgb(c), if x < 3 { 0.8 } else { 0.0 }))
            }
        }
        im.rect(2, 0, 3, 27, rgb(0x6c5238));
        im.rect(2, 0, 1, 27, rgb(0x94724c));
        return im;
    }
    for y in 5..24 {
        for x in 2..54 {
            // one rod over, the next one under
            let (bay, row) = (x / 7, (y - 5) / 3);
            let over = (bay + row) % 2 == 0;
            let k = (y - 5) % 3;
            let l = [0.9, 0.0, -1.3][k as usize] + if over { 0.3 } else { -0.7 } + (hf(x / 9, row, 821) - 0.5) * 0.9;
            im.set(x, y, tone(rgb(0xa4845a), l))
        }
    }
    for x in [1, 15, 29, 43, 52] {
        im.rect(x, 1, 3, 26, rgb(0x6c5238));
        im.rect(x, 1, 1, 26, rgb(0x94724c));
        im.rect(x, 0, 3, 1, rgb(0xb89468))
    }
    // the cord goes round to the other side, and the knot is there too
    for (x, y) in [(12, 9), (12, 17), (47, 10), (47, 18)] {
        im.rect(x, y, 7, 2, rgb(0xd8c8a0));
        im.rect(x, y + 2, 7, 1, rgb(0x8c7c5c))
    }
    im
}

/// A bell with a good crack in it, hung in a frame made out of a door.
fn fenbell() -> Img {
    let mut im = Img::new(36, 46);
    for x in [3, 29] {
        beam(&mut im, x, 6, 4, 39, 0x7c6a54)
    }
    beam(&mut im, 0, 4, 36, 5, 0x8c785c);
    for (x, d) in [(7, 1), (28, -1)] {
        for k in 0..7 {
            im.rect(x + d * k, 15 - k, 2, 2, rgb(0x64543f))
        }
    }
    let c = rgb(0xa08c54);
    for y in 0..19 {
        let half = if y < 4 {
            3 + y
        } else if y > 15 {
            8 + (y - 15)
        } else {
            7 + (y - 4) / 8
        };
        for x in -half..=half {
            im.set(18 + x, 11 + y, tone(c, 0.9 - (x + half) as f32 / half as f32 * 1.1 + if y == 15 { -1.0 } else { 0.0 }))
        }
    }
    im.rect(14, 14, 2, 9, tone(c, 2.0));
    im.line(21, 30, 20, 24, rgb(0x2c2824));
    im.line(20, 24, 22, 20, rgb(0x2c2824));
    im.rect(17, 30, 3, 3, rgb(0x3c3a40));
    // the rope, worn pale at the height of a hand
    im.rect(18, 33, 1, 10, rgb(0xc8b890));
    im.rect(17, 40, 3, 3, rgb(0xe0d4b0));
    im
}

/// A post with a board on it, and a name that somebody goes over with paint every spring.
fn namepost(var: u32, lit: bool) -> Img {
    let mut im = Img::new(18, 32);
    beam(&mut im, 7, 8, 4, 23, 0x746450);
    beam(&mut im, 1, 5, 16, 10, 0xa08c68);
    let n = 5 + (hash(var as i32, 3, 831) % 6) as i32;
    for i in 0..n {
        if i % 3 != 2 {
            im.rect(4 + i, 8 + (hash(i, var as i32, 832) % 2) as i32, 1, 3, rgb(0xf0e8d4))
        }
    }
    im.rect(4, 12, n, 1, rgb(0xd0c4a4));
    // a tin lamp on a nail
    im.rect(13, 16, 1, 2, rgb(0x4c4a50));
    im.rect(11, 18, 5, 6, rgb(0x5c5a60));
    im.rect(12, 19, 3, 4, rgb(if lit { 0xffdc88 } else { 0x9cacac }));
    if lit {
        im.rect(13, 20, 1, 3, rgb(0xfff8dc))
    }
    im
}

fn punt() -> Img {
    let mut im = Img::new(58, 22);
    for x in 0..58 {
        let u = (x as f32 - 29.0).abs() / 29.0;
        let (top, foot) = (7 + ((1.0 - u * u) * 2.0) as i32, 19 - (u.powi(4) * 8.0) as i32);
        for y in top..foot {
            let c = if y < top + 2 {
                tone(rgb(0xa48c64), 1.2)
            } else if y < top + 6 {
                tone(rgb(0x5c4c3c), if x % 14 == 0 { -1.0 } else { 0.0 })
            } else {
                tone(rgb(0x847050), (top + 8 - y) as f32 * 0.35)
            };
            im.set(x, y, c)
        }
    }
    for x in [13, 38] {
        im.rect(x, 9, 7, 4, rgb(0xa88c60));
        im.rect(x, 9, 7, 1, rgb(0xccb080))
    }
    // the pole lies along it
    im.line(4, 8, 54, 3, rgb(0xc8a870));
    im.line(4, 9, 54, 4, rgb(0x7c6444));
    im
}

/// A long basket that is easy to get into.
fn eeltrap(up: bool) -> Img {
    let (w, h) = if up { (18, 32) } else { (18, 20) };
    let mut im = Img::new(w, h);
    for y in 0..h - 2 {
        let t = y as f32 / (h - 2) as f32;
        let half = 3.0 + (t * PI * 0.9).sin() * 4.5;
        for x in (9.0 - half) as i32..(9.0 + half) as i32 {
            let weave = (x + (y / 2 % 2)) % 3 == 0;
            im.set(x, y + 1, tone(rgb(0xa8844c), 0.8 - (x as f32 - 9.0 + half) / half * 0.9 + if weave { -1.1 } else { 0.0 }))
        }
        if y % 7 == 5 {
            for x in (9.0 - half) as i32..(9.0 + half) as i32 {
                im.set(x, y + 1, rgb(0x6c5030))
            }
        }
    }
    im.ell(9.0, 2.5, 3.2, 1.8, rgb(0x2c2420));
    im
}

/// Sheaves of cut reed standing together to dry, tied at the waist.
fn reedstack(season: usize) -> Img {
    let mut im = Img::new(36, 40);
    // four sheaves lean their heads together; each is a wedge of stalks, pale on the side where the light is
    for (k, (foot, head)) in [(7, 14), (29, 22), (13, 16), (23, 20)].into_iter().enumerate() {
        for y in 7..39 {
            let t = (y - 7) as f32 / 31.0;
            let mid = head as f32 + (foot - head) as f32 * t;
            let half = 2.2 + (t - 0.35).abs() * 7.5;
            for x in (mid - half) as i32..=(mid + half) as i32 {
                let u = (x as f32 - mid) / half;
                let stalk = (hf(x + k as i32 * 7 - (t * 3.0 * u) as i32, k as i32, 841) - 0.5) * 2.2;
                let c = tone(rgb(0xc0a868), 0.5 - u * 0.9 + stalk - if k < 2 { 0.7 } else { 0.0 });
                im.set(x, y, c)
            }
        }
        for s in 0..5 {
            let x = head - 4 + s * 2;
            let y = 2 + (hash(s, k as i32, 842) % 4) as i32;
            im.rect(x, y, 1, 7, rgb(0x8c7450));
            im.set(x, y, rgb(0xb89c6c))
        }
    }
    for x in 9..28 {
        im.rect(x, 17 + rise(x - 9, 19, 2), 1, 2, rgb(0x6c5434))
    }
    if season == 3 {
        im.outline();
        snow(&mut im, 3)
    }
    im
}

fn peatstack(season: usize) -> Img {
    let mut im = Img::new(36, 26);
    for (row, n) in [(0, 5), (1, 4), (2, 3)] {
        for k in 0..n {
            let (x, y) = (1 + row * 3 + k * 7, 18 - row * 7);
            let c = tone(rgb(0x5c4638), (hash(k, row, 851) % 5) as f32 * 0.25 - 0.5);
            im.rect(x, y, 6, 6, c);
            im.rect(x, y, 6, 1, tone(c, 1.5));
            im.rect(x, y + 1, 1, 5, tone(c, 0.7));
            im.rect(x, y + 5, 6, 1, tone(c, -1.3));
            im.set(x + 3, y + 3, tone(c, 1.0))
        }
    }
    let mut im = im.outlined();
    if season == 3 {
        snow(&mut im, 3)
    }
    im
}

/// A trench with straight sides and black water in the bottom of it, cut a spit at a time.
fn peatcut(season: usize) -> Img {
    let mut im = Img::new(48, 32);
    for y in 2..31 {
        for x in 1..47 {
            let c = if y < 5 {
                tone(rgb(0x6c5644), 0.6)
            } else if y < 14 {
                // the face of the cut: one mark for each spit
                let k = (x + (y / 5 % 2) * 3) % 7;
                tone(
                    rgb(0x4c3a30),
                    if k == 0 {
                        -1.0
                    } else if k == 1 {
                        0.9
                    } else {
                        0.1
                    } - (y - 5) as f32 * 0.08,
                )
            } else if season == 3 {
                tone(rgb(0xb4c4cc), if (x + y * 2) % 17 == 0 { 0.8 } else { 0.0 })
            } else {
                tone(rgb(0x2c3434), if hash(x / 6, y / 2, 852) % 7 == 0 { 1.4 } else { 0.0 })
            };
            im.set(x, y, c)
        }
    }
    im.rect(1, 2, 2, 29, rgb(0x6c5644));
    im.rect(45, 2, 2, 29, rgb(0x40322a));
    // the spade was left standing in it
    im.rect(33, 0, 2, 17, rgb(0xa88458));
    im.rect(31, 0, 6, 2, rgb(0x8c6c48));
    im
}

/// It drowned standing up.
fn deadtree(season: usize, var: u32) -> Img {
    let mut im = Img::new(48, 74);
    let c = rgb(0x8c8478);
    let flip = var % 2 == 0;
    let limb = |im: &mut Img, x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
        im.thick(x0 + 0.8, y0, x1 + 0.8, y1, r, tone(c, -1.2));
        im.thick(x0, y0, x1, y1, r * 0.8, c);
        im.thick(x0 - r * 0.4, y0, x1 - r * 0.2, y1, (r * 0.3).max(0.4), tone(c, 1.2))
    };
    limb(&mut im, 24.0, 72.0, 23.0, 40.0, 4.2);
    limb(&mut im, 23.0, 44.0, 27.0, 22.0, 2.8);
    limb(&mut im, 23.0, 42.0, 11.0, 27.0, 2.2);
    limb(&mut im, 12.0, 28.0, 8.0, 14.0, 1.3);
    limb(&mut im, 14.0, 31.0, 4.0, 28.0, 1.0);
    limb(&mut im, 27.0, 24.0, 22.0, 8.0, 1.5);
    limb(&mut im, 26.0, 29.0, 38.0, 17.0, 1.7);
    limb(&mut im, 37.0, 18.0, 43.0, 7.0, 0.9);
    limb(&mut im, 33.0, 22.0, 42.0, 23.0, 0.8);
    for (x, y) in [(20, 68), (28, 69), (17, 71), (31, 71)] {
        im.ell(x as f32, y as f32, 4.0, 2.2, tone(c, -0.6))
    }
    im.ell(25.0, 50.0, 1.8, 2.8, rgb(0x342e2c));
    let mut im = if flip { im.flip() } else { im };
    im.outline();
    if season == 3 {
        snow(&mut im, 2)
    }
    im
}

fn bulrush(season: usize, var: u32) -> Img {
    let mut im = Img::new(20, 34);
    let leaf = [0x7c9c54u32, 0x6c8c48, 0xa8945c, 0xb8a884][season];
    for k in 0..11 {
        let r = |i: i32| (hash(k, i, var % 7 + 861) % 1000) as f32 / 1000.0;
        let foot = 3.0 + r(0) * 14.0;
        let tall = 13.0 + r(1) * 15.0;
        let lean = (r(2) - 0.5) * 7.0;
        let c = tone(rgb(leaf), (r(3) - 0.6) * 1.8);
        for s in 0..tall as i32 {
            let t = s as f32 / tall;
            im.set((foot + lean * t * t) as i32, 31 - s, c)
        }
        if k % 4 == 0 {
            let (x, y) = ((foot + lean) as i32, 31 - tall as i32);
            im.rect(x, y - 4, 2, 6, rgb(0x6c4830));
            im.rect(x, y - 4, 1, 6, rgb(0x94684a));
            im.rect(x, y - 7, 1, 3, rgb(0xb89c6c))
        }
    }
    if season == 3 {
        for x in 3..17 {
            if hash(x, var as i32, 863) % 3 != 0 {
                im.rect(x, 31, 1, 2, rgb(0xe4ecf0))
            }
        }
    }
    im
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let im = match a.kind {
        "sunkroof" => return Some(sunkroof(a.var, a.season)),
        "steeple" => return Some(steeple(a.season)),
        "deadtree" => return Some(deadtree(a.season, a.var)),
        "bulrush" => return Some(bulrush(a.season, a.var)),
        "peatstack" => return Some(peatstack(a.season)),
        "hurdle" => hurdle(a.lit),
        "fenbell" => fenbell(),
        "namepost" => namepost(a.var, a.lit),
        "punt" => punt(),
        "eeltrap" => eeltrap(a.var == 1),
        "reedstack" => reedstack(a.season),
        "peatcut" => peatcut(a.season),
        _ => return None,
    };
    Some(finish(im, a.season == 3 && matches!(a.kind, "fenbell" | "namepost" | "punt" | "hurdle")))
}

/// A tin lamp on a ring, to carry.
pub fn handlamp() -> Img {
    Img::text(
        &["..###..", ".#...#.", ".#####.", "#yyyyy#", "#ywwwy#", "#ywwwy#", "#yyyyy#", ".#####."],
        &[('#', rgb(0x3c3430)), ('y', rgb(0xf0b048)), ('w', rgb(0xfff4d0))],
    )
}
