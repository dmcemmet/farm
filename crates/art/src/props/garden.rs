//! What a farmer puts up only because it looks nice. Each has a look for every season.
use super::*;

/// Blossom for a season: three colours that go together, and the leaves.
fn palette(season: usize) -> ([u32; 3], u32) {
    [
        ([0xf0a0b0, 0xf8e0d0, 0xe8c860], 0x5a9c48),
        ([0xe87868, 0xf8d070, 0xf4ece0], 0x468c44),
        ([0xd8703c, 0xe8b048, 0xb85040], 0x7c8840),
        ([0xc83c40, 0xe4e8e0, 0xc83c40], 0x4c7a5c),
    ][season]
}

/// One flower of five pixels, or a winter berry.
fn flower(im: &mut Img, x: i32, y: i32, c: u32, season: usize) {
    let c = rgb(c);
    if season == 3 {
        im.rect(x, y, 2, 2, c);
        return im.set(x, y, tone(c, 1.6));
    }
    for (dx, dy, l) in [(0, -1, 0.7), (-1, 0, 0.3), (1, 0, -0.3), (0, 1, -0.9)] {
        im.set(x + dx, y + dy, tone(c, l))
    }
    im.set(x, y, rgb(0xf8dc80))
}

/// Rough old stone, lit from the left.
fn stone(x: i32, y: i32, u: f32, l: f32) -> u32 {
    let rough = (hash(x / 2, y / 2, 23) % 7) as f32 * 0.12 - 0.36;
    tone(rgb(0xa8a294), l - (u + 0.3).max(0.0) * 1.6 + rough)
}

/// A round slab: its top, and `h` rows of side.
fn slab(im: &mut Img, cx: f32, cy: f32, rx: f32, ry: f32, h: i32) {
    for k in (0..=h).rev() {
        im.ell_with(cx, cy + k as f32, rx, ry, |dx, _, x, y| stone(x, y, dx, if k == 0 { 1.2 } else { -0.8 }))
    }
}

/// A square post of stone.
fn pillar(im: &mut Img, x: i32, y: i32, w: i32, h: i32) {
    for (i, j) in (0..w).flat_map(|i| (0..h).map(move |j| (i, j))) {
        im.set(x + i, y + j, stone(x + i, y + j, i as f32 / w as f32 * 2.0 - 1.0, 0.5))
    }
}

