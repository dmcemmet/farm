//! Ladder Hill: dry-stone terraces, the steps between them, and rows of vines through the year.
use super::*;

const STONE: u32 = 0xaca490;

/// One wall of fitted stones, `h` high, with flat stones along the top of it.
fn courses(im: &mut Img, x0: i32, y0: i32, w: i32, h: i32, seed: u32) {
    let (mut y, mut row) = (y0 + 4, 0);
    while y < y0 + h {
        let hh = 4 + (hash(row, 1, seed) % 2) as i32;
        let mut x = x0 - (hash(row, 2, seed) % 6) as i32;
        while x < x0 + w {
            let ww = 6 + (hash(x, row, seed) % 6) as i32;
            let c = mix(rgb(STONE), rgb([0x9c9c94, 0xb8a888, 0x90907c][hash(x, row, seed + 1) as usize % 3]), 0.5);
            for j in 0..hh.min(y0 + h - y) {
                for i in 0..ww {
                    if x + i < x0 || x + i >= x0 + w {
                        continue;
                    }
                    let edge = i == ww - 1 || j == hh - 1;
                    let l = if edge {
                        -2.2
                    } else if j == 0 {
                        0.9
                    } else if i == 0 {
                        0.5
                    } else {
                        (hf(x + i, y + j, seed + 2) - 0.5) * 0.7
                    } - (y + j - y0) as f32 / h as f32 * 0.8;
                    im.set(x + i, y + j, tone(c, l))
                }
            }
            x += ww
        }
        y += hh;
        row += 1
    }
    let mut x = x0;
    while x < x0 + w {
        let ww = (9 + (hash(x, 5, seed) % 6) as i32).min(x0 + w - x);
        let c = tone(rgb(0xbcb49c), (hf(x, 6, seed) - 0.5) * 0.8);
        im.rect(x, y0, ww, 4, c);
        im.rect(x, y0, ww, 1, tone(c, 1.0));
        im.rect(x, y0 + 3, ww, 1, tone(c, -1.8));
        im.rect(x + ww - 1, y0 + 1, 1, 3, tone(c, -1.5));
        x += ww
    }
}

/// A terrace wall, as many tiles wide as `var` says.
fn terrace(var: u32, season: usize) -> Img {
    let (w, h) = (var as i32 * 16, 26);
    let mut im = Img::new(w, h);
    courses(&mut im, 0, 5, w, h - 5, 901 + var);
    let grass = rgb([0x68a850, 0x5c9c48, 0xa8984c, 0xd8e4ec][season]);
    for x in 0..w {
        // turf hangs over the edge, and moss sits in the joints
        let n = (noise(x as f32 / 3.0, var as f32, 905) * 7.0) as i32 - 1;
        for k in 0..n {
            im.set(x, 5 + k, tone(grass, 0.6 - k as f32 * 0.5))
        }
        if hash(x, 7, 906) % 5 == 0 {
            im.rect(x, 2 + (hash(x, 8, 906) % 3) as i32, 1, 4, tone(grass, 0.2))
        }
        for y in 11..h {
            if season < 3 && noise(x as f32 / 5.0, y as f32 / 4.0, 907 + var) > 0.74 {
                im.set(x, y, mix(im.get(x, y), rgb(0x7c9450), 0.55))
            }
        }
        if season == 3 {
            im.rect(x, 4, 1, 3 + (noise(x as f32 / 4.0, 1.0, 908) * 3.0) as i32, rgb(0xf0f4fa));
            im.set(x, 7 + (noise(x as f32 / 4.0, 1.0, 908) * 3.0) as i32, rgb(0xc4d2e8))
        }
        im.set(x, h - 1, tone(im.get(x, h - 1), -1.4))
    }
    // wall flowers, in the years between spring and the frost
    if season < 2 {
        for k in 0..var as i32 * 2 {
            let (x, y) = ((hash(k, 3, 909 + var) % w as u32) as i32, 10 + (hash(k, 4, 909) % 10) as i32);
            let c = rgb(if season == 0 { 0xf4d878 } else { 0xf09c9c });
            im.rect(x, y + 1, 3, 1, rgb(0x6c9c54));
            im.set(x, y, c);
            im.set(x + 2, y, tone(c, 0.7));
            im.set(x + 1, y - 1, c)
        }
    }
    im
}

