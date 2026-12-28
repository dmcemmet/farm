//! Furniture anybody might own.
use super::*;
use crate::coffer::Coffer;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, f, lit, style, .. } = ask;
    let mut im;
    match kind {
        // one let into an inside wall has its chimney in the thickness of it
        "hearth" => {
            let h = hearth(style, 2, f);
            return Some(if var == 1 {
                let mut im = h.crop(0, 13, h.w, h.h - 13);
                for (x, c) in [(5, 0x6c9088u32), (32, 0xf0e4c8)] {
                    im.rect(x, 0, 3, 2, rgb(c))
                }
                im
            } else {
                h
            });
        }
        "bed" | "cot" => return Some(bed(false, var, if kind == "cot" { "clinic" } else { style })),
        "bigbed" => return Some(bed(true, var, style)),
        "table" if !(lit && style == "inn") => {
            return Some(table((var / 100 % 100) as i32 * 16, (var % 100) as i32 * 16, style, var / 10000))
        }
        "plant" => return Some(plant(var, style)),
        "shelf" | "goods" | "bookcase" | "library" | "breadrack" | "cabinet" => {
            let ww = match kind {
                "library" | "breadrack" | "goods" => 34,
                _ => 18,
            };
            im = Img::new(ww, 38);
            let c = match style {
                "clinic" => 0xc8d0cc,
                "shop" => OAK,
                "manor" | "museum" => DARK,
                "witch" => 0x6a5040,
                _ => 0x96683f,
            };
            let r = ramp(c);
            bx(&mut im, 0, 1, ww, 4, 32, c);
            im.rect(2, 7, ww - 4, 28, rgb(0x3e2a24));
            im.rect(2, 7, ww - 4, 1, rgb(0x2a1c1a));
            im.rect(2, 7, 1, 28, rgb(0x2a1c1a));
            if ww > 20 {
                im.rect(ww / 2 - 1, 7, 2, 28, r[2]);
                im.rect(ww / 2 - 1, 7, 1, 28, r[3])
            }
            for k in 0..3 {
                let y = 15 + k * 9;
                for s in 0..if ww > 20 { 2 } else { 1 } {
                    let x = 3 + s * 16;
                    let w = if ww > 20 { 12 } else { 12 };
                    let q = var as i32 * 3 + k * 5 + s * 7;
                    match kind {
                        "bookcase" | "library" => books(&mut im, x, y, w, q),
                        "breadrack" => stock(&mut im, x, y, w, "bread", q),
                        "cabinet" => stock(&mut im, x, y, w, "clinic", q),
                        _ => stock(&mut im, x, y, w, style, q),
                    }
                }
                im.rect(2, y, ww - 4, 1, r[4]);
                im.rect(2, y + 1, ww - 4, 1, r[1])
            }
            // something on top
            match hash(var as i32, 4, 8) % 4 {
                0 => {
                    im.rect(4, 0, 7, 3, rgb(0xa86850));
                    im.rect(4, 0, 7, 1, rgb(0xd89878))
                }
                1 => im.rect(5, 0, 6, 3, rgb(0xc8b088)),
                _ => {}
            }
            if kind == "cabinet" {
                im.rect(ww / 2, 7, 1, 28, r[3]);
                for y in 8..34 {
                    if y % 9 != 6 {
                        for x in [3 + y % 5, 11 + y % 5] {
                            let q = im.get(x, y);
                            im.set(x, y, mix(q, rgb(0xe8f4f4), 0.4))
                        }
                    }
                }
            }
        }
        "dresser" => {
            im = Img::new(34, 35);
            let c = if style == "manor" { DARK } else { OAK };
            bx(&mut im, 0, 15, 34, 6, 13, c);
            for k in 0..2 {
                panel(&mut im, 2 + k * 15, 23, 15, 4, c, Some((7, 1)));
                panel(&mut im, 2 + k * 15, 27, 15, 6, c, Some((if k == 0 { 12 } else { 2 }, 2)))
            }
            im.rect(2, 1, 30, 15, ramp(c)[1]);
            im.rect(3, 3, 28, 12, tone(rgb(c), -1.6));
            bx(&mut im, 0, 0, 34, 2, 1, c);
            for i in 0..4 {
                let x = 5 + i * 7;
                let q = [0xe8e0d0u32, 0x9cb8b8, 0xe8e0d0, 0xc89070][i as usize % 4];
                im.ell(x as f32 + 1.5, 8.5, 3.0, 3.0, rgb(q));
                im.ell(x as f32 + 1.5, 8.5, 1.6, 1.6, tone(rgb(q), -0.8));
                im.set(x, 7, rgb(0xffffff))
            }
            im.rect(3, 12, 28, 1, ramp(c)[4]);
            for x in [1, 31] {
                im.rect(x, 2, 2, 13, ramp(c)[2])
            }
            pot(&mut im, 4, 20, 0x6c9088);
            im.rect(16, 16, 8, 3, rgb(0xc08848));
            im.rect(16, 16, 8, 1, rgb(0xe0b070));
            im.ell(29.0, 18.0, 2.0, 2.0, rgb(0xc85040))
        }
        "drawers" => {
            im = Img::new(20, 30);
            let c = if style == "manor" { DARK } else { OAK };
            bx(&mut im, 0, 8, 20, 6, 15, c);
            for k in 0..2 {
                panel(&mut im, 2, 16 + k * 6, 16, 5, c, Some((4, 2)));
                im.set(13, 18 + k * 6, rgb(0xecc870))
            }
            match var % 3 {
                0 => {
                    im.rect(3, 4, 6, 8, rgb(0xb08c4c));
                    im.rect(4, 5, 4, 5, rgb(0xd8c8b0));
                    im.rect(12, 9, 5, 3, rgb(0xa86850))
                }
                1 => {
                    pot(&mut im, 3, 12, 0xc8b490);
                    leafy(&mut im, 6.0, 4.0, 4.5, 3.5, 0x6c9450, 5);
                    im.rect(13, 8, 4, 4, rgb(0x5c808c));
                    im.rect(13, 8, 4, 1, rgb(0x8cb0b8))
                }
                _ => {
                    im.rect(4, 9, 9, 2, rgb(0x5c808c));
                    im.rect(4, 7, 8, 2, rgb(0xb86850));
                    im.rect(15, 6, 2, 6, rgb(0xf0e4c8));
                    im.set(15, 5, rgb(0xf8c050))
                }
            }
        }
        "radio" => {
            // a round-shouldered set on a low table: cloth over the speaker, a lit dial, two knobs
            im = Img::new(18, 34);
            for x in [2, 14] {
                im.rect(x, 22, 2, 11, ramp(DARK)[2])
            }
            bx(&mut im, 0, 17, 18, 5, 4, OAK);
            let w = ramp(0x8c5434);
            im.ell(9.0, 7.0, 7.4, 6.4, w[2]);
            im.rect(2, 7, 15, 13, w[2]);
            im.ell(9.0, 5.8, 6.2, 4.4, w[3]);
            im.rect(2, 7, 1, 12, w[4]);
            im.rect(15, 7, 2, 13, w[1]);
            im.ell(9.0, 7.6, 5.0, 4.0, rgb(0x5a3c28));
            im.ell(9.0, 7.8, 4.4, 3.4, rgb(0xc8a868));
            for x in [6, 9, 12] {
                im.rect(x, 5, 1, 6, rgb(0x94703c))
            }
            im.rect(4, 13, 10, 3, rgb(0x5a3c28));
            im.rect(5, 13, 8, 2, rgb(0xf8dc94));
            im.rect(10, 13, 1, 2, rgb(0xc03c2c));
            for x in [5, 12] {
                im.rect(x, 17, 2, 2, rgb(0xe8d0a0));
                im.set(x + 1, 18, rgb(0xa07848))
            }
        }
        "postcards" => {
            // a turning rack of cards
            im = Img::new(16, 38);
            im.rect(7, 4, 2, 31, rgb(0x6a5a50));
            im.ell(8.0, 35.0, 5.0, 1.8, rgb(0x54463e));
            im.ell(8.0, 34.2, 4.0, 1.2, rgb(0x8a7868));
            for j in 0..3 {
                let y = 5 + j * 9;
                for i in 0..2 {
                    let x = 1 + i * 8;
                    im.rect(x, y, 6, 7, rgb(0xfaf2e0));
                    im.rect(
                        x + 1,
                        y + 1,
                        4,
                        4,
                        rgb([0x8cb878u32, 0xe0a850, 0x78a8b8, 0xc86858, 0xb8a878, 0x9cc0a8][(i + j * 2) as usize]),
                    );
                    im.set(x + 2, y + 2, rgb(0xfff4c8));
                    im.rect(x, y + 6, 6, 1, rgb(0xb8a488))
                }
            }
            im.ell(8.0, 3.6, 2.0, 1.4, rgb(0xd0a858))
        }
        "scales" => {
            im = Img::new(18, 30);
            bx(&mut im, 1, 16, 16, 5, 8, DARK);
            im.rect(4, 14, 10, 3, rgb(0x8c5434));
            im.rect(8, 8, 2, 6, rgb(0xb88c48));
            im.ell(9.0, 7.0, 6.4, 1.8, rgb(0xd0a858));
            im.ell(9.0, 6.4, 5.0, 1.0, rgb(0xecd08c));
            im.rect(6, 3, 6, 3, rgb(0xf4ecd8));
            im.rect(6, 5, 6, 1, rgb(0xcbbd9c))
        }
        "parcels" => {
            im = Img::new(18, 28);
            for (x, y, w, h, c) in [(1, 12, 15, 7, 0xb88c58u32), (3, 3, 11, 6, 0xc8a070)] {
                bx(&mut im, x, y, w, 4, h, c);
                im.rect(x + w / 2, y, 1, h + 4, rgb(0xa04838));
                im.rect(x, y + 4 + h / 2, w, 1, rgb(0xa04838));
                im.rect(x + w / 2 - 1, y + 1, 3, 2, rgb(0xc86050))
            }
        }
        "nightstand" => {
            im = Img::new(16, 36);
            bx(&mut im, 1, 18, 14, 5, 12, if style == "manor" { DARK } else { OAK });
            panel(&mut im, 3, 25, 10, 5, OAK, Some((5, 2)));
            im.rect(7, 13, 2, 8, rgb(0xb08848));
            im.ell(8.0, 20.5, 3.0, 1.2, rgb(0x94682c));
            im.poly(&[(5.0, 3.0), (11.0, 3.0), (14.0, 13.0), (2.0, 13.0)], rgb(0xf8e4b0));
            im.rect(5, 4, 3, 8, rgb(0xfffaf0));
            im.rect(2, 12, 12, 1, rgb(0xc89858))
        }
        "wardrobe" => {
            im = Img::new(26, 44);
            let c = match var % 3 {
                0 => 0x96683f,
                1 => DARK,
                _ => 0xb08858,
            };
            bx(&mut im, 0, 1, 26, 5, 36, c);
            im.rect(0, 40, 26, 3, ramp(c)[1]);
            for k in 0..2 {
                panel(&mut im, 2 + k * 11, 9, 11, 21, c, Some((if k == 0 { 9 } else { 1 }, 12)))
            }
            panel(&mut im, 2, 31, 22, 8, c, Some((6, 3)));
            im.set(17, 34, rgb(0xecc870));
            for y in 13..26 {
                im.set(18 + (26 - y) / 5, y, tone(rgb(c), 1.4))
            }
            im.rect(5, 0, 11, 3, rgb(0xa87850));
            im.rect(5, 0, 11, 1, rgb(0xd0a878));
            im.rect(10, 0, 1, 3, rgb(0x5a3c2c))
        }
        "gclock" => {
            im = Img::new(16, 46);
            bx(&mut im, 1, 1, 14, 3, 13, DARK);
            im.ell(8.0, 10.0, 4.6, 4.6, rgb(0xb88c48));
            im.ell(8.0, 10.0, 3.8, 3.8, rgb(0xf4ecd8));
            im.line(8, 10, 8, 7, rgb(0x3a2828));
            im.line(8, 10, 10, 11, rgb(0x3a2828));
            post(&mut im, 3, 17, 10, 21, DARK);
            im.rect(5, 19, 6, 17, rgb(0x32221c));
            let s = [0, 1, 0, -1][f as usize % 4];
            im.line(8, 19, 8 + s, 30, rgb(0xd8b060));
            im.ell(8.0 + s as f32, 31.0, 2.0, 2.0, rgb(0xe8c468));
            bx(&mut im, 1, 37, 14, 2, 6, DARK)
        }
        "sofa" => {
            im = Img::new(36, 30);
            let c = ramp(cloth(style));
            im.rect(3, 2, 30, 14, c[2]);
            im.rect(3, 1, 30, 3, c[4]);
            im.rect(3, 4, 30, 1, c[3]);
            im.rect(18, 4, 1, 12, c[1]);
            im.rect(4, 14, 28, 7, c[3]);
            im.rect(4, 14, 28, 2, c[4]);
            im.rect(4, 20, 28, 5, c[2]);
            im.rect(4, 20, 28, 1, c[1]);
            im.rect(18, 14, 1, 7, c[1]);
            for x in [0, 30] {
                im.rect(x, 9, 6, 16, c[2]);
                im.rect(x, 8, 6, 4, c[4]);
                im.rect(x, 12, 6, 1, c[1]);
                im.rect(x + 5, 12, 1, 13, c[1])
            }
            for x in [2, 31] {
                im.rect(x, 25, 3, 4, ramp(DARK)[1])
            }
            im.rect(7, 8, 8, 7, rgb(0xe8d4a4));
            im.rect(7, 14, 8, 1, rgb(0xb09868));
            im.rect(9, 10, 4, 3, c[2])
        }
        "armchair" if style != "inn" => {
            im = Img::new(24, 29);
            let c = ramp(if var >= 3 { 0x7c8c64 } else { cloth(style) });
            match var {
                1 | 2 => {
                    im.rect(1, 2, 6, 22, c[2]);
                    im.rect(1, 1, 6, 3, c[4]);
                    im.rect(1, 4, 1, 20, c[3]);
                    im.rect(6, 13, 15, 6, c[3]);
                    im.rect(6, 13, 15, 1, c[4]);
                    im.rect(6, 19, 15, 6, c[2]);
                    im.rect(8, 9, 13, 4, c[3]);
                    im.rect(8, 9, 13, 1, c[4]);
                    im.rect(6, 19, 15, 1, c[1]);
                    for x in [2, 17] {
                        im.rect(x, 25, 3, 3, ramp(DARK)[1])
                    }
                    if var == 2 {
                        im = im.flip()
                    }
                }
                _ => {
                    im.rect(3, 2, 18, 13, c[2]);
                    im.rect(3, 1, 18, 3, c[4]);
                    im.rect(5, 13, 14, 6, c[3]);
                    im.rect(5, 13, 14, 1, c[4]);
                    im.rect(5, 19, 14, 6, c[2]);
                    im.rect(5, 19, 14, 1, c[1]);
                    for x in [0, 18] {
                        im.rect(x, 9, 6, 16, c[2]);
                        im.rect(x, 8, 6, 4, c[4]);
                        im.rect(x + 5, 12, 1, 13, c[1]);
                        im.rect(x + 1, 25, 3, 3, ramp(DARK)[1])
                    }
                }
            }
        }
        "sidetable" => {
            im = Img::new(18, 28);
            im.rect(8, 14, 2, 11, ramp(DARK)[2]);
            im.ell(9.0, 25.0, 4.5, 1.6, ramp(DARK)[1]);
            im.ell(9.0, 14.0, 7.5, 3.8, ramp(OAK)[1]);
            im.ell(9.0, 12.5, 7.5, 3.6, ramp(OAK)[3]);
            im.ell(9.0, 12.2, 6.0, 2.6, rgb(0xf0e4cc));
            match var % 3 {
                0 => {
                    im.ell(7.0, 10.5, 3.0, 2.6, rgb(0x6c9088));
                    im.rect(10, 9, 2, 1, rgb(0x6c9088));
                    im.ell(6.4, 9.6, 1.6, 1.1, rgb(0x9cbcb4));
                    im.rect(12, 11, 3, 2, rgb(0xf8f4ec))
                }
                1 => {
                    pot(&mut im, 6, 13, 0xc8b490);
                    for (x, y, c) in [(6, 4, 0xd88868u32), (9, 2, 0xe8c868), (12, 4, 0xe8dcc8)] {
                        im.line(9, 7, x, y, rgb(0x5c8a50));
                        im.ell(x as f32, y as f32, 1.7, 1.5, rgb(c))
                    }
                }
                _ => {
                    im.rect(5, 9, 7, 3, rgb(0xa85c4c));
                    im.rect(5, 9, 7, 1, rgb(0xe8dcc4));
                    im.rect(6, 7, 6, 2, rgb(0x54788c))
                }
            }
        }
        "chestbox" | "toybox" => {
            im = Img::new(22, 26);
            let c = if kind == "toybox" { 0x8aa078 } else { 0x96683f };
            if kind == "toybox" {
                im.ball(7.0, 7.0, 3.4, 3.4, 0xb8885c);
                im.ell(4.6, 4.2, 1.4, 1.4, rgb(0xb8885c));
                im.ell(9.4, 4.2, 1.4, 1.4, rgb(0xb8885c));
                im.set(6, 7, rgb(0x3a2828));
                im.set(8, 7, rgb(0x3a2828));
                im.ball(15.0, 8.0, 3.0, 3.0, 0xc86848);
                im.rect(12, 8, 6, 1, rgb(0xf0e4c8))
            }
            let lock = (kind == "chestbox").then_some(0xd0a850);
            // the toys sit on a flatter lid
            let lid = if lock.is_some() { 10 } else { 7 };
            let q = Coffer { w: 22, lid, body: 26 - 6 - lid, wood: c, metal: 0x7c6a54, bands: &[3, 17], lock };
            q.draw(&mut im, 0, 6);
            if lock.is_none() {
                im.ell(11.0, 20.0, 2.2, 2.2, rgb(0xe8c868))
            }
        }
        "crates" => {
            im = Img::new(20, 24);
            bx(&mut im, 0, 6, 20, 7, 10, 0xb88a58);
            im.rect(1, 7, 18, 5, rgb(0x3e2a20));
            im.rect(1, 17, 18, 1, ramp(0xb88a58)[0]);
            for x in [1, 17] {
                im.rect(x, 13, 2, 10, ramp(0xb88a58)[4])
            }
            let (a, b, l) = [
                (0xc04c40u32, 0xd8a040u32, 0),
                (0x8ab060, 0x6a9448, 1),
                (0xe08838, 0xd87828, 2),
                (0xc8a878, 0xb89060, 0),
                (0xb05878, 0x8a4460, 2),
            ][var as usize % 5];
            for i in 0..9 {
                let (x, y) = (3.5 + (i % 5) as f32 * 3.3, 9.5 - (i / 5) as f32 * 2.6 + (i % 2) as f32 * 0.6);
                im.ball(x + (i / 5) as f32 * 1.6, y, 2.3, 2.2, if i % 3 == 0 { b } else { a });
                if l == 2 {
                    im.line(x as i32, y as i32 - 2, x as i32 + 1, y as i32 - 5, rgb(0x5c8a48))
                }
            }
        }
        "sacks" => {
            im = Img::new(26, 28);
            for (x, y, c) in [(1, 1, 0xd0bc94u32), (12, 3, 0xc4ac84), (6, 9, 0xe0d0ac)] {
                let mut b = Img::new(15, 19);
                let r = ramp(c);
                for q in 5..18 {
                    let u = (q as f32 - 12.5) / 7.5;
                    let hw = (6.2 * (1.0 - u * u * 0.55)) as i32;
                    b.rect(7 - hw, q, hw * 2 + 1, 1, r[2]);
                    b.rect(7 - hw, q, 2 + hw / 2, 1, r[3]);
                    b.rect(7 + hw - 1, q, 2, 1, r[1])
                }
                b.rect(4, 2, 7, 3, r[3]);
                b.rect(4, 2, 7, 1, r[4]);
                b.rect(5, 3, 5, 1, r[1]);
                b.rect(5, 5, 5, 1, rgb(0x8a5c3c));
                b.rect(5, 10, 5, 4, r[1]);
                b.rect(6, 11, 3, 2, r[4]);
                b.outline();
                im.blit(&b, x - 1, y - 1)
            }
            return Some(im);
        }
        "barrel" => {
            im = Img::new(20, 30);
            let r = ramp(0xa0703f);
            for y in 0..22 {
                let u = (y as f32 - 11.0) / 11.0;
                let hw = 7.0 + (1.0 - u * u) * 1.9;
                for x in 0..20 {
                    let d = (x as f32 + 0.5 - 10.0) / hw;
                    if d.abs() <= 1.0 {
                        let foot = ((1.0 - d * d).max(0.0).sqrt() * 2.6) as i32;
                        if y + foot > 23 {
                            continue;
                        }
                        let l = if d < -0.75 {
                            2
                        } else if d < -0.1 {
                            3
                        } else if d < 0.55 {
                            2
                        } else {
                            1
                        };
                        im.set(x, 4 + y + foot, if (x + 1) % 4 == 0 { r[l - 1] } else { r[l] });
                        if matches!(y, 3 | 4 | 16 | 17) {
                            im.set(x, 4 + y + foot, tone(rgb(0x7a7c80), if y % 2 == 1 { 0.9 } else { 0.0 } - d * 0.9))
                        }
                    }
                }
            }
            if var % 3 == 0 {
                im.ell(10.0, 4.5, 7.4, 3.0, r[4]);
                im.ell(10.0, 4.8, 6.2, 2.2, rgb(0x4a2e22));
                for (x, c) in [(6.0, 0xc04c40u32), (10.0, 0xc85848), (14.0, 0xd8a040), (8.0, 0xd0604c), (12.0, 0xb84438)] {
                    im.ball(x, 3.6 + (x as i32 % 4) as f32 * 0.3, 2.2, 1.9, c)
                }
            } else {
                im.ell(10.0, 4.5, 7.4, 3.0, r[4]);
                im.ell(10.0, 4.8, 6.4, 2.3, r[3]);
                im.rect(5, 4, 10, 1, r[2]);
                im.rect(6, 6, 8, 1, r[2])
            }
        }
        "basket" => {
            im = Img::new(20, 22);
            let r = ramp(0xb8905c);
            match var % 3 {
                0 => {
                    for (x, c) in [(6.0, 0xb86850u32), (10.0, 0xe4d6b8), (14.0, 0x5c808c), (8.0, 0xd0a850), (12.0, 0x7c9464)] {
                        im.ball(x, 8.0 + (x as i32 % 4) as f32, 3.0, 2.8, c)
                    }
                }
                1 => {
                    for (x, c) in [(5, 0xe8e0d0u32), (10, 0x9cb8b8), (13, 0xc89070)] {
                        im.rect(x, 6, 5, 5, rgb(c));
                        im.rect(x, 6, 5, 1, tone(rgb(c), 1.0))
                    }
                }
                _ => {
                    for i in 0..4 {
                        im.thick(4.0 + i as f32 * 3.0, 10.0, 7.0 + i as f32 * 3.0, 5.0, 1.2, rgb([0x8a6040u32, 0xa87850][i % 2]))
                    }
                }
            }
            for y in 0..10 {
                let i = y / 5;
                for x in 2 + i..18 - i {
                    im.set(x, 10 + y, r[if (x / 2 + y / 2) % 2 == 0 { 3 } else { 1 }])
                }
            }
            im.rect(1, 9, 18, 2, r[4]);
            im.rect(1, 11, 18, 1, r[0])
        }
        "logs" => {
            im = Img::new(24, 24);
            im.rect(1, 9, 2, 14, rgb(0x3c383c));
            im.rect(21, 9, 2, 14, rgb(0x3c383c));
            im.rect(1, 22, 22, 1, rgb(0x3c383c));
            for (y, n) in [(19, 4), (14, 3), (9, 2)] {
                for i in 0..n {
                    let x = 12.0 - n as f32 * 2.5 + 2.5 + i as f32 * 5.0;
                    im.ell(x, y as f32, 2.8, 2.6, rgb(0x5e4230));
                    im.ell(x, y as f32, 2.0, 1.8, rgb(0xd0a878));
                    im.ell(x, y as f32, 0.9, 0.8, rgb(0xa87c50))
                }
            }
        }
        "screen" => {
            im = Img::new(34, 38);
            let c = cloth(style);
            for k in 0..3 {
                let x = 1 + k * 11;
                let l = [0.3, -0.5, 0.1][k as usize];
                let y = [0, 2, 0][k as usize];
                im.rect(x, 2 + y, 10, 34 - y, ramp(PALE)[2]);
                im.rect(x, 2 + y, 1, 34 - y, ramp(PALE)[4]);
                im.rect(x + 2, 5 + y, 7, 26 - y, tone(rgb(0xe8e4d8), l));
                im.line(x + 5, 28, x + 4, 12 + y, rgb(0x7a9464));
                for j in 0..4 {
                    im.ell(
                        x as f32 + 4.0 + (j % 2) as f32 * 2.5,
                        12.0 + y as f32 + j as f32 * 4.0,
                        1.5,
                        1.0,
                        rgb(if j % 3 == 0 { c } else { 0x7a9464 }),
                    )
                }
            }
        }
        "washstand" => {
            im = Img::new(20, 32);
            bx(&mut im, 0, 12, 20, 6, 13, PALE);
            panel(&mut im, 2, 20, 8, 10, PALE, Some((6, 4)));
            panel(&mut im, 10, 20, 8, 10, PALE, Some((1, 4)));
            im.ell(8.0, 14.5, 6.0, 2.8, rgb(0xb8c4c0));
            im.ell(8.0, 13.8, 6.0, 2.6, rgb(0xf4f4ec));
            im.ell(8.0, 14.0, 4.4, 1.6, rgb(0x9cc4cc));
            im.rect(14, 6, 4, 8, rgb(0xf0ece0));
            im.rect(14, 6, 1, 8, rgb(0xffffff));
            im.rect(18, 8, 1, 4, rgb(0xd8d4c8));
            im.rect(13, 5, 6, 1, rgb(0x6c9088))
        }
        "bath" => {
            im = Img::new(36, 28);
            im.ell(18.0, 17.0, 17.0, 8.5, rgb(0xb0bcb8));
            im.ell(18.0, 14.0, 17.0, 8.5, rgb(0xd8e0dc));
            im.ell(18.0, 10.5, 17.0, 7.4, rgb(0xf8f8f0));
            im.ell(18.0, 11.0, 14.4, 5.4, rgb(0x8ab4c0));
            for (x, y) in [(12.0, 9.0), (17.0, 11.0), (22.0, 9.5), (15.0, 12.5), (25.0, 12.0)] {
                im.ell(x, y, 2.8, 1.8, rgb(0xf4fafa))
            }
            for x in [7, 26] {
                im.rect(x, 24, 3, 3, rgb(0xb88c48))
            }
            im.rect(30, 1, 2, 8, rgb(0xb88c48));
            im.rect(26, 1, 6, 2, rgb(0xd8b060))
        }
        "desk" => {
            im = Img::new(34, 32);
            let c = if matches!(style, "manor" | "museum") { DARK } else { OAK };
            bx(&mut im, 0, 9, 34, 8, 4, c);
            for x in [1, 23] {
                bx(&mut im, x, 21, 10, 1, 9, c);
                panel(&mut im, x + 1, 23, 8, 3, c, Some((4, 1)));
                panel(&mut im, x + 1, 26, 8, 4, c, Some((4, 1)))
            }
            im.rect(11, 21, 12, 4, rgb(0x2e201c));
            im.poly(&[(10.0, 11.0), (17.0, 11.0), (16.0, 15.5), (9.0, 15.5)], rgb(0xf8f0dc));
            im.poly(&[(18.0, 11.0), (22.0, 11.0), (22.0, 15.5), (17.0, 15.5)], rgb(0xe8dcc0));
            for y in [12, 14] {
                im.rect(11, y, 4, 1, rgb(0xa89c90))
            }
            im.rect(26, 10, 3, 4, rgb(0x34404c));
            im.line(28, 10, 31, 3, rgb(0xe8e4d8));
            im.line(29, 10, 32, 4, rgb(0xb8b0a4));
            match var % 3 {
                0 => {
                    for (k, c) in [0xa85c4cu32, 0x54788c, 0x7c9464].into_iter().enumerate() {
                        im.rect(1, 12 - k as i32 * 3, 7, 3, rgb(c));
                        im.rect(1, 12 - k as i32 * 3, 7, 1, tone(rgb(c), 1.1))
                    }
                }
                1 => {
                    im.rect(3, 7, 2, 7, rgb(0xb08848));
                    im.poly(&[(2.0, 1.0), (6.0, 1.0), (8.0, 8.0), (0.0, 8.0)], rgb(0xf8e4b0))
                }
                _ => {
                    im.ell(4.0, 6.0, 3.6, 3.6, rgb(0x6c98a0));
                    im.ell(3.4, 5.4, 1.8, 1.4, rgb(0x8aa878));
                    im.rect(3, 9, 2, 4, rgb(0xb08848));
                    im.rect(1, 13, 6, 1, rgb(0x8a6838))
                }
            }
        }
        "kitchen" => {
            im = Img::new(16, 36);
            bx(&mut im, 0, 12, 16, 8, 16, PALE);
            im.rect(0, 12, 16, 7, rgb(0xd8d4c8));
            im.rect(0, 12, 16, 1, rgb(0xb0aca0));
            im.rect(0, 19, 16, 2, rgb(0xf0ece0));
            im.rect(0, 21, 16, 1, ramp(PALE)[0]);
            panel(&mut im, 1, 23, 14, 4, PALE, Some((7, 1)));
            panel(&mut im, 1, 27, 14, 8, PALE, Some((if var % 2 == 0 { 11 } else { 2 }, 3)));
            match var % 4 {
                0 => {
                    im.rect(2, 13, 12, 5, rgb(0x8a9498));
                    im.rect(3, 14, 10, 3, rgb(0x9cc4cc));
                    im.rect(7, 7, 2, 6, rgb(0xb8bcb8));
                    im.rect(7, 7, 4, 1, rgb(0xd8dcd8))
                }
                1 => {
                    im.rect(2, 14, 11, 4, rgb(0xb07c48));
                    im.rect(2, 14, 11, 1, rgb(0xd0a070));
                    im.ball(5.0, 14.0, 2.2, 1.8, 0xd87838);
                    im.ball(9.0, 14.0, 1.9, 1.7, 0xc04c40);
                    im.line(11, 16, 14, 13, rgb(0xd8dce0))
                }
                2 => {
                    for (x, c, h) in [(1, 0xc87848u32, 7), (6, 0xe4d6b8, 6), (11, 0x8aa04c, 5)] {
                        jar(&mut im, x, 17, h, c)
                    }
                }
                _ => {
                    im.rect(2, 9, 12, 8, rgb(0xc89058));
                    im.rect(2, 9, 12, 3, rgb(0xe0b078));
                    im.rect(6, 13, 4, 1, rgb(0x6a4630))
                }
            }
            im.rect(0, 12, 1, 24, rgb(0x6a4c34));
            im.rect(15, 12, 1, 24, rgb(0x6a4c34));
            im.rect(0, 35, 16, 1, rgb(0x4a3428));
            return Some(im);
        }
        "stove" => {
            im = Img::new(16, 40);
            let i = ramp(0x565860);
            im.rect(5, 0, 5, 12, i[2]);
            im.rect(5, 0, 1, 12, i[4]);
            im.rect(9, 0, 1, 12, i[0]);
            im.rect(4, 6, 7, 1, i[4]);
            bx(&mut im, 0, 15, 16, 8, 16, 0x565860);
            for x in [4.0, 11.5] {
                im.ell(x, 19.0, 3.0, 2.0, i[1]);
                im.ell(x, 19.0, 1.8, 1.1, rgb(0xc85c30))
            }
            im.rect(1, 12, 7, 6, rgb(0xb06848));
            im.rect(1, 12, 2, 6, rgb(0xd89878));
            im.rect(0, 11, 9, 1, rgb(0xe0b090));
            im.ell(12.0, 16.0, 3.0, 2.4, rgb(0x5c8078));
            im.rect(14, 14, 2, 1, rgb(0x5c8078));
            if f % 2 == 0 {
                im.set(3, 8, 0x80f0f0f0);
                im.set(5, 6, 0x60f0f0f0)
            } else {
                im.set(4, 9, 0x80f0f0f0);
                im.set(3, 6, 0x60f0f0f0)
            }
            im.rect(2, 26, 12, 9, i[1]);
            im.rect(3, 28, 10, 5, rgb(0x2a1a18));
            im.rect(4, 30, 8, 3, rgb(0xdc6428));
            im.rect(5 + (f % 2) as i32 * 2, 30, 4, 2, rgb(0xffcc58));
            im.rect(3, 25, 10, 1, rgb(0xb8b8bc));
            im.rect(0, 37, 3, 2, i[0]);
            im.rect(13, 37, 3, 2, i[0]);
            im.rect(0, 15, 1, 24, rgb(0x24262c));
            im.rect(15, 15, 1, 24, rgb(0x24262c));
            im.rect(0, 39, 16, 1, rgb(0x24262c));
            return Some(im);
        }
        "cauldron" => {
            im = Img::new(30, 36);
            let i = ramp(0x4c4e50);
            for x in [5, 14, 23] {
                im.rect(x, 29, 3, 6, i[0])
            }
            for (x, h) in [(6, 5), (11, 7), (16, 6), (20, 5)] {
                let h = h + (x + f as i32) % 3;
                im.poly(&[(x as f32, 34.0), (x as f32 + 2.5, 34.0 - h as f32), (x as f32 + 5.0, 34.0)], rgb(0xdc6428));
                im.rect(x + 2, 33 - h / 2, 2, 2, rgb(0xffcc58))
            }
            im.ell(15.0, 21.0, 12.5, 9.5, i[1]);
            im.ell(14.0, 20.0, 11.0, 8.4, i[2]);
            im.ell(10.0, 19.0, 4.0, 4.6, i[3]);
            im.ell(15.0, 12.0, 13.0, 4.6, i[4]);
            im.ell(15.0, 12.4, 11.4, 3.6, i[0]);
            im.ell(15.0, 12.8, 10.6, 3.0, rgb(0x7ca854));
            im.ell(12.0 + (f % 4) as f32 * 1.5, 12.4, 3.2, 1.1, rgb(0xb0cc78));
            for k in 0..3 {
                let q = (f as i32 + k) % 4;
                im.ell(9.0 + k as f32 * 5.0, 11.0 - q as f32 * 2.2, 1.4, 1.3, rgb([0xc4dc90u32, 0xa8c878, 0xd8e8b0][k as usize]))
            }
            im.thick(20.0, 12.0, 27.0, 2.0, 0.9, ramp(OAK)[2])
        }
        "counter" => {
            let tw = var as i32 % 100 * 16;
            im = Img::new(tw, 34);
            let (c, top) = match style {
                "stone" => (0x7c7874u32, 0xa8a49a),
                "clinic" => (0xc8d4d0, 0xf0f0e8),
                "manor" | "museum" => (DARK, 0xa87850),
                _ => (0x9a6c40, 0xc89858),
            };
            bx(&mut im, 0, 10, tw, 8, 15, c);
            let t = ramp(top);
            im.rect(0, 10, tw, 8, t[3]);
            im.rect(0, 10, tw, 1, t[2]);
            im.rect(0, 17, tw, 2, t[4]);
            im.rect(0, 19, tw, 2, ramp(c)[0]);
            for x in 0..tw / 16 {
                panel(&mut im, x * 16 + 2, 22, 12, 10, c, None)
            }
            im.rect(0, 32, tw, 2, ramp(c)[0]);
            // scales, a till, the day's ledger
            im.rect(5, 6, 9, 9, rgb(0x8a6040));
            im.rect(5, 6, 9, 3, rgb(0xb88c60));
            im.rect(6, 10, 7, 3, rgb(0xe8dcc0));
            im.rect(8, 4, 3, 2, rgb(0xd0a850));
            if tw > 40 {
                let x = tw - 14;
                im.rect(x + 4, 6, 1, 8, rgb(0xb88c48));
                im.rect(x, 6, 9, 1, rgb(0xd8b060));
                for q in [x, x + 7] {
                    im.line(q + 1, 6, q + 1, 9, rgb(0xb88c48));
                    im.rect(q - 1, 10, 4, 1, rgb(0xe8c878))
                }
                im.rect(x + 2, 14, 5, 1, rgb(0x8a6838));
                im.poly(
                    &[
                        (tw as f32 / 2.0 - 6.0, 11.0),
                        (tw as f32 / 2.0 + 5.0, 11.0),
                        (tw as f32 / 2.0 + 6.0, 15.5),
                        (tw as f32 / 2.0 - 7.0, 15.5),
                    ],
                    rgb(0xf4ead4),
                );
                im.rect(tw / 2, 11, 1, 5, rgb(0xb8a888));
                for y in [12, 14] {
                    im.rect(tw / 2 - 5, y, 4, 1, rgb(0xa89c90));
                    im.rect(tw / 2 + 1, y, 4, 1, rgb(0xa89c90))
                }
            }
        }
        "rocker" => {
            im = Img::new(24, 32);
            let r = ramp(OAK);
            for x in [4, 17] {
                im.rect(x, 2, 3, 20, r[2]);
                im.rect(x, 2, 1, 20, r[3])
            }
            im.rect(3, 1, 18, 3, r[3]);
            im.rect(3, 1, 18, 1, r[4]);
            for x in [8, 11, 14] {
                im.rect(x, 4, 1, 11, r[1])
            }
            im.rect(4, 14, 16, 6, rgb(0xb0705c));
            im.rect(4, 14, 16, 1, rgb(0xd8a088));
            im.rect(4, 20, 16, 2, r[1]);
            for x in [4, 18] {
                im.rect(x, 21, 2, 7, r[1])
            }
            for x in [2, 17] {
                im.rect(x, 27, 6, 2, r[2]);
                im.rect(x + 1, 29, 4, 1, r[0])
            }
            im.rect(15, 11, 5, 4, rgb(0x6c9088));
            im.line(14, 9, 19, 13, rgb(0xe8dcc0));
            im.poly(&[(3.0, 4.0), (9.0, 4.0), (9.0, 14.0), (2.0, 16.0)], rgb(0x7c9464));
            for y in (5..14).step_by(3) {
                im.rect(3, y, 6, 1, rgb(0xd8c890))
            }
        }
        "bookpile" => {
            im = Img::new(22, 25);
            for (x, n) in [(1, 6), (12, 4)] {
                for k in 0..n {
                    let c = [0xa84c44u32, 0x4c7488, 0xd0a04c, 0x5c8a58, 0x8a6450, 0xe4d8c0, 0x3f6460]
                        [(hash(k, x, var + 2) % 7) as usize];
                    let o = (hash(k, x, 9) % 3) as i32;
                    let y = 21 - k * 3;
                    im.rect(x + o, y, 8, 3, rgb(c));
                    im.rect(x + o, y, 8, 1, tone(rgb(c), 1.2));
                    im.rect(x + o + 6, y + 1, 2, 1, rgb(0xf4ead4))
                }
            }
            im.poly(&[(12.0, 11.0), (16.0, 9.0), (21.0, 11.0), (16.0, 13.0)], rgb(0xf4ead4));
            im.line(16, 9, 16, 12, rgb(0xb0a080))
        }
        _ => return None,
    }
    Some(edged(im))
}
