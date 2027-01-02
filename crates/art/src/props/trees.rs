//! Trees at every age and season.
use super::*;

/// The colour of a tree's leaves in a season.
pub fn leaf_col(kind: u8, season: usize) -> u32 {
    match (kind, season) {
        (1, 3) => 0x4a8a78,
        (1, 2) => 0x3f7a50,
        (1, _) => 0x3a8058,
        (6, 3) => 0x6a9490,
        (6, _) => 0x4a7c78,
        (_, 3) => 0, // bare
        (4, 0) => 0xa8c868,
        (4, 1) => 0x84a858,
        (4, _) => 0xc8b858,
        (5, 0) => 0x88bc50,
        (5, 1) => 0x6c9c48,
        (5, _) => 0xe8b83c,
        (7, 0) => 0x78a858,
        (7, 1) => 0x5c8c4c,
        (7, _) => 0xb8743c,
        (8, 0) => 0x64a450,
        (8, 1) => 0x447c40,
        (8, _) => 0xb87838,
        (9, 0) => 0xa85c50,
        (9, 1) => 0x8a4a48,
        (9, _) => 0xa8583c,
        (0, 0) => 0x6cb848,
        (0, 1) => 0x4c9c40,
        (0, _) => 0xd8963a,
        (2, 0) => 0x98cc58,
        (2, 1) => 0x78b44c,
        (2, _) => 0xf0c848,
        (3, 0) => 0x7cc060,
        (3, 1) => 0x58a04c,
        (3, _) => 0xd8502e,
        (11, 0) => 0xf8b8d0,
        (12, 0) => 0xf8a8b0,
        (13, 0) => 0x88c868,
        (_, 0) => 0x80c454,
        (_, 1) => 0x5ca848,
        _ => 0xc8a040,
    }
}

