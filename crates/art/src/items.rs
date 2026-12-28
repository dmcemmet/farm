//! 16x16 item icons, one drawing routine per shape, coloured per item.
use crate::canvas::*;
use sim::ItemId;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

fn leaf(im: &mut Img, x: f32, y: f32, dx: f32, dy: f32, c: u32) {
    let r = ramp(c);
    im.thick(x, y, x + dx, y + dy, 1.0, r[2]);
    im.thick(x + dx * 0.4, y + dy * 0.4, x + dx * 0.8, y + dy * 0.8, 1.5, r[2]);
    im.line(x as i32, y as i32, (x + dx) as i32, (y + dy) as i32, r[1]);
    im.set((x + dx * 0.7) as i32 - 1, (y + dy * 0.7) as i32 - 1, r[4]);
}
fn gem(im: &mut Img, a: u32) {
    let r = ramp(a);
    im.poly(&[(4.0, 3.0), (12.0, 3.0), (15.0, 7.0), (8.0, 15.0), (1.0, 7.0)], r[2]);
    im.poly(&[(4.0, 3.0), (6.0, 7.0), (1.0, 7.0)], r[3]);
    im.poly(&[(12.0, 3.0), (15.0, 7.0), (10.0, 7.0)], r[1]);
    im.poly(&[(10.0, 7.0), (15.0, 7.0), (8.0, 15.0)], r[1]);
    im.poly(&[(6.0, 7.0), (10.0, 7.0), (8.0, 14.0)], r[3]);
    im.rect(5, 3, 5, 1, r[4]);
    im.set(4, 5, rgb(0xffffff));
    im.set(5, 4, rgb(0xffffff));
}

