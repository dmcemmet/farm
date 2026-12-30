//! What stands about the mouth of the mine.
use super::*;

/// Rough stones fitted together: how light pixel (x, y) is, with the joints dark.
fn fieldstone(x: i32, y: i32, seed: u32) -> f32 {
    let (gx, gy) = (x.div_euclid(9), y.div_euclid(7));
    let (mut a, mut b, mut near) = (99.0f32, 99.0f32, (0.0, 0.0, 0.0));
    for j in gy - 1..=gy + 1 {
        for i in gx - 1..=gx + 1 {
            let px = i as f32 * 9.0 + 1.5 + hf(i, j, seed) * 6.0;
            let py = j as f32 * 7.0 + 1.5 + hf(i, j, seed + 1) * 4.0;
            let (dx, dy) = (x as f32 - px, (y as f32 - py) * 1.25);
            let d = dx.hypot(dy);
            if d < a {
                b = a;
                a = d;
                near = (dx, dy, hf(i, j, seed + 2) - 0.5)
            } else if d < b {
                b = d
            }
        }
    }
    if b - a < 1.3 {
        -2.2
    } else {
        ((near.2 * 1.4 - near.0 * 0.12 - near.1 * 0.2) * 1.8).round() / 1.8
    }
}

/// Lumps thrown in a heap, `w` across the bottom row.
fn heap(im: &mut Img, cx: f32, foot: f32, w: f32, rows: i32, cols: &[u32], seed: i32) {
    for k in (0..rows).rev() {
        let n = ((w - k as f32 * 9.0) / 7.0).round().max(1.0) as i32;
        for i in 0..n {
            let r = 3.6 + hf(i, k, seed as u32) * 1.4;
            let x = cx + (i as f32 - (n - 1) as f32 / 2.0) * 7.0 + (hf(i, k, seed as u32 + 1) - 0.5) * 3.0;
            let y = foot - 3.4 - k as f32 * 5.0 + (hf(i, k, seed as u32 + 2) - 0.5) * 2.0;
            let mut p = Img::new(im.w, im.h);
            let c = rgb(0x8a8488);
            p.poly(
                &[
                    (x - r, y + 1.0),
                    (x - r * 0.7, y - r * 0.7),
                    (x + r * 0.2, y - r),
                    (x + r, y - r * 0.3),
                    (x + r * 0.8, y + r * 0.7),
                    (x - r * 0.5, y + r * 0.8),
                ],
                tone(c, -0.6),
            );
            p.poly(
                &[(x - r * 0.8, y), (x - r * 0.6, y - r * 0.7), (x + r * 0.2, y - r), (x + r * 0.4, y - r * 0.2)],
                tone(c, 0.9),
            );
            // a seam of something better in some of them
            let ore = cols[hash(i, k, seed as u32 + 3) as usize % cols.len()];
            if ore != 0 {
                p.rect(x as i32 - 1, y as i32 - 1, 2, 2, rgb(ore));
                p.set(x as i32 - 1, y as i32 - 1, tone(rgb(ore), 1.6));
                p.set(x as i32 + 2, y as i32 + 1, rgb(ore))
            }
            p.outline();
            im.blit(&p, 0, 0)
        }
    }
}

fn pick(im: &mut Img, x: i32, y: i32) {
    let (wood, iron) = (rgb(0xa06c40), rgb(0x8c949e));
    im.rect(x, y, 2, 17, wood);
    im.rect(x, y, 1, 17, tone(wood, 1.0));
    for i in -6i32..8 {
        let d = (i as f32 - 0.5).abs();
        im.rect(x + i, y + 1 + (d * d / 14.0) as i32, 1, 2, tone(iron, if i < 0 { 0.9 } else { -0.4 }))
    }
}

