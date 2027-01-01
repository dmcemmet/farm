//! What thirty winters leave of a ship's cabin.
use super::*;

const WOOD: u32 = 0x84705a;
const SAND: u32 = 0xdcc490;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, lit, .. } = ask;
    let mut im;
    let r = ramp(WOOD);
    let d = ramp(0x4a3c34);
    match kind {
        // strakes stove in, and the weather looking through
        "breach" => {
            im = Img::new(34, 30);
            let sky = rgb(if lit { 0x2c3c50 } else { 0xa8ccd4 });
            for y in 0..30 {
                let (a, b) = ((hash(y / 5, 1, 31 + var) % 8) as i32, (hash(y / 5, 2, 31 + var) % 8) as i32);
                let pinch = ((y - 14).abs() - 8).max(0);
                for x in a + pinch..34 - b - pinch {
                    let sea = y > 17;
                    im.set(
                        x,
                        y,
                        if sea {
                            tone(rgb(if lit { 0x24405c } else { 0x5c9cb4 }), ((x + y * 3) % 7 == 0) as i32 as f32)
                        } else {
                            sky
                        },
                    )
                }
                if y % 5 < 4 {
                    im.rect(a + pinch - 2, y, 2, 1, r[if y % 5 == 0 { 4 } else { 3 }]);
                    im.rect(34 - b - pinch, y, 2, 1, r[1])
                }
            }
            // a rib still in its place across it
            for y in 0..30 {
                let x = 20 - y / 7;
                im.rect(x, y, 4, 1, d[2]);
                im.set(x, y, d[4]);
                im.set(x + 3, y, d[0])
            }
            return Some(im);
        }
        // the deck above coming down: a beam from wall to floor
        "fallenbeam" => {
            im = Img::new(66, 44);
            im.thick(3.0, 5.0, 61.0, 38.0, 4.6, d[0]);
            im.thick(3.0, 4.0, 61.0, 37.0, 3.7, r[2]);
            im.thick(3.5, 2.4, 61.0, 35.4, 1.2, r[4]);
            for k in 0..5 {
                let (x, y) = (9 + k * 11, 8 + k * 6);
                im.line(x, y, x + 7, y + 4, r[1])
            }
            im.rect(0, 0, 6, 3, r[4]);
            for (x, y) in [(14, 9), (46, 27)] {
                im.ell(x as f32, y as f32, 1.6, 1.6, rgb(0x8c5a3c))
            }
            for (x, y, l) in [(34, 40, 13), (50, 42, 11), (20, 36, 9)] {
                im.rect(x, y, l, 2, r[2]);
                im.rect(x, y, l, 1, r[4])
            }
        }
        // boards gone, and the bilge under them
        "rothole" => {
            im = Img::new(34, 26);
            for y in 0..24 {
                let (a, b) = ((hash(y / 6, 3, 33 + var) % 9) as i32, (hash(y / 6, 4, 33 + var) % 9) as i32);
                for x in 1 + a..33 - b {
                    let l = if y < 4 { -2.0 } else { 0.0 };
                    let wave = ((x * 2 + y * 5 + 7) % 23 < 4 && y % 5 == 2) as i32 as f32 * 1.4;
                    im.set(x, y + 1, tone(rgb(0x2e4a50), l + wave))
                }
                if y % 6 != 5 {
                    im.set(a, y + 1, r[4]);
                    im.set(33 - b, y + 1, d[0])
                }
            }
            for x in [9, 22] {
                im.rect(x, 1, 3, 24, d[1]);
                im.rect(x, 1, 1, 24, d[3])
            }
            return Some(im);
        }
        "sanddrift" => {
            im = Img::new(50, 26);
            for x in 0..50 {
                let t = (x as f32 - 24.0) / 25.0;
                let n = (1.0 - t * t).max(0.0).sqrt() * (15.0 + noise(x as f32 / 7.0, 2.0, 34) * 9.0);
                for y in 0..n as i32 {
                    let l =
                        -0.5 + y as f32 * 0.07 - (hash(x, y, 35) % 3) as f32 * 0.3 - if (y + x / 4) % 7 == 0 { 0.7 } else { 0.0 };
                    im.set(x, 25 - y, tone(rgb(SAND), l))
                }
            }
            im.rect(30, 12, 9, 2, r[3]);
            im.ell(14.0, 18.0, 2.4, 1.8, rgb(0xe8b0a0));
            return Some(im);
        }
        "puddle" => {
            im = Img::new(32, 16);
            for y in 0..14 {
                for x in 0..32 {
                    let (a, c) = ((x as f32 - 15.5) / 14.5, (y as f32 - 7.0) / 6.0);
                    let e = a * a + c * c + (noise(x as f32 / 5.0, y as f32 / 3.0, 36 + var) - 0.5) * 0.9;
                    if e < 0.8 {
                        im.set(
                            x,
                            y,
                            if e > 0.66 {
                                0x907a98a0
                            } else if y % 6 == 3 && x % 11 < 5 {
                                0xb0a8c8cc
                            } else {
                                0xa0486470
                            },
                        )
                    }
                }
            }
            return Some(im);
        }
        "seaweed" => {
            im = Img::new(26, 14);
            let g = ramp([0x54683c, 0x6a5c30, 0x3c6450][var as usize % 3]);
            for i in 0..5i32 {
                let (mut x, mut y) = (2.0 + i as f32 * 1.5, 3.0 + (i * 5 % 9) as f32);
                for k in 0..18 {
                    x += 1.1;
                    y += ((k as f32 * 0.55 + i as f32 * 2.1).sin()) * 0.7;
                    im.rect(x as i32, y as i32, 2, 1 + (k % 5 == 2) as i32, g[1 + (i as usize + k / 6) % 3])
                }
            }
            return Some(im);
        }
        // what was a table, on its side, with two legs in the air
        "upturned" => {
            im = Img::new(40, 30);
            for (x, t) in [(7, 3), (30, 6)] {
                im.rect(x, t, 3, 15, r[1]);
                im.rect(x, t, 1, 15, r[3])
            }
            bx(&mut im, 1, 14, 38, 3, 12, WOOD);
            for y in [20, 24] {
                im.rect(2, y, 36, 1, r[1])
            }
            im.line(24, 17, 20, 28, d[0]);
            im.rect(5, 27, 9, 2, r[3])
        }
        // one end of the bunk has gone through the floor, and the blanket with it
        "wrecked_bunk" => {
            im = Img::new(46, 34);
            im.poly(&[(0.0, 7.0), (44.0, 15.0), (44.0, 32.0), (0.0, 25.0)], d[2]);
            im.poly(&[(2.0, 8.0), (43.0, 16.0), (43.0, 24.0), (2.0, 17.0)], rgb(0xa09a80));
            im.poly(&[(15.0, 10.5), (43.0, 16.0), (43.0, 25.0), (21.0, 21.5), (13.0, 19.0)], rgb(0x5a6a62));
            im.line(15, 11, 43, 17, rgb(0x84948a));
            im.poly(&[(3.0, 8.5), (12.0, 10.0), (12.0, 16.0), (3.0, 15.0)], rgb(0xc4bca0));
            im.line(0, 7, 44, 15, d[4]);
            im.line(0, 25, 44, 32, d[0]);
            im.rect(0, 2, 3, 24, d[1]);
            im.rect(0, 2, 1, 24, d[3]);
            im.rect(28, 19, 5, 4, d[0]);
            im.line(30, 24, 36, 30, d[0])
        }
        "chartpapers" => {
            im = Img::new(28, 16);
            for (x, y, w, h, t) in [(1, 3, 11, 8, 0), (10, 7, 12, 8, 1), (17, 1, 9, 7, 2)] {
                im.rect(x, y, w, h, tone(rgb(0xd8ccac), -(t as f32) * 0.4));
                im.rect(x, y + h - 1, w, 1, rgb(0xa89878));
                im.line(x + 2, y + 5, x + w - 3, y + 2, rgb(0x8c6c58));
                im.set(x + 3, y + 2, rgb(0xa84c40))
            }
            return Some(im);
        }
        "deckpost" => {
            im = Img::new(12, 46);
            im.rect(3, 0, 6, 45, r[2]);
            im.rect(3, 0, 1, 45, r[4]);
            im.rect(8, 0, 1, 45, r[0]);
            im.rect(0, 0, 12, 5, r[1]);
            im.rect(0, 0, 12, 1, r[3]);
            for y in [13, 24, 33] {
                im.line(4, y, 7, y + 6, r[1])
            }
            im.rect(5, 15, 3, 1, rgb(0x54545c));
            im.rect(7, 16, 1, 5, rgb(0x54545c))
        }
        "hammock" => {
            im = Img::new(44, 26);
            for x in 4..40 {
                let t = (x - 4) as f32 / 35.0;
                let y = 3 + ((t * std::f32::consts::PI).sin() * 13.0) as i32 + (x > 27) as i32 * 2;
                for k in 0..7 {
                    if !(x > 27 && (hash(x / 2, k, 38) % 4 == 0)) {
                        im.set(x, y + k, tone(rgb(0xa89c80), 0.6 - k as f32 * 0.35 - (x % 5 == 0) as i32 as f32 * 0.5))
                    }
                }
            }
            im.line(0, 0, 4, 4, rgb(0x8c7c60));
            im.line(40, 5, 43, 0, rgb(0x8c7c60))
        }
        _ => return None,
    }
    Some(edged(im))
}
