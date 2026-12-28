//! Tools of the village trades.
use super::*;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, f, .. } = ask;
    let mut im;
    match kind {
        "bigforge" => {
            im = Img::new(62, 58);
            let s = |im: &mut Img, x0: i32, y0: i32, x1: i32, y1: i32| {
                for y in y0..y1 {
                    for x in x0..x1 {
                        let row = y / 6;
                        let q = x + row % 2 * 5;
                        let v = hf(q / 10, row, 61) - 0.5;
                        im.set(
                            x,
                            y,
                            tone(
                                rgb(0x7c7874),
                                if q % 10 == 0 || y % 6 == 5 {
                                    -1.7
                                } else if y % 6 == 0 {
                                    0.8 + v
                                } else {
                                    v
                                },
                            ),
                        )
                    }
                }
            };
            for y in 0..22 {
                let k = y / 2;
                s(&mut im, 18 - k, y, 44 + k, y + 1)
            }
            im.rect(6, 22, 50, 3, rgb(0x4a484c));
            im.rect(6, 22, 50, 1, rgb(0x8a888c));
            s(&mut im, 6, 25, 12, 40);
            s(&mut im, 50, 25, 56, 40);
            im.rect(12, 25, 38, 14, rgb(0x1e1718));
            fire(&mut im, 18, 25, 26, 15, f as i32);
            im.rect(4, 38, 54, 6, rgb(0x9a9690));
            im.rect(4, 38, 54, 1, rgb(0xc0bcb4));
            im.rect(14, 38, 34, 4, rgb(0x3a2422));
            for i in 0..26 {
                let (x, y) = (15 + (hash(i, 1, 7) % 31) as i32, 38 + (hash(i, 2, 7) % 4) as i32);
                im.rect(x, y, 2, 1, rgb([0xf59838u32, 0xdc6428, 0x54302a, 0xffcc58][((i + f as i32) % 4) as usize]))
            }
            s(&mut im, 4, 44, 58, 56);
            im.rect(4, 44, 54, 1, rgb(0x3c3838));
            im.rect(20, 48, 22, 8, rgb(0x241c1c));
            for i in 0..14 {
                im.ell(
                    22.0 + (hash(i, 3, 7) % 18) as f32,
                    53.0 + (hash(i, 4, 7) % 3) as f32,
                    2.0,
                    1.6,
                    rgb([0x3a3638u32, 0x4c484a][i as usize % 2]),
                )
            }
        }
        "bellows" => {
            im = Img::new(26, 30);
            post(&mut im, 11, 14, 4, 15, DARK);
            let l = ramp(0x8a5c40);
            let o = (f % 4 / 2) as i32;
            im.poly(&[(1.0, 14.0), (14.0, 6.0 + o as f32), (24.0, 8.0 + o as f32), (24.0, 18.0), (14.0, 21.0)], l[2]);
            for k in 0..3 {
                im.line(12 + k * 4, 8 + o, 12 + k * 4, 19, l[1])
            }
            im.poly(
                &[(1.0, 13.0), (14.0, 4.0 + o as f32), (25.0, 6.0 + o as f32), (25.0, 9.0 + o as f32), (14.0, 8.0 + o as f32)],
                ramp(OAK)[3],
            );
            im.rect(0, 13, 4, 2, rgb(0x6a6c70));
            im.rect(23, 3 + o, 3, 3, ramp(OAK)[4])
        }
        "quench" => {
            im = Img::new(34, 25);
            bx(&mut im, 0, 5, 34, 8, 11, 0x86684c);
            im.rect(2, 6, 30, 6, rgb(0x2e4048));
            im.rect(3, 8, 28, 3, rgb(0x54808c));
            im.rect(6 + f as i32 % 2 * 3, 9, 8, 1, rgb(0x9cc4cc));
            for x in [5, 27] {
                im.rect(x, 13, 3, 11, rgb(0x5a5c60));
                im.rect(x, 13, 1, 11, rgb(0x9a9ca0))
            }
            im.thick(20.0, 9.0, 29.0, 1.0, 0.8, rgb(0x3c3c40))
        }
        "coalbin" => {
            im = Img::new(22, 22);
            bx(&mut im, 0, 7, 22, 6, 8, 0x6a5444);
            im.rect(1, 8, 20, 4, rgb(0x1e1a1c));
            for i in 0..12 {
                im.ball(3.0 + (hash(i, 1, 9) % 17) as f32, 5.0 + (hash(i, 2, 9) % 5) as f32, 2.4, 2.0, 0x3c3a40)
            }
        }
        "weaponrack" => {
            im = Img::new(34, 36);
            bx(&mut im, 0, 26, 34, 4, 5, DARK);
            for (i, x) in [4, 11, 18, 25].into_iter().enumerate() {
                match i {
                    0 | 2 => {
                        im.rect(x, 5, 3, 20, rgb(0xb8c0c4));
                        im.rect(x, 5, 1, 20, rgb(0xe8eef0));
                        im.set(x + 1, 4, rgb(0xb8c0c4));
                        im.rect(x - 2, 21, 7, 2, rgb(if i == 0 { 0xd0a850 } else { 0x9a6448 }));
                        im.rect(x, 23, 3, 4, rgb(0x5a3c2c))
                    }
                    1 => {
                        im.rect(x + 1, 3, 2, 25, rgb(0x8a6040));
                        im.poly(
                            &[(x as f32 - 1.0, 4.0), (x as f32 + 5.0, 3.0), (x as f32 + 5.0, 11.0), (x as f32 - 1.0, 9.0)],
                            rgb(0xa0a8ac),
                        )
                    }
                    _ => {
                        im.rect(x + 1, 6, 2, 22, rgb(0x8a6040));
                        im.poly(
                            &[(x as f32 + 2.0, 0.0), (x as f32 + 5.0, 5.0), (x as f32 + 2.0, 9.0), (x as f32 - 1.0, 5.0)],
                            rgb(0xc4ccd0),
                        )
                    }
                }
            }
            im.rect(0, 15, 34, 2, ramp(DARK)[3]);
            im.rect(0, 17, 34, 1, ramp(DARK)[0]);
            for x in [0, 32] {
                post(&mut im, x, 12, 2, 16, DARK)
            }
        }
        "workbench" => {
            im = Img::new(48, 32);
            for x in [2, 42] {
                post(&mut im, x, 19, 4, 12, DARK)
            }
            im.rect(4, 26, 40, 2, ramp(DARK)[1]);
            bx(&mut im, 0, 9, 48, 9, 4, PALE);
            for (x, w) in [(4, 14), (26, 10)] {
                im.rect(x, 11, w, 1, ramp(PALE)[2])
            }
            im.rect(5, 6, 9, 5, rgb(0x8a6040));
            im.rect(5, 6, 9, 2, rgb(0xb88c60));
            im.rect(8, 4, 2, 3, rgb(0x6a4630));
            im.poly(&[(18.0, 12.0), (31.0, 10.0), (31.0, 14.0), (18.0, 14.0)], rgb(0xb8c0c4));
            im.rect(30, 9, 4, 6, rgb(0x6a4630));
            im.rect(38, 5, 7, 7, rgb(0x5c6064));
            im.rect(38, 5, 7, 2, rgb(0x9a9ca0));
            im.rect(40, 19, 3, 5, rgb(0x5c6064));
            for i in 0..9 {
                im.set(16 + (hash(i, 1, 4) % 20) as i32, 15 + i % 2, rgb(0xf0dcb0))
            }
            im.rect(12, 22, 8, 4, rgb(0xa85c4c))
        }
        "lumber" => {
            im = Img::new(34, 24);
            for (y, n) in [(17, 5), (11, 4), (5, 3)] {
                for i in 0..n {
                    let x = 17 - n * 3 + i * 6;
                    im.rect(x, y, 6, 5, ramp([PALE, 0xb88a58, 0xd8b480][(i + y) as usize % 3])[2]);
                    im.rect(x, y, 6, 1, ramp(PALE)[4]);
                    im.rect(x + 5, y, 1, 5, ramp(PALE)[0]);
                    im.rect(x + 2, y + 2, 2, 1, ramp(PALE)[1])
                }
            }
            im.rect(3, 22, 28, 1, ramp(DARK)[0])
        }
        "sawhorse" => {
            im = Img::new(34, 27);
            for x in [5, 25] {
                im.line(x + 2, 12, x - 2, 26, ramp(OAK)[2]);
                im.line(x + 3, 12, x - 1, 26, ramp(OAK)[1]);
                im.line(x + 2, 12, x + 6, 26, ramp(OAK)[3]);
                im.line(x + 3, 12, x + 7, 26, ramp(OAK)[2])
            }
            bx(&mut im, 0, 6, 34, 5, 3, 0xd8b480);
            im.thick(17.0, 8.0, 27.0, 1.0, 1.0, rgb(0xb8c0c4));
            im.rect(26, 0, 4, 4, rgb(0x8a5040))
        }
        "spinwheel" => {
            im = Img::new(28, 34);
            for y in 0..34 {
                for x in 0..28 {
                    let (dx, dy) = (x as f32 + 0.5 - 11.0, y as f32 + 0.5 - 14.0);
                    let d = (dx * dx + dy * dy).sqrt();
                    let a = (dy.atan2(dx) + f as f32 * 0.2).rem_euclid(FRAC_PI_4);
                    if (8.4..10.4).contains(&d) {
                        im.set(x, y, ramp(OAK)[if dy < 0.0 { 4 } else { 2 }])
                    } else if d < 8.4 && (a < 0.13 || a > 0.67 || d < 2.0) {
                        im.set(x, y, ramp(DARK)[3])
                    }
                }
            }
            im.line(11, 14, 6, 32, ramp(DARK)[2]);
            im.line(12, 14, 7, 32, ramp(DARK)[3]);
            im.line(11, 14, 17, 32, ramp(DARK)[2]);
            bx(&mut im, 6, 25, 20, 3, 2, OAK);
            im.rect(23, 12, 2, 14, ramp(DARK)[2]);
            im.ell(24.0, 10.0, 2.6, 4.4, rgb(0xf0e8d8));
            im.ell(23.4, 8.8, 1.4, 2.0, rgb(0xfffcf4));
            im.line(20, 9, 13, 5, rgb(0xe8dcc8))
        }
        "milkcans" => {
            im = Img::new(24, 26);
            for (x, y) in [(3, 5), (13, 7)] {
                let r = ramp(0x9ca4a4);
                im.rect(x, y + 6, 9, 13, r[2]);
                im.rect(x, y + 6, 2, 13, r[4]);
                im.rect(x + 7, y + 6, 2, 13, r[1]);
                im.rect(x + 2, y + 2, 5, 4, r[2]);
                im.rect(x + 2, y + 2, 1, 4, r[4]);
                im.rect(x + 1, y, 7, 2, r[3]);
                im.rect(x, y + 10, 9, 1, r[1]);
                im.rect(x, y + 18, 9, 1, r[0])
            }
        }
        "breadoven" => {
            im = Img::new(62, 54);
            let c = 0xb87c60;
            for y in 6..52 {
                for x in 2..60 {
                    let u = (x as f32 - 31.0) / 29.0;
                    if y < 24 && (y as f32) < 24.0 - 17.0 * (1.0 - u * u).max(0.0).sqrt() {
                        continue;
                    }
                    let row = y / 5;
                    let q = x + row % 2 * 4;
                    let v = hf(q / 9, row, 41) - 0.5;
                    im.set(
                        x,
                        y,
                        tone(
                            rgb(c),
                            -u * 0.5
                                + if q % 9 == 0 || y % 5 == 4 {
                                    -1.4
                                } else if y % 5 == 0 {
                                    0.6 + v
                                } else {
                                    v
                                },
                        ),
                    )
                }
            }
            im.rect(26, 0, 11, 9, rgb(0x9c6450));
            im.rect(26, 0, 2, 9, rgb(0xc89078));
            im.rect(25, 0, 13, 2, rgb(0xd0a488));
            for (cx, w) in [(18.0f32, 8.5f32), (44.0, 8.5)] {
                for y in 20..36 {
                    for x in 0..62 {
                        let u = (x as f32 + 0.5 - cx) / w;
                        if u.abs() <= 1.2 && y as f32 > 29.0 - 9.5 * (1.0 - u * u / 1.44).max(0.0).sqrt() {
                            let inn = u.abs() <= 1.0 && y as f32 > 29.0 - 7.5 * (1.0 - u * u).max(0.0).sqrt();
                            im.set(x, y, if inn { rgb(0x2a1818) } else { rgb(0xd8b090) })
                        }
                    }
                }
            }
            fire(&mut im, 11, 25, 14, 11, f as i32);
            im.rect(37, 33, 14, 2, rgb(0xc85c30));
            for x in [39.0, 44.0, 49.0] {
                im.ell(x, 32.0, 2.8, 2.2, rgb(0xb87838));
                im.ell(x - 0.5, 31.3, 1.6, 0.9, rgb(0xe0ac60))
            }
            bx(&mut im, 0, 36, 62, 4, 3, 0xc8b49c);
            im.rect(22, 44, 18, 8, rgb(0x2a1c1a));
            for i in 0..4 {
                im.ell(25.0 + i as f32 * 4.0, 49.0, 2.4, 2.4, rgb(0x6a4c36));
                im.ell(25.0 + i as f32 * 4.0, 49.0, 1.5, 1.5, rgb(0xc89c6c))
            }
            im.thick(54.0, 50.0, 58.0, 16.0, 0.8, rgb(0xa87c50));
            im.rect(55, 12, 6, 6, rgb(0xc89c6c))
        }
        "dough" => {
            im = Img::new(34, 28);
            for x in [1, 29] {
                post(&mut im, x, 17, 4, 10, DARK)
            }
            im.rect(4, 23, 26, 2, ramp(DARK)[1]);
            im.rect(8, 19, 6, 4, rgb(0xe4d6b8));
            im.rect(18, 19, 7, 4, rgb(0xb06848));
            bx(&mut im, 0, 6, 34, 9, 3, PALE);
            for i in 0..18 {
                im.rect(3 + (hash(i, 1, 5) % 27) as i32, 7 + (hash(i, 2, 5) % 6) as i32, 2, 1, rgb(0xf8f0e0))
            }
            im.ell(10.0, 9.0, 5.5, 3.4, rgb(0xd8c49c));
            im.ell(9.4, 8.0, 4.4, 2.2, rgb(0xf4e8c8));
            im.thick(18.0, 11.0, 27.0, 8.0, 1.3, rgb(0xc08850));
            im.line(16, 12, 29, 7, rgb(0x8a5c3c));
            im.ell(29.0, 12.0, 2.6, 1.6, rgb(0xf8f0e0))
        }
        "ropecoil" => {
            im = Img::new(20, 18);
            for (y, r) in [(13.0f32, 8.0f32), (10.5, 7.4), (8.0, 6.8)] {
                im.ell(10.0, y, r, 3.6, rgb(0x8a6c48));
                im.ell(10.0, y - 0.8, r, 3.2, rgb(0xc8a878));
                for k in 0..7 {
                    im.set((10.0 - r + 2.0 + k as f32 * 2.2) as i32, y as i32 + 1, rgb(0x9a7c54))
                }
            }
            im.ell(10.0, 7.0, 3.4, 1.5, rgb(0x5a4430));
            im.line(16, 14, 19, 17, rgb(0xc8a878))
        }
        "fishcrate" => {
            im = Img::new(22, 22);
            bx(&mut im, 0, 5, 22, 8, 8, 0x9a8468);
            im.rect(1, 6, 20, 6, rgb(0xd4e4e4));
            for (x, y, c) in [(6.0, 7.0, 0x8aa4acu32), (14.0, 8.0, 0xb8906c), (9.0, 10.0, 0x6c909c)] {
                im.ell(x, y, 4.4, 1.7, rgb(c));
                im.rect(x as i32 + 4, y as i32 - 2, 2, 4, rgb(c));
                im.ell(x - 0.5, y + 0.6, 3.0, 0.7, rgb(0xe0e8e4));
                im.set(x as i32 - 3, y as i32 - 1, rgb(0x2a2428))
            }
            im.rect(1, 17, 20, 1, ramp(0x9a8468)[0])
        }
        // Poppy's case: string, suspects, and one paw print
        "caseboard" => {
            im = Img::new(32, 26);
            im.rect(0, 2, 32, 21, ramp(DARK)[2]);
            im.rect(1, 3, 30, 19, rgb(0xc49c68));
            for (x, y, w, h, c) in [
                (3, 5, 6, 7, 0xf4ead4u32),
                (13, 4, 6, 6, 0xdcd4c0),
                (23, 6, 6, 7, 0xf4ead4),
                (6, 14, 6, 6, 0xe8d8b0),
                (18, 14, 7, 6, 0xf4ead4),
            ] {
                im.rect(x, y, w, h, rgb(c));
                im.rect(x, y + h, w, 1, rgb(0x8a6a48))
            }
            for (x, y, c) in [(6, 8, 0x8a5c40u32), (26, 9, 0x54788c), (16, 7, 0x6a5040)] {
                im.ell(x as f32, y as f32, 1.8, 1.8, rgb(c))
            }
            im.ell(9.0, 17.6, 1.6, 1.3, rgb(0x5a4a40));
            for x in [7, 9, 11] {
                im.set(x, 15, rgb(0x5a4a40))
            }
            for (a, b, c, d) in [(6, 5, 16, 4), (16, 4, 26, 6), (6, 5, 9, 14), (26, 6, 21, 14), (9, 14, 21, 14)] {
                im.line(a, b, c, d, rgb(0xb83c34))
            }
            im.rect(20, 16, 3, 1, rgb(0x6a5a50));
            im.set(21, 18, rgb(0xb83c34))
        }
        "honeyshelf" => {
            im = Img::new(18, 26);
            for k in 0..2 {
                let y = 12 + k * 11;
                for i in 0..3 {
                    let x = 2 + i * 5;
                    let c = [0xe0a030u32, 0xc87c28, 0xf0c058][((i + k) % 3) as usize];
                    im.rect(x, y - 6, 4, 6, rgb(c));
                    im.rect(x, y - 6, 1, 6, tone(rgb(c), 1.6));
                    im.rect(x, y - 7, 4, 1, rgb(0xf4ead4));
                    im.rect(x + 1, y - 4, 2, 2, rgb(0xf8f0dc))
                }
                im.rect(0, y, 18, 2, ramp(OAK)[4]);
                im.rect(0, y + 2, 18, 1, ramp(OAK)[1])
            }
            return Some(edged(im));
        }
        "skep" => {
            im = Img::new(22, 27);
            bx(&mut im, 1, 19, 20, 4, 3, OAK);
            for k in 0..6 {
                let w = [8.6f32, 9.0, 8.4, 7.0, 5.0, 2.6][k as usize];
                let y = 18.5 - k as f32 * 2.9;
                im.ell(11.0, y, w, 2.6, rgb(0xa88040));
                im.ell(11.0, y - 0.7, w, 2.1, rgb(0xd8b468));
                im.ell(9.5, y - 1.2, w * 0.6, 1.0, rgb(0xf0d490))
            }
            im.ell(11.0, 18.5, 2.2, 1.7, rgb(0x3e2a1c));
            for (x, y) in [(3, 6), (18, 10)] {
                im.rect(x, y, 2, 1, rgb(0xe8b838));
                im.set(x + 1, y - 1, rgb(0xf4f8f8))
            }
        }
        _ => return None,
    }
    Some(edged(im))
}