/// The way in: a dressed stone mouth, heavy timbers and a shingled porch. `open` once somebody has found the key.
fn portal(open: bool, lit: bool) -> Img {
    let mut im = Img::new(98, 98);
    let stone = rgb(0x948c84);
    im.blob(
        &[(6.0, 97.0), (4.0, 62.0), (12.0, 38.0), (32.0, 26.0), (66.0, 26.0), (86.0, 38.0), (94.0, 62.0), (92.0, 97.0)],
        stone,
    );
    for y in 0..98 {
        for x in 0..98 {
            if im.on(x, y) {
                let side = (x as f32 - 49.0) / 70.0;
                im.set(x, y, tone(stone, fieldstone(x, y, 5) - side + (50 - y) as f32 / 90.0));
                // moss where the wet runs down
                if noise(x as f32 / 6.0, y as f32 / 9.0, 12) > 0.7 && y > 40 {
                    im.set(x, y, mix(im.get(x, y), rgb(0x6c8448), 0.55))
                }
            }
        }
    }
    // the tunnel, propped every few yards until the light gives out
    im.rect(31, 50, 36, 48, rgb(0x120e14));
    for (k, (x, y, w, h)) in [(33, 53, 32, 42), (37, 57, 24, 32), (40, 60, 18, 24)].into_iter().enumerate() {
        let c = tone(rgb(0x7c5638), -1.6 - k as f32 * 1.1);
        im.rect(x, y, w, 3, c);
        im.rect(x, y, 3, h, c);
        im.rect(x + w - 3, y, 3, h, tone(c, -0.5));
        im.rect(x, y, w, 1, tone(c, 0.7));
        im.rect(x, y + h, w, 1, tone(rgb(0x4a4038), -1.0 - k as f32 * 0.8))
    }
    for k in 0..14 {
        // the tramway runs in out of sight
        let (y, s) = (97 - k, 6.0 - k as f32 * 0.2);
        im.rect(33, y, 32, 1, tone(rgb(0x5c4c40), -0.4 - k as f32 * 0.22));
        if k % 4 < 2 {
            im.rect((48.0 - s - 2.0) as i32, y, (s * 2.0 + 5.0) as i32, 1, tone(rgb(0x7a573c), -0.4 - k as f32 * 0.2))
        }
        for q in [48.0 - s, 48.0 + s] {
            im.set(q as i32, y, tone(rgb(0xa4a4ac), 0.4 - k as f32 * 0.25))
        }
    }
    if open {
        // something down there has a light of its own
        for (x, y, c) in [(42, 78, 0x6cc4c0u32), (54, 74, 0x8cd8b0), (45, 69, 0x5cacb4)] {
            im.rect(x, y - 3, 1, 3, rgb(c));
            im.rect(x + 1, y - 2, 1, 2, tone(rgb(c), -1.0));
            im.rect(x - 1, y - 1, 1, 1, tone(rgb(c), 1.4))
        }
    }
    let iron = rgb(0x5c6068);
    let bars = |im: &mut Img, x: i32, w: i32, step: i32| {
        for i in (0..w).step_by(step as usize) {
            im.rect(x + i, 54, 1, 43, tone(iron, 0.9));
            im.rect(x + i + 1, 54, 1, 43, tone(iron, -1.2))
        }
        for y in [57, 74, 92] {
            im.rect(x, y, w, 2, iron);
            im.rect(x, y, w, 1, tone(iron, 1.0))
        }
    };
    if open {
        bars(&mut im, 33, 5, 3);
        bars(&mut im, 60, 5, 3)
    } else {
        bars(&mut im, 33, 32, 5);
        for k in 0..6 {
            im.rect(44 + k * 2, 71 + (k * (5 - k)) / 3, 2, 1, [rgb(0xb8bcc4), rgb(0x74787f)][k as usize % 2])
        }
        im.rect(46, 75, 6, 5, rgb(0xb8903c));
        im.rect(46, 75, 6, 1, rgb(0xecca78));
        im.rect(48, 77, 1, 2, rgb(0x2c2018))
    }
    // the front set: two trunks and a lintel, wedged and bolted
    let wood = 0x8c6040;
    beam(&mut im, 26, 48, 7, 49, wood);
    beam(&mut im, 65, 48, 7, 49, wood);
    im.thick(33.0, 60.0, 40.0, 52.0, 1.6, tone(rgb(wood), -0.5));
    im.thick(65.0, 60.0, 58.0, 52.0, 1.6, tone(rgb(wood), -0.9));
    beam(&mut im, 19, 43, 60, 8, 0x9c6e48);
    for x in [28, 68] {
        im.rect(x, 46, 2, 2, rgb(0x44424c));
        im.set(x, 46, rgb(0xa4a8b0))
    }
    for x in 20..78 {
        im.set(x, 43, tone(rgb(0x4c3626), 0.0));
        im.set(x, 44, tone(im.get(x, 44), -1.2))
    }
    // porch roof, from above
    let shake = rgb(0x786450);
    for y in 0..20 {
        let ins = 10 - y / 2;
        for x in 12 + ins..86 - ins {
            let (row, k) = (y / 5, y % 5);
            let j = (x + row % 2 * 3) % 7;
            let mut l = 0.9 - y as f32 * 0.07 + (hf((x + row % 2 * 3) / 7, row, 8) - 0.5) * 1.5;
            if k == 4 || j == 0 {
                l -= 1.5
            }
            if y == 0 {
                l = 1.9
            }
            im.set(x, 24 + y, tone(shake, l))
        }
    }
    for (x, y) in [(20, 38), (21, 38), (22, 39), (74, 32), (75, 33), (76, 33), (30, 27), (31, 27), (58, 42), (59, 42)] {
        im.set(x, y, rgb(0x7c9450));
        im.set(x, y + 1, rgb(0x5c7440))
    }
    // the sign on the ridge
    let mut s = Img::new(98, 98);
    for x in [36, 60] {
        s.rect(x, 18, 2, 9, rgb(0x5c4030))
    }
    s.rect(31, 2, 36, 18, rgb(0x6c4c34));
    for y in 2..20 {
        for x in 31..67 {
            let l = if (y - 2) % 6 == 5 { -1.5 } else { (noise(x as f32 / 6.0, y as f32, 9) - 0.5) * 1.6 };
            s.set(x, y, tone(rgb(0x8c6444), l))
        }
    }
    s.rect(31, 2, 36, 1, rgb(0xc89868));
    for d in [-1.0f32, 1.0] {
        s.thick(49.0 - d * 7.0, 17.0, 49.0 + d * 6.0, 6.0, 0.9, rgb(0xe0bc84));
        for i in -4i32..5 {
            // a pick's head lies across the end of its shaft
            let (x, y) = (49.0 + d * (6.0 + i as f32 * 0.75), 6.4 + i as f32 * 0.75 + (i * i) as f32 * 0.09 - 0.8);
            s.rect(x as i32, y as i32, 2, 2, rgb(0xe4e8ec))
        }
    }
    for (x, y) in [(33, 4), (64, 4), (33, 17), (64, 17)] {
        s.set(x, y, rgb(0x3c3a42))
    }
    s.outline();
    im.blit(&s, 0, 0);
    for x in [20, 73] {
        im.rect(x + 1, 52, 3, 1, rgb(0x3c3a42));
        im.rect(x, 53, 5, 8, rgb(0x34323a));
        im.rect(x + 1, 54, 3, 6, rgb(if lit { 0xffd468 } else { 0xb8b08c }));
        im.rect(x + 1, 54, 1, 5, rgb(if lit { 0xfffbd8 } else { 0xe4dcbc }))
    }
    im
}

