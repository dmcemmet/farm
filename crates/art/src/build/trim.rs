//! What stands, hangs and grows against the walls: pots, barrels, mushrooms, tools. Each is a small thing drawn round
//! and with a line about it, like everything else out of doors, and throws a shade on the wall behind it.
use super::*;

/// Something round-bodied seen from a little above: `foot` its lowest row, `top` and `low` its half widths.
fn tub(im: &mut Img, cx: f32, foot: i32, h: i32, top: f32, low: f32, c: u32) {
    for k in 0..h {
        let u = k as f32 / (h - 1).max(1) as f32;
        let half = low + (top - low) * u;
        for x in (cx - half).floor() as i32..=(cx + half).ceil() as i32 {
            let d = (x as f32 + 0.5 - cx) / half;
            if d.abs() <= 1.0 {
                let y = foot - k - (d * d * top * 0.22).round() as i32;
                im.set(x, y, tone(c, 1.0 - (d + 0.4).abs() * 1.9))
            }
        }
    }
}
/// Its mouth, with whatever is in it.
fn mouth(im: &mut Img, cx: f32, y: f32, rx: f32, rim: u32, inside: u32) {
    im.ell(cx, y, rx, rx * 0.36, tone(rim, 0.9));
    im.ell(cx, y + 0.3, rx - 1.2, rx * 0.36 - 0.6, inside)
}
/// Leaves in a round mass, light above and dark below, not smooth.
fn leafy(im: &mut Img, cx: f32, cy: f32, rx: f32, ry: f32, c: u32) {
    let base = rgb(c);
    im.ell_with(cx, cy, rx, ry, |dx, dy, x, y| {
        let n = hf(x / 2, y / 2 + x % 2, 71) - 0.5;
        tone(base, ((0.5 - dx * 0.7 - dy * 1.5 + n * 1.5) * 1.6).round() / 1.6)
    })
}
fn bloom(im: &mut Img, x: i32, y: i32, c: u32) {
    let c = rgb(c);
    im.rect(x - 1, y, 3, 2, c);
    im.rect(x, y - 1, 2, 1, tone(c, 1.0));
    im.set(x - 1, y, tone(c, 1.0));
    im.set(x + 1, y + 1, tone(c, -1.2));
    im.set(x, y, rgb(0xffe6a0))
}
fn cut_end(im: &mut Img, x: f32, y: f32, r: f32) {
    im.ell(x, y, r, r, rgb(0x7a5034));
    im.ell(x - 0.2, y - 0.2, r - 0.9, r - 0.9, rgb(0xd8a86c));
    im.ell(x, y, r - 2.1, r - 2.1, rgb(0xb07c48))
}
fn snowy(im: &mut Img) {
    let was = im.clone();
    for x in 0..im.w {
        if let Some(y) = (0..im.h).find(|&y| was.on(x, y)) {
            im.set(x, y, rgb(0xf6faff));
            im.over(x, y + 1, rgb(if x % 3 == 0 { 0xf6faff } else { 0xd0e0f0 }))
        }
    }
}

