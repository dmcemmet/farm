//! What is screwed to the walls of the Undersluice, and the brick arch that leads into it.
use super::*;
use std::f32::consts::TAU;

const IRON: u32 = 0x6c6460;
const RUST: u32 = 0x98603c;
const BRICK: u32 = 0x86604e;
const BRASS: u32 = 0xb8903c;

fn bricks(im: &mut Img, x: i32, y: i32, w: i32, h: i32, l: f32) {
    for py in y..y + h {
        for px in x..x + w {
            let row = py.div_euclid(5);
            let q = px + row % 2 * 4;
            let v = hf(q.div_euclid(8), row, 871) - 0.5;
            let c = if py.rem_euclid(5) == 0 || q.rem_euclid(8) == 0 { -1.3 } else { v * 1.1 };
            im.set(px, py, tone(rgb(BRICK), c + l))
        }
    }
}
/// A spoked iron wheel, face on.
fn wheel(im: &mut Img, x: f32, y: f32, r: f32, turn: f32, col: u32) {
    let c = ramp(col);
    for i in 0..4 {
        let a = turn + i as f32 * TAU / 8.0;
        let (dx, dy) = (a.cos() * r, a.sin() * r);
        im.thick(x - dx, y - dy, x + dx, y + dy, 0.9, c[1]);
        im.line((x - dx) as i32, (y - dy) as i32 - 1, (x + dx) as i32, (y + dy) as i32 - 1, c[3])
    }
    for k in 0..(r * 14.0) as i32 {
        let a = k as f32 / (r * 14.0) * TAU;
        for (d, l) in [(0.0, 1), (1.0, 2), (2.0, 1)] {
            let lit = (a.sin() < -0.2) as usize + (a.sin() < -0.75) as usize;
            im.set((x + a.cos() * (r - d)).round() as i32, (y + a.sin() * (r - d)).round() as i32, c[(l + lit).min(4)])
        }
    }
    im.ball(x, y, 2.6, 2.6, col)
}

fn drainwheel(var: u32) -> Img {
    let mut im = Img::new(32, 34);
    // the pipe it opens
    im.rect(13, 20, 7, 14, tone(rgb(IRON), -0.8));
    im.rect(14, 20, 2, 14, tone(rgb(IRON), 0.6));
    im.rect(11, 27, 11, 3, rgb(IRON));
    im.rect(11, 27, 11, 1, tone(rgb(IRON), 1.0));
    wheel(&mut im, 16.0, 13.0, 11.5, 0.3 + var as f32 * 0.5, RUST);
    // and its number, on an enamel plate
    im.rect(23, 24, 9, 8, rgb(0xd8d0b8));
    im.rect(23, 31, 9, 1, rgb(0x9c9484));
    for k in 0..=var as i32 {
        im.rect(27 - var as i32 + k * 2, 26, 1, 4, rgb(0x342c2c))
    }
    im
}

fn drainlever(up: bool) -> Img {
    let mut im = Img::new(16, 26);
    im.rect(4, 12, 8, 12, tone(rgb(IRON), -0.5));
    im.rect(4, 12, 8, 1, tone(rgb(IRON), 1.0));
    im.rect(7, 14, 2, 8, rgb(0x241e20));
    let y = if up { 21.0 } else { 3.0 };
    im.thick(8.0, 17.0, 11.0, y, 1.2, rgb(IRON));
    im.ball(11.0, y, 2.4, 2.4, 0xa84838);
    im
}

fn portcullis() -> Img {
    let mut im = Img::new(16, 46);
    for x in [1, 6, 11] {
        im.rect(x, 2, 3, 40, rgb(IRON));
        im.rect(x, 2, 1, 40, tone(rgb(IRON), 1.2));
        im.rect(x + 2, 2, 1, 40, tone(rgb(IRON), -1.2));
        im.set(x + 1, 42, tone(rgb(IRON), 0.6));
        im.set(x + 1, 43, tone(rgb(IRON), 0.6))
    }
    for y in [8, 20, 32] {
        im.rect(0, y, 16, 3, tone(rgb(RUST), -0.4));
        im.rect(0, y, 16, 1, tone(rgb(RUST), 0.8))
    }
    im
}

