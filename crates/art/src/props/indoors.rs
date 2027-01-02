//! Fittings of the inn, the workshops and the church. Ordinary furniture is in `room`.
use super::*;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, frame, lit, style, .. } = ask;
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    let mut im;
    match kind {
        "painting" => {
            im = Img::new(16, 24);
            beam(&mut im, 1, 5, 14, 13, 0xd8a840);
            match var % 4 {
                0 => {
                    im.rect(3, 7, 10, 9, rgb(0x88c8f0));
                    im.rect(3, 12, 10, 4, rgb(0x68b050));
                    im.ball(10.0, 9.0, 1.6, 1.6, 0xffe880)
                }
                1 => {
                    im.rect(3, 7, 10, 9, rgb(0x3a3060));
                    im.ell(8.0, 11.0, 3.0, 3.0, rgb(0xfff0b0));
                    im.rect(6, 10, 5, 3, rgb(0xb0a0e0))
                }
                2 => {
                    im.rect(3, 7, 10, 9, rgb(0xf0d8b0));
                    im.ball(8.0, 12.0, 3.0, 3.4, 0xc05848)
                }
                _ => {
                    im.rect(3, 7, 10, 9, rgb(0x4888b8));
                    im.poly(&[(5.0, 14.0), (8.0, 8.0), (11.0, 14.0)], rgb(0xf8f0e0))
                }
            }
            return Some(im);
        }
        "hearth" | "forge" => {
            im = Img::new(26, 38);
            let c = if kind == "forge" { 0x6a6474 } else { 0xa86a58 };
            for y in 0..36 {
                for x in 0..24 {
                    let r = ramp(c);
                    let k = (x + y / 4 % 2 * 3) % 7;
                    im.set(
                        1 + x,
                        1 + y,
                        if y % 4 == 3 || k == 6 { r[1] } else { r[2 + (hash((x + y / 4 % 2 * 3) / 7, y / 4, 4) % 2) as usize] },
                    )
                }
            }
            im.rect(5, 18, 16, 18, rgb(0x1e1420));
            im.ell_with(13.0, 18.0, 8.0, 5.0, |_, dy, _, _| if dy < 0.0 { rgb(0x1e1420) } else { 0 });
            beam(&mut im, 0, 9, 26, 3, 0x9a6c44);
            let f = o as f32;
            im.blob(&[(13.0 - f, 17.0), (18.0, 26.0), (18.0, 33.0), (13.0, 35.0), (8.0, 33.0), (8.0, 25.0 + f)], rgb(0xf06828));
            im.blob(&[(13.0 + f, 23.0), (16.0, 29.0), (13.0, 34.0), (10.0, 29.0)], rgb(0xffd860));
            im.rect(7, 33, 12, 3, w[0]);
            im.rect(8, 33, 4, 2, w[2]);
            im.rect(14, 33, 4, 2, w[2]);
            if kind == "hearth" {
                for (x, c) in [(3, 0xf0c848), (20, 0x70b0c8)] {
                    im.rect(x, 4, 3, 5, rgb(c))
                }
                im.ball(12.0, 6.0, 2.4, 2.8, 0xf07898)
            }
        }
        "altar" => {
            im = Img::new(48, 52);
            drum(&mut im, 24, 50, 21, 4, 0x8c8680);
            let s = ramp(0xb0a89c);
            im.rect(9, 33, 30, 14, s[1]);
            for x in [9, 34] {
                im.rect(x, 33, 5, 14, s[2]);
                im.rect(x, 33, 1, 14, s[4]);
                im.rect(x + 4, 33, 1, 14, s[0])
            }
            im.rect(20, 36, 8, 8, s[0]);
            im.ell(24.0, 40.0, 3.0, 3.0, rgb(0xe0b858));
            im.rect(6, 28, 36, 5, s[3]);
            im.rect(6, 28, 36, 3, s[4]);
            im.rect(6, 32, 36, 1, s[1]);
            im.rect(16, 28, 16, 9, rgb(0x5c8478));
            im.rect(16, 28, 16, 1, rgb(0x8cb4a0));
            for x in 16..32 {
                im.set(x, 36 + x % 2, rgb(0xe0b858))
            }
            moth(&mut im, 24.0, 15.0, 0.62, lit);
            for (x, h) in [(8, 7), (12, 4), (34, 4), (38, 7)] {
                im.rect(x, 29 - h, 3, h, rgb(0xf4e8cc));
                im.rect(x + 2, 29 - h, 1, h, rgb(0xc8b490));
                im.rect(x + 1, 26 - h + o, 1, 3 - o, rgb(0xffb040));
                im.set(x + 1, 28 - h, rgb(0xfff0b0))
            }
        }
        "table" => {
            let (tw, th) = ((var / 100) as i32 * 16, (var % 100) as i32 * 16);
            im = Img::new(tw, th + 8);
            for x in [1, tw - 4] {
                beam(&mut im, x, th - 4, 3, 11, 0x7a5238)
            }
            beam(&mut im, 0, 2, tw, th - 3, 0xc08850);
            im.rect(0, th - 1, tw, 4, ramp(0x9a6838)[2]);
            im.rect(0, th + 2, tw, 1, w[0]);
            for k in 1..th / 6 {
                im.rect(1, 2 + k * 6, tw - 2, 1, ramp(0xc08850)[1])
            }
            let c = match style {
                "inn" => 0xd85a50u32,
                "manor" => 0x5a6ab0,
                "witch" => 0x8a5aa8,
                _ => 0xf0e4cc,
            };
            im.rect(tw / 2 - 6, 2, 12, th, rgb(c));
            im.rect(tw / 2 - 6, 2, 1, th, tone(rgb(c), 1.5));
            im.rect(tw / 2 + 5, 2, 1, th, tone(rgb(c), -1.0));
            if lit {
                im.rect(1, 3, tw - 2, th - 5, rgb(0x4c7a5c));
                im.rect(1, 3, tw - 2, 1, rgb(0x6a9a78));
                for (x, c) in [(8, 0xf8f0dc), (12, 0xf8f0dc), (17, 0xb84c40)] {
                    im.rect(x, 7, 4, 5, rgb(0x2c4a38));
                    im.rect(x, 6, 4, 5, rgb(c))
                }
                im.set(9, 8, rgb(0xc84c40));
                im.set(13, 8, rgb(0x3a4a5a));
                im.rect(23, 8, 3, 3, rgb(0xf4ead4));
                im.set(24, 9, rgb(0x3a2828));
                for i in 0..3 {
                    im.rect(4, 11 - i * 2, 3, 1, rgb(0xe0b048))
                }
                return Some(im);
            }
            im.ell(tw as f32 / 2.0, th as f32 / 2.0 + 1.0, 4.0, 2.8, rgb(0xf4f4fc));
            im.ball(tw as f32 / 2.0, th as f32 / 2.0 - 0.5, 2.6, 2.2, [0xe04838, 0xf0a038, 0x88c050][var as usize / 7 % 3]);
            im.rect(2, 5, 3, 4, rgb(0xb8d8e8));
        }
        "chair" => {
            im = Img::new(16, 24);
            let (seat, pad) = (0xc89058, rgb(0xd87858));
            match var {
                // from the side: the back behind, the seat towards the table
                1 | 2 => {
                    beam(&mut im, 2, 1, 2, 22, WOOD);
                    beam(&mut im, 2, 3, 3, 3, WOOD);
                    beam(&mut im, 2, 8, 3, 2, WOOD);
                    beam(&mut im, 2, 14, 11, 3, seat);
                    im.rect(4, 13, 8, 2, pad);
                    beam(&mut im, 11, 17, 2, 6, 0x7a5238);
                    if var == 2 {
                        im = im.flip()
                    }
                }
                // a stool, seen from behind
                3 => {
                    im.ell(8.0, 15.0, 5.5, 2.6, ramp(seat)[2]);
                    im.ell(8.0, 14.4, 4.6, 1.9, pad);
                    for x in [3, 11] {
                        beam(&mut im, x, 16, 2, 7, 0x7a5238)
                    }
                    im.rect(5, 19, 6, 1, w[1])
                }
                _ => {
                    beam(&mut im, 3, 4, 10, 4, WOOD);
                    beam(&mut im, 3, 4, 2, 12, WOOD);
                    beam(&mut im, 11, 4, 2, 12, WOOD);
                    im.rect(5, 9, 6, 2, w[1]);
                    beam(&mut im, 2, 14, 12, 4, seat);
                    im.rect(3, 14, 10, 2, pad);
                    beam(&mut im, 2, 18, 2, 5, 0x7a5238);
                    beam(&mut im, 12, 18, 2, 5, 0x7a5238)
                }
            }
        }
        // the great fireplace at the inn: river stone, a ship's beam for a mantel, and room to roast an ox
        "greathearth" => {
            im = Img::new(84, 58);
            for (yy, row) in (0..58).step_by(6).enumerate() {
                let mut x = -((yy as i32 * 5) % 9);
                let mut k = 0;
                while x < 84 {
                    let v = hash(k, yy as i32, 17);
                    let ww = 8 + (v % 6) as i32;
                    let c = ramp([0x9c8878u32, 0x8a7a70, 0xa89480, 0x94786a][(v / 7 % 4) as usize]);
                    for yb in 0..6 {
                        for xb in 0..ww {
                            let (px, py) = (x + xb, row + yb);
                            if px < 3 || px > 80 || (py < 26 && (px < 10 || px > 73)) {
                                continue;
                            }
                            let edge = xb == ww - 1 || yb == 5;
                            let corner = (xb == 0 || xb == ww - 2) && (yb == 0 || yb == 4);
                            im.set(
                                px,
                                py,
                                if edge || corner {
                                    rgb(0x4c3c38)
                                } else if yb == 0 {
                                    c[4]
                                } else if yb == 4 || xb == ww - 2 {
                                    c[2]
                                } else {
                                    c[3]
                                },
                            )
                        }
                    }
                    x += ww;
                    k += 1
                }
            }
            // the opening, arched, and black with years of soot
            im.rect(17, 34, 50, 19, rgb(0x1c1214));
            im.ell_with(42.0, 34.5, 25.0, 8.0, |_, dy, _, _| if dy < 0.0 { rgb(0x1c1214) } else { 0 });
            for i in 0..11 {
                let a = PI + i as f32 * 0.31416;
                let (x, y) = (42.0 + a.cos() * 27.0, 34.5 + a.sin() * 10.0);
                let c = ramp(if i % 2 == 0 { 0xb09c88 } else { 0x9a8474 });
                im.ell(x, y, 3.8, 3.0, rgb(0x4c3c38));
                im.ell(x, y, 3.0, 2.3, c[3]);
                im.ell(x - 0.6, y - 0.7, 1.6, 1.0, c[4])
            }
            im.rect(20, 46, 44, 5, rgb(0x40201a));
            for x in (22..62).step_by(3) {
                im.rect(x, 48, 2, 2, rgb(if x % 2 == 0 { 0xb84c28 } else { 0x7a3420 }))
            }
            for (x, y, l) in [(25, 46, 34), (29, 43, 26)] {
                im.rect(x, y, l, 4, w[0]);
                im.rect(x + 1, y, l - 2, 3, w[2]);
                im.rect(x + 1, y, l - 2, 1, w[3]);
                im.ell(x as f32 + 1.0, y as f32 + 1.7, 2.0, 2.0, w[4])
            }
            // the slab, and a pair of iron dogs
            im.rect(1, 52, 82, 5, rgb(0x4c3c38));
            im.rect(2, 52, 80, 4, rgb(0xa89888));
            im.rect(2, 52, 80, 1, rgb(0xc8b8a4));
            for x in [21, 41, 62] {
                im.rect(x, 53, 1, 3, rgb(0x7a6a60))
            }
            for x in [20, 62] {
                im.rect(x, 41, 2, 11, rgb(0x3a3438));
                im.ell(x as f32 + 1.0, 40.0, 2.0, 2.0, rgb(0xc89c50))
            }
            // the mantel and what has gathered on it
            beam(&mut im, 4, 17, 76, 6, 0x7a5034);
            im.rect(5, 23, 74, 2, rgb(0x3a2824));
            for x in [13, 66] {
                beam(&mut im, x, 23, 5, 5, 0x6a4430)
            }
            im.rect(36, 5, 12, 12, rgb(0x5a3828));
            im.rect(37, 6, 10, 11, rgb(0xb88848));
            im.ell(42.0, 10.5, 4.0, 4.0, rgb(0xf4ecd8));
            im.line(42, 10, 42, 7, rgb(0x3a2828));
            im.line(42, 10, 44, 11, rgb(0x3a2828));
            for x in [12, 68] {
                im.rect(x, 9, 4, 8, rgb(0xf0e4c8));
                im.rect(x, 9, 1, 8, rgb(0xfff8e4));
                im.rect(x - 1, 15, 6, 2, rgb(0xb88848));
                im.rect(x + 1, 7, 2, 2, rgb(0xf8c050))
            }
            im.ell(24.0, 13.0, 3.0, 3.6, rgb(0x5c8078));
            im.rect(23, 8, 2, 3, rgb(0x5c8078));
            for (x, y) in [(21, 6), (24, 4), (27, 6)] {
                im.rect(x, y, 3, 3, rgb(0xd88858))
            }
            im.rect(54, 11, 8, 5, rgb(0x7a5034));
            im.line(58, 4, 58, 11, w[1]);
            im.poly(&[(59.0, 4.0), (64.0, 10.0), (59.0, 10.0)], rgb(0xf0e4c8));
            im.poly(&[(57.0, 5.0), (57.0, 10.0), (53.0, 10.0)], rgb(0xe0d0b0))
        }
        "armchair" => {
            im = Img::new(20, 27);
            let c = ramp(0x9a5048);
            im.rect(1, 2, 5, 22, c[2]);
            im.ell(3.5, 3.0, 3.0, 2.4, c[3]);
            im.rect(1, 3, 1, 20, c[3]);
            im.rect(5, 14, 13, 7, c[2]);
            im.rect(5, 13, 12, 3, c[3]);
            im.rect(5, 13, 12, 1, c[4]);
            im.rect(5, 20, 13, 3, c[1]);
            for x in [2, 15] {
                im.rect(x, 23, 2, 3, rgb(0x5a3828))
            }
            if var == 2 {
                im = im.flip()
            }
        }
        "bottles" => {
            im = Img::new(28, 24);
            for y in [11, 21] {
                im.rect(0, y, 28, 2, w[3]);
                im.rect(0, y + 2, 28, 1, w[0]);
                for i in 0..6 {
                    let v = hash(i, y + var as i32, 9);
                    let c = [0x4c8060u32, 0xb87838, 0x9a4444, 0xd8c890, 0x5c7c90, 0xc89840][(v % 6) as usize];
                    let (x, h) = (2 + i * 4 + (v / 7 % 2) as i32, 5 + (v / 5 % 3) as i32);
                    im.rect(x, y - h, 3, h, rgb(c));
                    im.rect(x, y - h, 1, h, tone(rgb(c), 1.4));
                    im.rect(x + 1, y - h - 2, 1, 2, tone(rgb(c), 0.4));
                    im.rect(x, y - h / 2 - 1, 3, 2, rgb(0xf0e4c4))
                }
            }
        }
        "dartboard" => {
            im = Img::new(16, 22);
            im.ell(8.0, 11.0, 7.0, 7.0, rgb(0x3a2c2c));
            im.ell(8.0, 11.0, 5.8, 5.8, rgb(0xe8dcc0));
            im.ell(8.0, 11.0, 4.2, 4.2, rgb(0x4c7a5c));
            im.ell(8.0, 11.0, 2.8, 2.8, rgb(0xe8dcc0));
            im.ell(8.0, 11.0, 1.4, 1.4, rgb(0xc84c40));
            im.line(9, 10, 12, 7, rgb(0xd8dce0));
            im.rect(12, 5, 2, 2, rgb(0xc84c40));
            im.line(6, 13, 4, 16, rgb(0xd8dce0));
            im.rect(3, 16, 2, 2, rgb(0x5c7c90))
        }
        "bigfish" => {
            im = Img::new(30, 20);
            im.rect(1, 4, 28, 13, w[1]);
            im.rect(2, 5, 26, 11, w[3]);
            im.rect(2, 5, 26, 1, w[4]);
            im.ell(13.0, 10.5, 8.5, 4.0, rgb(0x5c8890));
            im.ell(13.0, 12.0, 7.5, 2.2, rgb(0xc8d4c8));
            im.poly(&[(20.0, 10.0), (26.0, 6.0), (26.0, 15.0)], rgb(0x4c7078));
            im.poly(&[(11.0, 7.0), (16.0, 7.0), (15.0, 4.0)], rgb(0x4c7078));
            im.rect(7, 9, 2, 2, rgb(0xf4ecd4));
            im.set(7, 9, rgb(0x2a2028));
            im.line(5, 12, 8, 12, rgb(0x3a4a50))
        }
        // two barrels on a cradle, taps to the room
        "kegs" => {
            im = Img::new(34, 36);
            let k = ramp(0xa8703c);
            for (x, y) in [(9.0f32, 24.0f32), (25.0, 24.0), (17.0, 10.0)] {
                im.ell(x, y, 8.0, 8.0, k[1]);
                im.ell(x, y, 7.0, 7.0, k[3]);
                for i in -2..3 {
                    im.rect(x as i32 + i * 3, y as i32 - 6 + i.abs() * 2, 1, 12 - i.abs() * 4, k[2])
                }
                for i in 0..44 {
                    let a = i as f32 * 0.1428;
                    im.set((x + a.cos() * 7.4) as i32, (y + a.sin() * 7.4) as i32, rgb(0x8a94a0))
                }
                im.rect(x as i32 - 1, y as i32 + 2, 2, 4, rgb(0xe0b048));
                im.rect(x as i32 - 2, y as i32 + 1, 4, 1, rgb(0xf0d078))
            }
            beam(&mut im, 0, 31, 34, 4, 0x7a5238)
        }
        // an old ship's timber holding the ceiling up, with a lantern on it
        "innpost" => {
            im = Img::new(16, 58);
            beam(&mut im, 5, 0, 6, 56, 0x7a5034);
            beam(&mut im, 3, 51, 10, 6, 0x6a4430);
            beam(&mut im, 2, 1, 12, 4, 0x8a5c3c);
            im.rect(6, 22, 4, 1, rgb(0x4a3028));
            im.rect(6, 40, 4, 1, rgb(0x4a3028));
            im.rect(5, 12, 6, 9, rgb(0x3a3034));
            im.rect(6, 13, 4, 7, rgb(0xf8c860));
            im.rect(7, 14, 2, 5, rgb(0xfff4c8));
            im.rect(6, 10, 4, 2, rgb(0x5a5058))
        }
        "coats" => {
            im = Img::new(18, 40);
            beam(&mut im, 8, 2, 2, 35, WOOD);
            im.rect(4, 36, 10, 2, w[1]);
            im.rect(3, 5, 12, 1, w[2]);
            for (x, c, h) in [(1, 0x5c7c70u32, 17), (11, 0xa05448, 20), (6, 0x5a5468, 15)] {
                let k = ramp(c);
                im.rect(x, 7, 6, h, k[2]);
                im.rect(x, 7, 1, h, k[3]);
                im.rect(x + 5, 7, 1, h, k[1]);
                im.rect(x + 1, 6, 4, 2, k[3])
            }
            im.ell(4.0, 4.0, 4.0, 1.4, rgb(0xd8b868));
            im.ell(4.0, 2.8, 2.2, 1.8, rgb(0xe8c878))
        }
        // Ballast, asleep; he breathes
        "inncat" => {
            im = Img::new(16, 12);
            let k = ramp(0xd89048);
            let up = o;
            im.ell(8.0, 8.0, 6.5, 3.6 + up as f32 * 0.4, k[2]);
            im.ell(8.0, 7.0, 5.0, 2.3 + up as f32 * 0.4, k[3]);
            for x in [6, 9, 12] {
                im.rect(x, 5 - up, 1, 3, k[1])
            }
            im.ell(4.0, 8.0, 3.0, 2.6, k[3]);
            im.set(2, 5, k[2]);
            im.set(5, 5, k[2]);
            im.rect(3, 8, 1, 1, rgb(0x4a3028));
            im.rect(5, 8, 1, 1, rgb(0x4a3028));
            im.ell(9.0, 10.6, 5.0, 1.3, k[1]);
            im.rect(4, 10, 3, 1, rgb(0xf4e4c8))
        }
        "roundbell" => {
            im = Img::new(16, 34);
            beam(&mut im, 7, 8, 2, 23, WOOD);
            beam(&mut im, 3, 30, 10, 3, 0x7a5238);
            beam(&mut im, 4, 6, 9, 2, WOOD);
            let y = ramp(0xe0b048);
            im.ell(11.0, 12.0, 3.4, 3.6, y[2]);
            im.rect(7, 13, 8, 2, y[1]);
            im.rect(9, 9, 2, 4, y[4]);
            im.rect(10, 15, 2, 2, rgb(0x6a4a2c))
        }
        // a long side table; `lit` when it is laden
        "buffet" => {
            im = Img::new(64, 34);
            for x in [2, 58] {
                beam(&mut im, x, 20, 4, 13, 0x7a5238)
            }
            beam(&mut im, 0, 14, 64, 8, 0xc08850);
            im.rect(0, 22, 64, 1, w[0]);
            if lit {
                im.rect(1, 13, 62, 7, rgb(0xf4ead4));
                for x in (1..63).step_by(4) {
                    im.rect(x, 20, 3, 2, rgb(0xf4ead4));
                    im.rect(x, 20, 3, 1, rgb(0xc85848))
                }
                // a pie, a ham, a tower of buns, a bowl of punch
                im.ell(8.0, 13.5, 6.5, 2.6, rgb(0xe8e0d0));
                im.ell(8.0, 12.0, 5.5, 2.8, rgb(0xd89848));
                im.line(5, 11, 11, 13, rgb(0xf0c078));
                im.line(11, 11, 5, 13, rgb(0xf0c078));
                im.ell(23.0, 13.5, 7.5, 2.6, rgb(0xe8e0d0));
                im.ell(22.0, 10.5, 5.5, 3.6, rgb(0xc86858));
                im.ell(21.0, 9.5, 3.0, 1.6, rgb(0xe8a088));
                im.rect(27, 9, 4, 2, rgb(0xf4ead4));
                for (x, y) in [(35, 13), (40, 13), (45, 13), (37, 9), (42, 9), (40, 5)] {
                    im.ell(x as f32, y as f32, 2.9, 2.3, rgb(0xc08040));
                    im.ell(x as f32 - 0.5, y as f32 - 0.7, 1.7, 1.0, rgb(0xe8b468))
                }
                im.ell(56.0, 11.5, 5.6, 4.6, rgb(0xa8c4c8));
                im.ell(56.0, 8.6, 5.2, 1.9, rgb(0xc85060));
                im.rect(54, 8, 2, 1, rgb(0xf0c050));
                im.rect(58, 5, 1, 4, w[3])
            } else {
                for i in 0..3 {
                    im.ell(12.0, 14.0 - i as f32 * 2.0, 5.0, 1.8, rgb(0xb8a890));
                    im.ell(12.0, 13.4 - i as f32 * 2.0, 4.6, 1.5, rgb(0xf4ece0))
                }
            }
        }
        "lamp" => {
            im = Img::new(16, 34);
            im.rect(7, 12, 2, 18, rgb(0xb88840));
            im.ell(8.0, 31.0, 4.6, 1.9, rgb(0x94682c));
            im.ell(8.0, 30.2, 4.6, 1.7, rgb(0xc89848));
            im.ell(7.4, 29.8, 2.6, 0.9, rgb(0xf0c868));
            im.rect(7, 24, 2, 6, rgb(0xb88840));
            im.poly(&[(4.0, 2.0), (12.0, 2.0), (15.0, 12.0), (1.0, 12.0)], rgb(0xffe8a8));
            im.rect(1, 11, 14, 1, rgb(0xe0a850));
            im.rect(5, 4, 2, 6, rgb(0xffffff))
        }
        "anvil" => {
            im = Img::new(28, 26);
            drum(&mut im, 14, 25, 7, 8, 0x8a5c3c);
            im.ell(14.0, 17.0, 6.0, 2.2, rgb(0xc89860));
            let i = ramp(0x666474);
            im.poly(&[(8.0, 18.0), (11.0, 14.0), (18.0, 14.0), (20.0, 18.0)], i[1]);
            im.rect(11, 12, 7, 4, i[0]);
            im.rect(11, 12, 2, 4, i[1]);
            im.poly(&[(9.0, 5.0), (0.0, 7.0), (5.0, 11.0), (9.0, 13.0)], i[2]);
            im.rect(9, 5, 16, 8, i[2]);
            im.rect(9, 5, 16, 3, i[4]);
            im.line(1, 7, 9, 5, i[4]);
            im.line(2, 7, 9, 6, i[3]);
            im.rect(9, 8, 16, 1, i[3]);
            im.rect(9, 12, 16, 1, i[0]);
            im.rect(24, 6, 1, 7, i[1]);
            im.rect(22, 6, 1, 1, i[0]);
            im.rect(11, 5, 8, 2, rgb(0xf07828));
            im.rect(12, 5, 5, 1, rgb(0xffe080));
            im.thick(19.0, 6.0, 27.0, 3.0, 0.7, i[1])
        }
        "loomprop" => return Some(machine("loom", 0, false)),
        "case" => {
            im = Img::new(16, 26);
            beam(&mut im, 0, 12, 16, 13, 0x8a5c50);
            im.rect(1, 3, 14, 9, rgb(0x88b8c8));
            im.rect(2, 4, 12, 7, rgb(0xc8e8f0));
            im.rect(2, 10, 12, 2, rgb(0x7a3a4a));
            if var > 0 {
                im.ball(8.0, 8.0, 3.0, 2.6, [0xf0c848, 0xc87850, 0xb0a8d0, 0x68c8a0, 0xe8dcc8][var as usize % 5])
            }
            im.line(3, 9, 7, 4, rgb(0xffffff));
            im.rect(5, 16, 6, 3, rgb(0xf0d890))
        }
        // out of the cellar: stone, with daylight at the top
        "cellarsteps" => {
            im = Img::new(32, 42);
            im.rect(0, 0, 32, 42, rgb(0x3a3436));
            for k in 0..8 {
                let l = k as f32 * 0.28 - 0.9;
                let (y, i) = (38 - k * 5, k / 3);
                im.rect(3 + i, y - 2, 26 - i * 2, 3, tone(rgb(0xa8a094), l + 0.5));
                im.rect(3 + i, y + 1, 26 - i * 2, 2, tone(rgb(0x787068), l - 0.2))
            }
            im.rect(5, 0, 22, 2, rgb(0xfff0c8));
            for x in [0, 29] {
                im.rect(x, 0, 3, 42, rgb(0x8a5c3c));
                im.rect(x, 0, 1, 42, rgb(0xb07c50));
                im.rect(x + 2, 0, 1, 42, rgb(0x5c3a28))
            }
            return Some(im);
        }
        "stairs" => {
            im = Img::new(16, 30);
            im.rect(0, 0, 16, 30, w[0]);
            for k in 0..7 {
                let l = -(k as f32) * 0.28;
                im.rect(1, 26 - k * 4, 14, 2, tone(rgb(0xd8a468), l + 0.8));
                im.rect(1, 27 - k * 4, 14, 1, tone(rgb(0xd8a468), l));
                im.rect(1, 28 - k * 4, 14, 2, tone(rgb(0x8a5a38), l - 0.6));
                im.rect(5, 26 - k * 4, 6, 4, tone(rgb(0xa84c44), l + 0.4));
                im.rect(5, 28 - k * 4, 6, 2, tone(rgb(0xa84c44), l - 1.0))
            }
            for x in [0, 14] {
                im.rect(x, 0, 2, 30, w[3]);
                im.rect(x + 1, 0, 1, 30, w[1])
            }
            return Some(im);
        }
        _ => return None,
    }
    Some(finish(im, false))
}
