//! Insects: as they are in the grass, a few dots across, and as they are in the bag.
use crate::canvas::*;
use sim::data::ItemDef;

/// The picture for the bag, 16 by 16 and with no line round it yet. False if the shape isn't an insect's.
pub fn icon(d: &ItemDef, im: &mut Img) -> bool {
    let (a, b) = (ramp(d.a), ramp(d.b));
    let dark = rgb(0x2a2226);
    // six legs out of a body that lies across the picture
    let legs = |im: &mut Img, y: i32, c: u32| {
        for (x, s) in [(4, -1), (8, 0), (11, 1)] {
            im.line(x, y, x + s, y + 4, c);
            im.line(x, y, x + s, y - 5, c)
        }
    };
    match d.shape.as_str() {
        "butterfly" | "moth" => {
            let moth = d.shape == "moth";
            let (w, h) = if moth { (5.0, 3.0) } else { (4.0, 4.2) };
            for (x, r, l) in [(4.0, &a, 2), (11.0, &a, 1)] {
                im.ell(x, 5.5, w, h, r[l]);
                im.ell(if x < 8.0 { x + 0.6 } else { x - 0.6 }, 11.0, w * 0.72, 2.8, r[l]);
                im.ell(x, 5.0, w * 0.55, h * 0.5, r[l + 1]);
                im.ell(if x < 8.0 { x + 0.4 } else { x - 0.4 }, 11.2, 1.4, 1.2, b[2])
            }
            // an eye or a spot on each wing
            for x in [3, 11] {
                im.rect(x, 4, 2, 2, b[2]);
                im.set(x + (x == 11) as i32, 4, if moth { b[1] } else { dark })
            }
            im.rect(7, 4, 2, 9, dark);
            im.rect(7, 5, 1, 6, tone(rgb(0x5a4838), 0.0));
            im.line(7, 3, 5, 1, dark);
            im.line(8, 3, 10, 1, dark)
        }
        "beetle" => {
            legs(im, 8, dark);
            im.ball(8.6, 8.0, 5.4, 4.4, d.a);
            im.ell(3.4, 8.0, 2.0, 2.6, dark);
            im.line(4, 8, 13, 8, a[0]);
            for (x, y) in [(7, 5), (10, 6), (7, 10), (10, 10)] {
                im.rect(x, y, 2, 1, b[2])
            }
            im.line(1, 6, 0, 4, dark);
            im.line(1, 9, 0, 11, dark)
        }
        "stag" => {
            legs(im, 9, dark);
            im.ball(9.6, 9.0, 4.8, 3.8, d.a);
            im.ball(5.0, 9.0, 2.2, 2.6, d.b);
            im.line(6, 9, 14, 9, a[0]);
            // what it's so proud of
            im.line(3, 8, 1, 5, b[2]);
            im.line(1, 5, 3, 3, b[3]);
            im.line(3, 10, 1, 13, b[2]);
            im.line(1, 13, 3, 14, b[1]);
            im.set(2, 6, b[3]);
            im.set(2, 12, b[2])
        }
        "weevil" => {
            legs(im, 9, a[0]);
            im.ball(9.6, 8.6, 4.6, 4.2, d.a);
            im.ball(5.2, 8.0, 2.2, 2.0, d.b);
            im.line(3, 8, 1, 11, b[1]);
            im.line(1, 11, 1, 13, b[1]);
            im.line(3, 10, 4, 12, a[1]);
            im.set(5, 7, dark);
            for (x, y) in [(8, 6), (11, 7), (9, 10), (12, 10)] {
                im.set(x, y, b[3])
            }
        }
        "louse" => {
            for x in 0..6 {
                im.line(3 + x * 2, 11, 2 + x * 2, 13, a[0])
            }
            im.ball(8.0, 8.5, 6.4, 3.8, d.a);
            for x in 0..5 {
                im.line(4 + x * 2, 5 + (x == 0 || x == 4) as i32, 4 + x * 2, 11, a[1]);
                im.set(3 + x * 2, 7, b[3])
            }
            im.line(1, 8, 0, 5, a[1])
        }
        "hopper" => {
            im.poly(&[(2.0, 7.0), (5.0, 5.0), (14.0, 9.0), (14.0, 11.0), (4.0, 11.0)], a[2]);
            im.line(5, 6, 13, 9, b[3]);
            im.ball(3.6, 7.4, 2.2, 2.2, d.a);
            im.set(3, 7, dark);
            // the long leg, folded
            im.thick(8.0, 10.0, 11.0, 4.0, 0.9, a[3]);
            im.line(11, 4, 14, 13, a[1]);
            im.line(14, 13, 15, 13, a[1]);
            im.line(5, 11, 4, 13, a[1]);
            im.line(8, 11, 8, 13, a[1]);
            im.line(3, 5, 7, 1, b[2])
        }
        "bee" => {
            im.ell(6.0, 4.4, 3.4, 2.4, rgb(0xd8e8ec));
            im.ell(10.6, 4.6, 3.0, 2.0, rgb(0xb8d0d8));
            im.ball(8.6, 9.4, 5.2, 4.0, d.a);
            for x in [7, 10] {
                im.rect(x, 6, 2, 7, b[1])
            }
            im.ball(3.4, 9.2, 2.2, 2.4, d.b);
            im.set(3, 8, rgb(0xf8f0e0));
            im.line(6, 13, 5, 14, dark);
            im.line(10, 13, 10, 14, dark)
        }
        "dragonfly" => {
            // four wings like leaded glass, and a long tail down to the right
            for (x, y, rx, ry) in [(4.0, 8.6, 1.5, 4.6), (7.0, 11.4, 1.4, 3.8), (9.6, 2.8, 4.4, 1.5), (12.0, 6.4, 3.4, 1.4)] {
                im.ell(x, y, rx, ry, b[3]);
                im.ell(x + 0.4, y + 0.4, rx * 0.5, ry * 0.7, b[2])
            }
            im.thick(6.0, 5.0, 13.4, 13.4, 0.9, a[2]);
            im.line(6, 6, 13, 13, a[1]);
            im.line(8, 7, 12, 11, a[3]);
            im.ball(4.4, 3.6, 2.2, 2.2, d.a);
            im.set(3, 2, rgb(0xf4f8f8))
        }
        "lacewing" => {
            im.ell(9.6, 5.4, 5.6, 2.5, b[3]);
            im.ell(9.4, 10.4, 5.2, 2.3, b[2]);
            for x in 0..4 {
                im.line(6 + x * 2, 4, 7 + x * 2, 7, b[1]);
                im.line(6 + x * 2, 9, 7 + x * 2, 12, b[1])
            }
            im.line(4, 8, 14, 8, a[2]);
            im.line(4, 9, 12, 9, a[1]);
            im.rect(2, 7, 2, 3, a[3]);
            im.set(2, 7, rgb(0xd8a030));
            im.line(2, 6, 0, 2, a[1]);
            im.line(3, 6, 4, 2, a[1])
        }
        "skater" => {
            for (x0, x1, y1) in [(5, 0, 2), (6, 1, 14), (9, 15, 2), (9, 15, 14)] {
                im.line(x0, 8, x1, y1, a[2])
            }
            im.line(4, 7, 1, 6, a[1]);
            im.line(4, 9, 1, 10, a[1]);
            im.thick(4.0, 8.0, 12.0, 8.0, 1.0, a[1]);
            im.line(4, 8, 11, 8, b[2]);
            for (x, y) in [(0, 2), (1, 14), (15, 2), (15, 14)] {
                im.set(x, y, rgb(0xb8dce8))
            }
        }
        _ => return false,
    }
    true
}

