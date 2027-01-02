//! Trees, rocks, placeable machines, street furniture and everything else that stands on the ground.
//! Every image is anchored bottom-centre on its tile footprint.
use crate::build::snow;
use crate::canvas::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

mod churchyard;
mod drain;
mod everlight;
mod fen;
mod garden;
mod glass;
mod green;
mod ground;
mod hill;
mod hush;
mod indoors;
mod machines;
mod pit;
mod rocks;
mod shore;
mod street;
mod temple;
mod trees;
mod wild;
mod yard;
pub use fen::handlamp;
pub use ground::*;
pub use hill::{bailiff, vines};
pub use machines::*;
pub use rocks::*;
pub use trees::*;
pub use wild::{gathered, grows};
pub(crate) use yard::cord;

/// Which prop, and how it should look just now.
struct Ask<'a> {
    kind: &'a str,
    var: u32,
    season: usize,
    frame: u8,
    lit: bool,
    style: &'a str,
}

/// Furniture and scenery by name. Something nobody drew comes out bright pink.
pub fn prop(kind: &str, var: u32, season: usize, frame: u8, lit: bool, style: &str) -> Img {
    let ask = Ask { kind, var, season, frame, lit, style };
    crate::room::piece(kind, var, season, frame, lit, style)
        .or_else(|| yard::draw(&ask))
        .or_else(|| street::draw(&ask))
        .or_else(|| green::draw(&ask))
        .or_else(|| glass::draw(&ask))
        .or_else(|| shore::draw(&ask))
        .or_else(|| pit::draw(&ask))
        .or_else(|| churchyard::draw(&ask))
        .or_else(|| temple::draw(&ask))
        .or_else(|| hush::draw(&ask))
        .or_else(|| fen::draw(&ask))
        .or_else(|| hill::draw(&ask))
        .or_else(|| drain::draw(&ask))
        .or_else(|| everlight::draw(&ask))
        .or_else(|| wild::draw(&ask))
        .or_else(|| indoors::draw(&ask))
        .unwrap_or_else(|| {
            let mut im = Img::new(20, 28);
            im.rect(2, 4, 16, 22, rgb(0xff00ff));
            im
        })
}

/// An outline, and snow on top in winter.
fn finish(mut im: Img, snowy: bool) -> Img {
    // whatever is a tile wide joins on to the next one
    if im.w > 18 {
        im = im.outlined()
    } else {
        im.outline()
    }
    if snowy {
        snow(&mut im, 4)
    }
    im
}

const WOOD: u32 = 0xa8703c;

const IRON: u32 = 0x4a4858;

fn beam(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let r = ramp(c);
    im.rect(x, y, w, h, r[2]);
    im.rect(x, y, w, 1, r[3]);
    if w > 2 {
        im.rect(x, y, 1, h, r[3]);
        im.rect(x + w - 1, y, 1, h, r[1])
    }
    if h > 1 {
        im.rect(x, y + h - 1, w, 1, r[1])
    }
}

/// Seen from above, the foot of anything round curves: how far column `i` of `w` rises from the lowest point.
fn rise(i: i32, w: i32, k: i32) -> i32 {
    let u = (i as f32 + 0.5) / w as f32 * 2.0 - 1.0;
    k - (k as f32 * (1.0 - u * u).max(0.0).sqrt()).round() as i32
}

fn round_foot(w: i32) -> i32 {
    match w {
        0..=4 => 0,
        5..=8 => 1,
        9..=13 => 2,
        14..=20 => 3,
        _ => 5,
    }
}

/// A band round something `w` wide, `h` rows tall at its lowest point.
fn hoop(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32) {
    for i in 0..w {
        let y = y - rise(i, w, round_foot(w));
        im.rect(x + i, y, 1, h, rgb(c));
        if i > w * 3 / 4 {
            im.rect(x + i, y, 1, h, tone(rgb(c), -1.0))
        }
    }
}