/// Canopy only; its bottom centre sits 20 px above the tile's bottom edge and it sways separately from the trunk.
/// Bare winter trees come with their trunk and stand on the ground. `shape` 0 to 2 varies the outline.
pub fn tree_top(kind: u8, season: usize, fruit: u8, shape: u32) -> Img {
    let col = leaf_col(kind, season);
    let s = kind as u32 * 13 + 3 + shape * 41;
    if sim::farm::evergreen(kind) {
        // skirts of needles, widest at the foot: broad pines, slender spruces
        let (w, h, n, wide, gap) = if kind == 1 {
            (
                [56, 60, 52][shape as usize % 3],
                [60, 68, 54][shape as usize % 3],
                [5, 6, 4][shape as usize % 3],
                [22.0f32, 21.0, 20.0][shape as usize % 3],
                8.0f32,
            )
        } else {
            (
                [36, 40, 34][shape as usize % 3],
                [78, 70, 62][shape as usize % 3],
                [8, 7, 6][shape as usize % 3],
                [14.0, 15.5, 13.0][shape as usize % 3],
                7.6,
            )
        };
        let mut im = Img::new(w, h);
        let c = w / 2;
        let tiers: Vec<(f32, f32)> =
            (0..n).map(|i| (h as f32 - 9.0 - i as f32 * gap, wide * (1.0 - i as f32 / (n as f32 + 0.6)))).collect();
        let up = if kind == 1 { 17.0 } else { 14.0 };
        for (i, (y, w)) in tiers.iter().enumerate() {
            let r = [tone(rgb(col), -2.4), tone(rgb(col), -1.2), rgb(col), tone(rgb(col), 1.0), tone(rgb(col), 1.9)];
            for x in -(*w as i32)..=*w as i32 {
                let t = x as f32 / w;
                let drop = t.abs().powf(1.6) * if kind == 1 { 5.0 } else { 3.0 } + (hash(x / 3, i as i32, s) % 3) as f32;
                let top = y - up * (1.0 - t.abs()) - 2.0;
                for py in top as i32..(y + drop) as i32 {
                    let v = (py as f32 - top) / (y + drop - top);
                    let l = 3.6 - v * 2.6 - t * 1.0 + (hf(28 + x + py % 2, py / 2, s) - 0.5) * 1.7;
                    im.set(c + x, py, r[l.clamp(0.0, 4.0) as usize])
                }
            }
        }
        if kind == 6 && season < 3 {
            for i in 0..5 {
                let (x, y) = (c - 8 + (hash(i, 8, s) % 17) as i32, h / 3 + (hash(i, 9, s) % (h as u32 / 2)) as i32);
                if im.on(x, y + 3) && im.on(x, y) {
                    im.rect(x, y, 2, 4, rgb(0x9a6a48));
                    im.set(x, y, rgb(0xc89468))
                }
            }
        }
        im.outline();
        if season == 3 {
            let o = im.clone();
            for y in 0..h {
                for x in 0..w {
                    if !o.on(x, y) {
                        continue;
                    }
                    let e = tiers.iter().rposition(|t| t.0 >= y as f32).unwrap_or(0);
                    let lip = tiers[e].0 as i32 + (hash(x / 3, e as i32, 12) % 4) as i32 - 2 + (x - c).abs() / 9;
                    if (lip - 3..=lip).contains(&y) || y < tiers[n - 1].0 as i32 - 13 || hash(x / 2, y / 2, 5) % 9 == 0 {
                        im.set(x, y, if y == lip { rgb(0xb8cce0) } else { rgb(0xf4f8ff) })
                    }
                }
            }
        }
        return im;
    }
    if col == 0 {
        // the bones of each kind: how hard the boughs climb, how far they spread, where they hang
        struct Limb {
            turn: f32,
            keep: f32,
            hang: f32,
            seed: u32,
        }
        let (w, h, len, thick, depth, k) = match kind {
            4 => (64, 64, 13.0, 2.8, 4, Limb { turn: 0.42, keep: 0.8, hang: 0.34, seed: s }),
            5 => (32, 82, 15.0, 2.0, 5, Limb { turn: 0.17, keep: 0.8, hang: -0.12, seed: s }),
            7 => (52, 50, 9.0, 2.0, 4, Limb { turn: 0.5, keep: 0.8, hang: 0.08, seed: s }),
            8 | 9 => (76, 68, 14.0, 3.4, 5, Limb { turn: 0.42, keep: 0.79, hang: 0.03, seed: s }),
            _ => (56, 60, 13.0, 2.4, 4, Limb { turn: 0.38, keep: 0.75, hang: 0.0, seed: s }),
        };
        let mut im = Img::new(w, h);
        let b = ramp(match kind {
            2 => 0xd8d0d4,
            4 => 0x86705c,
            5 => 0xa89c8c,
            7 => 0x6e5a54,
            9 => 0x8c8684,
            _ => 0x7a5a50,
        });
        fn br(im: &mut Img, b: &[u32; 5], k: &Limb, x: f32, y: f32, a: f32, l: f32, w: f32, d: i32) {
            let (nx, ny) = (x + a.cos() * l, y + a.sin() * l);
            im.thick(x, y, nx, ny, w, b[2]);
            im.line(x as i32 + 1, y as i32, nx as i32 + 1, ny as i32, b[1]);
            if d > 0 {
                let h = hf(x as i32 * 7 + d, y as i32, k.seed);
                let sag = |a: f32| a + a.cos().signum() * k.hang * (4 - d) as f32 * 0.6;
                br(im, b, k, nx, ny, sag(a - k.turn - h * k.turn), l * k.keep, w * 0.68, d - 1);
                br(im, b, k, nx, ny, sag(a + k.turn + (1.0 - h) * k.turn), l * k.keep * 0.96, w * 0.68, d - 1)
            } else if k.hang > 0.2 {
                for q in 0..9 {
                    im.over(nx as i32, ny as i32 + q, b[1]);
                    if !im.on(nx as i32, ny as i32 + q) {
                        im.set(nx as i32, ny as i32 + q, b[2])
                    }
                }
            }
        }
        br(
            &mut im,
            &b,
            &k,
            w as f32 / 2.0,
            h as f32 - 1.0,
            -FRAC_PI_2 + (hf(1, 2, s) - 0.5) * if shape == 0 { 0.0 } else { 0.24 },
            len,
            thick,
            depth,
        );
        if kind == 7 {
            for i in 0..70 {
                let (x, y) = ((hash(i, 1, s) % w as u32) as i32, (hash(i, 2, s) % 34) as i32);
                if im.on(x, y) {
                    im.rect(x, y, 2, 2, rgb(0xc04038));
                    im.set(x, y, rgb(0xf08070))
                }
            }
        }
        im.outline();
        let o = im.clone();
        for y in 1..h {
            for x in 0..w {
                if o.on(x, y) && !o.on(x, y - 1) && hash(x, y, 4) % 3 != 0 {
                    im.set(x, y, rgb(0xeef4ff))
                }
            }
        }
        return im;
    }
    let scatter = |im: &mut Img, n: i32, c: &[u32], big: bool| {
        for i in 0..n {
            let (x, y) = (4 + (hash(i, 1, s) % (im.w as u32 - 8)) as i32, 5 + (hash(i, 2, s) % (im.h as u32 - 10)) as i32);
            if im.on(x, y) && im.on(x + 2, y + 2) && im.on(x - 1, y) {
                let q = rgb(c[i as usize % c.len()]);
                im.set(x, y, q);
                im.set(x + 1, y, tone(q, -0.4));
                if big {
                    im.set(x, y + 1, tone(q, -0.9));
                    im.set(x + 1, y + 1, tone(q, -1.4))
                }
            }
        }
    };
    if kind >= 10 {
        return orchard_top(kind, season, fruit, shape);
    }
    if kind == 4 {
        // a willow: a low dome, and curtains of leaves hanging off it nearly to the grass
        let mut im = Img::new(66, 70);
        let r = ramp(col);
        let lean = shape as f32 * 2.0 - 2.0;
        foliage(
            &mut im,
            &[
                (20.0, 26.0, 13.0),
                (46.0, 26.0, 13.0),
                (33.0 + lean, 28.0, 16.0),
                (26.0 + lean, 15.0, 12.0),
                (41.0 + lean, 15.0, 11.5),
            ],
            col,
            s,
            (33.0, 22.0, 31.0, 26.0),
        );
        // each curtain is a few pixels of overlapping strands: lit on its left, dark where it turns under the next
        for layer in 0..3 {
            let half = 31.0 - layer as f32 * 2.5;
            for x in (33.0 - half) as i32..(33.0 + half) as i32 {
                let g = x + layer * 3 + (hash(x / 9, layer, s) % 2) as i32;
                let (id, k) = (g.div_euclid(6), g.rem_euclid(6));
                let u = (x as f32 + 0.5 - 33.0) / 31.0;
                let y0 = 15.0 + u * u * 15.0 + layer as f32 * 8.0 + hf(id, layer, s + 2) * 5.0;
                let l =
                    27.0 + hf(id, layer, s) * 14.0 - layer as f32 * 6.0 - (k as f32 - 2.5).abs() * 2.2 + hf(x, layer, s) * 2.0;
                for q in 0..l as i32 {
                    let y = y0 as i32 + q;
                    let edge = q as f32 > l - 5.0;
                    let b = [1.1, 0.7, 0.1, -0.3, -1.1, -2.0][k as usize] - u * 0.7 - if layer == 0 { 0.5 } else { 0.0 }
                        + if (q + k * 2) % 5 == 0 {
                            0.5
                        } else if (q + k * 2) % 5 == 2 {
                            -0.4
                        } else {
                            0.0
                        }
                        + if edge { 0.4 } else { 0.0 };
                    if q < 3 && hash(x, y, s) % 2 == 0 {
                        continue;
                    }
                    im.set(x, y, tone(r[2], b));
                }
            }
        }
        im.outline();
        return im;
    }
    let (w, h, c): (i32, i32, Vec<(f32, f32, f32)>) = match (kind, shape) {
        (5, _) => {
            let h = [80, 72, 86][shape as usize % 3];
            (
                30,
                h,
                (0..15)
                    .map(|i| {
                        let t = i as f32 / 14.0;
                        let q = 4.5 + ((t * 0.86 + 0.14) * PI).sin().max(0.0).powf(0.8) * 7.6;
                        (15.0 + [-1.6, 1.8, 0.2][i % 3] * (1.0 - t), h as f32 - 9.0 - t * (h as f32 - 16.0), q)
                    })
                    .collect(),
            )
        }
        (7, 0) => (
            50,
            42,
            vec![
                (13.0, 31.0, 9.0),
                (37.0, 31.0, 9.0),
                (25.0, 32.0, 9.5),
                (10.0, 21.0, 7.5),
                (40.0, 20.0, 8.0),
                (25.0, 20.0, 12.0),
                (18.0, 11.0, 8.5),
                (33.0, 11.0, 8.0),
            ],
        ),
        (7, _) => (
            50,
            42,
            vec![
                (17.0, 32.0, 9.0),
                (34.0, 33.0, 8.0),
                (9.0, 25.0, 7.5),
                (41.0, 26.0, 7.0),
                (21.0, 21.0, 11.0),
                (35.0, 18.0, 9.5),
                (17.0, 11.0, 8.0),
                (28.0, 9.5, 7.5),
            ],
        ),
        (8, 0) | (9, 1) => (
            76,
            62,
            vec![
                (16.0, 48.0, 11.0),
                (60.0, 48.0, 11.0),
                (38.0, 50.0, 11.0),
                (10.0, 36.0, 9.5),
                (66.0, 36.0, 9.5),
                (26.0, 38.0, 14.0),
                (50.0, 38.0, 14.0),
                (20.0, 23.0, 12.0),
                (56.0, 23.0, 12.0),
                (38.0, 24.0, 15.0),
                (38.0, 13.0, 12.0),
            ],
        ),
        (8 | 9, _) => (
            72,
            64,
            vec![
                (18.0, 51.0, 10.5),
                (52.0, 52.0, 10.0),
                (35.0, 52.0, 10.5),
                (10.0, 41.0, 9.0),
                (62.0, 41.0, 9.5),
                (25.0, 38.0, 14.0),
                (47.0, 37.0, 13.5),
                (15.0, 26.0, 10.0),
                (57.0, 26.0, 10.0),
                (35.0, 24.0, 14.0),
                (26.0, 13.0, 10.0),
                (43.0, 13.5, 11.0),
            ],
        ),
        (0..=3, 1) => (
            60,
            56,
            vec![
                (17.0, 45.0, 10.0),
                (43.0, 46.0, 9.5),
                (30.0, 44.0, 11.0),
                (9.0, 35.0, 8.5),
                (51.0, 34.0, 8.5),
                (21.0, 31.0, 12.0),
                (39.0, 29.0, 12.5),
                (15.0, 21.0, 9.0),
                (46.0, 19.0, 8.5),
                (30.0, 15.0, 12.0),
            ],
        ),
        (0..=3, 2) => (
            52,
            66,
            vec![
                (26.0, 56.0, 9.5),
                (15.0, 51.0, 9.0),
                (38.0, 52.0, 8.5),
                (26.0, 43.0, 13.0),
                (10.5, 38.0, 8.5),
                (42.0, 37.0, 8.5),
                (19.0, 28.0, 10.5),
                (35.0, 27.0, 10.0),
                (26.0, 14.0, 10.5),
            ],
        ),
        _ => (
            56,
            60,
            vec![
                (28.0, 48.0, 11.0),
                (14.0, 44.0, 10.5),
                (42.0, 44.0, 10.5),
                (9.0, 32.0, 8.5),
                (47.0, 32.0, 8.5),
                (28.0, 34.0, 14.0),
                (17.0, 22.0, 11.0),
                (39.0, 22.0, 11.0),
                (28.0, 14.0, 12.0),
            ],
        ),
    };
    let mut c = c;
    let mid = w as f32 / 2.0;
    if kind == 2 {
        for p in &mut c {
            p.0 = mid + (p.0 - mid) * 0.8;
        }
    }
    let mut im = Img::new(w, h);
    foliage(&mut im, &c, col, s, (mid, h as f32 * 0.53, mid - 1.0, h as f32 * 0.47));
    im.outline();
    match (kind, season) {
        (3, 0) => scatter(&mut im, 14, &[0xf8d0a0], false),
        (5, 2) | (2, 2) => scatter(&mut im, 16, &[0xfff0a0], false),
        (7, 0) => scatter(&mut im, 90, &[0xffffff, 0xfff4ec, 0xf8dce0], true),
        (7, 1) => scatter(&mut im, 12, &[0xb8c860], false),
        (7, 2) => scatter(&mut im, 44, &[0xc83c38, 0xe05848], true),
        // candles of blossom, then conkers
        (8, 0) => {
            for i in 0..16 {
                let (x, y) = (8 + (hash(i, 1, s) % 58) as i32, 8 + (hash(i, 2, s) % 40) as i32);
                if im.on(x, y - 2) && im.on(x, y + 6) {
                    for k in 0..6 {
                        let q = k / 2;
                        im.rect(x - q / 2, y + k, 1 + q, 1, rgb(if k % 2 == 0 { 0xfff8ec } else { 0xf0ccc4 }))
                    }
                }
            }
        }
        (8, 2) => scatter(&mut im, 16, &[0x7a4028, 0xc8c868], true),
        _ => {}
    }
    im
}