/// Something a farmer set down, by its item's name. `beat` counts through its movement.
pub(super) fn draw(id: &str, season: usize, beat: u8, lit: bool) -> Option<Img> {
    let winter = season == 3;
    let (bloom, leaf) = palette(season);
    let mut im;
    match id {
        "bird_bath" => return Some(prop("birdbath", 0, season, 0, false, "")),
        "garden_sundial" => return Some(prop("sundial", 0, season, 0, false, "")),
        "topiary_tree" => {
            im = prop("topiary", 0, season, 0, false, "");
            if winter {
                snow(&mut im, 3)
            }
            return Some(im);
        }
        "brick_path" => return Some(bricks()),
        "stepping_path" => return Some(steps()),
        "flower_trough" => {
            // a long box on two feet, full to the brim
            im = Img::new(20, 22);
            for x in [3, 14] {
                im.rect(x, 18, 3, 3, rgb(0x5c3c28))
            }
            for y in 0..8 {
                for x in 1..19 {
                    let seam = y == 3 || y == 7;
                    let l = if y == 0 { 1.2 } else { 0.1 - (x as f32 - 4.0).max(0.0) * 0.05 } - seam as i32 as f32;
                    im.set(x, 11 + y, tone(rgb(0xa87448), l))
                }
            }
            im.rect(2, 11, 16, 1, rgb(0x4a3024));
            for (x, y, r) in [(4.0, 9.5, 3.6), (16.0, 9.5, 3.6), (8.0, 8.0, 4.0), (12.4, 8.0, 4.0)] {
                im.ball(x, y, r, r * 0.8, leaf)
            }
            for (i, (x, y)) in [(3, 9), (6, 6), (9, 9), (11, 5), (14, 8), (17, 10), (5, 12), (13, 12)].into_iter().enumerate() {
                flower(&mut im, x, y, bloom[i % 3], season)
            }
        }
        "rose_arch" => {
            // two posts a stride apart and a hoop over them, with a climber that has found the top
            im = Img::new(36, 48);
            let w = ramp(0xece4d4);
            for x in [3, 30] {
                im.rect(x, 15, 3, 32, w[2]);
                im.rect(x, 15, 1, 32, w[4]);
                im.rect(x + 2, 15, 1, 32, w[1])
            }
            for k in 0..=60 {
                let a = PI * k as f32 / 60.0;
                let (x, y) = (18.0 - a.cos() * 13.6, 16.0 - a.sin() * 11.0);
                im.rect(x as i32 - 1, y as i32 - 1, 3, 3, w[if k < 36 { 3 } else { 2 }])
            }
            let twig = rgb(0x6e5440);
            for k in 0..46 {
                let a = PI * k as f32 / 45.0;
                let wob = (hash(k, 3, 8) % 5) as f32 - 2.0;
                let (x, y) = (18.0 - a.cos() * 13.8 + wob * 0.5, 15.5 - a.sin() * 11.5 + wob * 0.6);
                if winter {
                    im.rect(x as i32, y as i32, 2, 1, twig)
                } else {
                    im.ball(x, y, 3.2, 2.7, leaf)
                }
            }
            for (n, px) in [4i32, 31].into_iter().enumerate() {
                for y in (17..45).step_by(3) {
                    let wob = (hash(y, n as i32, 9) % 4) as i32 - 2;
                    if winter {
                        im.rect(px + wob, y, 2, 3, twig)
                    } else if y < 38 || y % 2 == 0 {
                        im.ball((px + wob) as f32 + 0.5, y as f32, 2.6, 2.4, leaf)
                    }
                }
            }
            if winter {
                snow(&mut im, 3)
            } else {
                for k in 0..19 {
                    let a = PI * k as f32 / 18.0;
                    let j = (hash(k, 1, 4) % 5) as f32 - 2.0;
                    flower(
                        &mut im,
                        (18.0 - a.cos() * (13.6 + j * 0.5)) as i32,
                        (16.0 - a.sin() * (11.6 + j * 0.7)) as i32,
                        bloom[k as usize % 2],
                        season,
                    )
                }
                for (i, (x, y)) in
                    [(3, 20), (6, 26), (2, 31), (5, 37), (32, 19), (30, 25), (33, 30), (31, 36)].into_iter().enumerate()
                {
                    flower(&mut im, x, y, bloom[i % 2], season)
                }
            }
        }
        "garden_gnome" => {
            // he comes up to your knee, and he knows it
            im = Img::new(16, 26);
            im.ell(8.0, 23.0, 5.4, 2.0, rgb(0x6c5c4c));
            im.ball(8.0, 18.0, 5.0, 5.0, 0x5c8c84);
            im.rect(3, 19, 10, 2, rgb(0x5a3c2c));
            im.rect(7, 19, 2, 2, rgb(0xe0b850));
            im.rect(4, 22, 3, 2, rgb(0x3c3030));
            im.rect(9, 22, 3, 2, rgb(0x3c3030));
            im.ball(8.0, 11.6, 3.8, 3.4, 0xe8b898);
            im.blob(&[(3.6, 12.6), (12.4, 12.6), (11.6, 17.0), (8.0, 20.0), (4.4, 17.0)], rgb(0xf0ece4));
            for (x, y) in [(6, 15), (9, 16), (7, 18), (11, 14)] {
                im.set(x, y, rgb(0xc8c4c0))
            }
            im.rect(7, 12, 2, 2, rgb(0xd89078));
            im.set(6, 11, rgb(0x2c2428));
            im.set(10, 11, rgb(0x2c2428));
            let r = ramp(0xb84838);
            for y in 0..9 {
                let half = 0.6 + y as f32 * 0.56;
                let cx = 8.0 + (8 - y) as f32 * 0.16;
                for x in 0..16 {
                    let u = (x as f32 + 0.5 - cx) / half;
                    if u.abs() <= 1.0 {
                        im.set(
                            x,
                            1 + y,
                            r[if u < -0.3 {
                                3
                            } else if u < 0.4 {
                                2
                            } else {
                                1
                            }],
                        )
                    }
                }
            }
            if winter {
                snow(&mut im, 3)
            }
        }
        "pinwheel" => {
            // four folded sails on a stick; each beat is an eighth of a turn
            im = Img::new(20, 30);
            im.rect(9, 10, 2, 19, rgb(0xa87850));
            im.rect(9, 10, 1, 19, rgb(0xd0a470));
            let turn = beat as f32 * FRAC_PI_4 / 2.0;
            for k in 0..4 {
                let a = turn + k as f32 * FRAC_PI_2;
                let at = |r: f32, d: f32| (10.0 + (a + d).cos() * r, 10.0 + (a + d).sin() * r);
                let c = rgb([0xd86850, 0xf0d890, 0x5c9c98, 0xf0e8dc][k]);
                im.blob(&[(10.0, 10.0), at(5.0, -0.5), at(9.0, 0.0), at(5.6, 0.75)], c);
                im.blob(&[(10.0, 10.0), at(5.0, -0.5), at(5.6, 0.0)], tone(c, -1.2))
            }
            im.rect(9, 9, 2, 2, rgb(0xf8e090))
        }
        "garden_lantern" => {
            // low, wide-brimmed and made of stone, with a stub of candle in it
            im = Img::new(22, 32);
            slab(&mut im, 11.0, 27.0, 6.6, 2.6, 2);
            pillar(&mut im, 8, 19, 6, 8);
            slab(&mut im, 11.0, 18.4, 6.6, 2.6, 1);
            pillar(&mut im, 6, 10, 10, 8);
            let fire = if lit { [0xffc860, 0xfff0b0] } else { [0x40383c, 0x5c5450] };
            im.rect(8, 11, 6, 6, rgb(fire[0]));
            im.rect(10, 13, 2, 4, rgb(fire[1]));
            slab(&mut im, 11.0, 8.4, 9.6, 3.4, 1);
            slab(&mut im, 11.0, 6.0, 6.4, 2.6, 2);
            slab(&mut im, 11.0, 3.6, 2.4, 1.8, 2);
            if winter {
                snow(&mut im, 3)
            } else {
                for (x, y) in [(4, 9), (5, 10), (6, 27), (7, 28), (15, 28)] {
                    im.over(x, y, rgb(0x7c9050))
                }
            }
        }
        "garden_fountain" => {
            // a bowl on a stem in a round pool, small enough for one corner of a yard
            im = Img::new(32, 42);
            let wa = ramp(if winter { 0xb8d4e0 } else { 0x5a9cb8 });
            slab(&mut im, 16.0, 30.0, 14.6, 5.8, 5);
            im.ell(16.0, 30.2, 12.2, 4.4, tone(rgb(0xa8a294), -1.8));
            im.ell(16.0, 31.0, 11.6, 3.8, wa[2]);
            im.ell(14.6, 31.6, 7.8, 2.2, wa[3]);
            pillar(&mut im, 14, 15, 5, 16);
            slab(&mut im, 16.0, 14.4, 8.6, 3.2, 2);
            im.ell(16.0, 14.4, 7.0, 2.2, wa[2]);
            im.ell(15.0, 14.6, 4.4, 1.2, wa[3]);
            pillar(&mut im, 15, 7, 3, 7);
            im.ball(16.5, 6.0, 2.6, 2.6, 0xb8b2a4);
            for (n, x) in [8i32, 12, 20, 24].into_iter().enumerate() {
                let foot = if n % 3 == 0 { 30 } else { 32 };
                for y in 16..foot {
                    let c = if winter || (y + 4 - beat as i32 % 4 + n as i32) % 4 < 2 { wa[4] } else { wa[3] };
                    im.set(x, y, c)
                }
                if !winter {
                    im.rect(x - 1 - (beat as i32 + n as i32) % 2, foot, 3, 1, wa[4])
                }
            }
            if winter {
                im.line(10, 31, 15, 33, wa[4]);
                snow(&mut im, 2)
            }
        }
        _ => return None,
    }
    im.outline();
    Some(im)
}