pub fn icon(id: ItemId) -> Img {
    let d = id.def();
    let mut im = Img::new(16, 16);
    let (a, b) = (d.a, d.b);
    let (ra, rb) = (ramp(a), ramp(b));
    let green = 0x5aa840;
    let g = ramp(green);
    let wood = ramp(0xa8703c);
    let white = rgb(0xffffff);
    match d.shape.as_str() {
        // ---- crops ----
        "crop_root" => {
            let long = matches!(d.id.as_str(), "carrot" | "winterroot" | "yam" | "parsnip");
            if long {
                im.poly(&[(3.0, 6.0), (10.0, 4.0), (13.0, 8.0), (5.0, 15.0), (2.0, 15.0)], ra[2]);
                im.poly(&[(11.0, 5.0), (13.0, 8.0), (5.0, 15.0), (3.0, 15.0)], ra[1]);
                im.line(5, 7, 8, 6, ra[4]);
                im.line(6, 10, 8, 11, ra[1]);
                im.line(4, 9, 5, 10, ra[1])
            } else {
                im.ball(7.5, 9.5, 5.5, 5.0, a);
                for i in 0..5 {
                    im.over(4 + i, 6 + (i % 2), tone(rgb(b), 0.0))
                }
                if d.id == "turnip" {
                    for y in 5..8 {
                        for x in 2..14 {
                            im.over(x, y, if x < 8 { rb[3] } else { rb[2] })
                        }
                    }
                }
                im.set(7, 15, ra[1])
            }
            for (x, y) in [(-3.0, -4.0), (0.5, -5.0), (4.0, -3.0)] {
                leaf(&mut im, 9.0, 5.0, x, y, green)
            }
        }
        "crop_head" if d.id == "broccoli" => {
            im.thick(8.0, 14.0, 8.0, 9.0, 1.8, rgb(0xa8c888));
            im.line(5, 10, 8, 13, rgb(0x88a868));
            for (x, y, r) in [(4.0, 8.0, 3.0), (12.0, 8.0, 3.0), (8.0, 8.5, 3.0), (6.0, 5.0, 3.0), (10.5, 5.0, 2.9)] {
                im.ball(x, y, r, r * 0.9, a)
            }
            for (x, y) in [(4, 6), (7, 3), (11, 4), (8, 7), (13, 7), (2, 8)] {
                im.set(x, y, ra[4]);
                im.set(x + 1, y + 1, rb[2])
            }
        }
        "crop_head" => {
            im.ball(8.0, 9.0, 6.5, 6.0, a);
            im.poly(&[(1.0, 8.0), (4.0, 13.0), (8.0, 15.0), (3.0, 15.0), (0.0, 11.0)], rb[2]);
            im.poly(&[(15.0, 8.0), (12.0, 13.0), (8.0, 15.0), (13.0, 15.0), (16.0, 11.0)], rb[1]);
            im.line(8, 4, 8, 13, rb[2]);
            im.line(8, 9, 4, 6, rb[2]);
            im.line(8, 10, 12, 7, rb[2]);
            im.line(5, 5, 7, 4, ra[4])
        }
        "crop_bush" | "berries" => {
            let one = matches!(d.id.as_str(), "strawberry" | "pepper" | "eggplant" | "starfruit");
            if d.id == "pepper" {
                im.thick(5.0, 6.0, 11.0, 12.0, 2.4, ra[2]);
                im.thick(11.0, 12.0, 13.0, 14.0, 1.0, ra[1]);
                im.line(5, 5, 8, 8, ra[4]);
                im.thick(5.0, 4.0, 4.0, 2.0, 1.0, g[2])
            } else if d.id == "eggplant" {
                im.ball(9.0, 10.0, 5.0, 5.0, a);
                im.ball(6.0, 6.5, 3.0, 3.0, a);
                im.poly(&[(2.0, 3.0), (8.0, 3.0), (6.0, 6.0), (3.0, 6.0)], g[2]);
                im.line(4, 3, 3, 1, g[1])
            } else if d.id == "starfruit" {
                let p: Vec<_> = (0..10)
                    .map(|i| {
                        let t = i as f32 / 10.0 * TAU - FRAC_PI_2;
                        let r = if i % 2 == 0 { 7.4 } else { 3.6 };
                        (8.0 + t.cos() * r, 8.5 + t.sin() * r)
                    })
                    .collect();
                im.poly(&p, ra[2]);
                im.ell(8.0, 8.5, 3.0, 3.0, ra[3]);
                im.line(8, 8, 8, 3, ra[4]);
                im.line(8, 9, 12, 13, rb[1]);
                im.line(8, 9, 4, 13, rb[2])
            } else if d.id == "raspberry" {
                for (y, n) in [(5, 4), (8, 5), (11, 3), (13, 1)] {
                    for k in 0..n {
                        im.ball(8.0 + (k as f32 - (n - 1) as f32 / 2.0) * 2.6, y as f32, 1.8, 1.8, a)
                    }
                }
                im.poly(&[(3.0, 2.0), (8.0, 4.5), (13.0, 2.0), (10.0, 5.0), (6.0, 5.0)], g[2]);
                im.rect(8, 0, 1, 3, g[1])
            } else if one {
                im.poly(&[(3.0, 5.0), (13.0, 5.0), (14.0, 8.0), (8.0, 15.0), (2.0, 8.0)], ra[2]);
                im.poly(&[(11.0, 5.0), (14.0, 8.0), (8.0, 15.0), (9.0, 9.0)], ra[1]);
                for (x, y) in [(5, 8), (8, 7), (10, 9), (7, 11), (4, 6), (12, 7)] {
                    im.set(x, y, rb[3])
                }
                im.poly(&[(3.0, 3.0), (8.0, 5.5), (13.0, 3.0), (11.0, 6.0), (5.0, 6.0)], g[2]);
                im.rect(7, 1, 2, 3, g[1])
            } else {
                for (x, y) in [(5.0, 6.0), (10.0, 5.5), (12.0, 10.0), (4.0, 11.0), (8.0, 9.5), (8.5, 13.0)] {
                    im.ball(x, y, 2.9, 2.9, a);
                    im.set(x as i32 - 1, y as i32 - 2, tone(rgb(b), 1.0))
                }
                leaf(&mut im, 9.0, 3.0, 4.0, -1.0, green);
                leaf(&mut im, 7.0, 3.0, -4.0, -1.0, green)
            }
        }
        "crop_trellis" => match d.id.as_str() {
            "pea" | "snowpea" => {
                im.blob(&[(1.0, 12.0), (5.0, 11.0), (12.0, 4.0), (15.0, 3.0), (14.0, 8.0), (7.0, 14.0)], ra[2]);
                for i in 0..4 {
                    im.ball(4.5 + i as f32 * 2.8, 11.5 - i as f32 * 2.0, 1.7, 1.7, b)
                }
                im.line(13, 3, 15, 1, g[1])
            }
            "cucumber" => {
                im.thick(3.5, 12.0, 12.0, 4.5, 2.7, ra[2]);
                im.line(4, 10, 11, 3, ra[4]);
                im.line(5, 14, 13, 7, ra[1]);
                for (x, y) in [(6, 11), (9, 8), (11, 6), (8, 11)] {
                    im.set(x, y, rb[3])
                }
                im.line(13, 3, 15, 1, g[1]);
                im.rect(2, 12, 2, 2, rgb(0xf0d860))
            }
            "hops" => {
                for (x, y) in [(5.0, 6.0), (11.0, 8.0)] {
                    for q in 0..4 {
                        let w = [2.4, 2.8, 2.2, 1.2][q];
                        im.ell(x, y + q as f32 * 2.0, w, 1.4, ra[if q % 2 == 0 { 3 } else { 2 }]);
                        im.set(x as i32, y as i32 + q as i32 * 2, rb[2])
                    }
                }
                im.line(5, 4, 9, 1, g[1]);
                im.line(11, 6, 9, 1, g[1]);
                leaf(&mut im, 9.0, 2.0, 5.0, 1.0, green)
            }
            "grape" => {
                for (x, y) in [(5.0, 5.5), (8.5, 5.0), (11.5, 6.0), (6.5, 8.5), (10.0, 8.5), (8.0, 11.5), (8.0, 14.0)] {
                    im.ball(x, y, 2.3, 2.3, a)
                }
                im.rect(8, 1, 1, 3, wood[1]);
                leaf(&mut im, 9.0, 3.0, 4.0, -1.0, green)
            }
            _ => {
                im.ball(8.0, 9.5, 6.0, 5.5, a);
                im.poly(&[(4.0, 4.0), (8.0, 6.5), (12.0, 4.0), (10.0, 3.0), (8.0, 1.0), (6.0, 3.0)], g[2]);
                im.rect(4, 7, 2, 2, ra[4])
            }
        },
        "crop_corn" => {
            im.blob(&[(5.0, 3.0), (9.0, 1.0), (12.0, 5.0), (10.0, 13.0), (5.0, 12.0)], ra[2]);
            for y in 2..13 {
                for x in 3..13 {
                    if im.on(x, y) && (x + y) % 2 == 0 {
                        im.set(x, y, if x > 8 { ra[1] } else { ra[4] })
                    }
                }
            }
            im.poly(&[(2.0, 6.0), (6.0, 11.0), (8.0, 15.0), (3.0, 14.0)], g[2]);
            im.poly(&[(14.0, 6.0), (10.0, 11.0), (8.0, 15.0), (13.0, 14.0)], g[1])
        }
        "crop_gourd" if d.id == "courgette" => {
            im.thick(4.0, 12.0, 11.0, 5.0, 2.9, ra[2]);
            im.line(4, 10, 10, 4, rb[3]);
            im.line(6, 14, 13, 7, ra[1]);
            im.line(6, 11, 11, 6, rb[2]);
            im.poly(&[(11.0, 5.0), (13.0, 1.5), (15.0, 3.5)], g[2]);
            im.rect(2, 12, 2, 2, rgb(0xf4cc50))
        }
        "crop_gourd" => {
            im.ball(8.0, 9.5, 7.0, 5.5, a);
            for x in [3.0f32, 6.0, 10.0, 13.0] {
                let k = (x - 8.0) * 0.25;
                im.line(
                    x as i32,
                    6,
                    (x + k) as i32,
                    13,
                    if d.id == "pumpkin" { ra[1] } else { tone(rgb(b), if x > 8.0 { -1.0 } else { 0.5 }) },
                )
            }
            im.rect(4, 6, 2, 2, ra[4]);
            im.rect(7, 2, 2, 3, g[1]);
            im.set(9, 2, g[1]);
            leaf(&mut im, 9.0, 4.0, 4.0, -1.0, green);
        }
        "crop_stalks" if d.id == "asparagus" => {
            for (i, x) in [3, 6, 9, 12].into_iter().enumerate() {
                let y = [3, 1, 2, 4][i];
                im.rect(x, y + 2, 2, 13 - y, ra[2]);
                im.rect(x + 1, y + 2, 1, 13 - y, ra[1]);
                im.rect(x, y, 2, 3, rb[2]);
                im.set(x, y, rb[3]);
                im.set(x, y + 6, rb[1])
            }
            im.rect(2, 10, 13, 2, rgb(0xd8b878));
            im.rect(2, 11, 13, 1, rgb(0xa88850))
        }
        "crop_stalks" if d.id == "sprouts" => {
            for (x, y, r) in [(4.5, 10.5, 3.4), (11.5, 10.8, 3.3), (8.0, 5.5, 3.6)] {
                im.ball(x, y, r, r, a);
                let (x, y) = (x as i32, y as i32);
                im.line(x, y - 2, x, y + 2, rb[2]);
                im.set(x - 1, y - 1, rb[3]);
                im.set(x + 1, y, rb[2]);
                im.rect(x - 1, y + 3, 2, 1, rgb(0xe8ecc8))
            }
        }
        "crop_stalks" => {
            for (i, x) in [4.0, 7.0, 10.0].iter().enumerate() {
                im.thick(*x, 14.0, x + 1.5, 6.0, 1.3, ra[2 - (i == 2) as usize]);
                im.line(*x as i32 - 1, 13, *x as i32, 7, ra[4])
            }
            for (x, y) in [(4.0, 4.0), (8.5, 3.0), (12.0, 4.5)] {
                im.ball(x, y, 3.0, 2.8, b)
            }
            im.rect(3, 10, 9, 1, rgb(0xf0e0b0))
        }
        "crop_grain" => {
            for (x, l) in [(4.0, -1.0), (8.0, 0.0), (12.0, 1.0)] {
                im.line(8, 15, x as i32, 6, rgb(0xb09040));
                for k in 0..4 {
                    let y = 2.0 + k as f32 * 2.0;
                    im.ell(x - 1.0 + l * (3 - k) as f32 * 0.3, y, 1.2, 1.2, ra[3]);
                    im.ell(x + 1.0 + l * (3 - k) as f32 * 0.3, y + 0.6, 1.2, 1.2, rb[2])
                }
            }
            im.rect(6, 11, 4, 2, rgb(0xd05040))
        }
        "crop_flower" | "flower" => {
            im.line(8, 8, 8, 15, g[1]);
            leaf(&mut im, 8.0, 13.0, -4.0, -2.0, green);
            leaf(&mut im, 8.0, 12.0, 4.0, -2.0, green);
            match d.id.as_str() {
                "tulip" => {
                    im.poly(
                        &[(4.0, 2.0), (6.5, 4.0), (8.0, 1.0), (10.0, 4.0), (12.5, 2.0), (12.0, 8.0), (8.0, 10.0), (4.0, 8.0)],
                        ra[2],
                    );
                    im.poly(&[(8.0, 1.0), (10.0, 4.0), (9.0, 9.0), (7.0, 9.0), (6.5, 4.0)], ra[3]);
                    im.line(11, 4, 11, 7, ra[1])
                }
                "lavender" => {
                    for k in 0..5 {
                        let y = 2.0 + k as f32 * 1.8;
                        for s in [-1.5, 1.5] {
                            im.ball(8.0 + s, y, 1.6, 1.4, a)
                        }
                    }
                    im.ell(8.0, 1.5, 1.2, 1.5, rb[3])
                }
                "snowdrop" => {
                    im.line(8, 8, 11, 3, g[1]);
                    im.poly(&[(11.0, 4.0), (14.0, 9.0), (11.5, 10.0), (9.0, 9.0)], ra[2]);
                    im.line(11, 6, 11, 9, ra[1]);
                    im.set(11, 4, g[2])
                }
                "sunflower" => {
                    for i in 0..12 {
                        let t = i as f32 / 12.0 * TAU;
                        im.ell(8.0 + t.cos() * 4.6, 6.5 + t.sin() * 4.6, 1.8, 1.8, if i % 2 == 0 { ra[2] } else { ra[3] })
                    }
                    im.ball(8.0, 6.5, 3.2, 3.2, b)
                }
                "cornflower" => {
                    for i in 0..9 {
                        let t = i as f32 / 9.0 * TAU;
                        let (x, y) = (8.0 + t.cos() * 5.0, 6.0 + t.sin() * 4.6);
                        im.line(8, 6, x as i32, y as i32, ra[2 + i % 2]);
                        im.set(x as i32 + 1, y as i32, ra[3])
                    }
                    im.ell(8.0, 6.0, 1.8, 1.6, rb[2]);
                    im.set(7, 5, rb[4])
                }
                "dahlia" => {
                    for (n, r, l) in [(12, 5.2, 1), (9, 3.4, 2), (6, 1.8, 3)] {
                        for i in 0..n {
                            let t = i as f32 / n as f32 * TAU;
                            im.ell(8.0 + t.cos() * r, 6.4 + t.sin() * r * 0.95, 1.3, 1.2, ra[l])
                        }
                    }
                    im.ell(8.0, 6.4, 1.2, 1.2, rb[3])
                }
                _ => {
                    for i in 0..6 {
                        let t = i as f32 / 6.0 * TAU;
                        im.ball(8.0 + t.cos() * 3.4, 6.0 + t.sin() * 3.4, 2.4, 2.4, a)
                    }
                    im.ell(8.0, 6.0, 2.1, 2.1, rb[2]);
                    im.set(7, 5, rb[4]);
                    if d.id == "lanternbloom" {
                        im.ell(8.0, 6.0, 1.2, 1.2, white)
                    }
                }
            }
        }
        "seeds" => {
            im.poly(&[(3.0, 3.0), (13.0, 3.0), (14.0, 15.0), (2.0, 15.0)], rgb(0xe8d4a8));
            im.poly(&[(11.0, 3.0), (13.0, 3.0), (14.0, 15.0), (11.0, 15.0)], rgb(0xc8a878));
            im.rect(3, 1, 10, 3, rgb(0xb88858));
            im.rect(3, 3, 10, 1, rgb(0x8a5c3c));
            im.ball(7.5, 9.5, 3.4, 3.4, a);
            im.set(7, 5, g[2]);
            im.set(8, 6, g[2]);
            im.rect(5, 13, 1, 1, rb[2]);
            im.rect(9, 13, 1, 1, rb[2])
        }
        "sapling" => {
            im.line(8, 15, 8, 6, wood[1]);
            im.line(7, 15, 7, 8, wood[2]);
            for (x, y) in [(5.0, 6.0), (11.0, 6.0), (8.0, 3.5)] {
                im.ball(x, y, 3.4, 2.8, green)
            }
            for (x, y) in [(5, 6), (11, 5), (8, 3)] {
                im.rect(x, y, 2, 2, ra[2])
            }
            im.rect(4, 14, 8, 2, rgb(0x8a5c3c))
        }
        // ---- raw materials ----
        "log" => {
            im.poly(&[(1.0, 8.0), (10.0, 4.0), (13.0, 9.0), (4.0, 14.0)], ra[2]);
            im.line(3, 9, 10, 6, ra[3]);
            im.line(5, 11, 12, 8, ra[1]);
            im.ell(3.5, 11.0, 3.0, 3.4, rb[2]);
            im.ell(3.5, 11.0, 1.6, 1.9, rb[1]);
            im.set(3, 11, rb[3]);
            im.ell(11.5, 6.0, 1.4, 1.4, ra[1])
        }
        "chunk" => {
            im.poly(&[(2.0, 9.0), (5.0, 4.0), (11.0, 3.0), (14.0, 8.0), (12.0, 14.0), (4.0, 14.0)], ra[2]);
            im.poly(&[(5.0, 4.0), (11.0, 3.0), (9.0, 7.0), (4.0, 8.0)], rb[2]);
            im.poly(&[(14.0, 8.0), (12.0, 14.0), (8.0, 14.0), (10.0, 8.0)], ra[1]);
            im.rect(6, 5, 2, 1, rb[4])
        }
        "ore" => {
            im.poly(&[(1.0, 10.0), (4.0, 4.0), (10.0, 3.0), (15.0, 8.0), (13.0, 14.0), (4.0, 15.0)], rgb(0x7c7888));
            im.poly(&[(15.0, 8.0), (13.0, 14.0), (8.0, 15.0), (10.0, 9.0)], rgb(0x565066));
            im.poly(&[(4.0, 4.0), (10.0, 3.0), (8.0, 6.0), (4.0, 7.0)], rgb(0xa09cac));
            for (x, y) in [(5.0, 9.0), (9.5, 6.5), (10.5, 11.0), (6.5, 12.5)] {
                im.ball(x, y, 2.0, 1.8, a);
                im.set(x as i32 - 1, y as i32 - 1, rb[4])
            }
        }
        "bar" => {
            im.poly(&[(4.0, 6.0), (15.0, 4.0), (16.0, 10.0), (5.0, 13.0)], ra[1]);
            im.poly(&[(1.0, 8.0), (4.0, 5.0), (14.0, 3.0), (12.0, 7.0)], rb[2]);
            im.poly(&[(1.0, 8.0), (12.0, 7.0), (12.0, 12.0), (1.0, 13.0)], ra[2]);
            im.line(4, 6, 11, 5, rb[4]);
            im.line(2, 9, 2, 12, ra[4])
        }
        "gem" => gem(&mut im, a),
        "geode" => {
            im.ball(8.0, 8.5, 6.5, 6.0, a);
            im.poly(&[(7.0, 5.0), (11.0, 6.0), (12.0, 10.0), (8.0, 12.0), (6.0, 9.0)], rb[1]);
            for (x, y) in [(8, 7), (10, 9), (8, 10)] {
                im.set(x, y, rb[4]);
                im.set(x + 1, y, rb[2])
            }
        }
        "strands" => {
            for i in 0..5 {
                let x = 3 + i * 2;
                im.line(x, 14, x + (i - 2), 4 - (i % 2), ra[1 + (i % 3) as usize]);
                im.line(x + 1, 14, x + (i - 2) + 1, 3 + i % 2, ra[3])
            }
        }
        "drop" => {
            im.poly(&[(8.0, 1.0), (12.0, 8.0), (4.0, 8.0)], ra[2]);
            im.ball(8.0, 10.0, 4.8, 4.8, a);
            im.rect(5, 8, 2, 2, rb[4])
        }
        "lump" => {
            im.ball(6.5, 9.5, 5.0, 4.5, a);
            im.ball(10.5, 8.5, 4.2, 4.0, a);
            im.set(5, 7, rb[3]);
            im.set(9, 6, rb[3]);
            im.line(6, 12, 9, 13, ra[0])
        }
        "bale" => {
            im.rect(2, 5, 12, 9, ra[2]);
            im.rect(2, 5, 12, 2, rb[2]);
            for i in 0..10 {
                let (x, y) = (2 + (hash(i, 1, 2) % 12) as i32, 7 + (hash(i, 2, 2) % 7) as i32);
                im.set(x, y, ra[if i % 2 == 0 { 4 } else { 1 }])
            }
            im.rect(5, 5, 1, 9, rgb(0xa05040));
            im.rect(10, 5, 1, 9, rgb(0xa05040))
        }
        "pile" => {
            im.poly(&[(1.0, 14.0), (5.0, 8.0), (8.0, 5.0), (11.0, 8.0), (15.0, 14.0)], ra[2]);
            im.poly(&[(8.0, 5.0), (11.0, 8.0), (15.0, 14.0), (9.0, 14.0)], ra[1]);
            for i in 0..8 {
                im.over(3 + (hash(i, 5, 1) % 10) as i32, 7 + (hash(i, 6, 1) % 7) as i32, rb[4])
            }
            im.set(5, 3, rb[3]);
            im.set(11, 4, rb[3])
        }
        // ---- artefacts ----
        "coin" => {
            im.ell(8.0, 8.5, 6.5, 6.5, ra[1]);
            im.ell(7.6, 8.0, 5.8, 5.8, ra[2]);
            im.ell(7.6, 8.0, 4.6, 4.6, ra[3]);
            im.rect(7, 5, 2, 6, rb[1]);
            im.rect(6, 7, 4, 3, rb[1]);
            im.set(5, 5, white)
        }
        "doll" => {
            im.ball(8.0, 4.5, 3.3, 3.2, a);
            im.ball(8.0, 11.0, 4.0, 4.2, a);
            im.rect(3, 8, 3, 2, ra[2]);
            im.rect(10, 8, 3, 2, ra[1]);
            im.set(7, 4, ra[0]);
            im.set(9, 4, ra[0]);
            im.rect(6, 9, 4, 1, rb[3]);
            im.rect(6, 11, 4, 1, rb[2])
        }
        "flute" => {
            im.thick(3.0, 13.0, 12.5, 3.5, 1.5, ra[2]);
            im.line(4, 13, 13, 4, ra[1]);
            for i in 0..4 {
                im.set(5 + i * 2, 11 - i * 2, rb[0])
            }
        }
        "key" => {
            im.ell(5.0, 5.0, 3.6, 3.6, ra[2]);
            im.ell(5.0, 5.0, 1.7, 1.7, 0);
            im.rect(5, 4, 2, 2, 0);
            im.thick(7.5, 7.5, 13.0, 13.0, 0.9, ra[2]);
            im.rect(11, 13, 2, 2, ra[1]);
            im.rect(13, 10, 2, 2, rb[2])
        }
        "orb" => {
            im.ball(8.0, 8.5, 6.3, 6.3, a);
            im.ell(6.0, 6.0, 1.8, 1.5, rb[4]);
            im.ell(10.0, 11.5, 1.6, 1.2, rb[2])
        }
        "tablet" => {
            im.rect(3, 2, 10, 13, ra[2]);
            im.rect(11, 2, 2, 13, ra[1]);
            im.rect(3, 2, 10, 1, ra[4]);
            im.set(3, 2, 0);
            im.rect(12, 13, 1, 2, 0);
            im.line(8, 4, 8, 12, rb[1]);
            for k in 0..4 {
                im.line(8, 5 + k * 2, 5, 4 + k * 2, rb[2]);
                im.line(8, 5 + k * 2, 11, 4 + k * 2, rb[1])
            }
        }
        "lamp" => {
            im.ell(8.0, 3.0, 3.0, 2.0, ra[1]);
            im.ell(8.0, 3.3, 1.8, 1.2, 0);
            im.rect(5, 4, 6, 2, ra[2]);
            im.rect(5, 6, 6, 6, rb[2]);
            im.rect(6, 7, 3, 3, rb[4]);
            im.rect(4, 12, 8, 3, ra[2]);
            im.rect(5, 6, 1, 6, ra[1]);
            im.rect(10, 6, 1, 6, ra[1]);
            im.rect(4, 14, 8, 1, ra[0])
        }
        "ring" => {
            for i in 0..24 {
                let t = i as f32 / 24.0 * TAU;
                im.set((8.0 + t.cos() * 5.5) as i32, (6.0 + t.sin() * 4.5) as i32, ra[1])
            }
            im.ball(8.0, 11.0, 3.6, 3.6, a);
            im.rect(7, 10, 2, 2, rb[2])
        }
        "fang" => {
            im.poly(&[(4.0, 2.0), (12.0, 2.0), (11.0, 8.0), (6.0, 15.0), (5.0, 14.0), (7.0, 8.0)], ra[2]);
            im.poly(&[(9.0, 2.0), (12.0, 2.0), (11.0, 8.0), (6.0, 15.0), (9.0, 8.0)], ra[1]);
            im.rect(4, 2, 8, 2, rb[1])
        }
        "nut" => {
            im.ball(8.0, 10.0, 4.8, 5.0, a);
            im.ell(8.0, 6.0, 5.4, 3.0, rb[2]);
            im.rect(4, 5, 5, 1, rb[3]);
            im.rect(7, 1, 2, 3, wood[1]);
            im.set(6, 9, ra[4])
        }
        // ---- forage ----
        "herb" => {
            for (x, t) in [(5, 2), (8, 1), (11, 3)] {
                im.line(8, 11, x, t, rb[2]);
                im.line(9, 11, x + 1, t + 1, rb[1]);
                im.set(x, t, rb[4])
            }
            im.rect(7, 10, 3, 3, ra[2]);
            im.ball(8.5, 13.0, 2.8, 2.2, a)
        }
        "curl" => {
            im.line(8, 15, 7, 8, ra[1]);
            im.line(9, 15, 8, 8, ra[2]);
            for i in 0..34 {
                let t = i as f32 * 0.22;
                let r = 5.0 - i as f32 * 0.13;
                im.ell(7.5 + t.cos() * r * 0.95, 6.5 + t.sin() * r, 0.9, 0.9, if i < 12 { ra[1] } else { ra[3] })
            }
            im.set(7, 6, rb[4])
        }
        "shroom" => {
            im.rect(6, 8, 4, 6, rgb(0xf4e8d0));
            im.rect(9, 8, 1, 6, rgb(0xc8b498));
            im.rect(5, 14, 6, 1, rgb(0xd8c8a8));
            im.ell_with(8.0, 8.0, 7.0, 6.5, |dx, dy, x, y| {
                if dy > 0.15 {
                    0
                } else if dy > -0.05 {
                    ra[0]
                } else if dx > 0.45 {
                    ra[1]
                } else if dx < -0.3 && dy < -0.5 {
                    ra[3]
                } else if hash(x / 2, y / 2, 4) % 6 == 0 {
                    rb[2]
                } else {
                    ra[2]
                }
            })
        }
        "shell" => {
            im.blob(&[(2.0, 12.0), (4.0, 5.0), (9.0, 2.0), (14.0, 6.0), (13.0, 12.0), (8.0, 14.0)], ra[2]);
            for i in 0..4 {
                im.line(8, 13, 3 + i * 3, 5 - (i % 3), rb[1 + (i % 2) as usize])
            }
            im.set(5, 6, ra[4])
        }
        "coral" => {
            for (x, y) in [(3.0, 5.0), (7.0, 2.0), (12.0, 4.0), (14.0, 9.0), (2.0, 10.0)] {
                im.thick(8.0, 14.0, x, y, 1.1, ra[2]);
                im.ell(x, y, 1.4, 1.4, rb[2])
            }
            im.line(9, 13, 12, 6, ra[1])
        }
        "shard" => {
            im.poly(&[(3.0, 11.0), (6.0, 3.0), (12.0, 5.0), (13.0, 11.0), (7.0, 14.0)], ra[2]);
            im.poly(&[(6.0, 3.0), (12.0, 5.0), (8.0, 8.0)], rb[2]);
            im.line(6, 5, 5, 9, white)
        }
        "holly" => {
            leaf(&mut im, 8.0, 7.0, -6.0, 4.0, a);
            leaf(&mut im, 8.0, 7.0, 6.0, 4.0, a);
            leaf(&mut im, 8.0, 7.0, 0.0, 7.0, a);
            for (x, y) in [(6.5, 5.5), (9.5, 5.5), (8.0, 8.0)] {
                im.ball(x, y, 2.0, 2.0, b)
            }
        }
        // ---- fruit ----
        "fruit" => {
            im.ball(8.0, 9.5, 5.8, 5.5, a);
            im.rect(5, 6, 2, 2, rb[4]);
            im.line(8, 5, 9, 2, wood[0]);
            leaf(&mut im, 9.0, 4.0, 4.0, -1.5, green);
            im.set(8, 5, ra[0])
        }
        "pear" => {
            im.ball(8.0, 11.0, 5.0, 4.2, a);
            im.ball(8.0, 6.5, 3.2, 3.5, a);
            im.rect(5, 9, 1, 3, rb[4]);
            im.line(8, 3, 9, 1, wood[0]);
            leaf(&mut im, 9.0, 3.0, 4.0, 0.0, green)
        }
        "cherry" => {
            im.line(5, 9, 9, 2, g[0]);
            im.line(11, 10, 9, 2, g[0]);
            im.ball(5.0, 11.0, 3.4, 3.4, a);
            im.ball(11.5, 12.0, 3.2, 3.2, a);
            im.set(4, 9, rb[4]);
            im.set(10, 11, rb[4]);
            leaf(&mut im, 9.0, 2.0, 4.5, 1.0, green)
        }
        // ---- animal goods ----
        "egg" => {
            im.ball(8.0, 9.0, 4.8, 5.8, a);
            im.ell(8.0, 5.0, 2.6, 2.4, ra[3]);
            im.set(6, 6, white);
            for (x, y) in [(9, 9), (6, 11), (10, 6)] {
                im.set(x, y, rb[1])
            }
        }
        "feather" => {
            im.blob(&[(3.0, 14.0), (5.0, 7.0), (12.0, 1.0), (14.0, 3.0), (11.0, 9.0), (5.0, 13.0)], ra[2]);
            im.line(2, 15, 13, 2, rb[1]);
            im.line(7, 9, 11, 9, rb[2]);
            im.line(9, 6, 13, 6, rb[2])
        }
        "fluff" => {
            for (x, y, r) in [(5.0, 10.0, 3.6), (10.5, 10.0, 3.8), (8.0, 6.0, 3.8), (4.5, 6.5, 2.6), (11.5, 6.0, 2.6)] {
                im.ball(x, y, r, r, a)
            }
        }
        "milk" => {
            im.rect(4, 6, 8, 9, ra[2]);
            im.rect(10, 6, 2, 9, ra[1]);
            im.poly(&[(4.0, 6.0), (6.0, 3.0), (10.0, 3.0), (12.0, 6.0)], ra[2]);
            im.rect(6, 1, 4, 2, rb[2]);
            im.rect(4, 9, 8, 3, rb[2]);
            im.rect(10, 9, 2, 3, rb[1]);
            im.rect(5, 7, 1, 7, white)
        }
        // ---- artisan ----
        "jar" => {
            im.rect(3, 5, 10, 10, ra[2]);
            im.rect(11, 5, 2, 10, ra[1]);
            im.rect(4, 6, 2, 7, ra[4]);
            im.rect(4, 2, 8, 3, rgb(0xe8d8b8));
            im.rect(4, 4, 8, 1, rgb(0xb89868));
            im.rect(5, 9, 6, 4, rgb(0xfff4dc));
            im.rect(7, 10, 2, 2, rb[1])
        }
        "cheese" => {
            im.poly(&[(1.0, 9.0), (12.0, 4.0), (15.0, 8.0), (15.0, 13.0), (1.0, 14.0)], ra[2]);
            im.poly(&[(1.0, 9.0), (12.0, 4.0), (15.0, 8.0)], rb[3]);
            im.line(1, 9, 15, 8, ra[1]);
            for (x, y) in [(5, 11), (9, 12), (12, 10)] {
                im.ell(x as f32, y as f32, 1.4, 1.2, ra[1])
            }
        }
        "cloth" => {
            im.poly(&[(1.0, 6.0), (11.0, 3.0), (15.0, 6.0), (15.0, 12.0), (5.0, 15.0), (1.0, 12.0)], ra[2]);
            im.poly(&[(1.0, 6.0), (11.0, 3.0), (15.0, 6.0), (5.0, 9.0)], ra[3]);
            im.line(5, 9, 5, 14, ra[1]);
            im.line(5, 11, 14, 8, rb[2]);
            im.line(5, 13, 14, 10, rb[2])
        }
        "bottle" => {
            im.rect(6, 1, 4, 5, rgb(0x6a8a5a));
            im.rect(6, 1, 4, 2, rgb(0xb88858));
            im.blob(&[(4.0, 8.0), (7.0, 5.0), (9.0, 5.0), (12.0, 8.0), (12.0, 14.0), (8.0, 15.5), (4.0, 14.0)], ra[2]);
            im.rect(5, 9, 1, 4, rb[4]);
            im.rect(6, 10, 5, 3, rgb(0xf8ecd0))
        }
        "sack" => {
            im.blob(&[(4.0, 5.0), (12.0, 5.0), (14.0, 11.0), (12.0, 15.0), (4.0, 15.0), (2.0, 11.0)], ra[2]);
            im.poly(&[(4.0, 2.0), (12.0, 2.0), (10.0, 5.0), (6.0, 5.0)], ra[3]);
            im.rect(5, 5, 6, 1, rgb(0x8a5030));
            im.ball(8.0, 10.5, 2.6, 2.6, b);
            im.line(12, 7, 13, 12, ra[1])
        }
        "wing" => {
            im.poly(
                &[(1.0, 3.0), (8.0, 5.0), (15.0, 2.0), (14.0, 9.0), (11.0, 8.0), (9.0, 13.0), (6.0, 9.0), (3.0, 11.0)],
                ra[2],
            );
            im.line(1, 3, 8, 6, rb[2]);
            im.line(15, 2, 8, 6, rb[2]);
            im.line(8, 6, 9, 12, ra[1])
        }
        // ---- special ----
        "heart" => {
            im.ball(5.0, 6.0, 4.0, 4.0, a);
            im.ball(11.0, 6.0, 4.0, 4.0, a);
            im.poly(&[(1.2, 7.5), (14.8, 7.5), (8.0, 15.0)], ra[2]);
            im.poly(&[(9.0, 9.0), (14.8, 7.5), (8.0, 15.0)], ra[1]);
            im.rect(3, 4, 2, 2, rb[4])
        }
        "bouquet" => {
            im.poly(&[(3.0, 7.0), (13.0, 7.0), (9.0, 15.0), (7.0, 15.0)], rgb(0xf4ead4));
            im.line(8, 8, 8, 14, rgb(0xc8b898));
            for (x, y, c) in [(4.0, 5.0, a), (8.0, 3.5, b), (12.0, 5.0, a), (6.0, 7.0, 0xb080f0), (10.0, 7.0, 0xffffff)] {
                im.ball(x, y, 2.5, 2.4, c)
            }
            im.rect(6, 11, 4, 1, ra[1])
        }
        "pendant" => {
            im.line(2, 1, 7, 8, rb[1]);
            im.line(13, 1, 8, 8, rb[1]);
            im.poly(&[(8.0, 7.0), (2.0, 6.0), (4.0, 11.0), (8.0, 12.0), (12.0, 11.0), (14.0, 6.0)], ra[2]);
            im.rect(7, 7, 2, 7, rb[2]);
            im.set(5, 8, ra[4]);
            im.set(11, 8, ra[4])
        }
        "scroll" => {
            im.rect(3, 3, 10, 10, ra[2]);
            im.rect(2, 2, 12, 2, ra[3]);
            im.rect(2, 12, 12, 2, ra[1]);
            for k in 0..3 {
                im.rect(5, 6 + k * 2, 6 - k, 1, rgb(0x9a8060))
            }
            im.ell(11.0, 11.0, 2.0, 2.0, rb[2])
        }
        "flame" => {
            im.blob(&[(8.0, 0.0), (12.0, 6.0), (13.0, 11.0), (8.0, 15.5), (3.0, 11.0), (4.0, 7.0), (6.0, 6.0)], ra[2]);
            im.blob(&[(8.0, 5.0), (10.5, 9.0), (10.0, 13.0), (8.0, 14.5), (5.5, 12.5), (6.0, 9.0)], rb[2]);
            im.ell(8.0, 12.0, 1.6, 2.0, white)
        }
        // ---- fish ----
        "fish" | "longfish" | "flat" | "puffer" | "eel" => {
            let s = d.shape.as_str();
            if s == "eel" {
                for i in 0..15 {
                    let x = 1.0 + i as f32;
                    let y = 8.5 + (x * 0.75).sin() * 3.0;
                    im.ell(x, y, 1.8, 1.8, ra[2]);
                    im.over(x as i32, y as i32 + 1, ra[1]);
                    if i % 3 == 1 {
                        im.set(x as i32, y as i32, rb[3])
                    }
                }
                im.set(13, 9, white);
                im.set(14, 9, rgb(0x201828))
            } else {
                let (rx, ry) = match s {
                    "longfish" => (6.5, 2.8),
                    "flat" => (6.0, 5.2),
                    "puffer" => (5.5, 5.5),
                    _ => (5.6, 3.9),
                };
                im.poly(&[(0.0, 4.0), (5.0, 8.0), (0.0, 13.0)], ra[1]);
                im.line(0, 5, 3, 8, ra[3]);
                im.ell_with(9.0, 8.5, rx, ry, |dx, dy, x, y| {
                    if dy > 0.4 {
                        rb[2]
                    } else if dy > 0.1 {
                        rb[1]
                    } else if dy < -0.62 {
                        ra[1]
                    } else if (x + y) % 3 == 0 && dx < 0.4 {
                        ra[3]
                    } else {
                        ra[2]
                    }
                });
                im.poly(&[(6.0, 8.5 - ry), (11.0, 8.5 - ry), (8.0, 7.0 - ry)], ra[1]);
                im.rect(11, 7, 2, 2, white);
                im.set(12, 7, rgb(0x201828));
                im.line(9, 7, 9, 10, ra[1]);
                if s == "puffer" {
                    for (x, y) in [(5, 3), (9, 2), (13, 4), (5, 14), (9, 15), (13, 13)] {
                        im.set(x, y, ra[1])
                    }
                }
                if d.id == "anglerlight" {
                    im.line(9, 3, 13, 1, ra[3]);
                    im.ell(14.0, 2.0, 1.5, 1.5, rb[3])
                }
            }
        }
        "squid" => {
            im.ball(8.0, 6.0, 4.6, 5.0, a);
            for i in 0..5 {
                im.line(4 + i * 2, 10, 3 + i * 2 + (i % 2), 14, ra[1 + (i % 2) as usize]);
                im.line(5 + i * 2, 10, 4 + i * 2 + (i % 2), 14, ra[2])
            }
            im.rect(5, 7, 2, 2, white);
            im.rect(9, 7, 2, 2, white);
            im.set(6, 8, rgb(0x201828));
            im.set(10, 8, rgb(0x201828))
        }
        "lobster" => {
            im.ball(8.0, 9.0, 3.2, 4.6, a);
            im.ball(3.5, 4.5, 2.6, 2.4, a);
            im.ball(12.5, 4.5, 2.6, 2.4, a);
            im.line(5, 7, 4, 6, ra[1]);
            im.line(11, 7, 12, 6, ra[1]);
            for y in [8, 10, 12] {
                im.line(3, y, 5, y, ra[1]);
                im.line(11, y, 13, y, ra[1])
            }
            im.rect(6, 13, 5, 2, ra[1]);
            im.set(7, 6, white);
            im.set(9, 6, white)
        }
        // ---- dishes ----
        "plate" | "bowl" | "pie" | "cake" | "mug" | "loaf" | "skewer" => match d.shape.as_str() {
            "plate" => {
                im.ell(8.0, 11.0, 7.5, 4.0, rgb(0xb8c0d4));
                im.ell(8.0, 10.3, 7.5, 3.8, rgb(0xf0f4fc));
                im.ell(8.0, 10.3, 5.4, 2.6, rgb(0xd8dce8));
                im.ball(7.0, 8.5, 4.2, 3.2, a);
                im.ball(10.5, 9.0, 2.6, 2.2, b)
            }
            "bowl" => {
                im.ell(8.0, 7.5, 7.0, 3.0, ra[2]);
                im.ell(8.0, 7.2, 5.6, 2.0, ra[3]);
                im.poly(&[(1.0, 7.5), (15.0, 7.5), (12.0, 14.5), (4.0, 14.5)], rgb(0x4a78b8));
                im.ell_with(8.0, 7.5, 7.0, 3.0, |_, dy, _, _| if dy < 0.55 { ra[2] } else { 0 });
                im.rect(4, 6, 2, 1, rb[2]);
                im.rect(8, 7, 3, 2, rb[2]);
                im.rect(3, 10, 10, 1, rgb(0xf0f4fc));
                im.set(6, 2, rgb(0xe8ecf4));
                im.set(7, 3, rgb(0xe8ecf4));
                im.set(10, 2, rgb(0xe8ecf4))
            }
            "pie" => {
                im.ell(8.0, 9.0, 7.5, 4.5, ra[1]);
                im.ell(8.0, 8.0, 7.5, 4.2, ra[2]);
                im.ell(8.0, 8.0, 5.6, 2.8, rb[2]);
                for i in 0..3 {
                    im.line(4 + i * 3, 6, 3 + i * 4, 10, ra[3]);
                    im.line(3, 6 + i * 2, 12, 6 + i * 2 - 1, ra[3])
                }
            }
            "cake" => {
                im.rect(3, 6, 10, 8, ra[2]);
                im.rect(11, 6, 2, 8, ra[1]);
                im.rect(3, 9, 10, 2, rb[2]);
                im.ell(8.0, 6.0, 5.5, 2.0, ra[3]);
                im.ball(8.0, 3.8, 2.4, 2.4, b);
                im.set(8, 1, g[2])
            }
            "mug" => {
                im.rect(3, 5, 8, 9, rb[2]);
                im.rect(9, 5, 2, 9, rb[1]);
                im.ell(7.0, 5.5, 4.0, 1.7, ra[2]);
                im.rect(11, 7, 3, 1, rb[1]);
                im.rect(13, 7, 1, 4, rb[1]);
                im.rect(11, 11, 3, 1, rb[1]);
                im.set(5, 2, white);
                im.set(6, 1, white);
                im.set(8, 3, white)
            }
            "loaf" => {
                im.ball(8.0, 9.0, 7.0, 4.8, a);
                for i in 0..3 {
                    im.line(4 + i * 3, 9, 6 + i * 3, 5, rb[3])
                }
            }
            _ => {
                im.line(2, 14, 14, 2, wood[2]);
                for (i, c) in [a, b, a].iter().enumerate() {
                    im.ball(5.0 + i as f32 * 3.2, 11.0 - i as f32 * 3.2, 2.7, 2.7, *c)
                }
            }
        },
        // ---- tools ----
        k if crate::loot::blade(k).is_some() => return crate::loot::blade(k).unwrap(),
        k if crate::loot::charm(k).is_some() => return crate::loot::charm(k).unwrap(),
        "hoe" | "axe" | "pick" | "sword" | "scythe" | "rod" | "can" => return tool(&d.id, 0),
        "chest" | "furnace" | "crock" | "barrel" | "press" | "loom" | "beehouse" | "sprinkler" | "scarecrow" | "torch"
        | "lamppost" | "fence" | "pathtile" | "pot" | "bench" | "statue" => {
            // machines: scale the world sprite down to icon size
            let s = crate::props::machine(&d.id, 0, false);
            let k = (s.w as f32 / 16.0).max(s.h as f32 / 16.0).max(1.0);
            let (ow, oh) = ((16.0 - s.w as f32 / k) / 2.0, 16.0 - s.h as f32 / k);
            for y in 0..16 {
                for x in 0..16 {
                    let c = s.get(((x as f32 - ow) * k).floor() as i32, ((y as f32 - oh) * k).floor() as i32);
                    if c != 0 {
                        im.set(x, y, c)
                    }
                }
            }
            return im;
        }
        _ => im.ball(8.0, 8.0, 6.0, 6.0, a),
    }
    // leave a one-pixel frame for the outline by drawing into 18x18 and cropping
    let mut o = Img::new(18, 18);
    o.blit(&im, 1, 1);
    o.outline();
    o.crop(1, 1, 16, 16)
}

