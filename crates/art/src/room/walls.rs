//! What hangs on a wall.
use super::*;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, season, f, lit, style } = ask;
    let mut im;
    match kind {
        "window" => {
            im = Img::new(22, 27);
            let w = match style {
                "witch" | "manor" => 0x7a5a40,
                "clinic" => 0xe0e4e0,
                "harbour" => 0xd6dcd6,
                "fenland" => 0x5c4c3e,
                _ => PALE,
            };
            let (a, b) = glass(season, lit);
            post(&mut im, 3, 3, 16, 17, w);
            for j in 0..13 {
                for i in 0..12 {
                    im.set(5 + i, 5 + j, if (i + j) % 11 < 3 { rgb(b) } else { rgb(a) })
                }
            }
            im.rect(5, 5, 12, 1, tone(rgb(a), -1.5));
            im.rect(5, 5, 1, 13, tone(rgb(a), -1.0));
            if lit {
                im.set(8, 8, rgb(0xf8f4e0));
                im.set(14, 10, rgb(0xf8f4e0));
                im.set(13, 7, rgb(0xc8d0d8))
            } else {
                im.rect(5, 15, 12, 3, rgb([0x84b468u32, 0x74a858, 0xb8944c, 0xe8f0f4][season]))
            }
            im.rect(10, 5, 2, 13, ramp(w)[2]);
            im.rect(5, 11, 12, 1, ramp(w)[2]);
            bx(&mut im, 2, 19, 18, 2, 2, w);
            let c = ramp(cloth(style));
            for (x, d) in [(1, 1), (16, -1)] {
                for y in 0..16 {
                    let pull = if y > 9 { (y - 9) / 3 } else { 0 };
                    let x = if d > 0 { x } else { x + pull };
                    for i in 0..5 - pull {
                        im.set(x + i, 3 + y, c[[3, 2, 4, 2, 1][i as usize]])
                    }
                }
                im.rect(if d > 0 { x } else { x + 2 }, 13, 3, 1, rgb(0xe8c878))
            }
            im.rect(0, 1, 22, 2, ramp(DARK)[2]);
            im.rect(0, 1, 22, 1, ramp(DARK)[4]);
            for x in 0..22 {
                if im.on(x, 23) || (2..20).contains(&x) {
                    im.set(x, 23, 0x5028_1c18)
                }
            }
            return Some(edged(im));
        }
        "wallclock" => {
            im = Img::new(12, 28);
            post(&mut im, 1, 2, 10, 22, DARK);
            im.ell(6.0, 8.0, 4.0, 4.0, rgb(0xb88c48));
            im.ell(6.0, 8.0, 3.2, 3.2, rgb(0xf4ecd8));
            im.line(6, 8, 6, 6, rgb(0x3a2828));
            im.line(6, 8, 8, 9, rgb(0x3a2828));
            im.rect(3, 14, 6, 8, rgb(0x3a2820));
            im.line(6, 14, 6 + [0, 1, 0, -1][f as usize % 4], 19, rgb(0xd8b060));
            im.ell(6.0 + [0.0, 1.0, 0.0, -1.0][f as usize % 4], 19.5, 1.4, 1.4, rgb(0xe8c468));
            return Some(edged(im));
        }
        "calendar" => {
            im = Img::new(14, 24);
            im.rect(6, 0, 2, 2, rgb(0x5a4a40));
            im.rect(1, 2, 12, 18, rgb(0xf4ecd8));
            im.rect(12, 3, 1, 17, rgb(0xcbbd9c));
            im.rect(1, 19, 12, 1, rgb(0xcbbd9c));
            // the season's picture above, the days below
            im.rect(2, 3, 10, 6, rgb([0x9cc890u32, 0x8cc4d8, 0xd8a058, 0xc8d8e4][season]));
            im.rect(2, 7, 10, 2, rgb([0x68a058u32, 0xe0c880, 0xa86838, 0xf4f8fc][season]));
            im.ell(9.5, 5.0, 1.4, 1.4, rgb(0xf8e8a0));
            for y in 0..4 {
                for x in 0..5 {
                    im.set(2 + x * 2, 11 + y * 2, rgb(if (x, y) == (3, 1) { 0xc04838 } else { 0x9a8c78 }))
                }
            }
            return Some(edged(im));
        }
        "pigeonholes" => {
            im = Img::new(46, 27);
            post(&mut im, 0, 1, 46, 23, OAK);
            for j in 0..3 {
                for i in 0..6 {
                    let (x, y) = (3 + i * 7, 3 + j * 7);
                    im.rect(x, y, 6, 6, rgb(0x3c2a20));
                    let h = hash(i, j, 41 + var) % 5;
                    if h < 4 {
                        for k in 0..=h as i32 / 2 {
                            im.rect(
                                x + k,
                                y + 2 + k,
                                5 - k,
                                4 - k,
                                rgb([0xf4ecd8u32, 0xe4d4b0, 0xd8e0dc, 0xecc8b0][(h + k as u32) as usize % 4]),
                            );
                        }
                        im.set(x + 4, y + 3, rgb(0xb4503c))
                    }
                }
            }
        }
        // the Withys': a family's worth, with the cup that was left to dry
        "fivehooks" => {
            im = Img::new(32, 26);
            post(&mut im, 1, 3, 30, 3, OAK);
            for (x, c, h) in [(2, 0xa85448u32, 17), (8, 0x4c5a6c, 19), (20, 0x6c8068, 13)] {
                let k = ramp(c);
                im.rect(x + 1, 6, 4, 2, k[3]);
                im.rect(x, 7, 5, h, k[2]);
                im.rect(x, 7, 1, h, k[3]);
                im.rect(x + 4, 7, 1, h, k[1])
            }
            im.rect(16, 6, 1, 3, rgb(0xb8b0a0));
            let k = ramp(0x5c88a8);
            im.rect(14, 9, 5, 5, k[3]);
            im.rect(14, 9, 1, 5, k[4]);
            im.rect(14, 9, 5, 1, k[1]);
            im.rect(19, 10, 2, 3, k[2]);
            im.set(19, 11, 0);
            // the youngest's is lower down than the rest
            post(&mut im, 25, 11, 6, 2, OAK);
            let k = ramp(0xc8a050);
            im.rect(26, 13, 4, 8, k[2]);
            im.rect(26, 13, 1, 8, k[3])
        }
        "hooks" => {
            im = Img::new(28, 27);
            post(&mut im, 1, 5, 26, 3, OAK);
            for (i, (x, c, h)) in [
                (2, [0x5c7c70u32, 0x7a6450][var as usize % 2], 15),
                (10, 0xb8885c, 12),
                (18, [0xa05448, 0x54788c][var as usize % 2], 16),
            ]
            .into_iter()
            .enumerate()
            {
                let k = ramp(c);
                im.rect(x + 1, 8, 5, 2, k[3]);
                im.rect(x, 9, 7, h, k[2]);
                im.rect(x, 9, 2, h, k[3]);
                im.rect(x + 5, 9, 2, h, k[1]);
                im.rect(x + 3, 11, 1, h - 3, k[1]);
                if i == 1 {
                    im.ell(x as f32 + 3.5, 6.0, 4.0, 1.4, rgb(0xd8b868));
                    im.ell(x as f32 + 3.5, 4.8, 2.2, 1.8, rgb(0xc8a450))
                }
            }
        }
        "pans" => {
            im = Img::new(30, 24);
            im.rect(0, 4, 30, 2, rgb(0x5a4c48));
            im.rect(0, 4, 30, 1, rgb(0x9a8a80));
            for (x, r, c) in [(5, 3.6f32, 0xb87048u32), (14, 4.2, 0x6a6c70), (24, 3.2, 0xb87048)] {
                im.rect(x, 5, 1, 7, rgb(0x4a3c38));
                im.ell(x as f32 + 0.5, 11.0 + r, r, r, rgb(c));
                im.ell(x as f32 + 0.5, 11.0 + r, r - 1.2, r - 1.2, tone(rgb(c), -0.9));
                im.ell(x as f32 - 0.6, 9.8 + r, r - 2.4, r - 2.4, tone(rgb(c), 0.7))
            }
        }
        "herbs" => {
            im = Img::new(28, 24);
            im.rect(0, 3, 28, 1, rgb(0x9a7a50));
            for (i, x) in [3, 9, 15, 21, 25].into_iter().enumerate() {
                let c = [0x7a9450u32, 0xb0885c, 0x8a9c70, 0xc07858, 0x6c8a4c][(i + var as usize) % 5];
                let r = ramp(c);
                im.rect(x, 3, 1, 4, rgb(0xd8c8a0));
                for k in 0..6 {
                    let w = 1 + k / 2;
                    im.rect(x - w / 2 - 1 + 1, 7 + k * 2, w + 1, 2, r[1 + (k as usize + i) % 3])
                }
                im.set(x, 8, r[4])
            }
            return Some(im);
        }
        "wallmap" => {
            im = Img::new(30, 25);
            im.rect(1, 3, 28, 19, rgb(0xe4d4ac));
            im.rect(1, 21, 28, 1, rgb(0xb09868));
            for x in [0, 28] {
                post(&mut im, x, 2, 2, 21, DARK)
            }
            im.poly(&[(4.0, 6.0), (16.0, 5.0), (20.0, 12.0), (12.0, 19.0), (5.0, 15.0)], rgb(0xa8b080));
            im.poly(&[(16.0, 5.0), (27.0, 5.0), (27.0, 20.0), (12.0, 19.0), (20.0, 12.0)], rgb(0x98b8b8));
            im.line(7, 8, 11, 15, rgb(0x8a6a4c));
            im.line(11, 15, 15, 13, rgb(0x8a6a4c));
            im.rect(14, 12, 2, 2, rgb(0xb84c40));
            im.line(22, 9, 24, 9, rgb(0xf0f4f0));
            im.line(20, 15, 23, 15, rgb(0xf0f4f0))
        }
        "toolboard" => {
            im = Img::new(30, 25);
            im.rect(1, 3, 28, 19, ramp(OAK)[2]);
            for x in [8, 15, 22] {
                im.rect(x, 3, 1, 19, ramp(OAK)[1])
            }
            im.rect(1, 3, 28, 1, ramp(OAK)[4]);
            let s = rgb(0xb8bcc0);
            let d = rgb(0x6a5040);
            im.rect(4, 6, 2, 10, d);
            im.rect(2, 5, 6, 3, s);
            im.poly(&[(10.0, 7.0), (20.0, 9.0), (20.0, 12.0), (10.0, 11.0)], s);
            im.rect(9, 6, 3, 5, d);
            im.rect(12, 14, 8, 2, d);
            im.rect(19, 13, 3, 4, s);
            im.rect(25, 5, 2, 7, s);
            im.rect(24, 12, 4, 5, d);
            im.ell(4.5, 19.0, 1.8, 1.8, s)
        }
        "blackboard" => {
            im = Img::new(48, 28);
            im.rect(0, 1, 48, 24, ramp(OAK)[2]);
            im.rect(0, 1, 48, 1, ramp(OAK)[4]);
            im.rect(2, 3, 44, 19, rgb(0x34483c));
            im.rect(2, 3, 44, 1, rgb(0x243028));
            let k = rgb(0xdce4d8);
            for (y, l) in [(6, [6, 4, 7]), (10, [4, 8, 3])] {
                let mut x = 5;
                for w in l {
                    im.rect(x, y, w, 1, k);
                    im.set(x + 1, y - 1, k);
                    x += w + 2
                }
            }
            im.rect(31, 6, 10, 1, k);
            im.rect(31, 6, 1, 9, k);
            im.line(31, 14, 40, 7, rgb(0xe8c878));
            im.ell(12.0, 16.5, 3.0, 3.0, k);
            im.ell(12.0, 16.5, 2.0, 2.0, rgb(0x34483c));
            im.line(15, 17, 20, 14, k);
            bx(&mut im, 1, 22, 46, 2, 2, PALE);
            im.rect(8, 22, 4, 1, rgb(0xf8f4ec));
            im.rect(30, 21, 5, 2, rgb(0xa86850))
        }
        "netwall" => {
            im = Img::new(32, 26);
            let r = rgb(0xb8a078);
            for i in 0..8 {
                im.line(i * 4, 3 + (i - 4).abs() / 2, i * 4 + 4, 10 + i % 2, r);
                for k in 0..4 {
                    let y = 4 + k * 5;
                    let s = ((i as f32 / 7.0 * PI).sin() * 5.0) as i32;
                    im.line(i * 4, y + s, i * 4 + 4, y + s + 3, r);
                    im.line(i * 4 + 4, y + s, i * 4, y + s + 3, r)
                }
            }
            for (x, y, c) in [(3, 6, 0xc86848u32), (11, 9, 0xe0c070), (20, 9, 0x5c8c94), (28, 6, 0xc86848)] {
                im.ball(x as f32, y as f32, 2.4, 2.4, c)
            }
            return Some(im);
        }
        "lifering" => {
            im = Img::new(18, 25);
            im.ell(9.0, 12.0, 7.5, 7.5, rgb(0xf0e8d8));
            for a in 0..4 {
                let a = a as f32 * FRAC_PI_2 + FRAC_PI_4;
                im.ell(9.0 + a.cos() * 5.6, 12.0 + a.sin() * 5.6, 2.3, 2.3, rgb(0xc05c48))
            }
            im.ell(9.0, 12.0, 3.4, 3.4, 0);
            im.ell_with(9.0, 12.0, 7.5, 7.5, |_, _, _, _| 0);
            for y in 0..25 {
                for x in 0..18 {
                    let (dx, dy) = (x as f32 + 0.5 - 9.0, y as f32 + 0.5 - 12.0);
                    let d = (dx * dx + dy * dy).sqrt();
                    if (3.6..7.6).contains(&d) {
                        let red = (dx.abs() - dy.abs()).abs() < 3.0;
                        let l = if d < 4.6 || dy > 3.0 {
                            -0.7
                        } else if dy < -2.0 {
                            0.6
                        } else {
                            0.0
                        };
                        im.set(x, y, tone(rgb(if red { 0xc05c48 } else { 0xece0cc }), l))
                    } else {
                        im.set(x, y, 0)
                    }
                }
            }
        }
        "swords" => {
            im = Img::new(30, 26);
            im.rect(4, 4, 22, 17, ramp(DARK)[2]);
            im.rect(4, 4, 22, 1, ramp(DARK)[4]);
            im.rect(4, 20, 22, 1, ramp(DARK)[0]);
            let s = rgb(0xc4ccd0);
            for (a, b) in [((3, 21), (25, 4)), ((27, 21), (5, 4))] {
                im.thick(a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32, 1.0, s);
                im.line(a.0, a.1, b.0, b.1, rgb(0xeef2f4));
                let u = if b.0 > a.0 { 1 } else { -1 };
                im.thick(a.0 as f32, a.1 as f32, (a.0 + u * 3) as f32, a.1 as f32 - 2.4, 1.0, rgb(0x6a4630));
                im.line(a.0 + u * 3, a.1 - 5, a.0 + u * 6, a.1 - 1, rgb(0xd0a850))
            }
            im.ell(15.0, 12.5, 5.0, 5.4, rgb(0x5c6c64));
            im.ell(15.0, 12.5, 3.8, 4.2, rgb(0x7a9084));
            im.ell(15.0, 12.0, 1.6, 1.6, rgb(0xd0a850))
        }
        "mirror" => {
            im = Img::new(14, 26);
            im.ell(7.0, 12.0, 6.0, 8.5, rgb(0xb08c4c));
            im.ell(6.6, 11.4, 5.4, 7.8, rgb(0xd8b468));
            im.ell(7.0, 12.0, 4.4, 6.9, rgb(0xacc8c8));
            im.thick(5.0, 14.0, 9.0, 8.0, 0.8, rgb(0xe4f0f0));
            im.set(9, 13, rgb(0xe4f0f0))
        }
        "sconce" => {
            im = Img::new(12, 24);
            im.rect(5, 9, 2, 9, rgb(0xb08848));
            im.ell(6.0, 17.0, 2.4, 2.4, rgb(0x8a6838));
            im.rect(3, 9, 6, 1, rgb(0xd8b060));
            im.poly(&[(4.0, 2.0), (8.0, 2.0), (10.0, 9.0), (2.0, 9.0)], rgb(0xf8e4b0));
            im.rect(4, 3, 2, 5, rgb(0xfffaf0))
        }
        "papers" | "innboard" => {
            im = Img::new(24, 24);
            im.rect(1, 3, 22, 17, ramp(OAK)[1]);
            im.rect(2, 4, 20, 15, rgb(0xc09a68));
            for (x, y, w, h, c) in [
                (3, 5, 6, 7, 0xf4ead4u32),
                (10, 6, 5, 6, 0xe8dcb8),
                (16, 5, 5, 8, 0xf4ead4),
                (5, 13, 7, 5, 0xe4d0a8),
                (14, 14, 6, 4, 0xf4ead4),
            ] {
                im.rect(x, y, w, h, rgb(c));
                im.rect(x, y + h, w, 1, rgb(0x8a6a48));
                for k in 0..h / 2 - 1 {
                    im.rect(x + 1, y + 2 + k * 2, w - 2, 1, rgb(0xb0a08c))
                }
                im.set(x + w / 2, y, rgb(0xb84c40))
            }
        }
        "wallshelf" => {
            im = Img::new(18, 26);
            for k in 0..2 {
                let y = 12 + k * 11;
                stock(&mut im, 2, y, 14, style, (var as i32 + k * 3) % 4);
                im.rect(0, y, 18, 2, ramp(OAK)[4]);
                im.rect(0, y + 2, 18, 1, ramp(OAK)[1]);
                for x in [2, 14] {
                    im.rect(x, y + 3, 2, 1, ramp(DARK)[1])
                }
                im.rect(1, y + 3, 16, 1, 0x4028_1c18)
            }
            return Some(edged(im));
        }
        // somebody who isn't here
        "portrait" => {
            im = Img::new(16, 25);
            let v = var as usize % 7;
            post(&mut im, 1, 3, 14, 17, 0xb08c4c);
            im.rect(3, 5, 10, 13, rgb([0x8a9c94u32, 0xb8b49c, 0xa89c88, 0x8cacb0, 0xb4a890, 0x7c9ca4, 0xb0ac98][v]));
            let head = |im: &mut Img, x: f32, y: f32, hair: u32, coat: u32, long: bool| {
                if long {
                    im.ell(x, y + 1.2, 3.0, 3.6, rgb(hair))
                }
                im.poly(&[(x - 3.4, 18.0), (x - 2.4, y + 3.4), (x + 2.4, y + 3.4), (x + 3.4, 18.0)], rgb(coat));
                im.ell(x, y, 2.3, 2.7, rgb(0xe8c09c));
                im.rect(x as i32 - 2, y as i32 - 3, 5, 2, rgb(hair));
                im.set(x as i32 - 1, y as i32, rgb(0x3a2828));
                im.set(x as i32 + 1, y as i32, rgb(0x3a2828))
            };
            match v {
                0 => {
                    head(&mut im, 8.0, 10.0, 0x8a8078, 0x6a5040, false);
                    im.rect(6, 11, 5, 2, rgb(0x9a9088))
                }
                1 => head(&mut im, 8.0, 10.0, 0xa85c38, 0x5c8060, true),
                2 => head(&mut im, 8.0, 10.0, 0x5a4030, 0x8a5c50, true),
                3 => head(&mut im, 8.0, 10.0, 0xd8b468, 0x4c7488, true),
                4 => {
                    im.ell(8.0, 12.0, 3.6, 3.0, rgb(0x6c9c58));
                    im.ell(6.0, 9.0, 1.4, 1.4, rgb(0x6c9c58));
                    im.ell(10.0, 9.0, 1.4, 1.4, rgb(0x6c9c58));
                    im.set(6, 9, rgb(0x2a2428));
                    im.set(10, 9, rgb(0x2a2428));
                    im.rect(6, 13, 5, 1, rgb(0x4a6c40))
                }
                5 => {
                    head(&mut im, 8.0, 10.0, 0xb87848, 0xd8b850, false);
                    im.rect(5, 6, 7, 2, rgb(0xd8b850))
                }
                _ => {
                    head(&mut im, 5.6, 10.5, 0x6a5040, 0x4a4c54, false);
                    head(&mut im, 10.4, 10.8, 0xc88850, 0xf0e8d8, true)
                }
            }
            if matches!(v, 1 | 5) {
                im.rect(2, 20, 12, 1, rgb(0x6a4a34));
                im.rect(7, 18, 2, 2, rgb(0xf4ead4));
                im.set(7, 17, rgb(0xf8c050))
            }
            return Some(edged(im));
        }
        "carvings" => {
            im = Img::new(30, 25);
            im.rect(0, 12, 30, 2, ramp(OAK)[4]);
            im.rect(0, 14, 30, 1, ramp(OAK)[1]);
            let c = |k: f32| tone(rgb(0xc89860), k);
            im.ell(4.0, 9.0, 3.0, 2.2, c(0.0));
            im.ell(6.4, 6.0, 1.6, 1.6, c(0.7));
            im.set(8, 6, c(-1.5));
            im.poly(&[(12.0, 12.0), (13.0, 4.0), (16.0, 3.0), (17.0, 12.0)], c(0.0));
            im.ell(14.5, 3.6, 2.0, 1.8, c(0.8));
            im.rect(20, 8, 7, 4, c(-0.3));
            im.rect(20, 8, 7, 1, c(0.9));
            im.line(25, 8, 27, 3, c(0.4));
            im.rect(20, 11, 1, 2, c(-1.2));
            im.rect(3, 21, 24, 1, ramp(OAK)[3]);
            for (x, h) in [(4, 5), (9, 4), (15, 5), (21, 4)] {
                im.rect(x, 21 - h, 2, h, c(0.4));
                im.ell(x as f32 + 1.0, 21.0 - h as f32, 1.7, 1.3, c(0.9))
            }
        }
        "anatomy" => {
            im = Img::new(16, 27);
            im.rect(2, 2, 12, 22, rgb(0xf0e8d0));
            post(&mut im, 1, 1, 14, 2, OAK);
            post(&mut im, 1, 23, 14, 2, OAK);
            let b = rgb(0x8a5c50);
            im.ell(8.0, 6.0, 1.8, 2.0, b);
            im.line(8, 8, 8, 15, b);
            for y in [9, 11, 13] {
                im.line(6, y, 10, y, b)
            }
            im.line(6, 9, 4, 14, b);
            im.line(10, 9, 12, 14, b);
            im.line(8, 15, 6, 21, b);
            im.line(8, 15, 10, 21, b);
            im.ell(8.6, 10.4, 1.0, 1.0, rgb(0xc84c40));
            return Some(edged(im));
        }
        "banner" => {
            im = Img::new(16, 29);
            let c = ramp([0x4c7464u32, 0xa86848][var as usize % 2]);
            im.rect(1, 2, 14, 2, rgb(0xb88c48));
            im.rect(2, 4, 12, 18, c[2]);
            im.rect(2, 4, 2, 18, c[3]);
            im.rect(12, 4, 2, 18, c[1]);
            im.poly(&[(2.0, 22.0), (14.0, 22.0), (8.0, 28.0)], c[2]);
            im.ell(8.0, 11.0, 3.0, 3.0, rgb(0xe8cc80));
            im.ell(8.0, 11.0, 1.5, 1.5, c[2]);
            im.rect(4, 17, 8, 1, rgb(0xe8cc80));
            return Some(edged(im));
        }
        // the mayor's chain, which he keeps in a frame so that he won't have to wear it
        "chain" => {
            im = Img::new(18, 25);
            post(&mut im, 1, 3, 16, 17, DARK);
            im.rect(3, 5, 12, 13, rgb(0x4c6c60));
            for k in 0..13 {
                let a = k as f32 * 0.262;
                im.set(
                    (9.0 - a.cos() * 4.6) as i32,
                    (7.0 + a.sin() * 5.6) as i32,
                    rgb(if k % 2 == 0 { 0xf0d080 } else { 0xb88c40 }),
                )
            }
            im.ell(9.0, 14.0, 1.9, 1.9, rgb(0xe8c468));
            im.set(9, 14, rgb(0xa84c44));
            return Some(edged(im));
        }
        // Hollis says they're the cow's
        "rosettes" => {
            im = Img::new(28, 24);
            for (x, y, c) in [(6, 8, 0xb84c40u32), (14, 6, 0x4c7488), (22, 9, 0xd8a840)] {
                im.poly(
                    &[
                        (x as f32 - 2.0, y as f32),
                        (x as f32 - 3.0, y as f32 + 10.0),
                        (x as f32, y as f32 + 8.0),
                        (x as f32 + 3.0, y as f32 + 10.0),
                        (x as f32 + 2.0, y as f32),
                    ],
                    tone(rgb(c), -0.7),
                );
                im.ell(x as f32, y as f32, 3.8, 3.8, rgb(c));
                im.ell(x as f32 - 0.4, y as f32 - 0.4, 2.8, 2.8, tone(rgb(c), 0.9));
                im.ell(x as f32, y as f32, 1.8, 1.8, rgb(0xf4ead4))
            }
            return Some(edged(im));
        }
        "tapestry" => {
            im = Img::new(32, 28);
            im.rect(0, 1, 32, 2, ramp(OAK)[3]);
            im.rect(2, 3, 28, 20, rgb(0xd8c49c));
            im.rect(2, 3, 28, 2, rgb(0xa85c48));
            im.rect(2, 20, 28, 3, rgb(0xa85c48));
            im.rect(3, 13, 26, 7, rgb(0x7c9464));
            im.rect(3, 5, 26, 8, rgb(0x9cbcb8));
            im.ell(22.0, 8.0, 2.2, 2.2, rgb(0xe8c868));
            im.poly(&[(3.0, 14.0), (10.0, 8.0), (17.0, 14.0)], rgb(0x6c8480));
            for (x, y) in [(8, 16), (15, 17), (21, 16)] {
                im.rect(x, y, 4, 2, rgb(0xf4ead8));
                im.set(x + 4, y, rgb(0x4a3c38))
            }
            for x in (2..30).step_by(2) {
                im.set(x, 23, rgb(0xd8c49c));
                im.set(x, 24, rgb(0xd8c49c));
                im.set(x, 4, rgb(0xe8cc80));
                im.set(x, 21, rgb(0xe8cc80))
            }
            return Some(edged(im));
        }
        "starchart" => {
            im = Img::new(30, 25);
            im.rect(1, 2, 28, 20, rgb(0x2c3c44));
            post(&mut im, 0, 1, 30, 2, DARK);
            post(&mut im, 0, 21, 30, 2, DARK);
            for y in 0..19 {
                for x in 0..27 {
                    let (dx, dy) = (x as f32 - 13.0, (y as f32 - 9.0) * 1.3);
                    let d = (dx * dx + dy * dy).sqrt();
                    if (d - 11.5).abs() < 0.5 || (d - 6.5).abs() < 0.4 && x % 2 == 0 {
                        im.set(1 + x, 3 + y, rgb(0x8aa49c))
                    }
                }
            }
            let s = [(6, 7), (10, 10), (14, 8), (19, 11), (23, 8), (16, 16), (9, 16)];
            for w in s.windows(2).take(5) {
                im.line(w[0].0, w[0].1, w[1].0, w[1].1, rgb(0x5c7c78))
            }
            for (x, y) in s {
                im.set(x, y, rgb(0xf8ecb8));
                im.set(x + 1, y, rgb(0xe8cc80))
            }
            return Some(edged(im));
        }
        "candles" => {
            im = Img::new(20, 24);
            bx(&mut im, 0, 12, 20, 5, 6, 0xa8a49a);
            for (x, h) in [(2, 8), (6, 5), (10, 10), (15, 6)] {
                im.rect(x, 15 - h, 3, h, rgb(0xf0e4c8));
                im.rect(x + 2, 15 - h, 1, h, rgb(0xc8b490));
                let o = (f as i32 + x) % 2;
                im.rect(x + 1, 12 - h + o, 1, 3 - o, rgb(0xffb848));
                im.set(x + 1, 14 - h, rgb(0xfff0b8))
            }
        }
        "kidart" => {
            im = Img::new(16, 25);
            for (x, y, c) in [(1, 3, 0xf4ead4u32), (8, 5, 0xe8f0e8), (3, 13, 0xf8f0dc)] {
                im.rect(x, y, 7, 8, rgb(c));
                im.rect(x, y + 8, 7, 1, rgb(0x9a8468));
                im.set(x + 3, y, rgb(0xb84c40))
            }
            im.line(2, 7, 4, 5, rgb(0x4c7488));
            im.line(4, 5, 6, 7, rgb(0x4c7488));
            im.rect(9, 11, 5, 1, rgb(0x5c8a50));
            im.ell(12.0, 8.0, 1.5, 1.5, rgb(0xe8b848));
            im.line(4, 18, 6, 16, rgb(0x5a5a60));
            im.line(6, 16, 8, 18, rgb(0x5a5a60));
            im.set(6, 18, rgb(0xe08838));
            return Some(edged(im));
        }
        // Davy's coat. Nobody has moved it.
        "oilskin" => {
            im = Img::new(18, 28);
            post(&mut im, 1, 3, 16, 3, OAK);
            let c = ramp(0xd8b448);
            im.rect(5, 6, 8, 3, c[3]);
            im.poly(&[(4.0, 8.0), (14.0, 8.0), (16.0, 24.0), (2.0, 24.0)], c[2]);
            im.rect(4, 9, 2, 14, c[3]);
            im.rect(12, 9, 2, 14, c[1]);
            im.rect(9, 9, 1, 15, c[0]);
            for y in [11, 15, 19] {
                im.set(8, y, rgb(0x5a4030))
            }
            im.ell(9.0, 5.0, 5.0, 2.0, c[1]);
            im.ell(9.0, 3.6, 3.0, 2.2, c[3])
        }
        "gullwings" => {
            im = Img::new(26, 34);
            bx(&mut im, 9, 27, 8, 2, 4, DARK);
            im.rect(12, 6, 2, 22, ramp(DARK)[2]);
            for s in [-1.0f32, 1.0] {
                for k in 0..5 {
                    let y = 9.0 + k as f32 * 2.6;
                    im.thick(
                        13.0,
                        9.0,
                        13.0 + s * (11.0 - k as f32 * 1.2),
                        y + 3.0,
                        1.5,
                        rgb(if k > 2 { 0xb8c0c0 } else { 0xf0f0e8 }),
                    )
                }
                im.ell(13.0 + s * 10.0, 12.0, 1.8, 1.8, rgb(0x5a6064))
            }
            im.ell(13.0, 6.0, 3.6, 3.4, rgb(0xf8f8f0));
            im.poly(&[(15.0, 5.0), (21.0, 7.0), (15.0, 8.0)], rgb(0xe8a838));
            im.set(14, 5, rgb(0x2a2428))
        }
        // no doormat here: daylight, and sand trodden in
        "mat" if style == "hull" => {
            im = Img::new(40, 18);
            for y in 0..16 {
                let (a, b) = ((hash(y / 4, 1, 93) % 6) as i32, (hash(y / 4, 2, 93) % 6) as i32);
                for x in a..40 - b {
                    let l = 0.5 - (15 - y) as f32 * 0.09 - (hash(x, y, 94) % 3) as f32 * 0.3;
                    im.set(x, y, tone(rgb(0xe0cc98), l))
                }
                if y % 4 != 3 {
                    im.rect(a - 1, y, 2, 1, rgb(0xa08c74));
                    im.rect(39 - b, y, 2, 1, rgb(0x5c4c40))
                }
            }
            return Some(im);
        }
        "mat" => {
            im = Img::new(32, 13);
            let r = ramp(if style == "clinic" { 0x8aa8a4 } else { 0xb09468 });
            im.rect(1, 1, 30, 11, r[1]);
            im.rect(1, 1, 30, 10, r[2]);
            for y in 2..10 {
                for x in 3..29 {
                    if (x + y) % 3 == 0 {
                        im.set(x, y, r[3])
                    }
                }
            }
            im.rect(3, 3, 26, 1, r[1]);
            im.rect(3, 8, 26, 1, r[1]);
            for y in 1..12 {
                if y % 2 == 0 {
                    im.set(0, y, r[3]);
                    im.set(31, y, r[3])
                }
            }
            return Some(im);
        }
        "sill" => {
            im = Img::new(16, 16);
            let r = ramp(DARK);
            for x in 0..16 {
                let l = if x == 0 {
                    r[1]
                } else if x == 15 {
                    r[0]
                } else if x % 5 == 0 {
                    r[1]
                } else if x % 5 == 1 {
                    r[3]
                } else {
                    r[2]
                };
                im.rect(x, 0, 1, 16, l)
            }
            return Some(im);
        }
        // a doorway you look at from the front: posts and a lintel, `var` tiles of it open
        "doorway" => {
            let ww = var as i32 * 16 + 6;
            im = Img::new(ww, 36);
            let c = match style {
                "stone" => 0x7a5a40,
                "clinic" => 0xb8c4c0,
                _ => DARK,
            };
            bx(&mut im, 0, 1, ww, 2, 4, c);
            im.rect(3, 7, ww - 6, 3, 0x7820_1418);
            im.rect(3, 10, ww - 6, 2, 0x4020_1418);
            for x in [0, ww - 3] {
                post(&mut im, x, 5, 3, 31, c)
            }
            return Some(im);
        }
        _ => return None,
    }
    Some(edged(im))
}