/// The six fruit trees. Each has its own crown of a few big, quiet leaf masses, and carries its fruit in
/// small clusters in the shade under them. A tree that is bearing keeps its leaves green.
fn orchard_top(kind: u8, season: usize, fruit: u8, shape: u32) -> Img {
    let k = (kind - 10) as usize % 6; // apple, cherry, peach, orange, plum, pear
    let s = kind as u32 * 13 + 3 + shape * 41;
    let green = [0x6a9c48u32, 0x5c9450, 0x74a44c, 0x3f8048, 0x5f8c58, 0x7ca850][k];
    let blossom = season == 0 && fruit == 0;
    let col = if fruit > 0 {
        if season == 2 {
            [0x84984a, 0, 0, 0, 0x74884e, 0][k]
        } else {
            green
        }
    } else {
        match season {
            0 => match k {
                1 => 0xf0b4c8,
                2 => 0xeca8a4,
                _ => tone(rgb(green), 0.5) & 0xffffff,
            },
            1 => green,
            _ => [0xa89848, 0xc07848, 0xc89c50, 0x4c8048, 0x9c8450, 0xc0a450][k],
        }
    };
    let mut c: Vec<(f32, f32, f32)> = match k {
        0 => vec![
            (28.0, 36.0, 13.0),
            (28.0, 47.0, 11.5),
            (16.0, 44.0, 11.5),
            (41.0, 43.0, 11.5),
            (13.0, 31.0, 9.5),
            (44.0, 30.0, 9.0),
            (21.0, 26.0, 12.5),
            (37.0, 24.0, 12.0),
        ],
        1 => vec![
            (28.0, 48.0, 10.0),
            (15.0, 41.0, 10.0),
            (42.0, 40.0, 10.0),
            (28.0, 35.0, 13.0),
            (18.0, 25.0, 11.0),
            (39.0, 23.0, 10.5),
            (28.0, 14.0, 10.0),
        ],
        2 => vec![
            (28.0, 48.0, 10.5),
            (15.0, 42.0, 11.0),
            (42.0, 42.0, 11.0),
            (28.0, 36.0, 13.5),
            (14.0, 31.0, 10.5),
            (42.0, 30.0, 11.0),
            (28.0, 26.0, 11.0),
        ],
        3 => vec![
            (28.0, 46.0, 12.0),
            (17.0, 41.0, 12.0),
            (39.0, 41.0, 12.0),
            (15.0, 29.0, 10.5),
            (41.0, 29.0, 10.5),
            (28.0, 30.0, 14.5),
            (28.0, 21.0, 11.5),
        ],
        4 => vec![
            (28.0, 48.0, 10.0),
            (18.0, 43.0, 10.5),
            (38.0, 42.0, 10.5),
            (16.0, 30.0, 10.5),
            (39.0, 28.0, 11.0),
            (27.0, 32.0, 12.0),
            (28.0, 18.0, 11.0),
        ],
        _ => vec![
            (28.0, 49.0, 10.0),
            (18.0, 45.0, 10.0),
            (38.0, 45.0, 10.0),
            (27.0, 37.0, 12.0),
            (19.0, 29.0, 9.5),
            (37.0, 28.0, 9.5),
            (28.0, 20.0, 10.5),
            (28.0, 10.5, 7.5),
        ],
    };
    for (i, p) in c.iter_mut().enumerate().skip(1) {
        p.0 += (hf(i as i32, 31, s) - 0.5) * 4.0;
        p.1 += (hf(i as i32, 32, s) - 0.5) * 3.0;
        p.2 += (hf(i as i32, 33, s) - 0.5) * 1.2
    }
    let mut im = Img::new(56, 60);
    leaves(&mut im, &c, col, s, (28.0, 31.0, 25.0, 27.0), 0.5);
    im.outline();
    if blossom && !matches!(k, 1 | 2) {
        // tufts of flower on the sunny shoulders of each mass
        let pale = [0xf8dcdcu32, 0, 0, 0xf8f4e4, 0xf4ecf0, 0xf8f4ec][k];
        for (i, p) in c.iter().enumerate() {
            for q in 0..3 {
                let a = 3.5 + hf(i as i32, q + 40, s) * 1.9;
                let d = p.2 * (0.35 + hf(i as i32, q + 50, s) * 0.35);
                let (x, y) = ((p.0 + a.cos() * d) as i32, (p.1 + a.sin() * d) as i32);
                for (dx, dy, m) in [(0, 0, 0.9), (1, 0, 0.7), (0, 1, 0.55), (1, 1, 0.4), (-1, 0, 0.45), (0, -1, 0.5)] {
                    let b = im.get(x + dx, y + dy);
                    if b >> 24 != 0 {
                        im.set(x + dx, y + dy, mix(b, rgb(pale), m))
                    }
                }
            }
        }
    }
    if fruit == 0 {
        return im;
    }
    let leaf = im.clone();
    let fc = [0xc4443cu32, 0xac2c40, 0xe8986c, 0xe08c38, 0x70487c, 0xccc468][k];
    // look for the shady hollows: dark leaves with a lit mass above them
    let light = |p: u32| (p >> 16 & 255) + (p >> 8 & 255) + (p & 255);
    let mut spots: Vec<(i32, i32)> = vec![];
    let want = 1 + fruit as usize;
    for pass in 0..2 {
        for i in 0..260 {
            if spots.len() >= want {
                break;
            }
            let (x, y) = (8 + (hash(i, 21, s) % 40) as i32, 18 + (hash(i, 22, s) % 35) as i32);
            let inside = [(-5, 0), (6, 0), (0, -6), (0, 5), (4, 4), (-4, 4)].iter().all(|(a, b)| leaf.on(x + a, y + b));
            let here: u32 = (-2..3).map(|d| light(leaf.get(x + d, y + 1))).sum();
            let above: u32 = (-2..3).map(|d| light(leaf.get(x + d, y - 6))).sum();
            if inside
                && (pass == 1 || here + 130 < above)
                && spots.iter().all(|p| (p.0 - x).pow(2) + (p.1 - y).pow(2) * 3 / 2 > 260)
            {
                spots.push((x, y))
            }
        }
    }
    for (n, &(x, y)) in spots.iter().enumerate() {
        // the hollow itself, darker round the cluster
        for dy in -3..5 {
            for dx in -5..7i32 {
                let q = (dx as f32 - 0.5).powi(2) / 26.0 + (dy as f32 - 1.0).powi(2) / 13.0;
                if q < 1.0 {
                    let b = im.get(x + dx, y + dy);
                    if b >> 24 != 0 {
                        im.set(x + dx, y + dy, tone(b, if q < 0.55 { -1.1 } else { -0.5 }))
                    }
                }
            }
        }
        let body: &[&str] = match k {
            1 => &[".#.", "###", ".#."],
            5 => &[".##.", ".##.", "####", "####", ".##."],
            4 => &[".##.", "####", "####", ".##."],
            _ => &[".###.", "#####", "#####", ".###."],
        };
        let set: &[(i32, i32)] = match (k, hash(n as i32, 60, s) % 3) {
            (1, 0) => &[(-3, 1), (1, 2), (3, 0)],
            (1, _) => &[(-2, 1), (2, 2)],
            (_, 0) => &[(-4, 0), (1, 1)],
            _ => &[(-2, 0)],
        };
        for (fx, fy) in set {
            let (h, w) = (body.len() as i32, body[0].len() as i32);
            for (j, row) in body.iter().enumerate() {
                for (i, ch) in row.chars().enumerate() {
                    if ch != '#' {
                        continue;
                    }
                    let (px, py) = (x + fx + i as i32, y + fy + j as i32);
                    let b = leaf.get(px, py);
                    if b >> 24 == 0 {
                        continue;
                    }
                    let l = 0.5 - (i as f32 / (w - 1) as f32) * 0.9 - (j as f32 / (h - 1) as f32) * 1.0
                        + if (i as i32, j as i32) == (1, 1) && k != 1 { 0.8 } else { 0.0 };
                    im.set(px, py, mix(tone(rgb(fc), l), b, 0.14));
                }
            }
            if k == 1 {
                im.set(x + fx + 1, y + fy - 1, tone(rgb(green), -1.6));
                im.set(x + (fx + 1) / 2, y + fy - 2, tone(rgb(green), -1.6))
            }
        }
        // a spray of leaves comes down over the top of it
        let g = leaf.get(x, y - 4);
        let g = if g >> 24 == 0 { rgb(col) } else { g };
        for (dx, dy, t) in [
            (-3, -2, 0.5),
            (-2, -2, 0.7),
            (-1, -2, 0.2),
            (-2, -1, 0.0),
            (0, -2, -0.2),
            (1, -2, 0.5),
            (2, -2, 0.1),
            (3, -1, -0.5),
            (-4, -1, -0.3),
        ] {
            if k != 1 || dy < -1 {
                im.over(x + dx, y + dy - (k == 1) as i32, tone(g, t))
            }
        }
    }
    im
}

