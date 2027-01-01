//! The ship on the rocks.
use super::*;

/// A coasting ketch, ashore for thirty winters. Seen from above her near side: the deck within its rails, a cabin aft,
/// what is left of two masts, and the hole the rocks made, which is the only way in.
pub(super) fn hulk(b: &mut B, lot: &Lot) {
    let &Lot { w, h, dx, lit, .. } = lot;
    let foot = h - 1;
    let old = ramp(0x84705e);
    let dark = ramp(0x4c403a);
    let (x0, x1) = (7.0f32, w as f32 - 20.0);
    let u = |x: f32| (x - x0) / (x1 - x0);
    // the near rail: her sheer, and the place where her back is broken
    let near = |x: f32| {
        let u = u(x);
        let sheer = 13.0 * (1.0 - u / 0.42).max(0.0).powf(1.5) + 17.0 * ((u - 0.5) / 0.5).max(0.0).powf(1.7);
        let sag = 5.0 * (1.0 - ((u - 0.58) / 0.16).abs()).max(0.0);
        h as f32 - 45.0 - sheer + sag
    };
    // how wide the deck is there: square at the stern, coming to a point at the bow
    let beam = |x: f32| {
        let u = u(x).clamp(0.0, 1.0);
        30.0 * (1.0 - ((u - 0.34).max(0.0) / 0.66).powf(2.3)).max(0.0).sqrt() * (0.86 + 0.14 * (u / 0.3).min(1.0))
    };
    let far = |x: f32| near(x) - beam(x);
    // her bottom: bedded in the sand amidships, tucked under at the stern, and cut away to the stem
    let low = |x: f32| {
        let u = u(x);
        foot as f32 - 2.0 - 7.0 * (1.0 - u / 0.06).max(0.0) - 30.0 * ((u - 0.82).max(0.0) / 0.18).powf(1.6)
    };
    let (hx, hy) = (dx as f32 + 9.0, h as f32 - 15.0);
    // ragged all round, widest at the ground: negative inside
    let hole = |x: f32, y: f32| {
        let (a, c) = ((x - hx) / 18.0, (y - hy) / 21.0);
        let ang = c.atan2(a);
        (a * a + c * c).sqrt() - 0.94 - (hf((ang * 3.4 + 20.0) as i32, 0, 73) - 0.5) * 0.34
    };
    let gash = |x: f32, y: f32| {
        let (a, c) = ((x - x0 - 0.6 * (x1 - x0)) / 9.0, (y - h as f32 + 32.0) / 11.0);
        (a * a + c * c).sqrt() - 0.9 - (hf((c.atan2(a) * 3.0 + 20.0) as i32, 1, 73) - 0.5) * 0.5
    };

    // ---- the deck, and the inside of the far bulwark
    for x in x0 as i32..=x1 as i32 {
        let (f, n) = (far(x as f32), near(x as f32));
        for y in f as i32..n as i32 {
            let d = y as f32 - f;
            let c = if d < 6.0 {
                tone(dark[3], 0.5 - (x % 11 == 0) as i32 as f32 * 1.4 - d * 0.16)
            } else {
                // planked fore and aft, silver with weather
                let k = (y - (near(x as f32) * 0.9) as i32).rem_euclid(4);
                let l = (hf((x + (y / 4) * 17) / 29, y / 4, 76) - 0.5) * 1.1
                    - if k == 0 { 1.3 } else { 0.0 }
                    - if d < 10.0 { 1.0 } else { 0.0 };
                tone(rgb(0x9c8e7c), l)
            };
            b.im.set(x, y, c)
        }
        if beam(x as f32) > 2.0 {
            b.im.rect(x, f as i32 - 2, 1, 3, old[2]);
            b.im.set(x, f as i32 - 2, old[4])
        }
    }
    // sprung planks, and a hatch with nothing under it
    let mid = |u: f32| x0 + u * (x1 - x0);
    let (qx, qy) = (mid(0.66) as i32, near(mid(0.66)) as i32 - 17);
    b.im.rect(qx - 2, qy - 2, 24, 11, old[3]);
    b.im.rect(qx - 2, qy + 8, 24, 2, old[0]);
    b.im.rect(qx, qy, 20, 8, rgb(0x241e20));
    b.im.rect(qx, qy, 9, 8, tone(rgb(0x9c8e7c), -0.8));
    for k in 0..3 {
        b.im.rect(qx + k * 3, qy, 1, 8, dark[1])
    }
    for (u, d, l) in [(0.5, 8, 13), (0.56, 16, 9), (0.8, 7, 8)] {
        let (x, y) = (mid(u) as i32, near(mid(u)) as i32 - d);
        b.im.rect(x, y, l, 3, rgb(0x2a2224));
        b.im.rect(x + 2, y - 2, l - 5, 1, old[4])
    }
    // the cabin on her quarterdeck, its near wall and the top of it
    let (cx, cw) = (17, 46);
    let cy = near(40.0) as i32 - 30;
    for y in 0..20 {
        for x in 0..cw {
            let l = 0.3 - x as f32 * 0.02 - if x % 6 == 0 { 1.2 } else { 0.0 } - if y < 3 { 1.2 } else { 0.0 };
            b.im.set(cx + x, cy + 8 + y, tone(rgb(0x94806a), l))
        }
    }
    for y in 0..13 {
        for x in -2..cw + 2 {
            let stove = (x - 35) * (x - 35) + (y - 5) * (y - 5) * 4 < 46 + (hash(x / 3, y / 2, 5) % 30) as i32;
            let c = if stove {
                rgb(0x2a2224)
            } else {
                tone(rgb(0x6c7670), 0.5 - y as f32 * 0.05 - if x % 8 == 0 { 0.9 } else { 0.0 } + if y == 0 { 0.8 } else { 0.0 })
            };
            b.im.set(cx + x, cy - 4 + y, c)
        }
    }
    b.im.rect(cx - 2, cy + 9, cw + 4, 1, dark[0]);
    for (k, x) in [cx + 7, cx + 28].into_iter().enumerate() {
        b.im.rect(x - 1, cy + 13, 11, 9, dark[1]);
        b.im.rect(x, cy + 14, 9, 7, if k == 0 { rgb(0x2c3438) } else { rgb(0x5c7880) });
        b.im.rect(x + 4, cy + 14, 1, 7, dark[2]);
        if k == 1 {
            b.im.set(x + 1, cy + 15, rgb(0xb8d0d0));
            b.im.line(x + 5, cy + 19, x + 8, cy + 14, rgb(0x24282c))
        }
    }

    // ---- masts: the main gone at the crosstrees, the mizzen a splintered stump
    let mast = |im: &mut Img, x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
        im.thick(x0, y0, x1, y1, r + 0.9, dark[0]);
        im.thick(x0, y0, x1, y1, r, old[2]);
        im.thick(x0 - r * 0.5, y0, x1 - r * 0.5, y1, r * 0.35, old[4])
    };
    let (mx, my) = (mid(0.47), near(mid(0.47)) - 13.0);
    mast(&mut b.im, mx, my, mx + 6.0, 13.0, 2.3);
    mast(&mut b.im, mx - 12.0, 31.0, mx + 23.0, 40.0, 1.1);
    let (sx, sy) = (mid(0.37), near(mid(0.37)) - 8.0);
    mast(&mut b.im, sx, sy, sx + 1.0, sy - 17.0, 2.0);
    b.im.set(sx as i32 - 1, sy as i32 - 20, old[3]);
    b.im.rect(sx as i32 + 2, sy as i32 - 22, 1, 4, old[4]);
    // the bowsprit still points at the land
    mast(&mut b.im, x1 - 16.0, near(x1 - 14.0) - 3.0, x1 + 15.0, near(x1) - 11.0, 1.5);
    b.im.ell(mx, my + 1.0, 5.0, 2.0, dark[2]);
    mast(&mut b.im, mx, my, mx + 0.6, my - 5.0, 2.3);
    let rope = rgb(0x8c7c64);
    let rail = |x: f32| near(x) as i32 - 3;
    for (x, y, tx) in [(mx + 6.0, 16.0, mx - 24.0), (mx + 6.0, 16.0, mx + 31.0), (mx + 5.0, 20.0, mx + 42.0)] {
        b.im.line(x as i32, y as i32, tx as i32, rail(tx), rope)
    }
    for k in 1..6 {
        let y = 16 + k * 11;
        let t = (y - 16) as f32 / (rail(mx + 31.0) - 16) as f32;
        b.im.line((mx + 6.0 + 25.0 * t) as i32, y, (mx + 5.0 + 37.0 * t) as i32, y, rope)
    }
    // a rag of sail on the yard
    for y in 0..32 {
        let half = 17.0 - y as f32 * 0.34 - (hash(y / 4, 1, 71) % 6) as f32;
        for x in 0..half.max(1.0) as i32 {
            if hash(x / 4, y / 5, 70) % 9 == 0 && y > 8 {
                continue;
            }
            let fold = ((x as f32 * 0.9 + y as f32 * 0.18).sin()) * 0.6;
            b.im.set(mx as i32 - 9 + x + y / 7, 33 + y + x / 4, tone(rgb(0xbcb096), 0.3 + fold - y as f32 * 0.02))
        }
    }

    // ---- her side
    for xi in x0 as i32..=x1 as i32 {
        let x = xi as f32;
        let (top, bot) = (near(x), low(x));
        for y in top as i32..=bot as i32 {
            let v = (y as f32 - top) / (foot as f32 - 2.0 - top);
            // the strakes follow her sheer, and close up towards the ends
            let s = v * 8.0;
            let (row, k) = (s as i32, s.fract());
            let broke = hole(x, y as f32);
            let rent = gash(x, y as f32);
            let lost = hash((xi + row * 9) / 15, row, 74) % 23 == 0 && row > 0 && row < 5;
            let c = if broke < 0.0 || rent < 0.0 || lost {
                // in the dark behind: ribs, and a little light on the near edge of them
                let rib = (xi + 3).rem_euclid(12);
                let deep = if broke < 0.0 { (-broke * 2.2).min(1.0) } else { 0.5 };
                if rib < 3 && !(broke < -0.35 && y > h - 30) {
                    tone(dark[2], [-0.2, -0.9, -1.8][rib as usize] - deep)
                } else {
                    mix(rgb(0x3a2e2a), rgb(0x1c181c), deep)
                }
            } else {
                let wet = ((v - 0.6) * 3.2).clamp(0.0, 1.0);
                let strip = (hf((xi + row * 23) / 37, row, 76) - 0.5) * 0.9 + (noise(x / 8.0, y as f32 / 2.5, 77) - 0.5) * 0.9;
                let paint = row == 1 && hash(xi / 4, 3, 78) % 5 > 1;
                let base = if paint { rgb(0x64807e) } else { mix(old[2], rgb(0x5e6450), wet * 0.75) };
                let seam = k > 0.84;
                let butt = (xi + row * 23) % 37 == 0;
                let edge = if broke < 0.1 || rent < 0.12 { 1.3 } else { 0.0 };
                let turn = -1.4 * (v - 0.35).max(0.0) - 1.6 * ((u(x) - 0.8).max(0.0) / 0.2);
                tone(
                    base,
                    0.55 + strip + turn + edge - seam as i32 as f32 * 1.6 + (k < 0.17) as i32 as f32 * 0.5
                        - butt as i32 as f32 * 1.2,
                )
            };
            b.im.set(xi, y, c)
        }
        // the cap of the near rail, with the gaps the sea has made in it
        let t = top as i32;
        if (0.53..0.63).contains(&u(x)) {
            if xi % 7 < 2 {
                b.im.rect(xi, t - 7, 1, 8, dark[3])
            }
        } else {
            b.im.rect(xi, t - 4, 1, 4, old[2]);
            b.im.set(xi, t - 4, old[4]);
            b.im.set(xi, t, dark[0])
        }
    }
    // stem post and stern post
    b.im.thick(x1 - 27.0, foot as f32 - 3.0, x1 + 1.0, near(x1) - 5.0, 1.8, old[1]);
    b.im.thick(x1 - 27.6, foot as f32 - 4.0, x1 + 0.3, near(x1) - 6.0, 0.7, old[3]);
    b.im.rect(x0 as i32 - 2, near(x0) as i32 - 4, 4, 33, old[1]);
    b.im.rect(x0 as i32 - 2, near(x0) as i32 - 4, 1, 33, old[3]);
    // planks torn outward round the way in, like teeth
    for (a, l) in [(-2.75f32, 9.0f32), (-2.2, 7.0), (-1.65, 10.0), (-1.05, 6.0), (-0.45, 9.0), (0.1, 6.0)] {
        let (px, py) = (hx + a.cos() * 18.5, hy + a.sin() * 21.5);
        let (qx, qy) = (px - a.cos() * l, py - a.sin() * l * 0.8);
        b.im.thick(px, py, qx, qy, 1.5, dark[0]);
        b.im.thick(px, py, qx, qy, 0.9, old[3]);
        b.im.set(qx as i32, qy as i32, old[4])
    }
    // her name was here
    let (nx, ny) = (mid(0.73) as i32, near(mid(0.76)) as i32 + 13);
    b.im.rect(nx, ny, 34, 8, tone(old[2], -1.1));
    b.im.rect(nx, ny, 34, 1, old[3]);
    for (i, x) in [3, 11, 21].into_iter().enumerate() {
        let c = tone(rgb(0xd0c090), -(i as f32) * 0.8);
        b.im.rect(nx + x, ny + 2, 1, 5, c);
        if i == 0 {
            // an M, and after it only where the paint used to be
            b.im.rect(nx + x + 4, ny + 2, 1, 5, c);
            b.im.set(nx + x + 1, ny + 3, c);
            b.im.set(nx + x + 2, ny + 4, c);
            b.im.set(nx + x + 3, ny + 3, c)
        }
    }
    // sand drifted against her, and blown in at the hole
    for x in x0 as i32 - 4..x1 as i32 - 10 {
        let n = noise(x as f32 / 13.0, 3.0, 81) * 7.0 + 1.5 - if (x as f32 - hx).abs() < 13.0 { 4.0 } else { 0.0 };
        for y in 0..n.max(1.5) as i32 {
            b.im.set(x, foot - y, tone(rgb(0xe2cc98), -0.4 + y as f32 * 0.12 - (hash(x, y, 82) % 3) as f32 * 0.25))
        }
    }
    // boards on the sand
    for (x, y, l, d) in [(dx - 27, foot - 3, 15, 1), (dx + 32, foot - 2, 19, -1), (dx + 25, foot - 5, 9, 1)] {
        b.im.thick(x as f32, y as f32, (x + l) as f32, (y + d) as f32, 1.6, dark[1]);
        b.im.thick(x as f32, y as f32 - 0.6, (x + l) as f32, (y + d) as f32 - 0.6, 0.8, old[3])
    }
    // weed and barnacles below the tide mark
    let g = ramp([0x5c8450u32, 0x54783c, 0x74743c, 0x5c6c5c][b.season]);
    for i in 0..260 {
        let x = x0 as i32 + 3 + (hash(i, 1, 79) % (x1 - x0 - 34.0) as u32) as i32;
        let y = foot - 5 - (hash(i, 2, 79) % 22 * (hash(i, 4, 79) % 22) / 22) as i32;
        if hole(x as f32, y as f32) < 0.12 {
            continue;
        }
        if i % 5 == 0 {
            b.im.over(x, y, rgb(0xd4ccb8));
            b.im.over(x + 1, y, rgb(0xa09480))
        } else {
            b.im.over(x, y, g[1 + i as usize % 3]);
            b.im.over(x, y + 1, g[1])
        }
    }
    let _ = lit;
}
