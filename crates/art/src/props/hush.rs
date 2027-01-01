//! The clearing past the Whisperwood: thorns, stone people with a hand behind one ear, and somewhere to wait.
use super::*;

const SAND: u32 = 0xb8a684;

fn worn(x: i32, y: i32) -> f32 {
    (hash(x / 3, y / 2, 741) % 5) as f32 * 0.16 - 0.32
}

fn block(im: &mut Img, x: i32, y: i32, w: i32, h: i32) {
    for j in 0..h {
        for i in 0..w {
            let l = match (i, j) {
                (_, 0) => 1.5,
                (_, j) if j == h - 1 => -1.5,
                (0, _) => 0.9,
                (i, _) if i == w - 1 => -1.0,
                _ => 0.0,
            };
            im.set(x + i, y + j, tone(rgb(SAND), l + worn(x + i, y + j)))
        }
    }
}

fn moss(im: &mut Img, season: usize, one_in: u32, seed: u32) {
    let c = rgb([0x7c9c50u32, 0x6c8c48, 0x94884c, 0xe8eef4][season]);
    for y in 1..im.h {
        for x in 0..im.w {
            if im.on(x, y) && !im.on(x, y - 1) && hash(x / 2, y / 2, seed) % one_in != 0 {
                im.set(x, y, tone(c, 0.7));
                if im.on(x, y + 1) && hash(x, y, seed) % 3 != 0 {
                    im.set(x, y + 1, tone(c, -0.3))
                }
            }
        }
    }
}

/// Canes as thick as a wrist, grown into each other across three tiles of road.
fn briar(season: usize) -> Img {
    let mut im = Img::new(44, 72);
    let bark = [0x6c5444u32, 0x5c5040];
    let leaf = rgb([0x5c8c48u32, 0x4a7c40, 0xa8643c, 0x8c9490][season]);
    for k in 0..30 {
        let r = |i: u32| (hash(k, i as i32, 742) % 1000) as f32 / 1000.0;
        let (x, y) = (3.0 + r(0) * 36.0, 16.0 + k as f32 * 1.8);
        let (reach, tall) = (10.0 + r(1) * 16.0, 7.0 + r(2) * 9.0);
        let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
        let c = rgb(bark[k as usize % 2]);
        for s in 0..36 {
            let t = s as f32 / 35.0;
            let (px, py) = (x + dir * reach * t - dir * reach / 2.0, y - (t * std::f32::consts::PI).sin() * tall);
            let (px, py) = (px as i32, py as i32);
            im.rect(px, py, 2, 3, tone(c, -1.0));
            im.rect(px, py, 2, 1, tone(c, 1.0));
            if s % 7 == 3 {
                im.set(px + 1, py - 1, rgb(0xd8c8a0));
                im.set(px - 1, py + 3, rgb(0xd8c8a0))
            }
            if season != 3 && s % 5 == 1 && hash(k, s, 743) % 3 != 0 {
                let (lx, ly) = (px + (hash(k, s, 744) % 5) as i32 - 2, py + (hash(k, s, 745) % 4) as i32 - 2);
                im.rect(lx, ly, 3, 2, leaf);
                im.set(lx, ly, tone(leaf, 1.3));
                im.set(lx + 2, ly + 1, tone(leaf, -1.3))
            }
        }
        if k % 4 == 1 && season < 3 {
            let (fx, fy) = ((x + 4.0) as i32, (y - tall * 0.7) as i32);
            let f = rgb([0xf4dce0u32, 0xf0c8d0, 0xb83c34][season]);
            im.rect(fx - 1, fy, 3, 1, f);
            im.rect(fx, fy - 1, 1, 3, f);
            im.set(fx, fy, rgb(0xe8c060))
        }
    }
    if season == 3 {
        moss(&mut im, 3, 3, 746)
    }
    im
}

/// A robed figure on a plinth, worn smooth, leaning a little to hear you better.
fn harker(flip: bool, season: usize) -> Img {
    let mut im = Img::new(26, 54);
    block(&mut im, 2, 44, 22, 9);
    block(&mut im, 4, 41, 18, 4);
    for y in 17..42 {
        let half = 5 + (y - 17) / 7;
        for x in 13 - half..=13 + half {
            let fold = if (x + y / 9) % 4 == 0 && y > 23 { -0.9 } else { 0.0 };
            im.set(x, y, tone(rgb(SAND), 0.9 - ((x - 13 + half) as f32 / half as f32) * 0.9 + fold + worn(x, y)))
        }
    }
    // the head, and a hood over the back of it
    im.ell(14.0, 11.5, 6.0, 7.0, tone(rgb(SAND), -0.9));
    im.ell(13.2, 11.5, 4.6, 5.8, tone(rgb(SAND), 0.7));
    im.rect(10, 11, 2, 1, tone(rgb(SAND), -1.9));
    im.rect(14, 11, 2, 1, tone(rgb(SAND), -1.9));
    im.rect(12, 14, 2, 1, tone(rgb(SAND), -1.4));
    // one sleeve up, the hand cupped behind the ear
    for k in 0..12 {
        im.rect(20 - k / 5, 15 + k, 4, 1, tone(rgb(SAND), 0.4 - k as f32 * 0.1))
    }
    im.rect(18, 9, 3, 6, tone(rgb(SAND), 1.3));
    im.rect(20, 8, 2, 7, tone(rgb(SAND), 0.5));
    im.rect(8, 28, 7, 3, tone(rgb(SAND), 1.0));
    im.rect(8, 31, 7, 1, tone(rgb(SAND), -1.5));
    moss(&mut im, season, 3, 747);
    if flip {
        im.flip()
    } else {
        im
    }
}

