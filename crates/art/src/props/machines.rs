//! Everything the player can build and set down.
use super::*;

/// Placeable machines and decor. `frame` animates while working.
pub fn machine(id: &str, frame: u8, on: bool) -> Img {
    let mut im = Img::new(18, 30);
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    match id {
        "chest" => {
            beam(&mut im, 1, 17, 16, 11, 0xb07840);
            im.rect(1, 12, 16, 6, ramp(0xc88c50)[2]);
            im.rect(1, 12, 16, 1, ramp(0xc88c50)[4]);
            im.rect(1, 17, 16, 1, rgb(0x5a3420));
            for x in [3, 13] {
                im.rect(x, 12, 2, 16, rgb(0x8a8898));
                im.rect(x, 12, 2, 1, rgb(0xd0cede))
            }
            im.rect(7, 16, 4, 4, rgb(0xf0c848));
            im.rect(8, 18, 2, 1, rgb(0x6a4420))
        }
        "furnace" => {
            for y in 0..18 {
                for x in 0..16 {
                    let v = hf((x + y / 4 % 2 * 3) / 5, y / 4, 4);
                    let r = ramp(0x8a8c98);
                    im.set(
                        1 + x,
                        10 + y,
                        if y % 4 == 3 || (x + y / 4 % 2 * 3) % 5 == 4 {
                            r[1]
                        } else if v > 0.6 {
                            r[3]
                        } else {
                            r[2]
                        },
                    )
                }
            }
            im.rect(3, 6, 12, 4, rgb(0x7a7888));
            im.rect(3, 6, 12, 1, rgb(0xb8b4c4));
            im.rect(6, 3, 6, 3, rgb(0x5a5868));
            im.rect(5, 18, 8, 8, rgb(0x2a1c24));
            im.rect(5, 17, 8, 1, rgb(0x5a5868));
            if on {
                im.rect(6, 21 - o, 6, 5 + o, rgb(0xf06828));
                im.rect(7, 22, 4, 4, rgb(0xffc040));
                im.rect(8 + o, 23, 1, 3, rgb(0xfff4b0))
            }
        }
        "preserves" => {
            im.ball(9.0, 20.0, 7.5, 8.0, 0xb06848);
            im.rect(4, 10, 10, 3, rgb(0xf0d8a8));
            im.rect(4, 12, 10, 1, rgb(0xb89868));
            im.rect(6, 17, 6, 5, rgb(0xfff0d0));
            im.ball(9.0, 19.5, 1.8, 1.6, 0xd83848);
            if on {
                im.rect(6 + o * 4, 7, 2, 2, rgb(0xffffff))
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
        "cheese_press" => {
            // a screw press: two posts, a capstan and a round of cheese under the plate
            beam(&mut im, 1, 24, 16, 5, 0x7a5438);
            beam(&mut im, 2, 9, 3, 16, 0x9a6c44);
            beam(&mut im, 13, 9, 3, 16, 0x9a6c44);
            beam(&mut im, 1, 7, 16, 4, 0xa87848);
            let d = if on { o } else { 0 };
            for y in 2..16 + d {
                im.rect(8, y, 2, 1, rgb(if y % 2 == 0 { 0xc8c4d0 } else { 0x7a7888 }))
            }
            im.rect(4 + o * d, 2, 10, 2, rgb(0x5a5868));
            im.rect(4 + o * d, 2, 10, 1, rgb(0xa8a4b4));
            drum(&mut im, 9, 24, 5, 5, 0xe8bc50);
            im.ell(9.0, 18.6, 5.0, 1.8, rgb(0xf8dc88));
            im.rect(4, 16 + d, 10, 2, rgb(0x8a6a50));
            im.rect(4, 16 + d, 10, 1, rgb(0xc89c70));
            im.rect(1, 24, 16, 1, w[4]);
        }
        "mayo_maker" => {
            // a stoneware churn with a crank, and a jar waiting beside it
            drum(&mut im, 8, 28, 6, 13, 0xe0d8c8);
            im.rect(2, 18, 12, 2, rgb(0x6a90a4));
            im.rect(12, 18, 2, 2, rgb(0x4c7084));
            im.ell(8.0, 14.5, 6.0, 2.4, ramp(0xa87848)[3]);
            im.ell(8.0, 14.3, 4.6, 1.6, ramp(0xa87848)[2]);
            im.rect(7, 6, 2, 8, rgb(0x8a8898));
            im.rect(7, 6, 1, 8, rgb(0xc8c4d0));
            im.thick(8.0, 6.0, 14.0, 6.0 + o as f32 * on as i32 as f32 * 2.0, 0.8, rgb(0x8a8898));
            im.ball(14.5, 5.0 + (o * on as i32 * 2) as f32, 1.8, 2.0, 0xb85c48);
            im.rect(12, 21, 5, 8, rgb(0xfff4d8));
            im.rect(12, 21, 1, 8, rgb(0xffffff));
            im.rect(16, 21, 1, 8, rgb(0xd8c8a0));
            im.rect(12, 20, 5, 2, rgb(0xc89c50));
        }
        "mill" => {
            // two millstones, the top one turning, flour spilling from a spout into a sack
            drum(&mut im, 9, 28, 8, 5, 0x9a6c44);
            drum(&mut im, 9, 23, 7, 4, 0x9c9894);
            let d = o * on as i32;
            drum(&mut im, 9, 18, 7, 4, 0xb8b2a8);
            im.ell(9.0, 13.5, 7.0, 2.8, rgb(0xd0cac0));
            for k in 0..4 {
                let a = k as f32 * FRAC_PI_2 + d as f32 * 0.7;
                im.line(9, 13, (9.0 + a.cos() * 6.0) as i32, (13.4 + a.sin() * 2.2) as i32, rgb(0x9a948c))
            }
            im.ell(9.0, 13.4, 1.8, 1.0, rgb(0x3a3034));
            im.thick(14.0, 13.0, 14.0 - d as f32, 6.0, 0.8, w[3]);
            im.poly(&[(5.0, 5.0), (12.0, 5.0), (10.0, 10.0), (7.0, 10.0)], w[2]);
            im.rect(5, 4, 8, 2, rgb(0xe8c868));
            im.rect(7, 23, 4, 4, rgb(0xfff8ec));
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
            beam(&mut im, 1, 5, 3, 23, WOOD);
            beam(&mut im, 14, 5, 3, 23, WOOD);
            beam(&mut im, 1, 4, 16, 3, WOOD);
            beam(&mut im, 1, 22, 16, 3, WOOD);
            for x in 4..14 {
                im.rect(x, 7, 1, 15, rgb(if x % 2 == 0 { 0xf4ecf8 } else { 0xc8b8e0 }))
            }
            im.rect(4, 15, 10, 7, rgb(0xb8a0e0));
            for x in 4..14 {
                if (x / 2) % 2 == 0 {
                    im.rect(x, 17, 1, 2, rgb(0xf0c0e0))
                }
            }
            if on {
                im.rect(5 + o * 5, 13, 4, 2, w[4])
            }
        }
        "bee_house" => {
            beam(&mut im, 3, 24, 2, 4, 0x7a5438);
            beam(&mut im, 13, 24, 2, 4, 0x7a5438);
            beam(&mut im, 2, 15, 14, 5, 0xf0c050);
            beam(&mut im, 2, 20, 14, 5, 0xe8b440);
            im.poly(&[(0.0, 15.0), (3.0, 9.0), (15.0, 9.0), (18.0, 15.0)], ramp(0xa87038)[2]);
            im.rect(3, 9, 12, 1, ramp(0xa87038)[4]);
            im.rect(6, 22, 6, 1, rgb(0x3a2430));
            im.rect(7, 17, 4, 1, rgb(0x3a2430));
            for (x, y) in [(3 + o * 2, 6), (14 - o, 12)] {
                im.rect(x, y, 2, 1, rgb(0xffd840));
                im.set(x + 1, y, rgb(0x2a2030))
            }
        }
        "sprinkler_row" => {
            // a pipe along the row, with a jet every few inches
            let r = ramp(0xb87448);
            for x in [2, 14] {
                im.rect(x, 24, 2, 4, rgb(0x6a5a50));
                im.rect(x, 24, 1, 4, rgb(0x8a7868))
            }
            im.rect(0, 21, 18, 4, r[2]);
            im.rect(0, 21, 18, 1, r[4]);
            im.rect(0, 24, 18, 1, r[1]);
            for x in [0, 5, 11, 16] {
                im.rect(x, 20, 2, 6, r[3]);
                im.rect(x + 1, 20, 1, 6, r[1])
            }
            for x in [2, 8, 14] {
                im.rect(x, 18, 2, 3, rgb(0x9aa4a8));
                im.set(x, 18, rgb(0xe0e8e8))
            }
            im.ell(9.0, 18.5, 0.1, 0.1, 0);
            for (x, y) in [(8, 26), (9, 26), (7, 27), (10, 27), (8, 28), (9, 28)] {
                im.set(x, y, rgb(0xb84c3c))
            }
            im.set(8, 27, rgb(0xe88868));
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
            let r = ramp(0xacb4c0);
            let g = ramp(0x6e8c4c);
            drum(&mut im, 9, 28, 6, 3, 0xacb4c0);
            im.rect(8, 17, 3, 8, r[2]);
            im.rect(8, 17, 1, 8, r[4]);
            // the hopper of compost on top, with a leaf painted on it
            im.rect(4, 9, 11, 8, g[2]);
            im.rect(4, 9, 2, 8, g[3]);
            im.rect(13, 9, 2, 8, g[1]);
            im.rect(4, 15, 11, 1, g[1]);
            im.poly(&[(5.0, 17.0), (14.0, 17.0), (11.0, 20.0), (8.0, 20.0)], g[1]);
            im.ell(9.5, 9.0, 5.6, 1.8, g[3]);
            im.ell(9.5, 9.0, 4.2, 1.1, rgb(0x5c4030));
            for (x, y) in [(9, 11), (8, 12), (9, 12), (10, 12), (8, 13), (9, 13), (9, 14)] {
                im.set(x, y, rgb(0xe8e4c0))
            }
            for s in [-1i32, 1] {
                im.line(9 + s, 22, 9 + s * 6, 20, r[2]);
                im.ell((9 + s * 6) as f32 + 0.5, 19.6, 1.6, 1.6, r[if s < 0 { 3 } else { 1 }])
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
            let c = match id {
                "sprinkler" => 0xb87448,
                "sprinkler2" => 0xacb4c0,
                _ => 0x5cbcac,
            };
            let r = ramp(c);
            drum(&mut im, 9, 28, 6, 3, c);
            im.ell(9.0, 25.4, 5.6, 2.0, r[3]);
            im.rect(7, 17, 4, 8, r[2]);
            im.rect(7, 17, 1, 8, r[4]);
            im.rect(10, 17, 1, 8, r[1]);
            im.rect(6, 21, 6, 2, r[1]);
            im.rect(6, 21, 6, 1, r[3]);
            for s in [-1i32, 1] {
                im.thick(9.0, 17.0, (9 + s * 5) as f32, 15.0, 1.0, r[2]);
                im.ell((9 + s * 6) as f32, 14.4, 1.8, 1.8, r[if s < 0 { 3 } else { 1 }]);
                im.rect(8 + s * 6, 13, 1, 1, rgb(0xd8f0f4))
            }
            im.ball(9.0, 15.0, 2.6, 2.4, c);
            im.set(8, 13, rgb(0xffffff));
            if id == "sprinkler3" {
                im.rect(8, 10, 2, 3, r[4])
            }
        }
        "scarecrow" => {
            im = Img::new(24, 40);
            beam(&mut im, 11, 14, 2, 25, 0x9a6c44);
            beam(&mut im, 2, 18, 20, 2, 0x9a6c44);
            im.poly(&[(5.0, 16.0), (19.0, 16.0), (18.0, 30.0), (6.0, 30.0)], rgb(0xc05838));
            for y in [19, 24, 29] {
                im.rect(6, y, 12, 1, rgb(0xe8a060))
            }
            for x in [8, 14] {
                im.rect(x, 16, 1, 14, rgb(0x8a3a28))
            }
            for x in [1, 2, 21, 22] {
                im.rect(x, 17 + x % 2, 1, 5, rgb(0xf0d070))
            }
            im.ball(12.0, 10.0, 5.0, 5.0, 0xe8d0a0);
            im.set(10, 10, rgb(0x2a2030));
            im.set(14, 10, rgb(0x2a2030));
            im.rect(10, 12, 5, 1, rgb(0x7a4a3a));
            im.ell(12.0, 6.5, 8.0, 2.2, rgb(0xe0bc50));
            im.ball(12.0, 4.5, 4.4, 3.8, 0xe0bc50);
            im.rect(8, 6, 9, 1, rgb(0xa03c38))
        }
        "torch" => {
            beam(&mut im, 8, 14, 3, 14, 0xa87040);
            im.rect(7, 12, 5, 3, rgb(0x5a4a50));
            let f = o as f32;
            im.blob(&[(9.5, 1.0 + f), (12.5, 7.0), (12.0, 11.0), (9.5, 13.0), (7.0, 11.0), (6.5, 7.0 + f)], rgb(0xf07828));
            im.blob(&[(9.5 + f, 5.0), (11.0, 9.0), (9.5, 12.0), (8.0, 9.0)], rgb(0xffd860))
        }
        "lamp_post" => return prop("lamppost", 0, 0, frame, on, ""),
        "fence" => return fence(3, 0xb8804c),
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
            im.poly(&[(3.0, 18.0), (15.0, 18.0), (13.0, 28.0), (5.0, 28.0)], ramp(0xc87850)[2]);
            im.rect(2, 17, 14, 3, ramp(0xc87850)[3]);
            im.rect(11, 20, 3, 7, ramp(0xc87850)[1]);
            for (x, y) in [(5.0, 13.0), (9.0, 11.0), (13.0, 13.0)] {
                im.ball(x, y + 2.0, 3.4, 3.0, 0x5aae48);
                im.ball(x, y, 2.4, 2.2, [0xf07090, 0xffd850, 0xf08838, 0xe8f4ff][frame as usize % 4]);
                im.set(x as i32, y as i32, rgb(0xfff4c0))
            }
        }
        "garden_bench" => return prop("bench", 0, 0, 0, false, ""),
        "moth_statue" => {
            im = Img::new(26, 38);
            drum(&mut im, 13, 36, 9, 6, 0xc4b494);
            moth(&mut im, 13.0, 17.0, 0.5, on)
        }
        _ => im.ball(9.0, 20.0, 7.0, 7.0, 0xff00ff),
    }
    im.outline();
    im
}
