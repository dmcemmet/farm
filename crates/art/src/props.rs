//! Trees, crops, rocks, placeable machines, street furniture and interior furniture.
//! Every image is anchored bottom-centre on its tile footprint.
use crate::build::snow;
use crate::canvas::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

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

pub fn leaf_col(kind: u8, season: usize) -> u32 {
    match (kind, season) {
        (1, 3) => 0x4a8a78,
        (1, 2) => 0x3f7a50,
        (1, _) => 0x3a8058,
        (6, 3) => 0x6a9490,
        (6, _) => 0x4a7c78,
        (_, 3) => 0, // bare
        (4, 0) => 0xa8c868,
        (4, 1) => 0x84a858,
        (4, _) => 0xc8b858,
        (5, 0) => 0x88bc50,
        (5, 1) => 0x6c9c48,
        (5, _) => 0xe8b83c,
        (7, 0) => 0x78a858,
        (7, 1) => 0x5c8c4c,
        (7, _) => 0xb8743c,
        (8, 0) => 0x64a450,
        (8, 1) => 0x447c40,
        (8, _) => 0xb87838,
        (9, 0) => 0xa85c50,
        (9, 1) => 0x8a4a48,
        (9, _) => 0xa8583c,
        (0, 0) => 0x6cb848,
        (0, 1) => 0x4c9c40,
        (0, _) => 0xd8963a,
        (2, 0) => 0x98cc58,
        (2, 1) => 0x78b44c,
        (2, _) => 0xf0c848,
        (3, 0) => 0x7cc060,
        (3, 1) => 0x58a04c,
        (3, _) => 0xd8502e,
        (11, 0) => 0xf8b8d0,
        (12, 0) => 0xf8a8b0,
        (13, 0) => 0x88c868,
        (_, 0) => 0x80c454,
        (_, 1) => 0x5ca848,
        _ => 0xc8a040,
    }
}

/// Canopy only; its bottom centre sits 20 px above the tile's bottom edge and it sways separately from the trunk.
/// Bare winter trees come with their trunk and stand on the ground. `shape` 0 to 2 varies the outline.
pub fn tree_top(kind: u8, season: usize, fruit: u8, shape: u32) -> Img {
    let col = leaf_col(kind, season);
    let s = kind as u32 * 13 + 3 + shape * 41;
    if sim::farm::evergreen(kind) {
        // skirts of needles, widest at the foot: broad pines, slender spruces
        let (w, h, n, wide, gap) = if kind == 1 {
            (
                [56, 60, 52][shape as usize % 3],
                [60, 68, 54][shape as usize % 3],
                [5, 6, 4][shape as usize % 3],
                [22.0f32, 21.0, 20.0][shape as usize % 3],
                8.0f32,
            )
        } else {
            (
                [36, 40, 34][shape as usize % 3],
                [78, 70, 62][shape as usize % 3],
                [8, 7, 6][shape as usize % 3],
                [14.0, 15.5, 13.0][shape as usize % 3],
                7.6,
            )
        };
        let mut im = Img::new(w, h);
        let c = w / 2;
        let tiers: Vec<(f32, f32)> =
            (0..n).map(|i| (h as f32 - 9.0 - i as f32 * gap, wide * (1.0 - i as f32 / (n as f32 + 0.6)))).collect();
        let up = if kind == 1 { 17.0 } else { 14.0 };
        for (i, (y, w)) in tiers.iter().enumerate() {
            let r = [tone(rgb(col), -2.4), tone(rgb(col), -1.2), rgb(col), tone(rgb(col), 1.0), tone(rgb(col), 1.9)];
            for x in -(*w as i32)..=*w as i32 {
                let t = x as f32 / w;
                let drop = t.abs().powf(1.6) * if kind == 1 { 5.0 } else { 3.0 } + (hash(x / 3, i as i32, s) % 3) as f32;
                let top = y - up * (1.0 - t.abs()) - 2.0;
                for py in top as i32..(y + drop) as i32 {
                    let v = (py as f32 - top) / (y + drop - top);
                    let l = 3.6 - v * 2.6 - t * 1.0 + (hf(28 + x + py % 2, py / 2, s) - 0.5) * 1.7;
                    im.set(c + x, py, r[l.clamp(0.0, 4.0) as usize])
                }
            }
        }
        if kind == 6 && season < 3 {
            for i in 0..5 {
                let (x, y) = (c - 8 + (hash(i, 8, s) % 17) as i32, h / 3 + (hash(i, 9, s) % (h as u32 / 2)) as i32);
                if im.on(x, y + 3) && im.on(x, y) {
                    im.rect(x, y, 2, 4, rgb(0x9a6a48));
                    im.set(x, y, rgb(0xc89468))
                }
            }
        }
        im.outline();
        if season == 3 {
            let o = im.clone();
            for y in 0..h {
                for x in 0..w {
                    if !o.on(x, y) {
                        continue;
                    }
                    let e = tiers.iter().rposition(|t| t.0 >= y as f32).unwrap_or(0);
                    let lip = tiers[e].0 as i32 + (hash(x / 3, e as i32, 12) % 4) as i32 - 2 + (x - c).abs() / 9;
                    if (lip - 3..=lip).contains(&y) || y < tiers[n - 1].0 as i32 - 13 || hash(x / 2, y / 2, 5) % 9 == 0 {
                        im.set(x, y, if y == lip { rgb(0xb8cce0) } else { rgb(0xf4f8ff) })
                    }
                }
            }
        }
        return im;
    }
    if col == 0 {
        // the bones of each kind: how hard the boughs climb, how far they spread, where they hang
        struct Limb {
            turn: f32,
            keep: f32,
            hang: f32,
            seed: u32,
        }
        let (w, h, len, thick, depth, k) = match kind {
            4 => (64, 64, 13.0, 2.8, 4, Limb { turn: 0.42, keep: 0.8, hang: 0.34, seed: s }),
            5 => (32, 82, 15.0, 2.0, 5, Limb { turn: 0.17, keep: 0.8, hang: -0.12, seed: s }),
            7 => (52, 50, 9.0, 2.0, 4, Limb { turn: 0.5, keep: 0.8, hang: 0.08, seed: s }),
            8 | 9 => (76, 68, 14.0, 3.4, 5, Limb { turn: 0.42, keep: 0.79, hang: 0.03, seed: s }),
            _ => (56, 60, 13.0, 2.4, 4, Limb { turn: 0.38, keep: 0.75, hang: 0.0, seed: s }),
        };
        let mut im = Img::new(w, h);
        let b = ramp(match kind {
            2 => 0xd8d0d4,
            4 => 0x86705c,
            5 => 0xa89c8c,
            7 => 0x6e5a54,
            9 => 0x8c8684,
            _ => 0x7a5a50,
        });
        fn br(im: &mut Img, b: &[u32; 5], k: &Limb, x: f32, y: f32, a: f32, l: f32, w: f32, d: i32) {
            let (nx, ny) = (x + a.cos() * l, y + a.sin() * l);
            im.thick(x, y, nx, ny, w, b[2]);
            im.line(x as i32 + 1, y as i32, nx as i32 + 1, ny as i32, b[1]);
            if d > 0 {
                let h = hf(x as i32 * 7 + d, y as i32, k.seed);
                let sag = |a: f32| a + a.cos().signum() * k.hang * (4 - d) as f32 * 0.6;
                br(im, b, k, nx, ny, sag(a - k.turn - h * k.turn), l * k.keep, w * 0.68, d - 1);
                br(im, b, k, nx, ny, sag(a + k.turn + (1.0 - h) * k.turn), l * k.keep * 0.96, w * 0.68, d - 1)
            } else if k.hang > 0.2 {
                for q in 0..9 {
                    im.over(nx as i32, ny as i32 + q, b[1]);
                    if !im.on(nx as i32, ny as i32 + q) {
                        im.set(nx as i32, ny as i32 + q, b[2])
                    }
                }
            }
        }
        br(
            &mut im,
            &b,
            &k,
            w as f32 / 2.0,
            h as f32 - 1.0,
            -FRAC_PI_2 + (hf(1, 2, s) - 0.5) * if shape == 0 { 0.0 } else { 0.24 },
            len,
            thick,
            depth,
        );
        if kind == 7 {
            for i in 0..70 {
                let (x, y) = ((hash(i, 1, s) % w as u32) as i32, (hash(i, 2, s) % 34) as i32);
                if im.on(x, y) {
                    im.rect(x, y, 2, 2, rgb(0xc04038));
                    im.set(x, y, rgb(0xf08070))
                }
            }
        }
        im.outline();
        let o = im.clone();
        for y in 1..h {
            for x in 0..w {
                if o.on(x, y) && !o.on(x, y - 1) && hash(x, y, 4) % 3 != 0 {
                    im.set(x, y, rgb(0xeef4ff))
                }
            }
        }
        return im;
    }
    let scatter = |im: &mut Img, n: i32, c: &[u32], big: bool| {
        for i in 0..n {
            let (x, y) = (4 + (hash(i, 1, s) % (im.w as u32 - 8)) as i32, 5 + (hash(i, 2, s) % (im.h as u32 - 10)) as i32);
            if im.on(x, y) && im.on(x + 2, y + 2) && im.on(x - 1, y) {
                let q = rgb(c[i as usize % c.len()]);
                im.set(x, y, q);
                im.set(x + 1, y, tone(q, -0.4));
                if big {
                    im.set(x, y + 1, tone(q, -0.9));
                    im.set(x + 1, y + 1, tone(q, -1.4))
                }
            }
        }
    };
    if kind >= 10 {
        return orchard_top(kind, season, fruit, shape);
    }
    if kind == 4 {
        // a willow: a low dome, and curtains of leaves hanging off it nearly to the grass
        let mut im = Img::new(66, 70);
        let r = ramp(col);
        let lean = shape as f32 * 2.0 - 2.0;
        foliage(
            &mut im,
            &[
                (20.0, 26.0, 13.0),
                (46.0, 26.0, 13.0),
                (33.0 + lean, 28.0, 16.0),
                (26.0 + lean, 15.0, 12.0),
                (41.0 + lean, 15.0, 11.5),
            ],
            col,
            s,
            (33.0, 22.0, 31.0, 26.0),
        );
        // each curtain is a few pixels of overlapping strands: lit on its left, dark where it turns under the next
        for layer in 0..3 {
            let half = 31.0 - layer as f32 * 2.5;
            for x in (33.0 - half) as i32..(33.0 + half) as i32 {
                let g = x + layer * 3 + (hash(x / 9, layer, s) % 2) as i32;
                let (id, k) = (g.div_euclid(6), g.rem_euclid(6));
                let u = (x as f32 + 0.5 - 33.0) / 31.0;
                let y0 = 15.0 + u * u * 15.0 + layer as f32 * 8.0 + hf(id, layer, s + 2) * 5.0;
                let l =
                    27.0 + hf(id, layer, s) * 14.0 - layer as f32 * 6.0 - (k as f32 - 2.5).abs() * 2.2 + hf(x, layer, s) * 2.0;
                for q in 0..l as i32 {
                    let y = y0 as i32 + q;
                    let edge = q as f32 > l - 5.0;
                    let b = [1.1, 0.7, 0.1, -0.3, -1.1, -2.0][k as usize] - u * 0.7 - if layer == 0 { 0.5 } else { 0.0 }
                        + if (q + k * 2) % 5 == 0 {
                            0.5
                        } else if (q + k * 2) % 5 == 2 {
                            -0.4
                        } else {
                            0.0
                        }
                        + if edge { 0.4 } else { 0.0 };
                    if q < 3 && hash(x, y, s) % 2 == 0 {
                        continue;
                    }
                    im.set(x, y, tone(r[2], b));
                }
            }
        }
        im.outline();
        return im;
    }
    let (w, h, c): (i32, i32, Vec<(f32, f32, f32)>) = match (kind, shape) {
        (5, _) => {
            let h = [80, 72, 86][shape as usize % 3];
            (
                30,
                h,
                (0..15)
                    .map(|i| {
                        let t = i as f32 / 14.0;
                        let q = 4.5 + ((t * 0.86 + 0.14) * PI).sin().max(0.0).powf(0.8) * 7.6;
                        (15.0 + [-1.6, 1.8, 0.2][i % 3] * (1.0 - t), h as f32 - 9.0 - t * (h as f32 - 16.0), q)
                    })
                    .collect(),
            )
        }
        (7, 0) => (
            50,
            42,
            vec![
                (13.0, 31.0, 9.0),
                (37.0, 31.0, 9.0),
                (25.0, 32.0, 9.5),
                (10.0, 21.0, 7.5),
                (40.0, 20.0, 8.0),
                (25.0, 20.0, 12.0),
                (18.0, 11.0, 8.5),
                (33.0, 11.0, 8.0),
            ],
        ),
        (7, _) => (
            50,
            42,
            vec![
                (17.0, 32.0, 9.0),
                (34.0, 33.0, 8.0),
                (9.0, 25.0, 7.5),
                (41.0, 26.0, 7.0),
                (21.0, 21.0, 11.0),
                (35.0, 18.0, 9.5),
                (17.0, 11.0, 8.0),
                (28.0, 9.5, 7.5),
            ],
        ),
        (8, 0) | (9, 1) => (
            76,
            62,
            vec![
                (16.0, 48.0, 11.0),
                (60.0, 48.0, 11.0),
                (38.0, 50.0, 11.0),
                (10.0, 36.0, 9.5),
                (66.0, 36.0, 9.5),
                (26.0, 38.0, 14.0),
                (50.0, 38.0, 14.0),
                (20.0, 23.0, 12.0),
                (56.0, 23.0, 12.0),
                (38.0, 24.0, 15.0),
                (38.0, 13.0, 12.0),
            ],
        ),
        (8 | 9, _) => (
            72,
            64,
            vec![
                (18.0, 51.0, 10.5),
                (52.0, 52.0, 10.0),
                (35.0, 52.0, 10.5),
                (10.0, 41.0, 9.0),
                (62.0, 41.0, 9.5),
                (25.0, 38.0, 14.0),
                (47.0, 37.0, 13.5),
                (15.0, 26.0, 10.0),
                (57.0, 26.0, 10.0),
                (35.0, 24.0, 14.0),
                (26.0, 13.0, 10.0),
                (43.0, 13.5, 11.0),
            ],
        ),
        (0..=3, 1) => (
            60,
            56,
            vec![
                (17.0, 45.0, 10.0),
                (43.0, 46.0, 9.5),
                (30.0, 44.0, 11.0),
                (9.0, 35.0, 8.5),
                (51.0, 34.0, 8.5),
                (21.0, 31.0, 12.0),
                (39.0, 29.0, 12.5),
                (15.0, 21.0, 9.0),
                (46.0, 19.0, 8.5),
                (30.0, 15.0, 12.0),
            ],
        ),
        (0..=3, 2) => (
            52,
            66,
            vec![
                (26.0, 56.0, 9.5),
                (15.0, 51.0, 9.0),
                (38.0, 52.0, 8.5),
                (26.0, 43.0, 13.0),
                (10.5, 38.0, 8.5),
                (42.0, 37.0, 8.5),
                (19.0, 28.0, 10.5),
                (35.0, 27.0, 10.0),
                (26.0, 14.0, 10.5),
            ],
        ),
        _ => (
            56,
            60,
            vec![
                (28.0, 48.0, 11.0),
                (14.0, 44.0, 10.5),
                (42.0, 44.0, 10.5),
                (9.0, 32.0, 8.5),
                (47.0, 32.0, 8.5),
                (28.0, 34.0, 14.0),
                (17.0, 22.0, 11.0),
                (39.0, 22.0, 11.0),
                (28.0, 14.0, 12.0),
            ],
        ),
    };
    let mut c = c;
    let mid = w as f32 / 2.0;
    if kind == 2 {
        for p in &mut c {
            p.0 = mid + (p.0 - mid) * 0.8;
        }
    }
    let mut im = Img::new(w, h);
    foliage(&mut im, &c, col, s, (mid, h as f32 * 0.53, mid - 1.0, h as f32 * 0.47));
    im.outline();
    match (kind, season) {
        (3, 0) => scatter(&mut im, 14, &[0xf8d0a0], false),
        (5, 2) | (2, 2) => scatter(&mut im, 16, &[0xfff0a0], false),
        (7, 0) => scatter(&mut im, 90, &[0xffffff, 0xfff4ec, 0xf8dce0], true),
        (7, 1) => scatter(&mut im, 12, &[0xb8c860], false),
        (7, 2) => scatter(&mut im, 44, &[0xc83c38, 0xe05848], true),
        // candles of blossom, then conkers
        (8, 0) => {
            for i in 0..16 {
                let (x, y) = (8 + (hash(i, 1, s) % 58) as i32, 8 + (hash(i, 2, s) % 40) as i32);
                if im.on(x, y - 2) && im.on(x, y + 6) {
                    for k in 0..6 {
                        let q = k / 2;
                        im.rect(x - q / 2, y + k, 1 + q, 1, rgb(if k % 2 == 0 { 0xfff8ec } else { 0xf0ccc4 }))
                    }
                }
            }
        }
        (8, 2) => scatter(&mut im, 16, &[0x7a4028, 0xc8c868], true),
        _ => {}
    }
    im
}
/// The six fruit trees. Each has its own crown of a few big, quiet leaf masses, and carries its fruit in
/// small clusters in the shade under them. A tree that is bearing keeps its leaves green.
fn orchard_top(kind: u8, season: usize, fruit: u8, shape: u32) -> Img {
    let k = (kind - 10) as usize % 6; // apple, cherry, peach, orange, plum, pear
    let s = kind as u32 * 13 + 3 + shape * 41;
    let green = [0x6a9c48u32, 0x5c9450, 0x74a44c, 0x3f8048, 0x5f8c58, 0x7ca850][k];
    let blossom = season == 0 && fruit == 0;
    let col = if fruit > 0 {
        if season == 2 {
            [0x84984a, 0, 0, 0, 0x74884e, 0][k]
        } else {
            green
        }
    } else {
        match season {
            0 => match k {
                1 => 0xf0b4c8,
                2 => 0xeca8a4,
                _ => tone(rgb(green), 0.5) & 0xffffff,
            },
            1 => green,
            _ => [0xa89848, 0xc07848, 0xc89c50, 0x4c8048, 0x9c8450, 0xc0a450][k],
        }
    };
    let mut c: Vec<(f32, f32, f32)> = match k {
        0 => vec![
            (28.0, 36.0, 13.0),
            (28.0, 47.0, 11.5),
            (16.0, 44.0, 11.5),
            (41.0, 43.0, 11.5),
            (13.0, 31.0, 9.5),
            (44.0, 30.0, 9.0),
            (21.0, 26.0, 12.5),
            (37.0, 24.0, 12.0),
        ],
        1 => vec![
            (28.0, 48.0, 10.0),
            (15.0, 41.0, 10.0),
            (42.0, 40.0, 10.0),
            (28.0, 35.0, 13.0),
            (18.0, 25.0, 11.0),
            (39.0, 23.0, 10.5),
            (28.0, 14.0, 10.0),
        ],
        2 => vec![
            (28.0, 48.0, 10.5),
            (15.0, 42.0, 11.0),
            (42.0, 42.0, 11.0),
            (28.0, 36.0, 13.5),
            (14.0, 31.0, 10.5),
            (42.0, 30.0, 11.0),
            (28.0, 26.0, 11.0),
        ],
        3 => vec![
            (28.0, 46.0, 12.0),
            (17.0, 41.0, 12.0),
            (39.0, 41.0, 12.0),
            (15.0, 29.0, 10.5),
            (41.0, 29.0, 10.5),
            (28.0, 30.0, 14.5),
            (28.0, 21.0, 11.5),
        ],
        4 => vec![
            (28.0, 48.0, 10.0),
            (18.0, 43.0, 10.5),
            (38.0, 42.0, 10.5),
            (16.0, 30.0, 10.5),
            (39.0, 28.0, 11.0),
            (27.0, 32.0, 12.0),
            (28.0, 18.0, 11.0),
        ],
        _ => vec![
            (28.0, 49.0, 10.0),
            (18.0, 45.0, 10.0),
            (38.0, 45.0, 10.0),
            (27.0, 37.0, 12.0),
            (19.0, 29.0, 9.5),
            (37.0, 28.0, 9.5),
            (28.0, 20.0, 10.5),
            (28.0, 10.5, 7.5),
        ],
    };
    for (i, p) in c.iter_mut().enumerate().skip(1) {
        p.0 += (hf(i as i32, 31, s) - 0.5) * 4.0;
        p.1 += (hf(i as i32, 32, s) - 0.5) * 3.0;
        p.2 += (hf(i as i32, 33, s) - 0.5) * 1.2
    }
    let mut im = Img::new(56, 60);
    leaves(&mut im, &c, col, s, (28.0, 31.0, 25.0, 27.0), 0.5);
    im.outline();
    if blossom && !matches!(k, 1 | 2) {
        // tufts of flower on the sunny shoulders of each mass
        let pale = [0xf8dcdcu32, 0, 0, 0xf8f4e4, 0xf4ecf0, 0xf8f4ec][k];
        for (i, p) in c.iter().enumerate() {
            for q in 0..3 {
                let a = 3.5 + hf(i as i32, q + 40, s) * 1.9;
                let d = p.2 * (0.35 + hf(i as i32, q + 50, s) * 0.35);
                let (x, y) = ((p.0 + a.cos() * d) as i32, (p.1 + a.sin() * d) as i32);
                for (dx, dy, m) in [(0, 0, 0.9), (1, 0, 0.7), (0, 1, 0.55), (1, 1, 0.4), (-1, 0, 0.45), (0, -1, 0.5)] {
                    let b = im.get(x + dx, y + dy);
                    if b >> 24 != 0 {
                        im.set(x + dx, y + dy, mix(b, rgb(pale), m))
                    }
                }
            }
        }
    }
    if fruit == 0 {
        return im;
    }
    let leaf = im.clone();
    let fc = [0xc4443cu32, 0xac2c40, 0xe8986c, 0xe08c38, 0x70487c, 0xccc468][k];
    // look for the shady hollows: dark leaves with a lit mass above them
    let light = |p: u32| (p >> 16 & 255) + (p >> 8 & 255) + (p & 255);
    let mut spots: Vec<(i32, i32)> = vec![];
    let want = 1 + fruit as usize;
    for pass in 0..2 {
        for i in 0..260 {
            if spots.len() >= want {
                break;
            }
            let (x, y) = (8 + (hash(i, 21, s) % 40) as i32, 18 + (hash(i, 22, s) % 35) as i32);
            let inside = [(-5, 0), (6, 0), (0, -6), (0, 5), (4, 4), (-4, 4)].iter().all(|(a, b)| leaf.on(x + a, y + b));
            let here: u32 = (-2..3).map(|d| light(leaf.get(x + d, y + 1))).sum();
            let above: u32 = (-2..3).map(|d| light(leaf.get(x + d, y - 6))).sum();
            if inside
                && (pass == 1 || here + 130 < above)
                && spots.iter().all(|p| (p.0 - x).pow(2) + (p.1 - y).pow(2) * 3 / 2 > 260)
            {
                spots.push((x, y))
            }
        }
    }
    for (n, &(x, y)) in spots.iter().enumerate() {
        // the hollow itself, darker round the cluster
        for dy in -3..5 {
            for dx in -5..7i32 {
                let q = (dx as f32 - 0.5).powi(2) / 26.0 + (dy as f32 - 1.0).powi(2) / 13.0;
                if q < 1.0 {
                    let b = im.get(x + dx, y + dy);
                    if b >> 24 != 0 {
                        im.set(x + dx, y + dy, tone(b, if q < 0.55 { -1.1 } else { -0.5 }))
                    }
                }
            }
        }
        let body: &[&str] = match k {
            1 => &[".#.", "###", ".#."],
            5 => &[".##.", ".##.", "####", "####", ".##."],
            4 => &[".##.", "####", "####", ".##."],
            _ => &[".###.", "#####", "#####", ".###."],
        };
        let set: &[(i32, i32)] = match (k, hash(n as i32, 60, s) % 3) {
            (1, 0) => &[(-3, 1), (1, 2), (3, 0)],
            (1, _) => &[(-2, 1), (2, 2)],
            (_, 0) => &[(-4, 0), (1, 1)],
            _ => &[(-2, 0)],
        };
        for (fx, fy) in set {
            let (h, w) = (body.len() as i32, body[0].len() as i32);
            for (j, row) in body.iter().enumerate() {
                for (i, ch) in row.chars().enumerate() {
                    if ch != '#' {
                        continue;
                    }
                    let (px, py) = (x + fx + i as i32, y + fy + j as i32);
                    let b = leaf.get(px, py);
                    if b >> 24 == 0 {
                        continue;
                    }
                    let l = 0.5 - (i as f32 / (w - 1) as f32) * 0.9 - (j as f32 / (h - 1) as f32) * 1.0
                        + if (i as i32, j as i32) == (1, 1) && k != 1 { 0.8 } else { 0.0 };
                    im.set(px, py, mix(tone(rgb(fc), l), b, 0.14));
                }
            }
            if k == 1 {
                im.set(x + fx + 1, y + fy - 1, tone(rgb(green), -1.6));
                im.set(x + (fx + 1) / 2, y + fy - 2, tone(rgb(green), -1.6))
            }
        }
        // a spray of leaves comes down over the top of it
        let g = leaf.get(x, y - 4);
        let g = if g >> 24 == 0 { rgb(col) } else { g };
        for (dx, dy, t) in [
            (-3, -2, 0.5),
            (-2, -2, 0.7),
            (-1, -2, 0.2),
            (-2, -1, 0.0),
            (0, -2, -0.2),
            (1, -2, 0.5),
            (2, -2, 0.1),
            (3, -1, -0.5),
            (-4, -1, -0.3),
        ] {
            if k != 1 || dy < -1 {
                im.over(x + dx, y + dy + (k == 1) as i32 * -1, tone(g, t))
            }
        }
    }
    im
}
/// Trunk, 28x30.
pub fn tree_trunk(kind: u8) -> Img {
    let mut im = Img::new(28, 30);
    let r = ramp(match kind {
        1 => 0x6a4838,
        2 => 0xe0d8d8,
        3 => 0x8a5a48,
        4 => 0x86705c,
        5 => 0xa89c8c,
        6 => 0x745448,
        7 => 0x6e5a54,
        8 => 0x7a5844,
        9 => 0x8c8684,
        _ => 0x8a6040,
    });
    for y in 0..29 {
        let t = y as f32 / 29.0;
        let w = match kind {
            5 => 2.8,
            6 => 3.0,
            7 => 3.2,
            8 | 9 => 5.6,
            _ => 4.2,
        } + (t * t * t) * if matches!(kind, 5..=7) { 3.6 } else { 5.0 };
        for x in (14.0 - w) as i32..=(14.0 + w - 1.0) as i32 {
            if y > 26 && (x + 1) % 5 == 0 {
                continue;
            }
            let d = (x as f32 - 14.0) / w;
            let bark = hf(x, y / 4, 6 + kind as u32) - 0.5;
            let l = 2.6 - d * 1.5 + bark * 1.7 - if y < 9 { 1.4 } else { 0.0 };
            im.set(x, y, r[l.clamp(0.0, 4.0) as usize])
        }
    }
    if kind == 2 {
        for i in 0..9 {
            let y = 5 + (hash(i, 3, 3) % 22) as i32;
            let x = 10 + (hash(i, 4, 3) % 6) as i32;
            im.over(x, y, rgb(0x4a4048));
            im.over(x + 1, y, rgb(0x4a4048))
        }
    }
    im.outline();
    im
}
/// Growth stages 0..=3 of a tree, 24x32.
pub fn sapling(kind: u8, stage: u8, season: usize) -> Img {
    let mut im = Img::new(24, 34);
    let col = match leaf_col(kind, season) {
        0 => 0xa89080,
        c => c,
    };
    let w = ramp(0x8a6040);
    if sim::farm::evergreen(kind) && stage > 0 {
        let n = stage as i32 + 1;
        let r = ramp(col);
        im.rect(11, 28, 2, 5, w[1]);
        for i in 0..n {
            let y = 29 - i * 6;
            let hw = (4 + stage as i32 * 2) * (n + 1 - i) / (n + 1);
            for d in 0..9 {
                let e = hw * d / 8;
                for x in -e..=e {
                    im.set(
                        12 + x,
                        y - 8 + d + x.abs() / 5,
                        r[if d == 8 {
                            1
                        } else if x < -e / 3 {
                            3
                        } else if x > e / 2 || (x + d) % 3 == 0 {
                            1
                        } else {
                            2
                        }],
                    )
                }
            }
        }
        if season == 3 {
            let o = im.clone();
            for y in 1..34 {
                for x in 0..24 {
                    if o.on(x, y) && (!o.on(x, y - 1) || hash(x / 2, y / 2, 7) % 4 == 0) {
                        im.set(x, y, rgb(0xf0f6ff))
                    }
                }
            }
        }
        im.outline();
        return im;
    }
    match stage {
        0 => {
            im.ell(12.0, 31.0, 4.0, 1.8, rgb(0x7a5038));
            im.rect(12, 27, 1, 4, ramp(0x6cb848)[1]);
            im.rect(10, 26, 2, 2, ramp(0x6cb848)[3]);
            im.rect(13, 25, 2, 2, ramp(0x6cb848)[2])
        }
        1 => {
            im.line(12, 32, 12, 22, w[1]);
            foliage(&mut im, &[(9.0, 25.0, 3.6), (15.0, 24.0, 3.6), (12.0, 20.0, 4.0)], col, 4, (12.0, 23.0, 7.0, 7.0))
        }
        2 => {
            im.rect(11, 20, 3, 13, w[2]);
            im.rect(13, 20, 1, 13, w[1]);
            foliage(&mut im, &[(7.0, 21.0, 5.0), (17.0, 21.0, 5.0), (12.0, 14.0, 6.5)], col, 4, (12.0, 18.0, 11.0, 10.0))
        }
        _ => {
            im.rect(10, 20, 4, 13, w[2]);
            im.rect(13, 20, 1, 13, w[1]);
            foliage(
                &mut im,
                &[(7.0, 20.0, 6.0), (17.0, 20.0, 6.0), (6.0, 13.0, 5.5), (18.0, 13.0, 5.5), (12.0, 9.0, 7.5)],
                col,
                4,
                (12.0, 14.0, 12.0, 14.0),
            )
        }
    }
    im.outline();
    im
}

