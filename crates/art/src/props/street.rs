//! Street furniture and the things on the village square.
use super::*;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, season, frame, lit, style } = ask;
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    let mut im;
    let glow = rgb(if lit { 0xffe890 } else { 0xc8d8d8 });
    match kind {
        "hedge" => return Some(hedge(var, season)),
        "bin" => {
            im = Img::new(16, 24);
            cyl(&mut im, 2, 8, 12, 14, 0x5c7a68);
            for x in [4, 7, 10] {
                im.rect(x, 10, 1, 11, rgb(0x3c5448))
            }
            hoop(&mut im, 2, 12, 12, 1, 0x8aa898);
            im.ell(8.0, 8.0, 7.0, 2.6, rgb(0x7c9a88));
            im.ell(8.0, 8.2, 5.2, 1.5, rgb(0x20282a));
            if var % 2 == 0 {
                im.rect(6, 5, 4, 3, rgb(0xf0e8d4));
                im.rect(8, 4, 3, 2, rgb(0xd0c4a8))
            } else {
                im.rect(5, 6, 3, 2, rgb(0xc88848));
                im.rect(9, 5, 2, 3, rgb(0xe8e0cc))
            }
        }
        "postbox" => {
            im = Img::new(18, 32);
            let r = ramp(0xb4503c);
            im.rect(5, 26, 8, 4, rgb(0x3a3438));
            cyl(&mut im, 3, 10, 12, 17, 0xb4503c);
            im.ell(9.0, 10.0, 7.5, 4.0, r[1]);
            im.ell(9.0, 8.6, 6.4, 3.6, r[3]);
            im.ell(8.0, 7.6, 3.4, 1.6, r[4]);
            im.rect(5, 14, 8, 2, rgb(0x2a1c1c));
            im.rect(5, 16, 8, 1, r[4]);
            im.rect(6, 19, 6, 4, rgb(0xf4e8cc));
            im.rect(7, 20, 4, 1, rgb(0x8a7a68));
            hoop(&mut im, 3, 25, 12, 1, 0xd8a850)
        }
        "topiary" => {
            im = Img::new(20, 34);
            cyl(&mut im, 5, 24, 10, 8, 0xb87850);
            im.ell(10.0, 24.0, 5.0, 1.8, rgb(0x5a3a28));
            im.rect(9, 17, 2, 7, rgb(0x6e5038));
            let c = [0x58a04c, 0x458c42, 0x8a8a40, 0x5a7a70][season];
            let g = ramp(c);
            for (cy, rr) in [(14.0f32, 7.4f32), (5.6, 4.6)] {
                for y in 0..24 {
                    for x in 0..20 {
                        let (dx, dy) = (x as f32 + 0.5 - 10.0, y as f32 + 0.5 - cy);
                        let d = (dx * dx + dy * dy).sqrt() / rr;
                        if d < 1.0 {
                            let l = -dx * 0.5 - dy + (noise(x as f32 / 1.8, y as f32 / 1.8, 5 + var) - 0.5) * 7.0;
                            im.set(
                                x,
                                y,
                                g[if l > 4.0 {
                                    4
                                } else if l > 0.5 {
                                    3
                                } else if l > -4.0 {
                                    2
                                } else {
                                    1
                                }],
                            )
                        }
                    }
                }
            }
        }
        "railing" => {
            im = Img::new(18, 22);
            let r = ramp(0x4a5650);
            for x in [1, 5, 9, 13] {
                im.rect(x, 5, 2, 15, r[2]);
                im.rect(x, 5, 1, 15, r[4]);
                im.set(x, 3, r[4]);
                im.rect(x, 4, 2, 1, r[3])
            }
            for y in [7, 17] {
                im.rect(0, y, 18, 1, r[4]);
                im.rect(0, y + 1, 18, 1, r[1])
            }
            if season == 3 {
                snow(&mut im, 2)
            }
            return Some(im);
        }
        "fingerpost" => {
            im = Img::new(38, 46);
            beam(&mut im, 18, 4, 3, 40, 0x8a6444);
            im.ell(19.5, 3.5, 2.6, 2.4, rgb(0xd8b050));
            for (y, left, c) in [(8, false, 0xe8dcc0u32), (16, true, 0xdccfae), (24, false, 0xe8dcc0)] {
                let r = ramp(c);
                let (a, b) = if left { (4, 24) } else { (15, 33) };
                im.rect(a, y, b - a, 6, r[2]);
                im.rect(a, y, b - a, 1, r[4]);
                im.rect(a, y + 5, b - a, 1, r[0]);
                for k in 0..3 {
                    let x = if left { a - 1 - k } else { b + k };
                    im.rect(x, y + k, 1, 6 - k * 2, r[2])
                }
                for x in (a + 3..b - 3).step_by(3) {
                    im.rect(x, y + 2, 2, 1, rgb(0x5a4a40));
                    im.rect(x, y + 3, 1, 1, rgb(0x5a4a40))
                }
            }
        }
        "cafe" => {
            im = Img::new(40, 40);
            for x in [2, 28] {
                let r = ramp(0x5c7a68);
                im.rect(x, 20, 9, 2, r[3]);
                im.rect(x, 22, 9, 1, r[0]);
                for q in [x, x + 7] {
                    im.rect(q, 22, 2, 11, r[1])
                }
                let bx = if x < 10 { x } else { x + 7 };
                im.rect(bx, 9, 2, 12, r[3]);
                im.rect(bx, 9, 1, 12, r[4])
            }
            let t = ramp(0xe8dcc0);
            im.rect(19, 19, 2, 15, rgb(0x4a5650));
            im.rect(14, 34, 12, 2, rgb(0x4a5650));
            im.ell(20.0, 19.5, 9.0, 3.6, t[0]);
            im.ell(20.0, 18.0, 9.0, 3.6, t[3]);
            im.rect(15, 14, 4, 4, rgb(0xf8f4ec));
            im.rect(15, 14, 4, 1, rgb(0x7a4a34));
            im.set(19, 15, rgb(0xd8d0c4));
            im.rect(23, 13, 2, 5, rgb(0x6a9a8a));
            im.rect(22, 10, 2, 3, rgb([0xf0a0a8, 0xf0d060, 0xd87040, 0xf4f0ea][season]));
            im.rect(24, 9, 2, 3, rgb([0xf8d8e0, 0xf8f0d0, 0xe0a040, 0xc84840][season]))
        }
        "pump" => {
            im = Img::new(26, 38);
            let r = ramp(0x55706a);
            im.ell(13.0, 33.0, 11.0, 4.4, rgb(0x8a847a));
            im.ell(13.0, 32.0, 10.0, 3.8, rgb(0xb4aca0));
            cyl(&mut im, 9, 10, 7, 22, 0x55706a);
            im.ell(12.5, 9.5, 4.6, 3.0, r[3]);
            im.rect(12, 4, 1, 4, r[4]);
            im.rect(15, 15, 6, 2, r[3]);
            im.rect(20, 15, 2, 5, r[2]);
            im.line(9, 12, 3, 9, r[4]);
            im.line(9, 13, 3, 10, r[1]);
            im.line(3, 9, 2, 20, r[3]);
            im.line(4, 10, 3, 20, r[1]);
            im.rect(18, 26, 7, 7, rgb(0xa8845c));
            im.rect(18, 26, 7, 1, rgb(0xd8b888));
            im.rect(18, 29, 7, 1, rgb(0x6a6470));
            im.rect(24, 27, 1, 6, rgb(0x7a5a3c))
        }
        "bicycle" => {
            im = Img::new(38, 28);
            for cx in [8.0f32, 29.0] {
                for k in 0..60 {
                    let a = k as f32 * 0.105;
                    let (x, y) = (cx + a.cos() * 6.6, 19.0 + a.sin() * 6.6);
                    im.set(x as i32, y as i32, rgb(0x3a3438))
                }
                for k in 0..6 {
                    let a = k as f32 * 1.047;
                    im.line(cx as i32, 19, (cx + a.cos() * 5.0) as i32, (19.0 + a.sin() * 5.0) as i32, rgb(0x9a9ca0))
                }
                im.rect(cx as i32 - 1, 18, 2, 2, rgb(0x5a5460))
            }
            let c = rgb(0x4f8078);
            let d = rgb(0x7cb0a4);
            for (a, b, x, y) in
                [(8, 19, 14, 10), (14, 10, 25, 10), (25, 10, 17, 19), (17, 19, 14, 10), (8, 19, 17, 19), (29, 19, 25, 8)]
            {
                im.line(a, b, x, y, c);
                im.line(a, b - 1, x, y - 1, d)
            }
            im.rect(11, 7, 6, 2, rgb(0x6a4434));
            im.rect(24, 6, 5, 1, rgb(0x3a3438));
            im.rect(28, 7, 7, 6, rgb(0xc89a60));
            im.rect(28, 7, 7, 1, rgb(0xe8c890));
            im.rect(28, 10, 7, 1, rgb(0x9a7040));
            blossom(&mut im, 27, 2, 8, 5, season, var)
        }
        "plaza" => return Some(plaza(season)),
        "fountain" => {
            // two tiers of pale stone; the water falls in four threads and rings the pool
            im = Img::new(60, 66);
            let st = 0xc4bcac;
            let r = ramp(st);
            let ice = season == 3;
            let wa = if ice { ramp(0xb8d4e0) } else { ramp(0x5a9cb8) };
            for y in 0..14 {
                let q = y as f32;
                im.ell(30.0, 38.0 + 14.0 - q, 28.0, 12.0, r[if y == 13 { 4 } else { 2 }]);
            }
            for x in 2..58 {
                for y in 40..65 {
                    if im.on(x, y) && im.get(x, y) == r[2] {
                        let t = (x - 2) as f32 / 56.0;
                        let c = if t < 0.2 {
                            r[3]
                        } else if t > 0.72 {
                            r[1]
                        } else {
                            r[2]
                        };
                        let u = ((t * 2.0 - 1.0).asin() * 9.0 + 20.0) as i32;
                        im.set(x, y, if (u * 7 + y / 7 * 3) % 7 == 0 && (x + y) % 2 == 0 { tone(c, -0.8) } else { c })
                    }
                }
            }
            im.ell(30.0, 39.0, 25.0, 9.6, r[1]);
            im.ell(30.0, 40.0, 24.0, 8.8, wa[2]);
            im.ell(28.0, 41.5, 18.0, 6.0, wa[3]);
            im.ell(27.0, 42.4, 13.0, 4.0, wa[2]);
            if !ice {
                for i in 0..9 {
                    let a = i as f32 * 0.7 + o as f32 * 0.35;
                    im.over((30.0 + a.cos() * 19.0) as i32, (40.5 + a.sin() * 6.6) as i32, wa[4]);
                    im.over((31.0 + a.cos() * 19.0) as i32, (40.5 + a.sin() * 6.6) as i32, wa[4])
                }
            }
            for y in 0..18 {
                let ww = 4 + (y - 9i32).abs() / 4;
                for x in -ww..=ww {
                    im.set(
                        30 + x,
                        24 + y,
                        if x < -ww / 2 {
                            r[4]
                        } else if x > ww / 2 {
                            r[1]
                        } else {
                            r[3]
                        },
                    )
                }
            }
            for q in 0..5 {
                im.ell(30.0, 25.0 - q as f32, 15.0 - (4 - q) as f32 * 1.6, 5.0, r[if q == 4 { 4 } else { 1 + q / 2 }])
            }
            im.ell(30.0, 21.0, 12.4, 3.4, wa[2]);
            im.ell(28.5, 21.4, 8.0, 1.8, wa[3]);
            for y in 0..10 {
                im.rect(28, 11 + y, 5, 1, r[2]);
                im.set(28, 11 + y, r[4]);
                im.set(32, 11 + y, r[1])
            }
            // a small stone moth on top
            for (x, y, ww) in [(23, 5, 5), (22, 6, 7), (23, 7, 6), (24, 8, 5), (25, 9, 4)] {
                im.rect(x, y, ww, 1, r[4]);
                im.rect(61 - x - ww, y, ww, 1, r[2])
            }
            im.rect(29, 4, 3, 8, r[3]);
            im.set(28, 2, r[3]);
            im.set(32, 2, r[3]);
            im.set(29, 3, r[3]);
            im.set(31, 3, r[3]);
            for (x, top, foot) in [(17, 22, 39), (43, 22, 39), (24, 25, 43), (37, 25, 43)] {
                for y in top..foot {
                    let c = if ice {
                        wa[4]
                    } else if (y + o * 2 + x) % 4 < 2 {
                        wa[4]
                    } else {
                        wa[3]
                    };
                    im.set(x, y, c);
                    if ice && y < foot - 6 {
                        im.set(x + 1, y, wa[3])
                    }
                }
                if !ice {
                    im.rect(x - 1, foot, 3, 1, wa[4])
                }
            }
        }
        "sign" => {
            im = Img::new(20, 28);
            beam(&mut im, 9, 12, 3, 15, 0x8a5c3c);
            beam(&mut im, 1, 5, 18, 10, 0xc89058);
            im.rect(4, 8, 10, 1, w[0]);
            im.rect(4, 11, 7, 1, w[0]);
            im.poly(&[(15.0, 7.0), (18.0, 9.5), (15.0, 12.0)], w[0])
        }
        "board" => {
            im = Img::new(36, 38);
            for x in [3, 30] {
                beam(&mut im, x, 8, 3, 29, 0x7a5238)
            }
            beam(&mut im, 2, 10, 32, 19, 0xb8804c);
            im.rect(4, 12, 28, 15, rgb(0xd8b078));
            for (x, y, c) in [
                (6, 13, 0xfff8e8),
                (14, 15, 0xffe8a0),
                (22, 13, 0xf8f4f0),
                (8, 21, 0xe0f0f8),
                (17, 22, 0xfff8e8),
                (25, 21, 0xf8d8d0),
            ] {
                im.rect(x, y, 6, 5, rgb(c));
                im.rect(x + 1, y + 2, 4, 1, rgb(0x9a8a88));
                im.set(x + 3, y, rgb(0xe04848))
            }
            let r = ramp(0x4a7a88);
            im.poly(&[(0.0, 10.0), (5.0, 3.0), (31.0, 3.0), (36.0, 10.0)], r[2]);
            im.rect(5, 3, 26, 1, r[4]);
            im.rect(0, 9, 36, 1, r[0])
        }
        "board_chest" => return Some(machine("chest", 0, false)),
        "memorial" => {
            im = Img::new(40, 42);
            let s = ramp(0xb4aea4);
            let d = ramp(0x968f88);
            drum(&mut im, 20, 39, 17, 5, 0x9a948c);
            drum(&mut im, 20, 33, 13, 4, 0xaaa49a);
            // the slab has a thickness: a lit face, a darker side, a rounded head
            for y in 0..27 {
                let e = ((1.0 - ((y as f32 - 9.0).min(0.0) / 9.0).powi(2)).sqrt() * 9.5) as i32;
                im.rect(19 + e, 3 + y, 3, 1, d[1]);
                im.rect(19 - e, 4 + y, e * 2 + 1, 1, s[2]);
                im.rect(19 - e, 4 + y, 2, 1, s[4]);
                im.set(19 + e, 4 + y, s[1])
            }
            for i in 0..14 {
                im.over(11 + (hash(i, 1, 5) % 16) as i32, 6 + (hash(i, 2, 5) % 24) as i32, s[1 + (i % 2) as usize * 2])
            }
            im.ell(19.0, 13.0, 4.8, 4.8, s[1]);
            im.ell(19.0, 13.0, 4.0, 4.0, d[0]);
            im.ell(19.0, 13.4, 2.0, 2.6, glow);
            im.rect(18, 9, 3, 1, rgb(0xe0b858));
            im.rect(17, 16, 5, 1, rgb(0xe0b858));
            for k in 0..4 {
                let l = [12, 9, 11, 6][k as usize];
                im.rect(19 - l / 2, 20 + k * 2, l, 1, d[0])
            }
            for (x, y) in [(10, 29), (12, 30), (27, 29), (11, 27)] {
                im.rect(x, y, 3, 2, rgb(0x6a9450));
                im.set(x, y, rgb(0x94b868))
            }
            for (x, y, c) in [
                (8, 33, 0xe08898u32),
                (11, 35, 0xf4f0e4),
                (14, 34, 0xf0cc60),
                (26, 35, 0xe08898),
                (29, 34, 0xf4f0e4),
                (32, 32, 0xf0cc60),
            ] {
                im.line(x + 1, y + 1, x + 1, y + 4, rgb(0x4c8040));
                im.rect(x, y, 3, 2, rgb(c));
                im.set(x + 1, y - 1, rgb(c));
                im.set(x + 1, y + 1, rgb(0xd89838))
            }
        }
        "bench" => {
            let ww = if style.is_empty() && var == 0 { 18 } else { 34 };
            im = Img::new(ww, 23);
            let s = ramp(0xc89058);
            for x in [2, ww - 5] {
                beam(&mut im, x, 1, 3, 13, IRON);
                beam(&mut im, x, 17, 3, 5, IRON)
            }
            for y in [1, 5] {
                beam(&mut im, 1, y, ww - 2, 3, 0xb8804c)
            }
            im.rect(2, 8, ww - 4, 2, rgb(0x4a3034));
            // slatted seat, seen from above
            for k in 0..3 {
                im.rect(0, 10 + k * 3, ww, 2, s[3]);
                im.rect(0, 10 + k * 3, ww, 1, s[4]);
                im.rect(0, 12 + k * 3, ww, 1, s[0])
            }
            im.rect(0, 18, ww, 1, s[1]);
            for x in [0, ww - 3] {
                im.rect(x, 7, 3, 11, rgb(0x4a4858));
                im.rect(x, 7, 3, 1, rgb(0x9a98b0));
                im.rect(x, 8, 1, 9, rgb(0x7a7890))
            }
        }
        "swing" => {
            im = Img::new(56, 44);
            let r = ramp(0xb85c50);
            let c = ramp(0xa8a4b0);
            for (x, a) in [(8, 1), (48, 1)] {
                for s in [-1i32, 1] {
                    let q = if s < 0 { 3 } else { a };
                    im.thick(x as f32, 5.0, (x + s * 6) as f32, 41.0, 1.0, r[2]);
                    im.line(x - (s < 0) as i32, 5, x + s * 6 - 1, 41, r[q as usize])
                }
                im.rect(x - 3, 25, 7, 2, r[1]);
                im.rect(x - 3, 25, 7, 1, r[3])
            }
            for (x, k) in [(15, o), (33, 1 - o)] {
                for y in 6..33 {
                    let d = k * (y - 6) / 24;
                    for q in [0, 9] {
                        im.set(x + q - d, y, c[if y % 3 == 0 { 1 } else { 3 }])
                    }
                }
                im.rect(x - 2 - k, 31, 14, 2, ramp(0xc89458)[4]);
                im.rect(x - 2 - k, 33, 14, 3, ramp(0xc89458)[1]);
                im.rect(x - 1 - k, 33, 12, 1, ramp(0xc89458)[2])
            }
            im.rect(4, 2, 48, 4, r[2]);
            im.rect(4, 2, 48, 1, r[4]);
            im.rect(4, 5, 48, 1, r[0]);
            for x in [15, 24, 33, 42] {
                im.rect(x - 1, 4, 3, 3, c[2]);
                im.set(x - 1, 4, c[4])
            }
        }
        "slide" => {
            im = Img::new(46, 46);
            let p = ramp(0x5c86a4);
            let y = ramp(0xd8a448);
            // ladder on the left, the chute comes down and out towards you between raised sides
            for x in [4, 13] {
                im.thick(x as f32 + 1.0, 4.0, x as f32 - 1.0, 43.0, 1.0, p[2]);
                im.line(x, 4, x - 2, 43, p[4])
            }
            for k in 0..6 {
                im.rect(4 - k / 3, 13 + k * 5, 9, 2, p[3]);
                im.rect(4 - k / 3, 14 + k * 5, 9, 1, p[0])
            }
            im.rect(4, 8, 15, 3, y[3]);
            im.rect(4, 10, 15, 2, y[0]);
            im.line(5, 2, 18, 2, p[3]);
            im.line(5, 3, 18, 3, p[1]);
            im.rect(17, 2, 2, 8, p[2]);
            im.thick(30.0, 26.0, 30.0, 43.0, 1.0, p[1]);
            for k in 0..29 {
                let t = k as f32 / 28.0;
                let yy = 9.0 + if t < 0.85 { t * 30.0 } else { 25.5 + (t - 0.85) * 10.0 };
                let yy = yy as i32;
                let x = 16 + k;
                im.rect(x, yy, 1, 2, y[4]);
                im.rect(x, yy + 2, 1, 5, tone(y[2], 0.6 - t * 0.8));
                im.rect(x, yy + 3, 1, 1, y[3]);
                im.rect(x, yy + 7, 1, 2, y[3]);
                im.rect(x, yy + 9, 1, 3, y[1]);
                im.rect(x, yy + 11, 1, 1, y[0])
            }
        }
        "stall" => {
            im = Img::new(58, 62);
            let c = [0xc84c44u32, 0x4a9468, 0x5480b4, 0x8c5c9c][var as usize % 4];
            let cream = 0xf4ead4u32;
            // the back wall in the shade of the awning, with a shelf and things hung to dry
            im.rect(5, 16, 48, 24, rgb(0x4a3228));
            for x in 0..8 {
                im.rect(5 + x * 6, 16, 1, 24, rgb(0x3a2620))
            }
            im.rect(5, 16, 48, 6, rgb(0x2e1e1c));
            im.rect(5, 22, 48, 2, rgb(0x3a2620));
            beam(&mut im, 6, 31, 46, 2, 0x7a5436);
            for i in 0..7 {
                let x = 9 + i * 6;
                let q = [0xb87850u32, 0x7a98a8, 0xc8a860, 0x8a6a9a][(i as u32 + var) as usize % 4];
                if i % 3 == 1 {
                    im.ball(x as f32 + 1.0, 28.5, 2.4, 2.6, q);
                    im.rect(x, 25, 2, 1, rgb(0xd8c8a8))
                } else {
                    im.rect(x - 1, 27, 4, 4, ramp(q)[1]);
                    im.rect(x - 1, 27, 1, 4, ramp(q)[3]);
                    im.rect(x, 25, 2, 2, ramp(q)[2])
                }
            }
            for (x, l) in [(14, 4), (29, 3), (43, 5)] {
                im.rect(x, 20, 1, l, rgb(0x8a7050));
                im.ball(
                    x as f32 + 0.5,
                    21.0 + l as f32,
                    1.8,
                    2.2,
                    [0xe8dcc8u32, 0xb84438, 0x8aa850][(x as u32 / 14 + var) as usize % 3],
                )
            }
            // the counter: a top you look down on, with tilted crates of goods, and a front below it
            for y in 0..12 {
                let e = 1 + (11 - y) / 4;
                for x in e..58 - e {
                    im.set(
                        x,
                        35 + y,
                        rgb(if y % 4 == 3 {
                            0xa87848
                        } else if y < 3 {
                            0x9a6c42
                        } else if x < e + 2 {
                            0xe8bc84
                        } else {
                            0xcc9860
                        }),
                    )
                }
            }
            for k in 0..3 {
                let x0 = 5 + k * 17;
                let d = ramp(0x8a5c3a);
                im.rect(x0, 33, 15, 11, d[1]);
                im.rect(x0 + 1, 34, 13, 7, rgb(0x3c2820));
                for i in 0..8 {
                    let (x, y) = (x0 as f32 + 2.8 + (i % 4) as f32 * 3.2, 35.4 + (i / 4) as f32 * 3.6);
                    let q = [
                        [0xd84c40u32, 0xf09c38, 0xf0d050],
                        [0x6cae50, 0xe8e0cc, 0xe08038],
                        [0x8ab4c8, 0xe89a80, 0xb8c4d0],
                        [0x9a64b8, 0x58b4a8, 0xe8a0b8],
                    ][var as usize % 4][k as usize];
                    im.ball(x, y, 2.3, 2.2, q);
                    im.set(x as i32 - 1, y as i32 - 1, tone(rgb(q), 2.2));
                    if var % 4 < 2 {
                        im.set(x as i32, y as i32 - 2, rgb(0x4c7a38))
                    } else {
                        im.set(x as i32 + 1, y as i32, tone(rgb(q), -1.4))
                    }
                }
                im.rect(x0, 41, 15, 4, d[2]);
                im.rect(x0, 41, 15, 1, d[4]);
                im.rect(x0, 44, 15, 1, d[0]);
                im.rect(x0 + 5, 42, 5, 2, rgb(0xf4ead4));
                im.rect(x0 + 6, 42, 3, 1, rgb(0x6a5a50));
            }
            let f = ramp(0xa07048);
            im.rect(2, 47, 54, 13, f[1]);
            for x in 0..6 {
                im.rect(3 + x * 9, 50, 8, 9, f[2]);
                im.rect(3 + x * 9, 50, 1, 9, f[3]);
                im.rect(10 + x * 9, 50, 1, 9, f[1])
            }
            im.rect(2, 47, 54, 3, f[0]);
            im.rect(2, 58, 54, 2, f[0]);
            im.rect(1, 45, 56, 2, rgb(0xdca870));
            im.rect(1, 46, 56, 1, rgb(0x9a6c42));
            // a cloth over the front, in the stall's colour
            for y in 0..8 {
                for x in 20..38 {
                    let q = (x - 20) / 3 % 2 == 0;
                    if y > 5 && (x - 20) % 6 >= 7 - y + 3 {
                        continue;
                    }
                    im.set(
                        x,
                        47 + y,
                        tone(
                            rgb(if q { c } else { cream }),
                            if y == 0 {
                                0.4
                            } else if x % 6 == 1 {
                                -0.8
                            } else {
                                -0.25
                            },
                        ),
                    )
                }
            }
            for (x, l) in [(3, 0), (52, 1)] {
                im.rect(x, 17, 3, 29, w[3 - l]);
                im.rect(x, 17, 1, 29, w[4]);
                im.rect(x + 2, 17, 1, 29, w[1]);
                im.rect(x, 21, 3, 3, w[1])
            }
            // the awning slopes towards you: narrow and bright at the back, wide in front, then a hanging valance
            for y in 0..15 {
                let e = (14 - y) as f32 * 0.42;
                let n = 58.0 - e * 2.0;
                for x in e.ceil() as i32..(58.0 - e) as i32 {
                    let i = ((x as f32 + 0.5 - e) / n * 9.0) as i32;
                    let edge = ((x as f32 + 0.5 - e) / n * 9.0).fract();
                    im.set(
                        x,
                        2 + y,
                        tone(
                            rgb(if i % 2 == 0 { c } else { cream }),
                            1.1 - y as f32 * 0.09 - if edge > 0.86 { 0.5 } else { 0.0 } + if y == 0 { 0.8 } else { 0.0 },
                        ),
                    )
                }
            }
            for x in 0..58 {
                let i = ((x as f32 + 0.5) / 58.0 * 9.0) as i32;
                let u = ((x as f32 + 0.5) / 58.0 * 9.0).fract() * 2.0 - 1.0;
                let h = 3 + ((1.0 - u * u).sqrt() * 3.4) as i32;
                for y in 0..h {
                    im.set(
                        x,
                        17 + y,
                        tone(
                            rgb(if i % 2 == 0 { c } else { cream }),
                            if y == 0 {
                                -1.6
                            } else if y == h - 1 {
                                -1.3
                            } else {
                                -0.55
                            },
                        ),
                    )
                }
            }
            let q = im;
            im = Img::new(60, 63);
            im.blit(&q, 1, 1);
        }
        "lamppost" => {
            im = Img::new(18, 48);
            let r = ramp(IRON);
            im.rect(8, 16, 3, 28, r[2]);
            im.rect(8, 16, 1, 28, r[4]);
            {
                let f = ramp(0xd0c4ac);
                im.ell(9.5, 44.6, 5.4, 2.4, f[1]);
                im.ell(9.5, 43.4, 5.4, 2.2, f[3])
            }
            im.rect(8, 38, 3, 6, r[2]);
            im.rect(8, 38, 1, 6, r[4]);
            im.rect(7, 25, 5, 2, rgb(0xd0a048));
            im.rect(7, 25, 3, 1, rgb(0xf0cc78));
            im.rect(5, 6, 9, 10, if lit { rgb(0xffe890) } else { rgb(0xb0c8d0) });
            im.rect(7, 8, 4, 6, if lit { rgb(0xffffff) } else { rgb(0xd8e8ec) });
            im.rect(5, 6, 1, 10, r[1]);
            im.rect(13, 6, 1, 10, r[1]);
            im.rect(4, 15, 11, 2, r[2]);
            im.poly(&[(3.0, 6.0), (9.5, 0.0), (16.0, 6.0)], r[2]);
            im.rect(3, 5, 13, 1, r[3])
        }
        _ => return None,
    }
    Some(finish(im, season == 3))
}

