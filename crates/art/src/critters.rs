//! Farm animals, cave monsters and small ambient creatures.
use crate::canvas::*;
use sim::farm::animal_kind;
use sim::Dir;
use std::f32::consts::{FRAC_PI_4, TAU};

/// 32x28 frame, facing right. `f` 0..3 walk, 4 eating, 5 lying down.
pub fn animal(kind: &str, coat: u8, baby: bool, dir: Dir, f: u8) -> Img {
    if dir == Dir::Left {
        return animal(kind, coat, baby, Dir::Right, f).flip();
    }
    let k = animal_kind(kind);
    let (a, b) = k.coats[coat as usize % k.coats.len()];
    let (ra, rb) = (ramp(a), ramp(b));
    let mut im = Img::new(32, 28);
    let dark = rgb(0x2a1c30);
    let gy = 26;
    let st = if f == 1 {
        1
    } else if f == 3 {
        -1
    } else {
        0
    };
    let eat = f == 4;
    let front = dir == Dir::Down;
    let back = dir == Dir::Up;
    let orange = ramp(0xf0a030);
    match kind {
        "chicken" | "duck" => {
            let s = if baby { 0.62 } else { 1.0 };
            let col = if baby { 0xffe070 } else { a };
            let rc = ramp(col);
            let (bx, by) = (15.0, gy as f32 - 3.0 - 5.0 * s);
            im.rect(13 + st, gy - 3, 1, 3, orange[1]);
            im.rect(17 - st, gy - 3, 1, 3, orange[2]);
            im.rect(12 + st, gy - 1, 3, 1, orange[1]);
            im.rect(16 - st, gy - 1, 3, 1, orange[2]);
            let (hx, hy) = if eat {
                (bx + 7.0 * s, by + 4.0 * s)
            } else if front || back {
                (bx, by - 6.0 * s)
            } else {
                (bx + 5.0 * s, by - 6.0 * s)
            };
            if !front && !back {
                im.poly(
                    &[(bx - 8.0 * s, by - 6.0 * s), (bx - 2.0, by - 2.0), (bx - 4.0 * s, by + 3.0)],
                    if baby { rc[2] } else { rb[2] },
                )
            }
            im.ball(bx, by, 6.5 * s, 5.2 * s, col);
            im.ball(hx, hy, 3.6 * s, 3.6 * s, col);
            if !eat {
                im.ball((bx + hx) / 2.0 + 0.5, (by + hy) / 2.0, 3.2 * s, 3.4 * s, col)
            }
            if !baby {
                im.ell(bx - 1.0, by + 0.5, 3.8, 2.8, rb[2]);
                im.ell(bx - 1.0, by - 0.4, 3.6, 2.2, rc[3 - (coat == 2) as usize]);
            }
            if kind == "chicken" && !baby {
                im.rect(hx as i32 - 1, hy as i32 - 5, 3, 2, rgb(0xe03c40));
                im.set(hx as i32 + 1, hy as i32 - 6, rgb(0xf06060));
                if !back {
                    im.rect(hx as i32 + if front { 0 } else { 2 }, hy as i32 + 2, 1, 2, rgb(0xe03c40))
                }
            }
            if kind == "duck" && !baby && coat == 2 {
                im.rect(hx as i32 - 2, hy as i32 + 2, 5, 1, rgb(0xffffff))
            }
            if !back {
                let bw = if kind == "duck" { 4 } else { 2 };
                if front {
                    im.rect(hx as i32 - 1, hy as i32 + 1, 3, 2, orange[2]);
                    im.set(hx as i32 - 3, hy as i32 - 1, dark);
                    im.set(hx as i32 + 2, hy as i32 - 1, dark)
                } else {
                    im.rect((hx + 3.0 * s) as i32, hy as i32, bw, 1, orange[3]);
                    im.rect((hx + 3.0 * s) as i32, hy as i32 + 1, bw, 1, orange[1]);
                    im.rect(hx as i32 + 1, hy as i32 - 1, 1, 2, dark)
                }
            }
        }
        "rabbit" => {
            let s = if baby { 0.7 } else { 1.0 };
            let hop = if f % 2 == 1 { -2.0 } else { 0.0 };
            let by = gy as f32 - 5.0 * s + hop;
            im.ball(14.0, by, 6.5 * s, 5.0 * s, a);
            if !front && !back {
                im.ball(14.0 - 6.5 * s, by - 1.0, 2.2, 2.2, 0xffffff)
            }
            let (hx, hy) =
                if front || back { (14.0, by - 5.0 * s) } else { (14.0 + 5.5 * s, by - 4.0 * s + if eat { 3.0 } else { 0.0 }) };
            for d in [-1.5, 1.5] {
                im.ell(hx + d - 1.0, hy - 6.0 * s, 1.5, 4.2 * s, ra[2]);
                im.line((hx + d - 1.0) as i32, (hy - 8.0 * s) as i32, (hx + d - 1.0) as i32, (hy - 5.0 * s) as i32, rgb(0xf0a8b0))
            }
            im.ball(hx, hy, 4.0 * s, 3.6 * s, a);
            if front || back {
                for x in [10, 15] {
                    im.rect(x, gy - 2, 3, 2, ra[3])
                }
                if back {
                    im.ball(14.0, by + 1.5 * s, 2.6 * s + 0.4, 2.4 * s + 0.4, 0xffffff)
                }
            } else {
                im.rect(12, gy - 2, 4, 2, ra[3]);
                im.rect(17, gy - 2, 3, 2, ra[2])
            }
            if front {
                im.set(hx as i32 - 2, hy as i32, dark);
                im.set(hx as i32 + 2, hy as i32, dark);
                im.set(hx as i32, hy as i32 + 1, rgb(0xf08090))
            } else if !back {
                im.rect(hx as i32 + 1, hy as i32 - 1, 1, 2, dark);
                im.set((hx + 3.5 * s) as i32, hy as i32, rgb(0xf08090))
            }
        }
        _ => {
            let s = if baby { 0.66 } else { 1.0 };
            let woolly = matches!(kind, "sheep" | "alpaca");
            let (len, hgt, leg) = match kind {
                "pig" => (9.0, 5.8, 4.0),
                "goat" => (7.5, 4.8, 6.0),
                "alpaca" => (7.0, 5.0, 7.0),
                "sheep" => (8.0, 6.0, 5.0),
                _ => (9.5, 6.2, 5.5),
            };
            let (len, hgt, leg) = (len * s, hgt * s, leg * s);
            let by = gy as f32 - leg - hgt * 0.8;
            let skin = if woolly { rb } else { ra };
            let hoof = rgb(0x4a3438);
            let lw = if s < 1.0 { 2 } else { 3 };
            if front || back {
                for x in [-1.0f32, 1.0] {
                    let up = if (x > 0.0) == (st > 0) && st != 0 { 1 } else { 0 };
                    im.rect((15.5 + x * hgt * 0.55) as i32 - 1, (gy as f32 - leg) as i32 - 1, lw, leg as i32 + 1 - up, skin[1]);
                    im.rect((15.5 + x * hgt * 0.55) as i32 - 1, gy - 2 - up, lw, 2, hoof)
                }
                im.ball(16.0, by, hgt * 1.12, hgt * 1.1, a);
            } else {
                for (i, x) in [-0.72f32, -0.34, 0.42, 0.78].iter().enumerate() {
                    let o = if i % 2 == 0 { st } else { -st };
                    let c = if i % 2 == 0 { skin[1] } else { skin[2] };
                    im.rect((15.0 + x * len) as i32 + o - 1, (gy as f32 - leg) as i32 - 2, lw, leg as i32 + 2, c);
                    im.rect((15.0 + x * len) as i32 + o - 1, gy - 2, lw, 2, hoof)
                }
                if woolly {
                    for i in 0..9 {
                        let t = i as f32 / 9.0 * TAU;
                        im.ball(15.0 + t.cos() * len * 0.8, by + t.sin() * hgt * 0.62, hgt * 0.52, hgt * 0.5, a)
                    }
                    im.ell(15.0, by, len * 0.8, hgt * 0.62, ra[2]);
                    for i in 0..7 {
                        let (x, y) = (15.0 + (hf(i, 1, 5) - 0.5) * len * 1.5, by + (hf(i, 2, 5) - 0.6) * hgt);
                        im.over(x as i32, y as i32, ra[1]);
                        im.over(x as i32 + 1, y as i32 - 1, ra[4])
                    }
                } else {
                    im.ball(15.0, by, len, hgt, a);
                    im.ell(15.0, by + hgt * 0.72, len * 0.72, hgt * 0.25, ra[1])
                }
                // tail
                match kind {
                    "pig" => {
                        im.set((15.0 - len) as i32 - 1, by as i32 - 2, ra[1]);
                        im.set((15.0 - len) as i32 - 2, by as i32 - 3, ra[1]);
                        im.set((15.0 - len) as i32 - 1, by as i32 - 4, ra[1])
                    }
                    "cow" => {
                        im.line((15.0 - len) as i32, by as i32 - 3, (14.0 - len) as i32, by as i32 + 3, ra[1]);
                        im.rect((13.0 - len) as i32, by as i32 + 3, 2, 2, rb[1])
                    }
                    _ => im.ball(15.0 - len, by - 2.0, 2.0, 2.0, a),
                }
            }
            // markings
            if kind == "cow" && !front {
                for (x, y, r) in [(-4.0, -2.0, 3.0), (3.0, 1.0, 2.6), (-1.0, 3.0, 1.8)] {
                    let r = r * s;
                    im.ell_with(15.0 + x * s, by + y * s, r * 1.2, r, |_, _, _, _| rb[2]);
                }
                let m = im.clone();
                for y in 0..28 {
                    for x in 0..32 {
                        if m.get(x, y) == rb[2] && ((x as f32 - 15.0) / len).powi(2) + ((y as f32 - by) / hgt).powi(2) > 1.0 {
                            im.set(x, y, 0)
                        }
                    }
                }
            }
            if kind == "cow" && !baby && !front && !back {
                im.ell(11.0, by + hgt - 0.5, 2.4, 1.6, rgb(0xf4b0b0))
            }
            // neck and head
            let (hx, hy) = if front {
                (16.0, by - hgt * 0.35)
            } else if back {
                (16.0, by - hgt * 0.8)
            } else {
                (15.0 + len + 0.5, by - hgt * 0.45 + if eat { hgt * 1.3 } else { 0.0 })
            };
            let tall = if kind == "alpaca" { 8.0 * s } else { 0.0 };
            if kind == "alpaca" && !eat {
                im.thick(if front || back { 16.0 } else { 14.0 + len * 0.8 }, by - 1.0, hx - 1.0, hy - tall, 2.6 * s, ra[2])
            }
            let hy = if eat { hy } else { hy - tall };
            if back {
                // from behind: ears and horns over the rump, then the tail down the middle
                let hc = if woolly { b } else { a };
                let rh = ramp(hc);
                let hy = hy - if kind == "alpaca" { -1.0 } else { 1.5 * s };
                for d in [-1.0f32, 1.0] {
                    im.ell(hx + d * 4.6 * s, hy, 2.0 * s, 1.2 * s, rh[1]);
                    if kind == "goat" || kind == "cow" && !baby {
                        im.rect((hx + d * 3.4) as i32, hy as i32 - 5, 1, 3, rgb(0xe0d0b0))
                    }
                }
                im.ball(hx, hy, 3.8 * s, 3.4 * s, hc);
                if woolly {
                    for i in 0..8 {
                        let t = i as f32 * FRAC_PI_4;
                        im.ball(16.0 + t.cos() * hgt * 0.72, by + t.sin() * hgt * 0.66, hgt * 0.5, hgt * 0.48, a)
                    }
                    im.ell(16.0, by, hgt * 0.7, hgt * 0.62, ra[2]);
                    for i in 0..6 {
                        let (x, y) = (16.0 + (hf(i, 1, 6) - 0.5) * hgt * 1.5, by + (hf(i, 2, 6) - 0.5) * hgt * 1.4);
                        im.over(x as i32, y as i32, ra[1]);
                        im.over(x as i32 + 1, y as i32 - 1, ra[4])
                    }
                    im.ball(16.0, by + 1.0, 2.0 * s, 2.0 * s, a)
                } else {
                    im.ball(16.0, by, hgt * 1.12, hgt * 1.05, a);
                    if kind == "cow" {
                        im.ell(12.5, by - 1.0, 2.6 * s, 2.4 * s, rb[2]);
                        im.ell(19.5, by + 2.0, 2.0 * s, 1.8 * s, rb[1])
                    }
                    if kind == "pig" {
                        im.rect(16, by as i32 - 1, 2, 1, ra[0]);
                        im.set(17, by as i32, ra[0]);
                        im.set(15, by as i32 + 1, ra[0])
                    } else {
                        let l = if kind == "cow" { (hgt * 0.9) as i32 } else { 2 };
                        im.rect(15, by as i32 - 2, 2, l, ra[1]);
                        im.rect(15, by as i32 - 2, 1, l, ra[3]);
                        if kind == "cow" {
                            im.rect(15, by as i32 - 2 + l, 2, 2, rb[0])
                        }
                    }
                }
            } else {
                let hc = if woolly { b } else { a };
                let rh = ramp(hc);
                for d in [-1.0f32, 1.0] {
                    if front || d < 0.0 {
                        im.ell(hx + d * 4.8 * s - if front { 0.0 } else { -1.0 }, hy - 1.5, 2.2 * s, 1.3 * s, rh[1])
                    }
                }
                if kind == "goat" || kind == "cow" && !baby {
                    let hn = rgb(0xe8dcc0);
                    let (x, y) = (hx as i32, hy as i32);
                    if kind == "cow" {
                        if front {
                            for d in [-1, 1] {
                                im.rect(x + d * 4 - (d > 0) as i32, y - 4, 2, 2, hn);
                                im.rect(x + d * 5 - (d > 0) as i32, y - 6, 1, 2, hn)
                            }
                        } else {
                            im.rect(x - 1, y - 5, 2, 2, hn);
                            im.rect(x, y - 6, 2, 1, hn);
                            im.set(x + 1, y - 7, hn)
                        }
                    } else if front {
                        im.rect(x - 4, y - 6, 1, 3, hn);
                        im.rect(x + 3, y - 6, 1, 3, hn)
                    } else {
                        im.rect(x - 1, y - 5, 2, 2, hn);
                        im.rect(x - 3, y - 6, 3, 1, rgb(0xc8b890));
                        im.rect(x - 4, y - 5, 1, 2, rgb(0xc8b890))
                    }
                }
                im.ball(hx, hy, 4.2 * s, 3.8 * s, hc);
                if woolly {
                    im.ball(hx - 0.5, hy - 3.0 * s, 3.4 * s, 2.0 * s, a)
                }
                let mz = match kind {
                    "pig" => 0xf09890,
                    "cow" => 0xf4c0b8,
                    _ => mix(rgb(hc), rgb(0xffffff), 0.35) & 0xffffff,
                };
                if front {
                    im.ell(hx, hy + 2.6 * s, 2.8 * s, 1.8 * s, rgb(mz));
                    im.set(hx as i32 - 2, hy as i32 + 2, dark);
                    im.set(hx as i32 + 1, hy as i32 + 2, dark);
                    im.rect(hx as i32 - 3, hy as i32 - 1, 1, 2, dark);
                    im.rect(hx as i32 + 2, hy as i32 - 1, 1, 2, dark)
                } else {
                    im.ell(hx + 3.2 * s, hy + 1.4 * s, 2.2 * s, 2.0 * s, rgb(mz));
                    im.set((hx + 4.4 * s) as i32, (hy + 1.0) as i32, dark);
                    im.rect(hx as i32 + 1, hy as i32 - 1, 1, 2, dark);
                    im.over(hx as i32 - 1, hy as i32 + 2, rgb(0xf0a0a0))
                }
                if kind == "goat" && !front {
                    im.rect(hx as i32 + 2, (hy + 3.6 * s) as i32, 1, 3, ra[4])
                }
            }
        }
    }
    im.outline();
    im
}