/// A piece of column, lying where it rolled to.
fn drum(season: usize) -> Img {
    let mut im = Img::new(34, 22);
    for y in 3..20 {
        let u = (y as f32 - 11.0) / 8.5;
        let bulge = ((1.0 - u * u).max(0.0).sqrt() * 5.0) as i32;
        for x in 5 - bulge / 2..27 {
            let flute = if (y - 3) % 4 == 3 { -0.9 } else { 0.0 };
            im.set(x, y, tone(rgb(SAND), 1.0 - (u + 0.5).abs() * 1.5 + flute + worn(x, y)))
        }
    }
    im.ell(27.0, 11.5, 4.5, 8.5, tone(rgb(SAND), 0.4));
    im.ell(27.0, 11.5, 2.6, 5.6, tone(rgb(SAND), -0.5));
    im.ell(27.0, 11.5, 0.9, 1.6, tone(rgb(SAND), -2.2));
    moss(&mut im, season, 4, 748);
    im
}

fn waitseat(season: usize) -> Img {
    let mut im = Img::new(34, 20);
    for x in [4, 24] {
        block(&mut im, x, 10, 6, 9)
    }
    block(&mut im, 1, 4, 32, 5);
    block(&mut im, 1, 8, 32, 4);
    for x in [7, 17, 26] {
        im.rect(x - 3, 5, 6, 2, tone(rgb(SAND), -0.9));
        im.rect(x - 2, 6, 5, 1, tone(rgb(SAND), 0.2))
    }
    moss(&mut im, season, 2, 749);
    im
}