/// Three tiles of steps up through a wall: worn in the middle.
fn steps(season: usize) -> Img {
    let (w, h) = (48, 26);
    let mut im = Img::new(w, h);
    for k in 0..5 {
        let y = 1 + k * 5;
        for x in 2..w - 2 {
            let worn = 1.0 - ((x - w / 2) as f32 / 15.0).abs().min(1.0);
            let c = tone(rgb(0xc0b8a4), (hf(x / 11 + k, k, 911) - 0.5) * 0.9 + worn * 0.7);
            im.rect(x, y, 1, 3, if (x + k * 5) % 14 == 0 { tone(c, -1.3) } else { c });
            im.set(x, y, tone(c, 0.7));
            im.rect(x, y + 3, 1, 2, tone(c, -2.0 + worn * 0.4));
            if season == 3 && !(15..33).contains(&x) {
                im.rect(x, y, 1, 2, rgb(0xeaf0f8));
            }
        }
    }
    for x in [0, w - 5] {
        courses(&mut im, x, 0, 5, h, 912 + x as u32)
    }
    im
}

/// Vine leaves: a large one, one turned the other way, and two small. Light falls from the upper left, and the stalk side
/// is darkest. `h` to `d` are light to dark, `v` a vein.
const LEAVES: [&[&str]; 4] = [
    &[".hh.h..", "hlvhlm.", "hlmvlmd", ".lmvmmd", "lmvmmd.", ".mmdmd.", "...d..."],
    &["..h.hh.", ".hlhvlm", "hlmvlmd", "hmmvmd.", ".mmmvmd", ".dmdmd.", "...d..."],
    &[".hh..", "hlvm.", "lmvmd", ".mmd.", "..d.."],
    &["..hh.", ".hvlm", "hlvmd", ".mmd.", "..d.."],
];
/// Leaves laid over each other like slates, the upper ones on top. `inside` says how much room there is at a place, nought
/// or less for none, and `paint` gives each leaf its colour and how brightly it is lit.
fn leafage(im: &mut Img, seed: u32, small: bool, inside: impl Fn(i32, i32) -> f32, paint: impl Fn(i32, i32, u32) -> (u32, f32)) {
    let (sx, sy) = if small { (4, 3) } else { (6, 4) };
    // the dark between them
    for y in 0..im.h {
        for x in 0..im.w {
            if inside(x, y) > 0.9 {
                im.set(x, y, tone(paint(x, y, 0).0, -2.6))
            }
        }
    }
    for row in (0..im.h / sy).rev() {
        for col in -1..im.w / sx + 1 {
            let n = hash(col, row, seed);
            let x = col * sx + (row % 2) * sx / 2 + (n % 3) as i32 - 1;
            let y = row * sy + (n / 3 % 3) as i32 - 1;
            // a few are missing, and you see between the rest
            if inside(x, y) <= 0.0 || n / 9 % 9 == 0 {
                continue;
            }
            let (c, l) = paint(x, y, n / 81);
            let form = LEAVES[(n / 81 % 2) as usize + if small || n / 162 % 4 == 0 { 2 } else { 0 }];
            let half = form.len() as i32 / 2;
            // its shadow on those below is what tells one from the next
            for (j, r) in form.iter().enumerate() {
                for (i, _) in r.chars().enumerate().filter(|q| q.1 != '.') {
                    let (px, py) = (x + i as i32 - half + 1, y + j as i32 - half + 1);
                    if im.on(px, py) {
                        im.set(px, py, tone(c, l - 2.9))
                    }
                }
            }
            for (j, r) in form.iter().enumerate() {
                for (i, ch) in r.chars().enumerate() {
                    let l = l + match ch {
                        'h' => 1.5,
                        'l' => 0.6,
                        'v' => 1.0,
                        'm' => -0.2,
                        'd' => -1.4,
                        _ => continue,
                    };
                    im.set(x + i as i32 - half, y + j as i32 - half, tone(c, l))
                }
            }
        }
    }
}

