//! What stands about a farmyard and in gardens.
use super::*;
use crate::coffer::Coffer;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, season, frame, .. } = ask;
    let w = ramp(WOOD);
    let mut im;
    let mut snowy = season == 3;
    match kind {
        "shipbin" => {
            im = Img::new(36, 30);
            let c = Coffer { w: 36, lid: 11, body: 15, wood: 0xb8804c, metal: 0x7a7c88, bands: &[4, 30], lock: None };
            c.draw(&mut im, 0, 3);
            im.rect(13, 16, 10, 8, rgb(0xf4e4c0));
            im.rect(15, 19, 5, 2, rgb(0xc85838));
            im.poly(&[(19.0, 17.0), (22.0, 20.0), (19.0, 23.0)], rgb(0xc85838))
        }
        "mailbox" => {
            // a tin box lying along its shelf: the round of its back seen from above, its side facing you, and the lid at
            // the left. Frame 1 has the flag up, the lid down and a letter looking out
            im = Img::new(28, 36);
            let (oak, tin) = (rgb(0x946440), rgb(0x5c8478));
            for (x, y, r, l) in [(9.6, 32.6, 2.8, -0.2), (18.4, 32.8, 2.6, -1.0), (14.0, 33.6, 3.2, 0.5)] {
                im.ell(x, y, r, r * 0.62, tone(rgb(0x9c9894), l - 1.0));
                im.ell(x - 0.3, y - 0.6, r * 0.8, r * 0.42, tone(rgb(0x9c9894), l + 0.8))
            }
            im.rect(12, 20, 5, 13, oak);
            im.rect(12, 20, 1, 13, tone(oak, 1.2));
            im.rect(16, 20, 1, 13, tone(oak, -1.4));
            im.rect(14, 24, 1, 5, tone(oak, -0.7));
            im.rect(13, 21, 3, 1, tone(oak, -2.0));
            im.rect(4, 17, 21, 1, tone(oak, 1.6));
            im.rect(4, 18, 21, 1, tone(oak, 0.4));
            im.rect(4, 19, 21, 2, tone(oak, -1.2));
            // the back: bright where it faces the sky, and rolling over into the side
            for y in 0..14 {
                let l = [1.0, 1.9, 2.3, 2.0, 1.6, 1.1, 0.6, 0.1, -0.5, -0.8, -0.9, -1.0, -1.1, -1.9][y as usize];
                let inset = [2, 1][(y > 0) as usize] * (y < 2) as i32;
                im.rect(4 + inset, 4 + y, 20 - inset, 1, tone(tin, l))
            }
            // two pressed ribs go over it, and the ends have rims
            for x in [10, 18] {
                for y in 0..13 {
                    im.over(x, 4 + y, tone(im.get(x, 4 + y), -0.9));
                    im.over(x + 1, 4 + y, tone(im.get(x + 1, 4 + y), 0.8))
                }
            }
            for y in 1..14 {
                im.set(23, 4 + y, tone(tin, -1.8))
            }
            im.rect(12, 12, 5, 3, rgb(0xeadfc4));
            im.rect(13, 13, 3, 1, rgb(0x84705c));
            if frame == 1 {
                im.rect(3, 5, 2, 12, rgb(0x26302e));
                im.poly(&[(0.0, 9.0), (6.0, 7.0), (7.0, 13.0), (1.0, 15.0)], rgb(0xf8f0de));
                im.line(1, 9, 4, 11, rgb(0xc4b290));
                im.line(4, 11, 5, 8, rgb(0xc4b290));
                im.rect(1, 17, 4, 5, tone(tin, 0.4));
                im.rect(1, 17, 4, 1, tone(tin, 1.6));
                im.rect(2, 20, 2, 1, rgb(0xe0bc68));
                im.rect(20, 1, 1, 11, rgb(0x7a3428));
                im.rect(21, 1, 5, 4, rgb(0xc84434));
                im.rect(21, 1, 5, 1, rgb(0xec7c60));
                im.rect(21, 4, 5, 1, rgb(0x982e28))
            } else {
                im.rect(3, 5, 2, 12, tone(tin, 0.6));
                im.rect(3, 5, 1, 12, tone(tin, 1.8));
                im.rect(2, 9, 1, 3, rgb(0xe0bc68));
                im.rect(20, 11, 5, 1, rgb(0x7a3428));
                im.rect(22, 11, 4, 3, rgb(0xb84434));
                im.rect(22, 11, 4, 1, rgb(0xe07058))
            }
            im.rect(20, 11, 1, 2, rgb(0xe0bc68))
        }
        "well" => {
            im = Img::new(38, 50);
            for y in 0..15 {
                for x in 0..32 {
                    let r = ramp(0xa09cac);
                    let k = (x + y / 5 % 2 * 4) % 8;
                    let u = ((x - 16) as f32 / 16.0).asin() * 20.0 + 40.0;
                    let k = if k == 7 { k } else { (u as i32 + y / 5 % 2 * 4) % 8 };
                    let p = if y % 5 == 4 || k == 7 {
                        r[1]
                    } else if k < 2 || y % 5 == 0 {
                        r[3]
                    } else {
                        r[2]
                    };
                    im.set(
                        3 + x,
                        34 + y,
                        if x > 24 {
                            tone(p, -0.7)
                        } else if x < 5 {
                            tone(p, -0.2)
                        } else {
                            p
                        },
                    )
                }
            }
            bow(&mut im, 3, 34, 32, 15);
            for i in 0..5 {
                let x = [5, 9, 20, 27, 31][i];
                im.over(x, 44 - (i as i32 % 2) * 4, rgb(0x6a9a50));
                im.over(x + 1, 44 - (i as i32 % 2) * 4, rgb(0x7cb058))
            }
            im.ell(19.0, 34.0, 16.0, 5.0, rgb(0xc8c4d4));
            im.ell(19.0, 34.0, 12.5, 3.6, rgb(0x2a3a5a));
            im.ell(17.0, 34.5, 6.0, 1.4, rgb(0x5890c0));
            beam(&mut im, 5, 12, 3, 23, 0x8a5c3c);
            beam(&mut im, 30, 12, 3, 23, 0x8a5c3c);
            beam(&mut im, 5, 19, 28, 2, 0x9a6c44);
            im.rect(18, 21, 1, 7, rgb(0xd8c8a0));
            beam(&mut im, 15, 27, 7, 6, 0xa87040);
            let r = ramp(0xb84c44);
            im.poly(&[(0.0, 14.0), (8.0, 3.0), (30.0, 3.0), (38.0, 14.0)], r[2]);
            for k in 0..3 {
                im.rect(8 - k * 3, 5 + k * 4, 22 + k * 6, 1, r[1])
            }
            im.rect(8, 3, 22, 1, r[4])
        }
        "flowerbed" => {
            let ww = if var >= 3000 { 48 } else { 32 };
            im = Img::new(ww, 22);
            im.rect(1, 13, ww - 2, 8, rgb(0x7a4c34));
            for x in 0..ww / 5 {
                beam(&mut im, x * 5, 18, 5, 4, 0xb0a8a8)
            }
            blossom(&mut im, 2, 9, ww - 4, 8, season, var);
            snowy = false
        }
        // ---- village clutter ----
        "planter" => {
            im = Img::new(20, 28);
            cyl(&mut im, 3, 16, 14, 11, 0xa06a40);
            for y in [20, 25] {
                hoop(&mut im, 3, y, 14, 1, 0x5a5468);
                im.set(6, y - 1, rgb(0xa8a4b8))
            }
            im.ell(10.0, 16.0, 7.0, 2.2, ramp(0xa06a40)[3]);
            im.ell(10.0, 16.2, 5.8, 1.4, rgb(0x5a3a28));
            blossom(&mut im, 2, 5, 16, 11, season, var)
        }
        "barrels" => {
            im = Img::new(26, 34);
            let b = machine("keg", 0, false);
            im.blit(&b, 7, -2);
            im.blit(&b, -2, 3);
            im.blit(&ground_obj("crate", 0, false, 0).crop(0, 6, 20, 18), 9, 16);
            return Some(im);
        }
        "picket" => {
            im = Img::new(18, 20);
            for x in [1, 5, 9, 13] {
                im.rect(x, 4, 3, 15, rgb(0xf8f0e4));
                im.rect(x + 2, 5, 1, 14, rgb(0xcabfb8));
                im.set(x + 1, 3, rgb(0xf8f0e4))
            }
            for y in [8, 14] {
                im.rect(0, y, 18, 2, rgb(0xe8dcd0));
                im.rect(0, y + 1, 18, 1, rgb(0xb8aca8))
            }
        }
        "cart" => {
            // a handcart at rest: one tall wheel this side, shafts forward on a prop
            im = Img::new(50, 36);
            let r = ramp(0xb07c48);
            let d = ramp(0x7a5234);
            im.line(35, 24, 48, 27, d[2]);
            im.line(35, 23, 48, 26, r[3]);
            im.rect(46, 25, 4, 2, rgb(0x5a3a2c));
            beam(&mut im, 38, 25, 2, 9, 0x7a5234);
            im.rect(6, 8, 30, 6, d[1]);
            im.rect(6, 8, 30, 1, r[3]);
            for i in 0..34 {
                let (x, y) = (6 + (hash(i, 1, 9) % 29) as i32, 10 + (hash(i, 2, 9) % 4) as i32);
                im.line(x, y, x + 2, y - 1, rgb(if i % 3 == 0 { 0xf0d480 } else { 0xd0a850 }))
            }
            let crop = |im: &mut Img, x: f32, y: f32, k: u32| match k {
                0 => {
                    im.ball(x, y, 4.2, 3.4, 0xe08a34);
                    for o in [-2, 0, 2] {
                        im.line(
                            x as i32 + o,
                            y as i32 - 2,
                            x as i32 + o,
                            y as i32 + 2,
                            rgb(if o == 0 { 0xf4ac54 } else { 0xb8642a }),
                        )
                    }
                    im.rect(x as i32, y as i32 - 4, 1, 2, rgb(0x5a7a3a))
                }
                1 => {
                    im.ball(x, y, 3.8, 3.2, 0x7cb458);
                    im.line(x as i32 - 2, y as i32 + 1, x as i32, y as i32 - 2, rgb(0xc8e4a0));
                    im.line(x as i32 + 2, y as i32 + 1, x as i32 + 1, y as i32 - 2, rgb(0x528a3c))
                }
                _ => {
                    im.ball(x, y, 2.6, 2.6, 0xd04a40);
                    im.set(x as i32 - 1, y as i32 - 1, rgb(0xffb0a0));
                    im.set(x as i32, y as i32 - 3, rgb(0x5a7a3a))
                }
            };
            for (i, (x, y)) in
                [(12.0, 7.0), (21.0, 6.0), (30.0, 7.0), (16.0, 9.6), (26.0, 9.6), (9.6, 10.6), (33.0, 10.6), (21.0, 10.8)]
                    .into_iter()
                    .enumerate()
            {
                crop(
                    &mut im,
                    x,
                    y,
                    if i < 3 {
                        (i as u32 + var) % 2
                    } else if i < 5 {
                        (i as u32 + var + 1) % 2
                    } else {
                        2
                    },
                )
            }
            // near side: three boards between corner posts, strapped with iron
            for y in 0..11 {
                let i = y / 4;
                for x in 4 + i..38 - i {
                    im.set(
                        x,
                        13 + y,
                        if y % 4 == 3 {
                            d[1]
                        } else if y % 4 == 0 {
                            r[3]
                        } else if hf(x / 5, y / 4, 3) > 0.7 {
                            r[1]
                        } else {
                            r[2]
                        },
                    )
                }
            }
            for x in [5, 34] {
                im.rect(x, 9, 3, 16, r[2]);
                im.rect(x, 9, 1, 16, r[4]);
                im.rect(x + 2, 9, 1, 16, d[2]);
                im.rect(x, 9, 3, 1, r[4])
            }
            for x in [12, 28] {
                im.rect(x, 13, 2, 11, rgb(0x5a5864));
                im.rect(x, 13, 1, 11, rgb(0x8c8a98));
                for y in [14, 18, 22] {
                    im.set(x, y, rgb(0xc8c6d0))
                }
            }
            // the wheel, open between its spokes
            let (wx, wy) = (20.5f32, 25.0f32);
            for y in 14..36 {
                for x in 9..32 {
                    let (dx, dy) = (x as f32 + 0.5 - wx, y as f32 + 0.5 - wy);
                    let q = (dx * dx + dy * dy).sqrt();
                    if q > 9.6 {
                        continue;
                    }
                    let a = dy.atan2(dx);
                    let spoke = {
                        let k = (a / FRAC_PI_4).round() * FRAC_PI_4;
                        ((a - k).sin() * q).abs() < 0.75
                    };
                    let lit = -(dx + dy) / q.max(1.0);
                    let c = if q > 8.6 {
                        rgb(if lit > 0.4 { 0x8c8a98 } else { 0x4c4a56 })
                    } else if q > 6.6 {
                        if lit > 0.5 {
                            r[4]
                        } else if lit > -0.3 {
                            r[3]
                        } else {
                            r[1]
                        }
                    } else if q < 2.2 {
                        rgb(if lit > 0.0 { 0xb0aebc } else { 0x6a6876 })
                    } else if spoke {
                        if dy < 0.0 {
                            r[4]
                        } else {
                            r[3]
                        }
                    } else if q > 5.8 {
                        d[0]
                    } else {
                        continue;
                    };
                    im.set(x, y, c)
                }
            }
        }
        "birdbath" => {
            // old stone, worn and chipped, with moss wherever the wet sits
            im = Img::new(28, 34);
            let s = rgb(0x9a958a);
            let moss = [0x7a9a4c, 0x6c8c40, 0x8c8844, 0x74887a][season];
            let rough = |x: i32, y: i32| (hash(x / 2, y / 2, 61 + var) % 7) as f32 * 0.13 - 0.4;
            // the foot: two worn steps
            for (cy, rx, ry, h) in [(29.0, 8.4, 3.4, 2), (26.4, 5.8, 2.4, 2)] {
                for k in (0..=h).rev() {
                    let top = k == 0;
                    im.ell_with(13.5, cy + k as f32, rx, ry, |dx, _, x, y| {
                        tone(s, if top { 1.0 } else { -0.9 } - dx * 0.8 + rough(x, y))
                    })
                }
            }
            // the stem, narrow in the middle
            for y in 14..27 {
                let half = 2.4 + ((y as f32 - 20.0) / 6.5).powi(2) * 1.8;
                for x in 0..28 {
                    let u = (x as f32 - 13.5) / half;
                    if u.abs() <= 1.0 {
                        let ring = (y == 17 || y == 23) as i32 as f32;
                        let deep = if y < 17 { 1.4 } else { 0.0 };
                        im.set(x, y, tone(s, 0.6 - (u + 0.3).max(0.0) * 1.8 - ring - deep + rough(x, y)))
                    }
                }
            }
            // the bowl: a round belly, a broad rim, water down inside it
            for y in 7..17 {
                for x in 0..28 {
                    let u = (x as f32 - 13.5) / 12.4;
                    let drop = (1.0 - u * u).max(0.0).sqrt();
                    if u.abs() <= 1.0 && (y as f32) < 7.6 + drop * 8.0 {
                        let l = -0.1 - (u + 0.4).max(0.0) * 1.4 - (y - 9) as f32 * 0.16;
                        im.set(x, y, tone(s, l + rough(x, y)))
                    }
                }
            }
            im.ell_with(13.5, 7.6, 12.6, 4.8, |dx, dy, x, y| tone(s, 1.5 - (dx + dy) * 0.6 + rough(x, y)));
            im.ell(13.7, 8.0, 10.2, 3.5, tone(s, -1.9));
            im.ell(13.7, 8.7, 9.6, 2.8, rgb(if snowy { 0xc4d8e0 } else { 0x4c8c9c }));
            if snowy {
                im.line(8, 8, 12, 10, rgb(0xe8f4f8));
                im.line(12, 10, 18, 8, rgb(0xa4bcc8))
            } else {
                im.ell(12.0, 9.6, 6.0, 1.5, rgb(0x6cb0b8));
                im.line(8, 9, 12, 9, rgb(0xb4dce0));
                im.set(17, 10, rgb(0xb4dce0));
                // a leaf afloat
                im.rect(18, 8, 2, 1, rgb([0x8aac50, 0x8aac50, 0xc07838, 0x8a7848][season]))
            }
            // a chip out of the rim, and cracks
            im.rect(20, 11, 3, 1, tone(s, -1.5));
            im.set(21, 10, tone(s, -0.9));
            for (x, y) in [(9, 13), (10, 14), (10, 15), (12, 19), (13, 20), (13, 21), (18, 28), (17, 29)] {
                im.over(x, y, tone(s, -2.2))
            }
            // moss: over the rim, trailing down the belly, round the foot
            let mut tuft = |x: i32, y: i32, n: i32, d: i32| {
                for a in 0..n {
                    let len = 1 + (hash(x + a, y, 62) % d as u32) as i32;
                    for b in 0..len {
                        let l = if b == 0 { 1.1 } else { -0.2 - b as f32 * 0.5 };
                        im.over(x + a, y + b, tone(rgb(moss), l - (x > 15) as i32 as f32 * 0.5))
                    }
                }
            };
            tuft(2, 9, 6, 5);
            tuft(9, 12, 4, 3);
            tuft(17, 11, 3, 4);
            tuft(22, 7, 3, 3);
            tuft(5, 5, 4, 2);
            tuft(11, 24, 4, 3);
            tuft(5, 28, 7, 3);
            tuft(16, 30, 6, 2);
            tuft(12, 17, 2, 4);
        }
        "woodpile" => {
            im = cord();
            if snowy {
                snow(&mut im, 4)
            }
            return Some(im);
        }
        "log" => {
            im = Img::new(36, 22);
            let r = ramp(0x8a6244);
            for y in 0..11 {
                let k = ((y as f32 - 5.0) / 6.0).powi(2);
                let l = (k * 3.0) as i32;
                for x in 3 + l..32 - l / 2 {
                    let b = hash(x / 5, y / 2, 8 + var) % 5;
                    im.set(
                        x,
                        8 + y,
                        if y < 3 {
                            r[3]
                        } else if y > 8 {
                            r[0]
                        } else if b == 0 {
                            r[1]
                        } else {
                            r[2]
                        },
                    )
                }
            }
            im.ell(31.0, 13.0, 3.6, 5.6, rgb(0xd8ac78));
            im.ell(31.0, 13.0, 2.2, 3.6, rgb(0xb88858));
            im.ell(31.0, 13.0, 0.9, 1.6, rgb(0x7a5438));
            let g = ramp([0x68a848, 0x58983c, 0x9a9440, 0x7a9a80][season]);
            for i in 0..26 {
                let (x, y) = (4 + (hash(i, 1, 12 + var) % 20) as i32, 7 + (hash(i, 2, 12 + var) % 4) as i32);
                im.over(x, y, g[2 + (i % 2) as usize]);
                im.over(x + 1, y, g[3])
            }
            for (x, c) in [(9, 0xe0a060u32), (13, 0xf0c080)] {
                im.rect(x, 12, 5, 2, rgb(c));
                im.rect(x + 1, 14, 3, 1, tone(rgb(c), -1.4))
            }
        }
        "haybale" => {
            im = Img::new(26, 24);
            let r = ramp(0xdcb04c);
            // a round-shouldered block: the top is seen from above, twine sinks into it
            for y in 4..23 {
                for x in 1..25 {
                    let c = (x == 1 || x == 24) as i32 + (x == 1 || x == 24 || y == 4 || y == 22) as i32;
                    if c > 1 {
                        continue;
                    }
                    let top = y < 12;
                    let t = [6, 7, 18, 19].contains(&x);
                    let k = hash(if top { x / 3 } else { x }, if top { y } else { y / 3 }, 6) % 5;
                    let l = if top { 1.2 } else { -0.2 - (y - 12) as f32 * 0.05 } + [-0.8, -0.3, 0.0, 0.3, 0.8][k as usize]
                        - if y == 12 { 1.1 } else { 0.0 }
                        - if x > 21 { 0.6 } else { 0.0 };
                    im.set(
                        x,
                        y,
                        if t {
                            tone(rgb(0xa04c38), if top { 0.7 } else { -0.2 } - (x % 2) as f32 * 0.9)
                        } else if [5, 8, 17, 20].contains(&x) {
                            tone(r[2], l - 0.9)
                        } else {
                            tone(r[2], l)
                        },
                    )
                }
            }
            for i in 0..9 {
                let x = 2 + (hash(i, 7, 2) % 21) as i32;
                let y = [3, 21][i as usize % 2];
                im.line(x, y, x + 2, y - 1 + (i % 3), r[3 + (i % 2) as usize])
            }
        }
        "laundry" => {
            im = Img::new(52, 40);
            for x in [2, 48] {
                beam(&mut im, x, 5, 2, 34, 0x9a6c44)
            }
            im.line(3, 7, 25, 10, rgb(0xe8e0d0));
            im.line(25, 10, 49, 7, rgb(0xe8e0d0));
            for (i, (x, ww, h, c)) in
                [(7, 9, 15, 0x78a8d8u32), (18, 8, 10, 0xf4ecdc), (28, 10, 17, 0xe88878), (40, 6, 9, 0xf0cc68)].iter().enumerate()
            {
                let r = ramp(*c);
                let s = if (frame as usize + i) % 2 == 0 { 1 } else { 0 };
                im.rect(*x, 9, *ww, h - 4, r[2]);
                im.rect(x + s, 9 + h - 4, *ww, 4, r[2]);
                im.rect(*x, 9, 1, h - 3, r[3]);
                im.rect(x + ww - 2, 9, 1, *h, r[1]);
                im.set(x + 1, 8, w[2]);
                im.set(x + ww - 2, 8, w[2])
            }
        }
        "vegbed" => {
            im = Img::new(48, 22);
            beam(&mut im, 0, 10, 48, 11, 0x9a6c44);
            im.rect(2, 8, 44, 10, rgb(0x6a4430));
            im.rect(2, 8, 44, 1, w[3]);
            for i in 0..5 {
                let (x, y) = (3 + i * 9, 1 + i % 2);
                let g = ramp([0x68b848, 0x50a040, 0x88a040, 0x7aa8a0][season]);
                for a in 0..5 {
                    im.thick(
                        x as f32 + 4.0,
                        y as f32 + 13.0,
                        x as f32 + a as f32 * 2.2,
                        y as f32 + 5.0 - (2 - (a - 2i32).abs()) as f32 * 1.5,
                        0.7,
                        g[2 + (a % 2) as usize],
                    )
                }
                if var % 3 == 0 {
                    im.ball(x as f32 + 4.0, y as f32 + 13.0, 2.2, 2.0, 0xe87830)
                } else if var % 3 == 1 {
                    im.ball(x as f32 + 4.0, y as f32 + 10.0, 4.0, 3.4, [0xa8d870, 0x90c860, 0xb07ac0, 0xd0e8e0][season])
                }
            }
            // room for the outline on either side
            let mut wide = Img::new(50, 22);
            wide.blit(&im, 1, 0);
            im = wide
        }
        "scarecrow_prop" => return Some(machine("scarecrow", frame, false)),
        "hydrangea" => {
            im = Img::new(26, 26);
            let c = [0x4f9c48, 0x3f8840, 0x9a8a40, 0x6a8a78][season];
            foliage(
                &mut im,
                &[(7.0, 18.0, 6.5), (19.0, 18.0, 6.5), (13.0, 12.0, 8.5), (13.0, 19.0, 6.5)],
                c,
                var,
                (13.0, 14.0, 12.0, 11.0),
            );
            if season < 3 {
                let c = [0x88a8f0u32, 0xe890c0, 0xb890e8, 0xf4f0f8][var as usize % 4];
                let r = ramp(if season == 2 { 0xb89080 } else { c });
                for (x, y) in [(7, 9), (15, 5), (20, 13), (11, 15), (4, 17), (17, 20)] {
                    im.ell(x as f32, y as f32, 3.6, 3.0, r[1]);
                    im.ell(x as f32 - 0.4, y as f32 - 0.6, 3.0, 2.4, r[2]);
                    for k in 0..5 {
                        let (a, b) = ((hash(k, x, 4) % 5) as i32 - 2, (hash(k, y, 5) % 4) as i32 - 2);
                        im.over(x + a, y + b, r[3 + (k % 2) as usize])
                    }
                }
            } else {
                for i in 0..7 {
                    im.ball((4 + hash(i, 1, 3) % 18) as f32, (6 + hash(i, 2, 3) % 14) as f32, 1.5, 1.5, 0xd83848)
                }
            }
        }
        // stands in a row with others, so its ends stay open
        "trough" => {
            im = Img::new(16, 20);
            beam(&mut im, 0, 5, 16, 14, 0x9a6c44);
            im.rect(0, 7, 16, 5, rgb(0x3a2620));
            im.rect(0, 5, 16, 2, w[4]);
            im.rect(0, 12, 16, 2, w[4]);
            im.rect(0, 14, 16, 1, w[0]);
            im.rect(0, 17, 16, 1, w[1]);
            for x in [1, 13] {
                im.rect(x, 12, 2, 7, w[1]);
                im.set(x, 13, rgb(0xc8c4d0))
            }
            if var > 0 {
                im.ell(8.0, 8.0, 8.5, 3.6, ramp(0xd8b048)[2]);
                for i in 0..26 {
                    let (x, y) = ((hash(i, 1, 3) % 15) as i32, 4 + (hash(i, 2, 3) % 7) as i32);
                    im.line(x, y, x + 2, y + (i % 3) - 1, ramp(0xe8c050)[1 + (i % 4) as usize])
                }
                im.rect(0, 12, 16, 1, w[4])
            }
            im.rect(0, 19, 16, 1, rgb(0x2c2020));
            return Some(im);
        }
        _ => return None,
    }
    Some(finish(im, snowy))
}