/// A cut stone: a convex solid sliced by planes, each pixel shaded by the plane it falls on.
pub(crate) fn stone(im: &mut Img, cx: f32, cy: f32, rx: f32, ry: f32, seed: u32, col: u32, polish: f32) {
    let j = |i: i32, k: u32| hf(i, 3, seed.wrapping_mul(31).wrapping_add(k)) - 0.5;
    let mut planes: Vec<([f32; 3], f32)> = [
        (-0.08f32, -0.62f32, 0.78f32),
        (-0.66, -0.34, 0.67),
        (0.62, -0.42, 0.67),
        (-0.42, 0.24, 0.87),
        (0.46, 0.2, 0.86),
        (0.05, 0.62, 0.78),
    ]
    .iter()
    .enumerate()
    .map(|(i, n)| {
        let i = i as i32;
        let (x, y, z) = (n.0 + j(i, 1) * 0.42, n.1 + j(i, 2) * 0.34, n.2);
        let l = (x * x + y * y + z * z).sqrt();
        ([x / l, y / l, z / l], 0.8 + j(i, 3) * 0.14)
    })
    .collect();
    for i in 0..8 {
        let a = (i as f32 + j(i, 4) * 0.8) * FRAC_PI_4;
        planes.push(([a.cos() * 0.98, a.sin() * 0.98, 0.2], 0.95 + j(i, 5) * 0.16))
    }
    let face = |x: i32, y: i32| -> Option<usize> {
        let (p, q) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
        let (mut best, mut at) = (f32::MAX, 0);
        for (i, (n, d)) in planes.iter().enumerate() {
            let z = (d - n[0] * p - n[1] * q) / n[2];
            if z < best {
                best = z;
                at = i
            }
        }
        (best > 0.0).then_some(at)
    };
    let level = |f: usize| {
        let n = planes[f].0;
        ((n[0] * -0.5 + n[1] * -0.68 + n[2] * 0.42) * 2.9 * polish * 2.0).round() / 2.0 - 0.7
    };
    for y in (cy - ry - 2.0) as i32..=(cy + ry + 2.0) as i32 {
        for x in (cx - rx - 2.0) as i32..=(cx + rx + 2.0) as i32 {
            let Some(f) = face(x, y) else { continue };
            let mut l = level(f);
            // worn edges catch the light where one plane turns into a darker one
            for (dx, dy) in [(1, 0), (0, 1)] {
                if let Some(g) = face(x + dx, y + dy) {
                    if g != f {
                        l += if level(g) < l { 0.7 } else { -0.35 };
                        break;
                    }
                }
            }
            if rx > 4.0 {
                let g = hash(x, y, seed ^ 77) % 23;
                if g == 0 {
                    l -= 0.7
                } else if g == 1 {
                    l += 0.4
                }
            }
            if cy + ry * 0.62 < y as f32 {
                l -= 0.5
            }
            im.set(x, y, tone(rgb(col), l.clamp(-2.4, 2.3)));
        }
    }
}
/// A crystal standing on (x, y), lit on its left face.
fn spike(im: &mut Img, x: f32, y: f32, h: f32, w: f32, lean: f32, c: u32) {
    let n = h as i32;
    for k in 0..n {
        let t = k as f32 / h;
        let hw = w * (t / 0.38).min(1.0) * 0.5 + 0.3;
        let mx = x + lean * (1.0 - t);
        for q in (mx - hw).round() as i32..=(mx + hw).round() as i32 {
            let d = (q as f32 - mx) / hw;
            im.set(
                q,
                y as i32 - n + k,
                tone(
                    rgb(c),
                    if t < 0.2 {
                        2.2
                    } else if d < -0.45 {
                        1.7
                    } else if d < 0.35 {
                        0.4
                    } else {
                        -1.1
                    },
                ),
            )
        }
    }
}
const SHAPES: u32 = 8;
/// kind follows `sim::world::ROCKS`; `biome` tints and dresses the stone; `v` picks one of eight shapes.
pub fn rock(kind: u8, biome: u32, v: u32) -> Img {
    let b = biome.min(4) as usize;
    let base = [0x9a96a0u32, 0x7c98a4, 0x968c78, 0x7c5c5c, 0x9c968c][b];
    let big = kind == 9;
    let v = v % SHAPES;
    let mut im = if big { Img::new(40, 38) } else { Img::new(26, 26) };
    let k = if big { 1.6 } else { 1.0 };
    // boulders back to front: middle, half width, half height
    let set: &[(f32, f32, f32, f32)] = match if big { 0 } else { v } {
        0 => &[(12.5, 15.5, 10.0, 8.2)],
        1 => &[(11.0, 13.5, 7.6, 10.4), (19.5, 20.0, 4.4, 3.8)],
        2 => &[(9.0, 16.0, 7.6, 7.8), (18.5, 18.6, 5.8, 5.2)],
        3 => &[(11.0, 13.5, 6.6, 6.2), (13.0, 18.6, 10.6, 5.2)],
        4 => &[(14.0, 13.0, 6.6, 6.8), (8.0, 18.4, 6.0, 5.4), (18.6, 19.2, 5.2, 4.6)],
        5 => &[(17.0, 14.5, 6.0, 9.2), (9.0, 17.4, 6.8, 6.4)],
        6 => &[(13.0, 14.4, 9.0, 9.4), (5.0, 21.0, 3.2, 2.8)],
        _ => &[(12.0, 17.0, 10.2, 6.8), (21.0, 21.2, 3.2, 2.6)],
    };
    let set: Vec<_> = if kind == 8 { vec![(12.5, 16.0, 8.4, 7.8)] } else { set.to_vec() };
    // gravel round the foot
    for i in 0..if big { 9 } else { 5 } {
        let (x, y) = (2 + (hash(i, v as i32, 41) % (im.w as u32 - 5)) as i32, im.h - 4 + (hash(i, v as i32, 42) % 3) as i32);
        im.rect(x, y, 2, 1, tone(rgb(base), -0.4));
        im.set(x, y, tone(rgb(base), 0.8))
    }
    for (i, (x, y, rx, ry)) in set.iter().enumerate() {
        // each stone shades the one behind it
        if i > 0 {
            let s = im.clone();
            for yy in 0..im.h {
                for xx in 0..im.w {
                    let (u, w) = ((xx as f32 - x * k) / (rx * k + 2.0), (yy as f32 - y * k) / (ry * k + 1.6));
                    if u * u + w * w < 1.0 && s.on(xx, yy) {
                        im.set(xx, yy, tone(s.get(xx, yy), -1.1))
                    }
                }
            }
        }
        stone(
            &mut im,
            x * k,
            y * k,
            rx * k,
            ry * k,
            v * 7 + i as u32 * 3 + b as u32 * 13 + 1,
            if kind == 8 {
                0xb09c84
            } else if i % 2 == 1 {
                tone(rgb(base), 0.25) & 0xffffff
            } else {
                base
            },
            1.0,
        );
    }
    let body = im.clone();
    let (mx, my, mrx, mry) = *set.iter().max_by(|a, b| (a.2 * a.3).total_cmp(&(b.2 * b.3))).unwrap();
    // what the biome leaves on it
    let cap = |im: &mut Img, deep: u32, c: u32, amount: u32| {
        for x in 0..im.w {
            let mut d = 0;
            for y in 0..im.h {
                if body.on(x, y) {
                    let n = deep + hash(x / 2, v as i32, 9) % 3;
                    if d < n && hash(x / 3, v as i32, 10) % 4 < amount {
                        im.set(
                            x,
                            y,
                            tone(
                                rgb(c),
                                if d == 0 {
                                    1.1
                                } else if d + 1 == n {
                                    -0.9
                                } else {
                                    0.0
                                },
                            ),
                        )
                    }
                    d += 1;
                    if d > 5 {
                        break;
                    }
                }
            }
        }
    };
    match b {
        1 => cap(&mut im, 1, 0xc4e2ea, 3),
        2 => cap(&mut im, 2, 0x74a04c, 3),
        3 => {
            let (mut x, mut y) = (mx - mrx * 0.5, my - mry * 0.1);
            for i in 0..9 {
                let c = rgb([0xffb040, 0xf06828][i % 2]);
                im.over(x as i32, y as i32, c);
                im.over(x as i32 + 1, y as i32, rgb(0xb83c20));
                x += 1.0 + (hash(i as i32, v as i32, 3) % 2) as f32 * 0.5;
                y += [1.0, -0.6, 1.2, 0.2][(hash(i as i32, v as i32, 4) % 4) as usize]
            }
        }
        4 if v % 3 == 0 && matches!(kind, 0 | 9) => {
            let (x, y) = ((mx * k) as i32 - 2, (my * k) as i32 - 1);
            for (dx, dy) in
                [(2, -2), (1, -1), (3, -1), (0, 0), (4, 0), (1, 1), (3, 1), (2, 2), (2, 3), (2, 4), (0, 4), (4, 4), (2, 0)]
            {
                im.over(x + dx, y + dy, rgb(0xf4dc94))
            }
        }
        _ => {}
    }
    if big {
        cap(&mut im, 2, 0x86b058, 3)
    }
    // ore: a seam across the biggest stone, with angular lumps standing proud of it
    let ore = match kind {
        1 => Some(0xd87c40u32),
        2 => Some(0xc0aca4),
        3 => Some(0xd8e4f0),
        4 => Some(0xf8c038),
        7 => Some(0x34303e),
        _ => None,
    };
    if let Some(c) = ore {
        let halo = match kind {
            1 => 0x8a4a30u32,
            2 => 0x8a5444,
            3 => 0x7888a0,
            4 => 0x94682c,
            _ => 0x24202c,
        };
        let up = if v % 2 == 0 { 1.0f32 } else { -1.0 };
        for i in 0..40 {
            let t = i as f32 / 20.0 - 1.0;
            let (x, y) = (mx + t * mrx, my - up * t * mry * 0.55 + (t * 5.0 + v as f32).sin() * 1.3);
            im.over(x as i32, y as i32, rgb(halo));
            if i % 3 != 0 {
                im.over(x as i32, y as i32 + 1, rgb(c))
            }
        }
        for (i, (t, o, q)) in
            [(-0.62f32, 1.4f32, 2.7f32), (0.62, 0.6, 2.6), (-0.16, -2.4, 2.5), (0.26, 3.2, 2.4), (0.02, 0.6, 3.5)]
                .into_iter()
                .enumerate()
        {
            let (x, y) = (mx + t * mrx, my - up * t * mry * 0.55 + o);
            if !body.on(x as i32, y as i32) || !body.on(x as i32, (y + 2.0) as i32) {
                continue;
            }
            for yy in -4..5 {
                for xx in -4..5 {
                    if ((xx * xx + yy * yy) as f32) < (q + 1.0) * (q + 1.0) {
                        im.over(x as i32 + xx, y as i32 + yy, rgb(halo))
                    }
                }
            }
            stone(&mut im, x, y, q, q * 0.95, i as u32 * 5 + v + kind as u32, c, if kind == 7 { 1.5 } else { 1.2 });
            im.over((x - q * 0.45) as i32, (y - q * 0.5) as i32, if kind == 7 { rgb(0xa8a4c0) } else { rgb(0xffffff) });
        }
        if kind == 1 {
            for i in 0..3 {
                let (x, y) = ((mx + (hf(i, 1, v) - 0.5) * mrx * 1.3) as i32, (my + (hf(i, 2, v) - 0.3) * mry) as i32);
                im.over(x, y, rgb(0x5cae98));
                im.over(x + 1, y, rgb(0x458a7c))
            }
        }
    }
    // crystals grow out of the stone rather than sit in it
    if kind == 5 || kind == 6 {
        let c = if kind == 5 { 0x4cd8c4 } else { [0xe0608cu32, 0x5c9ce8, 0x58c078, 0xb078e0][(v % 4) as usize] };
        let y = my + mry * 0.25;
        for yy in 0..4 {
            for xx in -7..8i32 {
                if xx.abs() < 8 - yy * 2 {
                    im.over(mx as i32 + xx, y as i32 + yy - 1, tone(rgb(base), -1.6))
                }
            }
        }
        for (dx, dy, h, w, l) in [
            (-2.5f32, -1.0f32, 11.0f32, 3.4f32, -1.5f32),
            (3.4, -1.0, 9.0, 3.0, 2.0),
            (-6.0, 1.0, 6.0, 2.6, -2.2),
            (0.8, 1.0, 13.0, 4.0, 0.4),
            (5.8, 1.6, 5.0, 2.4, 2.2),
        ] {
            spike(&mut im, mx + dx, y + dy, h, w, l, c)
        }
        for (x, h) in [(-4, 2), (3, 3)] {
            im.rect(mx as i32 + x, y as i32 + 2 - h + 1, 2, h, tone(rgb(c), 0.6))
        }
    }
    // a geode, split open
    if kind == 8 {
        // the break runs aslant; crystals point in from the rim towards a crooked hollow
        for y in 0..26 {
            for x in 0..26 {
                let (dx, dy) = (x as f32 + 0.5 - 14.6, y as f32 + 0.5 - 16.4);
                let (u, w) = ((dx * 0.86 + dy * 0.5) / 4.6, (dy * 0.86 - dx * 0.5) / 7.0);
                let q = (u * u + w * w).sqrt();
                let a = ((w.atan2(u) + 3.2) * 2.6) as i32;
                let tip = 0.18 + hf(a, 3, v) * 0.5;
                if q < 1.0 {
                    im.over(
                        x,
                        y,
                        if q > 0.86 {
                            rgb(if dx + dy < 0.0 { 0xf4ead8 } else { 0xb8a894 })
                        } else if q > tip {
                            rgb([0xc49cf0, 0x9468cc, 0xdcc0fc, 0x7c54b4][(a % 4) as usize])
                        } else {
                            rgb(0x382454)
                        },
                    )
                }
            }
        }
        im.over(11, 13, rgb(0xffffff));
        im.over(17, 20, rgb(0xf0e0ff));
    }
    im.outline();
    im
}
/// Bits and pieces on a mine floor, nothing you can bump into. `v` 0 to 8.
pub fn litter(biome: u32, v: u32) -> Img {
    let b = biome.min(4) as usize;
    let base = [0x8c8690u32, 0x74909c, 0x8a806c, 0x74545a, 0x8a847c][b];
    let mut im = Img::new(20, 18);
    let glow = [0xf0b860u32, 0x70d8e8, 0xa8e078, 0xf08048, 0xf0d490][b];
    match v {
        0 | 1 | 2 => {
            for i in 0..5 + v as i32 {
                let q = 1.3 + hf(i, 1, v + 60) * 1.7;
                stone(
                    &mut im,
                    4.0 + hf(i, 2, v + 60) * 12.0,
                    8.0 + hf(i, 3, v + 60) * 6.0,
                    q,
                    q * 0.8,
                    i as u32 + v * 9,
                    base,
                    1.0,
                )
            }
        }
        3 => {
            for (x, y, h, w) in [(6.0, 14.0, 9.0, 4.4), (13.0, 15.0, 12.0, 5.0), (9.5, 16.0, 6.0, 3.6)] {
                spike(&mut im, x, y, h, w, 0.0, base)
            }
        }
        4 => {
            let c = ramp(if b == 3 { 0xd86840 } else { glow });
            for (x, y, h, w) in [(5, 14, 5, 3), (10, 15, 8, 4), (15, 14, 4, 2)] {
                im.rect(x, y - h, 2, h, rgb(0xe8dcc8));
                im.set(x + 1, y - 1, rgb(0xb8a890));
                im.ell(x as f32 + 1.0, (y - h) as f32, w as f32 * 0.9, 2.2, c[2]);
                im.rect(x - w / 2, y - h - 1, w / 2 + 1, 1, c[4]);
                im.rect(x - w / 2, y - h + 1, w + 1, 1, c[1])
            }
        }
        5 => {
            let q = ramp(0xd8ccb4);
            im.ell(6.0, 11.0, 3.4, 3.0, q[3]);
            im.rect(4, 13, 4, 2, q[2]);
            im.rect(4, 11, 2, 2, rgb(0x3a3038));
            im.rect(7, 11, 1, 2, rgb(0x3a3038));
            im.set(5, 14, rgb(0x5a4c50));
            im.line(11, 14, 17, 11, q[3]);
            im.rect(17, 10, 2, 2, q[2]);
            im.rect(10, 14, 2, 2, q[2]);
            im.line(12, 16, 16, 16, q[1])
        }
        6 => {
            let lava = b == 3;
            let c = ramp(if lava { 0xe86830 } else { [0x4c5878, 0x4a98b8, 0x5a7c50, 0, 0x4c4c90][b] });
            im.ell(10.0, 11.0, 8.4, 4.4, tone(rgb(base), -1.6));
            im.ell(10.0, 11.4, 7.4, 3.6, c[1]);
            im.ell(9.0, 11.8, 5.0, 2.2, c[2]);
            im.line(5, 10, 9, 9, c[4]);
            im.set(13, 13, c[4]);
            return im;
        }
        7 => {
            let q = ramp(0x9a6c44);
            im.line(4, 15, 13, 6, q[1]);
            im.line(4, 14, 12, 6, q[3]);
            let i = ramp(0x8a8894);
            im.line(8, 3, 13, 5, i[3]);
            im.line(13, 5, 16, 10, i[2]);
            im.line(9, 4, 13, 6, i[1]);
            im.set(16, 11, rgb(0xa05838))
        }
        _ => {
            spike(&mut im, 7.0, 14.0, 7.0, 3.0, -1.2, glow);
            spike(&mut im, 11.0, 15.0, 9.0, 3.4, 0.6, glow);
            spike(&mut im, 14.5, 15.0, 5.0, 2.6, 1.6, glow)
        }
    }
    im.outline();
    im
}

/// A growing crop, 20x36 (gourds and heads are wider at the base).
pub fn weed(v: u8, season: usize) -> Img {
    let mut im = Img::new(18, 18);
    let g = ramp([0x5a9c40, 0x4a8a3c, 0xa8803c, 0x98a898][season]);
    match v {
        0 => {
            for (dx, h) in [(-6, 8), (-3, 12), (0, 14), (3, 11), (6, 8)] {
                im.line(9, 17, 9 + dx, 17 - h, g[2 + (dx.abs() % 2) as usize]);
                im.line(10, 17, 10 + dx, 17 - h, g[1])
            }
        }
        1 => {
            for (x, y) in [(5.0, 12.0), (13.0, 12.0), (9.0, 8.0)] {
                im.ball(x, y, 4.2, 3.6, [0x5a9c40, 0x4a8a3c, 0xa8803c, 0x98a898][season])
            }
            for (x, y) in [(4, 9), (12, 9), (9, 5)] {
                im.rect(x, y, 2, 2, rgb([0xf0a0d0, 0xb080e0, 0xd05840, 0xd8e8f8][season]))
            }
        }
        _ => {
            im.line(9, 17, 9, 6, g[1]);
            for y in [7, 10, 13] {
                im.poly(&[(9.0, y as f32), (3.0, y as f32 - 3.0), (4.0, y as f32 + 2.0)], g[3]);
                im.poly(&[(10.0, y as f32), (16.0, y as f32 - 3.0), (15.0, y as f32 + 2.0)], g[2])
            }
            im.rect(8, 3, 3, 3, rgb([0xffe060, 0xffffff, 0xd87838, 0xe8f0f8][season]))
        }
    }
    if v == 1 {
        im.outline()
    }
    im
}
pub fn grass(v: u8, season: usize) -> Img {
    let mut im = Img::new(18, 18);
    let g = ramp([0x78c048, 0x58a03c, 0xc89840, 0xb8c8c0][season]);
    for i in 0..9 {
        let x = 1 + i * 2;
        let h = 6 + (hash(i, v as i32, 3) % 8) as i32;
        let d = (hash(i, v as i32, 5) % 3) as i32 - 1;
        im.line(x, 17, x + d, 17 - h, g[1 + (i % 3) as usize]);
        im.line(x + 1, 17, x + 1, 17 - h / 2, g[1]);
        im.set(x + d, 17 - h, g[4])
    }
    im
}
/// Twig, stumps, diggable spots and everything else that can lie on the ground.
pub fn ground_obj(kind: &str, biome: u32, on: bool, frame: u8) -> Img {
    if let Some(k) = kind.strip_prefix("cache") {
        return crate::loot::cache(k.parse().unwrap_or(0), biome, on);
    }
    let w = ramp(WOOD);
    let mut im = Img::new(20, 24);
    match kind {
        "twig" => {
            im.thick(3.0, 19.0, 16.0, 14.0, 1.6, w[2]);
            im.line(3, 20, 16, 15, w[1]);
            im.line(9, 17, 7, 12, w[2]);
            im.line(12, 15, 15, 10, w[1]);
            im.ell(3.5, 19.5, 1.6, 1.6, rgb(0xe8c890));
            im.rect(14, 9, 2, 2, rgb(0x7ab850))
        }
        "stump" => {
            cyl(&mut im, 4, 13, 12, 9, 0x8a6040);
            im.rect(2, 19, 3, 3, w[1]);
            im.rect(15, 19, 3, 3, w[0]);
            im.ell(10.0, 13.0, 6.5, 3.6, rgb(0xe0b880));
            im.ell(10.0, 13.0, 4.2, 2.2, rgb(0xc89860));
            im.ell(10.0, 13.0, 2.0, 1.0, rgb(0xe8c890))
        }
        "bigstump" => {
            im = Img::new(36, 32);
            cyl(&mut im, 6, 14, 24, 15, 0x7a5840);
            im.poly(&[(6.0, 22.0), (1.0, 30.0), (10.0, 30.0)], w[1]);
            im.poly(&[(29.0, 22.0), (35.0, 30.0), (24.0, 30.0)], w[0]);
            im.ell(18.0, 14.0, 12.5, 6.5, rgb(0xd8a870));
            im.ell(18.0, 14.0, 9.0, 4.5, rgb(0xc08e58));
            im.ell(18.0, 14.0, 6.0, 3.0, rgb(0xd8a870));
            im.ell(18.0, 14.0, 2.6, 1.4, rgb(0xa87848));
            for (x, y) in [(8, 17), (11, 24), (26, 20)] {
                im.rect(x, y, 3, 2, rgb(0x78b050));
                im.rect(x + 1, y + 2, 2, 1, rgb(0x588c40))
            }
            im.ball(28.0, 24.0, 3.0, 2.0, 0xd86048)
        }
        "dig" => {
            let c = ramp(0xb88a5c);
            for (x, dy) in [(6, 0), (10, 2), (13, 0)] {
                let s = if (frame as i32 + x) % 2 == 0 { 0 } else { 1 };
                im.line(x, 21, x + s, 16 - dy, c[3]);
                im.line(x + 1, 21, x + s + 1, 17 - dy, c[1]);
                im.set(x + s, 15 - dy, rgb(0xf0d0a0))
            }
        }
        "crate" => {
            let c = [WOOD, 0x7a98a0, 0x8a7a50, 0x8a4a3c, 0x8a7c68][biome.min(4) as usize];
            let r = ramp(c);
            im.rect(2, 7, 16, 15, r[2]);
            for k in 0..3 {
                im.rect(2, 7 + k * 5, 16, 1, r[3]);
                im.rect(2, 11 + k * 5, 16, 1, r[1])
            }
            im.line(4, 20, 15, 9, r[3]);
            im.line(5, 20, 16, 9, r[1]);
            beam(&mut im, 2, 7, 3, 15, c);
            beam(&mut im, 15, 7, 3, 15, c);
            im.rect(2, 5, 16, 2, r[4])
        }
        "ladder" => {
            im.rect(2, 6, 16, 16, rgb(0x120c1c));
            im.rect(1, 5, 18, 2, rgb(0x6a6478));
            im.rect(1, 21, 18, 2, rgb(0x4a4458));
            beam(&mut im, 5, 3, 2, 19, 0xc89058);
            beam(&mut im, 13, 3, 2, 19, 0xc89058);
            for y in [6, 10, 14, 18] {
                im.rect(7, y, 6, 1, w[4]);
                im.rect(7, y + 1, 6, 1, w[1])
            }
        }
        "lever" => {
            im.rect(4, 17, 12, 5, rgb(0x7a7688));
            im.rect(4, 17, 12, 1, rgb(0xb0acc0));
            im.rect(8, 15, 4, 3, rgb(0x4a4658));
            if on {
                im.thick(10.0, 16.0, 15.0, 8.0, 1.0, rgb(0xc8c4d4));
                im.ball(15.0, 7.0, 2.5, 2.5, 0x58d878)
            } else {
                im.thick(10.0, 16.0, 5.0, 8.0, 1.0, rgb(0xc8c4d4));
                im.ball(5.0, 7.0, 2.5, 2.5, 0xe84848)
            }
        }
        "treasure" => {
            beam(&mut im, 2, 12, 16, 10, 0xa85c30);
            im.ell_with(10.0, 12.0, 8.0, 6.0, |_, dy, _, y| if dy > 0.0 { 0 } else { ramp(0xc87840)[if y < 8 { 3 } else { 2 }] });
            for x in [4, 14] {
                im.rect(x, 7, 2, 15, rgb(0xf0c040));
                im.rect(x + 1, 7, 1, 15, rgb(0xb88420))
            }
            im.rect(2, 12, 16, 1, rgb(0xf0c040));
            im.rect(8, 11, 4, 5, rgb(0xffe080));
            im.rect(9, 13, 2, 2, rgb(0x4a2c20))
        }
        "fountain" => {
            im = Img::new(28, 34);
            im.ell(14.0, 26.0, 12.5, 6.0, rgb(0x8a88a0));
            im.ell(14.0, 24.5, 12.5, 6.0, rgb(0xb8b4cc));
            im.ell(14.0, 24.5, 10.0, 4.4, rgb(if on { 0x5a586a } else { 0x58c8e8 }));
            if !on {
                im.ell(12.0, 24.0, 5.0, 1.6, rgb(0xa8f0ff))
            }
            cyl(&mut im, 11, 12, 6, 13, 0xb8b4cc);
            im.ell(14.0, 12.0, 6.5, 3.0, rgb(0xd0cce0));
            im.ball(14.0, 7.0, 3.0, 3.6, 0xd8d4e8);
            if !on {
                let o = (frame % 2) as i32;
                for x in [7, 20] {
                    im.rect(x, 13 + o, 1, 10, rgb(0xc8f4ff));
                    im.rect(x + 1, 14 - o, 1, 9, rgb(0x78d8f0))
                }
            }
        }
        "lift" => {
            im = Img::new(24, 38);
            im.rect(2, 6, 20, 30, rgb(0x2a2434));
            beam(&mut im, 2, 4, 3, 32, 0x8a6a4a);
            beam(&mut im, 19, 4, 3, 32, 0x8a6a4a);
            beam(&mut im, 0, 2, 24, 4, 0x9a7a54);
            for x in [8, 12, 16] {
                im.rect(x, 12, 1, 21, rgb(0x8a88a0))
            }
            im.rect(5, 12, 14, 1, rgb(0xb0aec0));
            im.rect(5, 22, 14, 1, rgb(0xb0aec0));
            im.rect(5, 33, 14, 2, rgb(0x6a6878));
            im.line(12, 6, 12, 12, rgb(0xd0c8b0));
            im.rect(19, 18, 4, 6, rgb(0x5a586a));
            im.set(20, 20, rgb(0x60f080));
            im.set(20, 22, rgb(0xf06050))
        }
        _ => {}
    }
    if kind != "dig" {
        im.outline()
    }
    im
}
/// Tilled soil with neighbours joined up. mask bits: 1 up, 2 right, 4 down, 8 left.
pub fn soil(mask: u8, wet: bool, fert: bool) -> Img {
    let mut im = Img::new(16, 16);
    let r = ramp(if wet { 0x74492f } else { 0xb07c4c });
    for y in 0..16 {
        for x in 0..16 {
            let edge = |on: bool, d: i32| on || d >= 1 + (hash(x / 2 + y / 2, d, 3) % 2) as i32;
            if !(edge(mask & 1 != 0, y) && edge(mask & 8 != 0, x) && edge(mask & 2 != 0, 15 - x) && edge(mask & 4 != 0, 15 - y)) {
                continue;
            }
            let k = (y + (hash(x / 4, 0, 6) % 2) as i32) % 5;
            let l = match k {
                0 => 1,
                1 => 3,
                2 => 2,
                3 => 2,
                _ => 1,
            };
            im.set(
                x,
                y,
                if hash(x, y, 31) % 23 == 0 {
                    r[3]
                } else if hash(x, y, 37) % 19 == 0 {
                    r[1]
                } else {
                    r[l]
                },
            );
            if (mask & 1 == 0 && y < 3) || (mask & 8 == 0 && x < 3) {
                im.set(x, y, r[0])
            }
        }
    }
    if fert {
        for i in 0..7 {
            im.over((hash(i, 1, 8) % 16) as i32, (hash(i, 2, 8) % 16) as i32, rgb(0xe8e0b0))
        }
    }
    im
}
/// mask bits: 1 left, 2 right.
pub fn fence(mask: u8, col: u32) -> Img {
    let mut im = Img::new(18, 22);
    let c = col;
    for y in [9, 15] {
        if mask & 1 != 0 {
            beam(&mut im, 0, y, 9, 3, c)
        }
        if mask & 2 != 0 {
            beam(&mut im, 9, y, 9, 3, c)
        }
    }
    beam(&mut im, 7, 5, 4, 16, c);
    im.rect(7, 4, 4, 1, ramp(c)[4]);
    im.rect(8, 3, 2, 1, ramp(c)[3]);
    let l = mask & 1 != 0;
    let r = mask & 2 != 0;
    im.outline();
    if l {
        for y in 0..22 {
            if y < 8 || y > 18 {
                im.set(0, y, 0)
            }
        }
    }
    if r {
        for y in 0..22 {
            if y < 8 || y > 18 {
                im.set(17, y, 0)
            }
        }
    }
    im
}

