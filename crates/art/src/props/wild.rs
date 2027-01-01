//! Woods, shrines and the way into the mountain.
use super::*;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, season, frame, lit, .. } = ask;
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    let mut im;
    let mut snowy = season == 3;
    let glow = rgb(if lit { 0xffe890 } else { 0xc8d8d8 });
    match kind {
        "vesper_shrine" => {
            im = Img::new(56, 72);
            drum(&mut im, 28, 69, 22, 6, 0xa89c8c);
            drum(&mut im, 28, 62, 15, 8, 0xcabb9c);
            im.rect(24, 57, 9, 5, rgb(0x8a6430));
            im.rect(24, 57, 9, 1, rgb(0xe8c070));
            for y in [59, 60] {
                im.rect(26, y, 5, 1, rgb(if y == 59 { 0xc89848 } else { 0xb08038 }))
            }
            for i in 0..12 {
                let (x, y) = (8 + (hash(i, 1, 4) % 40) as i32, 60 + (hash(i, 2, 4) % 10) as i32);
                im.over(x, y, rgb(0x78a860));
                im.over(x + 1, y, rgb(0x5a8c50))
            }
            moth(&mut im, 28.0, 30.0, 1.0, lit)
        }
        "campfire" => {
            im = Img::new(24, 26);
            for a in 0..7 {
                let a = a as f32 * 0.9;
                im.ball(12.0 + a.cos() * 8.0, 20.0 + a.sin() * 3.6, 2.4, 2.0, 0x9a98a8)
            }
            im.thick(6.0, 21.0, 17.0, 17.0, 1.4, w[2]);
            im.thick(7.0, 17.0, 18.0, 21.0, 1.4, w[1]);
            if lit {
                let f = o as f32;
                im.blob(&[(12.0, 3.0 + f), (17.0, 12.0), (15.0, 18.0), (9.0, 18.0), (7.0, 11.0 - f)], rgb(0xf08030));
                im.blob(&[(12.0, 8.0 - f), (14.5, 14.0), (13.0, 18.0), (10.5, 18.0), (9.5, 13.0)], rgb(0xffe070))
            }
        }
        // the camp by the river: brambles until there is one
        "camp_fire" | "camp_seat" | "camp_line" if var == 0 => {
            if kind == "camp_line" {
                im = Img::new(50, 26);
                for (k, x) in [0, 12, 24].into_iter().enumerate() {
                    im.blit(&draw(&Ask { kind: "bush", var: k as u32 * 7 + 2, ..*ask })?, x, 1)
                }
                return Some(im);
            }
            return draw(&Ask { kind: "bush", var: if kind == "camp_fire" { 5 } else { 11 }, ..*ask });
        }
        "camp_fire" => {
            // the kettle hangs over it from three sticks
            im = Img::new(28, 38);
            im.blit(&draw(&Ask { kind: "campfire", season: 0, ..*ask })?, 2, 12);
            for (x0, x1) in [(3, 13), (25, 15), (14, 14)] {
                im.line(x0, if x0 == 14 { 24 } else { 35 }, x1, 2, rgb(0x7c5c40));
                im.line(x0 + 1, if x0 == 14 { 24 } else { 35 }, x1 + 1, 2, rgb(0x54402f))
            }
            im.line(14, 4, 14, 12, rgb(0x3c3a42));
            im.ball(14.0, 16.0, 4.6, 3.8, 0x5c6468);
            im.rect(12, 11, 5, 1, rgb(0x34363c));
            im.line(18, 16, 21, 13, rgb(0x5c6468));
            snowy = false
        }
        "camp_seat" => {
            // a folding stool with a sketchbook on it
            im = Img::new(18, 20);
            for (a, b) in [(3, 14), (14, 3)] {
                im.thick(a as f32, 18.0, b as f32, 8.0, 0.9, w[1])
            }
            im.rect(2, 7, 14, 3, rgb(0xa85c48));
            im.rect(2, 7, 14, 1, rgb(0xcc8068));
            im.poly(&[(4.0, 5.0), (12.0, 4.0), (14.0, 7.0), (5.0, 8.0)], rgb(0xf4ecd8));
            im.line(7, 6, 11, 6, rgb(0x6c5c50))
        }
        "camp_line" => {
            // both shirts
            im = Img::new(50, 34);
            for x in [2, 46] {
                im.rect(x, 4, 2, 29, w[2]);
                im.rect(x, 4, 1, 29, w[3])
            }
            for x in 3..47 {
                let y = 6 + ((x - 25) * (x - 25) - 484) / -150;
                im.set(x, y, rgb(0xe8dcc0))
            }
            for (x, c) in [(9, 0xc8a868u32), (27, 0x8a9c84)] {
                let r = ramp(c);
                let y = 9 + (frame as i32 % 2);
                im.rect(x, y, 13, 4, r[3]);
                im.rect(x + 2, y, 9, 14, r[2]);
                im.rect(x + 2, y, 2, 14, r[3]);
                im.rect(x + 9, y, 2, 14, r[1]);
                im.rect(x + 5, y, 3, 2, r[0])
            }
        }
        "wildflowers" => {
            im = Img::new(18, 20);
            blossom(&mut im, 1, 5, 16, 11, season, var);
            if snowy {
                return Some(grass(var as u8 % 4, 3));
            }
        }
        "tallgrass" | "beachgrass" => {
            im = Img::new(18, 22);
            let g = ramp(if kind == "beachgrass" { 0xb8b860 } else { [0x70b848, 0x54a040, 0xc09840, 0xa8a898][season] });
            for i in 0..13 {
                let x = 2 + i + (hash(i, 1, var) % 2) as i32;
                let ht = 8 + (hash(i, 2, var) % 10) as i32 - ((i - 6).abs() / 2);
                let l = (i - 6) / 2 + (hash(i, 3, var) % 3) as i32 - 1;
                im.line(x, 21, x + l / 2, 21 - ht / 2, g[1]);
                im.line(x + l / 2, 21 - ht / 2, x + l, 21 - ht, g[2 + (hash(i, 4, var) % 2) as usize]);
                if hash(i, 5, var) % 4 == 0 {
                    im.rect(x + l, 20 - ht, 1, 3, g[4])
                }
            }
            if snowy {
                snow(&mut im, 3)
            }
            return Some(im);
        }
        "fern" => {
            im = Img::new(24, 18);
            let g = ramp([0x4f9a50, 0x3f8a48, 0x9a8840, 0x8a9a90][season]);
            // fronds arch up and over from the middle, with leaflets that shorten towards the tip
            for (tx, ty, c) in [
                (-5.0f32, -12.0f32, 1usize),
                (5.0, -12.0, 1),
                (-9.0, -9.0, 1),
                (9.0, -9.0, 1),
                (-11.0, -3.0, 2),
                (11.0, -3.0, 2),
                (-6.0, 0.5, 2),
                (6.0, 0.5, 2),
            ] {
                for s in 0..=14 {
                    let u = s as f32 / 14.0;
                    let up = (u * std::f32::consts::PI).sin() * 4.0;
                    let (x, y) = ((12.0 + tx * u) as i32, (15.0 + ty * u - up) as i32);
                    let l = ((1.0 - u) * 3.2) as i32;
                    if s % 2 == 1 {
                        im.rect(x, y + 1, 1, l, g[c - 1]);
                        im.rect(x, y - l / 2, 1, l / 2 + 1, g[c])
                    }
                    im.set(x, y, g[c + 1])
                }
            }
            return Some(im.outlined());
        }
        "shrooms" => {
            im = Img::new(18, 18);
            for (x, y, s, c) in [(5.0, 9.0, 3.4, 0xd85040u32), (12.0, 7.0, 4.2, 0xd85040), (9.0, 13.0, 2.4, 0xe88858)] {
                let c = if var % 2 == 0 { c } else { 0xb88858 };
                im.rect(x as i32 - 1, y as i32, 3, 6, rgb(0xf4ead8));
                im.set(x as i32 + 1, y as i32 + 3, rgb(0xc8b8a0));
                im.ell_with(x, y, s, s, |_, dy, _, _| {
                    if dy > 0.25 {
                        0
                    } else if dy < -0.5 {
                        tone(rgb(c), 0.9)
                    } else {
                        rgb(c)
                    }
                });
                im.set(x as i32 - 1, y as i32 - 2, rgb(0xfff4e8));
                im.set(x as i32 + 1, y as i32 - 1, rgb(0xfff4e8))
            }
        }
        "flowers" => {
            im = Img::new(16, 18);
            blossom(&mut im, 1, 6, 14, 9, season, var);
            snowy = false
        }
        // drawn with its own line, where it needs one
        "rail" => {
            im = fence(var as u8, 0xc8a078);
            if season == 3 {
                snow(&mut im, 2)
            }
            return Some(im);
        }
        "oaktree" | "birchtree" | "mapletree" | "bigtree" | "pinetree" | "ancienttree" => unreachable!("drawn as trees"),
        "bush" => {
            im = Img::new(26, 24);
            let c = [0x58a848, 0x3f8f40, 0xc07838, 0x6a8a78][season];
            foliage(
                &mut im,
                &[(7.0, 16.0, 6.5), (19.0, 16.0, 6.5), (13.0, 11.0, 8.0), (13.0, 17.0, 6.0)],
                c,
                var,
                (13.0, 13.0, 12.0, 10.0),
            );
            if season != 3 && var % 3 == 0 {
                for i in 0..5 {
                    let (x, y) = (5 + (hash(i, var as i32, 2) % 16) as i32, 7 + (hash(i, var as i32, 3) % 12) as i32);
                    im.rect(x, y, 2, 2, rgb([0xf8b0d0, 0x5a70e0, 0xd83840, 0][season]))
                }
            }
        }
        "flame_shrine" => {
            // a round stepped hearth, a carved stone with Vesper's moth at the back, and a bowl for each season round it
            im = Img::new(56, 66);
            let r = ramp(0x9a9688);
            drum(&mut im, 28, 65, 27, 5, 0x8e8a7e);
            drum(&mut im, 28, 58, 21, 5, 0x9e9a8c);
            for y in 3..50 {
                // shoulders a little uneven, wider at the foot
                let half = if y < 12 {
                    10.5 * (1.0 - ((12 - y) as f32 / 9.5).powi(2)).max(0.0).sqrt()
                } else {
                    10.5 + (y - 12) as f32 * 0.06
                };
                for x in (28.0 - half) as i32..=(28.0 + half) as i32 {
                    let u = (x as f32 - 28.0) / half.max(1.0);
                    let g = hash(x / 3, y / 3, 7) % 5;
                    let l = 0.9 - (u + 0.4) * 1.1 + [-0.5, -0.2, 0.0, 0.2, 0.5][g as usize] - (y as f32 - 20.0) * 0.012;
                    im.set(x, y, tone(r[2], l))
                }
            }
            // the moth, cut into the face
            let cut = if var & 15 != 0 { rgb(0xf4e2a4) } else { r[0] };
            for (x, y) in [(28, 14), (28, 28)] {
                im.line(28, 14, x, y, cut)
            }
            for d in [-1, 1] {
                im.line(28, 18, 28 + d * 7, 13, cut);
                im.line(28 + d * 7, 13, 28 + d * 7, 19, cut);
                im.line(28 + d * 7, 19, 28, 22, cut);
                im.line(28, 22, 28 + d * 5, 26, cut);
                im.line(28 + d * 5, 26, 28, 26, cut);
                im.set(28 + d * 5, 16, cut);
                im.line(28, 14, 28 + d * 3, 10, cut)
            }
            let m = ramp([0x6c9c50, 0x5c8c48, 0x98904c, 0x84988c][season]);
            for i in 0..46 {
                // moss keeps to the shoulders and the steps
                let (a, b) = ((hash(i, 1, 6) % 50) as i32, (hash(i, 2, 6) % 5) as i32);
                let (x, y) = if i % 3 == 0 { (19 + a % 10, 6 + b * 2) } else { (3 + a, 50 + b * 2 + i % 3) };
                im.over(x, y, m[2 + (i % 2) as usize]);
                im.over(x + 1, y, m[3]);
                im.over(x, y + 1, m[1])
            }
            for (i, (x, y)) in [(8, 51), (20, 57), (36, 57), (48, 51)].into_iter().enumerate() {
                let c = [0x68c858u32, 0x58b0e0, 0xf09040, 0xd8e4f0][i];
                let (fx, fy) = (x as f32, y as f32);
                im.rect(x - 2, y - 2, 5, 6, ramp(0x7c786e)[1]);
                im.rect(x - 2, y - 2, 2, 6, ramp(0x7c786e)[3]);
                im.ell(fx, fy - 3.0, 6.0, 3.2, ramp(0x7c786e)[1]);
                im.ell(fx, fy - 4.0, 6.0, 2.6, ramp(0xa8a496)[4]);
                im.ell(fx, fy - 3.8, 4.4, 1.6, rgb(0x38343a));
                im.rect(x - 1, y - 2, 3, 1, rgb(c));
                if var >> i & 1 == 1 {
                    let f = if i % 2 == 0 { o } else { 1 - o } as f32;
                    im.blob(
                        &[
                            (fx + f, fy - 16.0),
                            (fx + 3.6, fy - 8.0),
                            (fx + 2.6, fy - 4.0),
                            (fx - 2.6, fy - 4.0),
                            (fx - 3.6, fy - 8.0 - f),
                        ],
                        rgb(c),
                    );
                    im.blob(&[(fx, fy - 11.0), (fx + 1.6, fy - 6.0), (fx, fy - 4.0), (fx - 1.6, fy - 6.0)], rgb(0xfffbe8))
                }
            }
        }
        "standing_stone" => {
            im = Img::new(20, 36);
            let r = ramp(0x8a9494);
            im.blob(&[(3.0, 34.0), (4.0, 12.0), (8.0, 3.0), (14.0, 5.0), (17.0, 16.0), (17.0, 34.0)], r[2]);
            for y in 0..36 {
                for x in 0..20 {
                    if im.on(x, y) {
                        let l = if x < 7 {
                            3
                        } else if x > 13 {
                            1
                        } else {
                            2
                        };
                        im.set(x, y, r[(l + (hash(x / 2, y / 3, var) % 3) as i32 - 1).clamp(0, 4) as usize])
                    }
                }
            }
            im.line(10, 12, 10, 22, glow);
            im.line(10, 14, 7, 11, glow);
            im.line(10, 17, 13, 14, glow);
            for x in 3..17 {
                if hash(x, 1, var) % 2 == 0 {
                    im.over(x, 31 + (x % 3), rgb(0x68a060))
                }
            }
        }
        "old_stump" => return Some(ground_obj("bigstump", 0, false, 0)),
        "mushring" => {
            im = Img::new(24, 20);
            for i in 0..7 {
                let a = i as f32 * 0.9;
                let (x, y) = (12.0 + a.cos() * 9.0, 12.0 + a.sin() * 5.0);
                im.rect(x as i32, y as i32, 2, 4, rgb(0xf4ead8));
                im.ell(x + 1.0, y, 2.8, 2.0, rgb([0xd84848, 0xe8a060, 0xb070c0][(var as usize + i) % 3]));
                im.set(x as i32, y as i32 - 1, rgb(0xfff8f0))
            }
        }
        "toadstool" => {
            // a few red caps together, never in quite the same company
            im = Img::new(18, 18);
            for (i, (x, y, s)) in [(6, 15, 3.6f32), (11, 16, 2.6), (13, 13, 2.2)].into_iter().enumerate() {
                if i == 2 && var % 3 == 0 {
                    continue;
                }
                let t = s as i32 * 2;
                im.rect(x - 1, y - t, 2, t, rgb(0xf0e6d0));
                im.set(x, y - 1, rgb(0xc8b898));
                let c = rgb(0xb8483c);
                im.ell(x as f32, (y - t) as f32, s, s * 0.72, c);
                im.ell(x as f32 - 0.6, (y - t) as f32 - 0.5, s * 0.7, s * 0.4, tone(c, 0.9));
                im.set(x - 1, y - t - 1, rgb(0xf8f0e0));
                im.set(x + 1, y - t, rgb(0xf8f0e0))
            }
        }
        "lilypad" => {
            im = Img::new(16, 14);
            let g = ramp(0x58a858);
            im.ell(8.0, 8.0, 6.5, 4.2, g[1]);
            im.ell(7.5, 7.4, 6.2, 3.8, g[2]);
            im.poly(&[(8.0, 7.0), (15.0, 5.0), (15.0, 9.0)], 0);
            im.line(3, 7, 7, 7, g[3]);
            if var % 2 == 0 && season != 3 {
                im.ball(6.0, 5.0, 2.6, 2.2, 0xf8b0d0);
                im.set(6, 4, rgb(0xffe880))
            }
            return Some(im);
        }
        "minecart" => {
            im = Img::new(36, 28);
            im.rect(0, 25, 36, 1, rgb(0xa8a6b8));
            for x in 0..6 {
                im.rect(x * 6 + 1, 26, 4, 2, w[1])
            }
            im.poly(&[(3.0, 8.0), (33.0, 8.0), (29.0, 22.0), (7.0, 22.0)], ramp(0x7a7888)[2]);
            im.rect(2, 7, 32, 2, ramp(0x7a7888)[4]);
            im.poly(&[(27.0, 8.0), (33.0, 8.0), (29.0, 22.0), (25.0, 22.0)], ramp(0x7a7888)[1]);
            for x in [11.0, 25.0] {
                im.ball(x, 22.5, 3.2, 3.2, 0x4a4858)
            }
            for (x, y, c) in [(9.0, 6.0, 0x9a98a8), (16.0, 4.0, 0xe07838), (23.0, 5.5, 0x9a98a8), (28.0, 6.5, 0xffd040)] {
                im.ball(x, y, 3.6, 3.2, c)
            }
        }
        "boulder" => {
            let mut b = rock(9, 0, 0);
            if var % 2 == 0 {
                b = b.flip()
            }
            if snowy {
                snow(&mut b, 5)
            }
            return Some(b);
        }
        "mineexit" => {
            im = Img::new(18, 34);
            im.rect(3, 0, 12, 33, rgb(0x1c1620));
            im.rect(5, 0, 8, 12, rgb(0x3a3444));
            im.rect(7, 0, 4, 6, rgb(0x6c6a78));
            for y in 0..8 {
                im.rect(4, y * 4 + 3, 10, 1, rgb(0x100c14));
                im.rect(4, y * 4 + 1, 10, 1, w[4]);
                im.rect(4, y * 4 + 2, 10, 1, w[2])
            }
            for (x, a) in [(2, 3), (13, 2)] {
                im.rect(x, 0, 3, 34, w[a]);
                im.rect(x, 0, 1, 34, w[a + 1]);
                im.rect(x + 2, 0, 1, 34, w[1]);
                for y in 0..8 {
                    im.set(x + 1, y * 4 + 1, rgb(0xb0aebc))
                }
            }
        }
        "cavelight" => {
            im = Img::new(24, 26);
            let c = [0xe8a850u32, 0x68c8dc, 0x98cc70, 0xe87840, 0xe8cc88][var as usize % 5];
            let st = [0x8c8690u32, 0x74909c, 0x8a806c, 0x74545a, 0x8a847c][var as usize % 5];
            for (x, y, h, w, l) in [
                (8.0f32, 21.0f32, 13.0f32, 4.0f32, -2.0f32),
                (17.0, 21.0, 10.0, 3.6, 2.4),
                (12.5, 23.0, 19.0, 5.4, 0.4),
                (5.0, 23.0, 6.0, 2.8, -2.0),
                (19.5, 23.0, 6.0, 2.8, 2.0),
            ] {
                spike(&mut im, x, y, h, w, l, c)
            }
            stone(&mut im, 6.0, 22.5, 4.4, 2.8, 3, st, 1.0);
            stone(&mut im, 18.0, 22.5, 4.6, 2.8, 8, st, 1.0);
            stone(&mut im, 12.0, 23.4, 3.4, 2.2, 5, st, 1.0)
        }
        _ => return None,
    }
    Some(finish(im, snowy))
}