/// Warm brick laid in a weave, worn at the corners. It repeats every tile.
fn bricks() -> Img {
    let mut im = Img::new(16, 16);
    im.px.fill(rgb(0x6c5448));
    let mut brick = |x: i32, y: i32, w: i32, h: i32, n: i32| {
        let c = rgb([0xb47458, 0xa86850, 0xbc8062, 0xa07058][(hash(n, 5, 31) % 4) as usize]);
        for (i, j) in (0..w - 1).flat_map(|i| (0..h - 1).map(move |j| (i, j))) {
            let l = if j == 0 {
                0.8
            } else if j == h - 2 {
                -0.7
            } else {
                0.1
            };
            im.set((x + i) % 16, (y + j) % 16, tone(c, l + (hash(x + i, y + j, 32) % 5) as f32 * 0.1 - 0.2))
        }
    };
    for (n, (x, y)) in [(0, 0), (8, 0), (0, 8), (8, 8)].into_iter().enumerate() {
        let n = n as i32 * 2;
        if (x + y) % 16 == 0 {
            brick(x, y, 8, 4, n);
            brick(x, y + 4, 8, 4, n + 1)
        } else {
            brick(x, y, 4, 8, n);
            brick(x + 4, y, 4, 8, n + 1)
        }
    }
    im
}

/// Three flat stones let into the grass.
fn steps() -> Img {
    let mut im = Img::new(16, 16);
    for (x, y, rx, ry, c) in [(4.6, 4.4, 3.8, 3.0, 0xa8a294), (11.6, 7.8, 3.6, 3.0, 0x9a9890), (5.4, 12.0, 3.8, 2.8, 0xb0a48c)] {
        im.ell(x, y + 0.9, rx, ry, tone(rgb(c), -2.2));
        im.ell_with(x, y, rx, ry, |dx, dy, px, py| {
            tone(rgb(c), 0.7 - (dx + dy) * 0.7 + (hash(px / 2, py / 2, 33) % 5) as f32 * 0.1)
        })
    }
    im
}
