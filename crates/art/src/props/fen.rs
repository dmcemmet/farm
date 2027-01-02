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
/// `dry`: with walls to stand on. `new`: cut this year, and no holes in it.
fn sunkroof(var: u32, season: usize, dry: bool, new: bool) -> Img {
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
            let gone = !new
                && t > 4.0
                && (broken == 1 && hole > 0.68 || broken == 2 && hole + (x - w + 30).max(0) as f32 * 0.018 > 0.84);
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
                let c = tone(rgb(if new { 0xb89c60 } else { THATCH }), 0.5 - d * 0.5 + strand + course - t * 0.03);
                if !new && noise(x as f32 / 8.0, y as f32 / 5.0, var + 806) + t * 0.008 > 0.6 {
                    mix(c, tone(moss, strand), 0.75)
                } else {
                    c
                }
            };
            // and the snow lies on it down to a soft edge, with the last of the thatch showing
            let edge = depth as f32 * 0.66 + (noise(x as f32 / 8.0, var as f32 * 2.0, 807) - 0.5) * 13.0;
            let c = match (edge - t) as i32 {
                _ if season != 3 || gone => c,
                k if k > 2 => tone(rgb(0xe8eff8), if noise(x as f32 / 5.0, y as f32 / 3.0, 808) > 0.6 { 0.5 } else { 0.0 }),
                1..=2 => rgb(0xcfdcf0),
                0 => rgb(0xa8bce0),
                _ => c,
            };
            im.set(x, y, c)
        }
    }
    // the ridge, sewn down with hazel
    for x in 9..w - 9 {
        let sag = if new { 0 } else { 1 } * (((x - 9) as f32 / (w - 18) as f32 * PI).sin() * (1.0 + (var % 3) as f32)) as i32;
        for k in 0..5 {
            let c = if season == 3 { [0xffffff, 0xf4f8ff, 0xe8eff8, 0xdce6f4, 0xcfdcf0][k as usize] } else { 0x94825a };
            im.set(x, top - 2 + sag + k, tone(rgb(c), if season == 3 { 0.0 } else { [1.5, 0.7, 0.0, -0.6, -1.4][k as usize] }))
        }
        if x % 8 < 2 && season != 3 {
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
    if dry {
        return im;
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
fn steeple(season: usize, dry: bool) -> Img {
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
            // too steep to hold much: it has caught on the side the wind comes from, a course at a time
            let drift = season == 3 && y % 5 < 4 && d < noise(x as f32 / 6.0, (y / 5) as f32 * 0.8, 813) * 1.9 - 0.75;
            let c = if drift { rgb(if y % 5 == 3 { 0xc4d4ec } else { 0xeaf0f9 }) } else { rgb(0x74706c) };
            let l = if drift { -d * 0.3 } else { 0.9 - d * 1.5 + shingle + (hf(x / 6, y / 5, 812) - 0.5) * 1.2 };
            im.set(x, y, tone(c, l))
        }
    }
    im.rect(5, 47, 42, 2, rgb(0x54504e));
    if season == 3 {
        im.rect(5, 46, 42, 2, rgb(0xf0f4fa))
    }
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
    if dry {
        return im;
    }
    let (w, h) = (im.w, im.h);
    im.rect(0, h - 3, w, 3, 0);
    waterline(&mut im, 9, h - 6, w - 18, season);
    im
}

/// How far up the water used to come, on anything that stood in it.
fn tide(c: u32, x: i32, above: i32) -> u32 {
    let wob = (noise(x as f32 / 9.0, above as f32 / 20.0, 881) * 5.0) as i32;
    match above + wob {
        k if k > 31 => c,
        30..=31 => mix(c, rgb(0xb0b494), 0.5),
        k => mix(c, rgb(if k < 9 { 0x5c5444 } else { 0x5c6c4c }), if k < 9 { 0.62 } else { 0.42 }),
    }
}

/// One of the nine, with all of itself showing.
fn mudhouse(var: u32, season: usize, new: bool, lit: bool) -> Img {
    let roof = sunkroof(var, season, true, new);
    let tide = |c: u32, x: i32, above: i32| if new { c } else { tide(c, x, above) };
    let wash = [0xe4dcc8u32, 0xe0c8a8, 0xd8dccc, 0xe8d8b0, 0xdcd4d0, 0xe4d0bc, 0xd4dcd8, 0xe8e0d0, 0xdcd8b8][var as usize % 9];
    let (w, wall) = (roof.w, 31);
    let h = roof.h + wall - 6;
    let mut im = Img::new(w, h);
    let (x0, x1, y0) = (8, w - 8, h - wall);
    let door = [0x4c6c88u32, 0x8c5040, 0x5c7448, 0x94804c, 0x6c6470, 0x447470, 0x80604c, 0x586c94, 0x8c7c68][var as usize % 9];
    let beam = rgb(0x5c4c3c);
    for y in y0..h - 1 {
        for x in x0..x1 {
            let daub = tone(
                rgb(if new { wash } else { 0xb4a888 }),
                if new { 0.5 } else { 1.0 } * (noise(x as f32 / 7.0, y as f32 / 5.0, var + 882) - 0.5) * 1.8
                    - ((x - x0) as f32 / 90.0),
            );
            // where the daub has gone, the laths are left
            let hole = noise(x as f32 / 8.0 + var as f32 * 5.0, y as f32 / 7.0, 883) > 0.74;
            let c = if hole { tone(rgb(0x84705c), if (x + y) % 3 == 0 { -1.6 } else { 0.0 }) } else { daub };
            im.set(x, y, tide(c, x, h - y))
        }
    }
    let post = |im: &mut Img, x: i32, y: i32, w: i32, hh: i32| {
        for yy in y..y + hh {
            for xx in x..x + w {
                let c = tone(beam, if xx == x || yy == y { 0.7 } else { -0.2 } + (hf(xx, yy / 3, 884) - 0.5) * 0.8);
                im.set(xx, yy, tide(c, xx, h - yy))
            }
        }
    };
    for x in [x0, x0 + 18, x1 - 21, x1 - 3] {
        post(&mut im, x, y0, 3, wall - 1)
    }
    post(&mut im, x0, y0 + 13, x1 - x0, 2);
    post(&mut im, x0, h - 4, x1 - x0, 3);
    // the door, which stuck, and a window on either side with the shutters hanging
    let dx = w / 2 - 6;
    for y in h - 23..h - 1 {
        for x in dx..dx + 12 {
            let c = tone(rgb(door), if (x - dx) % 4 == 3 { -1.1 } else { 0.4 } + (hf(x, y / 4, 885) - 0.5) * 1.2);
            im.set(x, y, mix(c, tide(c, x, h - y), 0.55))
        }
    }
    im.rect(dx - 1, h - 24, 14, 1, tone(beam, 1.0));
    im.rect(dx + 9, h - 12, 2, 2, rgb(0xb89858));
    im.rect(dx - 2, h - 2, 16, 2, rgb(0x8c8478));
    for (k, x) in [x0 + 5, x1 - 15].into_iter().enumerate() {
        im.rect(
            x,
            h - 24,
            10,
            9,
            rgb(if !new {
                0x23282a
            } else if lit {
                0xf8cc78
            } else {
                0x6c8c98
            }),
        );
        if new {
            im.rect(x, h - 23, 10, 2, rgb(if lit { 0xffe8a8 } else { 0x9cb8bc }));
            // curtains, and something on the sill
            for cx in [x, x + 8] {
                im.rect(cx, h - 23, 2, 7, rgb(0xe8e0d0))
            }
        }
        im.rect(x, h - 24, 10, 1, tone(beam, 0.8));
        im.rect(x + 4, h - 24, 1, 9, tone(beam, 0.2));
        im.rect(x - 1, h - 15, 12, 1, tone(beam, 1.2));
        let gone = hash(var as i32, k as i32, 886) % 3;
        if new {
            for sx in [x - 4, x + 11] {
                for j in 0..9 {
                    im.rect(sx, h - 24 + j, 3, 1, tone(rgb(door), if j % 3 == 2 { -0.9 } else { 0.5 }))
                }
            }
            im.rect(x - 1, h - 14, 12, 3, rgb(0x8c6c4c));
            for i in 0..11 {
                let c = match season {
                    3 => 0xf0f4f8,
                    _ if i % 3 == 1 => [0xe8d070, 0xd87868, 0xc88048][season],
                    _ => [0x6c9450, 0x608848, 0x8c8048][season],
                };
                im.rect(x - 1 + i, h - 16 + (i % 2), 1, 2, rgb(c))
            }
        } else if gone != 0 {
            // one shutter left, and that by one hinge
            for j in 0..9 {
                let lean = if gone == 2 { j / 3 } else { 0 };
                im.rect(x - 3 + lean, h - 24 + j, 3, 1, tone(rgb(door), if j % 3 == 2 { -0.9 } else { 0.3 }))
            }
        }
    }
    // weed hanging where the water let go of it
    for x in x0..if new { x0 } else { x1 } {
        if hash(x, var as i32, 887) % 7 == 0 {
            let n = 2 + (hash(x, 1, 887) % 6) as i32;
            im.rect(x, h - 30 + (hash(x, 2, 887) % 3) as i32, 1, n, rgb(0x5c6c40))
        }
    }
    let mut im = im.outlined();
    im.blit(&roof, (im.w - roof.w) / 2, 0);
    im
}

/// The whole of the chapel: the tower that was always there to see, and what it was the tower of.
fn mudchapel(season: usize, new: bool) -> Img {
    let foul = |c: u32, x: i32, above: i32| match (new, above) {
        (false, _) => tide(c, x, above),
        (_, 30..=31) => mix(c, rgb(0x7c8c5c), 0.6),
        (_, k) if k < 30 => mix(c, rgb(0xe8e4d8), 0.55),
        _ => c,
    };
    let top = steeple(season, true);
    let (w, more) = (top.w, 30);
    let mut im = Img::new(w, top.h + more - 3);
    let h = im.h;
    let stone = rgb(0x9c968a);
    for y in top.h - 6..h - 1 {
        for x in 7..w - 7 {
            let (row, off) = (y / 6, (y / 6 % 2) * 5);
            let joint = y % 6 == 5 || (x + off) % 10 == 0;
            let l = if x < 12 {
                0.9
            } else if x > w - 13 {
                -1.1
            } else {
                0.1
            };
            let l = l + (hf((x + off) / 10, row, 811) - 0.5) * 1.1 + if joint { -1.0 } else { 0.0 };
            im.set(x, y, foul(tone(stone, l), x, h - y))
        }
    }
    // the door, in a round arch
    for y in h - 25..h - 1 {
        for x in w / 2 - 8..w / 2 + 8 {
            let (dx, dy) = ((x - w / 2) as f32 + 0.5, (y - (h - 16)) as f32);
            let d = if dy < 0.0 { (dx * dx + dy * dy).sqrt() } else { dx.abs() };
            if d < 6.2 {
                let c = tone(rgb(0x5c4c40), if x % 4 == 0 { -1.3 } else { 0.2 + (hf(x, y / 4, 888) - 0.5) });
                im.set(x, y, c)
            } else if d < 8.2 {
                im.set(x, y, tone(stone, 1.0))
            }
        }
    }
    im.rect(w / 2 + 2, h - 11, 2, 2, rgb(0xb89858));
    im.rect(w / 2 - 10, h - 3, 20, 2, tone(stone, 1.2));
    let mut im = im.outlined();
    im.blit(&top, (im.w - top.w) / 2, 0);
    im
}

/// A house of these with the builders in: the new thatch half on, poles all round it, and a stack of reed.
fn raising(mut im: Img) -> Img {
    let (w, h) = (im.w, im.h);
    for x in [3, w / 3, w * 2 / 3, w - 5] {
        im.rect(x, 12, 2, h - 12, rgb(0xb08c60));
        im.rect(x + 1, 12, 1, h - 12, rgb(0x7c5c3c))
    }
    for y in [18, h - 30] {
        im.rect(1, y, w - 2, 2, rgb(0xc8a474));
        im.rect(1, y + 2, w - 2, 1, rgb(0x6c5038))
    }
    for y in (h - 28..h - 2).step_by(5) {
        im.rect(w - 15, y, 8, 1, rgb(0xd0a874))
    }
    im.rect(w - 16, h - 30, 1, 29, rgb(0xd8b480));
    im.rect(w - 7, h - 30, 1, 29, rgb(0x8a6844));
    for (k, n) in [(0, 15), (1, 11), (2, 6)] {
        for x in 0..n {
            im.rect(7 + k * 2 + x, h - 6 - k * 5, 1, 5, tone(rgb(0xc0a468), (hf(x, k, 894) - 0.5) * 1.6))
        }
    }
    im
}
/// A piece of the green for the plans: grass with a ditch beside it, the pump, a fence and a goose.
fn greenplot(season: usize) -> Img {
    let mut im = Img::new(104, 78);
    let g = ramp([0x7cae48, 0x589844, 0xc0a048, 0xdce6ec][season % 4]);
    im.ell(52.0, 48.0, 50.0, 27.0, rgb(0x6a5a44));
    im.ell(52.0, 46.0, 50.0, 27.0, g[1]);
    im.ell(52.0, 44.5, 49.0, 26.0, g[2]);
    // the ditch
    im.poly(
        &[(20.0, 66.0), (46.0, 56.0), (72.0, 57.0), (88.0, 62.0), (80.0, 66.0), (58.0, 62.5), (38.0, 65.0), (28.0, 69.0)],
        rgb(0x3c5c64),
    );
    im.poly(&[(26.0, 66.0), (46.0, 58.5), (70.0, 59.0), (80.0, 62.0), (58.0, 60.0), (40.0, 62.5)], rgb(0x5c8490));
    for i in 0..54 {
        let (a, r) = (i as f32 * 2.4, (i as f32 / 54.0).sqrt());
        let (x, y) = ((52.0 + a.cos() * r * 45.0) as i32, (43.0 + a.sin() * r * 22.0) as i32);
        if y > 53 {
            continue;
        }
        im.rect(x, y - 1, 1, 2, g[if i % 3 == 0 { 1 } else { 3 }]);
        im.set(x + 1, y, g[3]);
        if season < 2 && i % 4 == 0 {
            im.rect(x, y - 3, 2, 2, rgb([0xf4ecd0, 0xe8b848, 0xd06858][i % 3]))
        }
    }
    im.blit(&reedfence(season), 8, 22);
    im.blit(&reedfence(season), 30, 20);
    im.blit(&mudpump(true), 66, 12);
    // the goose
    let (w, d) = (rgb(0xf4f0e4), rgb(0xd0c8b8));
    im.ell(36.0, 46.0, 7.0, 4.2, w);
    im.ell(34.0, 46.6, 4.5, 2.4, d);
    im.poly(&[(28.0, 44.0), (26.0, 42.0), (31.0, 43.0)], w);
    im.thick(41.0, 44.0, 43.0, 36.0, 1.3, w);
    im.ell(43.6, 35.0, 2.2, 1.8, w);
    im.rect(46, 35, 3, 1, rgb(0xe08a38));
    im.set(44, 34, rgb(0x2c2424));
    for x in [35, 38] {
        im.rect(x, 50, 1, 3, rgb(0xe08a38));
        im.rect(x, 52, 2, 1, rgb(0xe08a38))
    }
    im
}
fn reedfence(season: usize) -> Img {
    let mut im = Img::new(34, 20);
    for x in (2..32).step_by(7) {
        beam(&mut im, x, 5, 3, 14, 0x94785c)
    }
    for (k, y) in [7, 10, 13, 16].into_iter().enumerate() {
        for x in 1..33 {
            let over = (x / 7 + k as i32) % 2 == 0;
            if over || (x - 2) % 7 > 2 {
                im.rect(x, y, 1, 2, tone(rgb(0xb09468), if over { 0.4 } else { -0.7 } + (hf(x / 3, y, 895) - 0.5) * 0.8))
            }
        }
    }
    if season == 3 {
        im.rect(1, 5, 32, 2, rgb(0xf0f4f8))
    }
    im
}

fn mudfence() -> Img {
    let mut im = Img::new(34, 20);
    for (x, h, lean) in [(3, 15, 1), (12, 11, 0), (21, 14, -2), (29, 8, 1)] {
        for j in 0..h {
            let y = 18 - j;
            let c = tone(rgb(0x7c6c58), (hf(x, j / 3, 889) - 0.5) * 1.4);
            im.rect(x + lean * j / h, y, 3, 1, tide(c, x, j + 4));
            im.set(x + lean * j / h, y, tone(c, 0.7))
        }
    }
    im.line(2, 8, 21, 10, rgb(0x6c5c4c));
    im.line(2, 9, 21, 11, rgb(0x54483c));
    im.line(12, 14, 31, 17, rgb(0x6c5c4c));
    im
}
fn mudpump(new: bool) -> Img {
    let mut im = Img::new(18, 30);
    let c = ramp(if new { 0x4c7c70 } else { 0x5c6c64 });
    im.rect(7, 8, 5, 20, c[1]);
    im.rect(7, 8, 2, 20, c[3]);
    im.rect(6, 5, 7, 4, c[2]);
    im.rect(6, 5, 7, 1, c[4]);
    im.rect(5, 26, 9, 3, c[1]);
    im.rect(2, 13, 6, 2, c[2]);
    im.rect(2, 15, 2, 2, c[1]);
    im.thick(12.0, 8.0, 15.0, 19.0, 1.0, rgb(0x8c5c40));
    im.ell(15.0, 19.5, 1.6, 1.6, rgb(0xa06c4c));
    im
}
fn mudcart() -> Img {
    let mut im = Img::new(36, 26);
    for y in 8..17 {
        for x in 2..29 {
            let c = tone(rgb(0x7c6850), if (y - 8) % 3 == 2 { -1.2 } else { 0.3 } + (hf(x / 5, y, 890) - 0.5) * 1.2);
            im.set(x, y, tide(c, x, 26 - y))
        }
    }
    im.rect(2, 7, 27, 1, rgb(0xa08c70));
    im.thick(28.0, 15.0, 35.0, 22.0, 1.2, rgb(0x6c5c48));
    // half a wheel, and the rest of it is in the mud
    for k in 0..40 {
        let a = PI + k as f32 / 40.0 * PI;
        im.rect((13.0 + a.cos() * 8.0) as i32, (23.0 + a.sin() * 8.0) as i32, 2, 2, rgb(0x54463a))
    }
    for a in [-2.6f32, -1.57, -0.6] {
        im.line(13, 23, (13.0 + a.cos() * 7.0) as i32, (23.0 + a.sin() * 7.0) as i32, rgb(0x6c5c48))
    }
    for x in 6..18 {
        im.rect(x, 5 + (hash(x, 1, 891) % 2) as i32, 1, 3, rgb([0xb09c60, 0x94804c][x as usize % 2]))
    }
    im
}
fn weedheap() -> Img {
    let mut im = Img::new(18, 10);
    for k in 0..26 {
        let r = |i: i32| hf(k, i, 892);
        let (x, y) = (2.0 + r(1) * 13.0, 3.0 + r(2) * 4.0);
        im.line(x as i32, y as i32, (x + 2.0 - r(3) * 6.0) as i32, 8, rgb([0x5c6c40, 0x6c7c48, 0x4c5838][k as usize % 3]))
    }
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
        "sunkroof" => return Some(sunkroof(a.var, a.season, false, false)),
        "mudhouse" => return Some(mudhouse(a.var, a.season, false, false)),
        "reedhouse" => return crate::build::building("reedhouse", a.var, a.season, a.lit).map(|b| b.0),
        "raisehouse" => return Some(raising(mudhouse(a.var, a.season, false, false))),
        "mudchapel" => return Some(mudchapel(a.season, false)),
        "reedchapel" => return Some(mudchapel(a.season, true)),
        "raisechapel" => return Some(raising(mudchapel(a.season, false))),
        "greenplot" => greenplot(a.season),
        "reedfence" => reedfence(a.season),
        "reedpump" => mudpump(true),
        "mudfence" => mudfence(),
        "mudpump" => mudpump(false),
        "mudcart" => mudcart(),
        "weedheap" => weedheap(),
        "steeple" => return Some(steeple(a.season, false)),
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