/// Bend a flat wall already painted in a rectangle into the front of a drum.
fn bow(im: &mut Img, x: i32, y: i32, w: i32, h: i32) {
    for i in 0..w {
        let d = rise(i, w, round_foot(w));
        let col: Vec<u32> = (0..h).map(|j| im.get(x + i, y + j)).collect();
        for j in 0..h {
            let k = (j + d) as usize;
            let p = if k < col.len() { col[k] } else { 0 };
            im.px[((y + j) * im.w + x + i) as usize] = p
        }
    }
}

/// A round stone plinth: `cx` its middle, `foot` its lowest row, `rx` its half width, `h` the height of its wall.
fn drum(im: &mut Img, cx: i32, foot: i32, rx: i32, h: i32, c: u32) {
    let r = ramp(c);
    let ry = rx as f32 * 0.27;
    let c = cx as f32;
    for k in 0..=h {
        let y = foot as f32 - ry - k as f32;
        im.ell_with(c, y, rx as f32 + 0.5, ry, |u, _, _, _| {
            if k == h / 2 && rx > 12 {
                r[1]
            } else if u > 0.6 {
                r[0]
            } else if u > 0.15 {
                r[1]
            } else if u < -0.75 {
                r[2]
            } else {
                r[3]
            }
        })
    }
    let y = foot as f32 - ry - h as f32;
    im.ell(c, y, rx as f32 + 0.5, ry, r[4]);
    im.ell(c, y + 0.4, rx as f32 - 1.0, ry - 0.7, r[3]);
}

/// Vesper's moth in weathered bronze, wings half raised. `z` scales it; one is about 46 pixels across.
fn moth(im: &mut Img, cx: f32, cy: f32, z: f32, lit: bool) {
    let r = ramp(0x5e9486);
    let gold = ramp(0xd8a850);
    for s in [-1.0f32, 1.0] {
        for (hind, root, p) in [
            (
                true,
                (2.0f32, 5.0f32),
                vec![
                    (1.0f32, 3.0f32),
                    (9.0, 1.0),
                    (17.0, 5.0),
                    (18.0, 12.0),
                    (14.0, 18.0),
                    (9.0, 21.0),
                    (7.0, 15.0),
                    (3.0, 11.0),
                ],
            ),
            (
                false,
                (2.0, 1.0),
                vec![
                    (1.0, 0.0),
                    (6.0, -9.0),
                    (14.0, -17.0),
                    (23.0, -21.0),
                    (25.0, -15.0),
                    (23.0, -6.0),
                    (19.0, 1.0),
                    (11.0, 5.0),
                    (3.0, 6.0),
                ],
            ),
        ] {
            let mut w = Img::new(im.w, im.h);
            w.blob(&p.iter().map(|q| (cx + s * q.0 * z, cy + q.1 * z)).collect::<Vec<_>>(), 0xffff_ffff);
            let eye = if hind { (12.0, 11.0, 3.0) } else { (16.5, -9.5, 4.0) };
            for y in 0..im.h {
                for x in 0..im.w {
                    if !w.on(x, y) {
                        continue;
                    }
                    let (u, v) = (((x as f32 + 0.5 - cx) * s) / z, (y as f32 + 0.5 - cy) / z);
                    let n = (1.0 / z.min(1.0)) as i32;
                    let edge = |k: i32| !w.on(x + s as i32 * k, y) || !w.on(x, y + k) || !w.on(x, y - k);
                    let q = ((u - eye.0).powi(2) + (v - eye.1).powi(2)).sqrt() / eye.2;
                    let a = (v - root.1).atan2(u - root.0);
                    let far = ((v - root.1).powi(2) + (u - root.0).powi(2)).sqrt();
                    let vein = far > 4.0 && ((a * 2.9 + 0.35).rem_euclid(1.0) * far) < 1.25 * n as f32 && z > 0.6;
                    let mut k = if hind { 1 } else { 2 };
                    if s > 0.0 {
                        k -= 1
                    }
                    let c = if q < 0.42 {
                        rgb(if lit { 0xfff4b0 } else { 0xf0d890 })
                    } else if q < 0.8 {
                        rgb(0x3c5a5c)
                    } else if q < 1.15 {
                        gold[2]
                    } else if !w.on(x, y - 1) {
                        r[(k + 2).min(4) as usize]
                    } else if edge(1) {
                        r[(k - 1).max(0) as usize]
                    } else if edge(3) && z > 0.6 {
                        r[(k + 1) as usize]
                    } else if vein {
                        r[(k - 1).max(0) as usize]
                    } else {
                        r[k as usize]
                    };
                    im.set(x, y, c)
                }
            }
        }
    }
    // body: ringed abdomen, furred shoulders, small bowed head, feathered antennae
    for k in 0..15 {
        let w = (3.2 - (k as f32 - 4.0).abs() * 0.2).max(0.8) * z;
        let y = (cy + (4.0 + k as f32) * z) as i32;
        let x0 = (cx - w).round() as i32;
        for x in x0..(cx + w).round() as i32 {
            let t = (x as f32 + 0.5 - cx) / w;
            im.set(
                x,
                y,
                if k % 3 == 2 {
                    r[1]
                } else if t < -0.2 {
                    r[4]
                } else if t < 0.4 {
                    r[3]
                } else {
                    r[1]
                },
            )
        }
    }
    im.ball(cx, cy + 1.0 * z, 4.6 * z, 4.8 * z, 0x7cb0a0);
    im.ball(cx, cy - 5.0 * z, 3.0 * z, 2.8 * z, 0x8cbcac);
    if z > 0.6 {
        for x in [-3, -1, 1, 3] {
            im.set(cx as i32 + x, (cy + 3.0) as i32, r[1]);
            im.set(cx as i32 + x - 1, cy as i32, r[4])
        }
    }
    for s in [-1.0f32, 1.0] {
        let q: Vec<_> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                (cx + s * (1.0 + t * 9.0) * z, cy - (7.0 + 9.0 * (t * 1.7).sin()) * z)
            })
            .collect();
        for w in q.windows(2) {
            im.line(w[0].0 as i32, w[0].1 as i32, w[1].0 as i32, w[1].1 as i32, gold[if s < 0.0 { 3 } else { 2 }])
        }
        if z > 0.6 {
            for p in q.iter().skip(3).step_by(2) {
                im.set(p.0 as i32, p.1 as i32 + 1, gold[1])
            }
        }
    }
}