/// Shapes of find that are drawn as the plant they grow on.
pub fn grows(shape: &str) -> bool {
    matches!(shape, "flower" | "berries" | "cherry" | "fruit" | "holly")
}
/// Something to gather, growing where it stands: a clump of flowers, or a low bush in fruit. Nothing for things that just lie there.
pub fn gathered(d: &sim::data::ItemDef, look: u32) -> Option<Img> {
    let (ra, rb) = (ramp(d.a), ramp(d.b));
    let g = ramp(0x5c8c48);
    let mut im = Img::new(24, 26);
    let h = |i: i32, k: u32| hash(i, look as i32, k + d.a % 97);
    // witch hazel is a shrub in flower
    match if d.id == "witch_hazel" { "berries" } else { d.shape.as_str() } {
        "flower" => {
            let tall = matches!(d.id.as_str(), "foxglove" | "heather" | "bluebell");
            // leaves at the foot, then the stems from back to front
            for i in 0..9 {
                let x = 5 + i * 2 - (i > 6) as i32;
                let lean = (x - 12) / 3;
                im.line(12 + (x - 12) / 2, 24, x + lean, 18 + (h(i, 1) % 3) as i32, g[1 + (i % 3) as usize])
            }
            for i in 0..if tall { 4 } else { 5 } {
                let x = [7, 16, 12, 4, 19][i as usize];
                let top = [9, 7, 12, 14, 13][i as usize] + (h(i, 2) % 3) as i32 - tall as i32 * 3;
                im.line(12 + (x - 12) / 2, 23, x, top, g[1]);
                if tall {
                    // bells either side of the stem, turn about, smallest at the tip
                    for k in 0..if d.id == "bluebell" { 4 } else { 7 } {
                        let y = top + k * if d.id == "heather" { 1 } else { 2 };
                        let left = k % 2 == 0;
                        let w = 1 + (k > 1 && d.id == "foxglove") as i32;
                        im.rect(
                            if left { x - w } else { x + 1 },
                            y,
                            w,
                            if d.id == "heather" { 1 } else { 2 },
                            ra[if left { 3 } else { 1 }],
                        );
                        im.set(x, y, ra[2]);
                        if d.id == "foxglove" && k % 3 == 2 {
                            im.set(if left { x - 1 } else { x + 1 }, y + 1, rb[3])
                        }
                    }
                } else {
                    let (x, y) = (x as f32, top as f32);
                    if crate::blooms::head(&mut im, &d.id, x, y, if i < 2 { 0.62 } else { 0.52 }, d.a, d.b) {
                        continue;
                    }
                    im.ell(x, y + 0.6, 2.7, 2.2, ra[1]);
                    im.ell(x - 0.2, y, 2.6, 2.0, ra[2]);
                    im.set(x as i32 - 2, y as i32 - 1, ra[4]);
                    im.set(x as i32 + 1, y as i32 - 1, ra[3]);
                    im.rect(x as i32 - 1, y as i32, 2, 1, rb[2])
                }
            }
        }
        "berries" | "cherry" | "fruit" | "holly" => {
            let bare = matches!(d.id.as_str(), "rose_hip" | "sloe" | "rowan_berry" | "medlar" | "frost_berry" | "witch_hazel");
            let leaf = ramp(match d.id.as_str() {
                "holly" => 0x3c7444,
                "rose_hip" | "medlar" | "witch_hazel" => 0x8c7444,
                "rowan_berry" | "sloe" => 0x6c7c4c,
                "frost_berry" => 0x7c9c9c,
                _ => 0x5c8c48,
            });
            for (a, b) in [(6, 14), (18, 13), (12, 9)] {
                im.line(12, 24, a, b, rgb(0x6c4c38));
                im.line(13, 24, a + 1, b, rgb(0x4c3428))
            }
            let clumps = [(7.0, 17.0, 5.4), (17.0, 17.0, 5.4), (12.0, 13.0, 6.6), (12.0, 19.0, 6.0)];
            for (i, (x, y, r)) in clumps.into_iter().enumerate() {
                let r = if bare { r - 1.2 } else { r };
                im.ell_with(x, y, r, r * 0.78, |dx, dy, px, py| {
                    let l = 0.6 - (dx + dy) * 1.0 + (hash(px / 2, py / 2, 71 + i as u32) % 5) as f32 * 0.35 - 0.7;
                    tone(leaf[2], l)
                })
            }
            let fruit = d.shape == "fruit";
            for i in 0..if fruit { 5 } else { 9 } {
                let (x, y) = [(6, 15), (17, 14), (11, 10), (13, 18), (19, 18), (8, 20), (15, 22), (4, 19), (14, 13)][i as usize];
                let (x, y) = (x + (h(i, 3) % 2) as i32, y + (h(i, 4) % 2) as i32);
                if fruit {
                    im.ell(x as f32 + 0.5, y as f32 + 0.5, 2.2, 2.1, ra[1]);
                    im.ell(x as f32 + 0.2, y as f32 + 0.2, 1.7, 1.6, ra[2]);
                    im.set(x - 1, y - 1, ra[4])
                } else {
                    let (r, top) = if d.shape == "holly" { (rb[2], rb[4]) } else { (ra[2], rb[3]) };
                    im.rect(x, y, 2, 2, r);
                    im.set(x + 1, y + 1, tone(r, -1.2));
                    im.set(x, y, top)
                }
            }
        }
        _ => return None,
    }
    im.outline();
    Some(im)
}