/// What a row of vines looks like: nobody's, cleared, in its first years, grown, or hung with fruit.
/// `kept` has been pruned in winter and tied in spring.
pub fn vines(w: i32, stage: u32, kept: bool, season: usize) -> Img {
    let (pw, h) = (w * 16, 42);
    let mut im = Img::new(pw, h);
    let wood = ramp(0x8c6c50);
    let leaf = [0x88b850, 0x5c9c48, 0xc88c3c, 0x8c7c60][season];
    let base = h - 4;
    if stage == 0 {
        // a hedge of thorns with old posts sticking out of it
        for x in (6..pw - 4).step_by(37) {
            im.rect(x, 7, 3, base - 7, wood[2]);
            im.rect(x, 7, 1, base - 7, wood[3])
        }
        let inside = |x: i32, y: i32| {
            let edge = (x.min(pw - 1 - x) as f32 / 9.0).clamp(0.0, 1.0).sqrt();
            let top = base as f32 - edge * (13.0 + noise(x as f32 / 9.0, 3.0, 921) * 15.0);
            // the lowest shoots reach out over the grass, some further than others
            let foot = base as f32 + 1.0 - noise(x as f32 / 3.0, 5.0, 921) * 4.0 - (1.0 - edge) * 6.0;
            (y as f32 - top).min(foot - y as f32)
        };
        let green = [0x74985c, 0x5c8450, 0x94704c, 0x88766c][season];
        if season < 3 {
            leafage(&mut im, 922, true, inside, |_, y, n| {
                let c = if season == 2 && n % 4 == 0 { 0x8c4c40 } else { green };
                (rgb(c), 0.5 - (y - 12) as f32 * 0.06 + (n % 3) as f32 * 0.3)
            })
        } else {
            // bare canes, arching every way at once
            for k in 0..w * 9 {
                let x = (hash(k, 3, 922) % pw as u32) as i32;
                let (reach, up) = ((hash(k, 5, 922) % 25) as i32 - 12, 9 + (hash(k, 6, 922) % 17) as i32);
                let c = tone(rgb(green), (hash(k, 7, 922) % 5) as f32 * 0.6 - 1.6);
                for i in 0..=up * 2 {
                    let u = i as f32 / (up * 2) as f32;
                    let px = x + (reach as f32 * u) as i32;
                    let py = base - (up as f32 * (u * 1.9 - u * u * 0.95)) as i32;
                    if inside(px, py) > -3.0 {
                        im.set(px, py, c)
                    }
                }
            }
        }
        for k in 0..w * 3 {
            let (x, y) = ((hash(k, 1, 923) % pw as u32) as i32, 14 + (hash(k, 2, 923) % 18) as i32);
            // long hooped runners
            for i in 0..14 {
                let u = i as f32 / 13.0;
                im.over(x + i, y - (u * (1.0 - u) * 26.0) as i32, tone(rgb(0x845c50), 0.4))
            }
            if season == 2 && im.on(x, y) {
                im.rect(x, y, 2, 2, rgb(0x583444));
                im.set(x, y, rgb(0xa06878))
            }
            if season == 0 && im.on(x, y) {
                im.rect(x, y, 2, 2, rgb(0xf4ece4))
            }
        }
        return finish(im, season == 3);
    }
    // posts, and two wires
    let top = 11;
    for x in 0..pw {
        for y in [top + 2, top + 12] {
            im.set(x, y, rgb(0x8c8c88))
        }
    }
    for x in (0..pw - 8).step_by(32).chain([pw - 3]) {
        im.rect(x, top - 2, 3, base - top + 2, wood[2]);
        im.rect(x, top - 2, 1, base - top + 2, wood[4]);
        im.rect(x + 2, top - 2, 1, base - top + 2, wood[0]);
        im.rect(x, top - 3, 3, 1, wood[4])
    }
    if stage == 1 {
        return on_earth(finish(im, season == 3), base, season == 3);
    }
    let bark = ramp(0x7c5c48);
    for k in 0..w {
        let x = k * 16 + 8 + (hash(k, 1, 925) % 3) as i32 - 1;
        if stage == 2 {
            // no thicker than a pencil, with a stake to lean on
            im.rect(x + 2, base - 16, 1, 16, rgb(0xc8a878));
            im.line(x, base, x + 1, base - 12, bark[2]);
            if season < 3 {
                for (a, b) in [(-3, -12), (2, -14), (-2, -8), (1, -10)] {
                    im.ell((x + a) as f32, (base + b) as f32, 2.4, 1.8, tone(rgb(leaf), if b < -11 { 0.9 } else { -0.2 }))
                }
            }
            continue;
        }
        // an old twisted foot, and two arms along the wire
        for y in top + 11..base {
            let u = (y - top - 11) as f32;
            let c = x + ((u * 0.45 + k as f32).sin() * 1.4) as i32;
            let r = 1 + (y > base - 4) as i32;
            im.rect(c - r, y, r * 2 + 1, 1, bark[1]);
            im.set(c - r, y, bark[3])
        }
        for i in -7..8 {
            if !(2..pw - 2).contains(&(x + i)) {
                continue;
            }
            let y = top + 11 - (i32::abs(i) < 3) as i32 + (hash(i + 20, k, 926) % 2) as i32;
            im.rect(x + i, y, 1, 2, bark[1]);
            im.set(x + i, y, bark[3]);
        }
        if season == 3 {
            // spurs, or whips all over the place
            for i in [-6, -3, 2, 5] {
                let n = if kept { 3 } else { 9 + (hash(i + 9, k, 927) % 7) as i32 };
                let lean = if kept { 0 } else { (hash(i + 9, k, 928) % 9) as i32 - 4 };
                im.line(x + i, top + 10, x + i + lean, top + 10 - n, tone(rgb(0xa87850), (i % 3) as f32 * 0.4))
            }
        }
    }
    if stage >= 3 && season < 3 {
        let s = if kept { 0.0 } else { 1.0 };
        // the last vine at either end is a round bush, not a cut through the middle of one
        let inside = |x: i32, y: i32| {
            let round = ((x.min(pw - 1 - x) as f32 - 2.5) / 17.0).clamp(0.0, 1.0).sqrt();
            let mid = top as f32 + 4.0;
            let a = mid - (7.0 + noise(x as f32 / 5.0, 1.0, 931) * (4.0 + s * 4.0)) * round;
            let b = mid + (6.0 + noise(x as f32 / 4.0, 2.0, 931) * (5.0 + s * 7.0)) * round;
            (y as f32 - a).min(b - y as f32)
        };
        leafage(&mut im, 932, season == 0, inside, |x, y, n| {
            let c = match season {
                // in fall they turn one at a time, a few of a neighbour's colour in every patch
                2 => {
                    let red = noise(x as f32 / 9.0, y as f32 / 7.0, 933) + (n % 5) as f32 * 0.07;
                    [0xd8a048, 0xc88c3c, 0xb8643c, 0xa04434][((red - 0.35) * 7.0).clamp(0.0, 3.0) as usize]
                }
                _ => leaf,
            };
            (rgb(c), 0.9 - (y - 5) as f32 * 0.09 + (n % 3) as f32 * 0.35)
        });
        if stage == 4 {
            for k in 0..w * 2 {
                let (x, y) = (k * 8 + 2 + (hash(k, 1, 934) % 4) as i32, top + 9 + (hash(k, 2, 934) % 5) as i32);
                if !(6..pw - 14).contains(&x) {
                    continue;
                }
                let c = rgb(0x8c3448);
                for (j, n) in [3, 4, 3, 2, 1].into_iter().enumerate() {
                    for i in 0..n {
                        let (px, py) = (x + i * 2 + (4 - n), y + j as i32 * 2);
                        // each one round: a glint, and its own dark side
                        im.rect(px, py, 2, 2, tone(c, -0.1 - j as f32 * 0.2));
                        im.set(px, py, tone(c, 2.0 - j as f32 * 0.3));
                        im.set(px + 1, py + 1, tone(c, -1.8))
                    }
                }
            }
        }
    }
    on_earth(finish(im, season == 3), base, season == 3)
}