/// The winding frame over the old shaft. The wheel turns with the frame.
fn headframe(f: u8) -> Img {
    let mut im = Img::new(62, 104);
    let (wood, dark) = (0x94683f, rgb(0x6c4a32));
    // far legs first
    for (a, b) in [(17.0, 25.0), (44.0, 36.0)] {
        im.thick(a, 84.0, b, 30.0, 1.7, dark)
    }
    im.thick(18.0, 66.0, 42.0, 66.0, 1.4, dark);
    // the shaft: a timber collar round the dark
    im.poly(&[(15.0, 82.0), (47.0, 82.0), (51.0, 98.0), (11.0, 98.0)], rgb(0x9c7048));
    im.poly(&[(19.0, 85.0), (43.0, 85.0), (46.0, 95.0), (16.0, 95.0)], rgb(0x140f14));
    im.poly(&[(19.0, 85.0), (43.0, 85.0), (43.6, 87.0), (18.4, 87.0)], rgb(0x4a3426));
    im.rect(11, 98, 40, 3, tone(rgb(0x9c7048), -1.4));
    for x in (14..50).step_by(6) {
        im.rect(x, 96, 1, 5, tone(rgb(0x9c7048), -2.2))
    }
    // the bucket on its rope
    im.rect(30, 24, 1, 46, rgb(0xd0b88c));
    im.rect(31, 24, 1, 46, rgb(0x8c744c));
    im.line(27, 74, 30, 69, rgb(0x54545e));
    im.line(34, 74, 31, 69, rgb(0x54545e));
    im.poly(&[(26.0, 74.0), (36.0, 74.0), (34.6, 84.0), (27.4, 84.0)], rgb(0x7a5a40));
    im.rect(26, 76, 10, 1, rgb(0x9ca0a8));
    im.rect(27, 81, 8, 1, rgb(0x9ca0a8));
    im.ell(31.0, 74.0, 5.0, 1.8, rgb(0xb08c60));
    im.ell(31.0, 74.2, 3.8, 1.1, rgb(0x3c2c24));
    // near legs, spread, and their braces
    for (a, b, l) in [(5.0, 20.0, 0.3), (57.0, 42.0, -0.6)] {
        im.thick(a, 101.0, b, 28.0, 2.2, tone(rgb(wood), l));
        im.thick(a - 1.0, 101.0, b - 1.0, 28.0, 0.7, tone(rgb(wood), l + 1.2))
    }
    im.thick(11.0, 70.0, 47.0, 46.0, 1.3, tone(rgb(wood), -0.4));
    im.thick(51.0, 70.0, 15.0, 46.0, 1.3, tone(rgb(wood), -0.8));
    beam(&mut im, 12, 44, 38, 4, wood);
    beam(&mut im, 14, 26, 34, 5, 0xa8784c);
    for x in [16, 45] {
        im.rect(x, 28, 1, 1, rgb(0x3c3a42))
    }
    // the wheel, in its bearings
    let (cx, cy, r) = (31.0f32, 15.0f32, 12.5f32);
    for y in 0..30 {
        for x in 14..48 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let d = dx.hypot(dy);
            if d < r && d > r - 2.8 {
                im.set(x, y, tone(rgb(0x707680), if d > r - 1.0 { 1.0 - (dx + dy) * 0.08 } else { -1.0 }))
            }
        }
    }
    for k in 0..6 {
        let a = (k as f32 + f as f32 / 4.0) * PI / 3.0;
        im.thick(cx, cy, cx + a.cos() * 10.0, cy + a.sin() * 10.0, 0.6, rgb(0x868c96))
    }
    im.ell(cx, cy, 2.6, 2.6, rgb(0x4c5058));
    im.set(30, 14, rgb(0xb8bec8));
    im.poly(&[(27.0, 27.0), (35.0, 27.0), (32.4, 16.0), (29.6, 16.0)], tone(rgb(wood), -0.6));
    im.rect(30, 15, 2, 2, rgb(0xb8bec8));
    im
}