/// One of them. `v` is a colour, or which of a pair.
pub(super) fn piece(what: &str, v: u32, season: usize) -> Img {
    let mut im = Img::new(40, 40);
    let leaf = [0x589c46, 0x468a44, 0x86903e, 0x567c64][season];
    // everything stands on row 38, about column 20
    match what {
        "pot" => match season {
            2 => {
                for (x, y, r, c) in
                    [(23.5f32, 35.0f32, 4.8f32, 0xd8783cu32), (16.4, 35.6, 4.0, 0xd09a48), (19.6, 30.4, 3.4, 0x8a9a50)]
                {
                    let mut p = Img::new(40, 40);
                    p.ball(x, y, r, r * 0.78, c);
                    for k in [-0.45f32, 0.35] {
                        for j in -3..4 {
                            let bow = (1.0 - (j as f32 / 4.0).powi(2)).max(0.0).sqrt();
                            p.over((x + k * r * bow * 1.3) as i32, y as i32 + j, tone(rgb(c), -1.3))
                        }
                    }
                    p.rect(x as i32, (y - r * 0.78) as i32 - 1, 2, 2, rgb(0x6a7a3c));
                    p.outline();
                    im.blit(&p, 0, 0)
                }
                return im;
            }
            3 => {
                tub(&mut im, 20.0, 38, 6, 4.0, 3.0, rgb(0x9a5240));
                let g = rgb(0x3f7858);
                for (y, half, rows) in [(22, 3.0f32, 5), (25, 4.4, 5), (28, 5.8, 5)] {
                    for k in 0..rows {
                        let w = half * (k + 1) as f32 / rows as f32;
                        for x in (20.0 - w).round() as i32..=(20.0 + w - 1.0).round() as i32 {
                            let d = (x as f32 - 19.5) / half;
                            im.set(x, y + k, tone(g, 0.8 - d * 1.2 - (k == rows - 1) as i32 as f32 * 1.3))
                        }
                    }
                    im.rect(18, y, 2, 1, rgb(0xf4f8ff));
                    im.set(20 - half as i32, y + 3, rgb(0xf4f8ff))
                }
                for (x, y, c) in [(18, 26, 0xd84840u32), (21, 29, 0xf0c050), (17, 31, 0xf0c050), (22, 32, 0xd84840)] {
                    im.set(x, y, rgb(c))
                }
                im.rect(19, 19, 2, 3, rgb(0xf8d868))
            }
            _ => {
                let c = rgb([0xb86c4c, 0x5a84a4][season]);
                tub(&mut im, 20.0, 38, 8, 4.6, 3.4, c);
                mouth(&mut im, 20.0, 30.0, 5.4, c, rgb(0x4a3024));
                leafy(&mut im, 17.4, 27.6, 3.6, 3.2, leaf);
                leafy(&mut im, 22.6, 27.8, 3.6, 3.0, leaf);
                leafy(&mut im, 20.0, 25.4, 4.2, 3.6, leaf);
                let b: [u32; 3] = [[0xe87c98, 0xf4c850, 0xf4e8f0], [0xd8504c, 0xe87868, 0xd8504c]][season];
                for (i, (x, y)) in [(16, 25), (23, 24), (19, 22), (20, 27), (24, 28)].into_iter().enumerate() {
                    bloom(&mut im, x, y, b[i % 3])
                }
            }
        },
        // three growing out of one root, or two
        "shrooms" => {
            let all: &[(f32, f32, f32, u32)] = if v == 0 {
                &[(13.0, 30.0, 4.6, 0xc85048), (26.0, 31.4, 4.0, 0xd89048), (19.6, 26.0, 5.6, 0xb8483c)]
            } else {
                &[(24.6, 31.0, 4.2, 0x6a9a84), (17.0, 28.4, 5.2, 0xc85048)]
            };
            for &(x, y, r, c) in all {
                let mut p = Img::new(40, 40);
                let stalk = rgb(0xe8dcc0);
                for j in y as i32..39 {
                    let u = (j as f32 - y) / (38.0 - y);
                    let half = r * (0.3 + u * u * 0.14);
                    for i in (x - half).round() as i32..=(x + half - 0.5).round() as i32 {
                        p.set(i, j, tone(stalk, 0.6 - ((i as f32 + 0.5 - x) / half + 0.3).abs() * 1.6))
                    }
                }
                // gills show under the brim, and the cap swells over them
                p.ell(x, y + 0.8, r, r * 0.42, rgb(0xb89c80));
                p.ell(x, y + 0.3, r * 0.8, r * 0.3, rgb(0xe8d4b4));
                p.ell_with(x, y - 0.4, r + 0.3, r * 0.86, |dx, dy, _, _| {
                    if dy > 0.12 + (1.0 - dx * dx) * 0.26 {
                        return 0;
                    }
                    tone(rgb(c), ((0.4 - dx * 0.8 - dy * 1.6) * 1.8).round() / 1.8)
                });
                for (dx, dy) in [(-0.45, -0.32), (0.22, -0.5), (0.5, -0.08), (-0.05, -0.05)] {
                    let (a, b) = ((x + dx * r) as i32, (y - 0.6 + dy * r) as i32);
                    p.rect(a, b, 1 + (dx < 0.3) as i32, 1, rgb(0xf8ecd4))
                }
                p.outline();
                im.blit(&p, 0, 0)
            }
            return im;
        }
        "cauldron" => {
            let iron = rgb(0x4c4a54);
            for (x, w) in [(14, 2), (24, 2), (19, 3)] {
                im.rect(x, 35, w, if w == 3 { 4 } else { 3 }, tone(iron, -1.0))
            }
            im.ell_with(20.0, 31.0, 8.0, 6.2, |dx, dy, _, _| {
                tone(iron, (((0.5 - (dx + 0.4).abs() * 1.6 - dy * 0.7) * 1.6).round() / 1.6) + 0.3)
            });
            im.ell(20.0, 26.4, 7.6, 2.7, tone(iron, 1.2));
            im.ell(20.0, 26.6, 6.2, 1.9, rgb(0x4c9860));
            im.ell(19.4, 26.2, 5.0, 1.3, rgb(0x8cdc90));
            for (x, y) in [(16, 25), (21, 24), (22, 26)] {
                im.rect(x, y, 2, 2, rgb(0xa8f0a4));
                im.set(x, y, rgb(0xf0fff0))
            }
            for x in [11, 28] {
                im.rect(x, 28, 1, 3, tone(iron, 1.4))
            }
        }
        // clipped box
        "bush" => {
            leafy(&mut im, 20.0, 33.0, 8.4, 6.0, leaf);
            for x in 12..28 {
                im.over(x, 38, rgb(0x34302c))
            }
            if season == 3 {
                snowy(&mut im)
            }
        }
        "urn" => {
            let s = rgb(0xb4acb0);
            im.rect(15, 36, 10, 3, tone(s, -0.4));
            im.rect(15, 36, 10, 1, tone(s, 1.2));
            im.rect(18, 33, 4, 3, tone(s, -0.9));
            tub(&mut im, 20.0, 33, 5, 4.6, 2.4, s);
            mouth(&mut im, 20.0, 28.4, 5.4, s, rgb(0x4a4038));
            leafy(&mut im, 20.0, 22.6, 5.6, 6.0, leaf);
            if season == 3 {
                snowy(&mut im)
            }
        }
        "barrel" => {
            let c = rgb(0x966240);
            for k in 0..14 {
                let u = k as f32 / 13.0 * 2.0 - 1.0;
                let half = 6.2 - u * u * 0.9;
                for x in 13..27 {
                    let d = (x as f32 + 0.5 - 20.0) / half;
                    if d.abs() <= 1.0 {
                        let hoop = k == 2 || k == 10;
                        let c = if hoop { rgb(0x7c7e88) } else { c };
                        let seam = !hoop && (x == 16 || x == 20 || x == 23);
                        im.set(
                            x,
                            38 - k - (d * d * 1.5).round() as i32,
                            tone(c, 0.9 - (d + 0.4).abs() * 1.8 - seam as i32 as f32 * 0.8),
                        )
                    }
                }
            }
            im.ell(20.0, 24.6, 5.6, 2.2, tone(c, 1.3));
            im.ell(20.0, 24.8, 4.4, 1.5, tone(c, -0.3));
            im.line(17, 24, 23, 24, tone(c, -1.2))
        }
        // fruit, firewood or fish in a slatted box
        "crate" => {
            let c = rgb(0xb0804c);
            let ends = [0xd8883cu32, 0xc84c44, 0x000000, 0x9cb8c4][v as usize % 4];
            im.rect(13, 28, 14, 3, tone(c, -2.4));
            for k in 0..8 {
                let (x, y) = (14.6 + (k % 4) as f32 * 3.5 + (k / 4) as f32 * 0.8, 28.6 - (k / 4) as f32 * 2.0);
                match v {
                    2 => cut_end(&mut im, x, y, 2.6),
                    3 => {
                        im.ell(x, y, 3.0, 1.4, rgb(if k % 2 == 0 { 0x8cacbc } else { 0xb8ccd4 }));
                        im.set(x as i32 - 2, y as i32, rgb(0x2c3440))
                    }
                    _ => im.ball(x, y, 2.4, 2.3, if k % 3 == 2 { 0xe0b04c } else { ends }),
                }
            }
            for y in [30, 33, 36] {
                im.rect(12, y, 16, 3, tone(c, 0.2));
                im.rect(12, y, 16, 1, tone(c, 1.3));
                im.rect(12, y + 2, 16, 1, tone(c, -1.3))
            }
            for x in [12, 26] {
                im.rect(x, 30, 2, 9, tone(c, if x == 12 { 0.8 } else { -0.8 }))
            }
        }
        // bolts of cloth, end on
        "cloth" => {
            for (x, y, c) in [(14.0, 36.0, 0xb84c44u32), (22.0, 36.0, 0x4c7494), (18.0, 32.4, 0xd0a448), (26.0, 32.8, 0x6a9458)] {
                let mut p = Img::new(40, 40);
                let c = rgb(c);
                p.ell(x + 4.0, y, 3.0, 2.6, tone(c, -0.8));
                p.rect(x as i32, (y - 2.6).round() as i32, 5, 5, c);
                p.rect(x as i32, (y - 2.6).round() as i32, 5, 1, tone(c, 1.4));
                p.rect(x as i32, (y + 1.4).round() as i32, 5, 1, tone(c, -1.3));
                p.ell(x, y, 2.6, 2.6, tone(c, 0.7));
                p.ell(x, y, 1.4, 1.4, tone(c, -1.0));
                p.set(x as i32, y as i32, rgb(0xe8d8b8));
                p.outline();
                im.blit(&p, 0, 0)
            }
            return im;
        }
        "logs" => {
            let c = crate::props::cord();
            im.blit(&c, 20 - c.w / 2, 39 - c.h);
            return im;
        }
        // a plank across two trestles, with shavings on it
        "trestle" => {
            let c = rgb(0xc89458);
            for (a, b) in [(12, 10), (14, 16), (26, 24), (28, 30)] {
                im.line(a, 31, b, 38, rgb(0x8a5c3c))
            }
            im.rect(9, 27, 22, 2, tone(c, 1.2));
            im.rect(9, 29, 22, 2, tone(c, -0.6));
            im.rect(14, 28, 6, 1, tone(c, 0.2));
            im.rect(22, 25, 4, 2, rgb(0x8a5c3c));
            im.rect(21, 26, 6, 1, rgb(0xb4bac2));
            im.ell(15.0, 26.4, 1.8, 1.0, rgb(0xf0d4a0))
        }
        "coal" => {
            for (x, y, r) in
                [(13.0, 35.6, 3.2), (27.0, 35.8, 3.0), (20.0, 35.4, 4.0), (16.4, 32.6, 3.2), (23.6, 32.6, 3.2), (20.0, 30.0, 2.8)]
            {
                im.ell(x, y, r, r * 0.86, rgb(0x34323c));
                im.poly(&[(x - r * 0.7, y), (x - 0.4, y - r * 0.8), (x + r * 0.3, y - r * 0.1)], rgb(0x686672));
                im.set(x as i32 - 1, (y - r * 0.5) as i32, rgb(0xa4a4b0))
            }
        }
        // hammer, tongs and shovel on a rail
        "tools" => {
            im.rect(9, 20, 22, 2, rgb(0x8a5c3c));
            im.rect(9, 20, 22, 1, rgb(0xb88458));
            for (x, c) in [(12, 0x98603cu32), (27, 0x98603c)] {
                im.rect(x, 22, 2, 11, rgb(c));
                im.rect(x, 22, 1, 11, tone(rgb(c), 1.0))
            }
            im.rect(9, 32, 8, 4, rgb(0x7c8490));
            im.rect(9, 32, 8, 1, rgb(0xc0c8d0));
            im.rect(15, 33, 2, 3, rgb(0x5c6470));
            for (x, d) in [(19, 1), (21, -1)] {
                im.rect(x, 22, 1, 8, rgb(0x8c949c));
                im.line(x, 30, x + d * 2, 32, rgb(0x6c747c));
                im.rect(x + d * 2, 32, 1, 3, rgb(0x6c747c))
            }
            im.rect(25, 32, 6, 5, rgb(0x8c949c));
            im.rect(25, 32, 2, 5, rgb(0xc0c8d0));
            im.rect(26, 37, 4, 1, rgb(0x6c747c))
        }
        "anvil" => {
            // on its block
            tub(&mut im, 20.0, 38, 7, 5.0, 5.0, rgb(0x8a5c3c));
            im.ell(20.0, 31.6, 5.0, 1.8, rgb(0xc0905c));
            im.rect(17, 28, 6, 4, rgb(0x5a606c));
            im.rect(14, 24, 13, 4, rgb(0x6c7480));
            im.rect(14, 24, 13, 1, rgb(0xc4ccd4));
            im.rect(11, 25, 3, 2, rgb(0x8c949e));
            im.rect(17, 28, 1, 4, rgb(0x8c949e))
        }
        "bale" => {
            let c = rgb(0xd8b04c);
            im.rect(12, 26, 16, 4, tone(c, 1.3));
            im.rect(12, 30, 16, 9, tone(c, -0.2));
            for k in 0..26 {
                let (x, y) = (12 + (hash(k, 1, 5) % 14) as i32, 26 + (hash(k, 2, 5) % 12) as i32);
                im.rect(x, y, 3, 1, tone(c, if y < 30 { 2.0 } else { [0.8, -1.2][(k % 2) as usize] }))
            }
            im.rect(12, 30, 16, 1, tone(c, -1.0));
            im.rect(12, 38, 16, 1, tone(c, -1.8));
            for x in [16, 23] {
                im.rect(x, 26, 1, 4, rgb(0xb06a50));
                im.rect(x, 30, 1, 9, rgb(0x8a4a3c))
            }
        }
        "sacks" => {
            for (x, y, r) in [(25.0f32, 29.0f32, 4.4f32), (14.6, 33.0, 5.0), (24.4, 34.0, 5.0)] {
                let mut p = Img::new(40, 40);
                let c = rgb(0xdcccaa);
                p.ell_with(x, y, r, r * 0.94, |dx, dy, _, _| {
                    tone(c, ((0.6 - (dx + 0.3).abs() * 1.4 - dy * 0.9) * 1.6).round() / 1.6)
                });
                let top = (y - r * 0.94) as i32;
                p.rect(x as i32 - 1, top - 2, 3, 3, tone(c, 0.8));
                p.rect(x as i32 - 2, top - 3, 5, 1, tone(c, 1.3));
                p.rect(x as i32 - 1, top, 3, 1, rgb(0x9a7048));
                p.outline();
                im.blit(&p, 0, 0)
            }
            return im;
        }
        // a pupil's bag, put down in a hurry
        "satchel" => {
            let c = rgb(v);
            im.rect(16, 31, 9, 8, tone(c, -0.5));
            im.rect(15, 32, 1, 6, tone(c, 0.4));
            im.rect(15, 30, 10, 5, tone(c, 0.7));
            im.rect(15, 30, 10, 1, tone(c, 1.8));
            im.rect(16, 35, 8, 1, tone(c, -1.6));
            im.rect(19, 33, 2, 3, rgb(0xe8c468));
            for (x, y) in [(17, 28), (18, 27), (19, 27), (20, 27), (21, 27), (22, 28)] {
                im.set(x, y, tone(c, -1.4))
            }
            im.rect(17, 29, 1, 1, tone(c, -1.4));
            im.rect(22, 29, 1, 1, tone(c, -1.4))
        }
        // a net float on its line
        "float" => {
            let c = rgb(v);
            im.rect(19, 23, 1, 7, rgb(0xb8a07c));
            im.ell_with(19.8, 33.0, 3.4, 4.0, |dx, dy, _, _| {
                let c = if (-0.12..0.22).contains(&dy) { rgb(0xf4ecdc) } else { c };
                tone(c, ((0.6 - (dx + 0.35).abs() * 1.5 - dy * 0.6) * 1.6).round() / 1.6)
            });
            im.rect(19, 28, 2, 2, rgb(0x6a4c34))
        }
        "ring" => {
            for y in 20..38 {
                for x in 10..30 {
                    let (dx, dy) = (x as f32 + 0.5 - 20.0, y as f32 + 0.5 - 29.0);
                    let r = dx.hypot(dy);
                    if (3.4..7.2).contains(&r) {
                        let band = dx.abs() < 1.8 || dy.abs() < 1.8;
                        let round = 1.0 - ((r - 5.0) / 1.9).abs() - (dx + dy) * 0.12;
                        im.set(x, y, tone(rgb(if band { 0xc85044 } else { 0xf0e8d8 }), (round * 1.6).round() / 1.6 - 0.2))
                    }
                }
            }
        }
        "rope" => {
            for k in 0..4 {
                let (y, r) = (36.4 - k as f32 * 2.2, 7.6 - k as f32 * 0.4);
                im.ell(20.0, y, r, 2.5, rgb(0x84623e));
                im.ell(20.0, y - 0.8, r, 2.3, rgb(0xc49e68));
                for x in (13 + k % 2..28).step_by(3) {
                    im.over(x, y as i32 + 1, rgb(0x94704a))
                }
            }
            im.ell(20.0, 28.8, 5.6, 1.7, rgb(0xe0c08c));
            im.ell(20.0, 29.0, 3.4, 1.0, rgb(0x5c4430))
        }
        "can" => {
            let c = rgb(v);
            tub(&mut im, 20.0, 38, 8, 3.6, 3.6, c);
            im.ell(20.0, 30.6, 3.6, 1.6, tone(c, 1.2));
            im.poly(&[(17.6, 30.6), (22.4, 30.6), (20.6, 27.0), (19.4, 27.0)], tone(c, 0.3));
            im.line(20, 27, 23, 24, tone(c, 0.9));
            im.line(17, 35, 17, 32, tone(c, 1.8))
        }
        "broom" => {
            im.line(20, 6, 22, 30, rgb(0xb48450));
            im.line(21, 6, 23, 30, rgb(0x8a6038));
            im.poly(&[(20.0, 29.0), (25.0, 29.0), (27.0, 38.6), (19.0, 38.6)], rgb(0xd4ac58));
            for x in [20, 23, 25] {
                im.line(22, 31, x, 38, rgb(0x9c7434))
            }
            im.rect(20, 29, 5, 2, rgb(0x9a4c3c))
        }
        "easel" => {
            let w = rgb(0x94683f);
            im.line(20, 19, 20, 24, w);
            im.line(16, 32, 13, 38, w);
            im.line(24, 32, 27, 38, w);
            im.line(20, 32, 20, 37, tone(w, -1.2));
            im.rect(12, 22, 16, 11, rgb(0xf4ecd8));
            im.rect(13, 23, 14, 5, rgb(0xa8ccd4));
            im.rect(13, 28, 14, 2, rgb(0x5c94a4));
            im.rect(13, 30, 14, 2, rgb(0xd8bc84));
            im.rect(22, 24, 2, 2, rgb(0xf4d070));
            im.poly(&[(16.0, 29.0), (19.0, 24.5), (19.0, 29.0)], rgb(0xfff8ec));
            im.rect(11, 33, 18, 1, tone(w, 1.0))
        }
        // herbs hung up to dry
        "herbs" => {
            let c = rgb(v);
            im.rect(19, 22, 2, 3, rgb(0xa87c50));
            for (dx, h) in [(-3i32, 7), (-1, 9), (1, 9), (3, 7)] {
                im.line(20, 25, 20 + dx, 25 + h, tone(c, if dx < 0 { 0.7 } else { -0.8 }));
                im.line(19, 26, 19 + dx, 24 + h, c)
            }
            im.rect(18, 25, 4, 1, rgb(0xd8b880))
        }
        "lantern" => {
            im.rect(17, 24, 6, 1, rgb(0x54505c));
            im.rect(18, 23, 4, 1, rgb(0x8c8890));
            im.rect(17, 25, 6, 7, rgb(if v == 1 { 0xffce60 } else { 0xb8b494 }));
            im.rect(18, 26, 2, 5, rgb(if v == 1 { 0xfffbd8 } else { 0xe4e0c4 }));
            im.rect(20, 25, 1, 7, rgb(if v == 1 { 0xd89840 } else { 0x7c7868 }));
            im.rect(17, 32, 6, 1, rgb(0x6c6874));
            im.rect(18, 33, 4, 1, rgb(0x44404c))
        }
        // two planks left leaning
        "planks" => {
            for (a, b, c) in [(23.0f32, 17.0f32, 0xb88450u32), (28.0, 23.0, 0xd0a064)] {
                let mut p = Img::new(40, 40);
                p.poly(&[(a, 38.8), (a + 3.4, 38.8), (b + 3.4, 14.0), (b, 14.0)], rgb(c));
                p.line(a as i32, 38, b as i32, 14, tone(rgb(c), 1.3));
                p.line(a as i32 + 3, 38, b as i32 + 3, 14, tone(rgb(c), -1.3));
                p.outline();
                im.blit(&p, 0, 0)
            }
            return im;
        }
        _ => {}
    }
    im.outline();
    im
}