/// Placeable machines and decor. `frame` animates while working.
pub fn machine(id: &str, frame: u8, on: bool) -> Img {
    let mut im = Img::new(18, 30);
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    match id {
        "chest" => {
            beam(&mut im, 1, 17, 16, 11, 0xb07840);
            im.rect(1, 12, 16, 6, ramp(0xc88c50)[2]);
            im.rect(1, 12, 16, 1, ramp(0xc88c50)[4]);
            im.rect(1, 17, 16, 1, rgb(0x5a3420));
            for x in [3, 13] {
                im.rect(x, 12, 2, 16, rgb(0x8a8898));
                im.rect(x, 12, 2, 1, rgb(0xd0cede))
            }
            im.rect(7, 16, 4, 4, rgb(0xf0c848));
            im.rect(8, 18, 2, 1, rgb(0x6a4420))
        }
        "furnace" => {
            for y in 0..18 {
                for x in 0..16 {
                    let v = hf((x + y / 4 % 2 * 3) / 5, y / 4, 4);
                    let r = ramp(0x8a8c98);
                    im.set(
                        1 + x,
                        10 + y,
                        if y % 4 == 3 || (x + y / 4 % 2 * 3) % 5 == 4 {
                            r[1]
                        } else if v > 0.6 {
                            r[3]
                        } else {
                            r[2]
                        },
                    )
                }
            }
            im.rect(3, 6, 12, 4, rgb(0x7a7888));
            im.rect(3, 6, 12, 1, rgb(0xb8b4c4));
            im.rect(6, 3, 6, 3, rgb(0x5a5868));
            im.rect(5, 18, 8, 8, rgb(0x2a1c24));
            im.rect(5, 17, 8, 1, rgb(0x5a5868));
            if on {
                im.rect(6, 21 - o, 6, 5 + o, rgb(0xf06828));
                im.rect(7, 22, 4, 4, rgb(0xffc040));
                im.rect(8 + o, 23, 1, 3, rgb(0xfff4b0))
            }
        }
        "preserves" => {
            im.ball(9.0, 20.0, 7.5, 8.0, 0xb06848);
            im.rect(4, 10, 10, 3, rgb(0xf0d8a8));
            im.rect(4, 12, 10, 1, rgb(0xb89868));
            im.rect(6, 17, 6, 5, rgb(0xfff0d0));
            im.ball(9.0, 19.5, 1.8, 1.6, 0xd83848);
            if on {
                im.rect(6 + o * 4, 7, 2, 2, rgb(0xffffff))
            }
        }
        "keg" => {
            // staves swell at the waist, hoops and foot follow the round, and the lid shows from above
            let r = ramp(0x9a6438);
            for x in 0..15 {
                let i = (x == 0 || x == 14) as i32;
                let d = rise(x, 15, 2);
                im.rect(
                    1 + x,
                    12 + i * 2,
                    1,
                    16 - d - i * 3,
                    if x % 4 == 3 {
                        r[1]
                    } else if x < 5 {
                        r[3]
                    } else if x > 11 {
                        r[1]
                    } else {
                        r[2]
                    },
                )
            }
            for y in [16, 25] {
                for x in 0..15 {
                    let i = (x == 0 || x == 14) as i32;
                    if i == 1 && y == 25 {
                        continue;
                    }
                    let y = y - rise(x, 15, 2);
                    im.rect(1 + x, y, 1, 2, rgb(if x > 11 { 0x4e4c5c } else { 0x6a6878 }));
                    if x < 12 {
                        im.set(1 + x, y, rgb(0xa8a6b8))
                    }
                }
            }
            im.ell(8.5, 12.0, 6.6, 2.4, r[1]);
            im.ell(8.5, 11.8, 5.6, 1.7, r[3]);
            for x in [6, 10] {
                im.over(x, 11, r[2]);
                im.over(x, 12, r[2])
            }
            im.rect(8, 20, 2, 3, rgb(0xe0b048));
            if on {
                im.rect(8, 8 - o, 1, 2, rgb(0xe8f4ff));
                im.rect(6 + o * 3, 6, 1, 1, rgb(0xe8f4ff))
            }
        }
        "cheese_press" => {
            // a screw press: two posts, a capstan and a round of cheese under the plate
            beam(&mut im, 1, 24, 16, 5, 0x7a5438);
            beam(&mut im, 2, 9, 3, 16, 0x9a6c44);
            beam(&mut im, 13, 9, 3, 16, 0x9a6c44);
            beam(&mut im, 1, 7, 16, 4, 0xa87848);
            let d = if on { o } else { 0 };
            for y in 2..16 + d {
                im.rect(8, y, 2, 1, rgb(if y % 2 == 0 { 0xc8c4d0 } else { 0x7a7888 }))
            }
            im.rect(4 + o * d, 2, 10, 2, rgb(0x5a5868));
            im.rect(4 + o * d, 2, 10, 1, rgb(0xa8a4b4));
            drum(&mut im, 9, 24, 5, 5, 0xe8bc50);
            im.ell(9.0, 18.6, 5.0, 1.8, rgb(0xf8dc88));
            im.rect(4, 16 + d, 10, 2, rgb(0x8a6a50));
            im.rect(4, 16 + d, 10, 1, rgb(0xc89c70));
            im.rect(1, 24, 16, 1, w[4]);
        }
        "mayo_maker" => {
            // a stoneware churn with a crank, and a jar waiting beside it
            drum(&mut im, 8, 28, 6, 13, 0xe0d8c8);
            im.rect(2, 18, 12, 2, rgb(0x6a90a4));
            im.rect(12, 18, 2, 2, rgb(0x4c7084));
            im.ell(8.0, 14.5, 6.0, 2.4, ramp(0xa87848)[3]);
            im.ell(8.0, 14.3, 4.6, 1.6, ramp(0xa87848)[2]);
            im.rect(7, 6, 2, 8, rgb(0x8a8898));
            im.rect(7, 6, 1, 8, rgb(0xc8c4d0));
            im.thick(8.0, 6.0, 14.0, 6.0 + o as f32 * on as i32 as f32 * 2.0, 0.8, rgb(0x8a8898));
            im.ball(14.5, 5.0 + (o * on as i32 * 2) as f32, 1.8, 2.0, 0xb85c48);
            im.rect(12, 21, 5, 8, rgb(0xfff4d8));
            im.rect(12, 21, 1, 8, rgb(0xffffff));
            im.rect(16, 21, 1, 8, rgb(0xd8c8a0));
            im.rect(12, 20, 5, 2, rgb(0xc89c50));
        }
        "mill" => {
            // two millstones, the top one turning, flour spilling from a spout into a sack
            drum(&mut im, 9, 28, 8, 5, 0x9a6c44);
            drum(&mut im, 9, 23, 7, 4, 0x9c9894);
            let d = o * on as i32;
            drum(&mut im, 9, 18, 7, 4, 0xb8b2a8);
            im.ell(9.0, 13.5, 7.0, 2.8, rgb(0xd0cac0));
            for k in 0..4 {
                let a = k as f32 * FRAC_PI_2 + d as f32 * 0.7;
                im.line(9, 13, (9.0 + a.cos() * 6.0) as i32, (13.4 + a.sin() * 2.2) as i32, rgb(0x9a948c))
            }
            im.ell(9.0, 13.4, 1.8, 1.0, rgb(0x3a3034));
            im.thick(14.0, 13.0, 14.0 - d as f32, 6.0, 0.8, w[3]);
            im.poly(&[(5.0, 5.0), (12.0, 5.0), (10.0, 10.0), (7.0, 10.0)], w[2]);
            im.rect(5, 4, 8, 2, rgb(0xe8c868));
            im.rect(7, 23, 4, 4, rgb(0xfff8ec));
        }
        "seed_maker" => {
            // a hopper on legs that drops seed into a drawer
            for x in [2, 14] {
                beam(&mut im, x, 18, 2, 11, 0x7a5438)
            }
            im.poly(&[(1.0, 7.0), (17.0, 7.0), (13.0, 16.0), (5.0, 16.0)], ramp(0x6e9470)[2]);
            im.poly(&[(1.0, 7.0), (5.0, 7.0), (7.0, 16.0), (5.0, 16.0)], ramp(0x6e9470)[3]);
            im.poly(&[(14.0, 7.0), (17.0, 7.0), (13.0, 16.0), (12.0, 16.0)], ramp(0x6e9470)[1]);
            im.ell(9.0, 6.5, 8.0, 2.6, ramp(0x6e9470)[4]);
            im.ell(9.0, 6.5, 6.8, 1.9, rgb(0x3c3028));
            for (x, y, c) in [(5, 5, 0xd86848u32), (9, 4, 0xe8b048), (12, 6, 0x8ab058), (7, 6, 0xe8b048)] {
                im.ball(x as f32, y as f32 + (o * on as i32) as f32, 1.8, 1.6, c)
            }
            beam(&mut im, 3, 16, 12, 6, 0x9a6c44);
            im.ell(13.5, 18.5, 2.2, 2.2, rgb(0xb0acb8));
            im.set(13, 18, rgb(0x4a4658));
            beam(&mut im, 4, 23, 10, 5, 0xb88850);
            for i in 0..7 {
                im.rect(5 + i, 22 + i % 2, 1, 1, rgb([0xf0e0b0, 0xc89858][i as usize % 2]))
            }
            im.rect(8, 25, 2, 1, w[0]);
        }
        "loom" => {
            beam(&mut im, 1, 5, 3, 23, WOOD);
            beam(&mut im, 14, 5, 3, 23, WOOD);
            beam(&mut im, 1, 4, 16, 3, WOOD);
            beam(&mut im, 1, 22, 16, 3, WOOD);
            for x in 4..14 {
                im.rect(x, 7, 1, 15, rgb(if x % 2 == 0 { 0xf4ecf8 } else { 0xc8b8e0 }))
            }
            im.rect(4, 15, 10, 7, rgb(0xb8a0e0));
            for x in 4..14 {
                if (x / 2) % 2 == 0 {
                    im.rect(x, 17, 1, 2, rgb(0xf0c0e0))
                }
            }
            if on {
                im.rect(5 + o * 5, 13, 4, 2, w[4])
            }
        }
        "bee_house" => {
            beam(&mut im, 3, 24, 2, 4, 0x7a5438);
            beam(&mut im, 13, 24, 2, 4, 0x7a5438);
            beam(&mut im, 2, 15, 14, 5, 0xf0c050);
            beam(&mut im, 2, 20, 14, 5, 0xe8b440);
            im.poly(&[(0.0, 15.0), (3.0, 9.0), (15.0, 9.0), (18.0, 15.0)], ramp(0xa87038)[2]);
            im.rect(3, 9, 12, 1, ramp(0xa87038)[4]);
            im.rect(6, 22, 6, 1, rgb(0x3a2430));
            im.rect(7, 17, 4, 1, rgb(0x3a2430));
            for (x, y) in [(3 + o * 2, 6), (14 - o, 12)] {
                im.rect(x, y, 2, 1, rgb(0xffd840));
                im.set(x + 1, y, rgb(0x2a2030))
            }
        }
        "sprinkler_row" => {
            // a pipe along the row, with a jet every few inches
            let r = ramp(0xb87448);
            for x in [2, 14] {
                im.rect(x, 24, 2, 4, rgb(0x6a5a50));
                im.rect(x, 24, 1, 4, rgb(0x8a7868))
            }
            im.rect(0, 21, 18, 4, r[2]);
            im.rect(0, 21, 18, 1, r[4]);
            im.rect(0, 24, 18, 1, r[1]);
            for x in [0, 5, 11, 16] {
                im.rect(x, 20, 2, 6, r[3]);
                im.rect(x + 1, 20, 1, 6, r[1])
            }
            for x in [2, 8, 14] {
                im.rect(x, 18, 2, 3, rgb(0x9aa4a8));
                im.set(x, 18, rgb(0xe0e8e8))
            }
            im.ell(9.0, 18.5, 0.1, 0.1, 0);
            for (x, y) in [(8, 26), (9, 26), (7, 27), (10, 27), (8, 28), (9, 28)] {
                im.set(x, y, rgb(0xb84c3c))
            }
            im.set(8, 27, rgb(0xe88868));
        }
        "sprinkler_spin" => {
            let r = ramp(0xc8a048);
            let k = ramp(0x5c6468);
            for (x0, x1) in [(8.0, 3.0), (10.0, 15.0), (9.0, 9.0)] {
                im.thick(x0, 18.0, x1, 27.0, 0.8, k[2]);
                im.rect(x1 as i32 - 1, 27, 2, 1, k[1])
            }
            im.rect(8, 11, 3, 9, r[2]);
            im.rect(8, 11, 1, 9, r[4]);
            im.rect(10, 11, 1, 9, r[1]);
            // four arms going round
            let q = o as f32;
            for (dx, dy) in
                [(7.0 - q * 3.0, q * 1.6), (-7.0 + q * 3.0, -q * 1.6), (q * 5.0, -2.2 + q * 0.4), (-q * 5.0, 2.2 - q * 0.4)]
            {
                im.line(9, 11, (9.0 + dx) as i32, (11.0 + dy) as i32, r[1]);
                im.rect((9.0 + dx) as i32, (10.0 + dy) as i32, 2, 2, r[3])
            }
            im.ball(9.5, 10.5, 2.4, 2.0, 0xc8a048);
        }
        "sprinkler_feed" => {
            let r = ramp(0xacb4c0);
            let g = ramp(0x6e8c4c);
            drum(&mut im, 9, 28, 6, 3, 0xacb4c0);
            im.rect(8, 17, 3, 8, r[2]);
            im.rect(8, 17, 1, 8, r[4]);
            // the hopper of compost on top, with a leaf painted on it
            im.rect(4, 9, 11, 8, g[2]);
            im.rect(4, 9, 2, 8, g[3]);
            im.rect(13, 9, 2, 8, g[1]);
            im.rect(4, 15, 11, 1, g[1]);
            im.poly(&[(5.0, 17.0), (14.0, 17.0), (11.0, 20.0), (8.0, 20.0)], g[1]);
            im.ell(9.5, 9.0, 5.6, 1.8, g[3]);
            im.ell(9.5, 9.0, 4.2, 1.1, rgb(0x5c4030));
            for (x, y) in [(9, 11), (8, 12), (9, 12), (10, 12), (8, 13), (9, 13), (9, 14)] {
                im.set(x, y, rgb(0xe8e4c0))
            }
            for s in [-1i32, 1] {
                im.line(9 + s, 22, 9 + s * 6, 20, r[2]);
                im.ell((9 + s * 6) as f32 + 0.5, 19.6, 1.6, 1.6, r[if s < 0 { 3 } else { 1 }])
            }
        }
        "sprinkler_tower" => {
            im = Img::new(26, 50);
            let w = ramp(0xa07850);
            // a raised tank on braced legs
            for (x0, x1) in [(7, 3), (18, 22)] {
                im.line(x0, 22, x1, 47, w[3]);
                im.line(x0 + 1, 22, x1 + 1, 47, w[1])
            }
            im.rect(12, 24, 2, 23, rgb(0x8c9498));
            im.rect(12, 24, 1, 23, rgb(0xc4ccd0));
            for (y, a, b) in [(30, 6, 20), (39, 4, 22)] {
                im.rect(a, y, b - a, 2, w[2]);
                im.rect(a, y, b - a, 1, w[3])
            }
            im.line(6, 38, 19, 32, w[1]);
            im.line(19, 38, 6, 32, w[2]);
            drum(&mut im, 13, 25, 9, 12, 0x5a9a90);
            for y in [14, 21] {
                im.rect(4, y, 18, 1, rgb(0x3c5c5c))
            }
            im.rect(6, 15, 1, 5, rgb(0xb8e0d8));
            im.poly(&[(3.0, 12.0), (13.0, 5.0), (23.0, 12.0)], w[2]);
            im.poly(&[(13.0, 5.0), (23.0, 12.0), (15.0, 12.0)], w[1]);
            im.line(4, 11, 13, 5, w[4]);
            im.rect(12, 2, 2, 4, rgb(0xc8a048));
            im.rect(8 + o, 1, 10 - o * 2, 2, rgb(0xd8b458));
            im.set(8 + o, 0, rgb(0xf0e0a0));
            im.set(17 - o, 0, rgb(0xf0e0a0));
        }
        "sprinkler" | "sprinkler2" | "sprinkler3" => {
            let c = match id {
                "sprinkler" => 0xb87448,
                "sprinkler2" => 0xacb4c0,
                _ => 0x5cbcac,
            };
            let r = ramp(c);
            drum(&mut im, 9, 28, 6, 3, c);
            im.ell(9.0, 25.4, 5.6, 2.0, r[3]);
            im.rect(7, 17, 4, 8, r[2]);
            im.rect(7, 17, 1, 8, r[4]);
            im.rect(10, 17, 1, 8, r[1]);
            im.rect(6, 21, 6, 2, r[1]);
            im.rect(6, 21, 6, 1, r[3]);
            for s in [-1i32, 1] {
                im.thick(9.0, 17.0, (9 + s * 5) as f32, 15.0, 1.0, r[2]);
                im.ell((9 + s * 6) as f32, 14.4, 1.8, 1.8, r[if s < 0 { 3 } else { 1 }]);
                im.rect(8 + s * 6, 13, 1, 1, rgb(0xd8f0f4))
            }
            im.ball(9.0, 15.0, 2.6, 2.4, c);
            im.set(8, 13, rgb(0xffffff));
            if id == "sprinkler3" {
                im.rect(8, 10, 2, 3, r[4])
            }
        }
        "scarecrow" => {
            im = Img::new(24, 40);
            beam(&mut im, 11, 14, 2, 25, 0x9a6c44);
            beam(&mut im, 2, 18, 20, 2, 0x9a6c44);
            im.poly(&[(5.0, 16.0), (19.0, 16.0), (18.0, 30.0), (6.0, 30.0)], rgb(0xc05838));
            for y in [19, 24, 29] {
                im.rect(6, y, 12, 1, rgb(0xe8a060))
            }
            for x in [8, 14] {
                im.rect(x, 16, 1, 14, rgb(0x8a3a28))
            }
            for x in [1, 2, 21, 22] {
                im.rect(x, 17 + x % 2, 1, 5, rgb(0xf0d070))
            }
            im.ball(12.0, 10.0, 5.0, 5.0, 0xe8d0a0);
            im.set(10, 10, rgb(0x2a2030));
            im.set(14, 10, rgb(0x2a2030));
            im.rect(10, 12, 5, 1, rgb(0x7a4a3a));
            im.ell(12.0, 6.5, 8.0, 2.2, rgb(0xe0bc50));
            im.ball(12.0, 4.5, 4.4, 3.8, 0xe0bc50);
            im.rect(8, 6, 9, 1, rgb(0xa03c38))
        }
        "torch" => {
            beam(&mut im, 8, 14, 3, 14, 0xa87040);
            im.rect(7, 12, 5, 3, rgb(0x5a4a50));
            let f = o as f32;
            im.blob(&[(9.5, 1.0 + f), (12.5, 7.0), (12.0, 11.0), (9.5, 13.0), (7.0, 11.0), (6.5, 7.0 + f)], rgb(0xf07828));
            im.blob(&[(9.5 + f, 5.0), (11.0, 9.0), (9.5, 12.0), (8.0, 9.0)], rgb(0xffd860))
        }
        "lamp_post" => return prop("lamppost", 0, 0, frame, on, ""),
        "fence" => return fence(3, 0xb8804c),
        "stone_path" | "wood_path" => {
            im = Img::new(16, 16);
            if id == "stone_path" {
                im.rect(0, 0, 16, 16, rgb(0x8a8c98));
                for (x, y, w, h) in [(0, 0, 9, 7), (10, 0, 6, 5), (0, 8, 5, 8), (6, 8, 10, 8), (10, 6, 6, 1)] {
                    beam(&mut im, x, y, w, h, 0xb0b4c0)
                }
            } else {
                for y in 0..4 {
                    beam(&mut im, 0, y * 4, 16, 4, if y % 2 == 0 { 0xb8804c } else { 0xc48c58 });
                    im.set(1, y * 4 + 2, rgb(0x5a3a28));
                    im.set(14, y * 4 + 2, rgb(0x5a3a28))
                }
            }
            return im;
        }
        "flower_pot" => {
            im.poly(&[(3.0, 18.0), (15.0, 18.0), (13.0, 28.0), (5.0, 28.0)], ramp(0xc87850)[2]);
            im.rect(2, 17, 14, 3, ramp(0xc87850)[3]);
            im.rect(11, 20, 3, 7, ramp(0xc87850)[1]);
            for (x, y) in [(5.0, 13.0), (9.0, 11.0), (13.0, 13.0)] {
                im.ball(x, y + 2.0, 3.4, 3.0, 0x5aae48);
                im.ball(x, y, 2.4, 2.2, [0xf07090, 0xffd850, 0xf08838, 0xe8f4ff][frame as usize % 4]);
                im.set(x as i32, y as i32, rgb(0xfff4c0))
            }
        }
        "garden_bench" => return prop("bench", 0, 0, 0, false, ""),
        "moth_statue" => {
            im = Img::new(26, 38);
            drum(&mut im, 13, 36, 9, 6, 0xc4b494);
            moth(&mut im, 13.0, 17.0, 0.5, on)
        }
        _ => im.ball(9.0, 20.0, 7.0, 7.0, 0xff00ff),
    }
    im.outline();
    im
}

