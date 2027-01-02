//! Everything the player can build and set down.
use super::*;
use crate::coffer::Coffer;

/// The paint on a white fence.
pub const WHITE_FENCE: u32 = 0xe4dccc;

/// Placeable machines and decor. `frame` animates while working.
pub fn machine(id: &str, frame: u8, on: bool) -> Img {
    let mut im = Img::new(18, 30);
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    match id {
        "anvil" => return crate::props::prop("anvil", 0, 0, 0, false, ""),
        "chest" => {
            let c = Coffer { w: 18, lid: 10, body: 10, wood: 0xb07840, metal: 0x8a8e98, bands: &[3, 13], lock: Some(0xe4b844) };
            c.draw(&mut im, 0, 9)
        }
        "furnace" => {
            // a squat kiln: a sloping shoulder seen from above, a flue behind, and a deep arched mouth in front
            im = Img::new(22, 38);
            let s = rgb(0x8c8a90);
            for y in 11..37 {
                for x in 0..22 {
                    let (front, u) = (y >= 21, (x as f32 - 10.5) / 10.5);
                    let half = if front { 10.5 } else { 10.5 - (21 - y) as f32 * 0.42 };
                    if (x as f32 - 10.5).abs() > half || (y as f32) > 36.4 - u * u * 2.6 {
                        continue;
                    }
                    let row = (y + 1) / 4;
                    let joint = (y + 1) % 4 == 0 || (x + row % 2 * 3) % 6 == 0;
                    let v = hf((x + row % 2 * 3) / 6, row, 4);
                    let l = if front { -0.3 - (y - 21) as f32 * 0.04 } else { 1.7 - (y - 11) as f32 * 0.09 };
                    let l = l - (u - 0.1).max(0.0) * 1.7 + (v - 0.5) * 0.7 - joint as i32 as f32 * 0.9;
                    im.set(x, y, tone(s, l))
                }
            }
            // the shoulder's near edge
            im.rect(1, 20, 19, 1, tone(s, 1.9));
            im.rect(1, 21, 20, 1, tone(s, -1.6));
            // the flue
            for y in 4..15 {
                for x in 0..8 {
                    let l = 0.7 - x as f32 * 0.32 - (y % 4 == 2) as i32 as f32 * 0.9;
                    im.set(7 + x, y + if x == 0 || x == 7 { -1 } else { 0 }, tone(s, l))
                }
            }
            im.rect(7, 15, 9, 1, tone(s, -1.2));
            im.ell(11.0, 4.2, 4.6, 2.2, tone(s, 1.8));
            im.ell(11.0, 4.4, 3.2, 1.3, rgb(if on { 0x8c4424 } else { 0x241c20 }));
            // arch stones round the mouth
            for y in 23..35 {
                for x in 4..18 {
                    let (dx, dy) = ((x as f32 - 10.5) / 7.0, (y as f32 - 29.0).min(0.0) / 5.6);
                    let d = dx * dx + dy * dy;
                    if d > 1.0 {
                        continue;
                    }
                    let c = if d > 0.55 {
                        tone(s, 1.1 - dx * 0.9 - ((x + y) % 4 == 0) as i32 as f32 * 1.4)
                    } else if dx > 0.4 {
                        // the thickness of the wall, seen inside the opening
                        rgb(if on { 0xb05428 } else { 0x4c4248 })
                    } else {
                        mix(
                            rgb(if on { 0x6c2418 } else { 0x1c1418 }),
                            rgb(if on { 0xe87830 } else { 0x342a2c }),
                            (y - 24) as f32 / 11.0,
                        )
                    };
                    im.set(x, y, c)
                }
            }
            if on {
                im.blob(
                    &[(7.0, 34.0), (7.0 + o as f32, 28.0), (9.0, 30.0), (10.0 - o as f32, 26.0), (12.0, 30.0), (13.0, 34.0)],
                    rgb(0xf49038),
                );
                im.blob(&[(8.0, 34.0), (9.0 + o as f32, 29.5), (11.0, 31.0), (12.0, 34.0)], rgb(0xffdc78));
                im.rect(8 + o, 0, 2, 2, rgb(0xb8b0ac))
            } else {
                // a few cold logs
                im.rect(6, 32, 8, 2, rgb(0x5a4034));
                im.rect(6, 32, 8, 1, rgb(0x7c5a44))
            }
            // the hearth stone juts out in front
            im.rect(3, 34, 16, 2, tone(s, 1.6));
            im.rect(3, 36, 16, 2, tone(s, -1.1));
            im.rect(17, 34, 2, 2, tone(s, 0.6));
            if on {
                im.rect(6, 34, 8, 1, rgb(0xf4b070))
            }
        }
        "preserves" => {
            // a glazed crock, its cloth tied down over a round lid
            for y in 13..29 {
                let u = (y as f32 - 20.0) / 9.5;
                let half = (1.0 - u * u).max(0.0).sqrt() * 8.0;
                for x in 0..18 {
                    let k = (x as f32 - 8.5) / half;
                    if k.abs() <= 1.0 && y as f32 <= 28.6 - k * k * 1.6 {
                        im.set(x, y, tone(rgb(0xb06848), 1.5 - (k + 0.45).abs() * 1.7 - (y - 13) as f32 * 0.07))
                    }
                }
            }
            im.rect(4, 15, 1, 7, rgb(0xe8b498));
            for x in 0..14 {
                let d = rise(x, 14, 2);
                im.rect(
                    2 + x,
                    13 - d,
                    1,
                    3 + (x % 3 == 1) as i32,
                    tone(rgb(0xf0d8a8), 0.4 - x as f32 * 0.16 - (x % 3 == 0) as i32 as f32 * 0.6),
                );
                im.set(2 + x, 13 - d, rgb(0xb8584c))
            }
            im.ell(9.0, 10.8, 6.4, 2.7, rgb(0xd8bc88));
            im.ell(8.6, 10.4, 5.8, 2.2, rgb(0xf8e8c4));
            for (x, y) in [(6, 10), (9, 9), (11, 11), (8, 12)] {
                im.set(x, y, rgb(0xd88870))
            }
            im.rect(6, 19, 7, 6, rgb(0xe8d8b4));
            im.rect(6, 19, 7, 1, rgb(0xfff4dc));
            im.rect(12, 20, 1, 5, rgb(0xc4ac84));
            im.ball(9.0, 22.4, 1.8, 1.6, 0xc84450);
            if on {
                im.rect(6 + o * 4, 5, 2, 2, rgb(0xffffff))
            }
        }
        "keg" => {
            // staves swell at the waist, hoops and foot follow the round, and the lid shows from above
            let r = ramp(0x9a6438);
            for x in 0..15 {
                let i = (x == 0 || x == 14) as i32;
                let d = rise(x, 15, 2);
                im.rect(
                    1 + x,
                    12 + i * 2,
                    1,
                    16 - d - i * 3,
                    if x % 4 == 3 {
                        r[1]
                    } else if x < 5 {
                        r[3]
                    } else if x > 11 {
                        r[1]
                    } else {
                        r[2]
                    },
                )
            }
            for y in [16, 25] {
                for x in 0..15 {
                    let i = (x == 0 || x == 14) as i32;
                    if i == 1 && y == 25 {
                        continue;
                    }
                    let y = y - rise(x, 15, 2);
                    im.rect(1 + x, y, 1, 2, rgb(if x > 11 { 0x4e4c5c } else { 0x6a6878 }));
                    if x < 12 {
                        im.set(1 + x, y, rgb(0xa8a6b8))
                    }
                }
            }
            im.ell(8.5, 12.0, 6.6, 2.4, r[1]);
            im.ell(8.5, 11.8, 5.6, 1.7, r[3]);
            for x in [6, 10] {
                im.over(x, 11, r[2]);
                im.over(x, 12, r[2])
            }
            im.rect(8, 20, 2, 3, rgb(0xe0b048));
            if on {
                im.rect(8, 8 - o, 1, 2, rgb(0xe8f4ff));
                im.rect(6 + o * 3, 6, 1, 1, rgb(0xe8f4ff))
            }
        }
        "cask" => {
            // on its side in a cradle, the round end to the room
            let r = ramp(0x8a5a34);
            im.ell(8.5, 18.0, 7.6, 8.2, r[0]);
            im.ell(8.5, 18.0, 6.8, 7.4, rgb(0x8c8a92));
            im.ell(8.5, 18.0, 5.8, 6.4, r[2]);
            for (i, x) in [3, 5, 7, 9, 11, 13].into_iter().enumerate() {
                let h = [3, 5, 6, 6, 5, 3][i];
                im.rect(x, 18 - h, 1, h * 2, r[if i < 3 { 3 } else { 1 }])
            }
            im.rect(3, 17, 11, 2, r[1]);
            im.rect(3, 17, 11, 1, r[3]);
            im.rect(8, 21, 2, 3, rgb(0xe0b048));
            im.rect(7, 21, 4, 1, rgb(0xf0d078));
            im.rect(1, 25, 15, 3, rgb(0x6a4430));
            im.rect(1, 25, 15, 1, rgb(0x94643e));
            if on {
                // a bung in it, and a label: one mark for silver, two for gold, three for lucent
                im.rect(7, 9, 3, 2, rgb(0xc8a074));
                im.rect(4, 12, 9, 4, rgb(0xf0e8d4));
                im.rect(4, 15, 9, 1, rgb(0xc0b49c));
                let c = [0x8c9aa8, 0x8c9aa8, 0xc88a20, 0x4c9a94][frame as usize % 4];
                for k in 0..frame as i32 % 4 {
                    im.rect(5 + k * 3, 13, 2, 2, rgb(c))
                }
            }
        }
        "cheese_press" => {
            // a screw press on a thick table: two posts, a crossbeam and a round of cheese under the plate
            im = Img::new(20, 32);
            let t = rgb(0x9a6c44);
            for y in 0..6 {
                im.rect(0, 20 + y, 20, 1, tone(t, 1.6 - y as f32 * 0.12 - (y == 3) as i32 as f32 * 0.9))
            }
            im.rect(0, 26, 20, 3, tone(t, -0.9));
            im.rect(0, 28, 20, 1, tone(t, -1.9));
            for x in [1, 16] {
                im.rect(x, 29, 3, 3, tone(t, -1.4))
            }
            for x in [1, 16] {
                beam(&mut im, x, 9, 3, 14, 0x9a6c44)
            }
            let d = on as i32 * o;
            drum(&mut im, 10, 25, 5, 5, 0xe8bc50);
            im.ell(10.0, 19.0, 5.6, 2.2, rgb(0xf8dc88));
            drum(&mut im, 10, 18 + d, 6, 2, 0x8a6a50);
            im.ell(10.0, 15.4 + d as f32, 6.0, 2.1, rgb(0xc09468));
            for y in 3..16 + d {
                im.rect(9, y, 2, 1, rgb(if y % 2 == 0 { 0xc8c4d0 } else { 0x7a7888 }))
            }
            for y in 0..4 {
                im.rect(0, 6 + y, 20, 1, tone(t, 1.7 - y as f32 * 0.2))
            }
            im.rect(0, 10, 20, 3, tone(t, -0.7));
            im.rect(0, 12, 20, 1, tone(t, -1.8));
            im.ell(10.0, 7.6, 2.6, 1.4, rgb(0x5a5460));
            im.rect(9, 3, 2, 5, rgb(0x98949c));
            im.thick(4.0 + (d * 2) as f32, 3.4 - d as f32, 16.0 - (d * 2) as f32, 2.6 + d as f32, 0.9, rgb(0x7c7884));
            im.rect(5 + d * 2, 2, 9 - d * 2, 1, rgb(0xb4b0bc))
        }
        "mayo_maker" => {
            // a glazed bowl on a stool, with a geared whisk standing in it and an egg waiting its turn
            im = Img::new(22, 32);
            let (oak, glaze) = (rgb(0x9a6c44), rgb(0xe4dccc));
            for (x, l) in [(3, 0.2), (14, -1.2)] {
                im.rect(x, 25, 3, 6, tone(oak, l));
                im.rect(x + 2, 25, 1, 6, tone(oak, l - 1.0))
            }
            im.ell(10.0, 25.4, 9.6, 3.6, tone(oak, -1.4));
            im.ell(10.0, 23.8, 9.6, 3.6, tone(oak, 1.2));
            im.ell(10.6, 24.6, 6.0, 2.0, tone(oak, -1.0));
            for y in 14..25 {
                let k = (y - 14) as f32 / 10.0;
                let half = 7.6 * (1.0 - k * k * 0.62).sqrt() - k * 1.2;
                for x in 0..20 {
                    let u = (x as f32 + 0.5 - 10.0) / half;
                    if u.abs() <= 1.0 && y as f32 <= 24.6 - u * u * 1.4 {
                        let band = (17.0..19.0).contains(&(y as f32 + u * u * 1.6));
                        let c = if band { rgb(0x5f8aa0) } else { glaze };
                        im.set(x, y, tone(c, 0.9 - (u + 0.4).abs() * 1.7 - k * 0.5))
                    }
                }
            }
            im.ell(10.0, 14.0, 7.8, 3.0, tone(glaze, 1.3));
            im.ell(10.0, 14.2, 6.4, 2.2, rgb(0xb8a888));
            im.ell(10.0, 14.6, 5.8, 1.7, rgb(0xfff0b8));
            im.rect(6 + o * on as i32 * 3, 14, 3, 1, rgb(0xfffbe4));
            // the whisk: wires in the cream, a shaft, and a wheel to turn it by
            let q = o * on as i32;
            im.line(8 + q, 10, 8 + q, 14, rgb(0xb8bcc4));
            im.line(12 - q, 10, 12 - q, 14, rgb(0x868a94));
            im.rect(9, 3, 2, 9, rgb(0x9a9ea8));
            im.rect(9, 3, 1, 9, rgb(0xd4d8dc));
            im.ell(10.0, 7.0, 3.2, 3.2, rgb(0x5c6068));
            im.ell(9.8, 6.8, 2.2, 2.2, rgb(0x9a9ea8));
            im.set(9, 6, rgb(0xe4e8ec));
            im.thick(10.0, 7.0, 15.0, 6.0 + q as f32 * 3.0, 0.7, rgb(0x7c808a));
            im.rect(14, 3 + q * 3, 2, 4, rgb(0xa85c44));
            im.rect(14, 3 + q * 3, 1, 4, rgb(0xd08868));
            im.rect(8, 1, 4, 3, tone(oak, 0.6));
            im.rect(8, 1, 4, 1, tone(oak, 1.8));
            im.ball(18.6, 22.4, 1.9, 2.4, 0xf0dcc0)
        }
        "mill" => {
            // a quern on a block: the upper stone turns on the lower, and flour works its way out all round
            im = Img::new(22, 30);
            let stone = rgb(0xa8a29a);
            drum(&mut im, 11, 29, 9, 7, 0x9a6c44);
            for x in [5, 10, 15] {
                im.rect(x, 24 + (x == 10) as i32, 1, 4, tone(rgb(0x9a6c44), -1.6))
            }
            im.ell(11.0, 19.6, 9.0, 2.8, rgb(0xf4ecdc));
            im.ell(11.0, 19.0, 8.0, 2.4, tone(stone, -1.6));
            drum(&mut im, 11, 20, 7, 2, 0x8e8880);
            im.ell(11.0, 16.6, 7.4, 2.3, rgb(0xfff8ec));
            drum(&mut im, 11, 17, 7, 5, 0xb4aea4);
            for (x, y) in [(6, 13), (9, 15), (13, 14), (15, 12)] {
                im.set(x, y, tone(stone, -1.2))
            }
            // furrows, the eye where the grain goes in, and the peg
            let d = o * on as i32;
            for k in 0..5 {
                let a = k as f32 * 1.2566 + d as f32 * 0.6;
                im.line(11, 10, (11.0 + a.cos() * 5.4) as i32, (10.4 + a.sin() * 1.5) as i32, tone(stone, -0.4))
            }
            im.ell(11.0, 10.4, 2.6, 1.3, tone(stone, -1.8));
            im.ell(11.0, 10.6, 1.8, 0.9, rgb(0xe0b858));
            let (x, y) = [(16, 9), (13, 12)][d as usize];
            im.rect(x, y - 6, 2, 6, rgb(0x8c5c3c));
            im.rect(x, y - 6, 1, 6, rgb(0xb88458));
            im.rect(x, y - 7, 2, 1, rgb(0xd8a878));
            // a scoop of what has been ground
            im.ell(18.6, 26.6, 2.8, 2.2, rgb(0xe8dcc4));
            im.ell(18.4, 26.0, 2.0, 1.4, rgb(0xfffaf0))
        }
        "seed_maker" => {
            // a hopper on legs that drops seed into a drawer
            for x in [2, 14] {
                beam(&mut im, x, 18, 2, 11, 0x7a5438)
            }
            im.poly(&[(1.0, 7.0), (17.0, 7.0), (13.0, 16.0), (5.0, 16.0)], ramp(0x6e9470)[2]);
            im.poly(&[(1.0, 7.0), (5.0, 7.0), (7.0, 16.0), (5.0, 16.0)], ramp(0x6e9470)[3]);
            im.poly(&[(14.0, 7.0), (17.0, 7.0), (13.0, 16.0), (12.0, 16.0)], ramp(0x6e9470)[1]);
            im.ell(9.0, 6.5, 8.0, 2.6, ramp(0x6e9470)[4]);
            im.ell(9.0, 6.5, 6.8, 1.9, rgb(0x3c3028));
            for (x, y, c) in [(5, 5, 0xd86848u32), (9, 4, 0xe8b048), (12, 6, 0x8ab058), (7, 6, 0xe8b048)] {
                im.ball(x as f32, y as f32 + (o * on as i32) as f32, 1.8, 1.6, c)
            }
            beam(&mut im, 3, 16, 12, 6, 0x9a6c44);
            im.ell(13.5, 18.5, 2.2, 2.2, rgb(0xb0acb8));
            im.set(13, 18, rgb(0x4a4658));
            beam(&mut im, 4, 23, 10, 5, 0xb88850);
            for i in 0..7 {
                im.rect(5 + i, 22 + i % 2, 1, 1, rgb([0xf0e0b0, 0xc89858][i as usize % 2]))
            }
            im.rect(8, 25, 2, 1, w[0]);
        }
        "loom" => {
            // two frames, one behind the other, with the warp sloping down between them to the finished cloth
            im = Img::new(22, 34);
            for x in [3, 17] {
                beam(&mut im, x, 3, 2, 22, 0x7c5434)
            }
            let w = rgb(WOOD);
            im.rect(2, 2, 18, 2, tone(w, 1.0));
            im.rect(2, 4, 18, 2, tone(w, -1.4));
            for y in 6..21 {
                let k = (y - 6) / 7;
                for x in 5 - k..17 + k {
                    let c = if x % 2 == 0 { 0xf0e8d8 } else { 0xc8b8a0 };
                    im.set(x, y, tone(rgb(c), 0.3 - (20 - y) as f32 * 0.09))
                }
            }
            for y in 15..23 {
                for x in 3..19 {
                    let c = if y % 4 == 1 {
                        0xe8c878
                    } else if (x + y) % 4 < 2 && y % 4 == 3 {
                        0xf0dcc0
                    } else {
                        0x5c8c8c
                    };
                    im.set(x, y, tone(rgb(c), 0.6 - x as f32 * 0.07))
                }
            }
            // the comb hangs across the threads
            let k = o * on as i32;
            im.rect(3, 11 + k * 2, 16, 1, tone(w, 1.8));
            im.rect(3, 12 + k * 2, 16, 2, tone(w, -0.6));
            for x in [0, 19] {
                beam(&mut im, x, 11, 3, 22, WOOD);
                im.rect(x, 9, 3, 3, tone(w, 1.8))
            }
            // the cloth beam in front, round, with the cloth wound on
            for y in 0..5 {
                let l = 1.4 - (y as f32 - 1.0).abs() * 0.9;
                im.rect(3, 22 + y, 16, 1, tone(rgb(0x5c8c8c), l));
                im.rect(0, 22 + y, 3, 1, tone(w, l));
                im.rect(19, 22 + y, 3, 1, tone(w, l - 0.6))
            }
            im.rect(3, 30, 16, 1, tone(w, 0.9));
            im.rect(3, 31, 16, 1, tone(w, -1.2));
            if on {
                im.rect(5 + o * 8, 17, 5, 2, rgb(0xd8a868));
                im.rect(5 + o * 8, 17, 5, 1, rgb(0xf4d098))
            }
        }
        "bee_house" => {
            // a straw skep, coil on coil, on a round stand you look down on
            im = Img::new(24, 34);
            let (oak, straw) = (rgb(0x9a6c44), rgb(0xdcae58));
            for (x, l) in [(4, -0.2), (18, -1.2), (11, -0.8)] {
                im.rect(x, 26, 3, if x == 11 { 8 } else { 6 }, tone(oak, l));
                im.rect(x + 2, 26, 1, if x == 11 { 8 } else { 6 }, tone(oak, l - 0.9))
            }
            im.ell(11.5, 26.6, 11.4, 4.4, tone(oak, -1.4));
            im.ell(11.5, 24.6, 11.4, 4.4, tone(oak, 1.3));
            im.ell(12.5, 25.4, 9.4, 3.2, tone(oak, -1.1));
            for y in 2..27 {
                for x in 0..24 {
                    // the dome, and how far round it this pixel sits
                    let k = ((y as f32 - 2.0) / 21.0).min(1.0);
                    let half = 9.2 * (1.0 - (1.0 - k).powf(2.4)).sqrt();
                    let u = (x as f32 - 11.5) / half;
                    if u.abs() > 1.0 || y as f32 > 26.4 - u * u * 3.0 {
                        continue;
                    }
                    // coils dip towards you, each with its own light and dark
                    let coil = (y as f32 + u * u * 2.6).rem_euclid(4.0);
                    let ridge = [0.5, 0.8, 0.0, -1.3][coil as usize];
                    let twist = (x + y * 2) % 5 == 0;
                    let l = ridge + 0.7 - (u + 0.35).abs() * 1.7 - k * 0.5 - twist as i32 as f32 * 0.5;
                    im.set(x, y, tone(straw, l))
                }
            }
            // a loop to lift it by, and the way in
            im.ell(11.5, 2.0, 2.0, 1.6, tone(straw, -1.2));
            im.ell(11.2, 1.6, 1.6, 1.0, tone(straw, 1.4));
            im.ell(11.5, 21.5, 3.4, 3.0, tone(straw, 1.5));
            im.ell(11.5, 22.0, 2.4, 2.3, rgb(0x36241c));
            im.rect(8, 24, 8, 2, tone(oak, 1.9));
            im.rect(8, 26, 8, 1, tone(oak, -0.8));
            for (x, y) in [(1 + o * 2, 7), (20 - o, 13), (9 + o * 2, 23)] {
                im.rect(x, y, 2, 1, rgb(0xffd840));
                im.set(x + 1, y, rgb(0x2a2030));
                im.set(x, y - 1, rgb(0xf4f8f8))
            }
        }
        "sprinkler_row" => {
            // a pipe laid along the row, clamped to the ground, with three roses standing up from it
            let r = ramp(0xb87448);
            for (y, c) in [(24, r[4]), (25, r[3]), (26, r[2]), (27, r[1])] {
                im.rect(0, y, 18, 1, c)
            }
            for x in [0, 6, 16] {
                im.rect(x, 23, 2, 6, rgb(0x6c767a));
                im.rect(x, 23, 2, 1, rgb(0xc8d0d2));
                im.rect(x, 28, 2, 1, rgb(0x4c5458))
            }
            for x in [4, 9, 14] {
                im.rect(x - 1, 17, 2, 8, r[2]);
                im.rect(x - 1, 17, 1, 8, r[4]);
                im.ell(x as f32, 17.2, 2.4, 1.5, r[1]);
                im.ell(x as f32, 16.2, 2.4, 1.5, rgb(0xd4dcdc));
                im.set(x - 1, 15, rgb(0x5c666a));
                im.set(x, 16, rgb(0x5c666a))
            }
        }
        "sprinkler_spin" => {
            let r = ramp(0xc8a048);
            let k = ramp(0x5c6468);
            for (x0, x1) in [(8.0, 3.0), (10.0, 15.0), (9.0, 9.0)] {
                im.thick(x0, 18.0, x1, 27.0, 0.8, k[2]);
                im.rect(x1 as i32 - 1, 27, 2, 1, k[1])
            }
            im.rect(8, 11, 3, 9, r[2]);
            im.rect(8, 11, 1, 9, r[4]);
            im.rect(10, 11, 1, 9, r[1]);
            // four arms going round
            let q = o as f32;
            for (dx, dy) in
                [(7.0 - q * 3.0, q * 1.6), (-7.0 + q * 3.0, -q * 1.6), (q * 5.0, -2.2 + q * 0.4), (-q * 5.0, 2.2 - q * 0.4)]
            {
                im.line(9, 11, (9.0 + dx) as i32, (11.0 + dy) as i32, r[1]);
                im.rect((9.0 + dx) as i32, (10.0 + dy) as i32, 2, 2, r[3])
            }
            im.ball(9.5, 10.5, 2.4, 2.0, 0xc8a048);
        }
        "sprinkler_feed" => {
            // a tub of compost with water led through it, and a rose either side to spread the tea
            im = Img::new(24, 30);
            for (s, c) in [(-1i32, [0xd4dcdcu32, 0xa4aeb2, 0x6c767a]), (1, [0xbcc6c8, 0x8c969a, 0x5c666a])] {
                let x = 12 + s * 9;
                im.line(12 + s * 5, 24, x, 24, rgb(c[2]));
                im.line(12 + s * 5, 23, x, 23, rgb(c[1]));
                im.rect(x - 1, 16, 2, 9, rgb(c[1]));
                im.rect(x - 1, 16, 1, 9, rgb(c[0]));
                im.ell(x as f32, 15.4, 2.6, 1.5, rgb(c[2]));
                im.ell(x as f32, 14.6, 2.6, 1.5, rgb(c[0]));
                im.set(x - 1, 14, rgb(0x5c666a));
                im.set(x, 15, rgb(0x5c666a))
            }
            drum(&mut im, 12, 29, 7, 13, 0x6e8c4c);
            for y in [18, 25] {
                hoop(&mut im, 5, y, 14, 1, 0x4c5a48)
            }
            im.ell(12.0, 13.4, 7.0, 2.6, ramp(0x6e8c4c)[4]);
            im.ell(12.0, 13.6, 5.8, 1.9, rgb(0x54382a));
            for (x, y, c) in
                [(8, 13, 0x7c563cu32), (11, 14, 0x7c563c), (14, 13, 0x8a6448), (15, 14, 0x3e281e), (10, 12, 0x3e281e)]
            {
                im.set(x, y, rgb(c))
            }
            // a sprout has got going in it
            im.rect(12, 9, 1, 5, rgb(0x5c9444));
            im.ell(10.4, 8.8, 1.8, 1.2, rgb(0x8cc460));
            im.ell(14.4, 8.2, 1.8, 1.2, rgb(0x74b050));
            for (x, y) in [(12, 21), (11, 22), (12, 22), (13, 22), (11, 23), (12, 23), (13, 23), (12, 24)] {
                im.set(x - 1, y, rgb(0xe4e4bc))
            }
        }
        "sprinkler_tower" => {
            im = Img::new(26, 50);
            let w = ramp(0xa07850);
            // a raised tank on braced legs
            for (x0, x1) in [(7, 3), (18, 22)] {
                im.line(x0, 22, x1, 47, w[3]);
                im.line(x0 + 1, 22, x1 + 1, 47, w[1])
            }
            im.rect(12, 24, 2, 23, rgb(0x8c9498));
            im.rect(12, 24, 1, 23, rgb(0xc4ccd0));
            for (y, a, b) in [(30, 6, 20), (39, 4, 22)] {
                im.rect(a, y, b - a, 2, w[2]);
                im.rect(a, y, b - a, 1, w[3])
            }
            im.line(6, 38, 19, 32, w[1]);
            im.line(19, 38, 6, 32, w[2]);
            drum(&mut im, 13, 25, 9, 12, 0x5a9a90);
            for y in [14, 21] {
                im.rect(4, y, 18, 1, rgb(0x3c5c5c))
            }
            im.rect(6, 15, 1, 5, rgb(0xb8e0d8));
            im.poly(&[(3.0, 12.0), (13.0, 5.0), (23.0, 12.0)], w[2]);
            im.poly(&[(13.0, 5.0), (23.0, 12.0), (15.0, 12.0)], w[1]);
            im.line(4, 11, 13, 5, w[4]);
            im.rect(12, 2, 2, 4, rgb(0xc8a048));
            im.rect(8 + o, 1, 10 - o * 2, 2, rgb(0xd8b458));
            im.set(8 + o, 0, rgb(0xf0e0a0));
            im.set(17 - o, 0, rgb(0xf0e0a0));
        }
        "sprinkler" | "sprinkler2" | "sprinkler3" => {
            // a stout riser on a round foot, with a wide pierced rose you look down on
            im = Img::new(20, 30);
            let c = match id {
                "sprinkler" => 0xb87448,
                "sprinkler2" => 0xa4acb8,
                _ => 0x5cb4a4,
            };
            let r = ramp(c);
            im.ell(10.0, 26.6, 6.6, 2.5, r[0]);
            im.ell(10.0, 25.6, 6.6, 2.5, r[2]);
            im.ell(9.6, 25.2, 5.4, 1.8, r[3]);
            let top = match id {
                "sprinkler" => 13,
                "sprinkler2" => 14,
                _ => 14,
            };
            im.rect(8, top, 4, 26 - top, r[2]);
            im.rect(8, top, 1, 26 - top, r[4]);
            im.rect(11, top, 1, 26 - top, r[0]);
            im.rect(7, 22, 6, 2, r[1]);
            im.rect(7, 22, 5, 1, r[3]);
            let mut rose = |x: f32, y: f32, rx: f32| {
                let ry = rx * 0.42;
                im.ell(x, y + 2.0, rx * 0.8, ry * 0.9, r[0]);
                im.ell(x, y + 1.0, rx, ry, r[1]);
                im.ell(x, y, rx, ry, r[3]);
                im.ell(x - 0.4, y - 0.3, rx * 0.72, ry * 0.66, r[4]);
                for k in 0..(rx * 1.4) as i32 {
                    let a = k as f32 * TAU / (rx * 1.4).floor() + 0.4;
                    im.set((x + a.cos() * rx * 0.6) as i32, (y + a.sin() * ry * 0.6) as i32, r[0])
                }
                im.set(x as i32, y as i32, r[1])
            };
            rose(10.0, top as f32, if id == "sprinkler" { 5.6 } else { 7.2 });
            if id != "sprinkler" {
                rose(10.0, top as f32 - 4.6, 3.8)
            }
            if id == "sprinkler3" {
                // a splinter of glimmer keeps it going
                im.poly(&[(10.0, 1.0), (12.5, 5.0), (10.0, 9.0), (7.5, 5.0)], rgb(0xa8f4e4));
                im.poly(&[(10.0, 1.0), (12.5, 5.0), (10.0, 9.0)], rgb(0x58c8b8));
                im.set(9, 4, rgb(0xffffff))
            }
        }
        "scarecrow" => {
            // an old coat stuffed with straw, a sack for a head, and a hat you look down on
            im = Img::new(28, 42);
            let (coat, straw, sack) = (rgb(0x6c7c64), rgb(0xdcb860), rgb(0xd8bc90));
            let post = rgb(0x8a6040);
            for y in 28..41 {
                for x in 0..3 {
                    im.set(12 + x, y, tone(post, 0.9 - x as f32 * 1.0 - (y < 32) as i32 as f32))
                }
            }
            im.rect(2, 19, 24, 2, tone(post, -0.4));
            // sleeves hang from the crosspiece, their undersides in shade, straw poking from the cuffs
            for x in 4..24 {
                let far = (x as f32 - 13.5).abs() - 5.0;
                let sag = (far.max(0.0) * 0.5) as i32;
                let deep = if far > 0.0 { 6 } else { 5 };
                for y in 0..deep {
                    let fold = (x * 2 + y) % 7 == 0 && y > 1;
                    let l = 1.0 - y as f32 * 0.42 - (x > 17) as i32 as f32 * 0.5 - fold as i32 as f32 * 0.8;
                    im.set(x, 17 + sag + y, tone(coat, l))
                }
            }
            for (x, d) in [(3, -1), (24, 1)] {
                for k in 0..5 {
                    let (dx, l) = ([1, 2, 1, 2, 0][k as usize], [1.4, 0.4, -0.4, 0.6, -1.2][k as usize]);
                    im.line(x, 20 + k, x + d * dx, 21 + k + dx / 2, tone(straw, l - (d > 0) as i32 as f32 * 0.4))
                }
            }
            // the coat: round-bodied, drawn in with a rope and ragged at the hem
            for y in 18..36 {
                let half = if y < 27 { 5.6 - (y - 18) as f32 * 0.1 } else { 4.8 + (y - 27) as f32 * 0.32 };
                for x in 0..28 {
                    let u = (x as f32 - 13.5) / half;
                    if u.abs() > 1.0 || y > 32 + (hash(x / 2, 5, 9) % 4) as i32 {
                        continue;
                    }
                    let fold = y > 27 && (x == 10 || x == 14 || x == 17);
                    let l = 0.9 - (u + 0.35).max(0.0) * 1.6 - (y - 18) as f32 * 0.03 - fold as i32 as f32 * 0.9;
                    im.set(x, y, tone(coat, l))
                }
            }
            // where it buttons over, with a patch and two odd buttons
            for y in 20..33 {
                im.over(14, y, tone(coat, -1.7))
            }
            im.set(12, 22, rgb(0xe8d8a8));
            im.set(12, 25, rgb(0xb8584c));
            im.rect(9, 29, 4, 4, rgb(0xa86c4c));
            im.rect(9, 29, 4, 1, rgb(0xc88c68));
            for (x, y) in [(8, 30), (13, 31), (10, 33)] {
                im.set(x, y, rgb(0xe8d8a8))
            }
            for x in 9..19 {
                im.set(x, 26 + ((x - 9) * (18 - x) / 14), tone(straw, 0.6 - (x > 14) as i32 as f32 * 1.4))
            }
            im.line(12, 28, 11, 30, tone(straw, -0.8));
            // straw at the hem
            for (x, y) in [(10, 35), (13, 34), (16, 35), (18, 34)] {
                im.line(x, y - 1, x + (x % 3) - 1, y + 2, tone(straw, if x < 14 { 0.8 } else { -0.7 }))
            }
            // the sack, gathered at the neck by a scarf
            im.ball(13.5, 12.0, 5.4, 5.2, 0xd8bc90);
            for (x, y) in [(9, 14), (17, 14), (13, 13)] {
                im.over(x, y, tone(sack, -0.9))
            }
            im.rect(10, 12, 2, 2, rgb(0x3a2c2c));
            im.rect(15, 12, 2, 2, rgb(0x3a2c2c));
            im.set(10, 12, rgb(0xa89888));
            im.set(15, 12, rgb(0xa89888));
            for x in 0..5 {
                im.set(11 + x, 15 + (x > 0 && x < 4) as i32, rgb(0x7a4c3c))
            }
            for x in 0..9 {
                let d = x * (8 - x) / 8;
                im.rect(9 + x, 16 + d, 1, 2, tone(rgb(0xb0564a), 1.0 - x as f32 * 0.28))
            }
            im.poly(&[(14.0, 18.0), (18.0, 19.0), (15.0, 23.0)], rgb(0x94443c));
            // tufts under the brim
            for (x, d) in [(8, -1), (9, 0), (18, 0), (19, 1)] {
                im.line(x, 9, x + d, 12, tone(straw, if x < 13 { 0.5 } else { -0.8 }))
            }
            // a hat goes on a head, so it goes on last and sits a little back
            let body = im;
            im = Img::new(30, 45);
            im.blit(&body, 1, 3);
            let mut hat = Img::new(28, 12);
            // the hat: a wide brim drooping to one side, and a dented crown
            hat.ell(13.8, 8.0, 10.0, 3.6, tone(rgb(0x9c7844), -1.4));
            hat.ell(13.4, 7.0, 10.0, 3.4, tone(rgb(0x9c7844), 0.7));
            hat.ell(12.0, 6.4, 7.6, 2.2, tone(rgb(0x9c7844), 1.5));
            for y in 0..8 {
                for x in 0..11 {
                    let k = (x as f32 - 5.0) / (3.6 + y as f32 * 0.26);
                    if k.abs() <= 1.0 && y as f32 <= 7.6 - k * k * 1.6 {
                        let l = if y > 4 { -0.2 } else { 1.0 } - (k + 0.4).max(0.0) * 1.3;
                        hat.set(8 + x, y, tone(rgb(if y == 5 || y == 6 { 0x8c4a40 } else { 0x9c7844 }), l))
                    }
                }
            }
            hat.rect(12, 0, 3, 2, tone(rgb(0x9c7844), -0.8));
            // a crow's feather in the band
            hat.line(17, 5, 20, 1, rgb(0x4c545c));
            hat.line(18, 5, 21, 2, rgb(0x34383e));
            im.blit(&hat, 1, 1)
        }
        "torch" => {
            // a stake with pitch-soaked rag bound to its head, in an iron ring
            let f = o as f32;
            im.ell(9.5, 27.0, 4.0, 1.7, rgb(0x6a4a34));
            im.ell(9.2, 26.5, 2.8, 1.0, rgb(0x8c6648));
            im.rect(8, 14, 3, 13, rgb(0x8a5c3c));
            im.rect(8, 14, 1, 13, rgb(0xb48458));
            im.rect(10, 14, 1, 13, rgb(0x643f2c));
            im.rect(7, 11, 5, 5, rgb(0xc4a478));
            im.rect(7, 11, 2, 5, rgb(0xe4caa0));
            im.line(7, 14, 11, 12, rgb(0x8c6c4c));
            im.rect(6, 15, 7, 2, rgb(0x4c4c54));
            im.rect(6, 15, 4, 1, rgb(0x8c8e98));
            im.blob(
                &[(9.5 + f, 0.6), (12.0, 4.6 + f), (13.4, 8.6), (11.6, 12.4), (7.4, 12.4), (5.6, 8.6), (7.2, 5.6 - f)],
                rgb(0xe4682c),
            );
            im.blob(&[(9.4 + f * 0.6, 3.6), (11.8, 8.4), (10.8, 12.0), (8.0, 12.0), (7.2, 8.6)], rgb(0xf8a83c));
            im.blob(&[(9.6, 7.0 + f * 0.6), (10.8, 10.4), (9.5, 12.2), (8.2, 10.4)], rgb(0xffeca0))
        }
        "lamp_post" => return prop("lamppost", 0, 0, frame, on, ""),
        "fence" => return fence(3, 0xb8804c),
        "white_fence" => return fence(3, WHITE_FENCE),
        "box_hedge" => return prop("hedge", 0, 0, 0, false, ""),
        "stone_path" | "wood_path" => {
            im = Img::new(16, 16);
            if id == "stone_path" {
                im.rect(0, 0, 16, 16, rgb(0x8a8c98));
                for (x, y, w, h) in [(0, 0, 9, 7), (10, 0, 6, 5), (0, 8, 5, 8), (6, 8, 10, 8), (10, 6, 6, 1)] {
                    beam(&mut im, x, y, w, h, 0xb0b4c0)
                }
            } else {
                for y in 0..4 {
                    beam(&mut im, 0, y * 4, 16, 4, if y % 2 == 0 { 0xb8804c } else { 0xc48c58 });
                    im.set(1, y * 4 + 2, rgb(0x5a3a28));
                    im.set(14, y * 4 + 2, rgb(0x5a3a28))
                }
            }
            return im;
        }
        "flower_pot" => {
            // a clay pot you look down into, planted up for the time of year
            im = Img::new(20, 30);
            let r = ramp(0xb8704c);
            for y in 0..11 {
                let half = 6.6 - y as f32 * 0.24;
                for x in 0..20 {
                    let u = (x as f32 + 0.5 - 10.0) / half;
                    if u.abs() <= 1.0 && y as f32 <= 10.6 - u * u * 1.8 {
                        im.set(x, 18 + y, tone(rgb(0xb8704c), 0.9 - (u + 0.4).abs() * 1.8))
                    }
                }
            }
            im.ell(10.0, 18.6, 8.0, 3.1, r[1]);
            im.ell(10.0, 17.2, 8.0, 3.1, r[3]);
            im.ell(10.0, 17.4, 6.6, 2.3, rgb(0x4a3024));
            let season = frame as usize % 4;
            let leaf = [0x5a9c48, 0x4c8c44, 0x7c8840, 0x4c7a5c][season];
            for (x, y, rx) in [(5.4, 15.0, 3.6), (14.6, 15.0, 3.6), (10.0, 14.0, 5.0), (7.4, 11.4, 3.4), (12.8, 11.2, 3.4)] {
                im.ball(x, y, rx, rx * 0.78, leaf)
            }
            let bloom: [u32; 2] =
                [[0xe87c98, 0xf8dce0], [0xf0c048, 0xf08850], [0xd8683c, 0xe8b048], [0xc83c40, 0xe4e8e0]][season];
            for (i, (x, y)) in [(4, 13), (15, 13), (10, 14), (7, 9), (13, 9), (10, 6)].into_iter().enumerate() {
                let c = rgb(bloom[i % 2]);
                if season == 3 {
                    // holly has berries, not flowers
                    im.rect(x, y, 2, 2, c);
                    im.set(x, y, tone(c, 1.8));
                    continue;
                }
                for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                    im.rect(x + dx, y + dy, 2, 2, tone(c, if dy > 0 { -0.8 } else { 0.4 }))
                }
                im.rect(x, y, 2, 2, rgb(0xfff0b0));
                im.set(x + 1, y + 1, rgb(0xd8a048))
            }
        }
        "garden_bench" => {
            // two slats to lean on, three to sit on, and a thin arm at either end
            im = Img::new(24, 24);
            let (w, seat) = (rgb(0x9a6a40), rgb(0xd0a066));
            for x in [3, 19] {
                im.rect(x, 1, 2, 11, tone(w, -1.2))
            }
            for y in [1, 6] {
                im.rect(1, y, 22, 3, tone(seat, -0.6));
                im.rect(1, y, 22, 1, tone(seat, 0.8));
                im.rect(1, y + 2, 22, 1, tone(seat, -2.0))
            }
            for x in [2, 20] {
                im.rect(x, 17, 2, 6, tone(w, -0.6));
                im.rect(x + 1, 17, 1, 6, tone(w, -1.8))
            }
            for y in 0..3 {
                im.rect(1, 11 + y * 2, 22, 1, tone(seat, 1.2));
                im.rect(1, 12 + y * 2, 22, 1, tone(seat, -1.2))
            }
            im.rect(1, 17, 22, 1, tone(w, -1.6));
            for x in [0, 22] {
                im.rect(x, 7, 2, 1, tone(seat, 1.6));
                im.rect(x, 8, 2, 7, tone(w, 1.0));
                im.rect(x, 14, 2, 3, tone(w, -1.0))
            }
        }
        "moth_statue" => {
            im = Img::new(26, 38);
            drum(&mut im, 13, 36, 9, 6, 0xc4b494);
            moth(&mut im, 13.0, 17.0, 0.5, on)
        }
        // these have a drawing for each season, and up to sixty-four for their movement
        _ => {
            return super::garden::draw(id, frame as usize % 4, frame / 4, on).unwrap_or_else(|| {
                im.ball(9.0, 20.0, 7.0, 7.0, 0xff00ff);
                im
            })
        }
    }
    im.outline();
    im
}
