//! What grows: crops, fruit, seeds and forage.
use super::*;

/// Draw it, if it is one of these.
pub(super) fn draw(d: &ItemDef, im: &mut Img) -> bool {
    let a = d.a;
    let b = d.b;
    let ra = ramp(d.a);
    let rb = ramp(d.b);
    let green = 0x5aa840;
    let g = ramp(0x5aa840);
    let wood = ramp(0xa8703c);
    let white = rgb(0xffffff);
    match d.shape.as_str() {
        "crop_root" => {
            let long = matches!(d.id.as_str(), "carrot" | "winterroot" | "yam" | "parsnip" | "kingroot");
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
                leaf(im, 9.0, 5.0, x, y, green)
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
            } else if d.id == "firstberry" {
                im.ball(8.0, 9.6, 5.6, 5.6, a);
                im.ell(8.0, 11.0, 2.6, 2.2, ra[4]);
                im.ell(8.0, 11.0, 1.4, 1.2, rgb(b));
                im.rect(5, 6, 2, 2, white);
                im.line(8, 1, 8, 4, wood[1]);
                leaf(im, 8.0, 3.0, 5.0, -1.0, green);
                leaf(im, 8.0, 3.0, -5.0, 0.0, green)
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
                leaf(im, 9.0, 3.0, 4.0, -1.0, green);
                leaf(im, 7.0, 3.0, -4.0, -1.0, green)
            }
        }
        "crop_trellis" => match d.id.as_str() {
            "pea" | "snowpea" | "lampbean" => {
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
                leaf(im, 9.0, 2.0, 5.0, 1.0, green)
            }
            "grape" => {
                for (x, y) in [(5.0, 5.5), (8.5, 5.0), (11.5, 6.0), (6.5, 8.5), (10.0, 8.5), (8.0, 11.5), (8.0, 14.0)] {
                    im.ball(x, y, 2.3, 2.3, a)
                }
                im.rect(8, 1, 1, 3, wood[1]);
                leaf(im, 9.0, 3.0, 4.0, -1.0, green)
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
            leaf(im, 9.0, 4.0, 4.0, -1.0, green);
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
            leaf(im, 8.0, 13.0, -4.0, -2.0, green);
            leaf(im, 8.0, 12.0, 4.0, -2.0, green);
            match d.id.as_str() {
                "tulip" => {
                    im.poly(
                        &[(4.0, 2.0), (6.5, 4.0), (8.0, 1.0), (10.0, 4.0), (12.5, 2.0), (12.0, 8.0), (8.0, 10.0), (4.0, 8.0)],
                        ra[2],
                    );
                    im.poly(&[(8.0, 1.0), (10.0, 4.0), (9.0, 9.0), (7.0, 9.0), (6.5, 4.0)], ra[3]);
                    im.line(11, 4, 11, 7, ra[1])
                }
                "bluebell" => {
                    // bells hang along one side of a bowed stem
                    im.line(8, 8, 9, 3, g[1]);
                    im.line(9, 3, 12, 2, g[1]);
                    for (x, y) in [(12, 3), (9, 5), (11, 7), (6, 7)] {
                        im.rect(x - 1, y, 3, 2, ra[2]);
                        im.rect(x - 1, y, 1, 2, ra[3]);
                        im.set(x - 2, y + 2, ra[3]);
                        im.set(x, y + 2, ra[2]);
                        im.set(x + 2, y + 2, ra[1])
                    }
                }
                "foxglove" | "heather" => {
                    let (step, r) = if d.id == "heather" { (1.6, 1.3) } else { (2.3, 2.1) };
                    let n = if d.id == "heather" { 6 } else { 4 };
                    for k in 0..n {
                        let (y, s) = (1.6 + k as f32 * step, 0.5 + k as f32 / n as f32);
                        for x in [8.0 - 2.4 * s, 8.0 + 2.4 * s] {
                            im.ball(x, y, r * s.max(0.7), r * 0.8, a);
                            im.set(x as i32, y as i32 + 1, rb[2])
                        }
                    }
                }
                "field_poppy" => {
                    im.ball(5.6, 5.0, 3.6, 3.4, a);
                    im.ball(10.6, 5.2, 3.6, 3.4, a);
                    im.ell(8.0, 7.0, 4.4, 2.6, ra[2]);
                    im.ell(8.0, 7.6, 3.0, 1.4, ra[3]);
                    im.ell(8.0, 5.0, 1.7, 1.5, rb[2]);
                    im.set(7, 4, rgb(0x9ab068))
                }
                "witch_hazel" => {
                    im.line(4, 14, 11, 3, rgb(0x7c5a40));
                    for (x, y) in [(5, 10), (8, 6), (11, 3)] {
                        for (dx, dy) in [(-3, -1), (-2, 2), (3, 1), (2, -2)] {
                            im.line(x, y, x + dx, y + dy, ra[if dx < 0 { 3 } else { 2 }])
                        }
                        im.rect(x, y, 2, 2, rb[2])
                    }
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
                id if crate::blooms::head(im, id, 8.0, if crate::blooms::spiked(id) { 6.0 } else { 6.3 }, 1.0, d.a, d.b) => {}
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
        "nut" => {
            im.ball(8.0, 10.0, 4.8, 5.0, a);
            im.ell(8.0, 6.0, 5.4, 3.0, rb[2]);
            im.rect(4, 5, 5, 1, rb[3]);
            im.rect(7, 1, 2, 3, wood[1]);
            im.set(6, 9, ra[4])
        }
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
        "holly" => {
            leaf(im, 8.0, 7.0, -6.0, 4.0, a);
            leaf(im, 8.0, 7.0, 6.0, 4.0, a);
            leaf(im, 8.0, 7.0, 0.0, 7.0, a);
            for (x, y) in [(6.5, 5.5), (9.5, 5.5), (8.0, 8.0)] {
                im.ball(x, y, 2.0, 2.0, b)
            }
        }
        "fruit" => {
            im.ball(8.0, 9.5, 5.8, 5.5, a);
            im.rect(5, 6, 2, 2, rb[4]);
            im.line(8, 5, 9, 2, wood[0]);
            leaf(im, 9.0, 4.0, 4.0, -1.5, green);
            im.set(8, 5, ra[0])
        }
        "pear" => {
            im.ball(8.0, 11.0, 5.0, 4.2, a);
            im.ball(8.0, 6.5, 3.2, 3.5, a);
            im.rect(5, 9, 1, 3, rb[4]);
            im.line(8, 3, 9, 1, wood[0]);
            leaf(im, 9.0, 3.0, 4.0, 0.0, green)
        }
        "cherry" => {
            im.line(5, 9, 9, 2, g[0]);
            im.line(11, 10, 9, 2, g[0]);
            im.ball(5.0, 11.0, 3.4, 3.4, a);
            im.ball(11.5, 12.0, 3.2, 3.2, a);
            im.set(4, 9, rb[4]);
            im.set(10, 11, rb[4]);
            leaf(im, 9.0, 2.0, 4.5, 1.0, green)
        }
        _ => return false,
    }
    true
}