fn blossom(im: &mut Img, x0: i32, y0: i32, w: i32, h: i32, season: usize, seed: u32) {
    let pal = [
        [0xf07898u32, 0xffe070, 0xffffff, 0xb088f0],
        [0xf05048, 0xffb030, 0xffffff, 0x6090f0],
        [0xf09030, 0xc84878, 0xffd860, 0xa04838],
        [0xf4f8ff, 0xd83848, 0xc0e0f0, 0xf4f8ff],
    ][season];
    let g = ramp([0x5cb048, 0x489840, 0x8a9a40, 0x6a9080][season]);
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

/// Outdoor and indoor set dressing.
pub fn prop(kind: &str, var: u32, season: usize, frame: u8, lit: bool, style: &str) -> Img {
    if let Some(im) = crate::room::piece(kind, var, season, frame, lit, style) {
        return im;
    }
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    let mut im = Img::new(20, 28);
    let mut snowy = season == 3;
    let glow = rgb(if lit { 0xffe890 } else { 0xc8d8d8 });
    match kind {
        "vesper_shrine" => {
            im = Img::new(56, 72);
            drum(&mut im, 28, 69, 22, 6, 0xa89c8c);
            drum(&mut im, 28, 62, 15, 8, 0xcabb9c);
            im.rect(24, 57, 9, 5, rgb(0x8a6430));
            im.rect(24, 57, 9, 1, rgb(0xe8c070));
            for y in [59, 60] {
                im.rect(26, y, 5, 1, rgb(if y == 59 { 0xc89848 } else { 0xb08038 }))
            }
            for i in 0..12 {
                let (x, y) = (8 + (hash(i, 1, 4) % 40) as i32, 60 + (hash(i, 2, 4) % 10) as i32);
                im.over(x, y, rgb(0x78a860));
                im.over(x + 1, y, rgb(0x5a8c50))
            }
            moth(&mut im, 28.0, 30.0, 1.0, lit)
        }
        "shipbin" => {
            im = Img::new(36, 30);
            beam(&mut im, 2, 12, 32, 16, 0xb8804c);
            for x in [10, 18, 26] {
                im.rect(x, 13, 1, 14, w[1])
            }
            im.rect(1, 7, 34, 6, ramp(0xc89058)[2]);
            im.rect(1, 7, 34, 1, ramp(0xc89058)[4]);
            im.rect(1, 12, 34, 1, w[0]);
            for x in [4, 29] {
                im.rect(x, 7, 3, 21, rgb(0x6a6878));
                im.rect(x, 7, 3, 1, rgb(0xa8a6b8))
            }
            im.rect(13, 16, 10, 8, rgb(0xf4e4c0));
            im.rect(15, 19, 5, 2, rgb(0xc85838));
            im.poly(&[(19.0, 17.0), (22.0, 20.0), (19.0, 23.0)], rgb(0xc85838))
        }
        "well" => {
            im = Img::new(38, 50);
            for y in 0..15 {
                for x in 0..32 {
                    let r = ramp(0xa09cac);
                    let k = (x + y / 5 % 2 * 4) % 8;
                    let u = ((x - 16) as f32 / 16.0).asin() * 20.0 + 40.0;
                    let k = if k == 7 { k } else { (u as i32 + y / 5 % 2 * 4) % 8 };
                    let p = if y % 5 == 4 || k == 7 {
                        r[1]
                    } else if k < 2 || y % 5 == 0 {
                        r[3]
                    } else {
                        r[2]
                    };
                    im.set(
                        3 + x,
                        34 + y,
                        if x > 24 {
                            tone(p, -0.7)
                        } else if x < 5 {
                            tone(p, -0.2)
                        } else {
                            p
                        },
                    )
                }
            }
            bow(&mut im, 3, 34, 32, 15);
            for i in 0..5 {
                let x = [5, 9, 20, 27, 31][i];
                im.over(x, 44 - (i as i32 % 2) * 4, rgb(0x6a9a50));
                im.over(x + 1, 44 - (i as i32 % 2) * 4, rgb(0x7cb058))
            }
            im.ell(19.0, 34.0, 16.0, 5.0, rgb(0xc8c4d4));
            im.ell(19.0, 34.0, 12.5, 3.6, rgb(0x2a3a5a));
            im.ell(17.0, 34.5, 6.0, 1.4, rgb(0x5890c0));
            beam(&mut im, 5, 12, 3, 23, 0x8a5c3c);
            beam(&mut im, 30, 12, 3, 23, 0x8a5c3c);
            beam(&mut im, 5, 19, 28, 2, 0x9a6c44);
            im.rect(18, 21, 1, 7, rgb(0xd8c8a0));
            beam(&mut im, 15, 27, 7, 6, 0xa87040);
            let r = ramp(0xb84c44);
            im.poly(&[(0.0, 14.0), (8.0, 3.0), (30.0, 3.0), (38.0, 14.0)], r[2]);
            for k in 0..3 {
                im.rect(8 - k * 3, 5 + k * 4, 22 + k * 6, 1, r[1])
            }
            im.rect(8, 3, 22, 1, r[4])
        }
        "flowerbed" => {
            let ww = if var >= 3000 { 48 } else { 32 };
            im = Img::new(ww, 22);
            im.rect(1, 13, ww - 2, 8, rgb(0x7a4c34));
            for x in 0..ww / 5 {
                beam(&mut im, x * 5, 18, 5, 4, 0xb0a8a8)
            }
            blossom(&mut im, 2, 9, ww - 4, 8, season, var);
            snowy = false
        }
        // ---- village clutter ----
        "planter" => {
            im = Img::new(20, 28);
            cyl(&mut im, 3, 16, 14, 11, 0xa06a40);
            for y in [20, 25] {
                hoop(&mut im, 3, y, 14, 1, 0x5a5468);
                im.set(6, y - 1, rgb(0xa8a4b8))
            }
            im.ell(10.0, 16.0, 7.0, 2.2, ramp(0xa06a40)[3]);
            im.ell(10.0, 16.2, 5.8, 1.4, rgb(0x5a3a28));
            blossom(&mut im, 2, 5, 16, 11, season, var)
        }
        "barrels" => {
            im = Img::new(26, 34);
            let b = machine("keg", 0, false);
            im.blit(&b, 7, -2);
            im.blit(&b, -2, 3);
            im.blit(&ground_obj("crate", 0, false, 0).crop(0, 6, 20, 18), 9, 16);
            return im;
        }
        "hedge" => return hedge(var, season),
        "bin" => {
            im = Img::new(16, 24);
            cyl(&mut im, 2, 8, 12, 14, 0x5c7a68);
            for x in [4, 7, 10] {
                im.rect(x, 10, 1, 11, rgb(0x3c5448))
            }
            hoop(&mut im, 2, 12, 12, 1, 0x8aa898);
            im.ell(8.0, 8.0, 7.0, 2.6, rgb(0x7c9a88));
            im.ell(8.0, 8.2, 5.2, 1.5, rgb(0x20282a));
            if var % 2 == 0 {
                im.rect(6, 5, 4, 3, rgb(0xf0e8d4));
                im.rect(8, 4, 3, 2, rgb(0xd0c4a8))
            } else {
                im.rect(5, 6, 3, 2, rgb(0xc88848));
                im.rect(9, 5, 2, 3, rgb(0xe8e0cc))
            }
        }
        "postbox" => {
            im = Img::new(18, 32);
            let r = ramp(0xb4503c);
            im.rect(5, 26, 8, 4, rgb(0x3a3438));
            cyl(&mut im, 3, 10, 12, 17, 0xb4503c);
            im.ell(9.0, 10.0, 7.5, 4.0, r[1]);
            im.ell(9.0, 8.6, 6.4, 3.6, r[3]);
            im.ell(8.0, 7.6, 3.4, 1.6, r[4]);
            im.rect(5, 14, 8, 2, rgb(0x2a1c1c));
            im.rect(5, 16, 8, 1, r[4]);
            im.rect(6, 19, 6, 4, rgb(0xf4e8cc));
            im.rect(7, 20, 4, 1, rgb(0x8a7a68));
            hoop(&mut im, 3, 25, 12, 1, 0xd8a850)
        }
        "topiary" => {
            im = Img::new(20, 34);
            cyl(&mut im, 5, 24, 10, 8, 0xb87850);
            im.ell(10.0, 24.0, 5.0, 1.8, rgb(0x5a3a28));
            im.rect(9, 17, 2, 7, rgb(0x6e5038));
            let c = [0x58a04c, 0x458c42, 0x8a8a40, 0x5a7a70][season];
            let g = ramp(c);
            for (cy, rr) in [(14.0f32, 7.4f32), (5.6, 4.6)] {
                for y in 0..24 {
                    for x in 0..20 {
                        let (dx, dy) = (x as f32 + 0.5 - 10.0, y as f32 + 0.5 - cy);
                        let d = (dx * dx + dy * dy).sqrt() / rr;
                        if d < 1.0 {
                            let l = -dx * 0.5 - dy + (noise(x as f32 / 1.8, y as f32 / 1.8, 5 + var) - 0.5) * 7.0;
                            im.set(
                                x,
                                y,
                                g[if l > 4.0 {
                                    4
                                } else if l > 0.5 {
                                    3
                                } else if l > -4.0 {
                                    2
                                } else {
                                    1
                                }],
                            )
                        }
                    }
                }
            }
        }
        "railing" => {
            im = Img::new(18, 22);
            let r = ramp(0x4a5650);
            for x in [1, 5, 9, 13] {
                im.rect(x, 5, 2, 15, r[2]);
                im.rect(x, 5, 1, 15, r[4]);
                im.set(x, 3, r[4]);
                im.rect(x, 4, 2, 1, r[3])
            }
            for y in [7, 17] {
                im.rect(0, y, 18, 1, r[4]);
                im.rect(0, y + 1, 18, 1, r[1])
            }
            if snowy {
                snow(&mut im, 2)
            }
            return im;
        }
        "fingerpost" => {
            im = Img::new(38, 46);
            beam(&mut im, 18, 4, 3, 40, 0x8a6444);
            im.ell(19.5, 3.5, 2.6, 2.4, rgb(0xd8b050));
            for (y, left, c) in [(8, false, 0xe8dcc0u32), (16, true, 0xdccfae), (24, false, 0xe8dcc0)] {
                let r = ramp(c);
                let (a, b) = if left { (4, 24) } else { (15, 33) };
                im.rect(a, y, b - a, 6, r[2]);
                im.rect(a, y, b - a, 1, r[4]);
                im.rect(a, y + 5, b - a, 1, r[0]);
                for k in 0..3 {
                    let x = if left { a - 1 - k } else { b + k };
                    im.rect(x, y + k, 1, 6 - k * 2, r[2])
                }
                for x in (a + 3..b - 3).step_by(3) {
                    im.rect(x, y + 2, 2, 1, rgb(0x5a4a40));
                    im.rect(x, y + 3, 1, 1, rgb(0x5a4a40))
                }
            }
        }
        "cafe" => {
            im = Img::new(40, 40);
            for x in [2, 28] {
                let r = ramp(0x5c7a68);
                im.rect(x, 20, 9, 2, r[3]);
                im.rect(x, 22, 9, 1, r[0]);
                for q in [x, x + 7] {
                    im.rect(q, 22, 2, 11, r[1])
                }
                let bx = if x < 10 { x } else { x + 7 };
                im.rect(bx, 9, 2, 12, r[3]);
                im.rect(bx, 9, 1, 12, r[4])
            }
            let t = ramp(0xe8dcc0);
            im.rect(19, 19, 2, 15, rgb(0x4a5650));
            im.rect(14, 34, 12, 2, rgb(0x4a5650));
            im.ell(20.0, 19.5, 9.0, 3.6, t[0]);
            im.ell(20.0, 18.0, 9.0, 3.6, t[3]);
            im.rect(15, 14, 4, 4, rgb(0xf8f4ec));
            im.rect(15, 14, 4, 1, rgb(0x7a4a34));
            im.set(19, 15, rgb(0xd8d0c4));
            im.rect(23, 13, 2, 5, rgb(0x6a9a8a));
            im.rect(22, 10, 2, 3, rgb([0xf0a0a8, 0xf0d060, 0xd87040, 0xf4f0ea][season]));
            im.rect(24, 9, 2, 3, rgb([0xf8d8e0, 0xf8f0d0, 0xe0a040, 0xc84840][season]))
        }
        "pump" => {
            im = Img::new(26, 38);
            let r = ramp(0x55706a);
            im.ell(13.0, 33.0, 11.0, 4.4, rgb(0x8a847a));
            im.ell(13.0, 32.0, 10.0, 3.8, rgb(0xb4aca0));
            cyl(&mut im, 9, 10, 7, 22, 0x55706a);
            im.ell(12.5, 9.5, 4.6, 3.0, r[3]);
            im.rect(12, 4, 1, 4, r[4]);
            im.rect(15, 15, 6, 2, r[3]);
            im.rect(20, 15, 2, 5, r[2]);
            im.line(9, 12, 3, 9, r[4]);
            im.line(9, 13, 3, 10, r[1]);
            im.line(3, 9, 2, 20, r[3]);
            im.line(4, 10, 3, 20, r[1]);
            im.rect(18, 26, 7, 7, rgb(0xa8845c));
            im.rect(18, 26, 7, 1, rgb(0xd8b888));
            im.rect(18, 29, 7, 1, rgb(0x6a6470));
            im.rect(24, 27, 1, 6, rgb(0x7a5a3c))
        }
        "bicycle" => {
            im = Img::new(38, 28);
            for cx in [8.0f32, 29.0] {
                for k in 0..60 {
                    let a = k as f32 * 0.105;
                    let (x, y) = (cx + a.cos() * 6.6, 19.0 + a.sin() * 6.6);
                    im.set(x as i32, y as i32, rgb(0x3a3438))
                }
                for k in 0..6 {
                    let a = k as f32 * 1.047;
                    im.line(cx as i32, 19, (cx + a.cos() * 5.0) as i32, (19.0 + a.sin() * 5.0) as i32, rgb(0x9a9ca0))
                }
                im.rect(cx as i32 - 1, 18, 2, 2, rgb(0x5a5460))
            }
            let c = rgb(0x4f8078);
            let d = rgb(0x7cb0a4);
            for (a, b, x, y) in
                [(8, 19, 14, 10), (14, 10, 25, 10), (25, 10, 17, 19), (17, 19, 14, 10), (8, 19, 17, 19), (29, 19, 25, 8)]
            {
                im.line(a, b, x, y, c);
                im.line(a, b - 1, x, y - 1, d)
            }
            im.rect(11, 7, 6, 2, rgb(0x6a4434));
            im.rect(24, 6, 5, 1, rgb(0x3a3438));
            im.rect(28, 7, 7, 6, rgb(0xc89a60));
            im.rect(28, 7, 7, 1, rgb(0xe8c890));
            im.rect(28, 10, 7, 1, rgb(0x9a7040));
            blossom(&mut im, 27, 2, 8, 5, season, var)
        }
        "plaza" => return plaza(season),
        "picket" => {
            im = Img::new(18, 20);
            for x in [1, 5, 9, 13] {
                im.rect(x, 4, 3, 15, rgb(0xf8f0e4));
                im.rect(x + 2, 5, 1, 14, rgb(0xcabfb8));
                im.set(x + 1, 3, rgb(0xf8f0e4))
            }
            for y in [8, 14] {
                im.rect(0, y, 18, 2, rgb(0xe8dcd0));
                im.rect(0, y + 1, 18, 1, rgb(0xb8aca8))
            }
        }
        "cart" => {
            // a handcart at rest: one tall wheel this side, shafts forward on a prop
            im = Img::new(50, 36);
            let r = ramp(0xb07c48);
            let d = ramp(0x7a5234);
            im.line(35, 24, 48, 27, d[2]);
            im.line(35, 23, 48, 26, r[3]);
            im.rect(46, 25, 4, 2, rgb(0x5a3a2c));
            beam(&mut im, 38, 25, 2, 9, 0x7a5234);
            im.rect(6, 8, 30, 6, d[1]);
            im.rect(6, 8, 30, 1, r[3]);
            for i in 0..34 {
                let (x, y) = (6 + (hash(i, 1, 9) % 29) as i32, 10 + (hash(i, 2, 9) % 4) as i32);
                im.line(x, y, x + 2, y - 1, rgb(if i % 3 == 0 { 0xf0d480 } else { 0xd0a850 }))
            }
            let crop = |im: &mut Img, x: f32, y: f32, k: u32| match k {
                0 => {
                    im.ball(x, y, 4.2, 3.4, 0xe08a34);
                    for o in [-2, 0, 2] {
                        im.line(
                            x as i32 + o,
                            y as i32 - 2,
                            x as i32 + o,
                            y as i32 + 2,
                            rgb(if o == 0 { 0xf4ac54 } else { 0xb8642a }),
                        )
                    }
                    im.rect(x as i32, y as i32 - 4, 1, 2, rgb(0x5a7a3a))
                }
                1 => {
                    im.ball(x, y, 3.8, 3.2, 0x7cb458);
                    im.line(x as i32 - 2, y as i32 + 1, x as i32, y as i32 - 2, rgb(0xc8e4a0));
                    im.line(x as i32 + 2, y as i32 + 1, x as i32 + 1, y as i32 - 2, rgb(0x528a3c))
                }
                _ => {
                    im.ball(x, y, 2.6, 2.6, 0xd04a40);
                    im.set(x as i32 - 1, y as i32 - 1, rgb(0xffb0a0));
                    im.set(x as i32, y as i32 - 3, rgb(0x5a7a3a))
                }
            };
            for (i, (x, y)) in
                [(12.0, 7.0), (21.0, 6.0), (30.0, 7.0), (16.0, 9.6), (26.0, 9.6), (9.6, 10.6), (33.0, 10.6), (21.0, 10.8)]
                    .into_iter()
                    .enumerate()
            {
                crop(
                    &mut im,
                    x,
                    y,
                    if i < 3 {
                        (i as u32 + var) % 2
                    } else if i < 5 {
                        (i as u32 + var + 1) % 2
                    } else {
                        2
                    },
                )
            }
            // near side: three boards between corner posts, strapped with iron
            for y in 0..11 {
                let i = y / 4;
                for x in 4 + i..38 - i {
                    im.set(
                        x,
                        13 + y,
                        if y % 4 == 3 {
                            d[1]
                        } else if y % 4 == 0 {
                            r[3]
                        } else if hf(x / 5, y / 4, 3) > 0.7 {
                            r[1]
                        } else {
                            r[2]
                        },
                    )
                }
            }
            for x in [5, 34] {
                im.rect(x, 9, 3, 16, r[2]);
                im.rect(x, 9, 1, 16, r[4]);
                im.rect(x + 2, 9, 1, 16, d[2]);
                im.rect(x, 9, 3, 1, r[4])
            }
            for x in [12, 28] {
                im.rect(x, 13, 2, 11, rgb(0x5a5864));
                im.rect(x, 13, 1, 11, rgb(0x8c8a98));
                for y in [14, 18, 22] {
                    im.set(x, y, rgb(0xc8c6d0))
                }
            }
            // the wheel, open between its spokes
            let (wx, wy) = (20.5f32, 25.0f32);
            for y in 14..36 {
                for x in 9..32 {
                    let (dx, dy) = (x as f32 + 0.5 - wx, y as f32 + 0.5 - wy);
                    let q = (dx * dx + dy * dy).sqrt();
                    if q > 9.6 {
                        continue;
                    }
                    let a = dy.atan2(dx);
                    let spoke = {
                        let k = (a / FRAC_PI_4).round() * FRAC_PI_4;
                        ((a - k).sin() * q).abs() < 0.75
                    };
                    let lit = -(dx + dy) / q.max(1.0);
                    let c = if q > 8.6 {
                        rgb(if lit > 0.4 { 0x8c8a98 } else { 0x4c4a56 })
                    } else if q > 6.6 {
                        if lit > 0.5 {
                            r[4]
                        } else if lit > -0.3 {
                            r[3]
                        } else {
                            r[1]
                        }
                    } else if q < 2.2 {
                        rgb(if lit > 0.0 { 0xb0aebc } else { 0x6a6876 })
                    } else if spoke {
                        if dy < 0.0 {
                            r[4]
                        } else {
                            r[3]
                        }
                    } else if q > 5.8 {
                        d[0]
                    } else {
                        continue;
                    };
                    im.set(x, y, c)
                }
            }
        }
        "birdbath" => {
            im = Img::new(20, 30);
            cyl(&mut im, 8, 12, 4, 13, 0xb8b4c4);
            im.ell(10.0, 26.0, 6.0, 2.6, rgb(0x9894a8));
            im.ell(10.0, 11.0, 8.5, 4.4, rgb(0x8a869c));
            im.ell(10.0, 9.6, 8.5, 3.8, rgb(0xd0ccdc));
            im.ell(10.0, 9.8, 6.6, 2.6, rgb(if snowy { 0xd8ecf8 } else { 0x60b8e8 }));
            im.line(6, 9, 10, 9, rgb(0xd8f4ff));
            if !snowy && var % 2 == 0 {
                im.blit(&crate::critters::ambient("bird", 0), 11, 1)
            }
        }
        "woodpile" => {
            im = Img::new(36, 26);
            for (y, n, o) in [(19, 5, 0), (12, 4, 3), (5, 3, 6)] {
                for x in 0..n {
                    let (cx, cy) = ((4 + o + x * 7) as f32, y as f32);
                    im.ell(cx + 0.5, cy + 0.5, 4.0, 4.0, rgb(0x6a4430));
                    im.ell(cx, cy, 3.3, 3.3, rgb(0xe0b47c));
                    im.ell(cx, cy, 1.8, 1.8, rgb(0xc08c58));
                    im.set(cx as i32, cy as i32, rgb(0x8a5c3c))
                }
            }
            im.rect(33, 6, 2, 19, w[1])
        }
        "log" => {
            im = Img::new(36, 22);
            let r = ramp(0x8a6244);
            for y in 0..11 {
                let k = ((y as f32 - 5.0) / 6.0).powi(2);
                let l = (k * 3.0) as i32;
                for x in 3 + l..32 - l / 2 {
                    let b = hash(x / 5, y / 2, 8 + var) % 5;
                    im.set(
                        x,
                        8 + y,
                        if y < 3 {
                            r[3]
                        } else if y > 8 {
                            r[0]
                        } else if b == 0 {
                            r[1]
                        } else {
                            r[2]
                        },
                    )
                }
            }
            im.ell(31.0, 13.0, 3.6, 5.6, rgb(0xd8ac78));
            im.ell(31.0, 13.0, 2.2, 3.6, rgb(0xb88858));
            im.ell(31.0, 13.0, 0.9, 1.6, rgb(0x7a5438));
            let g = ramp([0x68a848, 0x58983c, 0x9a9440, 0x7a9a80][season]);
            for i in 0..26 {
                let (x, y) = (4 + (hash(i, 1, 12 + var) % 20) as i32, 7 + (hash(i, 2, 12 + var) % 4) as i32);
                im.over(x, y, g[2 + (i % 2) as usize]);
                im.over(x + 1, y, g[3])
            }
            for (x, c) in [(9, 0xe0a060u32), (13, 0xf0c080)] {
                im.rect(x, 12, 5, 2, rgb(c));
                im.rect(x + 1, 14, 3, 1, tone(rgb(c), -1.4))
            }
        }
        "haybale" => {
            im = Img::new(26, 24);
            let r = ramp(0xdcb04c);
            // a round-shouldered block: the top is seen from above, twine sinks into it
            for y in 4..23 {
                for x in 1..25 {
                    let c = (x == 1 || x == 24) as i32 + (x == 1 || x == 24 || y == 4 || y == 22) as i32;
                    if c > 1 {
                        continue;
                    }
                    let top = y < 12;
                    let t = [6, 7, 18, 19].contains(&x);
                    let k = hash(if top { x / 3 } else { x }, if top { y } else { y / 3 }, 6) % 5;
                    let l = if top { 1.2 } else { -0.2 - (y - 12) as f32 * 0.05 } + [-0.8, -0.3, 0.0, 0.3, 0.8][k as usize]
                        - if y == 12 { 1.1 } else { 0.0 }
                        - if x > 21 { 0.6 } else { 0.0 };
                    im.set(
                        x,
                        y,
                        if t {
                            tone(rgb(0xa04c38), if top { 0.7 } else { -0.2 } - (x % 2) as f32 * 0.9)
                        } else if [5, 8, 17, 20].contains(&x) {
                            tone(r[2], l - 0.9)
                        } else {
                            tone(r[2], l)
                        },
                    )
                }
            }
            for i in 0..9 {
                let x = 2 + (hash(i, 7, 2) % 21) as i32;
                let y = [3, 21][i as usize % 2];
                im.line(x, y, x + 2, y - 1 + (i % 3), r[3 + (i % 2) as usize])
            }
        }
        "laundry" => {
            im = Img::new(52, 40);
            for x in [2, 48] {
                beam(&mut im, x, 5, 2, 34, 0x9a6c44)
            }
            im.line(3, 7, 25, 10, rgb(0xe8e0d0));
            im.line(25, 10, 49, 7, rgb(0xe8e0d0));
            for (i, (x, ww, h, c)) in
                [(7, 9, 15, 0x78a8d8u32), (18, 8, 10, 0xf4ecdc), (28, 10, 17, 0xe88878), (40, 6, 9, 0xf0cc68)].iter().enumerate()
            {
                let r = ramp(*c);
                let s = if (frame as usize + i) % 2 == 0 { 1 } else { 0 };
                im.rect(*x, 9, *ww, h - 4, r[2]);
                im.rect(x + s, 9 + h - 4, *ww, 4, r[2]);
                im.rect(*x, 9, 1, h - 3, r[3]);
                im.rect(x + ww - 2, 9, 1, *h, r[1]);
                im.set(x + 1, 8, w[2]);
                im.set(x + ww - 2, 8, w[2])
            }
        }
        "vegbed" => {
            im = Img::new(48, 22);
            beam(&mut im, 0, 10, 48, 11, 0x9a6c44);
            im.rect(2, 8, 44, 10, rgb(0x6a4430));
            im.rect(2, 8, 44, 1, w[3]);
            for i in 0..5 {
                let (x, y) = (3 + i * 9, 1 + i % 2);
                let g = ramp([0x68b848, 0x50a040, 0x88a040, 0x7aa8a0][season]);
                for a in 0..5 {
                    im.thick(
                        x as f32 + 4.0,
                        y as f32 + 13.0,
                        x as f32 + a as f32 * 2.2,
                        y as f32 + 5.0 - (2 - (a - 2i32).abs()) as f32 * 1.5,
                        0.7,
                        g[2 + (a % 2) as usize],
                    )
                }
                if var % 3 == 0 {
                    im.ball(x as f32 + 4.0, y as f32 + 13.0, 2.2, 2.0, 0xe87830)
                } else if var % 3 == 1 {
                    im.ball(x as f32 + 4.0, y as f32 + 10.0, 4.0, 3.4, [0xa8d870, 0x90c860, 0xb07ac0, 0xd0e8e0][season])
                }
            }
        }
        "scarecrow_prop" => return machine("scarecrow", frame, false),
        "campfire" => {
            im = Img::new(24, 26);
            for a in 0..7 {
                let a = a as f32 * 0.9;
                im.ball(12.0 + a.cos() * 8.0, 20.0 + a.sin() * 3.6, 2.4, 2.0, 0x9a98a8)
            }
            im.thick(6.0, 21.0, 17.0, 17.0, 1.4, w[2]);
            im.thick(7.0, 17.0, 18.0, 21.0, 1.4, w[1]);
            if lit {
                let f = o as f32;
                im.blob(&[(12.0, 3.0 + f), (17.0, 12.0), (15.0, 18.0), (9.0, 18.0), (7.0, 11.0 - f)], rgb(0xf08030));
                im.blob(&[(12.0, 8.0 - f), (14.5, 14.0), (13.0, 18.0), (10.5, 18.0), (9.5, 13.0)], rgb(0xffe070))
            }
        }
        "driftwood" => {
            im = Img::new(34, 18);
            let r = ramp(0xb8a894);
            im.thick(3.0, 13.0, 29.0, 10.0, 2.4, r[2]);
            im.thick(5.0, 12.0, 27.0, 9.0, 0.8, r[4]);
            im.thick(19.0, 10.0, 25.0, 3.0, 1.3, r[2]);
            im.thick(10.0, 12.0, 6.0, 5.0, 1.1, r[1]);
            im.line(8, 15, 24, 13, r[0])
        }
        "nets" => {
            im = Img::new(38, 34);
            for (a, b) in [(3, 8), (34, 29)] {
                im.thick(a as f32, 32.0, b as f32, 5.0, 1.0, w[2])
            }
            im.thick(7.0, 6.0, 30.0, 6.0, 1.0, w[3]);
            for y in 0..22 {
                for x in 6..32 {
                    let sag = ((x as f32 - 19.0) / 13.0).powi(2) * -5.0 + 5.0;
                    if (y as f32) < 15.0 + sag && ((x + y) % 5 == 0 || (x - y + 40) % 5 == 0) {
                        im.set(x, 7 + y, rgb(0xd8c8a0))
                    }
                }
            }
            for x in [10, 18, 26] {
                im.ball(x as f32, 24.0, 2.4, 2.4, 0xe85848)
            }
        }
        "fountain" => {
            // two tiers of pale stone; the water falls in four threads and rings the pool
            im = Img::new(60, 66);
            let st = 0xc4bcac;
            let r = ramp(st);
            let ice = season == 3;
            let wa = if ice { ramp(0xb8d4e0) } else { ramp(0x5a9cb8) };
            for y in 0..14 {
                let q = y as f32;
                im.ell(30.0, 38.0 + 14.0 - q, 28.0, 12.0, r[if y == 13 { 4 } else { 2 }]);
            }
            for x in 2..58 {
                for y in 40..65 {
                    if im.on(x, y) && im.get(x, y) == r[2] {
                        let t = (x - 2) as f32 / 56.0;
                        let c = if t < 0.2 {
                            r[3]
                        } else if t > 0.72 {
                            r[1]
                        } else {
                            r[2]
                        };
                        let u = ((t * 2.0 - 1.0).asin() * 9.0 + 20.0) as i32;
                        im.set(x, y, if (u * 7 + y / 7 * 3) % 7 == 0 && (x + y) % 2 == 0 { tone(c, -0.8) } else { c })
                    }
                }
            }
            im.ell(30.0, 39.0, 25.0, 9.6, r[1]);
            im.ell(30.0, 40.0, 24.0, 8.8, wa[2]);
            im.ell(28.0, 41.5, 18.0, 6.0, wa[3]);
            im.ell(27.0, 42.4, 13.0, 4.0, wa[2]);
            if !ice {
                for i in 0..9 {
                    let a = i as f32 * 0.7 + o as f32 * 0.35;
                    im.over((30.0 + a.cos() * 19.0) as i32, (40.5 + a.sin() * 6.6) as i32, wa[4]);
                    im.over((31.0 + a.cos() * 19.0) as i32, (40.5 + a.sin() * 6.6) as i32, wa[4])
                }
            }
            for y in 0..18 {
                let ww = 4 + (y - 9i32).abs() / 4;
                for x in -ww..=ww {
                    im.set(
                        30 + x,
                        24 + y,
                        if x < -ww / 2 {
                            r[4]
                        } else if x > ww / 2 {
                            r[1]
                        } else {
                            r[3]
                        },
                    )
                }
            }
            for q in 0..5 {
                im.ell(30.0, 25.0 - q as f32, 15.0 - (4 - q) as f32 * 1.6, 5.0, r[if q == 4 { 4 } else { 1 + q / 2 }])
            }
            im.ell(30.0, 21.0, 12.4, 3.4, wa[2]);
            im.ell(28.5, 21.4, 8.0, 1.8, wa[3]);
            for y in 0..10 {
                im.rect(28, 11 + y, 5, 1, r[2]);
                im.set(28, 11 + y, r[4]);
                im.set(32, 11 + y, r[1])
            }
            // a small stone moth on top
            for (x, y, ww) in [(23, 5, 5), (22, 6, 7), (23, 7, 6), (24, 8, 5), (25, 9, 4)] {
                im.rect(x, y, ww, 1, r[4]);
                im.rect(61 - x - ww, y, ww, 1, r[2])
            }
            im.rect(29, 4, 3, 8, r[3]);
            im.set(28, 2, r[3]);
            im.set(32, 2, r[3]);
            im.set(29, 3, r[3]);
            im.set(31, 3, r[3]);
            for (x, top, foot) in [(17, 22, 39), (43, 22, 39), (24, 25, 43), (37, 25, 43)] {
                for y in top..foot {
                    let c = if ice {
                        wa[4]
                    } else if (y + o * 2 + x) % 4 < 2 {
                        wa[4]
                    } else {
                        wa[3]
                    };
                    im.set(x, y, c);
                    if ice && y < foot - 6 {
                        im.set(x + 1, y, wa[3])
                    }
                }
                if !ice {
                    im.rect(x - 1, foot, 3, 1, wa[4])
                }
            }
        }
        "ship" => {
            // a trading ketch moored side-on, sails furled
            im = Img::new(150, 134);
            let hl = ramp(0x5a7078);
            let wd = ramp(0xa87850);
            let trim = ramp(0xe8dcc0);
            let (deck, keel) = (96, 130);
            for y in deck..keel {
                let t = (y - deck) as f32 / (keel - deck) as f32;
                let a = 8.0 + t * t * 14.0;
                let b = 142.0 - t * 22.0 - t * t * 8.0;
                for x in a as i32..=b as i32 {
                    let sheer = (((x as f32 - 70.0) / 70.0).powi(2) * 9.0) as i32;
                    let yy = y - (sheer as f32 * (1.0 - t)) as i32;
                    let band = y - deck;
                    let c = if band < 3 {
                        trim[3]
                    } else if band < 6 {
                        trim[1]
                    } else if y > keel - 7 {
                        ramp(0x9a4a3c)[if x < 50 { 2 } else { 1 }]
                    } else if band % 6 == 0 {
                        hl[1]
                    } else if x < 40 {
                        hl[3]
                    } else if x > 112 {
                        hl[1]
                    } else {
                        hl[2]
                    };
                    im.set(x, yy, c);
                    im.set(x, yy + 1, c)
                }
            }
            for x in 14..134 {
                let sheer = (((x as f32 - 70.0) / 70.0).powi(2) * 9.0) as i32;
                for y in 0..5 {
                    im.set(
                        x,
                        deck - 1 - sheer - y,
                        if y == 4 {
                            trim[3]
                        } else if x % 7 == 0 {
                            trim[2]
                        } else {
                            0
                        },
                    )
                }
            }
            im.rect(88, 78, 34, 18, wd[2]);
            im.rect(88, 78, 34, 3, wd[4]);
            im.rect(88, 81, 34, 1, wd[0]);
            for x in [94, 106] {
                im.rect(x, 84, 8, 7, rgb(0x3a3038));
                im.rect(x + 1, 85, 6, 5, if lit { rgb(0xffe08a) } else { rgb(0x9cc0c8) })
            }
            for (x, top, len) in [(52, 8, 44), (108, 30, 28)] {
                im.thick(x as f32, deck as f32 - 2.0, x as f32, top as f32, 1.6, wd[1]);
                im.rect(x - 1, top, 1, deck - top - 2, wd[3]);
                let by = 74 - (x / 60) * 6;
                for q in 0..len {
                    let h = 4 + ((q * 7 / len + q / 5) % 3);
                    im.rect(x + 3 + q, by - h + q / 12, 1, h + 2, if q % 6 == 0 { trim[1] } else { trim[3] });
                    im.set(x + 3 + q, by - h + q / 12, trim[4]);
                    im.set(x + 3 + q, by + 2 + q / 12, wd[1])
                }
                im.line(x, top + 3, x - 40, deck - 10, rgb(0x6a5a4c));
                im.line(x, top + 3, (x + 44).min(140), deck - 12, rgb(0x6a5a4c));
                im.poly(
                    &[
                        (x as f32 + 1.0, top as f32),
                        (x as f32 + 13.0 + o as f32 * 2.0, top as f32 + 3.0 - o as f32),
                        (x as f32 + 1.0, top as f32 + 6.0),
                    ],
                    rgb(if x == 52 { 0xc85040 } else { 0xe0b048 }),
                )
            }
            im.thick(12.0, 86.0, 1.0, 74.0, 1.4, wd[2]);
            im.line(1, 74, 52, 14, rgb(0x6a5a4c));
            for (x, y) in [(24, 84), (33, 86), (70, 88)] {
                im.rect(x, y, 9, 8, wd[2]);
                im.rect(x, y, 9, 1, wd[4]);
                im.rect(x + 4, y, 1, 8, wd[0])
            }
            for x in [34, 58, 82, 106] {
                im.ell(x as f32, 108.0, 3.0, 3.0, trim[2]);
                im.ell(x as f32, 108.0, 1.8, 1.8, rgb(if lit { 0xffe08a } else { 0x2c3a44 }))
            }
            for x in 20..124 {
                if (x + o * 3) % 11 < 6 {
                    im.set(x, 131, rgb(0xd8ecf0))
                }
            }
        }
        "crane" => {
            im = Img::new(56, 78);
            for x in [24, 32] {
                im.thick(x as f32 - 3.0, 76.0, 28.0, 58.0, 2.0, w[2])
            }
            im.rect(20, 73, 17, 4, rgb(0x8a8680));
            im.rect(20, 73, 17, 1, rgb(0xb8b4ac));
            im.thick(28.0, 74.0, 28.0, 20.0, 2.4, w[2]);
            im.rect(26, 20, 1, 54, w[4]);
            im.thick(28.0, 34.0, 50.0, 8.0, 1.8, w[3]);
            im.thick(28.0, 56.0, 40.0, 21.0, 1.2, w[1]);
            im.ell(50.0, 8.0, 3.0, 3.0, rgb(0x5a5a66));
            im.ell(50.0, 8.0, 1.2, 1.2, rgb(0xa8a8b0));
            im.rect(51, 10, 1, 26, rgb(0xd8c8a0));
            im.rect(49, 36, 5, 3, rgb(0x5a5a66));
            im.set(53, 39, rgb(0x5a5a66));
            im.set(52, 41, rgb(0x5a5a66));
            im.rect(50, 40, 2, 1, rgb(0x5a5a66));
            im.ell(24.0, 60.0, 5.0, 5.0, rgb(0x6a4a34));
            im.ell(24.0, 60.0, 3.6, 3.6, rgb(0xd0ac74));
            im.line(24, 56, 48, 8, rgb(0xd8c8a0));
        }
        "bollard" => {
            im = Img::new(16, 20);
            cyl(&mut im, 4, 6, 8, 13, 0x4a4c58);
            im.ell(8.0, 6.0, 5.5, 2.8, rgb(0x5e606c));
            im.ell(7.0, 5.4, 3.4, 1.4, rgb(0x8a8c98));
            hoop(&mut im, 3, 11, 10, 2, 0xd0ac74);
            hoop(&mut im, 3, 14, 10, 1, 0xb08c58);
        }
        "lobsterpots" => {
            im = Img::new(36, 34);
            for (x, y) in [(1, 18), (18, 19), (9, 6)] {
                for j in 0..13 {
                    for i in 0..17 {
                        let dome = ((i as f32 - 8.0) / 8.5).powi(2) * 6.0;
                        if (j as f32) < dome {
                            continue;
                        }
                        let edge = (j as f32) < dome + 1.5 || j == 12 || i == 0 || i == 16;
                        im.set(
                            x + i,
                            y + j,
                            if edge {
                                w[3]
                            } else if i % 8 == 0 {
                                w[2]
                            } else if (i + j) % 3 == 0 || (i - j + 30) % 3 == 0 {
                                rgb(0xc8b890)
                            } else {
                                rgb(0x4a3c38)
                            },
                        )
                    }
                }
            }
            im.ball(30.0, 15.0, 3.0, 3.4, 0xc85040);
            im.rect(27, 15, 6, 1, rgb(0xf4ecdc));
        }
        "anchor" => {
            im = Img::new(22, 30);
            let r = ramp(0x5a6078);
            im.thick(11.0, 5.0, 11.0, 24.0, 1.4, r[2]);
            im.ell(11.0, 4.5, 3.0, 3.0, r[2]);
            im.ell(11.0, 4.5, 1.2, 1.2, 0);
            im.rect(5, 9, 12, 2, r[3]);
            for s in [-1.0, 1.0] {
                im.thick(11.0, 25.0, 11.0 + s * 7.0, 21.0, 1.4, r[2]);
                im.thick(11.0 + s * 7.0, 21.0, 11.0 + s * 8.0, 17.0, 1.2, r[1])
            }
        }
        "rocks" => {
            im = Img::new(26, 22);
            let a = rock(0, 0, var % 8);
            im.blit(&a.crop(0, 0, a.w, a.h), -4 + (var % 3) as i32, 22 - a.h);
            if season < 3 {
                let g = ramp([0x68a848, 0x58983c, 0xa09440, 0][season]);
                for i in 0..16 {
                    let (x, y) = (4 + (hash(i, 1, 9 + var) % 18) as i32, 7 + (hash(i, 2, 9 + var) % 8) as i32);
                    if im.on(x, y) && !im.on(x, y - 3) {
                        im.set(x, y, g[3]);
                        im.over(x + 1, y, g[2]);
                        im.over(x, y + 1, g[1])
                    }
                }
            }
        }
        "hydrangea" => {
            im = Img::new(26, 26);
            let c = [0x4f9c48, 0x3f8840, 0x9a8a40, 0x6a8a78][season];
            foliage(
                &mut im,
                &[(7.0, 18.0, 6.5), (19.0, 18.0, 6.5), (13.0, 12.0, 8.5), (13.0, 19.0, 6.5)],
                c,
                var,
                (13.0, 14.0, 12.0, 11.0),
            );
            if season < 3 {
                let c = [0x88a8f0u32, 0xe890c0, 0xb890e8, 0xf4f0f8][var as usize % 4];
                let r = ramp(if season == 2 { 0xb89080 } else { c });
                for (x, y) in [(7, 9), (15, 5), (20, 13), (11, 15), (4, 17), (17, 20)] {
                    im.ell(x as f32, y as f32, 3.6, 3.0, r[1]);
                    im.ell(x as f32 - 0.4, y as f32 - 0.6, 3.0, 2.4, r[2]);
                    for k in 0..5 {
                        let (a, b) = ((hash(k, x, 4) % 5) as i32 - 2, (hash(k, y, 5) % 4) as i32 - 2);
                        im.over(x + a, y + b, r[3 + (k % 2) as usize])
                    }
                }
            } else {
                for i in 0..7 {
                    im.ball((4 + hash(i, 1, 3) % 18) as f32, (6 + hash(i, 2, 3) % 14) as f32, 1.5, 1.5, 0xd83848)
                }
            }
        }
        "wildflowers" => {
            im = Img::new(18, 20);
            blossom(&mut im, 1, 5, 16, 11, season, var);
            if snowy {
                return grass(var as u8 % 4, 3);
            }
        }
        "tallgrass" | "beachgrass" => {
            im = Img::new(18, 22);
            let g = ramp(if kind == "beachgrass" { 0xb8b860 } else { [0x70b848, 0x54a040, 0xc09840, 0xa8a898][season] });
            for i in 0..13 {
                let x = 2 + i + (hash(i, 1, var) % 2) as i32;
                let ht = 8 + (hash(i, 2, var) % 10) as i32 - ((i - 6).abs() / 2);
                let l = (i - 6) / 2 + (hash(i, 3, var) % 3) as i32 - 1;
                im.line(x, 21, x + l / 2, 21 - ht / 2, g[1]);
                im.line(x + l / 2, 21 - ht / 2, x + l, 21 - ht, g[2 + (hash(i, 4, var) % 2) as usize]);
                if hash(i, 5, var) % 4 == 0 {
                    im.rect(x + l, 20 - ht, 1, 3, g[4])
                }
            }
            if snowy {
                snow(&mut im, 3)
            }
            return im;
        }
        "fern" => {
            im = Img::new(24, 18);
            let g = ramp([0x4f9a50, 0x3f8a48, 0x9a8840, 0x8a9a90][season]);
            for a in 0..7 {
                let an = 3.35 + a as f32 * 0.43;
                for s in 0..11 {
                    let t = s as f32 / 10.0;
                    let (x, y) = (12.0 + an.cos() * t * 11.0, 16.0 + an.sin() * t * 12.0 + t * t * 7.0);
                    let c = g[2 + ((a + s) % 2) as usize];
                    im.set(x as i32, y as i32, c);
                    if s > 1 && s % 2 == 0 {
                        im.set(x as i32, y as i32 - 1, g[3]);
                        im.set(x as i32, y as i32 + 1, g[1])
                    }
                }
            }
            return im;
        }
        "shrooms" => {
            im = Img::new(18, 18);
            for (x, y, s, c) in [(5.0, 9.0, 3.4, 0xd85040u32), (12.0, 7.0, 4.2, 0xd85040), (9.0, 13.0, 2.4, 0xe88858)] {
                let c = if var % 2 == 0 { c } else { 0xb88858 };
                im.rect(x as i32 - 1, y as i32, 3, 6, rgb(0xf4ead8));
                im.set(x as i32 + 1, y as i32 + 3, rgb(0xc8b8a0));
                im.ell_with(x, y, s, s, |_, dy, _, _| {
                    if dy > 0.25 {
                        0
                    } else if dy < -0.5 {
                        tone(rgb(c), 0.9)
                    } else {
                        rgb(c)
                    }
                });
                im.set(x as i32 - 1, y as i32 - 2, rgb(0xfff4e8));
                im.set(x as i32 + 1, y as i32 - 1, rgb(0xfff4e8))
            }
        }
        "flowers" => {
            im = Img::new(16, 18);
            blossom(&mut im, 1, 6, 14, 9, season, var);
            snowy = false
        }
        "sign" => {
            beam(&mut im, 9, 12, 3, 15, 0x8a5c3c);
            beam(&mut im, 1, 5, 18, 10, 0xc89058);
            im.rect(4, 8, 10, 1, w[0]);
            im.rect(4, 11, 7, 1, w[0]);
            im.poly(&[(15.0, 7.0), (18.0, 9.5), (15.0, 12.0)], w[0])
        }
        "lantern_tower" => {
            // the tallest thing in the village: a garden and three slate steps, a tapering shaft, a gallery, the lamp room
            im = Img::new(100, 244);
            let cx = 50.0f32;
            let g = ramp([0x5a9a48, 0x4c8c40, 0x9a8a40, 0xc8d4dc][season]);
            im.ell(cx, 230.0, 49.0, 12.6, g[1]);
            im.ell(cx, 228.8, 48.2, 11.8, g[2]);
            for i in 0..130 {
                let a = i as f32 / 130.0 * TAU;
                let k = 0.93 + hf(i, 4, 8) * 0.05;
                let (x, y) = (cx + a.cos() * 48.0 * k, 229.0 + a.sin() * 11.6 * k);
                let c = [
                    [0xf07898u32, 0xffe070, 0xffffff],
                    [0xf05048, 0xffb030, 0xffffff],
                    [0xf09030, 0xffd860, 0xc84878],
                    [0xffffff, 0xe8f0f8, 0xd83848],
                ][season][i as usize / 3 % 3];
                if i % 3 == 0 {
                    im.rect(x as i32, y as i32, 2, 2, rgb(c));
                    im.set(x as i32 + 1, y as i32 + 1, tone(rgb(c), -1.0));
                    im.set(x as i32, y as i32 + 2, g[0])
                } else {
                    im.set(x as i32, y as i32, g[if i % 3 == 1 { 3 } else { 0 }])
                }
            }
            let r = ramp(0x6e7078);
            for (rx, ry, y) in [(41.0f32, 9.6f32, 227.0f32), (36.0, 8.2, 221.0), (31.0, 7.0, 215.0)] {
                for k in 0..5 {
                    im.ell_with(cx, y + 4.0 - k as f32, rx, ry, |u, _, x, _| {
                        if (x + y as i32) % 11 == 0 {
                            r[0]
                        } else if u > 0.55 {
                            r[0]
                        } else if u < -0.6 {
                            r[2]
                        } else {
                            r[1]
                        }
                    })
                }
                im.ell(cx, y - 1.0, rx, ry, r[4]);
                im.ell(cx, y - 0.5, rx - 1.0, ry - 0.7, r[3]);
            }
            // courses of pale sandstone curve round the shaft, with a carved band every so often
            for y in 0..150 {
                let t = y as f32 / 144.0;
                let hw = 17.0 + t * 8.0 + if t > 0.92 { (t - 0.92) * 30.0 } else { 0.0 };
                for x in (cx - hw) as i32..(cx + hw) as i32 {
                    let d = ((x as f32 + 0.5 - cx) / hw).clamp(-0.99, 0.99);
                    let sag = (1.0 - d * d).sqrt() * 5.4;
                    if y as f32 > 143.0 + sag {
                        continue;
                    }
                    let v = (y as f32 - sag + 8.0) as i32;
                    let row = v / 7;
                    let u = (d.asin() * 22.0 + 60.0) as i32 + if row % 2 == 0 { 0 } else { 6 };
                    let band = matches!(row, 6 | 13);
                    let r = ramp(if band { 0xb8785c } else { 0xdccba8 });
                    let mut p = r[if d < -0.78 {
                        2
                    } else if d < -0.1 {
                        3
                    } else if d < 0.42 {
                        2
                    } else {
                        1
                    }];
                    if d > 0.8 {
                        p = tone(p, -0.5)
                    }
                    if !band {
                        if hf(u / 12, row, 5) > 0.72 {
                            p = tone(p, -0.35)
                        } else if hf(u / 12, row, 6) > 0.8 {
                            p = mix(p, rgb(0xd8a878), 0.35)
                        }
                    }
                    if v % 7 == 6 || !band && u % 12 == 11 {
                        p = mix(p, rgb(0x8a7460), 0.42)
                    } else if v % 7 == 0 {
                        p = tone(p, 0.3)
                    } else if band && (u + v) % 6 < 2 {
                        p = tone(p, 0.9)
                    }
                    im.set(x, 70 + y, p)
                }
            }
            let glass = |im: &mut Img, x: i32, y: i32, w: i32, h: i32| {
                im.ell(x as f32 + w as f32 / 2.0, y as f32, w as f32 / 2.0 + 2.0, 4.6, rgb(0x9a846c));
                im.rect(x - 2, y, w + 4, h + 1, rgb(0x9a846c));
                let q = if lit { [0xffd870u32, 0xfff0b0] } else { [0x4c6478, 0x7c98a8] };
                im.ell(x as f32 + w as f32 / 2.0, y as f32 + 0.5, w as f32 / 2.0, 3.2, rgb(q[0]));
                im.rect(x, y, w, h, rgb(q[0]));
                im.rect(x, y, 2, h - 2, rgb(q[1]));
                im.rect(x + w / 2, y - 3, 1, h + 3, rgb(0x5a4a48));
                im.rect(x, y + h / 2, w, 1, rgb(0x5a4a48));
                im.rect(x - 3, y + h, w + 6, 2, rgb(0xf0e4c8));
                im.rect(x - 3, y + h + 2, w + 6, 1, rgb(0x8a7460))
            };
            for y in [94, 128, 162] {
                glass(&mut im, 46, y, 8, 13)
            }
            // an arched door under a small hood, with a lantern either side
            im.ell(cx, 194.0, 11.0, 9.5, rgb(0x9a846c));
            im.rect(39, 194, 22, 28, rgb(0x9a846c));
            im.ell(cx, 194.5, 8.6, 7.6, rgb(0x6a4434));
            im.rect(41, 194, 17, 28, rgb(0x7a5240));
            for x in [41, 45, 49, 53, 57] {
                im.rect(x, if x == 49 { 187 } else { 190 }, 1, 32, rgb(0x54362c))
            }
            for y in [198, 212] {
                im.rect(41, y, 17, 2, rgb(0x4a4850))
            }
            im.rect(54, 205, 2, 3, rgb(0xf0c040));
            im.rect(39, 221, 22, 2, rgb(0xa8a4a0));
            for x in [33, 64] {
                im.rect(x, 196, 4, 6, rgb(0x4a4048));
                im.rect(x + 1, 197, 2, 4, rgb(if lit { 0xffe08c } else { 0xb8c4c8 }))
            }
            // the gallery on its corbels
            for x in 0..9 {
                im.rect(29 + x * 5, 67, 3, 6 - (x - 4).abs() / 2, rgb(0x8a7460));
                im.rect(29 + x * 5, 67, 1, 5 - (x - 4).abs() / 2, rgb(0xd8c49c))
            }
            im.ell(cx, 64.0, 28.0, 5.4, ramp(0xb89468)[1]);
            im.ell(cx, 61.5, 28.0, 5.2, ramp(0xb89468)[3]);
            im.ell(cx, 61.0, 26.0, 4.2, ramp(0xb89468)[2]);
            // the lamp room
            let f = var == 1;
            let q = if f { [0xfff8c8u32, 0xffd860, 0xf0a840] } else { [0x9cb0b8, 0x5c7480, 0x445864] };
            im.rect(33, 28, 34, 34, rgb(q[1]));
            im.rect(33, 28, 5, 34, rgb(q[2]));
            im.rect(62, 28, 5, 34, rgb(q[2]));
            im.ell(cx, 46.0, 12.0, 14.0, rgb(q[0]));
            if f {
                im.ell(cx, 46.0, 6.0 + o as f32, 9.0, rgb(0xffffff));
                for (x, y) in [(38, 36), (61, 38), (39, 55), (60, 54)] {
                    im.rect(x, y + o, 1, 2, rgb(0xffffff))
                }
            } else {
                im.ell(cx, 46.0, 4.0, 6.0, rgb(0x5a5864));
                im.line(36, 34, 40, 30, rgb(0xd0dce0));
                im.line(36, 37, 42, 31, rgb(0xd0dce0))
            }
            im.rect(47, 55, 6, 7, rgb(0x6a5040));
            for x in [32, 41, 49, 58, 66] {
                im.rect(x, 27, 2, 36, rgb(0x4a3a42));
                im.rect(x, 27, 1, 36, rgb(0x7a6664))
            }
            for y in [27, 44, 61] {
                im.rect(32, y, 36, 1, rgb(0x4a3a42))
            }
            for x in 0..19 {
                let u = (x as f32 - 9.0) / 9.0;
                let d = ((1.0 - u * u).max(0.0).sqrt() * 4.4) as i32;
                im.rect(23 + x * 3, 52 + d, 1, 11, rgb(if x % 6 == 0 { 0x8a7470 } else { 0x5a4a50 }))
            }
            for x in 22..79 {
                let u = (x as f32 - 50.0) / 28.0;
                let d = ((1.0 - u * u).max(0.0).sqrt() * 4.4) as i32;
                im.set(x, 51 + d, rgb(0xb89c88));
                im.set(x, 52 + d, rgb(0x6a5654))
            }
            // a copper dome gone green, ribbed, with a gold ball
            for y in 0..22 {
                let t = y as f32 / 21.0;
                let hw = 3.0 + (1.0 - (1.0 - t).powf(1.8)) * 20.0 + if t > 0.85 { 3.0 } else { 0.0 };
                for x in (cx - hw) as i32..=(cx + hw) as i32 {
                    let d = (x as f32 - cx) / hw;
                    let l = 1.2
                        - (d + 0.35).abs() * 2.2
                        - t * 0.3
                        - if ((d.clamp(-1.0, 1.0).asin() * 5.0) as i32 as f32 - d.clamp(-1.0, 1.0).asin() * 5.0).abs() < 0.14 {
                            0.9
                        } else {
                            0.0
                        };
                    im.set(x, 8 + y, tone(rgb(0x5a9088), l))
                }
            }
            im.rect(25, 29, 51, 2, rgb(0x35585a));
            im.ball(cx, 6.0, 3.6, 3.6, 0xf0c848);
            im.rect(49, 0, 2, 4, rgb(0xf0c848));
            for i in 0..190 {
                let u = hf(i, 1, 14);
                let (x, y) = (24 + (u * 22.0) as i32, 214 - (hf(i, 2, 14) * (1.0 - u) * 92.0) as i32);
                let c = [0x6aa858, 0x4a9048, 0xc07838, 0x8a9a90][season];
                if im.on(x, y) {
                    im.over(x, y, tone(rgb(c), -0.5));
                    im.over(x + 1, y, rgb(c));
                    im.over(x, y - 1, tone(rgb(c), 0.8))
                }
            }
        }
        "board" => {
            im = Img::new(36, 38);
            for x in [3, 30] {
                beam(&mut im, x, 8, 3, 29, 0x7a5238)
            }
            beam(&mut im, 2, 10, 32, 19, 0xb8804c);
            im.rect(4, 12, 28, 15, rgb(0xd8b078));
            for (x, y, c) in [
                (6, 13, 0xfff8e8),
                (14, 15, 0xffe8a0),
                (22, 13, 0xf8f4f0),
                (8, 21, 0xe0f0f8),
                (17, 22, 0xfff8e8),
                (25, 21, 0xf8d8d0),
            ] {
                im.rect(x, y, 6, 5, rgb(c));
                im.rect(x + 1, y + 2, 4, 1, rgb(0x9a8a88));
                im.set(x + 3, y, rgb(0xe04848))
            }
            let r = ramp(0x4a7a88);
            im.poly(&[(0.0, 10.0), (5.0, 3.0), (31.0, 3.0), (36.0, 10.0)], r[2]);
            im.rect(5, 3, 26, 1, r[4]);
            im.rect(0, 9, 36, 1, r[0])
        }
        "board_chest" => return machine("chest", 0, false),
        "memorial" => {
            im = Img::new(40, 42);
            let s = ramp(0xb4aea4);
            let d = ramp(0x968f88);
            drum(&mut im, 20, 39, 17, 5, 0x9a948c);
            drum(&mut im, 20, 33, 13, 4, 0xaaa49a);
            // the slab has a thickness: a lit face, a darker side, a rounded head
            for y in 0..27 {
                let e = ((1.0 - ((y as f32 - 9.0).min(0.0) / 9.0).powi(2)).sqrt() * 9.5) as i32;
                im.rect(19 + e, 3 + y, 3, 1, d[1]);
                im.rect(19 - e, 4 + y, e * 2 + 1, 1, s[2]);
                im.rect(19 - e, 4 + y, 2, 1, s[4]);
                im.set(19 + e, 4 + y, s[1])
            }
            for i in 0..14 {
                im.over(11 + (hash(i, 1, 5) % 16) as i32, 6 + (hash(i, 2, 5) % 24) as i32, s[1 + (i % 2) as usize * 2])
            }
            im.ell(19.0, 13.0, 4.8, 4.8, s[1]);
            im.ell(19.0, 13.0, 4.0, 4.0, d[0]);
            im.ell(19.0, 13.4, 2.0, 2.6, glow);
            im.rect(18, 9, 3, 1, rgb(0xe0b858));
            im.rect(17, 16, 5, 1, rgb(0xe0b858));
            for k in 0..4 {
                let l = [12, 9, 11, 6][k as usize];
                im.rect(19 - l / 2, 20 + k * 2, l, 1, d[0])
            }
            for (x, y) in [(10, 29), (12, 30), (27, 29), (11, 27)] {
                im.rect(x, y, 3, 2, rgb(0x6a9450));
                im.set(x, y, rgb(0x94b868))
            }
            for (x, y, c) in [
                (8, 33, 0xe08898u32),
                (11, 35, 0xf4f0e4),
                (14, 34, 0xf0cc60),
                (26, 35, 0xe08898),
                (29, 34, 0xf4f0e4),
                (32, 32, 0xf0cc60),
            ] {
                im.line(x + 1, y + 1, x + 1, y + 4, rgb(0x4c8040));
                im.rect(x, y, 3, 2, rgb(c));
                im.set(x + 1, y - 1, rgb(c));
                im.set(x + 1, y + 1, rgb(0xd89838))
            }
        }
        "bench" => {
            let ww = if style.is_empty() && var == 0 { 18 } else { 34 };
            im = Img::new(ww, 23);
            let s = ramp(0xc89058);
            for x in [2, ww - 5] {
                beam(&mut im, x, 1, 3, 13, IRON);
                beam(&mut im, x, 17, 3, 5, IRON)
            }
            for y in [1, 5] {
                beam(&mut im, 1, y, ww - 2, 3, 0xb8804c)
            }
            im.rect(2, 8, ww - 4, 2, rgb(0x4a3034));
            // slatted seat, seen from above
            for k in 0..3 {
                im.rect(0, 10 + k * 3, ww, 2, s[3]);
                im.rect(0, 10 + k * 3, ww, 1, s[4]);
                im.rect(0, 12 + k * 3, ww, 1, s[0])
            }
            im.rect(0, 18, ww, 1, s[1]);
            for x in [0, ww - 3] {
                im.rect(x, 7, 3, 11, rgb(0x4a4858));
                im.rect(x, 7, 3, 1, rgb(0x9a98b0));
                im.rect(x, 8, 1, 9, rgb(0x7a7890))
            }
        }
        "swing" => {
            im = Img::new(56, 44);
            let r = ramp(0xb85c50);
            let c = ramp(0xa8a4b0);
            for (x, a) in [(8, 1), (48, 1)] {
                for s in [-1i32, 1] {
                    let q = if s < 0 { 3 } else { a };
                    im.thick(x as f32, 5.0, (x + s * 6) as f32, 41.0, 1.0, r[2]);
                    im.line(x - (s < 0) as i32, 5, x + s * 6 - 1, 41, r[q as usize])
                }
                im.rect(x - 3, 25, 7, 2, r[1]);
                im.rect(x - 3, 25, 7, 1, r[3])
            }
            for (x, k) in [(15, o), (33, 1 - o)] {
                for y in 6..33 {
                    let d = k * (y - 6) / 24;
                    for q in [0, 9] {
                        im.set(x + q - d, y, c[if y % 3 == 0 { 1 } else { 3 }])
                    }
                }
                im.rect(x - 2 - k, 31, 14, 2, ramp(0xc89458)[4]);
                im.rect(x - 2 - k, 33, 14, 3, ramp(0xc89458)[1]);
                im.rect(x - 1 - k, 33, 12, 1, ramp(0xc89458)[2])
            }
            im.rect(4, 2, 48, 4, r[2]);
            im.rect(4, 2, 48, 1, r[4]);
            im.rect(4, 5, 48, 1, r[0]);
            for x in [15, 24, 33, 42] {
                im.rect(x - 1, 4, 3, 3, c[2]);
                im.set(x - 1, 4, c[4])
            }
        }
        "slide" => {
            im = Img::new(46, 46);
            let p = ramp(0x5c86a4);
            let y = ramp(0xd8a448);
            // ladder on the left, the chute comes down and out towards you between raised sides
            for x in [4, 13] {
                im.thick(x as f32 + 1.0, 4.0, x as f32 - 1.0, 43.0, 1.0, p[2]);
                im.line(x, 4, x - 2, 43, p[4])
            }
            for k in 0..6 {
                im.rect(4 - k / 3, 13 + k * 5, 9, 2, p[3]);
                im.rect(4 - k / 3, 14 + k * 5, 9, 1, p[0])
            }
            im.rect(4, 8, 15, 3, y[3]);
            im.rect(4, 10, 15, 2, y[0]);
            im.line(5, 2, 18, 2, p[3]);
            im.line(5, 3, 18, 3, p[1]);
            im.rect(17, 2, 2, 8, p[2]);
            im.thick(30.0, 26.0, 30.0, 43.0, 1.0, p[1]);
            for k in 0..29 {
                let t = k as f32 / 28.0;
                let yy = 9.0 + if t < 0.85 { t * 30.0 } else { 25.5 + (t - 0.85) * 10.0 };
                let yy = yy as i32;
                let x = 16 + k;
                im.rect(x, yy, 1, 2, y[4]);
                im.rect(x, yy + 2, 1, 5, tone(y[2], 0.6 - t * 0.8));
                im.rect(x, yy + 3, 1, 1, y[3]);
                im.rect(x, yy + 7, 1, 2, y[3]);
                im.rect(x, yy + 9, 1, 3, y[1]);
                im.rect(x, yy + 11, 1, 1, y[0])
            }
        }
        "stall" => {
            im = Img::new(58, 62);
            let c = [0xc84c44u32, 0x4a9468, 0x5480b4, 0x8c5c9c][var as usize % 4];
            let cream = 0xf4ead4u32;
            // the back wall in the shade of the awning, with a shelf and things hung to dry
            im.rect(5, 16, 48, 24, rgb(0x4a3228));
            for x in 0..8 {
                im.rect(5 + x * 6, 16, 1, 24, rgb(0x3a2620))
            }
            im.rect(5, 16, 48, 6, rgb(0x2e1e1c));
            im.rect(5, 22, 48, 2, rgb(0x3a2620));
            beam(&mut im, 6, 31, 46, 2, 0x7a5436);
            for i in 0..7 {
                let x = 9 + i * 6;
                let q = [0xb87850u32, 0x7a98a8, 0xc8a860, 0x8a6a9a][(i as u32 + var) as usize % 4];
                if i % 3 == 1 {
                    im.ball(x as f32 + 1.0, 28.5, 2.4, 2.6, q);
                    im.rect(x, 25, 2, 1, rgb(0xd8c8a8))
                } else {
                    im.rect(x - 1, 27, 4, 4, ramp(q)[1]);
                    im.rect(x - 1, 27, 1, 4, ramp(q)[3]);
                    im.rect(x, 25, 2, 2, ramp(q)[2])
                }
            }
            for (x, l) in [(14, 4), (29, 3), (43, 5)] {
                im.rect(x, 20, 1, l, rgb(0x8a7050));
                im.ball(
                    x as f32 + 0.5,
                    21.0 + l as f32,
                    1.8,
                    2.2,
                    [0xe8dcc8u32, 0xb84438, 0x8aa850][(x as u32 / 14 + var) as usize % 3],
                )
            }
            // the counter: a top you look down on, with tilted crates of goods, and a front below it
            for y in 0..12 {
                let e = 1 + (11 - y) / 4;
                for x in e..58 - e {
                    im.set(
                        x,
                        35 + y,
                        rgb(if y % 4 == 3 {
                            0xa87848
                        } else if y < 3 {
                            0x9a6c42
                        } else if x < e + 2 {
                            0xe8bc84
                        } else {
                            0xcc9860
                        }),
                    )
                }
            }
            for k in 0..3 {
                let x0 = 5 + k * 17;
                let d = ramp(0x8a5c3a);
                im.rect(x0, 33, 15, 11, d[1]);
                im.rect(x0 + 1, 34, 13, 7, rgb(0x3c2820));
                for i in 0..8 {
                    let (x, y) = (x0 as f32 + 2.8 + (i % 4) as f32 * 3.2, 35.4 + (i / 4) as f32 * 3.6);
                    let q = [
                        [0xd84c40u32, 0xf09c38, 0xf0d050],
                        [0x6cae50, 0xe8e0cc, 0xe08038],
                        [0x8ab4c8, 0xe89a80, 0xb8c4d0],
                        [0x9a64b8, 0x58b4a8, 0xe8a0b8],
                    ][var as usize % 4][k as usize];
                    im.ball(x, y, 2.3, 2.2, q);
                    im.set(x as i32 - 1, y as i32 - 1, tone(rgb(q), 2.2));
                    if var % 4 < 2 {
                        im.set(x as i32, y as i32 - 2, rgb(0x4c7a38))
                    } else {
                        im.set(x as i32 + 1, y as i32, tone(rgb(q), -1.4))
                    }
                }
                im.rect(x0, 41, 15, 4, d[2]);
                im.rect(x0, 41, 15, 1, d[4]);
                im.rect(x0, 44, 15, 1, d[0]);
                im.rect(x0 + 5, 42, 5, 2, rgb(0xf4ead4));
                im.rect(x0 + 6, 42, 3, 1, rgb(0x6a5a50));
            }
            let f = ramp(0xa07048);
            im.rect(2, 47, 54, 13, f[1]);
            for x in 0..6 {
                im.rect(3 + x * 9, 50, 8, 9, f[2]);
                im.rect(3 + x * 9, 50, 1, 9, f[3]);
                im.rect(10 + x * 9, 50, 1, 9, f[1])
            }
            im.rect(2, 47, 54, 3, f[0]);
            im.rect(2, 58, 54, 2, f[0]);
            im.rect(1, 45, 56, 2, rgb(0xdca870));
            im.rect(1, 46, 56, 1, rgb(0x9a6c42));
            // a cloth over the front, in the stall's colour
            for y in 0..8 {
                for x in 20..38 {
                    let q = (x - 20) / 3 % 2 == 0;
                    if y > 5 && (x - 20) % 6 >= 7 - y + 3 {
                        continue;
                    }
                    im.set(
                        x,
                        47 + y,
                        tone(
                            rgb(if q { c } else { cream }),
                            if y == 0 {
                                0.4
                            } else if x % 6 == 1 {
                                -0.8
                            } else {
                                -0.25
                            },
                        ),
                    )
                }
            }
            for (x, l) in [(3, 0), (52, 1)] {
                im.rect(x, 17, 3, 29, w[3 - l]);
                im.rect(x, 17, 1, 29, w[4]);
                im.rect(x + 2, 17, 1, 29, w[1]);
                im.rect(x, 21, 3, 3, w[1])
            }
            // the awning slopes towards you: narrow and bright at the back, wide in front, then a hanging valance
            for y in 0..15 {
                let e = (14 - y) as f32 * 0.42;
                let n = 58.0 - e * 2.0;
                for x in e.ceil() as i32..(58.0 - e) as i32 {
                    let i = ((x as f32 + 0.5 - e) / n * 9.0) as i32;
                    let edge = ((x as f32 + 0.5 - e) / n * 9.0).fract();
                    im.set(
                        x,
                        2 + y,
                        tone(
                            rgb(if i % 2 == 0 { c } else { cream }),
                            1.1 - y as f32 * 0.09 - if edge > 0.86 { 0.5 } else { 0.0 } + if y == 0 { 0.8 } else { 0.0 },
                        ),
                    )
                }
            }
            for x in 0..58 {
                let i = ((x as f32 + 0.5) / 58.0 * 9.0) as i32;
                let u = ((x as f32 + 0.5) / 58.0 * 9.0).fract() * 2.0 - 1.0;
                let h = 3 + ((1.0 - u * u).sqrt() * 3.4) as i32;
                for y in 0..h {
                    im.set(
                        x,
                        17 + y,
                        tone(
                            rgb(if i % 2 == 0 { c } else { cream }),
                            if y == 0 {
                                -1.6
                            } else if y == h - 1 {
                                -1.3
                            } else {
                                -0.55
                            },
                        ),
                    )
                }
            }
            let q = im;
            im = Img::new(60, 63);
            im.blit(&q, 1, 1);
        }
        "lamppost" => {
            im = Img::new(18, 48);
            let r = ramp(IRON);
            im.rect(8, 16, 3, 28, r[2]);
            im.rect(8, 16, 1, 28, r[4]);
            {
                let f = ramp(0xd0c4ac);
                im.ell(9.5, 44.6, 5.4, 2.4, f[1]);
                im.ell(9.5, 43.4, 5.4, 2.2, f[3])
            }
            im.rect(8, 38, 3, 6, r[2]);
            im.rect(8, 38, 1, 6, r[4]);
            im.rect(7, 25, 5, 2, rgb(0xd0a048));
            im.rect(7, 25, 3, 1, rgb(0xf0cc78));
            im.rect(5, 6, 9, 10, if lit { rgb(0xffe890) } else { rgb(0xb0c8d0) });
            im.rect(7, 8, 4, 6, if lit { rgb(0xffffff) } else { rgb(0xd8e8ec) });
            im.rect(5, 6, 1, 10, r[1]);
            im.rect(13, 6, 1, 10, r[1]);
            im.rect(4, 15, 11, 2, r[2]);
            im.poly(&[(3.0, 6.0), (9.5, 0.0), (16.0, 6.0)], r[2]);
            im.rect(3, 5, 13, 1, r[3])
        }
        "rail" | "railv" => {
            im = fence(if kind == "rail" { 3 } else { 0 }, 0xc8a078);
            if kind == "railv" {
                im = Img::new(18, 24);
                beam(&mut im, 7, 2, 4, 21, 0xc8a078);
                im.outline()
            }
        }
        "oaktree" | "birchtree" | "mapletree" | "bigtree" | "pinetree" | "ancienttree" => unreachable!("drawn as trees"),
        "bush" => {
            im = Img::new(26, 24);
            let c = [0x58a848, 0x3f8f40, 0xc07838, 0x6a8a78][season];
            foliage(
                &mut im,
                &[(7.0, 16.0, 6.5), (19.0, 16.0, 6.5), (13.0, 11.0, 8.0), (13.0, 17.0, 6.0)],
                c,
                var,
                (13.0, 13.0, 12.0, 10.0),
            );
            if season != 3 && var % 3 == 0 {
                for i in 0..5 {
                    let (x, y) = (5 + (hash(i, var as i32, 2) % 16) as i32, 7 + (hash(i, var as i32, 3) % 12) as i32);
                    im.rect(x, y, 2, 2, rgb([0xf8b0d0, 0x5a70e0, 0xd83840, 0][season]))
                }
            }
        }
        "flame_shrine" => {
            im = Img::new(52, 56);
            beam(&mut im, 2, 44, 48, 10, 0x7a8a84);
            beam(&mut im, 7, 36, 38, 9, 0x8a9a94);
            beam(&mut im, 14, 26, 24, 11, 0x9aaaa4);
            im.ell(26.0, 25.0, 13.0, 4.0, rgb(0x5a6a68));
            for i in 0..4 {
                let c = [0xf08838u32, 0x58c878, 0xf0d048, 0x80c8f8][i as usize];
                im.rect(11 + i * 8, 39, 4, 4, rgb(0x3a4448));
                if var >> i & 1 == 1 {
                    im.rect(12 + i * 8, 40, 2, 2, rgb(c))
                }
            }
            if var & 15 != 0 {
                let f = o as f32;
                im.blob(
                    &[(26.0 + f, 4.0), (32.0, 14.0), (31.0, 22.0), (26.0, 25.0), (21.0, 22.0), (20.0, 14.0 - f)],
                    rgb(0x58c8a8),
                );
                im.blob(&[(26.0, 11.0), (29.0, 17.0), (26.0, 23.0), (23.0, 17.0)], rgb(0xe8fff0))
            }
            for i in 0..20 {
                let (x, y) = (3 + (hash(i, 1, 6) % 46) as i32, 28 + (hash(i, 2, 6) % 24) as i32);
                im.over(x, y, rgb(0x68a060));
                im.over(x, y + 1, rgb(0x4a8050))
            }
        }
        "standing_stone" => {
            im = Img::new(20, 36);
            let r = ramp(0x8a9494);
            im.blob(&[(3.0, 34.0), (4.0, 12.0), (8.0, 3.0), (14.0, 5.0), (17.0, 16.0), (17.0, 34.0)], r[2]);
            for y in 0..36 {
                for x in 0..20 {
                    if im.on(x, y) {
                        let l = if x < 7 {
                            3
                        } else if x > 13 {
                            1
                        } else {
                            2
                        };
                        im.set(x, y, r[(l + (hash(x / 2, y / 3, var) % 3) as i32 - 1).clamp(0, 4) as usize])
                    }
                }
            }
            im.line(10, 12, 10, 22, glow);
            im.line(10, 14, 7, 11, glow);
            im.line(10, 17, 13, 14, glow);
            for x in 3..17 {
                if hash(x, 1, var) % 2 == 0 {
                    im.over(x, 31 + (x % 3), rgb(0x68a060))
                }
            }
        }
        "old_stump" => return ground_obj("bigstump", 0, false, 0),
        "mushring" => {
            im = Img::new(24, 20);
            for i in 0..7 {
                let a = i as f32 * 0.9;
                let (x, y) = (12.0 + a.cos() * 9.0, 12.0 + a.sin() * 5.0);
                im.rect(x as i32, y as i32, 2, 4, rgb(0xf4ead8));
                im.ell(x + 1.0, y, 2.8, 2.0, rgb([0xd84848, 0xe8a060, 0xb070c0][(var as usize + i) % 3]));
                im.set(x as i32, y as i32 - 1, rgb(0xfff8f0))
            }
        }
        "lilypad" => {
            im = Img::new(16, 14);
            let g = ramp(0x58a858);
            im.ell(8.0, 8.0, 6.5, 4.2, g[1]);
            im.ell(7.5, 7.4, 6.2, 3.8, g[2]);
            im.poly(&[(8.0, 7.0), (15.0, 5.0), (15.0, 9.0)], 0);
            im.line(3, 7, 7, 7, g[3]);
            if var % 2 == 0 && season != 3 {
                im.ball(6.0, 5.0, 2.6, 2.2, 0xf8b0d0);
                im.set(6, 4, rgb(0xffe880))
            }
            return im;
        }
        "palm" => {
            im = Img::new(68, 72);
            let r = ramp(0xb08858);
            for y in 0..46 {
                let t = y as f32 / 46.0;
                let x = 28.0 + (1.0 - t) * (1.0 - t) * 8.0;
                let hw = 2.0 + t * 1.6;
                for k in (x - hw) as i32..=(x + hw) as i32 {
                    im.set(
                        k,
                        24 + y,
                        if y % 5 == 4 {
                            r[0]
                        } else if (k as f32) < x - 0.5 {
                            r[3]
                        } else {
                            r[1 + (y % 5 < 2) as usize]
                        },
                    )
                }
            }
            let g = ramp([0x58b058, 0x4aa850, 0x78a848, 0x5a9a80][season]);
            for (i, a) in [3.5f32, 2.7, 4.3, 5.1, 5.9, 0.4].iter().enumerate() {
                for s in 0..24 {
                    let t = s as f32 / 24.0;
                    let x = 36.0 + a.cos() * t * 24.0;
                    let y = 22.0 + a.sin() * t * 15.0 + t * t * 14.0 + (o as f32) * t;
                    let ww = (PI * t).sin() * 3.6 + 0.8;
                    im.rect(x as i32, (y - ww * 0.4) as i32, 2, (ww * 1.5) as i32 + 1, g[if (s + i) % 3 == 0 { 1 } else { 2 }]);
                    im.set(x as i32, (y - ww * 0.4) as i32, g[4])
                }
            }
            for (x, y) in [(33.0, 25.0), (37.5, 26.0), (35.0, 28.0)] {
                im.ball(x, y, 2.6, 2.6, 0x8a5a38)
            }
        }
        "palmbush" => {
            im = Img::new(28, 24);
            let g = ramp([0x58b058, 0x4aa850, 0x78a848, 0x5a9a80][season]);
            for (k, a) in [3.35f32, 6.07, 3.75, 5.67, 4.2, 5.22, 4.71].iter().enumerate() {
                for q in 0..26 {
                    let t = q as f32 / 26.0;
                    let (x, y) = (14.0 + a.cos() * t * 13.0, 20.0 + a.sin() * t * 19.0 + t * t * (4.0 + a.cos().abs() * 7.0));
                    let h = ((t * PI).sin() * 3.0) as i32 + 1;
                    for d in -h..=h {
                        let c = if d == 0 {
                            g[4]
                        } else if d < 0 {
                            g[3]
                        } else {
                            g[1]
                        };
                        if (q + d.abs()) % 3 != 0 || d == 0 {
                            im.set(x as i32, y as i32 + d, if k < 2 { tone(c, -0.8) } else { c })
                        }
                    }
                }
            }
            im.ell(14.0, 21.0, 4.0, 2.0, g[0]);
            return im;
        }
        "searock" => {
            im = rock(9, 1, 0);
            for x in 2..34 {
                im.over(x, 30, rgb(0xe8f8ff));
                if x % 3 != o {
                    im.over(x, 29, rgb(0xc8ecf8))
                }
            }
            return im;
        }
        "boat" | "rowboat" => {
            // Hull seen from above the near side: gunwale ellipse, planked inside with thwarts, then the flank.
            let big = kind == "boat";
            let (ww, hh) = if big { (68, 72) } else { (38, 26) };
            im = Img::new(ww, hh);
            let r = ramp(if big { 0xc85c44 } else { 0xb07a48 });
            let n = ramp(0xc89c68);
            let (len, dep, side) = if big { (66.0f32, 9.0f32, 10.0f32) } else { (36.0, 6.5, 6.5) };
            let cy = hh as f32 - side - dep - 1.0;
            let cx = ww as f32 / 2.0;
            for x in 0..ww {
                let u = (x as f32 + 0.5 - cx) / (len / 2.0);
                if u.abs() >= 1.0 {
                    continue;
                }
                // blunt stern on the left, pointed bow on the right
                let half = dep * if u < 0.0 { (1.0 - u.powi(4)).sqrt() * 0.92 } else { (1.0 - u.powf(2.2)).max(0.0) };
                let rise = u.max(0.0).powi(3) * 5.0;
                let keel = (1.0 - u.abs().powi(3)) * side;
                let (t, b) = (cy - half - rise, cy + half - rise);
                for y in t as i32..=(b + keel) as i32 {
                    let yf = y as f32;
                    let c = if yf <= b {
                        let v = (yf - t) / (b - t).max(1.0);
                        if v < 0.16 || v > 0.86 || u.abs() > 0.94 {
                            rgb(0xf4e4c4)
                        } else if v < 0.42 {
                            n[if (y - t as i32) % 2 == 0 { 1 } else { 0 }]
                        } else {
                            n[if (x + 40) % 7 == 0 { 1 } else { 2 }]
                        }
                    } else {
                        let k = (yf - b) / keel.max(1.0);
                        if k < 0.14 {
                            r[0]
                        } else if ((yf - b) as i32) % 4 == 3 {
                            r[1]
                        } else if k > 0.8 {
                            r[1]
                        } else if u < -0.5 {
                            r[3]
                        } else {
                            r[2]
                        }
                    };
                    im.set(x, y, c)
                }
            }
            for u in if big { vec![-0.55f32, 0.45] } else { vec![-0.35, 0.3] } {
                let x = (cx + u * len / 2.0) as i32;
                let h = (dep * 1.5) as i32;
                im.rect(x - 2, cy as i32 - h / 2 - 1, 4, h, n[3]);
                im.rect(x - 2, cy as i32 - h / 2 - 1, 1, h, n[4]);
                im.rect(x + 2, cy as i32 - h / 2, 1, h, n[0])
            }
            if big {
                beam(&mut im, 31, 3, 3, cy as i32 - 1, 0x9a6c44);
                im.line(32, 4, 64, cy as i32 - 6, rgb(0xb8a890));
                im.line(32, 4, 3, cy as i32 - 6, rgb(0xb8a890));
                for y in 0..38 {
                    let t = y as f32 / 38.0;
                    let e = 4.0 + t * 20.0 + (t * PI).sin() * 3.0;
                    for x in 0..e as i32 {
                        let k = x as f32 / e;
                        im.set(35 + x, 8 + y, tone(rgb(if y / 8 % 2 == 0 { 0xf8f0dc } else { 0xe88a58 }), 0.9 - k * 1.6))
                    }
                }
                for y in 0..34 {
                    let e = (y as f32 * 0.52) as i32;
                    for x in 0..e {
                        im.set(29 - x, 12 + y, tone(rgb(0xf4e8d0), -0.2 + x as f32 / e as f32))
                    }
                }
                im.poly(&[(32.0, 3.0), (32.0, 0.0), (42.0, 1.5)], rgb(0xf0c040));
                im.ell(52.0, cy + dep + 2.0, 3.4, 3.4, rgb(0xf8f0e4));
                im.ell(52.0, cy + dep + 2.0, 1.4, 1.4, r[1]);
            } else {
                im.thick(9.0, cy - 4.0, 30.0, cy + 3.0, 0.8, rgb(0xe8c898));
                im.ell(30.0, cy + 3.0, 2.6, 1.6, rgb(0xd8b078))
            }
        }
        "crates" => {
            im = Img::new(36, 38);
            let c = ground_obj("crate", 0, false, 0);
            im.blit(&c, 0, 13);
            im.blit(&c, 16, 14);
            im.blit(&c, 7, 0);
            return im;
        }
        "umbrella" => {
            // Seen from above and in front, like everything else: a round towel lying flat, the
            // canopy's crown facing us, its near rim hanging down.
            im = Img::new(48, 54);
            let c = [0xe85848u32, 0x4a90c8][var as usize % 2];
            for y in 0..13 {
                for x in 0..30 {
                    let sk = x + 15 + (12 - y) / 3;
                    let s = (x / 4) % 2 == 0;
                    im.set(
                        sk,
                        40 + y,
                        if y == 0 || y == 12 {
                            rgb(0xfff8e8)
                        } else {
                            tone(
                                rgb(if s { [0x58b0a8, 0xf0b858][var as usize % 2] } else { 0xf8ecd0 }),
                                if y > 10 { -0.8 } else { 0.0 },
                            )
                        },
                    )
                }
            }
            im.ell(38.0, 44.0, 3.2, 2.2, rgb(0xf8f0e0));
            im.rect(35, 44, 7, 2, rgb(0xd8c8b0));
            im.rect(20, 28, 2, 18, rgb(0xe8dcc8));
            im.rect(21, 28, 1, 18, rgb(0xa89880));
            im.ell(21.0, 46.0, 4.0, 1.6, rgb(0xd8b878));
            let (cx, cy, rx, ry) = (21.0f32, 20.0f32, 20.5f32, 14.0f32);
            let (tx, ty) = (cx - 0.5, cy - 9.0); // where the ribs meet, tipped away from us
            for y in 0..40 {
                for x in 0..44 {
                    let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                    let d = dx * dx + dy * dy;
                    if d <= 1.0 {
                        let a = ((y as f32 - ty) * 1.5).atan2(x as f32 - tx);
                        let g = (a / TAU + 1.0) * 8.0;
                        let f = g.fract();
                        let mut l = 0.7 - dx * 0.9 - dy * 0.7 - (f - 0.5) * 0.5;
                        if f < 0.09 {
                            l -= 0.8
                        }
                        im.set(x, y, tone(rgb(if g as i32 % 2 == 0 { c } else { 0xfff4e4 }), l));
                    }
                }
            }
            // valance along the near edge
            for x in 1..42 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                if dx.abs() > 0.99 {
                    continue;
                }
                let y0 = cy + ry * (1.0 - dx * dx).sqrt();
                let a = ((y0 - ty) * 1.5).atan2(x as f32 - tx);
                let g = (a / TAU + 1.0) * 8.0;
                let hang = 2 + ((g.fract() * PI).sin() * 2.4) as i32;
                for k in 0..hang {
                    im.set(x, y0 as i32 + k, tone(rgb(if g as i32 % 2 == 0 { c } else { 0xfff4e4 }), -0.9 - dx * 0.5))
                }
            }
            im.ell(tx, ty, 2.0, 1.6, rgb(0xf8d878));
            im.set(tx as i32, ty as i32 - 2, rgb(0xfff4c8));
        }
        "mine_gate" => {
            im = Img::new(56, 60);
            let r = ramp(0x7a7484);
            im.blob(&[(1.0, 59.0), (2.0, 22.0), (14.0, 4.0), (40.0, 3.0), (54.0, 22.0), (55.0, 59.0)], r[2]);
            for y in 0..60 {
                for x in 0..56 {
                    if im.on(x, y) {
                        let l = 2.4 - (x as f32 - 28.0) / 28.0 - (y as f32 - 20.0) / 40.0 + (hf(x / 4, y / 4, 6) - 0.5) * 2.0;
                        im.set(x, y, r[l.clamp(0.0, 4.0) as usize])
                    }
                }
            }
            im.ell(28.0, 34.0, 15.0, 17.0, rgb(0x140e20));
            im.rect(13, 34, 30, 26, rgb(0x140e20));
            beam(&mut im, 10, 24, 5, 36, 0x8a5c3c);
            beam(&mut im, 41, 24, 5, 36, 0x8a5c3c);
            beam(&mut im, 7, 19, 42, 6, 0x9a6c44);
            if var == 0 {
                for k in 0..6 {
                    im.rect(16 + k * 5, 26, 2, 33, rgb(0x8a6050));
                    im.rect(16 + k * 5, 26, 1, 33, rgb(0xb88068))
                }
                for y in [32, 46] {
                    im.rect(15, y, 26, 2, rgb(0x8a6050))
                }
                im.rect(26, 40, 5, 6, rgb(0xc8a850))
            } else {
                for k in 0..5 {
                    im.rect(20 - k, 40 + k * 4, 16 + k * 2, 2, tone(rgb(0x5a5060), -2.0 + k as f32 * 0.5))
                }
                im.rect(26, 26, 5, 7, rgb(0xffe890));
                im.rect(26, 25, 5, 1, rgb(0x3a3040));
                im.rect(26, 33, 5, 1, rgb(0x3a3040))
            }
        }
        "telescope" => {
            // a brass refractor: each pixel is placed along and across the tube
            im = Img::new(38, 46);
            let (px, py) = (17.0f32, 20.0f32);
            let leg = ramp(0x8a5a38);
            im.thick(17.0, 23.0, 17.0, 40.0, 0.9, leg[1]);
            for (x, c) in [(6.0, 3), (28.0, 1)] {
                im.thick(17.0, 23.0, x, 43.0, 1.2, leg[2]);
                im.line(16, 24, x as i32 - 1, 42, leg[c]);
                im.ell(x, 43.4, 1.6, 1.0, rgb(0x4c4a56))
            }
            im.ell(17.0, 41.0, 1.5, 1.0, rgb(0x4c4a56));
            im.line(11, 34, 23, 34, rgb(0xb88c40));
            im.line(11, 35, 23, 35, rgb(0x7a5a2c));
            im.rect(14, 21, 7, 4, rgb(0x5c5a68));
            im.rect(14, 21, 7, 1, rgb(0xa8a6b4));
            im.ball(17.5, 20.0, 3.0, 2.6, 0x7a7888);
            let (ca, sa) = (0.80f32, -0.60f32);
            let (b, k, n) = (ramp(0xd0a048), ramp(0x6a4434), ramp(0x4c5468));
            for y in 0..46 {
                for x in 0..38 {
                    let (dx, dy) = (x as f32 + 0.5 - px, y as f32 + 0.5 - py);
                    let (u, v) = (dx * ca + dy * sa, dy * ca - dx * sa);
                    // length along the tube: eyepiece, draw tube, leather barrel, brass bands, dew shield
                    let (h, r) = if u < -17.0 {
                        continue;
                    } else if u < -14.5 {
                        (2.6, &n)
                    } else if u < -9.0 {
                        (1.7, &b)
                    } else if u < -7.0 {
                        (3.6, &b)
                    } else if u < 7.0 {
                        (3.2, &k)
                    } else if u < 9.0 {
                        (4.4, &b)
                    } else if u < 17.0 {
                        (4.1, &b)
                    } else if u < 18.5 {
                        (4.9, &b)
                    } else {
                        continue;
                    };
                    if v.abs() > h {
                        continue;
                    }
                    let t = v / h;
                    im.set(
                        x,
                        y,
                        r[if t < -0.7 {
                            3
                        } else if t < -0.2 {
                            4
                        } else if t < 0.35 {
                            2
                        } else {
                            1
                        }],
                    );
                }
            }
            // the big lens, turned to the sky
            let (lx, ly) = (px + 18.6 * ca, py + 18.6 * sa);
            for y in 0..46 {
                for x in 0..38 {
                    let (dx, dy) = (x as f32 + 0.5 - lx, y as f32 + 0.5 - ly);
                    let (u, v) = (dx * ca + dy * sa, dy * ca - dx * sa);
                    let q = (u / 2.0).powi(2) + (v / 4.6).powi(2);
                    if q < 1.0 {
                        im.set(
                            x,
                            y,
                            if q > 0.62 {
                                b[3]
                            } else if v < -0.6 {
                                rgb(0xc8ecf8)
                            } else {
                                rgb(0x5a98c0)
                            },
                        )
                    }
                }
            }
            im.line(12, 16, 19, 11, b[2]);
            im.line(12, 15, 19, 10, b[4]);
            im.set(20, 10, rgb(0xa8dcf0)); // finder
        }
        "minecart" => {
            im = Img::new(36, 28);
            im.rect(0, 25, 36, 1, rgb(0xa8a6b8));
            for x in 0..6 {
                im.rect(x * 6 + 1, 26, 4, 2, w[1])
            }
            im.poly(&[(3.0, 8.0), (33.0, 8.0), (29.0, 22.0), (7.0, 22.0)], ramp(0x7a7888)[2]);
            im.rect(2, 7, 32, 2, ramp(0x7a7888)[4]);
            im.poly(&[(27.0, 8.0), (33.0, 8.0), (29.0, 22.0), (25.0, 22.0)], ramp(0x7a7888)[1]);
            for x in [11.0, 25.0] {
                im.ball(x, 22.5, 3.2, 3.2, 0x4a4858)
            }
            for (x, y, c) in [(9.0, 6.0, 0x9a98a8), (16.0, 4.0, 0xe07838), (23.0, 5.5, 0x9a98a8), (28.0, 6.5, 0xffd040)] {
                im.ball(x, y, 3.6, 3.2, c)
            }
        }
        "boulder" => {
            let mut b = rock(9, 0, 0);
            if var % 2 == 0 {
                b = b.flip()
            }
            if snowy {
                snow(&mut b, 5)
            }
            return b;
        }
        "mineexit" => {
            im = Img::new(18, 34);
            im.rect(3, 0, 12, 33, rgb(0x1c1620));
            im.rect(5, 0, 8, 12, rgb(0x3a3444));
            im.rect(7, 0, 4, 6, rgb(0x6c6a78));
            for y in 0..8 {
                im.rect(4, y * 4 + 3, 10, 1, rgb(0x100c14));
                im.rect(4, y * 4 + 1, 10, 1, w[4]);
                im.rect(4, y * 4 + 2, 10, 1, w[2])
            }
            for (x, a) in [(2, 3), (13, 2)] {
                im.rect(x, 0, 3, 34, w[a]);
                im.rect(x, 0, 1, 34, w[a + 1]);
                im.rect(x + 2, 0, 1, 34, w[1]);
                for y in 0..8 {
                    im.set(x + 1, y * 4 + 1, rgb(0xb0aebc))
                }
            }
        }
        "cavelight" => {
            im = Img::new(24, 26);
            let c = [0xe8a850u32, 0x68c8dc, 0x98cc70, 0xe87840, 0xe8cc88][var as usize % 5];
            let st = [0x8c8690u32, 0x74909c, 0x8a806c, 0x74545a, 0x8a847c][var as usize % 5];
            for (x, y, h, w, l) in [
                (8.0f32, 21.0f32, 13.0f32, 4.0f32, -2.0f32),
                (17.0, 21.0, 10.0, 3.6, 2.4),
                (12.5, 23.0, 19.0, 5.4, 0.4),
                (5.0, 23.0, 6.0, 2.8, -2.0),
                (19.5, 23.0, 6.0, 2.8, 2.0),
            ] {
                spike(&mut im, x, y, h, w, l, c)
            }
            stone(&mut im, 6.0, 22.5, 4.4, 2.8, 3, st, 1.0);
            stone(&mut im, 18.0, 22.5, 4.6, 2.8, 8, st, 1.0);
            stone(&mut im, 12.0, 23.4, 3.4, 2.2, 5, st, 1.0)
        }
        // ---- interiors ----
        "window" => {
            im = Img::new(16, 26);
            beam(&mut im, 1, 3, 14, 17, if style == "witch" { 0x6a4a7a } else { 0xd8b888 });
            let (a, b) = if lit {
                (0x2a3060u32, 0x4a5090)
            } else {
                ([0x98d8f8, 0x88d0ff, 0xf0c890, 0xc8dcf0][season], [0xd8f4ff, 0xc8f0ff, 0xffe8c0, 0xf0f8ff][season])
            };
            for j in 0..13 {
                for i in 0..10 {
                    im.set(3 + i, 5 + j, if (i + j) % 11 < 3 { rgb(b) } else { rgb(a) })
                }
            }
            if lit {
                im.set(5, 7, rgb(0xffffff));
                im.set(10, 9, rgb(0xffffff))
            }
            im.rect(7, 5, 2, 13, rgb(0xb89060));
            im.rect(3, 11, 10, 1, rgb(0xb89060));
            let c = ramp(match style {
                "inn" => 0xb84c44,
                "manor" => 0x4a5a98,
                "witch" => 0x7a4a98,
                "shop" => 0x4a9a68,
                "clinic" => 0x88c0cc,
                _ => 0xe0a058,
            });
            for x in [0, 12] {
                im.rect(x, 3, 4, 17, c[2]);
                im.rect(x + 1, 3, 1, 17, c[3]);
                im.rect(x + 3, 3, 1, 17, c[1])
            }
            im.rect(0, 2, 16, 2, w[1]);
            return im;
        }
        "painting" => {
            im = Img::new(16, 24);
            beam(&mut im, 1, 5, 14, 13, 0xd8a840);
            match var % 4 {
                0 => {
                    im.rect(3, 7, 10, 9, rgb(0x88c8f0));
                    im.rect(3, 12, 10, 4, rgb(0x68b050));
                    im.ball(10.0, 9.0, 1.6, 1.6, 0xffe880)
                }
                1 => {
                    im.rect(3, 7, 10, 9, rgb(0x3a3060));
                    im.ell(8.0, 11.0, 3.0, 3.0, rgb(0xfff0b0));
                    im.rect(6, 10, 5, 3, rgb(0xb0a0e0))
                }
                2 => {
                    im.rect(3, 7, 10, 9, rgb(0xf0d8b0));
                    im.ball(8.0, 12.0, 3.0, 3.4, 0xc05848)
                }
                _ => {
                    im.rect(3, 7, 10, 9, rgb(0x4888b8));
                    im.poly(&[(5.0, 14.0), (8.0, 8.0), (11.0, 14.0)], rgb(0xf8f0e0))
                }
            }
            return im;
        }
        "hearth" | "forge" => {
            im = Img::new(26, 38);
            let c = if kind == "forge" { 0x6a6474 } else { 0xa86a58 };
            for y in 0..36 {
                for x in 0..24 {
                    let r = ramp(c);
                    let k = (x + y / 4 % 2 * 3) % 7;
                    im.set(
                        1 + x,
                        1 + y,
                        if y % 4 == 3 || k == 6 { r[1] } else { r[2 + (hash((x + y / 4 % 2 * 3) / 7, y / 4, 4) % 2) as usize] },
                    )
                }
            }
            im.rect(5, 18, 16, 18, rgb(0x1e1420));
            im.ell_with(13.0, 18.0, 8.0, 5.0, |_, dy, _, _| if dy < 0.0 { rgb(0x1e1420) } else { 0 });
            beam(&mut im, 0, 9, 26, 3, 0x9a6c44);
            let f = o as f32;
            im.blob(&[(13.0 - f, 17.0), (18.0, 26.0), (18.0, 33.0), (13.0, 35.0), (8.0, 33.0), (8.0, 25.0 + f)], rgb(0xf06828));
            im.blob(&[(13.0 + f, 23.0), (16.0, 29.0), (13.0, 34.0), (10.0, 29.0)], rgb(0xffd860));
            im.rect(7, 33, 12, 3, w[0]);
            im.rect(8, 33, 4, 2, w[2]);
            im.rect(14, 33, 4, 2, w[2]);
            if kind == "hearth" {
                for (x, c) in [(3, 0xf0c848), (20, 0x70b0c8)] {
                    im.rect(x, 4, 3, 5, rgb(c))
                }
                im.ball(12.0, 6.0, 2.4, 2.8, 0xf07898)
            }
        }
        "wallshelf" | "shelf" | "bookcase" => {
            let wall = kind == "wallshelf";
            im = Img::new(18, if wall { 26 } else { 34 });
            let hh = im.h;
            if !wall {
                beam(&mut im, 1, 1, 16, hh - 2, 0x8a5c3c);
                im.rect(3, 3, 12, hh - 6, rgb(0x4a2c28))
            }
            let rows = if wall { 2 } else { 3 };
            for k in 0..rows {
                let y = 10 + k * 9;
                for i in 0..6 {
                    let v = hash(i, k + var as i32, 5);
                    let (x, h) = (3 + i * 2, 4 + (v % 3) as i32);
                    let c = [0xc84848u32, 0x4a78b8, 0x58a058, 0xe0b048, 0x8a58a8, 0xe8dcc8][(v / 7 % 6) as usize];
                    if kind == "bookcase" {
                        im.rect(x, y - h, 2, h, rgb(c));
                        im.rect(x, y - h, 1, h, tone(rgb(c), 1.2))
                    } else if i % 2 == 0 {
                        im.rect(x, y - h, 3, h, rgb(c));
                        im.rect(x, y - h, 3, 1, rgb(0xf4e8d0));
                        im.set(x, y - h + 2, tone(rgb(c), 2.0))
                    }
                }
                beam(&mut im, if wall { 1 } else { 2 }, y, if wall { 16 } else { 14 }, 2, 0xb8804c)
            }
        }
        "barrel" => return machine("keg", 0, false),
        "altar" => {
            im = Img::new(48, 52);
            drum(&mut im, 24, 50, 21, 4, 0x8c8680);
            let s = ramp(0xb0a89c);
            im.rect(9, 33, 30, 14, s[1]);
            for x in [9, 34] {
                im.rect(x, 33, 5, 14, s[2]);
                im.rect(x, 33, 1, 14, s[4]);
                im.rect(x + 4, 33, 1, 14, s[0])
            }
            im.rect(20, 36, 8, 8, s[0]);
            im.ell(24.0, 40.0, 3.0, 3.0, rgb(0xe0b858));
            im.rect(6, 28, 36, 5, s[3]);
            im.rect(6, 28, 36, 3, s[4]);
            im.rect(6, 32, 36, 1, s[1]);
            im.rect(16, 28, 16, 9, rgb(0x5c8478));
            im.rect(16, 28, 16, 1, rgb(0x8cb4a0));
            for x in 16..32 {
                im.set(x, 36 + x % 2, rgb(0xe0b858))
            }
            moth(&mut im, 24.0, 15.0, 0.62, lit);
            for (x, h) in [(8, 7), (12, 4), (34, 4), (38, 7)] {
                im.rect(x, 29 - h, 3, h, rgb(0xf4e8cc));
                im.rect(x + 2, 29 - h, 1, h, rgb(0xc8b490));
                im.rect(x + 1, 26 - h + o, 1, 3 - o, rgb(0xffb040));
                im.set(x + 1, 28 - h, rgb(0xfff0b0))
            }
        }
        "kitchen" | "stove" => {
            im = Img::new(16, 30);
            let stove = kind == "stove";
            if stove {
                beam(&mut im, 0, 10, 16, 19, 0x5a5868);
                im.rect(0, 8, 16, 3, rgb(0x8a8898));
                im.rect(3, 15, 10, 8, rgb(0x2a2030));
                im.rect(4, 17, 8, 5, rgb(0xf07828));
                im.rect(5 + o, 18, 5, 3, rgb(0xffd860));
                im.rect(3, 12, 2, 1, rgb(0xe8e0e0));
                im.rect(10, 12, 2, 1, rgb(0xe8e0e0));
                cyl(&mut im, 3, 2, 10, 6, 0xc86848);
                im.ell(8.0, 2.5, 5.0, 1.6, rgb(0xf0a878))
            } else {
                beam(&mut im, 0, 10, 16, 19, 0xc89c68);
                im.rect(0, 7, 16, 4, rgb(0xe8e4e8));
                im.rect(0, 10, 16, 1, rgb(0xa8a4b0));
                im.rect(2, 14, 12, 12, ramp(0xc89c68)[3]);
                im.rect(2, 25, 12, 1, ramp(0xc89c68)[1]);
                im.rect(12, 18, 1, 3, w[0]);
                match var % 3 {
                    0 => {
                        im.rect(3, 2, 4, 5, rgb(0x70b0c8));
                        im.ball(11.0, 5.0, 2.5, 2.5, 0xe04838)
                    }
                    1 => {
                        im.rect(3, 6, 10, 1, rgb(0x9a6c44));
                        im.ball(6.0, 5.0, 2.0, 1.8, 0xf09030);
                        im.ball(10.0, 5.0, 2.0, 1.8, 0x68b850)
                    }
                    _ => {
                        im.rect(4, 7, 8, 3, rgb(0x88b8d0));
                        im.rect(7, 1, 2, 6, rgb(0xb8b4c4))
                    }
                }
            }
            return im;
        }
        "table" => {
            let (tw, th) = ((var / 100) as i32 * 16, (var % 100) as i32 * 16);
            im = Img::new(tw, th + 8);
            for x in [1, tw - 4] {
                beam(&mut im, x, th - 4, 3, 11, 0x7a5238)
            }
            beam(&mut im, 0, 2, tw, th - 3, 0xc08850);
            im.rect(0, th - 1, tw, 4, ramp(0x9a6838)[2]);
            im.rect(0, th + 2, tw, 1, w[0]);
            for k in 1..th / 6 {
                im.rect(1, 2 + k * 6, tw - 2, 1, ramp(0xc08850)[1])
            }
            let c = match style {
                "inn" => 0xd85a50u32,
                "manor" => 0x5a6ab0,
                "witch" => 0x8a5aa8,
                _ => 0xf0e4cc,
            };
            im.rect(tw / 2 - 6, 2, 12, th, rgb(c));
            im.rect(tw / 2 - 6, 2, 1, th, tone(rgb(c), 1.5));
            im.rect(tw / 2 + 5, 2, 1, th, tone(rgb(c), -1.0));
            if lit {
                im.rect(1, 3, tw - 2, th - 5, rgb(0x4c7a5c));
                im.rect(1, 3, tw - 2, 1, rgb(0x6a9a78));
                for (x, c) in [(8, 0xf8f0dc), (12, 0xf8f0dc), (17, 0xb84c40)] {
                    im.rect(x, 7, 4, 5, rgb(0x2c4a38));
                    im.rect(x, 6, 4, 5, rgb(c))
                }
                im.set(9, 8, rgb(0xc84c40));
                im.set(13, 8, rgb(0x3a4a5a));
                im.rect(23, 8, 3, 3, rgb(0xf4ead4));
                im.set(24, 9, rgb(0x3a2828));
                for i in 0..3 {
                    im.rect(4, 11 - i * 2, 3, 1, rgb(0xe0b048))
                }
                return im;
            }
            im.ell(tw as f32 / 2.0, th as f32 / 2.0 + 1.0, 4.0, 2.8, rgb(0xf4f4fc));
            im.ball(tw as f32 / 2.0, th as f32 / 2.0 - 0.5, 2.6, 2.2, [0xe04838, 0xf0a038, 0x88c050][var as usize / 7 % 3]);
            im.rect(2, 5, 3, 4, rgb(0xb8d8e8));
        }
        "chair" => {
            im = Img::new(16, 24);
            let (seat, pad) = (0xc89058, rgb(0xd87858));
            match var {
                // from the side: the back behind, the seat towards the table
                1 | 2 => {
                    beam(&mut im, 2, 1, 2, 22, WOOD);
                    beam(&mut im, 2, 3, 3, 3, WOOD);
                    beam(&mut im, 2, 8, 3, 2, WOOD);
                    beam(&mut im, 2, 14, 11, 3, seat);
                    im.rect(4, 13, 8, 2, pad);
                    beam(&mut im, 11, 17, 2, 6, 0x7a5238);
                    if var == 2 {
                        im = im.flip()
                    }
                }
                // a stool, seen from behind
                3 => {
                    im.ell(8.0, 15.0, 5.5, 2.6, ramp(seat)[2]);
                    im.ell(8.0, 14.4, 4.6, 1.9, pad);
                    for x in [3, 11] {
                        beam(&mut im, x, 16, 2, 7, 0x7a5238)
                    }
                    im.rect(5, 19, 6, 1, w[1])
                }
                _ => {
                    beam(&mut im, 3, 4, 10, 4, WOOD);
                    beam(&mut im, 3, 4, 2, 12, WOOD);
                    beam(&mut im, 11, 4, 2, 12, WOOD);
                    im.rect(5, 9, 6, 2, w[1]);
                    beam(&mut im, 2, 14, 12, 4, seat);
                    im.rect(3, 14, 10, 2, pad);
                    beam(&mut im, 2, 18, 2, 5, 0x7a5238);
                    beam(&mut im, 12, 18, 2, 5, 0x7a5238)
                }
            }
        }
        // the great fireplace at the inn: river stone, a ship's beam for a mantel, and room to roast an ox
        "greathearth" => {
            im = Img::new(84, 58);
            for (yy, row) in (0..58).step_by(6).enumerate() {
                let mut x = -((yy as i32 * 5) % 9);
                let mut k = 0;
                while x < 84 {
                    let v = hash(k, yy as i32, 17);
                    let ww = 8 + (v % 6) as i32;
                    let c = ramp([0x9c8878u32, 0x8a7a70, 0xa89480, 0x94786a][(v / 7 % 4) as usize]);
                    for yb in 0..6 {
                        for xb in 0..ww {
                            let (px, py) = (x + xb, row + yb);
                            if px < 3 || px > 80 || (py < 26 && (px < 10 || px > 73)) {
                                continue;
                            }
                            let edge = xb == ww - 1 || yb == 5;
                            let corner = (xb == 0 || xb == ww - 2) && (yb == 0 || yb == 4);
                            im.set(
                                px,
                                py,
                                if edge || corner {
                                    rgb(0x4c3c38)
                                } else if yb == 0 {
                                    c[4]
                                } else if yb == 4 || xb == ww - 2 {
                                    c[2]
                                } else {
                                    c[3]
                                },
                            )
                        }
                    }
                    x += ww;
                    k += 1
                }
            }
            // the opening, arched, and black with years of soot
            im.rect(17, 34, 50, 19, rgb(0x1c1214));
            im.ell_with(42.0, 34.5, 25.0, 8.0, |_, dy, _, _| if dy < 0.0 { rgb(0x1c1214) } else { 0 });
            for i in 0..11 {
                let a = PI + i as f32 * 0.31416;
                let (x, y) = (42.0 + a.cos() * 27.0, 34.5 + a.sin() * 10.0);
                let c = ramp(if i % 2 == 0 { 0xb09c88 } else { 0x9a8474 });
                im.ell(x, y, 3.8, 3.0, rgb(0x4c3c38));
                im.ell(x, y, 3.0, 2.3, c[3]);
                im.ell(x - 0.6, y - 0.7, 1.6, 1.0, c[4])
            }
            im.rect(20, 46, 44, 5, rgb(0x40201a));
            for x in (22..62).step_by(3) {
                im.rect(x, 48, 2, 2, rgb(if x % 2 == 0 { 0xb84c28 } else { 0x7a3420 }))
            }
            for (x, y, l) in [(25, 46, 34), (29, 43, 26)] {
                im.rect(x, y, l, 4, w[0]);
                im.rect(x + 1, y, l - 2, 3, w[2]);
                im.rect(x + 1, y, l - 2, 1, w[3]);
                im.ell(x as f32 + 1.0, y as f32 + 1.7, 2.0, 2.0, w[4])
            }
            // the slab, and a pair of iron dogs
            im.rect(1, 52, 82, 5, rgb(0x4c3c38));
            im.rect(2, 52, 80, 4, rgb(0xa89888));
            im.rect(2, 52, 80, 1, rgb(0xc8b8a4));
            for x in [21, 41, 62] {
                im.rect(x, 53, 1, 3, rgb(0x7a6a60))
            }
            for x in [20, 62] {
                im.rect(x, 41, 2, 11, rgb(0x3a3438));
                im.ell(x as f32 + 1.0, 40.0, 2.0, 2.0, rgb(0xc89c50))
            }
            // the mantel and what has gathered on it
            beam(&mut im, 4, 17, 76, 6, 0x7a5034);
            im.rect(5, 23, 74, 2, rgb(0x3a2824));
            for x in [13, 66] {
                beam(&mut im, x, 23, 5, 5, 0x6a4430)
            }
            im.rect(36, 5, 12, 12, rgb(0x5a3828));
            im.rect(37, 6, 10, 11, rgb(0xb88848));
            im.ell(42.0, 10.5, 4.0, 4.0, rgb(0xf4ecd8));
            im.line(42, 10, 42, 7, rgb(0x3a2828));
            im.line(42, 10, 44, 11, rgb(0x3a2828));
            for x in [12, 68] {
                im.rect(x, 9, 4, 8, rgb(0xf0e4c8));
                im.rect(x, 9, 1, 8, rgb(0xfff8e4));
                im.rect(x - 1, 15, 6, 2, rgb(0xb88848));
                im.rect(x + 1, 7, 2, 2, rgb(0xf8c050))
            }
            im.ell(24.0, 13.0, 3.0, 3.6, rgb(0x5c8078));
            im.rect(23, 8, 2, 3, rgb(0x5c8078));
            for (x, y) in [(21, 6), (24, 4), (27, 6)] {
                im.rect(x, y, 3, 3, rgb(0xd88858))
            }
            im.rect(54, 11, 8, 5, rgb(0x7a5034));
            im.line(58, 4, 58, 11, w[1]);
            im.poly(&[(59.0, 4.0), (64.0, 10.0), (59.0, 10.0)], rgb(0xf0e4c8));
            im.poly(&[(57.0, 5.0), (57.0, 10.0), (53.0, 10.0)], rgb(0xe0d0b0))
        }
        "armchair" => {
            im = Img::new(20, 27);
            let c = ramp(0x9a5048);
            im.rect(1, 2, 5, 22, c[2]);
            im.ell(3.5, 3.0, 3.0, 2.4, c[3]);
            im.rect(1, 3, 1, 20, c[3]);
            im.rect(5, 14, 13, 7, c[2]);
            im.rect(5, 13, 12, 3, c[3]);
            im.rect(5, 13, 12, 1, c[4]);
            im.rect(5, 20, 13, 3, c[1]);
            for x in [2, 15] {
                im.rect(x, 23, 2, 3, rgb(0x5a3828))
            }
            if var == 2 {
                im = im.flip()
            }
        }
        "bottles" => {
            im = Img::new(28, 24);
            for y in [11, 21] {
                im.rect(0, y, 28, 2, w[3]);
                im.rect(0, y + 2, 28, 1, w[0]);
                for i in 0..6 {
                    let v = hash(i, y + var as i32, 9);
                    let c = [0x4c8060u32, 0xb87838, 0x9a4444, 0xd8c890, 0x5c7c90, 0xc89840][(v % 6) as usize];
                    let (x, h) = (2 + i * 4 + (v / 7 % 2) as i32, 5 + (v / 5 % 3) as i32);
                    im.rect(x, y - h, 3, h, rgb(c));
                    im.rect(x, y - h, 1, h, tone(rgb(c), 1.4));
                    im.rect(x + 1, y - h - 2, 1, 2, tone(rgb(c), 0.4));
                    im.rect(x, y - h / 2 - 1, 3, 2, rgb(0xf0e4c4))
                }
            }
        }
        "dartboard" => {
            im = Img::new(16, 22);
            im.ell(8.0, 11.0, 7.0, 7.0, rgb(0x3a2c2c));
            im.ell(8.0, 11.0, 5.8, 5.8, rgb(0xe8dcc0));
            im.ell(8.0, 11.0, 4.2, 4.2, rgb(0x4c7a5c));
            im.ell(8.0, 11.0, 2.8, 2.8, rgb(0xe8dcc0));
            im.ell(8.0, 11.0, 1.4, 1.4, rgb(0xc84c40));
            im.line(9, 10, 12, 7, rgb(0xd8dce0));
            im.rect(12, 5, 2, 2, rgb(0xc84c40));
            im.line(6, 13, 4, 16, rgb(0xd8dce0));
            im.rect(3, 16, 2, 2, rgb(0x5c7c90))
        }
        "bigfish" => {
            im = Img::new(30, 20);
            im.rect(1, 4, 28, 13, w[1]);
            im.rect(2, 5, 26, 11, w[3]);
            im.rect(2, 5, 26, 1, w[4]);
            im.ell(13.0, 10.5, 8.5, 4.0, rgb(0x5c8890));
            im.ell(13.0, 12.0, 7.5, 2.2, rgb(0xc8d4c8));
            im.poly(&[(20.0, 10.0), (26.0, 6.0), (26.0, 15.0)], rgb(0x4c7078));
            im.poly(&[(11.0, 7.0), (16.0, 7.0), (15.0, 4.0)], rgb(0x4c7078));
            im.rect(7, 9, 2, 2, rgb(0xf4ecd4));
            im.set(7, 9, rgb(0x2a2028));
            im.line(5, 12, 8, 12, rgb(0x3a4a50))
        }
        // two barrels on a cradle, taps to the room
        "kegs" => {
            im = Img::new(34, 36);
            let k = ramp(0xa8703c);
            for (x, y) in [(9.0f32, 24.0f32), (25.0, 24.0), (17.0, 10.0)] {
                im.ell(x, y, 8.0, 8.0, k[1]);
                im.ell(x, y, 7.0, 7.0, k[3]);
                for i in -2..3 {
                    im.rect(x as i32 + i * 3, y as i32 - 6 + i.abs() * 2, 1, 12 - i.abs() * 4, k[2])
                }
                for i in 0..44 {
                    let a = i as f32 * 0.1428;
                    im.set((x + a.cos() * 7.4) as i32, (y + a.sin() * 7.4) as i32, rgb(0x8a94a0))
                }
                im.rect(x as i32 - 1, y as i32 + 2, 2, 4, rgb(0xe0b048));
                im.rect(x as i32 - 2, y as i32 + 1, 4, 1, rgb(0xf0d078))
            }
            beam(&mut im, 0, 31, 34, 4, 0x7a5238)
        }
        // an old ship's timber holding the ceiling up, with a lantern on it
        "innpost" => {
            im = Img::new(16, 58);
            beam(&mut im, 5, 0, 6, 56, 0x7a5034);
            beam(&mut im, 3, 51, 10, 6, 0x6a4430);
            beam(&mut im, 2, 1, 12, 4, 0x8a5c3c);
            im.rect(6, 22, 4, 1, rgb(0x4a3028));
            im.rect(6, 40, 4, 1, rgb(0x4a3028));
            im.rect(5, 12, 6, 9, rgb(0x3a3034));
            im.rect(6, 13, 4, 7, rgb(0xf8c860));
            im.rect(7, 14, 2, 5, rgb(0xfff4c8));
            im.rect(6, 10, 4, 2, rgb(0x5a5058))
        }
        "coats" => {
            im = Img::new(18, 40);
            beam(&mut im, 8, 2, 2, 35, WOOD);
            im.rect(4, 36, 10, 2, w[1]);
            im.rect(3, 5, 12, 1, w[2]);
            for (x, c, h) in [(1, 0x5c7c70u32, 17), (11, 0xa05448, 20), (6, 0x5a5468, 15)] {
                let k = ramp(c);
                im.rect(x, 7, 6, h, k[2]);
                im.rect(x, 7, 1, h, k[3]);
                im.rect(x + 5, 7, 1, h, k[1]);
                im.rect(x + 1, 6, 4, 2, k[3])
            }
            im.ell(4.0, 4.0, 4.0, 1.4, rgb(0xd8b868));
            im.ell(4.0, 2.8, 2.2, 1.8, rgb(0xe8c878))
        }
        // Ballast, asleep; he breathes
        "inncat" => {
            im = Img::new(16, 12);
            let k = ramp(0xd89048);
            let up = o;
            im.ell(8.0, 8.0, 6.5, 3.6 + up as f32 * 0.4, k[2]);
            im.ell(8.0, 7.0, 5.0, 2.3 + up as f32 * 0.4, k[3]);
            for x in [6, 9, 12] {
                im.rect(x, 5 - up, 1, 3, k[1])
            }
            im.ell(4.0, 8.0, 3.0, 2.6, k[3]);
            im.set(2, 5, k[2]);
            im.set(5, 5, k[2]);
            im.rect(3, 8, 1, 1, rgb(0x4a3028));
            im.rect(5, 8, 1, 1, rgb(0x4a3028));
            im.ell(9.0, 10.6, 5.0, 1.3, k[1]);
            im.rect(4, 10, 3, 1, rgb(0xf4e4c8))
        }
        "roundbell" => {
            im = Img::new(16, 34);
            beam(&mut im, 7, 8, 2, 23, WOOD);
            beam(&mut im, 3, 30, 10, 3, 0x7a5238);
            beam(&mut im, 4, 6, 9, 2, WOOD);
            let y = ramp(0xe0b048);
            im.ell(11.0, 12.0, 3.4, 3.6, y[2]);
            im.rect(7, 13, 8, 2, y[1]);
            im.rect(9, 9, 2, 4, y[4]);
            im.rect(10, 15, 2, 2, rgb(0x6a4a2c))
        }
        // a long side table; `lit` when it is laden
        "buffet" => {
            im = Img::new(64, 34);
            for x in [2, 58] {
                beam(&mut im, x, 20, 4, 13, 0x7a5238)
            }
            beam(&mut im, 0, 14, 64, 8, 0xc08850);
            im.rect(0, 22, 64, 1, w[0]);
            if lit {
                im.rect(1, 13, 62, 7, rgb(0xf4ead4));
                for x in (1..63).step_by(4) {
                    im.rect(x, 20, 3, 2, rgb(0xf4ead4));
                    im.rect(x, 20, 3, 1, rgb(0xc85848))
                }
                // a pie, a ham, a tower of buns, a bowl of punch
                im.ell(8.0, 13.5, 6.5, 2.6, rgb(0xe8e0d0));
                im.ell(8.0, 12.0, 5.5, 2.8, rgb(0xd89848));
                im.line(5, 11, 11, 13, rgb(0xf0c078));
                im.line(11, 11, 5, 13, rgb(0xf0c078));
                im.ell(23.0, 13.5, 7.5, 2.6, rgb(0xe8e0d0));
                im.ell(22.0, 10.5, 5.5, 3.6, rgb(0xc86858));
                im.ell(21.0, 9.5, 3.0, 1.6, rgb(0xe8a088));
                im.rect(27, 9, 4, 2, rgb(0xf4ead4));
                for (x, y) in [(35, 13), (40, 13), (45, 13), (37, 9), (42, 9), (40, 5)] {
                    im.ell(x as f32, y as f32, 2.9, 2.3, rgb(0xc08040));
                    im.ell(x as f32 - 0.5, y as f32 - 0.7, 1.7, 1.0, rgb(0xe8b468))
                }
                im.ell(56.0, 11.5, 5.6, 4.6, rgb(0xa8c4c8));
                im.ell(56.0, 8.6, 5.2, 1.9, rgb(0xc85060));
                im.rect(54, 8, 2, 1, rgb(0xf0c050));
                im.rect(58, 5, 1, 4, w[3])
            } else {
                for i in 0..3 {
                    im.ell(12.0, 14.0 - i as f32 * 2.0, 5.0, 1.8, rgb(0xb8a890));
                    im.ell(12.0, 13.4 - i as f32 * 2.0, 4.6, 1.5, rgb(0xf4ece0))
                }
            }
        }
        "counter" => {
            let tw = var as i32 * 16;
            im = Img::new(tw, 26);
            let c = match style {
                "stone" => 0x7a7888,
                "clinic" => 0xe0e8f0,
                _ => 0xa87040,
            };
            beam(&mut im, 0, 9, tw, 16, c);
            for x in 0..tw / 16 {
                im.rect(x * 16 + 3, 13, 10, 9, ramp(c)[3]);
                im.rect(x * 16 + 3, 21, 10, 1, ramp(c)[1]);
                im.rect(x * 16 + 12, 13, 1, 9, ramp(c)[1])
            }
            im.rect(0, 5, tw, 5, ramp(if style == "clinic" { 0xb8dce0 } else { 0xd0985c })[3]);
            im.rect(0, 5, tw, 1, ramp(0xd0985c)[4]);
            im.rect(0, 9, tw, 1, ramp(c)[0]);
            im.rect(4, 2, 7, 4, rgb(0x8a6a50));
            im.rect(5, 0, 5, 3, rgb(0xd8d0c0));
            im.ball(tw as f32 - 8.0, 3.5, 2.6, 2.6, 0xf0c848)
        }
        "plant" => {
            cyl(&mut im, 5, 18, 10, 8, 0xc87850);
            hoop(&mut im, 4, 18, 12, 3, ramp(0xc87850)[3] & 0xffffff);
            foliage(&mut im, &[(6.0, 13.0, 4.5), (14.0, 13.0, 4.5), (10.0, 8.0, 5.5)], 0x58a850, 3, (10.0, 11.0, 9.0, 9.0))
        }
        "lamp" => {
            im = Img::new(16, 34);
            im.rect(7, 12, 2, 18, rgb(0xb88840));
            im.ell(8.0, 31.0, 4.6, 1.9, rgb(0x94682c));
            im.ell(8.0, 30.2, 4.6, 1.7, rgb(0xc89848));
            im.ell(7.4, 29.8, 2.6, 0.9, rgb(0xf0c868));
            im.rect(7, 24, 2, 6, rgb(0xb88840));
            im.poly(&[(4.0, 2.0), (12.0, 2.0), (15.0, 12.0), (1.0, 12.0)], rgb(0xffe8a8));
            im.rect(1, 11, 14, 1, rgb(0xe0a850));
            im.rect(5, 4, 2, 6, rgb(0xffffff))
        }
        "anvil" => {
            im = Img::new(28, 26);
            drum(&mut im, 14, 25, 7, 8, 0x8a5c3c);
            im.ell(14.0, 17.0, 6.0, 2.2, rgb(0xc89860));
            let i = ramp(0x666474);
            im.poly(&[(8.0, 18.0), (11.0, 14.0), (18.0, 14.0), (20.0, 18.0)], i[1]);
            im.rect(11, 12, 7, 4, i[0]);
            im.rect(11, 12, 2, 4, i[1]);
            im.poly(&[(9.0, 5.0), (0.0, 7.0), (5.0, 11.0), (9.0, 13.0)], i[2]);
            im.rect(9, 5, 16, 8, i[2]);
            im.rect(9, 5, 16, 3, i[4]);
            im.line(1, 7, 9, 5, i[4]);
            im.line(2, 7, 9, 6, i[3]);
            im.rect(9, 8, 16, 1, i[3]);
            im.rect(9, 12, 16, 1, i[0]);
            im.rect(24, 6, 1, 7, i[1]);
            im.rect(22, 6, 1, 1, i[0]);
            im.rect(11, 5, 8, 2, rgb(0xf07828));
            im.rect(12, 5, 5, 1, rgb(0xffe080));
            im.thick(19.0, 6.0, 27.0, 3.0, 0.7, i[1])
        }
        "loomprop" => return machine("loom", 0, false),
        "case" => {
            im = Img::new(16, 26);
            beam(&mut im, 0, 12, 16, 13, 0x8a5c50);
            im.rect(1, 3, 14, 9, rgb(0x88b8c8));
            im.rect(2, 4, 12, 7, rgb(0xc8e8f0));
            im.rect(2, 10, 12, 2, rgb(0x7a3a4a));
            if var > 0 {
                im.ball(8.0, 8.0, 3.0, 2.6, [0xf0c848, 0xc87850, 0xb0a8d0, 0x68c8a0, 0xe8dcc8][var as usize % 5])
            }
            im.line(3, 9, 7, 4, rgb(0xffffff));
            im.rect(5, 16, 6, 3, rgb(0xf0d890))
        }
        "trough" => {
            im = Img::new(16, 20);
            beam(&mut im, 0, 5, 16, 14, 0x9a6c44);
            im.rect(0, 7, 16, 5, rgb(0x3a2620));
            im.rect(0, 5, 16, 2, w[4]);
            im.rect(0, 12, 16, 2, w[4]);
            im.rect(0, 14, 16, 1, w[0]);
            im.rect(0, 17, 16, 1, w[1]);
            for x in [1, 13] {
                im.rect(x, 12, 2, 7, w[1]);
                im.set(x, 13, rgb(0xc8c4d0))
            }
            if var > 0 {
                im.ell(8.0, 8.0, 8.5, 3.6, ramp(0xd8b048)[2]);
                for i in 0..26 {
                    let (x, y) = ((hash(i, 1, 3) % 15) as i32, 4 + (hash(i, 2, 3) % 7) as i32);
                    im.line(x, y, x + 2, y + (i % 3) - 1, ramp(0xe8c050)[1 + (i % 4) as usize])
                }
                im.rect(0, 12, 16, 1, w[4])
            }
            return im;
        }
        "cauldron" => {
            im = Img::new(24, 30);
            im.ball(12.0, 19.0, 10.0, 8.5, 0x4a4660);
            im.ell(12.0, 12.0, 9.5, 3.6, rgb(0x6a6680));
            im.ell(12.0, 12.0, 7.6, 2.6, rgb(0x70d868));
            im.ell(9.0 + o as f32 * 3.0, 11.5, 2.0, 1.0, rgb(0xd0ffb0));
            im.rect(5 + o * 9, 6 - o, 2, 2, rgb(0x90f080));
            im.rect(12, 3 + o * 2, 2, 2, rgb(0xb8ffa0));
            for x in [5, 11, 17] {
                im.rect(x, 27, 2, 3, rgb(0xf08030));
                im.set(x, 26, rgb(0xffd860))
            }
        }
        "cot" | "bed" | "bigbed" => {
            let ww = if kind == "bigbed" { 32 } else { 16 };
            im = Img::new(ww, 42);
            let c = match style {
                "clinic" => 0x88b4c0u32,
                "inn" => 0xb85850,
                "manor" => 0x5c7894,
                "witch" => 0x86649c,
                "stone" => 0x8a7a68,
                _ => [0xc87058, 0x5c88a8, 0x6c9c5c, 0xbc88a8, 0xd0a04c][var as usize % 5],
            };
            let r = ramp(c);
            let f = ramp(0xa06c40);
            // headboard with a rounded crest and panels
            for x in 0..ww {
                let h = (((x as f32 + 0.5) / ww as f32 * PI).sin() * 4.0) as i32;
                im.rect(x, 4 - h, 1, 12 + h, f[2]);
                im.set(x, 4 - h, f[4]);
                im.set(x, 5 - h, f[3])
            }
            for k in 0..ww / 8 {
                im.rect(1 + k * 8, 5, 6, 6, f[1]);
                im.rect(1 + k * 8, 5, 6, 1, f[0])
            }
            im.rect(0, 2, 2, 13, f[3]);
            im.rect(ww - 2, 2, 2, 13, f[1]);
            im.rect(1, 10, ww - 2, 26, rgb(0xf0e8dc));
            im.rect(1, 10, ww - 2, 1, rgb(0xb8a8a0));
            for x in 0..ww / 16 {
                let p = 2 + x * 16;
                im.rect(p + 1, 11, 10, 7, rgb(0xfffcf4));
                im.rect(p, 12, 12, 5, rgb(0xfffcf4));
                im.rect(p + 1, 17, 11, 1, rgb(0xc4b8bc));
                im.rect(p + 11, 13, 1, 4, rgb(0xd8ccc8));
                im.line(p + 3, 14, p + 5, 15, rgb(0xd8ccc8));
                im.set(p + 8, 13, rgb(0xd8ccc8))
            }
            // a quilt that bulges in the middle and falls over the sides
            for y in 19..37 {
                for x in 0..ww {
                    let u = (x as f32 + 0.5) / ww as f32 * 2.0 - 1.0;
                    let (a, b) = ((x + y) % 6, (x - y).rem_euclid(6));
                    let mut l = 0.7 - u * 0.5 - (y - 19) as f32 * 0.045 - if u.abs() > 0.86 { 0.8 } else { 0.0 };
                    if a == 0 || b == 0 {
                        l -= 0.6
                    } else if a == 1 || b == 5 {
                        l += 0.35
                    }
                    im.set(
                        x,
                        y,
                        if y < 22 { tone(rgb(0xf4ead8), 0.3 - u * 0.4 - if y == 21 { 0.9 } else { 0.0 }) } else { tone(r[2], l) },
                    )
                }
            }
            im.rect(0, 35, ww, 7, f[2]);
            im.rect(0, 35, ww, 2, f[4]);
            im.rect(0, 40, ww, 2, f[0]);
            im.rect(2, 38, ww - 4, 1, f[1]);
            return im;
        }
        "desk" => {
            im = Img::new(32, 28);
            beam(&mut im, 0, 8, 32, 5, 0xb07844);
            beam(&mut im, 1, 13, 9, 14, 0x9a6438);
            beam(&mut im, 22, 13, 9, 14, 0x9a6438);
            for y in [15, 20] {
                im.rect(3, y, 5, 3, w[3]);
                im.rect(24, y, 5, 3, w[3])
            }
            im.rect(9, 5, 9, 5, rgb(0xfff8e8));
            im.rect(10, 7, 6, 1, rgb(0x9a90a0));
            im.rect(21, 2, 2, 6, rgb(0xe8e8f0));
            im.rect(24, 4, 4, 5, rgb(0x4a78b8));
            im.rect(4, 3, 3, 6, rgb(0xffe8a8))
        }
        "wardrobe" => {
            im = Img::new(18, 36);
            beam(&mut im, 1, 3, 16, 32, 0x9a6040);
            im.rect(0, 1, 18, 3, ramp(0xb87850)[3]);
            for x in [3, 10] {
                im.rect(x, 7, 5, 24, ramp(0xb87850)[2]);
                im.rect(x, 7, 5, 1, ramp(0xb87850)[4]);
                im.rect(x + 4, 7, 1, 24, ramp(0xb87850)[1])
            }
            im.set(7, 19, rgb(0xf0c848));
            im.set(10, 19, rgb(0xf0c848))
        }
        "stairs" => {
            im = Img::new(16, 30);
            im.rect(0, 0, 16, 30, w[0]);
            for k in 0..7 {
                let l = -(k as f32) * 0.28;
                im.rect(1, 26 - k * 4, 14, 2, tone(rgb(0xd8a468), l + 0.8));
                im.rect(1, 27 - k * 4, 14, 1, tone(rgb(0xd8a468), l));
                im.rect(1, 28 - k * 4, 14, 2, tone(rgb(0x8a5a38), l - 0.6));
                im.rect(5, 26 - k * 4, 6, 4, tone(rgb(0xa84c44), l + 0.4));
                im.rect(5, 28 - k * 4, 6, 2, tone(rgb(0xa84c44), l - 1.0))
            }
            for x in [0, 14] {
                im.rect(x, 0, 2, 30, w[3]);
                im.rect(x + 1, 0, 1, 30, w[1])
            }
            return im;
        }
        _ => im.rect(2, 4, 16, 22, rgb(0xff00ff)),
    }
    im.outline();
    if snowy && !kind.starts_with("case") {
        snow(&mut im, 4)
    }
    im
}