/// A finished row standing on its strip of dug earth, which has no outline and crumbles away into the grass.
fn on_earth(row: Img, base: i32, snowy: bool) -> Img {
    let earth = rgb(if snowy { 0xa89c98 } else { 0x8c6848 });
    let (w, h) = (row.w, row.h);
    let mut im = Img::new(w, h);
    for x in 0..w {
        let end = (x.min(w - 1 - x) as f32 / 12.0).min(1.0);
        let up = (1.0 + noise(x as f32 / 4.0, 1.0, 924) * 3.0 * end) as i32;
        let down = (noise(x as f32 / 3.0, 2.0, 924) * 4.0 * end + end * 1.5) as i32;
        for y in base - up..(base + down).min(h) {
            if hf(x, y, 935) < end * 1.6 {
                im.set(x, y, tone(earth, (hf(x, y, 924) - 0.5) * 1.3))
            }
        }
    }
    im.blit(&row, 0, 0);
    im
}

/// The one vine on the hill that nobody planted or could remember planting: as thick as a barrel, over a frame of stone.
fn oldvine(season: usize) -> Img {
    let (w, h) = (68, 62);
    let mut im = Img::new(w, h);
    for x in [6, w - 14] {
        courses(&mut im, x, 16, 8, h - 18, 941 + x as u32)
    }
    let wood = ramp(0x8c6c50);
    im.rect(1, 14, w - 2, 4, wood[2]);
    im.rect(1, 14, w - 2, 1, wood[4]);
    im.rect(1, 17, w - 2, 1, wood[0]);
    let b = ramp(0x80624e);
    // two trunks that grew into each other
    for y in 16..h - 2 {
        let u = (y - 16) as f32 / 44.0;
        for (s, r) in [(1.0f32, 5.0f32), (-1.0, 4.0)] {
            let c = 34.0 + s * (u * 7.0).sin() * 6.5;
            let r = r + (u - 0.8).max(0.0) * 16.0;
            for x in (c - r) as i32..=(c + r) as i32 {
                let d = (x as f32 - c) / r;
                let l = 2.6 - d * 1.7 + (hf(x / 2, y / 5, 942) - 0.5) * 2.0;
                im.set(x, y, b[l.clamp(0.0, 4.0) as usize])
            }
        }
    }
    for i in 0..10 {
        let x = 4 + i * 6;
        im.thick(34.0, 24.0, x as f32, 15.0, 1.2, b[2])
    }
    if season < 3 {
        let leaf = rgb([0x8cbc54, 0x5c9c48, 0xc07c38][season]);
        let inside = |x: i32, y: i32| {
            let a = 12.0 - noise(x as f32 / 6.0, 1.0, 943) * 9.0;
            let b = 19.0 + noise(x as f32 / 4.0, 2.0, 943) * 12.0;
            (y as f32 - a).min(b - y as f32).min(x as f32 - 2.0).min((w - 3 - x) as f32)
        };
        leafage(&mut im, 944, false, inside, |_, y, n| {
            let c = if season == 2 && n % 3 == 0 { rgb(0x9c4836) } else { leaf };
            (c, 0.9 - (y - 6) as f32 * 0.07 + (n % 3) as f32 * 0.35)
        })
    }
    finish(im, season == 3)
}