/// One picture of a monster, moving. Clods at rest use f = 9.
pub fn monster(id: &str, f: u8) -> Img {
    match id {
        "unsaid" => crate::strzyga::strzyga("idle", f as u32 * 2),
        "silter" if f == 9 => crate::beasts::beast(id, "hid", 0),
        "clod" if f == 9 => crate::props::rock(1, 0, 0),
        "deepclod" if f == 9 => crate::props::rock(3, 2, 0),
        _ => crate::beasts::beast(id, "move", f as u32 * 2),
    }
}

/// Butterflies and moths. 8x8.
pub fn ambient(kind: &str, f: u8) -> Img {
    let mut im = Img::new(8, 8);
    match kind {
        "butterfly" => {
            let c = [0xf0a040u32, 0x80a0f0, 0xf080b0][(f / 2) as usize % 3];
            let r = ramp(c);
            if f % 2 == 0 {
                im.rect(0, 1, 3, 3, r[2]);
                im.rect(4, 1, 3, 3, r[1]);
                im.rect(1, 4, 2, 2, r[3]);
                im.rect(4, 4, 2, 2, r[2])
            } else {
                im.rect(2, 1, 1, 4, r[2]);
                im.rect(4, 1, 1, 4, r[1])
            }
            im.rect(3, 1, 1, 5, rgb(0x2a1c30))
        }
        "moth" => {
            let r = ramp(0xd8c4f8);
            if f % 2 == 0 {
                im.rect(0, 1, 3, 4, r[2]);
                im.rect(4, 1, 3, 4, r[3])
            } else {
                im.rect(2, 0, 1, 5, r[2]);
                im.rect(4, 0, 1, 5, r[3])
            }
            im.rect(3, 1, 1, 5, rgb(0xffe8a0))
        }
        _ => {}
    }
    im
}

