//! Rocks, ore and what lies about on cave floors.
use super::*;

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
pub(super) fn spike(im: &mut Img, x: f32, y: f32, h: f32, w: f32, lean: f32, c: u32) {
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