/// The paving of the village square: seventeen tiles each way, pale flags inside a darker kerb, with a ring round the fountain.
fn plaza(season: usize) -> Img {
    let n = 17 * 16;
    let mut im = Img::new(n, n);
    let mid = n as f32 / 2.0;
    let slab = |x: i32, y: i32, w: i32, h: i32, i: i32, j: i32, c: u32| {
        // (offset in slab, size, which slab, colour)
        let v = (hf(i, j, 71) - 0.5) * 0.7;
        let l = if y == 0 || x == 0 {
            0.55
        } else if y == h - 1 || x == w - 1 {
            -1.15
        } else {
            0.0
        };
        let speck = if hash(x + i * 31, y + j * 17, 72) % 41 == 0 { -0.45 } else { 0.0 };
        tone(rgb(c), v + l + speck)
    };
    for y in 0..n {
        for x in 0..n {
            let edge = x.min(y).min(n - 1 - x).min(n - 1 - y);
            let (dx, dy) = (x as f32 + 0.5 - mid, y as f32 + 0.5 - mid - 8.0);
            let d = (dx * dx + dy * dy * 1.25).sqrt();
            let c = if edge < 8 {
                // kerb: long stones laid along each side
                let along = if y.min(n - 1 - y) < x.min(n - 1 - x) { x } else { y };
                slab(along % 16, edge, 16, 8, along / 16, (x > y) as i32 + 2 * (x + y > n) as i32, 0x9a8e86)
            } else if (50.0..60.0).contains(&d) {
                let a = ((dy.atan2(dx) / TAU + 0.5) * 28.0 * 8.0) as i32;
                slab(a % 8, (d - 50.0) as i32, 8, 10, a / 8, 9, 0xa4968a)
            } else {
                let row = (y - 8) / 16;
                let sx = x - 8 + (row % 2) * 8;
                slab(sx % 16, (y - 8) % 16, 16, 16, sx / 16, row, 0xc2b49e)
            };
            im.set(x, y, c);
        }
    }
    if season == 3 {
        // swept clear, with frost in the joints and a bank of snow along the kerb
        for y in 0..n {
            for x in 0..n {
                let e = x.min(y).min(n - 1 - x).min(n - 1 - y) as f32;
                let c = im.get(x, y);
                let bank = 5.0 + noise(x as f32 / 11.0, y as f32 / 11.0, 73) * 9.0;
                im.set(
                    x,
                    y,
                    if e < bank - 1.0 {
                        rgb(if hash(x, y, 75) % 23 == 0 { 0xd4dee8 } else { 0xe6ecf2 })
                    } else if e < bank {
                        rgb(0xb8c4d2)
                    } else {
                        mix(c, rgb(0xc4ccda), 0.48)
                    },
                );
            }
        }
    } else if season == 2 {
        for k in 0..70 {
            let (x, y) = ((hf(k, 1, 74) * n as f32) as i32, (hf(k, 2, 74) * n as f32) as i32);
            let c = [0xc07838u32, 0xb85c38, 0xd0a048][k as usize % 3];
            im.rect(x, y, 2, 1, rgb(c))
        }
    }
    im
}

