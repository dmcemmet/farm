//! The Quiet Acre: where the town keeps the people it has lost.
use super::*;

const STONE: [u32; 4] = [0xa8a298, 0x98948f, 0xb0a594, 0x8f9390];

/// A slab with a lit face, a dark side and a top seen a little from above. `shape` gives half its width at each height.
fn slab(im: &mut Img, cx: f32, foot: i32, h: i32, c: u32, seed: u32, shape: impl Fn(f32) -> f32) {
    let c = rgb(c);
    for k in 0..h {
        let half = shape(k as f32 / (h - 1) as f32);
        if half <= 0.0 {
            continue;
        }
        let y = foot - k;
        for x in (cx - half).round() as i32..=(cx + half + 2.0).round() as i32 {
            let side = x as f32 > cx + half;
            let grain = (hf(x, y, seed) - 0.5) * 0.7 + (noise(x as f32 / 4.0, y as f32 / 5.0, seed + 1) - 0.5) * 1.4;
            let l = if side { -1.9 } else { 0.5 - (x as f32 - cx) / half.max(1.0) * 0.4 + grain };
            im.set(x, y - side as i32, tone(c, l))
        }
        // the lit edge all the way round
        let above = shape((k + 1) as f32 / (h - 1) as f32);
        if k == h - 1 || above < half - 0.4 {
            for x in (cx - half).round() as i32..=(cx - above.max(0.0)).round() as i32 {
                im.set(x, y, tone(c, 1.5))
            }
            for x in (cx + above.max(0.0)).round() as i32..=(cx + half).round() as i32 {
                im.set(x, y, tone(c, 1.0))
            }
        }
        im.set((cx - half).round() as i32, y, tone(c, 1.3))
    }
}

fn cut(im: &mut Img, art: &[&str], x: i32, y: i32, c: u32) {
    for (j, row) in art.iter().enumerate() {
        for (i, k) in row.chars().enumerate() {
            if k == '#' {
                let (x, y) = (x + i as i32, y + j as i32);
                im.set(x, y, tone(rgb(c), -2.2));
                im.over(x + 1, y + 1, tone(rgb(c), 1.2))
            }
        }
    }
}
fn lines(im: &mut Img, cx: i32, y: i32, ws: &[i32], c: u32) {
    for (k, w) in ws.iter().enumerate() {
        im.rect(cx - w / 2, y + k as i32 * 2, *w, 1, tone(rgb(c), -1.7))
    }
}

