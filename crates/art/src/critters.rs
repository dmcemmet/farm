//! Farm animals, cave monsters and small ambient creatures.
use crate::canvas::*;
use sim::farm::animal_kind;
use sim::mine::MONSTERS;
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

/// 32x32 frame (the boss uses 64x64). `f` 0..3. Clods at rest use f = 9.
pub fn monster(id: &str, f: u8) -> Img {
    let k = MONSTERS.iter().find(|m| m.id == id).unwrap();
    let (a, b) = k.col;
    let (ra, rb) = (ramp(a), ramp(b));
    let dark = rgb(0x1c1428);
    let white = rgb(0xffffff);
    let t = f as f32 / 4.0 * TAU;
    if id == "gloam" {
        // a tall ragged cloak with branching antlers, and every light it ever swallowed burning in its chest
        let mut im = Img::new(72, 72);
        let sway = |y: f32| (t + y * 0.09).sin() * (y - 24.0).max(0.0) * 0.045;
        let bone = ramp(0x9a8878);
        for s in [-1.0f32, 1.0] {
            let q = t.cos() * 0.5;
            for (x0, y0, x1, y1, w) in [
                (5.0, 16.0, 13.0, 9.0, 1.5),
                (13.0, 9.0, 15.0, 1.0 + q, 1.1),
                (13.0, 9.0, 23.0, 7.0 + q, 1.1),
                (23.0, 7.0 + q, 26.0, 1.0 + q, 0.8),
                (18.0, 8.0, 20.0, 2.0 + q, 0.7),
                (9.0, 12.5, 8.0, 5.0, 0.8),
            ] {
                im.thick(36.0 + s * x0, y0, 36.0 + s * x1, y1, w, bone[if s < 0.0 { 3 } else { 1 }])
            }
        }
        for y in 8..71 {
            let v = y as f32;
            let half = if y < 28 { ((v - 7.5) * 13.0).sqrt() } else { 16.2 + (v - 28.0) * 0.27 };
            for x in 0..72 {
                let u = (x as f32 + 0.5 - 36.0 - sway(v)) / half;
                if u.abs() > 1.0 {
                    continue;
                }
                let hem = 63.0 + (x as f32 * 0.55 + t).sin() * 3.5 + (hash(x / 3, 1, 4) % 7) as f32 - u.abs() * 5.0;
                if v > hem {
                    continue;
                }
                let fold = ((u * 9.0 + (v * 0.07).sin() * 1.4).sin() * if y > 30 { 0.9 } else { 0.2 }).round() * 0.7;
                im.set(x, y, tone(rgb(a), (0.7 - u * 1.1 - (v - 14.0) * 0.022 + fold).clamp(-2.0, 1.7)));
            }
        }
        // hood opening and slanted eyes
        im.ell(36.0, 25.0, 9.5, 9.0, tone(rgb(a), 1.2));
        im.ell(36.0, 25.8, 8.4, 8.4, rgb(0x120c16));
        for s in [-1.0f32, 1.0] {
            im.poly(&[(36.0 + s * 1.6, 27.0), (36.0 + s * 6.8, 22.0), (36.0 + s * 6.4, 26.5), (36.0 + s * 3.0, 28.4)], rb[2]);
            im.rect((36.0 + s * 4.2) as i32, 25, 2, 2, white)
        }
        for (i, x) in (30..42).enumerate() {
            if i % 3 != 2 {
                im.rect(x, 31 + (i % 3) as i32, 1, 2, bone[3])
            }
        }
        // the lights behind its ribs
        let g = t.sin() * 0.8;
        im.ell(36.0, 46.0, 10.5, 10.0, rgb(0x1c121c));
        im.ell(36.0, 47.0, 7.0 + g, 7.0 + g, mix(rgb(0x1c121c), rb[1], 0.55));
        im.ell(36.0, 47.5, 4.6 + g, 5.0 + g, rb[2]);
        im.ell(36.0, 48.0, 2.4, 3.0, rb[4]);
        for i in 0..7 {
            let q = t + i as f32 * 0.9;
            im.rect((36.0 + q.cos() * 7.5) as i32, (46.0 + (q * 2.0).sin() * 7.0) as i32, 1, 1, rb[4])
        }
        for k in 0..3 {
            for s in [-1.0f32, 1.0] {
                im.line(36 + s as i32 * 2, 39 + k * 6, (36.0 + s * 10.0) as i32, 41 + k * 6, bone[2]);
                im.line((36.0 + s * 10.0) as i32, 41 + k * 6, (36.0 + s * 8.0) as i32, 44 + k * 6, bone[1])
            }
        }
        im.rect(35, 38, 2, 17, bone[2]);
        // long hands
        for s in [-1.0f32, 1.0] {
            let y = 50.0 + (t + s).sin() * 2.0;
            im.thick(36.0 + s * 17.0, 34.0, 36.0 + s * 26.0, y - 6.0, 4.0, tone(rgb(a), if s < 0.0 { 0.4 } else { -0.9 }));
            im.thick(36.0 + s * 26.0, y - 6.0, 36.0 + s * 25.0, y, 2.2, tone(rgb(a), if s < 0.0 { 0.9 } else { -0.5 }));
            for q in -1i32..=1 {
                im.thick(36.0 + s * 25.0, y, 36.0 + s * 25.0 + q as f32 * 3.2 - s, y + 8.0 - q.abs() as f32, 0.7, bone[3])
            }
        }
        im.outline();
        return im;
    }
    if id == "unsaid" {
        // windings of grey linen with nothing in them, a lidded bowl where there ought to be a face, and two hands held over it
        let mut im = Img::new(72, 72);
        let sway = |y: f32| (t + y * 0.08).sin() * (y - 20.0).max(0.0) * 0.05;
        for y in 20..70 {
            let v = y as f32;
            let half = if y < 30 {
                7.0 + (v - 20.0).sqrt() * 3.0
            } else {
                16.5 - (v - 30.0) * 0.05 + ((v - 50.0).max(0.0)).powf(1.2) * 0.3
            };
            for x in 0..72 {
                let u = (x as f32 + 0.5 - 36.0 - sway(v)) / half;
                let hem = 62.0 + (x as f32 * 0.7 + t).sin() * 3.0 + (hash(x / 4, 2, 9) % 8) as f32 - u.abs() * 4.0;
                if u.abs() > 1.0 || v > hem {
                    continue;
                }
                // each turn of the cloth goes round and a little down
                let turn = v + u * u * 5.0 + u * 4.0 * if (y / 9) % 2 == 0 { 1.0 } else { -1.0 };
                let k = turn.rem_euclid(5.5);
                let l = 1.0 - (u + 0.35).abs() * 1.7
                    + if k < 1.0 {
                        -1.7
                    } else if k < 2.2 {
                        0.7
                    } else {
                        0.0
                    };
                im.set(x, y, tone(rgb(a), l.clamp(-2.6, 1.9)))
            }
        }
        // mouths, every one of them shut
        for (i, (x, y)) in [(28, 38), (42, 42), (33, 49), (45, 53), (26, 56)].into_iter().enumerate() {
            let x = x + sway(y as f32) as i32;
            let open = (f as usize + i) % 4 == 0;
            im.rect(x - 3, y, 7, 1, rgb(0x4c4038));
            im.rect(x - 2, y + 1, 5, 1, rgb(if open { 0x2c2420 } else { 0x8c7c70 }));
            for s in [-2, 0, 2] {
                im.rect(x + s, y - 1, 1, 3, ra[0])
            }
        }
        // loose ends, trailing
        for s in [-1.0f32, 1.0] {
            let w = (t + s).sin() * 3.0;
            im.thick(36.0 + s * 15.0, 32.0, 36.0 + s * 25.0, 42.0 + w, 1.6, ra[if s < 0.0 { 3 } else { 1 }]);
            im.thick(36.0 + s * 25.0, 42.0 + w, 36.0 + s * 28.0, 54.0 - w, 1.1, ra[if s < 0.0 { 3 } else { 1 }])
        }
        // the bowl, and the lid that never stays still
        let c = ramp(0xb89c74);
        let lift = [0, 1, 3, 1][f as usize % 4];
        im.ell(36.0, 18.0, 13.0, 10.0, c[2]);
        im.ell(33.0, 20.0, 8.0, 6.5, c[3]);
        im.rect(22, 8, 29, 6, 0);
        im.ell(36.0, 13.0, 13.5, 3.4, rgb(0x1c1614));
        for s in [-5, 5] {
            im.rect(36 + s - 1, 12 - lift / 2, 2, 2, rb[4])
        }
        im.ell(36.0, 9.5 - lift as f32, 13.5, 3.6, c[2]);
        im.ell(35.0, 7.5 - lift as f32, 10.0, 3.0, c[3]);
        im.rect(34, 2 - lift.min(2), 4, 4, c[4]);
        im.line(44, 14, 41, 19, c[0]);
        im.line(41, 19, 43, 24, c[0]);
        // long hands, crossed where it would speak from
        let h = ramp(0xcabfae);
        for s in [-1.0f32, 1.0] {
            let k = if s < 0.0 { 3 } else { 2 };
            im.thick(36.0 + s * 14.0, 36.0, 36.0 + s * 17.0, 29.0, 3.0, ra[k - 1]);
            im.thick(36.0 + s * 17.0, 29.0, 36.0 + s * 7.0, 24.0, 2.2, h[k]);
            for q in 0..4 {
                im.thick(
                    36.0 + s * 7.0,
                    23.0 + q as f32 * 1.6,
                    36.0 - s * 4.0,
                    19.5 + q as f32 * 2.2,
                    0.7,
                    h[if q % 2 == 0 { k + 1 } else { k }],
                )
            }
        }
        im.outline();
        return im;
    }
    let mut im = Img::new(32, 32);
    let gy = 29.0;
    match id {
        "slime" | "tideslime" | "magslime" => {
            let q = [0.0, 1.2, 0.0, -1.4][f as usize % 4];
            let (rx, ry) = (9.0 + q, 7.6 - q);
            im.ball(16.0, gy - ry + 1.0, rx, ry, a);
            im.ell(12.5, gy - ry * 1.5, 2.4, 1.6, rb[4]);
            im.set(20, (gy - ry * 1.3) as i32, rb[3]);
            for s in [-3i32, 3] {
                im.rect(16 + s - 1, (gy - ry) as i32, 2, 3, dark);
                im.set(16 + s - 1, (gy - ry) as i32, white)
            }
            im.rect(15, (gy - ry) as i32 + 4, 3, 1, ra[0]);
            // light passes through: a bright belly, bubbles, a glint low on the far side
            for (x, y) in [(10.0, 0.2), (21.5, -0.35), (18.0, 0.62)] {
                im.over(x as i32, (gy - ry + y * ry) as i32, ra[4])
            }
            im.ell(16.0, gy - 1.6, rx * 0.5, 1.0, ra[3]);
            im.line((16.0 + rx * 0.72) as i32, (gy - ry * 0.75) as i32, (16.0 + rx * 0.5) as i32, (gy - 2.5) as i32, ra[3]);
            if id == "magslime" {
                for i in 0..5 {
                    im.over(9 + i * 3, (gy - 3.0) as i32 - (i % 2), rb[3])
                }
                im.poly(&[(13.0, gy - ry * 2.0 + 2.0), (16.0, gy - ry * 2.0 - 4.0 + q), (19.0, gy - ry * 2.0 + 2.0)], rb[2])
            }
            if id == "tideslime" {
                im.ell(16.0, gy - ry * 2.0 + 0.5, 2.0, 2.0, rb[3])
            }
            if id == "slime" {
                im.line(16, (gy - ry * 2.0) as i32 + 1, 18, (gy - ry * 2.0) as i32 - 3, rgb(0x50903c));
                im.ell(19.0, gy - ry * 2.0 - 3.0, 2.0, 1.2, rgb(0x80d050))
            }
        }
        "bat" | "cinderbat" | "ghostbat" => {
            let w = [-6.0, -1.0, 5.0, -1.0][f as usize % 4];
            // each wing is a skin stretched between fingers, scalloped along the back edge
            for s in [-1.0f32, 1.0] {
                let sh = (16.0 + s * 3.0, 15.0);
                let el = (16.0 + s * 8.0, 11.0 + w * 0.7);
                let tips = [
                    (16.0 + s * 15.0, 13.0 + w * 1.2),
                    (16.0 + s * 13.0, 19.0 + w * 0.9),
                    (16.0 + s * 8.5, 21.0 + w * 0.5),
                    (16.0 + s * 4.0, 20.0),
                ];
                im.poly(&[sh, el, tips[0]], ra[2]);
                for k in 0..3 {
                    let (p, q) = (tips[k], tips[k + 1]);
                    let m = ((p.0 + q.0) / 2.0 * 0.72 + el.0 * 0.28, (p.1 + q.1) / 2.0 * 0.72 + el.1 * 0.28);
                    im.poly(&[el, p, m, q], ra[if k == 1 { 1 } else { 2 }]);
                    im.line(el.0 as i32, el.1 as i32, p.0 as i32, p.1 as i32, rb[1])
                }
                im.line(sh.0 as i32, sh.1 as i32, el.0 as i32, el.1 as i32, rb[2]);
                im.line(el.0 as i32, el.1 as i32, tips[0].0 as i32, tips[0].1 as i32, rb[2]);
            }
            im.ball(16.0, 18.0, 4.2, 5.0, a);
            im.ell(16.0, 20.0, 2.4, 2.6, ra[3]);
            for x in [14, 17] {
                im.rect(x, 23, 1, 2, ra[1])
            }
            im.ball(16.0, 14.0, 4.8, 4.2, a);
            for s in [-1.0f32, 1.0] {
                im.poly(
                    &[(16.0 + s * 1.5, 11.0), (16.0 + s * 5.5, 5.0), (16.0 + s * 5.0, 13.0)],
                    ra[if s < 0.0 { 3 } else { 1 }],
                );
                im.line((16.0 + s * 4.0) as i32, 8, (16.0 + s * 4.0) as i32, 11, rgb(0xd89098))
            }
            for s in [-2i32, 2] {
                im.rect(16 + s - 1, 15, 2, 2, rb[4]);
                im.set(16 + s, 15, dark)
            }
            im.rect(15, 17, 2, 1, ra[0]);
            im.set(14, 18, white);
            im.set(17, 18, white);
        }
        "clod" | "deepclod" => {
            if f == 9 {
                return crate::props::rock(if id == "clod" { 1 } else { 3 }, if id == "clod" { 0 } else { 2 }, 0);
            }
            let o = [0.0, -1.0, 0.0, -1.0][f as usize % 4];
            use crate::props::stone;
            for s in [-1.0f32, 1.0] {
                stone(&mut im, 16.0 + s * 5.0, 27.4 + if (s > 0.0) == (o < 0.0) { -0.8 } else { 0.0 }, 3.6, 2.6, 4, a, 0.8)
            }
            stone(&mut im, 16.0, 18.0 + o, 10.4, 9.6, if id == "clod" { 5 } else { 12 }, a, 1.0);
            for s in [-1.0f32, 1.0] {
                stone(&mut im, 16.0 + s * 11.6, 21.5 - o * s, 3.4, 4.0, 7, a, if s < 0.0 { 1.1 } else { 0.8 })
            }
            for (x, y, q) in [(11.0, 11.5, 2.6), (15.0, 9.8, 2.0), (22.5, 15.0, 2.0), (9.5, 24.0, 1.8)] {
                stone(&mut im, x, y + o, q, q, 9, b, 1.3)
            }
            for x in [12, 18] {
                im.rect(x - 1, 17 + o as i32, 5, 5, ra[0])
            }
            for x in [12, 18] {
                im.rect(x, 18 + o as i32, 3, 3, dark);
                im.rect(x + 1, 18 + o as i32, 1, 2, rgb(0xffe070))
            }
            im.line(10, 16 + o as i32, 14, 17 + o as i32, ra[4]);
            im.line(17, 17 + o as i32, 21, 16 + o as i32, ra[3]);
            im.rect(13, 24 + o as i32, 7, 2, dark);
            for x in [14, 16, 18] {
                im.set(x, 24 + o as i32, ra[4])
            }
        }
        "crab" => {
            let o = if f % 2 == 1 { 1 } else { 0 };
            for i in 0..3 {
                for s in [-1i32, 1] {
                    im.line(16 + s * 6, 22 + i, 16 + s * (10 + i), 27 + ((i + o) % 2), ra[1])
                }
            }
            im.ball(16.0, 21.0, 8.5, 5.8, a);
            for s in [-1.0, 1.0] {
                im.ball(16.0 + s * 11.5, 16.0 - o as f32, 3.6, 3.2, a);
                im.line((16.0 + s * 10.0) as i32, 12 - o, (16.0 + s * 12.0) as i32, 15 - o, 0);
                im.line((16.0 + s * 8.0) as i32, 19, (16.0 + s * 10.0) as i32, 18, ra[1]);
                im.line((16.0 + s * 3.0) as i32, 16, (16.0 + s * 3.0) as i32, 13, ra[2]);
                im.rect((16.0 + s * 3.0) as i32 - 1, 11, 2, 2, white);
                im.set((16.0 + s * 3.0) as i32, 12, dark)
            }
            im.ell(16.0, 17.0, 2.6, 2.2, rgb(0xffe080));
            im.set(15, 16, white);
        }
        "jelly" => {
            for i in 0..5 {
                let x = 10 + i * 3;
                im.line(x, 18, x + ((t + i as f32).sin() * 2.0) as i32, 27, ra[1 + (i % 2) as usize])
            }
            im.ell_with(16.0, 16.0, 8.5, 8.5, |dx, dy, _, _| {
                if dy > 0.35 {
                    0
                } else if dy > 0.15 {
                    rb[2]
                } else if dx < -0.3 && dy < -0.3 {
                    rb[4]
                } else {
                    ra[2]
                }
            });
            for s in [-3i32, 2] {
                im.rect(16 + s, 14, 2, 2, dark)
            }
            im.ell(16.0, 11.0, 2.5, 2.0, rb[3]);
        }
        "sporeling" => {
            let o = if f % 2 == 1 { 1 } else { 0 };
            im.rect(11 + o, 26, 4, 3, rgb(0xc8b090));
            im.rect(18 - o, 26, 4, 3, rgb(0xc8b090));
            im.ball(16.0, 22.0, 5.5, 5.5, 0xf0e0c4);
            im.ell_with(16.0, 16.0, 11.0, 9.5, |dx, dy, x, y| {
                if dy > 0.25 {
                    0
                } else if dy > 0.08 {
                    ra[0]
                } else if hash(x / 3, y / 3, 6) % 5 == 0 {
                    rb[2]
                } else if dx > 0.4 {
                    ra[1]
                } else if dx < -0.3 && dy < -0.4 {
                    ra[3]
                } else {
                    ra[2]
                }
            });
            for x in [13, 18] {
                im.rect(x, 20, 2, 3, dark);
                im.set(x, 20, white)
            }
        }
        "rootling" => {
            let o = if f % 2 == 1 { 1 } else { -1 };
            im.thick(12.0, 24.0, 10.0 + o as f32, 28.0, 1.5, ra[1]);
            im.thick(20.0, 24.0, 22.0 - o as f32, 28.0, 1.5, ra[1]);
            im.thick(10.0, 18.0, 5.0, 15.0 + o as f32, 1.4, ra[2]);
            im.thick(22.0, 18.0, 27.0, 15.0 - o as f32, 1.4, ra[1]);
            im.ball(16.0, 19.0, 7.0, 7.5, a);
            for y in [14, 18, 23] {
                im.line(11, y, 14, y + 1, ra[1])
            }
            for (x, y) in [(12.0, 9.0), (16.0, 7.0), (20.0, 9.0)] {
                im.thick(16.0, 12.0, x, y, 1.6, rb[2]);
                im.ell(x, y, 2.4, 1.8, rb[3])
            }
            for x in [12, 18] {
                im.rect(x, 17, 3, 3, dark);
                im.rect(x + 1, 17, 1, 2, rgb(0xffb040))
            }
            im.rect(14, 22, 5, 1, dark);
        }
        "ember" => {
            // tongues of flame licking up at different beats round a hot core
            let hot = [0x9c3020u32, 0xd85428, 0xf08834, 0xf8c050, 0xfff0a8];
            let tall = |x: f32| -> f32 {
                let q = (x - 16.0) / 9.5;
                if q.abs() >= 1.0 {
                    return 0.0;
                }
                let base = (1.0 - q * q).sqrt();
                let lick = [(16.0f32, 15.0f32, 3.4f32, 0.0f32), (11.0, 8.0, 2.4, 2.0), (21.0, 9.5, 2.4, 4.0)]
                    .iter()
                    .map(|(c, h, w, p)| (h + (t + p).sin() * 1.8) * (1.0 - (x - c - (t + p).cos() * 0.8).abs() / w).max(0.0))
                    .fold(0.0, f32::max);
                base * 7.0 + lick
            };
            for x in 5..28 {
                let up = tall(x as f32 + 0.5);
                let q = (x as f32 + 0.5 - 16.0) / 9.5;
                if up <= 0.0 {
                    continue;
                }
                let bot = 20.0 + (1.0 - q * q).max(0.0).sqrt() * 8.0;
                for y in (20.0 - up) as i32..bot as i32 {
                    let v = (y as f32 - 22.0) / 9.0;
                    let d = q * q * 1.5 + if v < 0.0 { v * v * 0.75 } else { v * v * 1.3 };
                    im.set(x, y, rgb(hot[(4.4 - d * 4.6).clamp(0.0, 3.0) as usize]))
                }
            }
            im.ell(16.0, 25.0, 4.2, 2.6, rgb(hot[4]));
            for i in 0..3 {
                let q = (f as i32 * 3 + i * 5) % 12;
                im.set(8 + i * 8, 13 - q, rgb(0xf8c050))
            }
            for x in [12, 18] {
                im.rect(x, 19, 3, 4, dark);
                im.set(x, 19, white)
            }
            im.rect(15, 24, 3, 1, dark);
        }
        "bonelamp" => {
            let o = if f % 2 == 1 { 1 } else { -1 };
            im.rect(13 + o.min(0), 24, 2, 5, ra[1]);
            im.rect(18 + o.max(0), 24, 2, 5, ra[2]);
            im.rect(15, 15, 2, 9, ra[2]);
            for y in [16, 18, 20] {
                im.rect(12, y, 9, 1, ra[2]);
                im.rect(18, y, 3, 1, ra[1])
            }
            im.rect(12, 23, 8, 2, ra[1]);
            im.ball(16.0, 9.5, 6.0, 5.5, a);
            im.rect(13, 14, 7, 2, ra[1]);
            for x in [12, 17] {
                im.rect(x, 9, 3, 3, dark);
                im.set(x + 1, 10, rb[3])
            }
            im.set(14, 14, dark);
            im.set(16, 14, dark);
            im.set(18, 14, dark);
            im.line(21, 17, 25, 19 + o, ra[2]);
            im.rect(24, 20 + o, 5, 6, rb[2]);
            im.rect(25, 21 + o, 2, 3, rb[4]);
            im.rect(24, 19 + o, 5, 1, dark);
        }
        _ => {
            // a scrap of the big one: hood, two lamps for eyes, a hem that never settles
            for y in 4..31 {
                let v = y as f32;
                let half = if y < 14 { ((v - 3.0) * 7.0).sqrt() } else { 8.6 + (v - 14.0) * 0.16 };
                let sw = (t + v * 0.25).sin() * (v - 12.0).max(0.0) * 0.1;
                for x in 0..32 {
                    let u = (x as f32 + 0.5 - 16.0 - sw) / half;
                    if u.abs() > 1.0 || v > 26.0 + (x as f32 * 1.1 + t).sin() * 3.0 {
                        continue;
                    }
                    im.set(
                        x,
                        y,
                        tone(rgb(a), 0.7 - u * 1.2 - (v - 8.0) * 0.03 + if y > 17 && (x + y / 6) % 4 == 0 { -0.7 } else { 0.0 }),
                    )
                }
            }
            im.ell(16.0, 13.0, 6.2, 5.8, ra[3]);
            im.ell(16.0, 13.6, 5.4, 5.2, rgb(0x140e18));
            for x in [12, 17] {
                im.rect(x, 12, 3, 3, rb[2]);
                im.rect(x + 1, 12, 1, 2, white)
            }
            for s in [-1.0f32, 1.0] {
                im.thick(16.0 + s * 8.0, 18.0, 16.0 + s * 11.0, 21.0 + (t + s).sin() * 1.5, 1.7, ra[if s < 0.0 { 3 } else { 1 }])
            }
        }
    }
    im.outline();
    im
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