pub const TIER_COL: [u32; 6] = [0x98a0b0, 0xd0783c, 0xb8c0d0, 0xe4f0ff, 0xf4c838, 0x60e0d0];
/// Tool icon for a given metal tier. The business end points up and to the right.
pub fn tool(id: &str, tier: u8) -> Img {
    if let Some(b) = crate::loot::blade(id) {
        return b;
    }
    let mut im = Img::new(16, 16);
    let w = ramp(0xa8703c);
    let m = ramp(TIER_COL[tier.min(5) as usize]);
    let shaft = |im: &mut Img| {
        im.line(2, 14, 11, 5, w[2]);
        im.line(3, 14, 12, 5, w[1]);
        im.line(2, 13, 10, 5, w[3])
    };
    match id {
        "hoe" => {
            shaft(&mut im);
            im.poly(&[(8.0, 2.0), (12.0, 2.0), (15.0, 5.0), (15.0, 9.0), (12.0, 7.0), (10.0, 5.0)], m[2]);
            im.line(9, 2, 12, 2, m[4]);
            im.line(14, 5, 14, 8, m[1])
        }
        "axe" => {
            shaft(&mut im);
            im.blob(&[(7.0, 3.0), (11.0, 1.0), (15.0, 5.0), (14.0, 10.0), (11.0, 7.0), (9.0, 6.0)], m[2]);
            im.line(12, 2, 15, 6, m[4]);
            im.line(14, 7, 13, 9, m[1])
        }
        "pick" => {
            shaft(&mut im);
            for i in 0..14 {
                let t = i as f32 / 13.0;
                let (x, y) = (4.0 + t * 10.5, 2.0 + t * 9.5);
                let b = (t - 0.5) * (t - 0.5) * 4.0;
                im.ell(x + 2.4 * (1.0 - b), y - 2.4 * (1.0 - b), 1.2, 1.2, if i > 7 { m[1] } else { m[2] })
            }
            im.set(8, 1, m[4]);
            im.set(9, 1, m[4]);
            im.set(10, 2, m[4])
        }
        "sword" => {
            im.line(6, 10, 14, 2, m[3]);
            im.line(5, 9, 13, 1, m[4]);
            im.line(7, 10, 14, 3, m[1]);
            im.line(3, 8, 8, 13, rgb(0xd8a840));
            im.line(4, 8, 8, 12, rgb(0xf8d870));
            im.line(2, 14, 4, 12, w[1]);
            im.line(1, 13, 3, 11, w[2]);
            im.rect(1, 14, 2, 2, rgb(0xd8a840))
        }
        "scythe" => {
            shaft(&mut im);
            for i in 0..12 {
                let t = i as f32 / 11.0;
                im.ell(12.0 - t * 9.0, 4.0 - (t * PI).sin() * 2.5 + t * 1.5, 1.2, 1.0, if t > 0.6 { m[1] } else { m[3] })
            }
            im.set(2, 6, m[4])
        }
        "rod" => {
            im.line(1, 15, 13, 3, w[2]);
            im.line(2, 15, 13, 4, w[1]);
            im.rect(4, 11, 3, 3, m[2]);
            im.line(14, 2, 14, 11, rgb(0xe8f0ff));
            im.rect(13, 11, 3, 3, rgb(0xe84848));
            im.rect(13, 12, 3, 1, rgb(0xffffff))
        }
        _ => {
            im.ell(7.0, 10.0, 5.0, 4.5, m[2]);
            im.rect(3, 7, 8, 7, m[2]);
            im.rect(9, 7, 2, 7, m[1]);
            im.ell(7.0, 7.0, 4.0, 1.6, m[0]);
            im.line(11, 11, 14, 6, m[2]);
            im.line(11, 12, 14, 7, m[1]);
            im.rect(13, 4, 3, 3, m[3]);
            im.line(3, 5, 7, 2, m[1]);
            im.line(7, 2, 10, 5, m[1]);
            im.rect(4, 8, 1, 5, m[4])
        }
    }
    let mut o = Img::new(18, 18);
    o.blit(&im, 1, 1);
    o.outline();
    o.crop(1, 1, 16, 16)
}