/// A hut like half an egg, built of the stones that came out of the ground. Shade at noon, and dry in a shower.
fn stonehut(season: usize, lit: bool) -> Img {
    let (w, h) = (58, 60);
    let mut im = Img::new(w, h);
    let c = w as f32 / 2.0;
    let mut y = h - 2;
    let mut row = 0;
    while y > 4 {
        let u = (h - 2 - y) as f32 / (h - 8) as f32;
        let half = 27.0 * (1.0 - u.powf(2.3)).max(0.0).sqrt().max(0.18);
        let mut x = c - half;
        while x < c + half {
            let ww = 5.0 + (hash(x as i32, row, 951) % 5) as f32;
            let base = mix(rgb(STONE), rgb([0x9c9c94, 0xb8a888, 0x94907c][hash(x as i32, row, 952) as usize % 3]), 0.5);
            for i in 0..ww as i32 {
                let px = x as i32 + i;
                if px as f32 > c + half {
                    break;
                }
                let d = (px as f32 - c) / 28.0;
                for j in 0..4 {
                    let l = if j == 0 {
                        0.9
                    } else if j == 3 || i == ww as i32 - 1 {
                        -1.9
                    } else {
                        0.1
                    } - d * 1.5;
                    im.set(px, y - 3 + j, tone(base, l))
                }
            }
            x += ww
        }
        y -= 4;
        row += 1
    }
    // the way in, with a lintel you learn to duck under
    for y in h - 30..h - 2 {
        for x in 22..36 {
            let round = y < h - 24 && ((x - 29) as f32 / 7.0).powi(2) + ((h - 24 - y) as f32 / 6.0).powi(2) > 1.0;
            if !round {
                let glow = if lit { rgb(0xd08c40) } else { rgb(0x2c2624) };
                im.set(x, y, tone(glow, -((h - y) as f32) / 30.0))
            }
        }
    }
    im.rect(19, h - 32, 20, 4, rgb(0xc4bca8));
    im.rect(19, h - 32, 20, 1, rgb(0xdcd4c0));
    im.rect(19, h - 29, 20, 1, rgb(0x78705c));
    finish(im, season == 3)
}