/// One grave: the stone, and the long mound in front of it. Two tiles from head to foot.
fn grave(var: u32, season: usize, lit: bool) -> Img {
    let mut im = Img::new(28, 46);
    let g = rgb([0x74a44c, 0x5f9445, 0xa09848, 0xe4ecf6][season]);
    // turf over the mound, edged with kerb stones
    let small = matches!(var, 6 | 13);
    let (rx, top) = if small { (6.5, 35.0f32) } else { (9.5, 30.0) };
    for y in top as i32..45 {
        for x in 1..27 {
            let (dx, dy) = ((x as f32 + 0.5 - 13.5) / rx, (y as f32 + 0.5 - 38.0) / if small { 5.4 } else { 6.9 });
            if dx.powi(4) + dy.powi(4) <= 1.0 && y < 44 {
                let l = 0.8 - dx * 0.5 - dy * 1.2 + (hf(x, y / 2, 3 + var) - 0.5) * 1.2;
                im.set(x, y, tone(g, l * 0.8))
            }
        }
    }
    im.outline();
    let mut p = Img::new(28, 46);
    let c = STONE[var as usize % 4];
    let foot = if small { 35 } else { 32 };
    let round = |w: f32, from: f32| {
        move |u: f32| if u < from { w } else { w * (1.0 - ((u - from) / (1.0 - from + 0.04)).powi(2)).max(0.0).sqrt() }
    };
    match var {
        // Odile's: dressed stone, a moth over the name
        0 => {
            slab(&mut p, 13.0, foot, 4, 0x9c968e, 5, |_| 10.0);
            slab(&mut p, 13.0, foot - 4, 24, 0xc0b8a8, 7, round(8.0, 0.55));
            cut(&mut p, &["#.....#", "##.#.##", "#######", ".##.##.", "..#.#.."], 10, 11, 0xc0b8a8);
            lines(&mut p, 13, 18, &[11, 9, 11], 0xc0b8a8)
        }
        // a winding wheel, for the man who stayed at it
        1 => {
            slab(&mut p, 13.0, foot, 24, c, 9, |u| if u > 0.9 { 6.0 } else { 7.5 });
            for a in 0..24 {
                let a = a as f32 * TAU / 24.0;
                p.set((13.4 + a.cos() * 4.2) as i32, (15.4 + a.sin() * 4.2) as i32, tone(rgb(c), -2.2))
            }
            cut(&mut p, &["...#...", "...#...", "...#...", "#######", "...#...", "...#...", "...#..."], 10, 12, c);
            lines(&mut p, 13, 23, &[9, 7], c)
        }
        // a fiddle, and a name worn away
        2 => {
            slab(&mut p, 13.0, foot, 25, 0xb8a88c, 11, |u| if u < 0.6 { 7.5 } else { 7.5 - (u - 0.6) * 9.0 });
            cut(&mut p, &["..#..", "..#..", "..#..", ".###.", "##.##", ".###.", "##.##", "##.##", ".###."], 11, 11, 0xb8a88c)
        }
        // an anchor, for somebody who isn't under it
        3 => {
            slab(&mut p, 13.0, foot, 4, c, 5, |_| 7.0);
            let i = rgb(0x5c6670);
            p.rect(12, 8, 3, 22, i);
            p.rect(12, 8, 1, 22, tone(i, 1.4));
            p.rect(7, 12, 13, 2, tone(i, 0.5));
            for (x, y) in [
                (6, 22),
                (6, 23),
                (7, 24),
                (8, 25),
                (9, 26),
                (10, 27),
                (11, 28),
                (15, 28),
                (16, 27),
                (17, 26),
                (18, 25),
                (19, 24),
                (20, 23),
                (20, 22),
            ] {
                p.rect(x, y, 2, 2, i)
            }
            p.ell(13.5, 6.5, 2.6, 2.6, tone(i, 0.8));
            p.ell(13.5, 6.5, 1.1, 1.1, 0)
        }
        4 | 9 => {
            slab(&mut p, 13.0, foot, 23, c, 12 + var, |u| {
                if u < 0.5 {
                    7.0
                } else {
                    7.0 * (1.0 - ((u - 0.5) * 2.0).powf(1.7)).max(0.0) + 0.6
                }
            });
            cut(&mut p, &["..#..", ".###.", "##.##"], 11, 15, c);
            lines(&mut p, 13, 20, &[9, 9, 5], c)
        }
        5 | 12 => {
            // a ring cross on steps
            slab(&mut p, 13.0, foot, 4, c, 14, |_| 8.5);
            slab(&mut p, 13.0, foot - 4, 3, c, 15, |_| 6.0);
            let s = rgb(c);
            for y in 2..26 {
                for x in 3..25 {
                    let (dx, dy) = (x as f32 + 0.5 - 13.5, y as f32 + 0.5 - 10.5);
                    let (r, arm) =
                        (dx.hypot(dy), dx.abs() < 2.1 && (-8.5..16.0).contains(&dy) || dy.abs() < 2.1 && dx.abs() < 8.0);
                    if arm || (4.4..6.6).contains(&r) {
                        p.set(x, y, tone(s, 0.8 - dx * 0.12 - dy * 0.05 + (hf(x, y, 16) - 0.5) * 0.8 - !arm as i32 as f32))
                    }
                }
            }
            p.rect(13, 10, 1, 1, tone(s, -2.0));
            p.rect(13, 14, 1, 8, tone(s, -1.4))
        }
        // very small, for somebody very small
        6 => slab(&mut p, 13.0, foot, 13, 0xc4bca8, 18, round(5.5, 0.4)),
        // leaning, and nobody has the heart
        7 => {
            let mut q = Img::new(28, 46);
            slab(&mut q, 13.0, foot, 23, c, 20, round(7.0, 0.5));
            lines(&mut q, 13, 17, &[8, 6, 8], c);
            for y in 0..46 {
                for x in 0..28 {
                    let s = q.get(x, y);
                    if s != 0 {
                        p.set(x + (foot - y) / 7, y, s)
                    }
                }
            }
        }
        8 | 11 => {
            // two boards, nailed
            let w = if var == 11 { 0x8c7458 } else { 0xa08058 };
            beam(&mut p, 12, 8, 4, 24, w);
            beam(&mut p, 6, 13, 16, 4, w);
            p.rect(13, 14, 1, 1, rgb(0x3c3a40));
            if var == 11 {
                p.rect(7, 9, 13, 2, rgb(0x34485c));
                p.rect(10, 6, 7, 3, rgb(0x44607c));
                p.rect(10, 6, 7, 1, rgb(0x7894b0))
            }
        }
        10 => {
            // a mast, broken off
            slab(&mut p, 13.0, foot, 6, c, 21, |_| 7.0);
            slab(&mut p, 13.0, foot - 6, 19, c, 22, |u| if u > 0.86 { 2.0 } else { 4.0 - u * 1.2 })
        }
        13 => {
            slab(&mut p, 13.0, foot, 12, 0xb4a48c, 24, |u| if u > 0.85 { 4.5 } else { 6.0 });
            cut(&mut p, &["#...#", "#####", "#...#"], 11, 28, 0xb4a48c)
        }
        // nothing but four corner stones and short grass
        _ => {
            for (x, y) in [(4, 31), (20, 31), (3, 42), (21, 42)] {
                slab(&mut p, x as f32 + 1.0, y, 4, c, 25, |_| 1.5)
            }
        }
    }
    p.outline();
    im.blit(&p, 0, 0);
    // moss at the foot and lichen on the shoulders
    for i in 0..26 {
        let (x, y) = (4 + (hash(i, 1, 40 + var) % 20) as i32, 12 + (hash(i, 2, 40 + var) % 22) as i32);
        if p.on(x, y) && p.on(x + 1, y) && p.on(x, y - 1) && (y > foot - 6 || i % 5 == 0) {
            im.rect(x, y, 2, 1, rgb(if y > foot - 6 { 0x74904c } else { 0xc4b878 }))
        }
    }
    // somebody has been
    if season < 3 && var % 3 != 1 && var != 14 {
        for k in 0..5 {
            let (x, y) = (8 + k * 2 + (hash(k, 3, var) % 2) as i32, foot + 2 + (hash(k, 4, var) % 3) as i32);
            let c = [[0xf0e8e0u32, 0xe89aac, 0xf0cc60], [0xe06860, 0xf4ecd8, 0xe8a848], [0xd88838, 0xb85048, 0xe8c460]][season]
                [(k % 3) as usize];
            im.rect(x + 1, y + 2, 1, 3, rgb(0x4a7c3c));
            im.rect(x, y, 3, 2, rgb(c));
            im.set(x + 1, y, tone(rgb(c), 1.2));
            im.set(x + 1, y + 1, tone(rgb(c), -1.0))
        }
    }
    if var % 3 == 1 && var != 14 {
        // a candle in a red glass
        im.rect(18, foot + 1, 5, 7, rgb(0x2c2024));
        im.rect(19, foot + 2, 3, 5, rgb(if lit { 0xf07848 } else { 0x9c4440 }));
        im.rect(19, foot + 2, 1, 4, rgb(if lit { 0xffd890 } else { 0xc87468 }));
        im.rect(19, foot + 1, 3, 1, rgb(0xc8a050))
    }
    im
}