fn paddle() -> Img {
    let mut im = Img::new(18, 36);
    // a chain over a pulley, and the handle on the end of it
    im.ball(9.0, 5.0, 4.0, 4.0, IRON);
    im.ball(9.0, 5.0, 1.4, 1.4, BRASS);
    for (x, n) in [(5, 9), (12, 5)] {
        for k in 0..n {
            im.rect(x, 7 + k * 3, 2, 2, tone(rgb(IRON), if k % 2 == 0 { 1.0 } else { -0.2 }))
        }
    }
    im.rect(2, 33, 8, 3, rgb(0xa84838));
    im.rect(2, 33, 8, 1, tone(rgb(0xa84838), 1.0));
    im.rect(11, 21, 5, 9, tone(rgb(IRON), -0.3));
    im.rect(11, 21, 2, 9, tone(rgb(IRON), 0.7));
    im
}

fn sluicegate(shut: bool) -> Img {
    let mut im = Img::new(48, 46);
    bricks(&mut im, 0, 4, 48, 42, 0.5);
    for x in [5, 39] {
        im.rect(x, 2, 4, 44, tone(rgb(IRON), -0.4));
        im.rect(x, 2, 1, 44, tone(rgb(IRON), 1.0))
    }
    im.rect(9, 10, 30, 36, rgb(0x141618));
    // oak boards with iron across them, as far down as they go
    let low = if shut { 46 } else { 24 };
    for x in 9..39 {
        for y in 8..low {
            let v = hf(x / 6, 3, 872) - 0.5;
            let c = if x % 6 == 2 { -1.6 } else { v + (noise(x as f32, y as f32 / 9.0, 873) - 0.5) * 1.4 };
            im.set(x, y, tone(rgb(0x6c5844), c))
        }
    }
    for y in [low - 32, low - 9].into_iter().filter(|y| *y > 7) {
        im.rect(9, y, 30, 3, rgb(IRON));
        im.rect(9, y, 30, 1, tone(rgb(IRON), 1.0));
        for x in [12, 23, 34] {
            im.set(x, y + 1, tone(rgb(IRON), 2.0))
        }
    }
    if !shut {
        // what comes through underneath
        for x in 9..39 {
            let t = 3 + (hash(x / 2, 1, 874) % 4) as i32;
            for y in 46 - 12..46 {
                im.set(x, y, tone(rgb(0x4c7480), if y < 34 + t { 1.4 } else { hf(x / 3, y / 2, 875) - 0.5 }))
            }
        }
    }
    im.rect(21, 1, 6, 9, rgb(IRON));
    im.rect(21, 1, 2, 9, tone(rgb(IRON), 1.0));
    if shut {
        wheel(&mut im, 24.0, 12.0, 10.5, 0.2, IRON);
        // Emeric's half is newer
        im.line(24, 2, 24, 22, rgb(0xc87840))
    } else {
        im.rect(22, 3, 4, 4, rgb(0x2c2628));
        im.rect(23, 4, 2, 2, rgb(0xb8b0a8))
    }
    im
}

fn drainlamp() -> Img {
    let mut im = Img::new(14, 34);
    im.rect(6, 14, 2, 18, rgb(IRON));
    im.rect(6, 14, 1, 18, tone(rgb(IRON), 1.0));
    im.rect(3, 31, 8, 2, tone(rgb(IRON), -0.5));
    im.rect(3, 4, 8, 10, rgb(0xf0b048));
    im.rect(5, 6, 4, 7, rgb(0xfff0c0));
    for x in [3, 7, 10] {
        im.rect(x, 4, 1, 10, tone(rgb(IRON), -0.8))
    }
    im.rect(2, 2, 10, 2, rgb(IRON));
    im.rect(4, 1, 6, 1, tone(rgb(IRON), 1.0));
    im.rect(2, 13, 10, 2, rgb(IRON));
    im
}

fn drainmark() -> Img {
    let mut im = Img::new(26, 20);
    bricks(&mut im, 0, 1, 26, 18, 0.9);
    for (y, w) in [(4, [5, 4, 6]), (8, [3, 7, 4]), (12, [6, 3, 5])] {
        let mut x = 3;
        for n in w {
            for k in 0..n {
                let t = (hash(x + k, y, 876) % 3) as i32;
                im.rect(x + k, y + t / 2, 1, 1 + t, rgb(0xe8dccc))
            }
            x += n + 2
        }
    }
    im
}

/// How high the water is, on white paint.
fn waterstaff(level: u32) -> Img {
    let mut im = Img::new(12, 34);
    im.rect(3, 1, 7, 31, rgb(0xdcd4bc));
    im.rect(9, 1, 1, 31, rgb(0xa49c88));
    for k in 0..10 {
        im.rect(3, 2 + k * 3, if k % 3 == 1 { 5 } else { 3 }, 1, rgb(0x3c3434))
    }
    let top = [27, 17, 7][level.min(2) as usize];
    for y in top..32 {
        for x in 3..10 {
            let c = im.get(x, y);
            im.set(x, y, mix(c, rgb(0x3c6878), 0.72))
        }
    }
    im.rect(2, top - 1, 9, 2, rgb(0xa84838));
    im
}