/// How big the picture of a live one is. Its middle is the middle of the picture.
pub const SPAN: i32 = 12;
/// One of them alive, facing right. `f`: 0 or 1, for its wings or its legs.
pub fn live(d: &ItemDef, f: u32) -> Img {
    let mut im = Img::new(SPAN, SPAN);
    let (a, b) = (ramp(d.a), ramp(d.b));
    let dark = rgb(0x2a2226);
    match d.shape.as_str() {
        "butterfly" | "moth" => {
            let big = d.price > 100;
            if f == 0 {
                let w = 3 + big as i32;
                im.rect(5 - w, 3, w, 3, a[2]);
                im.rect(7, 3, w, 3, a[1]);
                im.rect(6 - w, 6, w - 1, 2, a[3]);
                im.rect(7, 6, w - 1, 2, a[2]);
                im.set(6 - w, 4, b[2]);
                im.set(5 + w, 4, b[2])
            } else {
                // folded up over its back
                let y = 1 - big as i32;
                im.rect(3, y, 2, 3, a[2]);
                im.rect(4, y + 3, 1, 3, a[3]);
                im.rect(7, y, 2, 3, a[1]);
                im.rect(7, y + 3, 1, 3, a[2]);
                im.set(3, y + 1, b[2])
            }
            im.rect(5, 3, 2, 5, dark)
        }
        "dragonfly" | "lacewing" => {
            let y = if f == 0 { 1 } else { 3 };
            im.rect(5, y, 1, 5 - y, b[3]);
            im.rect(7, y, 1, 5 - y, b[2]);
            im.rect(5, 6, 1, 5 - y, b[2]);
            im.rect(7, 6, 1, 5 - y, b[3]);
            im.rect(1, 5, 9, 1, a[2]);
            im.set(1, 5, a[1]);
            im.rect(9, 4, 2, 2, a[3])
        }
        "bee" => {
            im.rect(4, 5, 5, 4, a[2]);
            im.rect(4, 5, 5, 1, a[3]);
            im.rect(5, 5, 1, 4, b[1]);
            im.rect(7, 5, 1, 4, b[1]);
            im.rect(8, 6, 2, 2, b[1]);
            im.rect(5, 3 - f as i32, 3, 2, rgb(0xd8e8ec))
        }
        "hopper" => {
            im.rect(3, 6, 6, 2, a[2]);
            im.rect(8, 5, 2, 2, a[3]);
            im.set(9, 5, dark);
            if f == 0 {
                im.line(4, 7, 5, 4, a[1]);
                im.line(5, 4, 2, 8, a[0])
            } else {
                im.line(4, 7, 1, 10, a[1])
            }
            im.set(7, 8, a[0])
        }
        "skater" => {
            im.rect(4, 5, 5, 1, a[1]);
            let d = f as i32;
            im.line(5, 5, 2 + d, 2, a[2]);
            im.line(5, 5, 2 + d, 8, a[2]);
            im.line(7, 5, 10 - d, 2, a[2]);
            im.line(7, 5, 10 - d, 8, a[2])
        }
        s => {
            // everything that goes on foot
            let (w, h) = match s {
                "stag" => (6, 4),
                "louse" => (5, 3),
                _ if d.id == "firefly" => (3, 2),
                _ => (4, 4),
            };
            let (x, y) = (6 - w / 2, 9 - h);
            for k in 0..3 {
                im.set(x + k * 2 - f as i32 % 2, 9, dark)
            }
            im.rect(x, y, w, h, a[2]);
            im.rect(x, y, w, 1, a[3]);
            im.set(x, y, 0);
            im.set(x + w - 1, y, 0);
            im.rect(x + w, y + 1, 1, h - 1, dark);
            match s {
                "stag" => {
                    im.line(x + w + 1, y + 1, x + w + 3, y, b[2]);
                    im.set(x + w + 3, y + 1, b[2])
                }
                "weevil" => im.line(x + w + 1, y + 2, x + w + 2, y + 3, b[1]),
                "louse" => {
                    for k in 0..w / 2 {
                        im.rect(x + 1 + k * 2, y, 1, h, a[1])
                    }
                }
                _ => {
                    im.set(x + 1, y + 1, b[2]);
                    im.set(x + 2, y + h - 2, b[2])
                }
            }
        }
    }
    im.outline();
    im
}