/// The roofed gate: four tiles across, the middle two open.
fn lychgate(lit: bool, season: usize) -> Img {
    let mut im = Img::new(76, 66);
    let wood = 0x8a6242;
    for x in [8, 60] {
        // a low wall carries each pair of posts
        for y in 0..14 {
            for i in 0..14 {
                let l = if y < 4 { 1.0 } else { 0.0 } + if (y - 4) % 5 == 4 || (i + y / 5 * 4) % 7 == 6 { -1.4 } else { 0.0 };
                im.set(x - 3 + i, 51 + y, tone(rgb(0x989088), l))
            }
        }
        beam(&mut im, x, 28, 3, 25, wood);
        beam(&mut im, x + 5, 28, 3, 27, wood)
    }
    im.thick(18.0, 40.0, 26.0, 31.0, 1.4, tone(rgb(wood), -0.4));
    im.thick(58.0, 40.0, 50.0, 31.0, 1.4, tone(rgb(wood), -0.8));
    beam(&mut im, 4, 27, 68, 5, 0x9c7250);
    // roof, from above
    for y in 0..24 {
        let ins = (24 - y) / 3;
        for x in 1 + ins..75 - ins {
            let (row, k) = (y / 5, y % 5);
            let j = (x + row % 2 * 3) % 7;
            let mut l = 0.8 - y as f32 * 0.06 + (hf((x + row % 2 * 3) / 7, row, 28) - 0.5) * 1.4;
            if k == 4 || j == 0 {
                l -= 1.4
            }
            if y < 2 {
                l = 1.6 - y as f32 * 1.6
            }
            let moss = noise(x as f32 / 7.0, y as f32 / 4.0, 29) > 0.68;
            let edge = 15 + (noise(x as f32 / 8.0, 2.0, 30) * 7.0) as i32;
            let c = match edge - y {
                _ if season != 3 => tone(rgb(if moss { 0x71864c } else { 0x6c645c }), l),
                2.. => rgb(if y < 2 { 0xffffff } else { 0xeaf0f9 }),
                1 => rgb(0xcfdcf0),
                0 => rgb(0xa8bce0),
                _ => tone(rgb(0x6c645c), l),
            };
            im.set(x, 5 + y, c)
        }
    }
    for x in 2..74 {
        im.set(x, 29, tone(rgb(0x4a3c34), -0.6))
    }
    // a little moth of iron on the ridge
    for (x, y) in [
        (33, 1),
        (34, 2),
        (35, 2),
        (36, 3),
        (37, 3),
        (38, 3),
        (39, 2),
        (40, 2),
        (41, 1),
        (34, 1),
        (40, 1),
        (37, 2),
        (37, 4),
        (36, 4),
        (38, 4),
    ] {
        im.set(x, y, rgb(0x54525c))
    }
    // a lamp under the beam
    im.rect(37, 32, 1, 3, rgb(0x34323a));
    im.rect(35, 35, 6, 8, rgb(0x34323a));
    im.rect(36, 36, 4, 6, rgb(if lit { 0xffd068 } else { 0xb8b08c }));
    im.rect(36, 36, 1, 5, rgb(if lit { 0xfffad0 } else { 0xe4dcbc }));
    im
}

