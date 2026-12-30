//! The harbour, the beach and the headland.
use super::*;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, season, frame, lit, .. } = ask;
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    let mut im;
    match kind {
        "driftwood" => {
            im = Img::new(34, 18);
            let r = ramp(0xb8a894);
            im.thick(3.0, 13.0, 29.0, 10.0, 2.4, r[2]);
            im.thick(5.0, 12.0, 27.0, 9.0, 0.8, r[4]);
            im.thick(19.0, 10.0, 25.0, 3.0, 1.3, r[2]);
            im.thick(10.0, 12.0, 6.0, 5.0, 1.1, r[1]);
            im.line(8, 15, 24, 13, r[0])
        }
        "nets" => {
            im = Img::new(38, 34);
            for (a, b) in [(3, 8), (34, 29)] {
                im.thick(a as f32, 32.0, b as f32, 5.0, 1.0, w[2])
            }
            im.thick(7.0, 6.0, 30.0, 6.0, 1.0, w[3]);
            for y in 0..22 {
                for x in 6..32 {
                    let sag = ((x as f32 - 19.0) / 13.0).powi(2) * -5.0 + 5.0;
                    if (y as f32) < 15.0 + sag && ((x + y) % 5 == 0 || (x - y + 40) % 5 == 0) {
                        im.set(x, 7 + y, rgb(0xd8c8a0))
                    }
                }
            }
            for x in [10, 18, 26] {
                im.ball(x as f32, 24.0, 2.4, 2.4, 0xe85848)
            }
        }
        "ship" => {
            // a trading ketch moored side-on, sails furled
            im = Img::new(150, 134);
            let hl = ramp(0x5a7078);
            let wd = ramp(0xa87850);
            let trim = ramp(0xe8dcc0);
            let (deck, keel) = (96, 130);
            for y in deck..keel {
                let t = (y - deck) as f32 / (keel - deck) as f32;
                let a = 8.0 + t * t * 14.0;
                let b = 142.0 - t * 22.0 - t * t * 8.0;
                for x in a as i32..=b as i32 {
                    let sheer = (((x as f32 - 70.0) / 70.0).powi(2) * 9.0) as i32;
                    let yy = y - (sheer as f32 * (1.0 - t)) as i32;
                    let band = y - deck;
                    let c = if band < 3 {
                        trim[3]
                    } else if band < 6 {
                        trim[1]
                    } else if y > keel - 7 {
                        ramp(0x9a4a3c)[if x < 50 { 2 } else { 1 }]
                    } else if band % 6 == 0 {
                        hl[1]
                    } else if x < 40 {
                        hl[3]
                    } else if x > 112 {
                        hl[1]
                    } else {
                        hl[2]
                    };
                    im.set(x, yy, c);
                    im.set(x, yy + 1, c)
                }
            }
            for x in 14..134 {
                let sheer = (((x as f32 - 70.0) / 70.0).powi(2) * 9.0) as i32;
                for y in 0..5 {
                    im.set(
                        x,
                        deck - 1 - sheer - y,
                        if y == 4 {
                            trim[3]
                        } else if x % 7 == 0 {
                            trim[2]
                        } else {
                            0
                        },
                    )
                }
            }
            im.rect(88, 78, 34, 18, wd[2]);
            im.rect(88, 78, 34, 3, wd[4]);
            im.rect(88, 81, 34, 1, wd[0]);
            for x in [94, 106] {
                im.rect(x, 84, 8, 7, rgb(0x3a3038));
                im.rect(x + 1, 85, 6, 5, if lit { rgb(0xffe08a) } else { rgb(0x9cc0c8) })
            }
            for (x, top, len) in [(52, 8, 44), (108, 30, 28)] {
                im.thick(x as f32, deck as f32 - 2.0, x as f32, top as f32, 1.6, wd[1]);
                im.rect(x - 1, top, 1, deck - top - 2, wd[3]);
                let by = 74 - (x / 60) * 6;
                for q in 0..len {
                    let h = 4 + ((q * 7 / len + q / 5) % 3);
                    im.rect(x + 3 + q, by - h + q / 12, 1, h + 2, if q % 6 == 0 { trim[1] } else { trim[3] });
                    im.set(x + 3 + q, by - h + q / 12, trim[4]);
                    im.set(x + 3 + q, by + 2 + q / 12, wd[1])
                }
                im.line(x, top + 3, x - 40, deck - 10, rgb(0x6a5a4c));
                im.line(x, top + 3, (x + 44).min(140), deck - 12, rgb(0x6a5a4c));
                im.poly(
                    &[
                        (x as f32 + 1.0, top as f32),
                        (x as f32 + 13.0 + o as f32 * 2.0, top as f32 + 3.0 - o as f32),
                        (x as f32 + 1.0, top as f32 + 6.0),
                    ],
                    rgb(if x == 52 { 0xc85040 } else { 0xe0b048 }),
                )
            }
            im.thick(12.0, 86.0, 1.0, 74.0, 1.4, wd[2]);
            im.line(1, 74, 52, 14, rgb(0x6a5a4c));
            for (x, y) in [(24, 84), (33, 86), (70, 88)] {
                im.rect(x, y, 9, 8, wd[2]);
                im.rect(x, y, 9, 1, wd[4]);
                im.rect(x + 4, y, 1, 8, wd[0])
            }
            for x in [34, 58, 82, 106] {
                im.ell(x as f32, 108.0, 3.0, 3.0, trim[2]);
                im.ell(x as f32, 108.0, 1.8, 1.8, rgb(if lit { 0xffe08a } else { 0x2c3a44 }))
            }
            for x in 20..124 {
                if (x + o * 3) % 11 < 6 {
                    im.set(x, 131, rgb(0xd8ecf0))
                }
            }
        }
        "crane" => {
            im = Img::new(56, 78);
            for x in [24, 32] {
                im.thick(x as f32 - 3.0, 76.0, 28.0, 58.0, 2.0, w[2])
            }
            im.rect(20, 73, 17, 4, rgb(0x8a8680));
            im.rect(20, 73, 17, 1, rgb(0xb8b4ac));
            im.thick(28.0, 74.0, 28.0, 20.0, 2.4, w[2]);
            im.rect(26, 20, 1, 54, w[4]);
            im.thick(28.0, 34.0, 50.0, 8.0, 1.8, w[3]);
            im.thick(28.0, 56.0, 40.0, 21.0, 1.2, w[1]);
            im.ell(50.0, 8.0, 3.0, 3.0, rgb(0x5a5a66));
            im.ell(50.0, 8.0, 1.2, 1.2, rgb(0xa8a8b0));
            im.rect(51, 10, 1, 26, rgb(0xd8c8a0));
            im.rect(49, 36, 5, 3, rgb(0x5a5a66));
            im.set(53, 39, rgb(0x5a5a66));
            im.set(52, 41, rgb(0x5a5a66));
            im.rect(50, 40, 2, 1, rgb(0x5a5a66));
            im.ell(24.0, 60.0, 5.0, 5.0, rgb(0x6a4a34));
            im.ell(24.0, 60.0, 3.6, 3.6, rgb(0xd0ac74));
            im.line(24, 56, 48, 8, rgb(0xd8c8a0));
        }
        "bollard" => {
            im = Img::new(16, 20);
            cyl(&mut im, 4, 6, 8, 13, 0x4a4c58);
            im.ell(8.0, 6.0, 5.5, 2.8, rgb(0x5e606c));
            im.ell(7.0, 5.4, 3.4, 1.4, rgb(0x8a8c98));
            hoop(&mut im, 3, 11, 10, 2, 0xd0ac74);
            hoop(&mut im, 3, 14, 10, 1, 0xb08c58);
        }
        "lobsterpots" => {
            im = Img::new(36, 34);
            for (x, y) in [(1, 18), (18, 19), (9, 6)] {
                for j in 0..13 {
                    for i in 0..17 {
                        let dome = ((i as f32 - 8.0) / 8.5).powi(2) * 6.0;
                        if (j as f32) < dome {
                            continue;
                        }
                        let edge = (j as f32) < dome + 1.5 || j == 12 || i == 0 || i == 16;
                        im.set(
                            x + i,
                            y + j,
                            if edge {
                                w[3]
                            } else if i % 8 == 0 {
                                w[2]
                            } else if (i + j) % 3 == 0 || (i - j + 30) % 3 == 0 {
                                rgb(0xc8b890)
                            } else {
                                rgb(0x4a3c38)
                            },
                        )
                    }
                }
            }
            im.ball(30.0, 15.0, 3.0, 3.4, 0xc85040);
            im.rect(27, 15, 6, 1, rgb(0xf4ecdc));
        }
        "anchor" => {
            im = Img::new(22, 30);
            let r = ramp(0x5a6078);
            im.thick(11.0, 5.0, 11.0, 24.0, 1.4, r[2]);
            im.ell(11.0, 4.5, 3.0, 3.0, r[2]);
            im.ell(11.0, 4.5, 1.2, 1.2, 0);
            im.rect(5, 9, 12, 2, r[3]);
            for s in [-1.0, 1.0] {
                im.thick(11.0, 25.0, 11.0 + s * 7.0, 21.0, 1.4, r[2]);
                im.thick(11.0 + s * 7.0, 21.0, 11.0 + s * 8.0, 17.0, 1.2, r[1])
            }
        }
        "rocks" => {
            // it has its own outline already
            im = rock(0, 0, var % 8);
            if season < 3 {
                let g = ramp([0x68a848, 0x58983c, 0xa09440, 0][season]);
                for i in 0..16 {
                    let (x, y) = (4 + (hash(i, 1, 9 + var) % 18) as i32, 11 + (hash(i, 2, 9 + var) % 8) as i32);
                    if im.on(x, y) && !im.on(x, y - 3) {
                        im.set(x, y, g[3]);
                        im.over(x + 1, y, g[2]);
                        im.over(x, y + 1, g[1])
                    }
                }
            } else {
                snow(&mut im, 4)
            }
            return Some(im);
        }
        "lantern_tower" => {
            // the tallest thing in the village: a garden and three slate steps, a tapering shaft, a gallery, the lamp room
            im = Img::new(100, 244);
            let cx = 50.0f32;
            let g = ramp([0x5a9a48, 0x4c8c40, 0x9a8a40, 0xc8d4dc][season]);
            im.ell(cx, 230.0, 49.0, 12.6, g[1]);
            im.ell(cx, 228.8, 48.2, 11.8, g[2]);
            for i in 0..130 {
                let a = i as f32 / 130.0 * TAU;
                let k = 0.93 + hf(i, 4, 8) * 0.05;
                let (x, y) = (cx + a.cos() * 48.0 * k, 229.0 + a.sin() * 11.6 * k);
                let c = [
                    [0xf07898u32, 0xffe070, 0xffffff],
                    [0xf05048, 0xffb030, 0xffffff],
                    [0xf09030, 0xffd860, 0xc84878],
                    [0xffffff, 0xe8f0f8, 0xd83848],
                ][season][i as usize / 3 % 3];
                if i % 3 == 0 {
                    im.rect(x as i32, y as i32, 2, 2, rgb(c));
                    im.set(x as i32 + 1, y as i32 + 1, tone(rgb(c), -1.0));
                    im.set(x as i32, y as i32 + 2, g[0])
                } else {
                    im.set(x as i32, y as i32, g[if i % 3 == 1 { 3 } else { 0 }])
                }
            }
            let r = ramp(0x6e7078);
            for (rx, ry, y) in [(41.0f32, 9.6f32, 227.0f32), (36.0, 8.2, 221.0), (31.0, 7.0, 215.0)] {
                for k in 0..5 {
                    im.ell_with(cx, y + 4.0 - k as f32, rx, ry, |u, _, x, _| {
                        if (x + y as i32) % 11 == 0 {
                            r[0]
                        } else if u > 0.55 {
                            r[0]
                        } else if u < -0.6 {
                            r[2]
                        } else {
                            r[1]
                        }
                    })
                }
                im.ell(cx, y - 1.0, rx, ry, r[4]);
                im.ell(cx, y - 0.5, rx - 1.0, ry - 0.7, r[3]);
            }
            // courses of pale sandstone curve round the shaft, with a carved band every so often
            for y in 0..150 {
                let t = y as f32 / 144.0;
                let hw = 17.0 + t * 8.0 + if t > 0.92 { (t - 0.92) * 30.0 } else { 0.0 };
                for x in (cx - hw) as i32..(cx + hw) as i32 {
                    let d = ((x as f32 + 0.5 - cx) / hw).clamp(-0.99, 0.99);
                    let sag = (1.0 - d * d).sqrt() * 5.4;
                    if y as f32 > 143.0 + sag {
                        continue;
                    }
                    let v = (y as f32 - sag + 8.0) as i32;
                    let row = v / 7;
                    let u = (d.asin() * 22.0 + 60.0) as i32 + if row % 2 == 0 { 0 } else { 6 };
                    let band = matches!(row, 6 | 13);
                    let r = ramp(if band { 0xb8785c } else { 0xdccba8 });
                    let mut p = r[if d < -0.78 {
                        2
                    } else if d < -0.1 {
                        3
                    } else if d < 0.42 {
                        2
                    } else {
                        1
                    }];
                    if d > 0.8 {
                        p = tone(p, -0.5)
                    }
                    if !band {
                        if hf(u / 12, row, 5) > 0.72 {
                            p = tone(p, -0.35)
                        } else if hf(u / 12, row, 6) > 0.8 {
                            p = mix(p, rgb(0xd8a878), 0.35)
                        }
                    }
                    if v % 7 == 6 || !band && u % 12 == 11 {
                        p = mix(p, rgb(0x8a7460), 0.42)
                    } else if v % 7 == 0 {
                        p = tone(p, 0.3)
                    } else if band && (u + v) % 6 < 2 {
                        p = tone(p, 0.9)
                    }
                    im.set(x, 70 + y, p)
                }
            }
            let glass = |im: &mut Img, x: i32, y: i32, w: i32, h: i32| {
                im.ell(x as f32 + w as f32 / 2.0, y as f32, w as f32 / 2.0 + 2.0, 4.6, rgb(0x9a846c));
                im.rect(x - 2, y, w + 4, h + 1, rgb(0x9a846c));
                let q = if lit { [0xffd870u32, 0xfff0b0] } else { [0x4c6478, 0x7c98a8] };
                im.ell(x as f32 + w as f32 / 2.0, y as f32 + 0.5, w as f32 / 2.0, 3.2, rgb(q[0]));
                im.rect(x, y, w, h, rgb(q[0]));
                im.rect(x, y, 2, h - 2, rgb(q[1]));
                im.rect(x + w / 2, y - 3, 1, h + 3, rgb(0x5a4a48));
                im.rect(x, y + h / 2, w, 1, rgb(0x5a4a48));
                im.rect(x - 3, y + h, w + 6, 2, rgb(0xf0e4c8));
                im.rect(x - 3, y + h + 2, w + 6, 1, rgb(0x8a7460))
            };
            for y in [94, 128, 162] {
                glass(&mut im, 46, y, 8, 13)
            }
            // an arched door under a small hood, with a lantern either side
            im.ell(cx, 194.0, 11.0, 9.5, rgb(0x9a846c));
            im.rect(39, 194, 22, 28, rgb(0x9a846c));
            im.ell(cx, 194.5, 8.6, 7.6, rgb(0x6a4434));
            im.rect(41, 194, 17, 28, rgb(0x7a5240));
            for x in [41, 45, 49, 53, 57] {
                im.rect(x, if x == 49 { 187 } else { 190 }, 1, 32, rgb(0x54362c))
            }
            for y in [198, 212] {
                im.rect(41, y, 17, 2, rgb(0x4a4850))
            }
            im.rect(54, 205, 2, 3, rgb(0xf0c040));
            im.rect(39, 221, 22, 2, rgb(0xa8a4a0));
            for x in [33, 64] {
                im.rect(x, 196, 4, 6, rgb(0x4a4048));
                im.rect(x + 1, 197, 2, 4, rgb(if lit { 0xffe08c } else { 0xb8c4c8 }))
            }
            // the gallery on its corbels
            for x in 0..9 {
                im.rect(29 + x * 5, 67, 3, 6 - (x - 4).abs() / 2, rgb(0x8a7460));
                im.rect(29 + x * 5, 67, 1, 5 - (x - 4).abs() / 2, rgb(0xd8c49c))
            }
            im.ell(cx, 64.0, 28.0, 5.4, ramp(0xb89468)[1]);
            im.ell(cx, 61.5, 28.0, 5.2, ramp(0xb89468)[3]);
            im.ell(cx, 61.0, 26.0, 4.2, ramp(0xb89468)[2]);
            // the lamp room
            let f = var == 1;
            let q = if f { [0xfff8c8u32, 0xffd860, 0xf0a840] } else { [0x9cb0b8, 0x5c7480, 0x445864] };
            im.rect(33, 28, 34, 34, rgb(q[1]));
            im.rect(33, 28, 5, 34, rgb(q[2]));
            im.rect(62, 28, 5, 34, rgb(q[2]));
            im.ell(cx, 46.0, 12.0, 14.0, rgb(q[0]));
            if f {
                im.ell(cx, 46.0, 6.0 + o as f32, 9.0, rgb(0xffffff));
                for (x, y) in [(38, 36), (61, 38), (39, 55), (60, 54)] {
                    im.rect(x, y + o, 1, 2, rgb(0xffffff))
                }
            } else {
                im.ell(cx, 46.0, 4.0, 6.0, rgb(0x5a5864));
                im.line(36, 34, 40, 30, rgb(0xd0dce0));
                im.line(36, 37, 42, 31, rgb(0xd0dce0))
            }
            im.rect(47, 55, 6, 7, rgb(0x6a5040));
            for x in [32, 41, 49, 58, 66] {
                im.rect(x, 27, 2, 36, rgb(0x4a3a42));
                im.rect(x, 27, 1, 36, rgb(0x7a6664))
            }
            for y in [27, 44, 61] {
                im.rect(32, y, 36, 1, rgb(0x4a3a42))
            }
            for x in 0..19 {
                let u = (x as f32 - 9.0) / 9.0;
                let d = ((1.0 - u * u).max(0.0).sqrt() * 4.4) as i32;
                im.rect(23 + x * 3, 52 + d, 1, 11, rgb(if x % 6 == 0 { 0x8a7470 } else { 0x5a4a50 }))
            }
            for x in 22..79 {
                let u = (x as f32 - 50.0) / 28.0;
                let d = ((1.0 - u * u).max(0.0).sqrt() * 4.4) as i32;
                im.set(x, 51 + d, rgb(0xb89c88));
                im.set(x, 52 + d, rgb(0x6a5654))
            }
            // a copper dome gone green, ribbed, with a gold ball
            for y in 0..22 {
                let t = y as f32 / 21.0;
                let hw = 3.0 + (1.0 - (1.0 - t).powf(1.8)) * 20.0 + if t > 0.85 { 3.0 } else { 0.0 };
                for x in (cx - hw) as i32..=(cx + hw) as i32 {
                    let d = (x as f32 - cx) / hw;
                    let l = 1.2
                        - (d + 0.35).abs() * 2.2
                        - t * 0.3
                        - if ((d.clamp(-1.0, 1.0).asin() * 5.0) as i32 as f32 - d.clamp(-1.0, 1.0).asin() * 5.0).abs() < 0.14 {
                            0.9
                        } else {
                            0.0
                        };
                    im.set(x, 8 + y, tone(rgb(0x5a9088), l))
                }
            }
            im.rect(25, 29, 51, 2, rgb(0x35585a));
            im.ball(cx, 6.0, 3.6, 3.6, 0xf0c848);
            im.rect(49, 0, 2, 4, rgb(0xf0c848));
            for i in 0..190 {
                let u = hf(i, 1, 14);
                let (x, y) = (24 + (u * 22.0) as i32, 214 - (hf(i, 2, 14) * (1.0 - u) * 92.0) as i32);
                let c = [0x6aa858, 0x4a9048, 0xc07838, 0x8a9a90][season];
                if im.on(x, y) {
                    im.over(x, y, tone(rgb(c), -0.5));
                    im.over(x + 1, y, rgb(c));
                    im.over(x, y - 1, tone(rgb(c), 0.8))
                }
            }
        }
        "palm" => {
            im = Img::new(68, 72);
            let r = ramp(0xb08858);
            for y in 0..46 {
                let t = y as f32 / 46.0;
                let x = 28.0 + (1.0 - t) * (1.0 - t) * 8.0;
                let hw = 2.0 + t * 1.6;
                for k in (x - hw) as i32..=(x + hw) as i32 {
                    im.set(
                        k,
                        24 + y,
                        if y % 5 == 4 {
                            r[0]
                        } else if (k as f32) < x - 0.5 {
                            r[3]
                        } else {
                            r[1 + (y % 5 < 2) as usize]
                        },
                    )
                }
            }
            let g = ramp([0x58b058, 0x4aa850, 0x78a848, 0x5a9a80][season]);
            for (i, a) in [3.5f32, 2.7, 4.3, 5.1, 5.9, 0.4].iter().enumerate() {
                for s in 0..24 {
                    let t = s as f32 / 24.0;
                    let x = 36.0 + a.cos() * t * 24.0;
                    let y = 22.0 + a.sin() * t * 15.0 + t * t * 14.0 + (o as f32) * t;
                    let ww = (PI * t).sin() * 3.6 + 0.8;
                    im.rect(x as i32, (y - ww * 0.4) as i32, 2, (ww * 1.5) as i32 + 1, g[if (s + i) % 3 == 0 { 1 } else { 2 }]);
                    im.set(x as i32, (y - ww * 0.4) as i32, g[4])
                }
            }
            for (x, y) in [(33.0, 25.0), (37.5, 26.0), (35.0, 28.0)] {
                im.ball(x, y, 2.6, 2.6, 0x8a5a38)
            }
        }
        "palmbush" => {
            im = Img::new(28, 24);
            let g = ramp([0x58b058, 0x4aa850, 0x78a848, 0x5a9a80][season]);
            for (k, a) in [3.35f32, 6.07, 3.75, 5.67, 4.2, 5.22, 4.71].iter().enumerate() {
                for q in 0..26 {
                    let t = q as f32 / 26.0;
                    let (x, y) = (14.0 + a.cos() * t * 13.0, 20.0 + a.sin() * t * 19.0 + t * t * (4.0 + a.cos().abs() * 7.0));
                    let h = ((t * PI).sin() * 3.0) as i32 + 1;
                    for d in -h..=h {
                        let c = if d == 0 {
                            g[4]
                        } else if d < 0 {
                            g[3]
                        } else {
                            g[1]
                        };
                        if (q + d.abs()) % 3 != 0 || d == 0 {
                            im.set(x as i32, y as i32 + d, if k < 2 { tone(c, -0.8) } else { c })
                        }
                    }
                }
            }
            im.ell(14.0, 21.0, 4.0, 2.0, g[0]);
            return Some(im.outlined());
        }
        "searock" => {
            im = rock(9, 1, 0);
            for x in 2..34 {
                im.over(x, im.h - 8, rgb(0xe8f8ff));
                if x % 3 != o {
                    im.over(x, im.h - 9, rgb(0xc8ecf8))
                }
            }
            return Some(im);
        }
        "boat" | "rowboat" => {
            // Hull seen from above the near side: gunwale ellipse, planked inside with thwarts, then the flank.
            let big = kind == "boat";
            let (ww, hh) = if big { (68, 72) } else { (38, 26) };
            im = Img::new(ww, hh);
            let r = ramp(if big { 0xc85c44 } else { 0xb07a48 });
            let n = ramp(0xc89c68);
            let (len, dep, side) = if big { (66.0f32, 9.0f32, 10.0f32) } else { (36.0, 6.5, 6.5) };
            let cy = hh as f32 - side - dep - 1.0;
            let cx = ww as f32 / 2.0;
            for x in 0..ww {
                let u = (x as f32 + 0.5 - cx) / (len / 2.0);
                if u.abs() >= 1.0 {
                    continue;
                }
                // blunt stern on the left, pointed bow on the right
                let half = dep * if u < 0.0 { (1.0 - u.powi(4)).sqrt() * 0.92 } else { (1.0 - u.powf(2.2)).max(0.0) };
                let rise = u.max(0.0).powi(3) * 5.0;
                let keel = (1.0 - u.abs().powi(3)) * side;
                let (t, b) = (cy - half - rise, cy + half - rise);
                for y in t as i32..=(b + keel) as i32 {
                    let yf = y as f32;
                    let c = if yf <= b {
                        let v = (yf - t) / (b - t).max(1.0);
                        if v < 0.16 || v > 0.86 || u.abs() > 0.94 {
                            rgb(0xf4e4c4)
                        } else if v < 0.42 {
                            n[if (y - t as i32) % 2 == 0 { 1 } else { 0 }]
                        } else {
                            n[if (x + 40) % 7 == 0 { 1 } else { 2 }]
                        }
                    } else {
                        let k = (yf - b) / keel.max(1.0);
                        if k < 0.14 {
                            r[0]
                        } else if ((yf - b) as i32) % 4 == 3 {
                            r[1]
                        } else if k > 0.8 {
                            r[1]
                        } else if u < -0.5 {
                            r[3]
                        } else {
                            r[2]
                        }
                    };
                    im.set(x, y, c)
                }
            }
            for u in if big { vec![-0.55f32, 0.45] } else { vec![-0.35, 0.3] } {
                let x = (cx + u * len / 2.0) as i32;
                let h = (dep * 1.5) as i32;
                im.rect(x - 2, cy as i32 - h / 2 - 1, 4, h, n[3]);
                im.rect(x - 2, cy as i32 - h / 2 - 1, 1, h, n[4]);
                im.rect(x + 2, cy as i32 - h / 2, 1, h, n[0])
            }
            if big {
                beam(&mut im, 31, 3, 3, cy as i32 - 1, 0x9a6c44);
                im.line(32, 4, 64, cy as i32 - 6, rgb(0xb8a890));
                im.line(32, 4, 3, cy as i32 - 6, rgb(0xb8a890));
                for y in 0..38 {
                    let t = y as f32 / 38.0;
                    let e = 4.0 + t * 20.0 + (t * PI).sin() * 3.0;
                    for x in 0..e as i32 {
                        let k = x as f32 / e;
                        im.set(35 + x, 8 + y, tone(rgb(if y / 8 % 2 == 0 { 0xf8f0dc } else { 0xe88a58 }), 0.9 - k * 1.6))
                    }
                }
                for y in 0..34 {
                    let e = (y as f32 * 0.52) as i32;
                    for x in 0..e {
                        im.set(29 - x, 12 + y, tone(rgb(0xf4e8d0), -0.2 + x as f32 / e as f32))
                    }
                }
                im.poly(&[(32.0, 3.0), (32.0, 0.0), (42.0, 1.5)], rgb(0xf0c040));
                im.ell(52.0, cy + dep + 2.0, 3.4, 3.4, rgb(0xf8f0e4));
                im.ell(52.0, cy + dep + 2.0, 1.4, 1.4, r[1]);
            } else {
                im.thick(9.0, cy - 4.0, 30.0, cy + 3.0, 0.8, rgb(0xe8c898));
                im.ell(30.0, cy + 3.0, 2.6, 1.6, rgb(0xd8b078))
            }
        }
        "umbrella" => {
            // Seen from above and in front, like everything else: a round towel lying flat, the
            // canopy's crown facing us, its near rim hanging down.
            im = Img::new(48, 54);
            let c = [0xe85848u32, 0x4a90c8][var as usize % 2];
            for y in 0..13 {
                for x in 0..30 {
                    let sk = x + 15 + (12 - y) / 3;
                    let s = (x / 4) % 2 == 0;
                    im.set(
                        sk,
                        40 + y,
                        if y == 0 || y == 12 {
                            rgb(0xfff8e8)
                        } else {
                            tone(
                                rgb(if s { [0x58b0a8, 0xf0b858][var as usize % 2] } else { 0xf8ecd0 }),
                                if y > 10 { -0.8 } else { 0.0 },
                            )
                        },
                    )
                }
            }
            im.ell(38.0, 44.0, 3.2, 2.2, rgb(0xf8f0e0));
            im.rect(35, 44, 7, 2, rgb(0xd8c8b0));
            im.rect(20, 28, 2, 18, rgb(0xe8dcc8));
            im.rect(21, 28, 1, 18, rgb(0xa89880));
            im.ell(21.0, 46.0, 4.0, 1.6, rgb(0xd8b878));
            let (cx, cy, rx, ry) = (21.0f32, 20.0f32, 20.5f32, 14.0f32);
            let (tx, ty) = (cx - 0.5, cy - 9.0); // where the ribs meet, tipped away from us
            for y in 0..40 {
                for x in 0..44 {
                    let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                    let d = dx * dx + dy * dy;
                    if d <= 1.0 {
                        let a = ((y as f32 - ty) * 1.5).atan2(x as f32 - tx);
                        let g = (a / TAU + 1.0) * 8.0;
                        let f = g.fract();
                        let mut l = 0.7 - dx * 0.9 - dy * 0.7 - (f - 0.5) * 0.5;
                        if f < 0.09 {
                            l -= 0.8
                        }
                        im.set(x, y, tone(rgb(if g as i32 % 2 == 0 { c } else { 0xfff4e4 }), l));
                    }
                }
            }
            // valance along the near edge
            for x in 1..42 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                if dx.abs() > 0.99 {
                    continue;
                }
                let y0 = cy + ry * (1.0 - dx * dx).sqrt();
                let a = ((y0 - ty) * 1.5).atan2(x as f32 - tx);
                let g = (a / TAU + 1.0) * 8.0;
                let hang = 2 + ((g.fract() * PI).sin() * 2.4) as i32;
                for k in 0..hang {
                    im.set(x, y0 as i32 + k, tone(rgb(if g as i32 % 2 == 0 { c } else { 0xfff4e4 }), -0.9 - dx * 0.5))
                }
            }
            im.ell(tx, ty, 2.0, 1.6, rgb(0xf8d878));
            im.set(tx as i32, ty as i32 - 2, rgb(0xfff4c8));
        }
        "telescope" => {
            // a brass refractor: each pixel is placed along and across the tube
            im = Img::new(38, 46);
            let (px, py) = (17.0f32, 20.0f32);
            let leg = ramp(0x8a5a38);
            im.thick(17.0, 23.0, 17.0, 40.0, 0.9, leg[1]);
            for (x, c) in [(6.0, 3), (28.0, 1)] {
                im.thick(17.0, 23.0, x, 43.0, 1.2, leg[2]);
                im.line(16, 24, x as i32 - 1, 42, leg[c]);
                im.ell(x, 43.4, 1.6, 1.0, rgb(0x4c4a56))
            }
            im.ell(17.0, 41.0, 1.5, 1.0, rgb(0x4c4a56));
            im.line(11, 34, 23, 34, rgb(0xb88c40));
            im.line(11, 35, 23, 35, rgb(0x7a5a2c));
            im.rect(14, 21, 7, 4, rgb(0x5c5a68));
            im.rect(14, 21, 7, 1, rgb(0xa8a6b4));
            im.ball(17.5, 20.0, 3.0, 2.6, 0x7a7888);
            let (ca, sa) = (0.80f32, -0.60f32);
            let (b, k, n) = (ramp(0xd0a048), ramp(0x6a4434), ramp(0x4c5468));
            for y in 0..46 {
                for x in 0..38 {
                    let (dx, dy) = (x as f32 + 0.5 - px, y as f32 + 0.5 - py);
                    let (u, v) = (dx * ca + dy * sa, dy * ca - dx * sa);
                    // length along the tube: eyepiece, draw tube, leather barrel, brass bands, dew shield
                    let (h, r) = if u < -17.0 {
                        continue;
                    } else if u < -14.5 {
                        (2.6, &n)
                    } else if u < -9.0 {
                        (1.7, &b)
                    } else if u < -7.0 {
                        (3.6, &b)
                    } else if u < 7.0 {
                        (3.2, &k)
                    } else if u < 9.0 {
                        (4.4, &b)
                    } else if u < 17.0 {
                        (4.1, &b)
                    } else if u < 18.5 {
                        (4.9, &b)
                    } else {
                        continue;
                    };
                    if v.abs() > h {
                        continue;
                    }
                    let t = v / h;
                    im.set(
                        x,
                        y,
                        r[if t < -0.7 {
                            3
                        } else if t < -0.2 {
                            4
                        } else if t < 0.35 {
                            2
                        } else {
                            1
                        }],
                    );
                }
            }
            // the big lens, turned to the sky
            let (lx, ly) = (px + 18.6 * ca, py + 18.6 * sa);
            for y in 0..46 {
                for x in 0..38 {
                    let (dx, dy) = (x as f32 + 0.5 - lx, y as f32 + 0.5 - ly);
                    let (u, v) = (dx * ca + dy * sa, dy * ca - dx * sa);
                    let q = (u / 2.0).powi(2) + (v / 4.6).powi(2);
                    if q < 1.0 {
                        im.set(
                            x,
                            y,
                            if q > 0.62 {
                                b[3]
                            } else if v < -0.6 {
                                rgb(0xc8ecf8)
                            } else {
                                rgb(0x5a98c0)
                            },
                        )
                    }
                }
            }
            im.line(12, 16, 19, 11, b[2]);
            im.line(12, 15, 19, 10, b[4]);
            im.set(20, 10, rgb(0xa8dcf0)); // finder
        }
        _ => return None,
    }
    Some(finish(im, season == 3))
}