/// Trunk, 28x30.
pub fn tree_trunk(kind: u8) -> Img {
    let mut im = Img::new(28, 30);
    let r = ramp(match kind {
        1 => 0x6a4838,
        2 => 0xe0d8d8,
        3 => 0x8a5a48,
        4 => 0x86705c,
        5 => 0xa89c8c,
        6 => 0x745448,
        7 => 0x6e5a54,
        8 => 0x7a5844,
        9 => 0x8c8684,
        _ => 0x8a6040,
    });
    for y in 0..29 {
        let t = y as f32 / 29.0;
        let w = match kind {
            5 => 2.8,
            6 => 3.0,
            7 => 3.2,
            8 | 9 => 5.6,
            _ => 4.2,
        } + (t * t * t) * if matches!(kind, 5..=7) { 3.6 } else { 5.0 };
        for x in (14.0 - w) as i32..=(14.0 + w - 1.0) as i32 {
            if y > 26 && (x + 1) % 5 == 0 {
                continue;
            }
            let d = (x as f32 - 14.0) / w;
            let bark = hf(x, y / 4, 6 + kind as u32) - 0.5;
            let l = 2.6 - d * 1.5 + bark * 1.7 - if y < 9 { 1.4 } else { 0.0 };
            im.set(x, y, r[l.clamp(0.0, 4.0) as usize])
        }
    }
    if kind == 2 {
        for i in 0..9 {
            let y = 5 + (hash(i, 3, 3) % 22) as i32;
            let x = 10 + (hash(i, 4, 3) % 6) as i32;
            im.over(x, y, rgb(0x4a4048));
            im.over(x + 1, y, rgb(0x4a4048))
        }
    }
    im.outline();
    im
}