/// A cloaked stone woman with a lantern in her hands, on two square steps.
fn keeper(lit: bool) -> Img {
    let mut im = Img::new(34, 62);
    let s = rgb(0xb6b2a8);
    // steps, each with its top seen from above
    for (x, y, w, top, h) in [(2, 48, 30, 5, 7), (6, 41, 22, 5, 8)] {
        let c = rgb(0x9c988f);
        for i in 0..w {
            for k in 0..top + h {
                let l = if k < top { 1.1 } else { 0.0 - (k == top + h - 1) as i32 as f32 } - (i == w - 1) as i32 as f32 * 0.9
                    + (hf(x + i, y + k, 51) - 0.5) * 0.6;
                im.set(x + i, y + k, tone(c, l))
            }
        }
        im.rect(x, y + top, w, 1, tone(c, 1.7))
    }
    im.rect(12, 50, 10, 1, tone(s, -1.8));
    let cloak = rgb(0x7f8b8c);
    // the cloak falls straight from the shoulders and spreads at the hem
    for y in 15..45 {
        let u = (y - 15) as f32 / 29.0;
        let half = if u < 0.12 { 4.5 + u * 22.0 } else { 7.1 + (u - 0.12) * 2.4 };
        for x in (17.0 - half).round() as i32..(17.0 + half).round() as i32 {
            let d = (x as f32 + 0.5 - 17.0) / half;
            let fold = match (d * 4.0 + 4.0) as i32 {
                1 | 6 if u > 0.3 => -0.8,
                3 | 4 if u > 0.2 => -0.4,
                _ => 0.0,
            };
            // the dress shows pale where the cloak hangs open
            let open = u > 0.25 && d.abs() < 0.16 + u * 0.16;
            let c = if open { s } else { cloak };
            im.set(x, y, tone(c, ((0.7 - d * 1.5 + fold) * 2.0).round() / 2.0))
        }
    }
    // hem in two shallow scallops
    for x in 9..25 {
        im.set(x, 44, tone(s, if x % 5 == 0 { -2.0 } else { -1.0 }))
    }
    // hood, and a quiet face looking down
    for y in 4..18 {
        let v = (y as f32 + 0.5 - 11.5) / 7.5;
        let half = 5.6 * (1.0 - v * v).max(0.0).sqrt() + (y > 13) as i32 as f32;
        for x in (17.0 - half).round() as i32..(17.0 + half).round() as i32 {
            im.set(x, y, tone(cloak, ((0.9 - (x as f32 + 0.5 - 17.0) / 5.6 * 1.4) * 2.0).round() / 2.0))
        }
    }
    im.ell(17.0, 12.4, 3.6, 4.6, tone(cloak, -2.2));
    im.ell(17.0, 13.0, 2.8, 3.8, tone(s, 1.6));
    im.rect(15, 13, 2, 1, tone(s, -1.2));
    im.rect(18, 13, 1, 1, tone(s, -1.2));
    im.rect(16, 15, 2, 1, tone(s, -0.6));
    // sleeves meet over the ring of the lantern
    for k in 0..5 {
        im.rect(10 + k, 23 + k, 5, 3, tone(cloak, if k == 0 { 1.8 } else { 1.2 }));
        im.rect(19 - k, 23 + k, 5, 3, tone(cloak, 0.3));
        im.set(10 + k, 26 + k, tone(cloak, -1.8));
        im.set(23 - k, 26 + k, tone(cloak, -2.2))
    }
    im.rect(15, 27, 4, 2, tone(s, 2.0));
    let iron = rgb(0x46444c);
    im.rect(16, 29, 2, 1, iron);
    im.rect(14, 30, 6, 1, iron);
    im.rect(13, 31, 8, 8, iron);
    im.rect(14, 32, 6, 5, rgb(if lit { 0xffc860 } else { 0xb4a47c }));
    im.rect(16, 33, 2, 4, rgb(if lit { 0xfff6c8 } else { 0xe4dcc0 }));
    im.rect(14, 38, 6, 1, tone(iron, -1.0));
    for (x, y) in [(3, 58), (5, 57), (27, 58), (8, 48), (23, 47), (9, 40)] {
        im.rect(x, y, 3, 1, rgb(0x74904c));
        im.set(x + 1, y - 1, rgb(0x90a85c))
    }
    im
}