/// A grey mare, saddled, with her head down in whatever is growing.
fn mare(up: bool) -> Img {
    let mut im = Img::new(54, 44);
    let (g, m) = (0xa8a49c, rgb(0x5c5650));
    let r = ramp(g);
    for (x, k) in [(13, 1), (35, 1), (17, 2), (39, 2)] {
        im.thick(x as f32, 24.0, x as f32 - 0.5, 33.0, 2.3, r[k]);
        im.rect(x - 1, 33, 3, 6, r[k]);
        im.rect(x - 2, 39, 4, 2, rgb(0x3c3632))
    }
    // tail
    im.thick(8.0, 17.0, 5.0, 22.0, 1.8, m);
    im.thick(5.0, 22.0, 5.5, 32.0, 2.0, m);
    im.ball(16.0, 20.0, 9.5, 7.8, g);
    im.ball(36.0, 20.5, 8.5, 7.5, g);
    for x in 15..38 {
        for y in 14..27 {
            im.set(x, y, tone(rgb(g), 1.1 - (y - 14) as f32 * 0.19))
        }
    }
    // one long neck, broad where it leaves the shoulder and narrow behind the ears, then a long plain head
    let (crest, throat, head, muzzle, eye, ear): (
        [(f32, f32); 3],
        [(f32, f32); 3],
        [(f32, f32); 6],
        (f32, f32),
        (i32, i32),
        (f32, f32),
    ) = if up {
        (
            [(31.0, 14.0), (38.0, 9.0), (43.0, 3.5)],
            [(48.0, 10.0), (46.0, 15.0), (44.5, 23.0)],
            [(42.5, 4.0), (46.0, 2.5), (48.5, 4.5), (53.0, 12.0), (50.0, 15.0), (44.5, 11.0)],
            (50.8, 12.8),
            (47, 6),
            (43.5, 3.5),
        )
    } else {
        (
            [(31.0, 14.0), (40.0, 15.5), (47.0, 23.5)],
            [(44.5, 30.5), (41.0, 27.0), (37.0, 27.0)],
            [(44.0, 24.5), (47.0, 22.5), (50.0, 26.0), (51.0, 36.0), (47.5, 37.5), (43.5, 30.5)],
            (49.0, 35.8),
            (48, 27),
            (46.0, 24.0),
        )
    };
    let neck: Vec<(f32, f32)> = crest.into_iter().chain(throat).collect();
    im.poly(&neck, r[2]);
    for w in throat.windows(2) {
        im.thick(w[0].0 - 1.0, w[0].1, w[1].0 - 1.0, w[1].1, 1.0, r[1])
    }
    im.poly(&head, r[3]);
    im.thick(head[4].0 - 0.5, head[4].1 - 1.5, head[5].0 + 0.5, head[5].1, 0.8, r[2]);
    im.ell(muzzle.0, muzzle.1, 2.3, 2.0, r[1]);
    im.set(muzzle.0 as i32 + 1, muzzle.1 as i32 - 1, rgb(0x3c3632));
    im.rect(eye.0, eye.1, 2, 2, rgb(0x241e1c));
    im.line(head[2].0 as i32, head[2].1 as i32 + 1, head[3].0 as i32 - 2, head[3].1 as i32 - 3, rgb(0xf0ece4));
    im.poly(&[(ear.0 - 1.0, ear.1 + 1.5), (ear.0, ear.1 - 3.5), (ear.0 + 2.5, ear.1 + 0.5)], r[2]);
    // the mane lies along the crest
    for w in crest.windows(2) {
        for i in 0..6 {
            let t = i as f32 / 5.0;
            let (x, y) = (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t);
            if x > 33.0 {
                im.thick(x, y, x + 0.5, y + 3.5, 0.9, tone(m, if i % 2 == 0 { 0.4 } else { -0.3 }))
            }
        }
    }
    // dapples
    for (x, y) in [(12, 18), (16, 22), (20, 25), (34, 17), (39, 21), (13, 24), (33, 24)] {
        im.rect(x, y, 2, 1, r[4])
    }
    // saddle, blanket and roll
    im.rect(19, 13, 13, 9, rgb(0x6c3c34));
    im.rect(19, 21, 13, 1, rgb(0xb89058));
    im.ell(25.5, 13.0, 6.0, 2.6, rgb(0x6a4630));
    im.ell(25.5, 12.0, 4.4, 1.6, rgb(0x8c6040));
    im.ell(17.0, 12.5, 3.2, 2.6, rgb(0x6c7458));
    im.rect(25, 15, 2, 9, rgb(0x4a3428));
    im.rect(24, 24, 4, 2, rgb(0x9a9488));
    im
}

/// Three things that have gone quiet.
fn quiet(k: u32) -> Img {
    let mut im = Img::new(20, 16);
    match k {
        0 => {
            for (x, y) in [(2, 4), (8, 1), (13, 5), (5, 10), (12, 11)] {
                let r = ramp([0xa87848u32, 0x94805c][(x % 2) as usize]);
                im.rect(x, y + 3, 6, 1, rgb(0xc8b898));
                im.ell(x as f32 + 3.0, y as f32 + 1.5, 2.2, 2.0, r[3]);
                im.set(x + 3, y + 1, r[0]);
                im.set(x, y + 1, rgb(0xc8b898))
            }
        }
        1 => {
            let c = rgb(SAND);
            im.ell(10.0, 9.0, 8.0, 5.0, tone(c, 0.4));
            im.ell(10.0, 9.0, 5.0, 3.2, tone(c, -1.0));
            for i in 0..4 {
                im.rect(6 + i * 2, 5 + (i % 3 == 0) as i32, 1, 5, tone(c, 1.5))
            }
            im.rect(6, 9, 7, 3, tone(c, 1.3))
        }
        _ => {
            for (a, b, c) in
                [(9.5, 6.5, 0xffc8dce0u32), (8.3, 5.3, 0), (6.0, 3.8, 0xffb0ccd4), (4.8, 2.6, 0), (2.4, 1.4, 0xffe4eef0)]
            {
                for y in 0..16 {
                    for x in 0..20 {
                        if ((x as f32 - 9.5) / a).powi(2) + ((y as f32 - 7.5) / b).powi(2) < 1.0 {
                            let i = (y * im.w + x) as usize;
                            im.px[i] = c
                        }
                    }
                }
            }
            return im;
        }
    }
    im
}

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let im = match a.kind {
        "briar" => briar(a.season),
        "harker" => harker(a.var == 1, a.season),
        "brewpot" => return crate::room::piece("cauldron", 0, a.season, a.frame, a.lit, ""),
        "mare" => mare(a.frame % 2 == 1),
        "quietsign" if a.var % 3 == 2 => return Some(quiet(2)),
        "quietsign" => quiet(a.var),
        "hunterfire" => return Some(super::prop("campfire", 0, a.season, a.frame, a.lit, "")),
        "drum" => drum(a.season),
        "waitseat" => waitseat(a.season),
        _ => return None,
    };
    Some(finish(im, false))
}