/// Growth stages 0..=3 of a tree, 24x32.
pub fn sapling(kind: u8, stage: u8, season: usize) -> Img {
    let mut im = Img::new(24, 34);
    let col = match leaf_col(kind, season) {
        0 => 0xa89080,
        c => c,
    };
    let w = ramp(0x8a6040);
    if sim::farm::evergreen(kind) && stage > 0 {
        let n = stage as i32 + 1;
        let r = ramp(col);
        im.rect(11, 28, 2, 5, w[1]);
        for i in 0..n {
            let y = 29 - i * 6;
            let hw = (4 + stage as i32 * 2) * (n + 1 - i) / (n + 1);
            for d in 0..9 {
                let e = hw * d / 8;
                for x in -e..=e {
                    im.set(
                        12 + x,
                        y - 8 + d + x.abs() / 5,
                        r[if d == 8 {
                            1
                        } else if x < -e / 3 {
                            3
                        } else if x > e / 2 || (x + d) % 3 == 0 {
                            1
                        } else {
                            2
                        }],
                    )
                }
            }
        }
        if season == 3 {
            let o = im.clone();
            for y in 1..34 {
                for x in 0..24 {
                    if o.on(x, y) && (!o.on(x, y - 1) || hash(x / 2, y / 2, 7) % 4 == 0) {
                        im.set(x, y, rgb(0xf0f6ff))
                    }
                }
            }
        }
        im.outline();
        return im;
    }
    match stage {
        0 => {
            im.ell(12.0, 31.0, 4.0, 1.8, rgb(0x7a5038));
            im.rect(12, 27, 1, 4, ramp(0x6cb848)[1]);
            im.rect(10, 26, 2, 2, ramp(0x6cb848)[3]);
            im.rect(13, 25, 2, 2, ramp(0x6cb848)[2])
        }
        1 => {
            im.line(12, 32, 12, 22, w[1]);
            foliage(&mut im, &[(9.0, 25.0, 3.6), (15.0, 24.0, 3.6), (12.0, 20.0, 4.0)], col, 4, (12.0, 23.0, 7.0, 7.0))
        }
        2 => {
            im.rect(11, 20, 3, 13, w[2]);
            im.rect(13, 20, 1, 13, w[1]);
            foliage(&mut im, &[(7.0, 21.0, 5.0), (17.0, 21.0, 5.0), (12.0, 14.0, 6.5)], col, 4, (12.0, 18.0, 11.0, 10.0))
        }
        _ => {
            im.rect(10, 20, 4, 13, w[2]);
            im.rect(13, 20, 1, 13, w[1]);
            foliage(
                &mut im,
                &[(7.0, 20.0, 6.0), (17.0, 20.0, 6.0), (6.0, 13.0, 5.5), (18.0, 13.0, 5.5), (12.0, 9.0, 7.5)],
                col,
                4,
                (12.0, 14.0, 12.0, 14.0),
            )
        }
    }
    im.outline();
    im
}
