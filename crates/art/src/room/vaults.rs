//! Below ground, aboard ship, and the smallest room in the house.
use super::*;

const STONE: u32 = 0x8f8a84;

/// A stone chest with a lid, two tiles wide; on some of them somebody lies asleep.
fn tomb(w: i32, var: u32, lady: bool) -> Img {
    let mut im = Img::new(w, 40);
    let c = if lady { 0xb4ac9c } else { [STONE, 0x868890, 0x989080][var as usize % 3] };
    bx(&mut im, 2, 16, w - 4, 10, 13, tone(rgb(c), -0.5) & 0xffffff);
    bx(&mut im, 0, 12, w, 13, 4, c);
    let r = ramp(c);
    // panels along the side
    for k in 0..(w - 6) / 10 {
        let x = 4 + k * 10;
        im.rect(x, 30, 8, 7, r[1]);
        im.rect(x, 30, 8, 1, r[0]);
        im.rect(x, 36, 8, 1, r[4]);
        im.rect(x + 3, 31, 2, 5, r[3]);
        im.rect(x + 2, 32, 4, 1, r[3])
    }
    if lady || var % 2 == 0 {
        let s = tone(rgb(c), 1.1);
        // head on a cushion, hands folded, feet to the right
        im.rect(3, 14, 8, 7, tone(s, -1.0));
        im.ell(8.0, 16.5, 3.2, 3.2, s);
        im.blob(&[(10.0, 13.5), (w as f32 - 8.0, 14.5), (w as f32 - 5.0, 17.0), (w as f32 - 8.0, 20.0), (10.0, 20.5)], s);
        im.line(11, 20, w - 8, 19, tone(s, -1.6));
        for x in (18..w - 10).step_by(5) {
            im.line(x, 15, x + 2, 19, tone(s, -0.8))
        }
        im.rect(13, 15, 4, 3, tone(s, 0.8));
        im.set(7, 16, tone(s, -1.8))
    } else {
        im.rect(4, 15, w - 8, 7, r[2]);
        for k in 0..3 {
            im.rect(7, 16 + k * 2, w - 14 - k * 5, 1, r[0])
        }
    }
    if lady {
        // a ship cut along the front, and a lamp at her feet that nobody has lit for a long time
        let d = rgb(0x4c4844);
        im.blob(
            &[
                (w as f32 / 2.0 - 8.0, 32.0),
                (w as f32 / 2.0 + 9.0, 32.0),
                (w as f32 / 2.0 + 6.0, 36.0),
                (w as f32 / 2.0 - 6.0, 36.0),
            ],
            d,
        );
        im.rect(w / 2, 25, 1, 7, d);
        im.poly(&[(w as f32 / 2.0 + 1.0, 26.0), (w as f32 / 2.0 + 6.0, 31.0), (w as f32 / 2.0 + 1.0, 31.0)], r[4]);
        im.rect(w - 9, 5, 6, 9, rgb(0x54525c));
        im.rect(w - 8, 7, 4, 5, rgb(0x9ca490));
        im.rect(w - 7, 3, 2, 2, rgb(0x54525c))
    }
    edged(im)
}

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, lit, .. } = ask;
    let mut im;
    match kind {
        "tomb" => return Some(tomb(32, var, false)),
        "margery" => return Some(tomb(46, 0, true)),
        "epitaph" => {
            im = Img::new(32, 22);
            im.rect(0, 0, 32, 20, rgb(0xa49c8c));
            im.rect(0, 0, 32, 1, tone(rgb(0xa49c8c), 1.4));
            im.rect(0, 19, 32, 1, tone(rgb(0xa49c8c), -1.8));
            im.rect(2, 2, 28, 16, rgb(0xb8b0a0));
            for (k, w) in [20, 24, 16, 22, 10].into_iter().enumerate() {
                im.rect(16 - w / 2, 4 + k as i32 * 3, w, 1, rgb(0x6c645c))
            }
        }
        "porthole" => {
            im = Img::new(16, 16);
            im.ell(8.0, 8.0, 7.0, 7.0, rgb(0x8c7438));
            im.ell(7.7, 7.6, 6.4, 6.4, rgb(0xc8a458));
            im.ell(8.0, 8.0, 4.8, 4.8, rgb(if lit { 0x3c5468 } else { 0x84b4bc }));
            im.ell(6.6, 6.4, 1.8, 1.6, rgb(if lit { 0x5c7888 } else { 0xc4e0dc }));
            for (x, y) in [(8, 1), (1, 8), (14, 8), (8, 14)] {
                im.set(x, y, rgb(0x6c5828))
            }
            return Some(im);
        }
        "bunk" => {
            im = Img::new(46, 30);
            bx(&mut im, 0, 8, 46, 12, 9, DARK);
            im.rect(2, 9, 42, 10, rgb(0xb4aa90));
            im.rect(3, 10, 9, 7, rgb(0xd4ccb4));
            im.rect(3, 10, 9, 1, rgb(0xece4cc));
            im.rect(14, 9, 30, 10, rgb(0x5c7474));
            for x in (16..44).step_by(6) {
                im.rect(x, 9, 2, 10, rgb(0x748c88))
            }
            im.rect(14, 9, 1, 10, rgb(0x8ca49c));
            im.rect(0, 4, 2, 16, rgb(DARK));
            im.rect(44, 4, 2, 16, rgb(DARK));
            panel(&mut im, 5, 22, 16, 6, DARK, Some((7, 2)));
            panel(&mut im, 25, 22, 16, 6, DARK, Some((7, 2)))
        }
        "seachest" => {
            im = Img::new(30, 24);
            bx(&mut im, 0, 4, 30, 8, 11, 0x6c7c70);
            for x in [3, 24] {
                im.rect(x, 4, 3, 19, rgb(0x4c4a50));
                im.rect(x, 4, 1, 19, rgb(0x74727a))
            }
            im.rect(13, 11, 4, 5, rgb(0xb89850));
            im.rect(14, 13, 2, 2, rgb(0x3c3430));
            im.rect(8, 7, 4, 1, rgb(0xd4ccb0));
            im.rect(14, 7, 3, 1, rgb(0xd4ccb0));
            im.rect(19, 7, 2, 1, rgb(0xd4ccb0))
        }
        // a stall with a door to it. `var` 1: the door is shut, and the little sign has gone round
        "privy" => {
            im = Img::new(20, 44);
            im.rect(0, 0, 20, 44, rgb(0x8c6844));
            im.rect(0, 0, 20, 3, rgb(0xb89060));
            im.rect(0, 0, 20, 1, rgb(0xd4b080));
            im.rect(0, 3, 1, 41, rgb(0xa87c50));
            im.rect(19, 3, 1, 41, rgb(0x64482e));
            if var == 0 {
                im.rect(3, 6, 14, 38, rgb(0x5c5250));
                im.rect(3, 6, 14, 20, rgb(0x746860));
                im.rect(5, 7, 10, 5, rgb(0xa07c54));
                im.rect(9, 12, 2, 10, rgb(0xa8a08c));
                im.rect(14, 12, 1, 8, rgb(0xb89850));
                im.ell(10.0, 29.0, 6.0, 3.6, rgb(0x9c7448));
                im.ell(10.0, 28.6, 6.0, 3.2, rgb(0xc49c6c));
                im.poly(&[(5.0, 31.0), (15.0, 31.0), (13.0, 41.0), (7.0, 41.0)], rgb(0xe8e6dc));
                im.rect(6, 32, 2, 8, rgb(0xfcfcf4));
                im.rect(17, 6, 2, 38, rgb(0xa88058));
                im.rect(17, 6, 1, 38, rgb(0xc8a070))
            } else {
                let c = ramp(0x6c8878);
                im.rect(3, 6, 14, 38, c[2]);
                im.rect(3, 6, 14, 1, c[0]);
                for x in [7, 12] {
                    im.rect(x, 7, 1, 37, c[1])
                }
                for (y, w) in [(12, 0), (13, 0), (14, 4), (15, 2)] {
                    if w == 0 {
                        im.rect(7, y, 2, 1, rgb(0x2c2c30));
                        im.rect(11, y, 2, 1, rgb(0x2c2c30));
                        im.rect(7, y + (y == 13) as i32, 6, 1, rgb(0x2c2c30))
                    } else {
                        im.rect(10 - w / 2, y + 1, w, 1, rgb(0x2c2c30))
                    }
                }
                im.rect(13, 26, 3, 2, rgb(0xb84c40));
                im.rect(3, 42, 14, 2, rgb(0x3c302c))
            }
        }
        // a wooden tub, with a curtain on a rail. `var` 1: the curtain is drawn
        "washtub" => {
            im = Img::new(34, 44);
            let brass = rgb(0xb89850);
            im.rect(1, 2, 2, 38, brass);
            im.rect(31, 2, 2, 38, brass);
            im.rect(0, 1, 34, 2, rgb(0xd4b870));
            for y in 0..11 {
                for x in 3..31 {
                    let e = ((x as f32 - 16.5) / 14.0).powi(2);
                    let y1 = 29 + y + ((1.0 - e).max(0.0).sqrt() * 5.0) as i32 - 3;
                    let c = tone(rgb(0xa87c50), 0.6 - (x as f32 - 9.0) * 0.07 - if x % 5 == 0 { 1.3 } else { 0.0 });
                    im.set(x, y1, if y == 7 { rgb(0x6c6a70) } else { c })
                }
            }
            im.ell(17.0, 27.0, 14.0, 5.5, rgb(0xc89c68));
            im.ell(17.0, 27.4, 12.2, 4.3, rgb(0x88b0b8));
            let cloth = |im: &mut Img, a: i32, b: i32| {
                for x in a..b {
                    let fold = [0.9, 0.3, -0.5, -1.0, -0.2, 0.5][x as usize % 6];
                    let n = 31 + (x % 6 < 3) as i32;
                    for y in 0..n {
                        let band = y == 25 || y == 27;
                        im.set(x, 3 + y, tone(rgb(if band { 0xb87058 } else { 0xe4d8bc }), fold - y as f32 * 0.02))
                    }
                }
            };
            if var == 0 {
                for (x, y) in [(11.0, 26.5), (16.0, 28.5), (22.0, 26.0)] {
                    im.ell(x, y, 2.6, 1.6, rgb(0xf0f6f4))
                }
                cloth(&mut im, 3, 9)
            } else {
                cloth(&mut im, 3, 31)
            }
        }
        _ => return None,
    }
    Some(edged(im))
}
