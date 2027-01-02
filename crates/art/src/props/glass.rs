//! What stands about in a greenhouse.
use super::*;

const CLAY: u32 = 0xc47850;

/// A flowerpot, `w` wide at the rim, standing on `y`.
fn pot(im: &mut Img, x: i32, y: i32, w: i32, col: u32) {
    let (r, h) = (ramp(col), w * 2 / 3 + 1);
    for k in 0..h {
        let i = (k * 2 / h.max(1)).min(1);
        im.rect(x + i, y - h + k, w - i * 2, 1, r[2]);
        im.set(x + i, y - h + k, r[3]);
        im.set(x + w - 1 - i, y - h + k, r[1])
    }
    im.rect(x - 1, y - h - 1, w + 2, 2, r[3]);
    im.rect(x - 1, y - h, w + 2, 1, r[1])
}
/// Something growing in one: ferns, flowers, herbs, a cactus, seedlings.
fn sprout(im: &mut Img, x: i32, y: i32, k: i32) {
    let g = ramp([0x5c9c54, 0x78ac58, 0x4c8c64, 0x88a850][k as usize % 4]);
    match k % 6 {
        0 => {
            for (a, b) in [(-5, -3), (-3, -7), (0, -9), (3, -7), (5, -3)] {
                im.thick(x as f32, y as f32, (x + a) as f32, (y + b) as f32, 0.8, g[2]);
                im.set(x + a, y + b, g[4])
            }
        }
        1 | 4 => {
            let c = rgb(if k % 6 == 1 { 0xe8788c } else { 0xf0c050 });
            im.ell(x as f32, y as f32 - 3.0, 4.5, 3.2, g[1]);
            im.ell(x as f32 - 0.5, y as f32 - 3.8, 3.6, 2.4, g[3]);
            for (a, b) in [(-3, -5), (1, -7), (3, -4), (-1, -3)] {
                im.rect(x + a, y + b, 2, 2, c);
                im.set(x + a, y + b, tone(c, 1.2))
            }
        }
        2 => {
            im.ell(x as f32, y as f32 - 5.0, 2.6, 5.0, g[1]);
            im.ell(x as f32 - 0.5, y as f32 - 5.5, 1.6, 4.2, g[3]);
            im.rect(x - 1, y - 11, 2, 2, rgb(0xf09090))
        }
        3 => {
            for a in -3..4 {
                im.line(x + a, y, x + a + a / 2, y - 5 - (a * 7 + k).rem_euclid(3), g[if a % 2 == 0 { 2 } else { 3 }])
            }
        }
        _ => {
            im.rect(x, y - 5, 1, 5, g[2]);
            im.ell(x as f32 - 1.5, y as f32 - 5.0, 2.2, 1.4, g[3]);
            im.ell(x as f32 + 2.0, y as f32 - 6.0, 2.2, 1.4, g[4])
        }
    }
}

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, .. } = ask;
    let mut im;
    match kind {
        "lemontree" => {
            im = Img::new(30, 50);
            pot(&mut im, 8, 48, 14, CLAY);
            im.rect(10, 36, 10, 2, rgb(0x5c4030));
            im.rect(14, 24, 2, 13, rgb(0x8a6444));
            im.rect(15, 24, 1, 13, rgb(0x6a4a34));
            let seed = var + 11;
            foliage(
                &mut im,
                &[(9.0, 17.0, 7.0), (21.0, 17.0, 7.0), (15.0, 10.0, 8.5), (15.0, 19.0, 7.0)],
                0x5c9c50,
                seed,
                (15.0, 14.0, 13.0, 12.0),
            );
            // lemons, or oranges on every other one
            let c = rgb(if var % 2 == 0 { 0xf4d048 } else { 0xf09840 });
            for (x, y) in [(6, 18), (12, 8), (19, 12), (23, 19), (14, 21), (17, 4)] {
                im.rect(x, y, 3, 3, c);
                im.rect(x, y, 2, 1, tone(c, 1.3));
                im.set(x + 2, y + 2, tone(c, -1.5))
            }
        }
        // slatted shelves in two steps
        "potstand" => {
            im = Img::new(50, 42);
            for (x, y, h) in [(2, 17, 23), (46, 17, 23), (24, 17, 23)] {
                beam(&mut im, x, y, 2, h, 0x8a6848)
            }
            for (y, d) in [(17, 5), (30, 6)] {
                for k in 0..d {
                    im.rect(0, y + k, 50, 1, if k % 3 == 2 { rgb(0x6c5038) } else { tone(rgb(0xa8845c), 0.6 - k as f32 * 0.15) })
                }
                im.rect(0, y + d, 50, 2, rgb(0x7c5c40))
            }
            for i in 0..5 {
                let (x, k) = (3 + i * 9, i + var as i32 * 3);
                let c = [CLAY, 0xb4a898, 0x7898a0, CLAY][k as usize % 4];
                pot(&mut im, x, 21, 6, c);
                sprout(&mut im, x + 3, 15, k);
                if i != 2 {
                    pot(&mut im, x + 1, 35, 7, [CLAY, CLAY, 0xb4a898][(k + 1) as usize % 3]);
                    sprout(&mut im, x + 4, 29, k + 2)
                }
            }
        }
        // where things get potted up
        "pottingbench" => {
            im = Img::new(34, 36);
            for x in [2, 29] {
                beam(&mut im, x, 22, 3, 13, 0x8a6848)
            }
            beam(&mut im, 2, 30, 30, 2, 0x8a6848);
            im.rect(0, 15, 34, 8, rgb(0xb08c60));
            im.rect(0, 15, 34, 1, rgb(0xd0ac7c));
            im.rect(0, 18, 34, 1, rgb(0x9c7850));
            im.rect(0, 22, 34, 2, rgb(0x7c5c40));
            // a heap of earth and a trowel in it
            im.ell(9.0, 17.5, 7.0, 3.4, rgb(0x54392c));
            im.ell(8.0, 16.4, 5.0, 2.2, rgb(0x70503c));
            im.line(11, 15, 14, 10, rgb(0xc89858));
            im.line(12, 15, 15, 10, rgb(0x94683c));
            // pots, one inside the other
            for k in 0..3 {
                pot(&mut im, 19, 19 - k * 3, 6, CLAY)
            }
            pot(&mut im, 27, 20, 5, 0xb4a898);
            sprout(&mut im, 29, 15, 5);
            // a sack under the bench
            im.ell(20.0, 31.0, 5.5, 4.0, rgb(0xc8b48c));
            im.ell(19.0, 30.0, 3.8, 2.6, rgb(0xdccca8));
            im.rect(18, 26, 4, 2, rgb(0xa88c60))
        }
        "hangbasket" => {
            im = Img::new(20, 27);
            for (a, b) in [(10, 4), (10, 15)] {
                im.line(10, 0, b, 11, rgb(0x6c7478));
                im.line(a, 0, 10, 2, rgb(0x6c7478))
            }
            im.ell(10.0, 13.0, 7.0, 4.0, rgb(0x7c5c40));
            im.rect(4, 11, 13, 2, rgb(0xa88458));
            let (g, c) = (ramp(0x68a454), rgb([0xe8788c, 0xf0c050, 0xf0ece4][var as usize % 3]));
            im.ell(10.0, 10.0, 7.5, 3.6, g[2]);
            im.ell(9.0, 9.0, 5.5, 2.2, g[3]);
            for i in 0..6 {
                // it trails over the side
                let (x, n) = (3 + i * 3 - i / 4, 5 + (hash(i, var as i32, 12) % 7) as i32);
                for k in 0..n {
                    im.set(x + (k + i) / 3 % 2, 11 + k, g[if k % 2 == 0 { 2 } else { 3 }])
                }
                im.rect(x, 7 + (i * 5 + var as i32) % 6, 2, 2, c)
            }
        }
        // a long basin with lilies, to dip a can in
        "lilypool" => {
            im = Img::new(66, 34);
            for y in 0..34 {
                for x in 0..66 {
                    let (u, v) = (((x as f32 + 0.5 - 33.0) / 32.5).abs(), ((y as f32 + 0.5 - 15.0) / 14.5).abs());
                    let d = (u.powf(5.0) + v.powf(4.0)).powf(0.22);
                    let s = rgb(0xb4ac9c);
                    let c = if d > 1.0 {
                        // the front of the rim
                        let up = (((x as f32 + 0.5 - 33.0) / 32.5).abs().powf(5.0)
                            + ((y as f32 - 3.5 - 15.0) / 14.5).abs().powf(4.0))
                        .powf(0.22);
                        if y < 17 || up > 1.0 {
                            continue;
                        }
                        tone(s, if (x + y / 3 * 5) % 11 == 0 { -2.2 } else { -1.4 })
                    } else if d > 0.86 {
                        tone(
                            s,
                            if (x * 2 + y) % 19 == 0 {
                                -0.8
                            } else if d > 0.97 {
                                0.3
                            } else {
                                0.9
                            },
                        )
                    } else {
                        let deep = mix(rgb(0x5ca8a8), rgb(0x387c8c), (1.0 - d).clamp(0.0, 1.0));
                        let n = noise(x as f32 / 6.0, y as f32 / 2.2, 67);
                        tone(
                            deep,
                            if d > 0.8 && y < 15 {
                                -1.3
                            } else if n > 0.76 {
                                1.2
                            } else {
                                0.0
                            },
                        )
                    };
                    im.set(x, y, c)
                }
            }
            for (k, (x, y)) in [(16, 12), (23, 19), (44, 11), (51, 18), (37, 20)].into_iter().enumerate() {
                let c = rgb([0x5c9c54, 0x78a850, 0x6cac58][k % 3]);
                im.ell(x as f32, y as f32 + 1.0, 4.4, 2.6, tone(c, -1.6));
                im.ell(x as f32, y as f32, 4.2, 2.3, c);
                im.rect(x + 2, y, 3, 1, tone(c, -1.6));
                if k % 2 == 0 {
                    im.rect(x - 2, y - 3, 4, 3, rgb(0xf0b8c8));
                    im.rect(x - 1, y - 3, 2, 2, rgb(0xfff0c0))
                }
            }
        }
        _ => return None,
    }
    Some(finish(im, false))
}