fn cyl(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let r = ramp(c);
    for i in 0..w {
        let t = i as f32 / w as f32;
        im.rect(
            x + i,
            y,
            1,
            h - rise(i, w, round_foot(w)),
            if t < 0.12 {
                r[2]
            } else if t < 0.35 {
                r[3]
            } else if t < 0.7 {
                r[2]
            } else {
                r[1]
            },
        )
    }
}

/// Leafy mass made of overlapping clumps, lit as one volume.
fn foliage(im: &mut Img, clumps: &[(f32, f32, f32)], col: u32, seed: u32, bounds: (f32, f32, f32, f32)) {
    leaves(im, clumps, col, seed, bounds, 1.0)
}

/// `grain` is how much the single leaves show against the big masses.
fn leaves(im: &mut Img, clumps: &[(f32, f32, f32)], col: u32, seed: u32, bounds: (f32, f32, f32, f32), grain: f32) {
    let (cx, cy, rx, ry) = bounds;
    let r =
        [tone(rgb(col), -2.6), tone(rgb(col), -1.5), tone(rgb(col), -0.5), rgb(col), tone(rgb(col), 0.9), tone(rgb(col), 1.9)];
    let mut depth = vec![-9.0f32; (im.w * im.h) as usize];
    for (i, &(x, y, s)) in clumps.iter().enumerate() {
        im.ell_with(x, y, s, s * 0.88, |_, _, _, _| 0);
        for py in (y - s) as i32 - 1..=(y + s) as i32 + 1 {
            for px in (x - s) as i32 - 1..=(x + s) as i32 + 1 {
                if px < 0 || py < 0 || px >= im.w || py >= im.h {
                    continue;
                }
                let (dx, dy) = ((px as f32 + 0.5 - x) / s, (py as f32 + 0.5 - y) / (s * 0.88));
                let ang = dy.atan2(dx);
                let edge = 1.0 + (hf((ang * 4.0) as i32, i as i32, seed) - 0.5) * 0.22;
                let d = dx * dx + dy * dy;
                if d > edge {
                    continue;
                }
                let z = (1.0 - d.min(1.0)).sqrt() + i as f32 * 0.02;
                let k = (py * im.w + px) as usize;
                if z < depth[k] {
                    continue;
                }
                depth[k] = z;
                let glob = -((px as f32 - cx) / rx * 0.45 + (py as f32 - cy) / ry * 0.75);
                let loc = -(dx * 0.4 + dy * 0.8);
                // leaf texture: little overlapping sprays, each lit on its upper left
                let (mut near, mut leaf) = (9.0f32, 0.0f32);
                for gy in py.div_euclid(5) - 1..=py.div_euclid(5) + 1 {
                    for gx in px.div_euclid(7) - 1..=px.div_euclid(7) + 1 {
                        let (ox, oy) = (
                            gx as f32 * 7.0 + 3.5 + (gy & 1) as f32 * 3.5 + (hf(gx, gy, seed + 5) - 0.5) * 3.4,
                            gy as f32 * 5.0 + 2.5 + (hf(gx, gy, seed + 6) - 0.5) * 2.4,
                        );
                        let (u, w) = ((px as f32 + 0.5 - ox) / 4.6, (py as f32 + 0.5 - oy) / 3.9);
                        let q = u * u + w * w;
                        if q < near {
                            near = q;
                            leaf = 0.5 - q * 0.75 - u * 0.3 - w * 0.75 + (hf(gx, gy, seed + 7) - 0.5) * 0.7
                        }
                    }
                }
                let l = 2.7 + glob * 1.3 + loc * (1.75 - 0.6 * grain) + leaf * grain - if d > 0.82 { 0.7 } else { 0.0 };
                im.px[k] = r[l.clamp(0.0, 5.0) as usize];
            }
        }
    }
}