/// A songbird come to drink: 0 upright, 1 looking back, 2 dipping its beak, 3 and 4 flying. Drawn facing right.
pub fn bather(coat: u32, f: u32) -> Img {
    let mut im = Img::new(16, 14);
    let (back, breast) = [(0x7a6450, 0xc8683c), (0x54707c, 0xd8b45c), (0x5c5850, 0xb8a88c)][coat as usize % 3];
    let (b, r) = (rgb(back), rgb(breast));
    let (hx, hy) = [(9.4, 3.8), (6.0, 3.8), (11.6, 8.2), (10.6, 5.0), (10.6, 5.0)][f as usize % 5];
    // tail, body, breast
    im.thick(4.0, 8.4, 0.8, if f == 2 { 6.4 } else { 10.0 }, 0.8, tone(b, -1.2));
    im.ell(7.0, 7.6, 4.0, 3.2, b);
    im.ell(6.4, 6.6, 2.8, 1.8, tone(b, 0.9));
    im.ell(9.0, 8.4, 2.3, 2.3, r);
    im.ell(8.2, 9.8, 1.8, 0.8, tone(rgb(0xe8dcc4), -0.3));
    // head, eye and beak
    let way = if f == 1 { -1.0 } else { 1.0 };
    im.ell(hx, hy, 2.5, 2.4, b);
    im.ell(hx - 0.4, hy - 0.8, 1.6, 1.0, tone(b, 1.1));
    im.ell(hx + way * 0.8, hy + 1.2, 1.4, 1.0, r);
    im.set((hx + way * 1.2).round() as i32, hy as i32, rgb(0x1c1618));
    im.rect((hx + way * 3.0).round() as i32, hy as i32 + (f == 2) as i32, 1, 1, rgb(0xd8a040));
    match f {
        3 => {
            im.poly(&[(4.0, 6.0), (9.0, 6.0), (4.0, 0.0), (2.0, 1.0)], tone(b, -0.6));
            im.line(3, 1, 7, 5, tone(b, 0.8))
        }
        4 => {
            im.poly(&[(4.0, 7.0), (9.0, 7.0), (5.0, 13.0), (3.0, 12.0)], tone(b, -0.8));
            im.line(4, 7, 8, 7, tone(b, 0.8))
        }
        _ => {
            im.ell(5.6, 7.8, 2.6, 1.6, tone(b, -0.9));
            im.line(4, 7, 7, 7, tone(b, 0.3));
            im.set(7, 11, rgb(0x7a5038));
            im.set(9, 11, rgb(0x7a5038));
        }
    }
    im.outline();
    im
}