/// Out of the mine and round to where the carts are tipped: seven tiles by four, flat on the ground.
fn tramway() -> Img {
    let mut im = Img::new(112, 64);
    let at = |s: f32| -> (f32, f32, f32) {
        // down, a quarter turn, and away left
        let (x, r) = (103.5, 26.0);
        let turn = r * PI / 2.0;
        if s < 18.0 {
            (x, s, 0.0)
        } else if s < 18.0 + turn {
            let a = (s - 18.0) / r;
            (x - r + a.cos() * r, 18.0 + a.sin() * r, a)
        } else {
            (x - r - (s - 18.0 - turn), 18.0 + r, PI / 2.0)
        }
    };
    let long = 18.0 + 26.0 * PI / 2.0 + 74.0;
    let mut s = 3.0;
    while s < long {
        let (x, y, a) = at(s);
        let (c, d) = (a.cos(), a.sin());
        let wood = tone(rgb(0x7c5a3e), (hf(s as i32, 1, 3) - 0.5) * 1.2);
        im.thick(x - c * 7.0 + 0.4, y - d * 7.0 + 1.0, x + c * 7.0 + 0.4, y + d * 7.0 + 1.0, 1.7, tone(wood, -1.6));
        im.thick(x - c * 7.0, y - d * 7.0, x + c * 7.0, y + d * 7.0, 1.4, wood);
        s += 7.0
    }
    for (o, k) in [(-4.0f32, 0), (4.0, 0), (-4.0, 1), (4.0, 1)] {
        let mut s = 0.0;
        while s < long {
            let (x, y, a) = at(s);
            let (px, py) = ((x + a.cos() * o) as i32, (y + a.sin() * o) as i32);
            if k == 0 {
                im.set(px + 1, py + 1, rgb(0x3c3a40));
                im.set(px, py + 1, rgb(0x5c5c64))
            } else {
                im.set(px, py, rgb(if (s as i32) % 13 < 3 { 0xd8dce0 } else { 0xa0a4ac }))
            }
            s += 0.5
        }
    }
    // the end of the line
    beam(&mut im, 1, 33, 4, 20, 0x8c6040);
    im.rect(1, 53, 4, 1, rgb(0x2c2420));
    im
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let snowy = a.season == 3;
    let mut im;
    match a.kind {
        "mine_gate" => im = portal(a.var > 0, a.lit),
        "headframe" => im = headframe(a.frame),
        "tramway" => return Some(tramway()),
        // picks, a shovel, and hats with a lamp on them
        "pickrack" => {
            im = Img::new(40, 40);
            beam(&mut im, 3, 12, 3, 27, 0x7c5638);
            beam(&mut im, 34, 12, 3, 27, 0x7c5638);
            beam(&mut im, 1, 28, 38, 3, 0x94683f);
            pick(&mut im, 10, 19);
            pick(&mut im, 26, 20);
            im.rect(18, 14, 2, 17, rgb(0xb07c4c));
            im.rect(18, 14, 1, 17, rgb(0xd4a470));
            im.rect(16, 29, 6, 7, rgb(0x8c949e));
            im.rect(16, 29, 2, 6, rgb(0xc4ccd4));
            im.rect(17, 36, 4, 1, rgb(0x5c646e));
            beam(&mut im, 1, 11, 38, 4, 0xa8784c);
            for x in [9.0f32, 27.0] {
                im.ell_with(x, 9.0, 5.4, 5.0, |dx, dy, _, _| {
                    if dy > 0.3 {
                        0
                    } else {
                        tone(rgb(0xcc9c3c), ((0.4 - dx - dy * 1.2) * 1.6).round() / 1.6)
                    }
                });
                im.rect(x as i32 - 6, 10, 12, 1, rgb(0x9c7430));
                im.rect(x as i32 - 1, 6, 3, 3, rgb(0xfff0b8));
                im.set(x as i32, 7, rgb(0xffffff))
            }
        }
        // a bay of what was worth bringing up
        "orebay" => {
            im = Img::new(44, 38);
            beam(&mut im, 3, 8, 38, 4, 0x8c6040);
            beam(&mut im, 3, 12, 38, 4, 0x7c5638);
            for x in [2, 39] {
                beam(&mut im, x, 6, 3, 26, 0x9c6e48)
            }
            heap(&mut im, 22.0, 34.0, 34.0, 4, &[0xc87840, 0xc87840, 0xb8c0c8, 0xe0b448, 0], 3);
            beam(&mut im, 1, 31, 42, 5, 0xa8784c);
            im.rect(1, 36, 42, 1, rgb(0x3c2c20))
        }
        // and one of what was not
        "spoil" => {
            im = Img::new(52, 34);
            heap(&mut im, 26.0, 33.0, 46.0, 4, &[0], 9);
            return Some(finish(im, snowy));
        }
        _ => return None,
    }
    Some(finish(im, snowy))
}
