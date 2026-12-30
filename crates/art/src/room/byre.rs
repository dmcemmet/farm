//! What the hens and the cattle live with.
use super::*;

const STRAW: u32 = 0xdcb04c;

fn straw(im: &mut Img, x: i32, y: i32, w: i32, h: i32, n: i32, seed: u32) {
    let r = ramp(STRAW);
    for i in 0..n {
        let (a, b) = (x + (hash(i, 1, seed) % w as u32) as i32, y + (hash(i, 2, seed) % h as u32) as i32);
        let up = (hash(i, 3, seed) % 3) as i32 - 1;
        im.line(a, b, a + 3, b + up, r[1 + (i % 4) as usize])
    }
}

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, lit, .. } = ask;
    let mut im;
    match kind {
        "nestbox" => {
            // two rows of boxes under a sloping lid, straw hanging out of each
            im = Img::new(64, 42);
            bx(&mut im, 0, 0, 64, 8, 33, OAK);
            for row in 0..2 {
                for i in 0..4 {
                    let (x, y) = (2 + i * 15, 10 + row * 15);
                    im.rect(x, y, 14, 12, rgb(0x3c2820));
                    im.rect(x, y, 14, 2, rgb(0x281a18));
                    im.ell(x as f32 + 7.0, y as f32 + 10.0, 7.0, 4.0, ramp(STRAW)[1]);
                    straw(&mut im, x, y + 7, 11, 5, 12, (row * 4 + i) as u32 + 5);
                    if (hash(i, row, var + 3) % 3) == 0 {
                        let c = [0xf4e8d4, 0xd8a878][(hash(i, row, 8) % 2) as usize];
                        im.ball(x as f32 + 7.0, y as f32 + 8.0, 2.4, 2.8, c)
                    }
                    im.rect(x - 1, y + 12, 16, 2, ramp(PALE)[3]);
                    im.rect(x - 1, y + 14, 16, 1, ramp(DARK)[1])
                }
            }
            for x in [0, 62] {
                post(&mut im, x, 8, 2, 33, DARK)
            }
        }
        "roost" => {
            // three rails, each a step higher than the last
            im = Img::new(48, 36);
            for x in [4, 40] {
                im.thick(x as f32 + 1.0, 34.0, x as f32 + 1.0, 4.0, 1.6, ramp(DARK)[1]);
                im.thick(x as f32, 34.0, x as f32, 4.0, 0.8, ramp(DARK)[3])
            }
            for (i, y) in [4, 14, 24].into_iter().enumerate() {
                let r = ramp(if i == 1 { PALE } else { OAK });
                im.rect(1, y, 46, 4, r[2]);
                im.rect(1, y, 46, 1, r[4]);
                im.rect(1, y + 3, 46, 1, r[0]);
                for k in 0..5 {
                    im.rect(3 + (hash(k, i as i32, 4) % 40) as i32, y + 2, 4, 1, r[1])
                }
            }
        }
        "feedbin" => {
            // a slant-lidded corn bin with a scoop left on it
            im = Img::new(20, 28);
            bx(&mut im, 0, 4, 20, 10, 14, 0x8c9a7c);
            for y in [18, 23] {
                im.rect(1, y, 18, 1, ramp(0x8c9a7c)[1])
            }
            im.rect(8, 14, 4, 3, rgb(0xc8b070));
            im.ell(9.0, 8.0, 4.5, 2.4, rgb(0x9aa0a0));
            im.ell(9.0, 7.8, 3.2, 1.4, rgb(0xe0b850));
            im.rect(13, 7, 5, 2, rgb(0x70787a))
        }
        "waterbutt" => {
            im = Img::new(20, 28);
            let r = ramp(0x8a6248);
            for x in 0..18 {
                let u = (x as f32 - 8.5) / 9.0;
                let sag = ((1.0 - u * u).max(0.0).sqrt() * 3.0) as i32;
                let c = if x % 4 == 3 {
                    1
                } else if u < -0.5 {
                    3
                } else if u > 0.5 {
                    1
                } else {
                    2
                };
                im.rect(1 + x, 7, 1, 15 + sag, r[c]);
                for y in [11, 19] {
                    im.rect(1 + x, y + sag / 2, 1, 2, rgb(if u < 0.0 { 0xa8b0b0 } else { 0x747c80 }))
                }
            }
            im.ell(10.0, 7.0, 9.0, 4.0, r[4]);
            im.ell(10.0, 7.2, 7.4, 2.8, rgb(0x4a88a8));
            im.ell(8.0, 6.6, 3.0, 0.8, rgb(0xa8dcec))
        }
        "stallrail" => {
            // one tile of the board wall between two stalls, seen along its top
            im = Img::new(8, 30);
            let r = ramp(0xa06c48);
            im.rect(1, 0, 6, 17, r[3]);
            im.rect(1, 0, 1, 17, r[4]);
            im.rect(6, 0, 1, 17, r[1]);
            im.rect(0, 14, 8, 15, r[2]);
            im.rect(0, 14, 8, 2, r[4]);
            im.rect(0, 16, 1, 13, r[3]);
            im.rect(7, 16, 1, 13, r[1]);
            im.rect(0, 27, 8, 2, r[0])
        }
        "stablelamp" => {
            im = Img::new(12, 22);
            im.rect(5, 0, 2, 6, rgb(0x584840));
            im.rect(2, 5, 8, 2, rgb(0x8a7058));
            im.rect(3, 7, 6, 8, rgb(if lit { 0xffe090 } else { 0xb8c8c0 }));
            im.rect(5, 9, 2, 5, rgb(if lit { 0xfffbe0 } else { 0xe0c070 }));
            im.rect(3, 7, 1, 8, rgb(0x6a5444));
            im.rect(8, 7, 1, 8, rgb(0x584840));
            im.rect(2, 15, 8, 3, rgb(0x7a6450))
        }
        "tack" => {
            // a harness and a halter on their pegs
            im = Img::new(32, 26);
            im.rect(0, 2, 32, 3, ramp(OAK)[2]);
            im.rect(0, 2, 32, 1, ramp(OAK)[4]);
            for x in [5, 16, 26] {
                im.rect(x, 4, 2, 3, rgb(0x5a3c2c))
            }
            for (cx, cy, rx, ry, c) in [(6.5f32, 14.0f32, 4.5f32, 8.0f32, 0x8a4c34u32), (17.0, 13.0, 5.0, 6.5, 0x5c4034)] {
                for k in 0..60 {
                    let a = k as f32 / 60.0 * TAU;
                    let (x, y) = ((cx + a.cos() * rx) as i32, (cy + a.sin() * ry) as i32);
                    im.rect(x, y, 2, 2, ramp(c)[if a.cos() < 0.0 { 3 } else { 2 }])
                }
            }
            im.rect(15, 18, 5, 2, rgb(0xd8b860));
            for y in 6..21 {
                im.rect(26 + (y / 3 % 2), y, 2, 1, rgb(if y % 3 == 0 { 0xa88858 } else { 0xd0b080 }))
            }
        }
        "pitchforks" => {
            im = Img::new(16, 28);
            im.rect(0, 6, 16, 2, ramp(OAK)[2]);
            im.rect(0, 6, 16, 1, ramp(OAK)[4]);
            im.rect(4, 1, 2, 25, rgb(0xb08850));
            im.rect(4, 1, 1, 25, rgb(0xd0a868));
            for x in [2, 4, 6] {
                im.rect(x, 1, 1, 7, rgb(0xb0b8bc))
            }
            im.rect(2, 7, 5, 1, rgb(0x889094));
            im.rect(11, 3, 2, 17, rgb(0x9a7044));
            im.rect(9, 19, 6, 7, rgb(0x9aa2a6));
            im.rect(9, 19, 1, 7, rgb(0xd0d8dc))
        }
        _ => return None,
    }
    Some(edged(im))
}