/// The Quills' vault, half into the bank.
fn crypt(season: usize) -> Img {
    let mut im = Img::new(56, 66);
    let s = rgb(0xaca598);
    let stone = |x: i32, y: i32| {
        let row = y / 6;
        let joint = y % 6 == 5 || (x + row % 2 * 5) % 11 == 10;
        (hf((x + row % 2 * 5) / 11, row, 31) - 0.5) * 0.9 - joint as i32 as f32 * 1.4
    };
    for y in 26..64 {
        for x in 5..51 {
            im.set(x, y, tone(s, stone(x, y) + 0.2 - (x - 28) as f32 * 0.015))
        }
    }
    // roof from above, slabs of slate, and a gable to the front
    for y in 0..18 {
        let ins = (18 - y) / 4;
        for x in 2 + ins..54 - ins {
            let l = 0.9 - y as f32 * 0.07 - ((y % 6 == 5) as i32 + ((x + y / 6 * 5) % 12 == 0) as i32) as f32 * 1.2;
            let deep = 12 + (noise(x as f32 / 7.0, 1.0, 34) * 5.0) as i32;
            im.set(
                x,
                8 + y,
                match deep - y {
                    _ if season != 3 => tone(rgb(0x747474), l),
                    1.. => rgb(if y == 0 { 0xffffff } else { 0xecf2fc }),
                    0 => rgb(0xa8bce0),
                    _ => tone(rgb(0x747474), l),
                },
            )
        }
    }
    for y in 0..18 {
        let half = y as f32 * 1.35;
        for x in (28.0 - half) as i32..=(27.0 + half) as i32 {
            let edge = (x as f32 + 0.5 - 28.0).abs() > half - 3.0;
            im.set(
                x,
                8 + y,
                tone(
                    s,
                    if edge {
                        if x < 28 {
                            1.3
                        } else {
                            0.2
                        }
                    } else {
                        -0.5
                    },
                ),
            )
        }
    }
    if season == 3 {
        for y in 0..18 {
            let half = y as f32 * 1.35;
            for x in [(28.0 - half) as i32, (27.0 + half) as i32] {
                im.rect(x - 1, 8 + y, 3, 1, rgb(0xf4f8ff));
                im.rect(x - 1, 9 + y, 3, 1, rgb(0xc0d0ec))
            }
        }
    }
    im.rect(2, 26, 52, 3, tone(s, 1.0));
    im.rect(2, 28, 52, 1, tone(s, -1.4));
    cut(&mut im, &["..#...#..", ".###.###.", ".#######.", "..#####..", "...###..."], 24, 17, 0x8c867c);
    // pillars and a bronze door
    for x in [8, 43] {
        for (i, l) in [0.4f32, 1.2, 0.6, 0.0, -1.0].iter().enumerate() {
            im.rect(x + i as i32, 30, 1, 31, tone(s, *l))
        }
        im.rect(x - 1, 29, 7, 2, tone(s, 1.0));
        im.rect(x - 1, 60, 7, 4, tone(s, -0.6))
    }
    im.rect(18, 34, 20, 30, tone(s, -2.0));
    im.rect(19, 35, 18, 29, rgb(0x54705f));
    for x in 19..37 {
        im.set(x, 35, rgb(0x34463c));
        if (x - 19) % 9 == 8 {
            im.rect(x, 35, 1, 29, rgb(0x2c3c34))
        }
    }
    for x in [20, 29] {
        for y in [38, 50] {
            im.rect(x, y, 7, 10, rgb(0x44604f));
            im.rect(x, y, 7, 1, rgb(0x2f4338));
            im.rect(x, y + 9, 7, 1, rgb(0x7c9c84))
        }
    }
    im.rect(25, 49, 2, 3, rgb(0xb89c50));
    im.rect(29, 49, 2, 3, rgb(0xb89c50));
    im.rect(14, 62, 28, 3, tone(s, 0.8));
    im.rect(14, 64, 28, 1, tone(s, -1.6));
    // ivy over one shoulder
    let g = ramp([0x5a9848u32, 0x46863f, 0xa86c38, 0x6c7c64][season]);
    for i in 0..150 {
        let (x, y) = (3 + (hash(i, 1, 33) % 18) as i32, 12 + (hash(i, 2, 33) % 46) as i32);
        if x < 20 - (y - 12) / 4 && (season != 3 || i % 3 == 0) {
            im.over(x, y, g[1 + (i % 3) as usize]);
            im.over(x + 1, y, g[2]);
            im.over(x, y + 1, g[0])
        }
    }
    im
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let snowy = a.season == 3;
    let im = match a.kind {
        "grave" => {
            let mut im = grave(a.var, a.season, a.lit);
            if snowy {
                snow(&mut im, 3)
            }
            return Some(im);
        }
        "lychgate" => lychgate(a.lit, a.season),
        "keeper" => keeper(a.lit),
        "crypt" => crypt(a.season),
        _ => return None,
    };
    Some(finish(im, snowy))
}