/// A window box `w` wide, in flower or under snow.
fn window_box(w: i32, seed: i32, season: usize) -> Img {
    let mut im = Img::new(w + 4, 18);
    let wood = rgb(0x8e6040);
    im.rect(2, 11, w, 5, wood);
    im.rect(2, 11, w, 1, tone(wood, 1.5));
    im.rect(2, 15, w, 1, tone(wood, -1.6));
    im.rect(2, 11, 1, 5, tone(wood, 0.9));
    im.rect(w + 1, 11, 1, 5, tone(wood, -1.2));
    for x in [w / 3 + 2, w * 2 / 3 + 2] {
        im.rect(x, 12, 1, 3, tone(wood, -1.0))
    }
    if season == 3 {
        for i in 0..w {
            let h = 1 + (hash(i / 3, seed, 4) % 2) as i32;
            im.rect(2 + i, 11 - h, 1, h + 1, rgb(if i % 5 == 4 { 0xd4e2f4 } else { 0xf4f8ff }))
        }
        for i in (3..w - 2).step_by(6) {
            let g = ramp(0x3a7a58);
            im.rect(2 + i, 5, 1, 6, g[2]);
            for (y, r) in [(6, 1), (8, 2)] {
                im.rect(2 + i - r, y, r * 2 + 1, 1, g[if y == 6 { 3 } else { 1 }])
            }
        }
    } else {
        let leaf = [0x589c46, 0x468a44, 0x86903e][season];
        for i in 0..=w / 4 {
            leafy(&mut im, 3.0 + i as f32 * (w - 2) as f32 / (w / 4) as f32, 9.4, 2.9, 2.6, leaf)
        }
        let c: [u32; 3] =
            [[0xe87c98, 0xf4d060, 0xf4e8f0], [0xd8504c, 0xf0e8e0, 0xe87868], [0xd8843c, 0xb8486c, 0xe0b04c]][season];
        for i in 0..w / 4 {
            bloom(&mut im, 4 + i * 4, 6 + (hash(i, seed, 8) % 4) as i32, c[(i % 3) as usize])
        }
        // some of it trails over the edge
        for i in (0..w - 1).step_by(5) {
            im.rect(3 + i + seed % 2, 11, 1, 2 + i % 2, ramp(leaf)[1])
        }
    }
    im.outline();
    im
}

