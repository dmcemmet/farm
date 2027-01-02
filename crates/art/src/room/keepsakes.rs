//! The things that say whose room it is.
use super::*;

/// A paper tag on a bit of string.
fn tag(im: &mut Img, x: i32, y: i32) {
    im.set(x + 1, y - 1, rgb(0xd8c8a0));
    im.rect(x, y, 3, 4, rgb(0xf4ecd4));
    im.rect(x, y + 3, 3, 1, rgb(0xc8b890));
    im.set(x + 1, y + 1, rgb(0x8a7460))
}
/// One of eleven lost things standing at `x`, `y`, nine wide and at most nine high.
fn lost(im: &mut Img, x: i32, y: i32, q: u32) {
    let (fx, fy) = (x as f32, y as f32);
    match q {
        // a bowler, a bear, a pair of boots
        0 => {
            im.ell(fx + 4.5, fy - 1.0, 4.5, 1.2, rgb(0x4a4450));
            im.ball(fx + 4.5, fy - 3.4, 3.0, 2.8, 0x4a4450);
            im.rect(x + 2, y - 3, 6, 1, rgb(0x8a4440))
        }
        1 => {
            im.ball(fx + 4.5, fy - 2.4, 2.8, 2.6, 0xb8885c);
            im.ball(fx + 4.5, fy - 6.2, 2.3, 2.1, 0xc89868);
            im.set(x + 2, y - 8, rgb(0xb8885c));
            im.set(x + 6, y - 8, rgb(0xb8885c));
            im.set(x + 4, y - 7, rgb(0x3a2828));
            im.set(x + 6, y - 7, rgb(0x3a2828))
        }
        2 => {
            for d in [0, 4] {
                im.rect(x + d + 1, y - 7, 3, 7, rgb(0x6a4630));
                im.rect(x + d + 1, y - 7, 1, 6, rgb(0x94684a));
                im.rect(x + d + 3, y - 2, 2, 2, rgb(0x6a4630))
            }
        }
        // a birdcage, a clock, a small case
        3 => {
            for i in 0..5 {
                im.rect(x + 1 + i * 2 - i / 4, y - 7, 1, 7, rgb(0xd0a850))
            }
            im.rect(x + 1, y - 1, 8, 1, rgb(0xa87c38));
            im.rect(x + 2, y - 8, 6, 1, rgb(0xe8c870));
            im.set(x + 4, y - 9, rgb(0xe8c870));
            im.ell(fx + 4.5, fy - 3.4, 1.4, 1.2, rgb(0x6c9cb0))
        }
        4 => {
            im.ball(fx + 4.5, fy - 3.8, 3.6, 3.6, 0xa05448);
            im.ell(fx + 4.5, fy - 3.8, 2.5, 2.5, rgb(0xf4ecd8));
            im.line(x + 4, y - 4, x + 4, y - 6, rgb(0x2c2826));
            im.line(x + 4, y - 4, x + 6, y - 4, rgb(0x2c2826))
        }
        5 => {
            im.rect(x, y - 6, 9, 6, rgb(0x7a8a5c));
            im.rect(x, y - 6, 9, 1, rgb(0xa0b080));
            im.rect(x, y - 1, 9, 1, rgb(0x56644a));
            im.rect(x + 3, y - 8, 3, 2, rgb(0x5a4030));
            im.set(x + 4, y - 7, rgb(0x3a2a24))
        }
        // a horn, a teapot, a ball
        6 => {
            im.thick(fx + 1.0, fy - 2.0, fx + 6.0, fy - 4.0, 0.8, rgb(0xd0a040));
            im.ell(fx + 7.0, fy - 4.6, 1.6, 3.2, rgb(0xe8c060));
            im.ell(fx + 7.4, fy - 4.6, 0.8, 2.2, rgb(0x94682c));
            im.rect(x + 3, y - 3, 2, 3, rgb(0xb88838))
        }
        7 => {
            im.ball(fx + 4.0, fy - 3.0, 3.2, 2.8, 0x7ca0a8);
            im.rect(x + 3, y - 7, 2, 1, rgb(0xb0ccd0));
            im.line(x + 7, y - 3, x + 8, y - 5, rgb(0x7ca0a8));
            im.set(x, y - 4, rgb(0x54747c));
            im.set(x, y - 2, rgb(0x54747c))
        }
        8 => {
            im.ball(fx + 4.5, fy - 3.6, 3.5, 3.5, 0xc86848);
            im.rect(x + 1, y - 4, 7, 1, rgb(0xf0e4c8))
        }
        // folded scarves, a stack of books
        9 => {
            for (i, c) in [0xb09048u32, 0x5c7c70, 0xa85850].into_iter().enumerate() {
                im.rect(x + i as i32 / 2, y - 2 - i as i32 * 2, 9 - i as i32, 2, rgb(c));
                im.rect(x + i as i32 / 2, y - 2 - i as i32 * 2, 9 - i as i32, 1, tone(rgb(c), 1.0))
            }
        }
        _ => books(im, x, y, 8, q as i32 + x),
    }
    if q % 3 != 2 {
        tag(im, x + 5, y - 4)
    }
}
pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, f, .. } = ask;
    let mut im;
    match kind {
        // what people leave on trains, each with a tag on it
        "lostrack" => {
            im = Img::new(34, 44);
            bx(&mut im, 0, 1, 34, 4, 38, 0x7a5a40);
            im.rect(2, 7, 30, 34, rgb(0x3a2a24));
            im.rect(2, 7, 30, 1, rgb(0x281c1a));
            let r = ramp(0x7a5a40);
            for k in 0..3 {
                let y = 17 + k * 11;
                for s in 0..3 {
                    // no two alike on one rack
                    let q = ([0, 4, 7, 2][var as usize % 4] + k * 3 + s * [1, 3, 5, 9][var as usize % 4]) as u32 % 11;
                    lost(&mut im, 3 + s * 10, y, q)
                }
                im.rect(2, y, 30, 1, r[4]);
                im.rect(2, y + 1, 30, 1, r[1])
            }
        }
        "umbrellas" => {
            im = Img::new(16, 30);
            for (i, c) in [0x34343cu32, 0x8a4440, 0x3c5a54, 0x34343c, 0xb08c48].into_iter().enumerate() {
                let (x, h) = (3 + i as i32 * 2, (hash(i as i32, 2, 5) % 5) as i32);
                im.thick(x as f32 + 0.5, 6.0 + h as f32, 5.5 + i as f32, 20.0, 1.2, rgb(c));
                // the crook of the handle
                im.rect(x, 3 + h, 1, 4, rgb(0xb8885c));
                im.set(x + 1, 2 + h, rgb(0xb8885c));
                im.set(x + 2, 3 + h, rgb(0xb8885c))
            }
            drum2(&mut im, 8.0, 17.0, 6.0, 9, 0x6c747c);
            im.rect(3, 19, 10, 1, rgb(0x94a0a4));
            tag(&mut im, 11, 12)
        }
        "trunks" => {
            im = Img::new(26, 34);
            for (x, y, w, h, c) in [(0, 19, 25, 10, 0x7a5038u32), (2, 10, 20, 7, 0x4c6a68), (5, 3, 14, 5, 0xb08850)] {
                bx(&mut im, x, y, w, 3, h, c);
                for q in [x + 3, x + w - 5] {
                    im.rect(q, y, 2, h + 3, tone(rgb(c), -1.2))
                }
                im.rect(x + w / 2 - 2, y + 3, 4, 1, rgb(0xd0a850));
                im.rect(x + w / 2 - 1, y + 4, 2, 2, rgb(0xe8c870))
            }
            tag(&mut im, 19, 23);
            tag(&mut im, 14, 13)
        }
        "piano" => {
            im = Img::new(46, 38);
            bx(&mut im, 0, 2, 46, 5, 17, 0x6a4630);
            panel(&mut im, 4, 9, 38, 11, 0x6a4630, None);
            im.rect(17, 7, 12, 9, rgb(0xf4ead4));
            im.rect(23, 7, 1, 9, rgb(0xc8b898));
            for y in [9, 11, 13] {
                im.rect(18, y, 4, 1, rgb(0x8a7a70));
                im.rect(25, y, 3, 1, rgb(0x8a7a70))
            }
            bx(&mut im, 0, 22, 46, 5, 3, 0x7a5238);
            im.rect(3, 22, 40, 4, rgb(0xf8f4e8));
            for x in 3..43 {
                if x % 3 == 0 {
                    im.rect(x, 22, 1, 4, rgb(0xb8b0a4))
                }
            }
            for x in (4..42).step_by(3) {
                if x % 7 != 0 {
                    im.rect(x, 22, 2, 2, rgb(0x2c2424))
                }
            }
            im.rect(2, 30, 42, 6, ramp(0x6a4630)[1]);
            for x in [1, 42] {
                im.rect(x, 30, 3, 7, ramp(0x6a4630)[3])
            }
            for x in [6, 38] {
                im.rect(x, 0, 2, 4, rgb(0xf0e4c8))
            }
        }
        "globe" => {
            im = Img::new(20, 34);
            im.rect(9, 20, 2, 9, ramp(DARK)[2]);
            im.ell(10.0, 30.0, 6.0, 2.2, ramp(DARK)[2]);
            im.ell(10.0, 29.2, 5.4, 1.6, ramp(DARK)[4]);
            im.ball(10.0, 11.5, 7.6, 7.6, 0x78a0a4);
            im.ell(7.5, 9.0, 3.0, 2.4, rgb(0x9cae7c));
            im.ell(12.5, 14.0, 2.6, 2.8, rgb(0x8aa06c));
            im.set(7, 13, rgb(0x9cae7c));
            for k in 0..14 {
                let a = -1.9 + k as f32 * 0.22;
                im.set((10.0 + a.cos() * 8.8) as i32, (11.5 + a.sin() * 8.8) as i32, rgb(0xb88c48))
            }
        }
        // five stands with a brass label each, and what has been brought for them
        "seedshelf" => {
            im = Img::new(48, 30);
            bx(&mut im, 0, 11, 48, 8, 11, 0x8a5c40);
            im.rect(2, 12, 44, 5, rgb(0x3c6450));
            im.rect(2, 12, 44, 1, rgb(0x2c4c3e));
            for k in 0..5 {
                let x = 3 + k * 9;
                im.rect(x, 22, 6, 3, rgb(0xd0a850));
                im.rect(x + 1, 23, 4, 1, rgb(0x8a6830));
                im.ell(x as f32 + 3.0, 15.0, 3.4, 1.4, rgb(0xe8dcc8));
                if var >> k & 1 == 1 {
                    old_crop(&mut im, k, x + 3, 14)
                }
            }
        }
        "pedestal" => {
            im = Img::new(20, 42);
            bx(&mut im, 2, 22, 16, 5, 13, 0xc4bcac);
            im.rect(1, 38, 18, 3, rgb(0xa89f90));
            im.rect(1, 38, 18, 1, rgb(0xdcd4c4));
            im.rect(6, 31, 8, 3, rgb(0xd0a850));
            match var % 4 {
                0 => {
                    im.ball(10.0, 14.0, 6.0, 6.6, 0xb87050);
                    im.rect(8, 4, 4, 5, rgb(0xb87050));
                    im.rect(7, 3, 6, 2, rgb(0xd89878));
                    im.rect(5, 13, 10, 1, rgb(0x3a2c2c));
                    im.rect(5, 16, 10, 1, rgb(0x3a2c2c));
                    im.rect(8, 20, 4, 3, rgb(0x8a4c38))
                }
                1 => {
                    im.ball(10.0, 9.0, 4.6, 5.4, 0xdcd8cc);
                    im.rect(8, 14, 4, 4, rgb(0xc8c4b8));
                    im.poly(&[(3.0, 23.0), (5.0, 18.0), (15.0, 18.0), (17.0, 23.0)], rgb(0xdcd8cc));
                    im.set(8, 9, rgb(0x8a8478));
                    im.set(12, 9, rgb(0x8a8478));
                    im.rect(6, 4, 8, 2, rgb(0xb8b4a8))
                }
                2 => {
                    for y in 0..18 {
                        for x in 0..18 {
                            let (dx, dy) = (x as f32 - 8.5, y as f32 - 9.0);
                            let d = (dx * dx + dy * dy).sqrt();
                            if d < 8.0 {
                                let a = dy.atan2(dx);
                                let s = (d * 1.25 - a).sin();
                                im.set(
                                    1 + x,
                                    4 + y,
                                    tone(
                                        rgb(0xb89c78),
                                        if s > 0.3 {
                                            0.8
                                        } else if s < -0.5 {
                                            -1.3
                                        } else {
                                            0.0
                                        },
                                    ),
                                )
                            }
                        }
                    }
                }
                _ => {
                    im.poly(&[(10.0, 2.0), (15.0, 13.0), (12.0, 23.0), (6.0, 23.0), (5.0, 12.0)], rgb(0x7ab0a4));
                    im.poly(&[(10.0, 2.0), (10.0, 23.0), (6.0, 23.0), (5.0, 12.0)], rgb(0xb4dcd0));
                    im.poly(&[(15.0, 12.0), (18.0, 17.0), (16.0, 23.0), (12.0, 23.0)], rgb(0x5c9088))
                }
            }
        }
        "fossil" => {
            im = Img::new(66, 50);
            bx(&mut im, 0, 34, 66, 7, 8, 0x8a7a68);
            im.rect(26, 43, 14, 4, rgb(0xd0a850));
            let b = rgb(0xe8dcc0);
            let d = rgb(0xb09c78); // a long-necked thing that swam here once
            let mut p = (4.0f32, 30.0f32);
            for k in 1..26 {
                let t = k as f32 / 25.0;
                let q = (4.0 + t * 54.0, 30.0 - (t * PI).sin() * 14.0 - if t > 0.78 { (t - 0.78) * 112.0 } else { 0.0 });
                im.thick(p.0, p.1, q.0, q.1, 1.2, d);
                im.thick(p.0, p.1 - 0.6, q.0, q.1 - 0.6, 0.8, b);
                if (7..18).contains(&k) {
                    let h = 13.0 * ((k - 6) as f32 / 12.0 * PI).sin();
                    im.line(q.0 as i32, q.1 as i32, q.0 as i32 - 3, (q.1 + h * 0.6) as i32, b);
                    im.line(q.0 as i32 - 3, (q.1 + h * 0.6) as i32, q.0 as i32 - 1, (q.1 + h) as i32, d)
                }
                p = q
            }
            im.ell(60.0, 4.5, 5.0, 3.4, b);
            im.rect(59, 6, 6, 2, d);
            im.set(58, 4, rgb(0x3a2c2c));
            im.set(59, 4, rgb(0x3a2c2c));
            for x in [60, 62, 64] {
                im.set(x, 8, b)
            }
            for x in [22, 42] {
                im.thick(x as f32, 24.0, x as f32 - 3.0, 33.0, 1.0, b);
                im.thick(x as f32 - 3.0, 33.0, x as f32 + 4.0, 35.0, 1.0, b)
            }
            im.rect(31, 18, 1, 17, rgb(0x5a5c60))
        }
        "shipmodel" => {
            im = Img::new(34, 38);
            bx(&mut im, 0, 22, 34, 5, 10, DARK);
            panel(&mut im, 2, 29, 30, 6, DARK, None);
            im.poly(&[(6.0, 17.0), (28.0, 17.0), (25.0, 23.0), (9.0, 23.0)], rgb(0x9a6440));
            im.rect(6, 17, 22, 1, rgb(0xd0a070));
            im.line(17, 1, 17, 17, ramp(DARK)[2]);
            im.poly(&[(18.0, 2.0), (27.0, 13.0), (18.0, 14.0)], rgb(0xf0e8d4));
            im.poly(&[(16.0, 4.0), (16.0, 14.0), (9.0, 14.0)], rgb(0xdccfb4));
            im.rect(15, 0, 4, 2, rgb(0xb84c40));
            im.rect(14, 23, 6, 2, ramp(OAK)[2])
        }
        "lens" => {
            im = Img::new(26, 40);
            bx(&mut im, 2, 28, 22, 4, 7, 0x8a6a48);
            im.ell(13.0, 15.0, 11.5, 14.0, rgb(0x9a7a40));
            for k in 0..5 {
                let r = 1.0 - k as f32 * 0.19;
                im.ell(13.0, 15.0, 10.4 * r, 12.8 * r, rgb([0x8cb0a8u32, 0xb8d4c8, 0x98bcb0, 0xd0e4d4, 0xf4f4dc][k as usize]))
            }
            im.thick(8.0, 21.0, 16.0, 7.0, 0.8, rgb(0xf8fcf4));
            im.rect(11, 0, 4, 2, rgb(0xc8a058))
        }
        "easel" => {
            im = Img::new(26, 38);
            im.line(13, 2, 4, 36, ramp(OAK)[2]);
            im.line(14, 2, 5, 36, ramp(OAK)[3]);
            im.line(13, 2, 22, 36, ramp(OAK)[2]);
            im.line(12, 2, 21, 36, ramp(OAK)[1]);
            im.rect(4, 7, 18, 15, rgb(0xb8a888));
            im.rect(5, 8, 16, 13, rgb(0xf0e8d4));
            match var % 2 {
                0 => {
                    im.rect(6, 9, 14, 6, rgb(0xe8c08c));
                    im.rect(6, 14, 14, 6, rgb(0x6c98a0));
                    im.ell(14.0, 13.0, 2.0, 2.0, rgb(0xf8ecc0));
                    im.line(9, 16, 12, 16, rgb(0xb4d0cc))
                }
                _ => {
                    im.rect(6, 9, 14, 11, rgb(0xb4c89c));
                    im.ell(10.0, 14.0, 3.0, 3.0, rgb(0x5c8a50));
                    im.rect(14, 13, 4, 5, rgb(0xb86850))
                }
            }
            bx(&mut im, 3, 22, 20, 2, 2, OAK)
        }
        // the heron he can't finish
        "carving" => {
            im = Img::new(22, 40);
            drum2(&mut im, 11.0, 34.0, 8.0, 5, 0x8a6040);
            let r = ramp(0xd0a06c);
            im.poly(&[(8.0, 32.0), (6.0, 20.0), (10.0, 14.0), (15.0, 18.0), (15.0, 32.0)], r[2]);
            im.poly(&[(8.0, 32.0), (6.0, 20.0), (9.0, 15.0), (10.0, 32.0)], r[4]);
            im.thick(11.0, 16.0, 13.0, 6.0, 1.4, r[3]);
            im.ell(13.0, 5.0, 2.4, 2.0, r[3]);
            im.line(15, 5, 20, 7, r[1]);
            im.set(13, 5, r[0]);
            for i in 0..10 {
                im.line(3 + (hash(i, 1, 2) % 16) as i32, 36 + i % 3, 5 + (hash(i, 1, 2) % 16) as i32, 35 + i % 3, rgb(0xecd0a0))
            }
        }
        "specimens" => {
            im = Img::new(30, 24);
            post(&mut im, 1, 3, 28, 17, OAK);
            im.rect(3, 5, 24, 13, rgb(0xf0e8d4));
            if var % 2 == 0 {
                for (i, c) in [0xc87848u32, 0x5c8c94, 0xd8b050, 0x8a9c60, 0xa86850, 0x6c7c84].into_iter().enumerate() {
                    let (x, y) = (7.0 + (i % 3) as f32 * 8.0, 8.5 + (i / 3) as f32 * 6.0);
                    for s in [-1.0, 1.0] {
                        im.ell(x + s * 1.9, y - 0.7, 1.8, 1.5, rgb(c));
                        im.ell(x + s * 1.4, y + 1.2, 1.2, 1.0, tone(rgb(c), -0.7))
                    }
                    im.rect(x as i32, y as i32 - 2, 1, 4, rgb(0x3a2c28))
                }
            }
            return Some(edged(im));
        }
        "fossilcrate" => {
            im = Img::new(34, 26);
            bx(&mut im, 0, 7, 34, 8, 10, 0xa88458);
            im.rect(1, 8, 32, 6, rgb(0xd8c088));
            for i in 0..16 {
                let (x, y) = (2 + (hash(i, 1, 6) % 28) as i32, 8 + (hash(i, 2, 6) % 6) as i32);
                im.line(x, y, x + 3, y - 1, rgb(0xb89c5c))
            }
            for (x, y, r) in [(8.0f32, 8.0f32, 4.4f32), (25.0, 9.0, 3.8)] {
                im.ell(x, y, r, r * 0.8, rgb(0xb09878));
                for k in 0..14 {
                    let a = k as f32 * 0.8;
                    let d = r * (1.0 - k as f32 / 15.0);
                    im.set((x + a.cos() * d) as i32, (y + a.sin() * d * 0.8) as i32, rgb(0x6a5440))
                }
            }
            im.thick(14.0, 10.0, 20.0, 7.0, 1.0, rgb(0xf0e8d4));
            im.ell(20.0, 6.5, 1.6, 1.4, rgb(0xf0e8d4));
            im.rect(1, 20, 32, 1, ramp(0xa88458)[0])
        }
        "shipswheel" => {
            im = Img::new(24, 26);
            let r = ramp(OAK);
            for k in 0..8 {
                let a = k as f32 * FRAC_PI_4;
                im.thick(12.0, 12.0, 12.0 + a.cos() * 11.0, 12.0 + a.sin() * 11.0, 0.7, r[2])
            }
            for y in 0..26 {
                for x in 0..24 {
                    let (dx, dy) = (x as f32 + 0.5 - 12.0, y as f32 + 0.5 - 12.0);
                    let d = (dx * dx + dy * dy).sqrt();
                    if (6.0..8.4).contains(&d) {
                        im.set(
                            x,
                            y,
                            if d > 7.6 {
                                r[1]
                            } else if dy < 0.0 {
                                r[4]
                            } else {
                                r[3]
                            },
                        )
                    }
                }
            }
            im.ell(12.0, 12.0, 2.4, 2.4, rgb(0xd0a850))
        }
        // the boat Maren's mother left half built
        "boatribs" => {
            im = Img::new(68, 40);
            let r = ramp(0xc09058);
            for x in [8, 54] {
                im.line(x, 24, x - 4, 38, ramp(DARK)[2]);
                im.line(x + 1, 24, x - 3, 38, ramp(DARK)[3]);
                im.line(x + 4, 24, x + 8, 38, ramp(DARK)[2]);
                im.line(x + 5, 24, x + 9, 38, ramp(DARK)[1])
            }
            for k in 0..8 {
                let x = 10 + k * 6;
                let h = 15 - i32::abs(k - 3);
                im.rect(x, 26 - h, 2, h, r[2]);
                im.rect(x, 26 - h, 1, h, r[4]);
                im.rect(x + 1, 25 - h, 1, h - 6, r[1])
            }
            im.poly(&[(1.0, 9.0), (10.0, 28.0), (56.0, 28.0), (66.0, 7.0), (59.0, 22.0), (10.0, 22.0)], r[2]);
            for (y, a, b) in [(24, 8, 58), (20, 7, 34), (16, 5, 22)] {
                im.rect(a, y, b - a, 3, r[3]);
                im.rect(a, y, b - a, 1, r[4]);
                im.rect(a, y + 3, b - a, 1, r[0])
            }
            im.rect(9, 28, 48, 2, r[1]);
            im.thick(2.0, 8.0, 9.0, 27.0, 1.0, r[2]);
            im.thick(65.0, 6.0, 57.0, 27.0, 1.0, r[2]);
            im.rect(40, 13, 11, 5, rgb(0x8a6040));
            im.rect(41, 11, 3, 4, rgb(0xb8c0c4))
        }
        "scope" => {
            im = Img::new(26, 34);
            for (a, b) in [(13, 3), (13, 13), (13, 23)] {
                im.line(a, 16, b, 33, ramp(DARK)[3]);
                im.line(a + 1, 16, b + 1, 33, ramp(DARK)[1])
            }
            im.thick(5.0, 19.0, 19.0, 7.0, 2.2, rgb(0xb08848));
            im.thick(5.0, 18.0, 18.0, 7.0, 0.8, rgb(0xe8c878));
            im.thick(18.0, 8.0, 23.0, 4.0, 3.0, rgb(0x7a6040));
            im.ell(23.6, 3.6, 2.4, 2.8, rgb(0xa8ccd0));
            im.ell(13.0, 15.0, 2.0, 2.0, rgb(0x6a5030))
        }
        "oldpick" => {
            im = Img::new(24, 26);
            im.line(6, 22, 16, 5, ramp(OAK)[2]);
            im.line(7, 22, 17, 5, ramp(OAK)[3]);
            im.line(8, 5, 14, 3, rgb(0x8a8c90));
            im.thick(8.0, 6.0, 15.0, 4.0, 1.0, rgb(0x8a7c74));
            im.thick(15.0, 4.0, 22.0, 9.0, 1.0, rgb(0x8a7c74));
            im.set(20, 7, rgb(0xb07850));
            im.set(11, 5, rgb(0xb07850));
            im.ell(17.0, 18.0, 3.4, 2.6, rgb(0xb8a050));
            im.rect(14, 19, 7, 2, rgb(0x9a8440));
            im.rect(16, 14, 2, 2, rgb(0xf8f0c0))
        }
        "squeezebox" => {
            im = Img::new(20, 28);
            bx(&mut im, 1, 15, 18, 5, 7, OAK);
            im.rect(1, 5, 5, 11, rgb(0xa84c44));
            im.rect(1, 5, 5, 1, rgb(0xd88878));
            for x in 6..14 {
                im.rect(x, 6, 1, 9, rgb(if x % 2 == 0 { 0xe8dcc4 } else { 0x6a5048 }))
            }
            im.rect(14, 5, 5, 11, rgb(0xa84c44));
            im.rect(14, 5, 5, 1, rgb(0xd88878));
            for y in [7, 9, 11, 13] {
                im.rect(16, y, 2, 1, rgb(0xf4ead4));
                im.set(3, y, rgb(0xd8b060))
            }
        }
        "canvases" => {
            im = Img::new(34, 30);
            for (x, y, w, h, a, b) in [
                (14, 1, 18, 22, 0xd8b088u32, 0x8a6a80u32),
                (6, 5, 17, 20, 0x9cc0c4, 0x7c9464),
                (1, 10, 15, 17, 0xe8c07c, 0x54808c),
            ] {
                im.rect(x, y, w, h, rgb(0xc8a878));
                im.rect(x + 1, y + 1, w - 2, h - 2, rgb(a));
                im.rect(x + 1, y + h / 2, w - 2, h / 2 - 1, rgb(b));
                im.rect(x + w - 1, y, 1, h, rgb(0x8a6a48))
            }
            im.ell(6.0, 16.0, 2.4, 2.4, rgb(0xf8ecc0));
            im.line(3, 21, 9, 21, rgb(0x9cc4c4));
            im.ell(26.0, 26.0, 5.0, 2.6, rgb(0xc08850));
            for (x, c) in [(23, 0xc84c40u32), (26, 0xe8c040), (28, 0x4c7c94)] {
                im.rect(x, 25, 2, 1, rgb(c))
            }
        }
        "clocks" => {
            im = Img::new(32, 27);
            for (i, (x, y, r, c)) in [
                (5.0f32, 8.0f32, 4.4f32, 0xb08848u32),
                (16.0, 6.0, 3.6, 0x8a5c3c),
                (26.0, 9.0, 5.0, 0x6c9088),
                (10.0, 19.0, 3.8, 0xa85c48),
                (20.0, 19.0, 4.4, 0xb08848),
            ]
            .into_iter()
            .enumerate()
            {
                im.ell(x, y, r, r, rgb(c));
                im.ell(x - 0.3, y - 0.3, r - 0.8, r - 0.8, tone(rgb(c), 0.7));
                im.ell(x, y, r - 1.3, r - 1.3, rgb(0xf4ecd8));
                let a = i as f32 * 1.3;
                im.line(x as i32, y as i32, (x + a.sin() * (r - 2.0)) as i32, (y - a.cos() * (r - 2.0)) as i32, rgb(0x3a2828));
                im.set(x as i32 + 1, y as i32, rgb(0x3a2828))
            }
        }
        "blooms" => {
            // a zinc bucket on a crate, with whatever is out this month standing in it
            im = Img::new(22, 36);
            let w = ramp(OAK);
            im.rect(2, 27, 18, 8, w[2]);
            im.rect(2, 27, 18, 1, w[4]);
            im.rect(2, 31, 18, 1, w[0]);
            im.rect(2, 34, 18, 1, w[1]);
            for x in [2, 18] {
                im.rect(x, 27, 2, 8, w[3])
            }
            let z = ramp([0x8c9aa0, 0x7c9484, 0xb08460][var as usize % 3]);
            for y in 0..10 {
                let e = y / 4;
                im.rect(5 + e, 19 + y, 12 - e * 2, 1, z[2]);
                im.rect(5 + e, 19 + y, 2, 1, z[4]);
                im.rect(15 - e, 19 + y, 2, 1, z[1])
            }
            im.rect(4, 18, 14, 1, z[4]);
            im.rect(5, 23, 12, 1, z[1]);
            bunch(&mut im, 11, 18, var as usize, ask.season)
        }
        "oilcans" => {
            im = Img::new(22, 25);
            for (x, y, c) in [(1, 7, 0xb87848u32), (11, 10, 0x6c8c84)] {
                let r = ramp(c);
                im.rect(x, y + 4, 9, 12, r[2]);
                im.rect(x, y + 4, 2, 12, r[4]);
                im.rect(x + 7, y + 4, 2, 12, r[1]);
                im.poly(&[(x as f32, y as f32 + 4.0), (x as f32 + 4.5, y as f32), (x as f32 + 9.0, y as f32 + 4.0)], r[3]);
                im.line(x + 6, y + 1, x + 10, y - 4, r[1]);
                im.rect(x + 2, y + 8, 5, 4, rgb(0xf0e4c8))
            }
        }
        "lute" => {
            im = Img::new(18, 38);
            im.rect(1, 33, 16, 3, ramp(DARK)[2]);
            im.rect(8, 2, 3, 18, ramp(DARK)[2]);
            im.rect(8, 2, 1, 18, ramp(DARK)[4]);
            im.rect(6, 0, 6, 4, ramp(DARK)[1]);
            im.ell(9.0, 25.0, 6.8, 8.4, ramp(OAK)[1]);
            im.ell(8.4, 24.6, 5.8, 7.4, rgb(0xd8a860));
            im.ell(9.0, 23.0, 2.0, 2.0, rgb(0x4a3024));
            im.rect(6, 28, 6, 1, ramp(DARK)[1]);
            for x in [8, 10] {
                im.rect(x, 5, 1, 23, rgb(0xb89468))
            }
            im.rect(9, 5, 1, 14, ramp(DARK)[3]);
        }
        "cookbooks" => {
            im = Img::new(18, 34);
            bx(&mut im, 0, 12, 18, 5, 15, OAK);
            im.rect(2, 19, 14, 11, rgb(0x3e2a24));
            books(&mut im, 3, 30, 12, 21);
            for (k, c) in [0xb86850u32, 0x5c8a58, 0xe4d8c0].into_iter().enumerate() {
                im.rect(2, 12 - k as i32 * 3, 8, 3, rgb(c));
                im.rect(2, 12 - k as i32 * 3, 8, 1, tone(rgb(c), 1.0))
            }
            im.poly(&[(11.0, 14.0), (11.0, 7.0), (17.0, 14.0)], rgb(0xf4f0e8));
            im.rect(12, 5, 3, 3, rgb(0xf4f0e8))
        }
        // Pim's frogs, who are not pets but colleagues
        "frogtank" => {
            im = Img::new(20, 32);
            bx(&mut im, 0, 19, 20, 4, 8, OAK);
            im.rect(1, 4, 18, 17, rgb(0x9cc0bc));
            im.rect(1, 13, 18, 8, rgb(0x6c9c98));
            im.rect(1, 18, 18, 3, rgb(0xb09c70));
            im.ell(13.0, 15.0, 4.0, 1.6, rgb(0x5c8a50));
            im.ell(13.0, 12.6, 2.6, 2.0, rgb(0x7cb054));
            im.set(12, 11, rgb(0x2a2428));
            im.set(14, 11, rgb(0x2a2428));
            im.ell(6.0, 16.6 - (f as f32 % 2.0), 2.0, 1.5, rgb(0x8ab860));
            im.line(3, 18, 3, 9, rgb(0x4c7c48));
            im.rect(1, 3, 18, 1, rgb(0xe8f4f4));
            im.line(16, 5, 16, 11, rgb(0xd8ecec));
            im.line(17, 5, 17, 9, rgb(0xd8ecec))
        }
        _ => return None,
    }
    Some(edged(im))
}