const SHAPES: u32 = 8;

/// Scatters flowers over a shrub, in the colours of the season.
fn blossom(im: &mut Img, x0: i32, y0: i32, w: i32, h: i32, season: usize, seed: u32) {
    if season == 3 {
        // bare earth under snow, last year's stalks and a tuft of something evergreen
        let foot = y0 + h + 2;
        for i in 0..w {
            let k = (hash((x0 + i) / 3, 2, seed) % 3) as i32;
            im.rect(x0 + i, foot - 1 - k, 1, 2 + k, rgb(if i % 4 == 3 { 0xd4e2f4 } else { 0xf4f8ff }))
        }
        for i in 0..w / 5 {
            let (x, k) = (x0 + 1 + i * 5 + (hash(i, 3, seed) % 3) as i32, hash(i, 4, seed));
            let tall = 3 + (k % 4) as i32;
            if k % 3 == 0 {
                let g = ramp(0x4a7a5c);
                for j in 0..tall {
                    im.rect(x - j / 2, foot - 1 - tall + j, 1 + j / 2 * 2, 1, g[1 + (j % 2) as usize])
                }
            } else {
                im.line(x, foot - 2, x + (k / 4 % 3) as i32 - 1, foot - 2 - tall, rgb(0x8a7458));
                im.set(x + (k / 4 % 3) as i32 - 1, foot - 3 - tall, rgb(0xa89070))
            }
        }
        return;
    }
    let pal = [
        [0xf07898u32, 0xffe070, 0xffffff, 0xb088f0],
        [0xf05048, 0xffb030, 0xffffff, 0x6090f0],
        [0xf09030, 0xc84878, 0xffd860, 0xa04838],
    ][season];
    let g = ramp([0x5cb048, 0x489840, 0x8a9a40][season]);
    for i in 0..w * h / 5 {
        let (x, y) = (x0 + (hash(i, 1, seed) % w as u32) as i32, y0 + (hash(i, 2, seed) % h as u32) as i32);
        im.line(x, y + 3, x + (i % 3) - 1, y, g[1 + (i % 3) as usize])
    }
    let mut pts: Vec<_> = (0..w * h / 26)
        .map(|i| (y0 - 1 + (hash(i, 3, seed) % h as u32) as i32, x0 + 1 + (hash(i, 4, seed) % (w - 2) as u32) as i32, i))
        .collect();
    pts.sort();
    for (y, x, i) in pts {
        let c = pal[(hash(i, 5, seed) % 4) as usize];
        let r = ramp(c);
        im.rect(x - 1, y, 3, 1, r[2]);
        im.rect(x, y - 1, 1, 3, r[2]);
        im.set(x - 1, y - 1, r[3]);
        im.set(x + 1, y + 1, r[1]);
        im.set(x, y, rgb(if c == 0xffe070 || c == 0xffd860 { 0xc87830 } else { 0xffe880 }))
    }
}

