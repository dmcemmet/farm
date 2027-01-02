//! Things to eat and drink, and the fish they started as.
use super::*;

/// Draw it, if it is one of these.
pub(super) fn draw(d: &ItemDef, im: &mut Img) -> bool {
    let a = d.a;
    let b = d.b;
    let ra = ramp(d.a);
    let rb = ramp(d.b);
    let g = ramp(0x5aa840);
    let wood = ramp(0xa8703c);
    let white = rgb(0xffffff);
    match d.shape.as_str() {
        "egg" => {
            im.ball(8.0, 9.0, 4.8, 5.8, a);
            im.ell(8.0, 5.0, 2.6, 2.4, ra[3]);
            im.set(6, 6, white);
            for (x, y) in [(9, 9), (6, 11), (10, 6)] {
                im.set(x, y, rb[1])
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
        "plate" | "bowl" | "pie" | "cake" | "mug" | "loaf" | "skewer" => match d.shape.as_str() {
            "plate" => {
                im.ell(8.0, 11.0, 7.5, 4.0, rgb(0xb8c0d4));
                im.ell(8.0, 10.3, 7.5, 3.8, rgb(0xf0f4fc));
                im.ell(8.0, 10.3, 5.4, 2.6, rgb(0xd8dce8));
                im.ball(7.0, 8.5, 4.2, 3.2, a);
                im.ball(10.5, 9.0, 2.6, 2.2, b)
            }
            "bowl" if d.id == "cinder_popcorn" => {
                im.poly(&[(1.0, 8.0), (15.0, 8.0), (12.0, 15.0), (4.0, 15.0)], rgb(0xa84838));
                im.rect(3, 11, 10, 1, rgb(0xf0e4d0));
                for (x, y) in [(3.5, 7.0), (7.0, 7.5), (10.5, 7.5), (13.0, 7.0), (5.0, 4.5), (8.5, 4.0), (11.5, 5.0), (7.0, 2.2)]
                {
                    im.ball(x, y, 1.9, 1.7, a);
                    im.set(x as i32, y as i32 + 1, rb[2])
                }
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
        _ => return false,
    }
    true
}