/// What stands in a florist's bucket, `v` choosing between three for each season. `x`, `y` is the middle of the rim.
pub fn bunch(im: &mut Img, x: i32, y: i32, v: usize, season: usize) {
    let (id, a, b) = [
        [("ranunculus", 0xf09c5cu32, 0x8a9a48u32), ("hyacinth", 0xd8708c, 0xf8d4dc), ("cowslip", 0xf0cc44, 0x9cb868)],
        [("rose", 0xc83c4c, 0xf0b8a8), ("oxeye", 0xfbf8f0, 0xe8b430), ("zinnia", 0xe4643c, 0xf4d050)],
        [("rudbeckia", 0xf0b030, 0x4c3428), ("cosmos", 0xe49cb4, 0xecb83c), ("gladiolus", 0xdc6854, 0xfbe4b8)],
        [("pansy", 0xe8b83c, 0x7c3440), ("winter_jasmine", 0xf4d848, 0x7c9448), ("cyclamen", 0xd85878, 0xf8dce4)],
    ][season % 4][v % 3];
    let g = ramp(0x4f8a48);
    let heads = [(-6, -5), (6, -6), (-3, -10), (4, -11), (0, -14), (0, -6)];
    for (i, (dx, dy)) in heads.into_iter().enumerate() {
        im.line(x + dx / 3, y, x + dx, y + dy, g[1 + i % 2]);
        im.ell((x + dx) as f32 * 0.5 + x as f32 * 0.5 + 1.0, y as f32 - 2.5, 2.4, 1.6, g[2 + i % 2])
    }
    for (i, (dx, dy)) in heads.into_iter().enumerate() {
        crate::blooms::head(im, id, (x + dx) as f32, (y + dy) as f32, if i % 2 == 0 { 0.62 } else { 0.54 }, a, b);
    }
}