fn chapelbell() -> Img {
    let mut im = Img::new(32, 30);
    let c = ramp(BRASS);
    for y in 5..27 {
        let t = (y - 5) as f32 / 21.0;
        let w = 6.0 + t * 4.0 + (t * t * t * t) * 4.5;
        for x in 0..32 {
            let u = (x as f32 - 15.5) / w;
            if u.abs() <= 1.0 {
                let l = 1.1 - (u + 0.35).abs() * 2.6 + if y % 9 == 6 || y == 24 { -0.9 } else { 0.0 };
                im.set(x, y, tone(rgb(BRASS), l))
            }
        }
    }
    im.ell(15.5, 5.0, 6.0, 2.6, c[3]);
    im.rect(13, 0, 6, 2, c[2]);
    im.rect(12, 1, 2, 4, c[3]);
    im.rect(18, 1, 2, 4, c[1]);
    for x in 5..27 {
        if x % 3 != 0 {
            im.set(x, 19, rgb(0x6c4c20))
        }
    }
    im.rect(10, 9, 2, 7, rgb(0xfff4d0));
    im
}

/// An arch in the bank, with a grate across it: shut, or swung back.
fn culvert(open: bool) -> Img {
    let (w, h) = (48, 42);
    let mut im = Img::new(w, h);
    bricks(&mut im, 2, 8, 44, 34, 0.4);
    im.rect(0, 5, 48, 5, rgb(0x9c9488));
    im.rect(0, 5, 48, 1, rgb(0xc4bcac));
    im.rect(0, 9, 48, 1, rgb(0x645c58));
    for y in 12..42 {
        for x in 8..40 {
            let (dx, dy) = ((x as f32 - 23.5) / 15.0, ((y - 28) as f32).min(0.0) / 15.0);
            let d = (dx * dx + dy * dy).sqrt();
            if d <= 0.82 {
                let deep = (y as f32 - 26.0) / 16.0;
                im.set(x, y, tone(rgb(0x1c2428), deep.clamp(-0.6, 0.7)))
            } else if d <= 1.0 {
                // a ring of bricks on end
                let k = if y < 28 { (dy.atan2(dx) * 8.0).floor() as i32 } else { y / 4 };
                im.set(x, y, tone(rgb(BRICK), 0.9 + (hf(k, 2, 877) - 0.5) * 1.6))
            }
        }
    }
    // a trickle out of it
    for y in 34..42 {
        for x in 15..33 {
            if hash(x / 3, y / 2, 878) % 4 != 0 {
                im.set(x, y, tone(rgb(0x4c6c74), hf(x / 2, y, 879) * 1.4 - 0.5))
            }
        }
    }
    if open {
        im.rect(8, 15, 3, 25, rgb(IRON));
        im.rect(8, 15, 1, 25, tone(rgb(IRON), 1.2))
    } else {
        for x in [14, 19, 24, 29, 34] {
            let top = 29 - ((1.0 - ((x as f32 - 23.5) / 12.3).powi(2)).max(0.0).sqrt() * 12.0) as i32;
            im.rect(x - 1, top, 2, 40 - top, rgb(IRON));
            im.rect(x - 1, top, 1, 40 - top, tone(rgb(IRON), 1.1))
        }
        im.rect(12, 27, 24, 2, tone(rgb(RUST), -0.2))
    }
    for x in 0..48 {
        if hash(x, 2, 880) % 3 == 0 {
            let n = 1 + (hash(x, 3, 880) % 5) as i32;
            im.rect(x, 9, 1, n, rgb(0x64784c))
        }
    }
    im
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let im = match a.kind {
        "drainwheel" => drainwheel(a.var),
        "drainlever" => drainlever(a.var == 1),
        "portcullis" => portcullis(),
        "paddle" => paddle(),
        "sluicegate" => sluicegate(a.lit),
        "drainlamp" => drainlamp(),
        "drainmark" => drainmark(),
        "waterstaff" => waterstaff(a.var),
        "chapelbell" => chapelbell(),
        "culvert" => culvert(a.lit),
        _ => return None,
    };
    Some(finish(im, a.season == 3 && a.kind == "culvert"))
}