/// The paving of the village square: seventeen tiles each way, pale flags inside a darker kerb, with a ring round the fountain.
fn plaza(season: usize) -> Img {
    let n = 17 * 16;
    let mut im = Img::new(n, n);
    let mid = n as f32 / 2.0;
    let slab = |x: i32, y: i32, w: i32, h: i32, i: i32, j: i32, c: u32| {
        // (offset in slab, size, which slab, colour)
        let v = (hf(i, j, 71) - 0.5) * 0.7;
        let l = if y == 0 || x == 0 {
            0.55
        } else if y == h - 1 || x == w - 1 {
            -1.15
        } else {
            0.0
        };
        let speck = if hash(x + i * 31, y + j * 17, 72) % 41 == 0 { -0.45 } else { 0.0 };
        tone(rgb(c), v + l + speck)
    };
    // where a road comes in there is no kerb: the flags thin out and the cobbles come up between them
    let town = sim::map::static_map(sim::MapId::Town);
    let at = town.props.iter().find(|p| p.kind == "plaza").map_or((0, 0), |p| (p.x, p.y));
    let road = |side: i32, i: i32| {
        let (x, y) = [(i, -1), (17, i), (i, 17), (-1, i)][side as usize];
        (0..17).contains(&i) && town.at(at.0 + x, at.1 + y) == sim::map::G::Cobble
    };
    // how open the nearest side is just here, 0 to 1
    let open = |x: i32, y: i32| {
        let (e, side) = [(y, 0), (n - 1 - x, 1), (n - 1 - y, 2), (x, 3)].into_iter().min().unwrap_or_default();
        let along = if side % 2 == 0 { x } else { y };
        let k = (-12..=12).step_by(4).filter(|d| road(side, (along + d).div_euclid(16))).count();
        (e, k as f32 / 7.0)
    };
    for y in 0..n {
        for x in 0..n {
            let edge = x.min(y).min(n - 1 - x).min(n - 1 - y);
            let (_, way) = open(x, y);
            let row = (y - 8).div_euclid(16);
            let sx = x - 8 + row.rem_euclid(2) * 8;
            let col = sx.div_euclid(16);
            // judged by the flag, not the pixel, so that whole stones are there or not
            let (deep, by) = open((col * 16 + 16 - row.rem_euclid(2) * 8).clamp(0, n - 1), (row * 16 + 16).clamp(0, n - 1));
            if by > 0.3 && edge < 52 && hf(col, row, 81) < 1.15 - deep as f32 / (46.0 * by) {
                continue;
            }
            let (dx, dy) = (x as f32 + 0.5 - mid, y as f32 + 0.5 - mid - 8.0);
            let d = (dx * dx + dy * dy * 1.25).sqrt();
            let c = if edge < 10 && way > 0.3 {
                if by <= 0.3 {
                    continue;
                }
                let c = slab(sx.rem_euclid(16), (y - 8).rem_euclid(16), 16, 16, col, row, 0xb0a490);
                mix(c, rgb(0xa09480), 0.45)
            } else if edge < 10 {
                // the border: worn stones of all lengths, each set a little differently, with the street showing between
                let down = y.min(n - 1 - y) >= x.min(n - 1 - x);
                let side = down as i32 + 2 * (if down { x > n / 2 } else { y > n / 2 }) as i32;
                let along = if down { y } else { x };
                let k = (along + (hash(along / 32, side, 76) % 9) as i32 - 4).clamp(0, n - 1) / 16;
                let start = (0..n).find(|a| (a + (hash(a / 32, side, 76) % 9) as i32 - 4).clamp(0, n - 1) / 16 == k).unwrap_or(0);
                let end =
                    (start..n).find(|a| (a + (hash(a / 32, side, 76) % 9) as i32 - 4).clamp(0, n - 1) / 16 != k).unwrap_or(n);
                let (u, len) = (along - start, end - start);
                let inset = (hash(k, side, 77) % 4) as i32;
                let v = edge - inset;
                let corner = (u == 0 || u == len - 1) && (v <= 1 || edge == 9);
                if v < 0 || u == len - 1 || corner || v == 0 && (u < 2 || u > len - 3) {
                    continue;
                }
                let tint = [0xa89c8c, 0x9c9488, 0xb0a490, 0xa39080][hash(k, side, 78) as usize % 4];
                slab(u, v, len - 1, 10 - inset, k, side, tint)
            } else if (50.0..60.0).contains(&d) {
                let a = ((dy.atan2(dx) / TAU + 0.5) * 28.0 * 8.0) as i32;
                slab(a % 8, (d - 50.0) as i32, 8, 10, a / 8, 9, 0xa4968a)
            } else {
                let row = (y - 8) / 16;
                let sx = x - 8 + (row % 2) * 8;
                // paler towards the middle, where it's walked on most; some of the outer flags have been replaced
                let out = 1.0 - (edge as f32 / 44.0).min(1.0);
                let c = if hash(sx / 16, row, 79) % 5 == 0 { 0xb0a48f } else { 0xc2b49e };
                mix(slab(sx % 16, (y - 8) % 16, 16, 16, sx / 16, row, c), rgb(0xa09480), out * 0.45)
            };
            im.set(x, y, c);
        }
    }
    if season != 3 {
        // moss in the outer joints, and grass that has got a foot in between the stones
        let g = ramp([0x6ea04c, 0x5e9444, 0xa08a44, 0][season]);
        for k in 0..150 {
            let along = (hf(k, 5, 80) * n as f32) as i32;
            let deep = (hf(k, 6, 80).powi(2) * 26.0) as i32;
            let (x, y) = match k % 4 {
                0 => (along, deep),
                1 => (along, n - 1 - deep),
                2 => (deep, along),
                _ => (n - 1 - deep, along),
            };
            if k % 3 == 0 && deep < 9 {
                for (dx, h) in [(-2, 2), (-1, 4), (0, 3), (1, 5), (2, 2)] {
                    im.line(x + dx, y, x + dx + dx.signum() * (h > 3) as i32, y - h, g[1 + (dx + 3) as usize % 3])
                }
            } else {
                im.over(x, y, g[1]);
                im.over(x + 1, y, g[2]);
                im.over(x, y + 1, g[1])
            }
        }
    }
    let way = |x: i32, y: i32| open(x, y).1;
    if season == 3 {
        // swept clear, with frost in the joints and a bank of snow along the kerb
        for y in 0..n {
            for x in 0..n {
                let e = x.min(y).min(n - 1 - x).min(n - 1 - y) as f32;
                let c = im.get(x, y);
                let bank = (1.0 - way(x, y) * 1.6).max(-1.0) * 5.0
                    + noise(x as f32 / 11.0, y as f32 / 11.0, 73) * 9.0 * (1.0 - way(x, y));
                if c >> 24 == 0 && e >= bank {
                    continue;
                }
                im.set(
                    x,
                    y,
                    if e < bank - 1.0 {
                        rgb(if hash(x, y, 75) % 23 == 0 { 0xd4dee8 } else { 0xe6ecf2 })
                    } else if e < bank {
                        rgb(0xb8c4d2)
                    } else {
                        mix(c, rgb(0xc4ccda), 0.48)
                    },
                );
            }
        }
    } else if season == 2 {
        for k in 0..70 {
            let (x, y) = ((hf(k, 1, 74) * n as f32) as i32, (hf(k, 2, 74) * n as f32) as i32);
            let c = [0xc07838u32, 0xb85c38, 0xd0a048][k as usize % 3];
            im.rect(x, y, 2, 1, rgb(c))
        }
    }
    im
}