/// A clipped hedge, one tile of it. `var`: 1 joined to the west, 2 east, 4 north, 8 south; the rest is variety.
fn hedge(var: u32, season: usize) -> Img {
    let (west, east, north, south, v) = (var & 1 != 0, var & 2 != 0, var & 4 != 0, var & 8 != 0, (var >> 4) as i32);
    let mut im = Img::new(16, 26);
    let c = [0x4c9444, 0x3c8040, 0x86803c, 0x587468][season];
    let g = ramp(c);
    let line = ink(c);
    // the flat top, and the clipped face below it where nothing carries on to the south
    let (top, lip) = (3, if south { 26 } else { 14 });
    for y in top..26 {
        for x in 0..16 {
            let leaf = hash(x / 2 + v * 8, (y + x % 2) / 2, 5) % 8;
            im.set(
                x,
                y,
                if y < lip {
                    if leaf == 0 {
                        g[2]
                    } else if leaf < 3 {
                        g[4]
                    } else {
                        g[3]
                    }
                } else if y == lip {
                    g[2]
                } else if y > 22 {
                    g[0]
                } else if leaf == 0 {
                    g[3]
                } else if leaf < 4 {
                    g[2]
                } else {
                    g[1]
                },
            );
        }
    }
    if !north {
        for x in 0..16 {
            im.set(x, top, g[4]);
            im.set(x, top - 1, line)
        }
    } else {
        for x in 0..16 {
            for y in 0..top {
                im.set(x, y, g[3])
            }
        }
    }
    if !south {
        im.rect(0, 25, 16, 1, line)
    }
    for y in 0..26 {
        if !im.on(0, y) {
            continue;
        }
        if !west {
            im.set(0, y, line);
            im.set(1, y, if y < lip { g[4] } else { g[2] })
        }
        if !east {
            im.set(15, y, line);
            im.set(14, y, if y < lip { g[2] } else { g[0] })
        }
    }
    // corners rounded off with the shears
    if !north {
        if !west {
            for (x, y) in [(0, top - 1), (0, top), (1, top - 1)] {
                im.set(x, y, 0)
            }
            im.set(1, top, line)
        }
        if !east {
            for (x, y) in [(15, top - 1), (15, top), (14, top - 1)] {
                im.set(x, y, 0)
            }
            im.set(14, top, line)
        }
    }
    if season < 2 && v % 3 == 0 {
        let (x, y) = (4 + v % 7, 6 + v % 5);
        im.rect(x, y, 2, 2, rgb([0xf8f4f0, 0xf0a8b8][season]));
        im.rect(x + 4, y + 3, 1, 1, rgb([0xf8f4f0, 0xf0a8b8][season]))
    }
    if season == 3 {
        for y in top..lip {
            for x in 0..16 {
                if im.on(x, y) && im.get(x, y) != line && hash(x + v * 16, y, 9) % 9 != 0 {
                    im.set(x, y, rgb(if y == lip - 1 && !south { 0xc4d0dc } else { 0xeef2f6 }))
                }
            }
        }
    }
    im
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