/// The fire in the great fireplace, cut to the shape of its arch: one of twelve frames that run on for ever.
/// The last log and the iron dogs are drawn over it, so it burns inside and not in front.
pub fn flames(k: u32) -> Img {
    let (w, h) = (50, 26);
    let mut im = Img::new(w, h);
    // soft noise on a lattice that repeats every twelve frames as it climbs
    let n = |x: f32, y: f32, seed: u32, rep: i32| {
        let (xi, yi) = (x.floor(), y.floor());
        let (fx, fy) = (x - xi, y - yi);
        let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let g = |a: i32, b: i32| (hash(xi as i32 + a, (yi as i32 + b).rem_euclid(rep), seed) % 256) as f32 / 255.0;
        (g(0, 0) * (1.0 - fx) + g(1, 0) * fx) * (1.0 - fy) + (g(0, 1) * (1.0 - fx) + g(1, 1) * fx) * fy
    };
    let t = k as f32 / 12.0;
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x as f32 + 0.5 - 25.0, y as f32 + 0.5);
            // inside the arch, with a finger's width of soot all round
            if px.abs() > 21.0 || py < 9.0 && (px / 21.0).powi(2) + ((9.0 - py) / 5.5).powi(2) > 1.0 {
                continue;
            }
            let (fx, up) = (px / 19.0, (h as f32 - py) / h as f32);
            let a = n(x as f32 / 5.0, y as f32 / 6.5 + t * 4.0, 3, 4);
            let b = n(x as f32 / 2.8, y as f32 / 3.25 + t * 8.0, 8, 8);
            let body = 0.92 - fx * fx * 0.95 + 0.2 * (fx * 7.0).cos();
            let v = body * 0.92 - up * 1.0 + (a - 0.5) * 0.8 + (b - 0.5) * 0.35;
            // the glow it throws on the back wall
            let c = if v > 0.62 {
                0xfff0b8
            } else if v > 0.44 {
                0xffcc58
            } else if v > 0.27 {
                0xf59838
            } else if v > 0.13 {
                0xdc6428
            } else if v > 0.03 {
                0xa83c22
            } else if v > -0.22 && bayer(x, y) < 0.75 + v * 2.0 {
                0x48201a
            } else {
                continue;
            };
            im.set(x, y, rgb(c));
        }
    }
    let w = ramp(0x7a5034);
    im.rect(8, 21, 34, 4, w[0]);
    im.rect(9, 21, 32, 3, w[2]);
    im.rect(9, 21, 32, 1, rgb(0xe08848));
    for x in (12..40).step_by(5) {
        im.rect(x, 22, 2, 1, rgb(0xb84c28))
    }
    for x in [3, 45] {
        im.rect(x, 15, 2, 11, rgb(0x3a3438));
        im.ell(x as f32 + 1.0, 14.0, 2.0, 2.0, rgb(0xc89c50))
    }
    im
}