impl B {
    fn stamp(&mut self, im: &Img, x: i32, y: i32) {
        for j in 0..im.h {
            for i in 0..im.w {
                if im.on(i, j) {
                    for d in 1..3 {
                        // only the wall behind is darkened: what covers it is drawn next
                        let c = self.im.get(x + i + d, y + j);
                        if c != 0 && !im.on(i + d, j) && (d == 1 || !im.on(i + 1, j)) {
                            self.im.set(x + i + d, y + j, tone(c, if d == 1 { -1.2 } else { -0.6 }))
                        }
                    }
                }
            }
        }
        self.im.blit(im, x, y)
    }
    /// Stand a piece by the wall, `mid` its middle and `foot` where it meets the ground.
    pub(super) fn put(&mut self, what: &str, v: u32, mid: i32, foot: i32) {
        let im = piece(what, v, self.season);
        self.stamp(&im, mid - 20, foot - 39)
    }
    pub fn planter(&mut self, x: i32, y: i32, w: i32) {
        let im = window_box(w, x, self.season);
        self.stamp(&im, x - 2, y - 11)
    }
    /// Lantern on a bracket.
    pub fn lantern(&mut self, x: i32, y: i32) {
        self.put("lantern", self.lit as u32, x + 3, y + 15);
        self.lights.push((x + 2, y + 4))
    }
    /// What the household has put out for the time of year, either side of the door.
    pub fn seasonal(&mut self, dx: i32, h: i32) {
        self.put("pot", 0, dx - 9, h);
        self.put("pot", 0, dx + 25, h);
        self.wreath(dx, h)
    }
}