/// A screw press: a slatted tub, a beam, and an iron screw as tall as a man.
fn winepress(f: u8) -> Img {
    let (w, h) = (40, 54);
    let mut im = Img::new(w, h);
    let (wood, iron) = (ramp(0x9c7048), ramp(0x6c6c74));
    for x in [3, w - 8] {
        beam(&mut im, x, 8, 5, h - 12, 0x7c5838)
    }
    beam(&mut im, 1, 5, w - 2, 7, 0x8c6440);
    for y in 1..30 {
        let c = if (y + f as i32) % 3 == 0 { iron[1] } else { iron[3] };
        im.rect(18, y, 4, 1, c)
    }
    beam(&mut im, 9, 22, 22, 4, 0x8c6440);
    im.rect(8, 15, 24, 2, iron[2]);
    im.rect(8, 15, 24, 1, iron[4]);
    for x in 8..32 {
        let s = (x - 8) % 4;
        let c = if s == 3 { rgb(0x4c2c34) } else { wood[if s == 0 { 4 } else { 2 }] };
        im.rect(x, 28, 1, 18, tone(c, -((x - 8) as f32) / 24.0))
    }
    for y in [31, 41] {
        im.rect(7, y, 26, 2, iron[2]);
        im.rect(7, y, 26, 1, iron[4])
    }
    beam(&mut im, 2, 46, 36, 5, 0x7c5838);
    im.rect(18, 49, 4, 4, rgb(0x8c3448));
    finish(im, false)
}

/// Treading is done in this: an oak tub, wide enough for four people who like each other.
fn treadtub(full: bool) -> Img {
    let (w, h) = (46, 34);
    let mut im = Img::new(w, h);
    for y in 10..h - 2 {
        let u = (y - 10) as f32 / 22.0;
        let half = 21.0 - u * 2.5;
        for x in (23.0 - half) as i32..(23.0 + half) as i32 {
            let d = (x as f32 - 23.0) / half;
            let dy = (d * d * -3.0) as i32;
            let c = tone(rgb(0xa47c50), if x % 5 == 0 { -1.5 } else { 0.5 - d * 1.4 });
            im.set(x, y + dy, c)
        }
    }
    for y in [16, 26] {
        for x in 3..43 {
            let d = (x as f32 - 23.0) / 20.0;
            im.rect(x, y - (d * d * 3.0) as i32, 1, 2, tone(rgb(0x74747c), 0.7 - d))
        }
    }
    im.ell(23.0, 9.0, 21.0, 6.0, rgb(0xc49c6c));
    im.ell(23.0, 9.5, 19.0, 4.8, rgb(0x54382c));
    if full {
        im.ell(23.0, 10.0, 18.5, 4.3, rgb(0x7c2c40));
        for k in 0..16 {
            let (x, y) = (8 + (hash(k, 1, 961) % 30) as i32, 7 + (hash(k, 2, 961) % 6) as i32);
            if im.get(x, y) == rgb(0x7c2c40) {
                im.rect(x, y, 2, 2, rgb(0xa44c60));
                im.set(x, y, rgb(0xd08890))
            }
        }
    }
    finish(im, false)
}