/// One of the five forgotten crops, small enough for its stand. It sits on `(x, y)`.
fn old_crop(im: &mut Img, k: i32, x: i32, y: i32) {
    let g = ramp(0x5aa840);
    let (fx, fy) = (x as f32, y as f32);
    match k {
        0 => {
            im.thick(fx - 2.0, fy - 1.0, fx + 2.0, fy - 7.0, 1.3, rgb(0x8cae54));
            for q in 0..3 {
                im.rect(x - 2 + q * 2, y - 2 - q * 2, 1, 2, rgb(0xffe890))
            }
            im.rect(x + 2, y - 9, 1, 2, g[1])
        }
        1 => {
            im.ball(fx, fy - 3.0, 3.8, 3.4, 0x6cb4a4);
            for d in [-2, 0, 2] {
                im.line(x + d, y - 5 + d.abs() / 2, x + d, y - 1, rgb(0xe8f4dc))
            }
            im.rect(x, y - 8, 1, 2, g[1])
        }
        2 => {
            im.ball(fx, fy - 3.0, 3.4, 3.4, 0xa85c48);
            im.rect(x - 1, y - 3, 3, 1, rgb(0xf0d8a0));
            for d in [-2, 0, 2] {
                im.line(x, y - 6, x + d, y - 9 - (d == 0) as i32, g[if d == 0 { 3 } else { 2 }])
            }
        }
        3 => {
            im.ball(fx, fy - 4.5, 2.2, 4.4, 0xc8442c);
            for q in 0..3 {
                im.set(x - 1 + q % 2, y - 7 + q * 2, rgb(0xf0a048))
            }
            im.poly(&[(fx - 3.0, fy - 4.0), (fx, fy + 1.0), (fx + 3.0, fy - 4.0), (fx, fy - 1.0)], g[2])
        }
        _ => {
            im.ball(fx, fy - 2.6, 3.2, 3.2, 0xf0b848);
            im.rect(x - 1, y - 4, 2, 2, rgb(0xfff4c8));
            im.rect(x, y - 7, 1, 2, rgb(0x7a5a3a));
            im.rect(x + 1, y - 7, 2, 1, g[3])
        }
    }
}