/// A clipped hedge, one tile of it. `var`: 1 joined to the west, 2 east, 4 north, 8 south; the rest is variety.
fn hedge(var: u32, season: usize) -> Img {
    let (west, east, north, south, v) = (var & 1 != 0, var & 2 != 0, var & 4 != 0, var & 8 != 0, (var >> 4) as i32);
    let mut im = Img::new(16, 26);
    let c = [0x4c9444, 0x3c8040, 0x86803c, 0x587468][season];
    let g = ramp(c);
    let line = ink(c);
    // the flat top, and the clipped face below it where nothing carries on to the south
    let (top, lip) = (3, if south { 26 } else { 14 });
    for y in top..26 {
        for x in 0..16 {
            let leaf = hash(x / 2 + v * 8, (y + x % 2) / 2, 5) % 8;
            im.set(
                x,
                y,
                if y < lip {
                    if leaf == 0 {
                        g[2]
                    } else if leaf < 3 {
                        g[4]
                    } else {
                        g[3]
                    }
                } else if y == lip {
                    g[2]
                } else if y > 22 {
                    g[0]
                } else if leaf == 0 {
                    g[3]
                } else if leaf < 4 {
                    g[2]
                } else {
                    g[1]
                },
            );
        }
    }
    if !north {
        for x in 0..16 {
            im.set(x, top, g[4]);
            im.set(x, top - 1, line)
        }
    } else {
        for x in 0..16 {
            for y in 0..top {
                im.set(x, y, g[3])
            }
        }
    }
    if !south {
        im.rect(0, 25, 16, 1, line)
    }
    for y in 0..26 {
        if !im.on(0, y) {
            continue;
        }
        if !west {
            im.set(0, y, line);
            im.set(1, y, if y < lip { g[4] } else { g[2] })
        }
        if !east {
            im.set(15, y, line);
            im.set(14, y, if y < lip { g[2] } else { g[0] })
        }
    }
    // corners rounded off with the shears
    if !north {
        if !west {
            for (x, y) in [(0, top - 1), (0, top), (1, top - 1)] {
                im.set(x, y, 0)
            }
            im.set(1, top, line)
        }
        if !east {
            for (x, y) in [(15, top - 1), (15, top), (14, top - 1)] {
                im.set(x, y, 0)
            }
            im.set(14, top, line)
        }
    }
    if season < 2 && v % 3 == 0 {
        let (x, y) = (4 + v % 7, 6 + v % 5);
        im.rect(x, y, 2, 2, rgb([0xf8f4f0, 0xf0a8b8][season]));
        im.rect(x + 4, y + 3, 1, 1, rgb([0xf8f4f0, 0xf0a8b8][season]))
    }
    if season == 3 {
        for y in top..lip {
            for x in 0..16 {
                if im.on(x, y) && im.get(x, y) != line && hash(x + v * 16, y, 9) % 9 != 0 {
                    im.set(x, y, rgb(if y == lip - 1 && !south { 0xc4d0dc } else { 0xeef2f6 }))
                }
            }
        }
    }
    im
}