/// One bottle for every year there has been. The first `var` holes have something in them.
fn yearrack(var: u32) -> Img {
    let (w, h) = (32, 30);
    let mut im = Img::new(w, h);
    im.rect(1, 1, w - 2, h - 3, rgb(0x4c3828));
    for (r, y) in [3, 12, 21].into_iter().enumerate() {
        for k in 0..4 {
            let (x, n) = (4 + k * 7, r as u32 * 4 + k as u32);
            im.ell(x as f32 + 1.5, y as f32 + 3.0, 2.8, 2.8, rgb(0x2c2018));
            if n < var {
                // the very first year has gone off, and it's kept for that
                let c = rgb(if n == 0 { 0x7c7c40 } else { 0x4c6c50 });
                im.ell(x as f32 + 1.5, y as f32 + 3.0, 2.2, 2.2, c);
                im.rect(x + 1, y + 2, 2, 2, rgb(0xb04850));
                im.set(x + 1, y + 2, rgb(0xe08c88))
            }
        }
        im.rect(1, y + 7, w - 2, 2, rgb(0x94704c));
        im.rect(1, y + 7, w - 2, 1, rgb(0xb89064))
    }
    for x in [0, w - 2] {
        im.rect(x, 0, 2, h - 1, rgb(0x94704c));
        im.rect(x, 0, 1, h - 1, rgb(0xb89064))
    }
    finish(im, false)
}

/// Bottles laid down in sand and cobweb, with a date chalked over them.
fn lastrack(var: u32) -> Img {
    let (w, h) = (48, 34);
    let mut im = Img::new(w, h);
    courses(&mut im, 0, 0, w, h, 971);
    for y in 7..h - 3 {
        for x in 5..w - 5 {
            if y > 13 || ((x - 24) as f32 / 19.0).powi(2) + ((14 - y) as f32 / 8.0).powi(2) < 1.0 {
                im.set(x, y, rgb(0x2c2420))
            }
        }
    }
    for r in 0..3 {
        for k in 0..6 {
            let (x, y) = (8 + k * 6 - (r % 2) * 2, 25 - r * 5);
            if var == 0 || (r * 6 + k) % 3 > 0 {
                im.ell(x as f32, y as f32, 2.5, 2.5, rgb(0x5c6c54));
                im.ell(x as f32, y as f32, 1.3, 1.3, rgb(0x343c30));
                im.set(x - 1, y - 2, rgb(0xb4b8a0))
            }
        }
    }
    for k in 0..12 {
        im.over(6 + k, 12 + k / 2, 0x90e0dcd0);
        im.over(6 + k, 18 - k / 2, 0x70e0dcd0)
    }
    finish(im, false)
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    Some(match a.kind {
        "terrace" => terrace(a.var, a.season),
        "ladder" => steps(a.season),
        "oldvine" => oldvine(a.season),
        "stonehut" => stonehut(a.season, a.lit),
        "winepress" => winepress(a.frame),
        "treadtub" => treadtub(a.lit),
        "yearrack" => yearrack(a.var),
        "lastrack" => lastrack(a.var),
        _ => return None,
    })
}

/// Bailiff, who came with the property: a brown nanny goat with a beard, swept-back horns and a red collar. She chews.
pub fn bailiff(chew: bool) -> Img {
    let (jaw, beard) = if chew {
        ("..............#bbbbwwww#", "...........#rrrr###ww#..")
    } else {
        ("..............#bbbbwww#.", "...........#rrrr##ww#...")
    };
    Img::text(
        &[
            "..............##........",
            ".............#gh#.......",
            "............#gh#h#......",
            "............#h##g#......",
            "............###bbb#.....",
            ".........##.#bbbbbb#....",
            "........#bdd#bbbebbb#...",
            ".........###bbbbbbbww#..",
            jaw,
            "............#bbbbb####..",
            beard,
            "..#.#######rryrr#.ww#...",
            ".#b#bbbllbbbbbbbb#.#....",
            ".#bbbbllllbbbbbbb#......",
            "..#bbbbbbbbbbbbbb#......",
            "..#bbbbbbbbbbbbbb#......",
            "..#dbbbbbbbbbbbd#.......",
            "..#dddwwwwwwdddd#.......",
            "..#d#d######d#d#........",
            "..#d#d#....#d#d#........",
            "..#d#d#....#d#d#........",
            "..#k#k#....#k#k#........",
            "...#.#......#.#.........",
        ],
        &[
            ('#', rgb(0x3a2a24)),
            ('b', rgb(0xa8744c)),
            ('d', rgb(0x835636)),
            ('l', rgb(0xc69464)),
            ('w', rgb(0xe8dabc)),
            ('g', rgb(0xa8a090)),
            ('h', rgb(0x7c7466)),
            ('e', rgb(0x201818)),
            ('r', rgb(0xb84c3c)),
            ('y', rgb(0xe4bc58)),
            ('k', rgb(0x4a3a34)),
        ],
    )
}