/// Split logs stacked between posts: ends towards us, the bark of the top row running away behind.
pub(crate) fn cord() -> Img {
    let mut im = Img::new(38, 32);
    let bark = rgb(0x6c503c);
    for i in 0..5 {
        let x = 4 + i * 6;
        for k in 0..12 {
            for d in 0..6 {
                let l = [-0.4, 1.0, 0.6, 0.0, -0.8, -2.0][d as usize] + (hf(x + d, k / 3, 14) - 0.5) * 1.1;
                im.set(x + d, 2 + (i % 2) + k, tone(bark, l - (k < 2) as i32 as f32 * 0.7))
            }
        }
    }
    im.rect(4, 12, 30, 18, rgb(0x2c2220));
    // sawn ends, each with its own rim, laid in the hollows of the row below
    const END: [&str; 7] = ["..####..", ".#lccc#.", "#lcccdc#", "#ccoocd#", "#cdoccd#", ".#cddd#.", "..####.."];
    for row in 0..3 {
        for i in 0..5 {
            let (x0, y0) = (3 + i * 7 - row % 2 * 4, 24 - row * 6);
            let cut = tone(rgb(0xc09a70), (hf(i, row, 17) - 0.5) * 1.3);
            for (y, line) in END.iter().enumerate() {
                for (x, k) in line.chars().enumerate() {
                    let c = match k {
                        '#' => rgb(0x4c3628),
                        'l' => tone(cut, 1.2),
                        'c' => cut,
                        'd' => tone(cut, -0.6),
                        'o' => tone(cut, -1.3),
                        _ => continue,
                    };
                    let (x, y) = (x0 + x as i32, y0 + y as i32);
                    if (4..34).contains(&x) && y < 31 {
                        im.set(x, y, c)
                    }
                }
            }
        }
    }
    for x in [1, 34] {
        beam(&mut im, x, 6, 3, 25, 0x8c6848);
        im.rect(x, 5, 3, 1, rgb(0xc09870))
    }
    im.outlined()
}
