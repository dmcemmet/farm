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

/// A dapple grey mare, saddled, as tall at the shoulder as the man who rides her. She has her head down in whatever is growing.
fn mare(up: bool) -> Img {
    type P = (f32, f32);
    let mut im = Img::new(68, 58);
    let (g, m) = (rgb(0xaca8a2), rgb(0x54504e));
    // four legs, each with a joint in it; the far pair are in her own shade
    let leg = |im: &mut Img, p: [P; 4], far: bool, hind: bool| {
        let d = if far { -1.5 } else { -0.1 };
        let w = if hind { [4.6, 2.3] } else { [3.3, 1.9] };
        im.poly(
            &[(p[0].0 - w[0], p[0].1), (p[0].0 + w[0], p[0].1), (p[1].0 + w[1], p[1].1), (p[1].0 - w[1], p[1].1)],
            tone(g, d),
        );
        im.thick(p[1].0, p[1].1, p[2].0, p[2].1, 1.5, tone(g, d - 0.9));
        im.thick(p[1].0 - 0.5, p[1].1, p[2].0 - 0.5, p[2].1, 0.5, tone(g, d - 0.2));
        im.thick(p[2].0, p[2].1, p[3].0, p[3].1, 1.5, tone(g, d - 1.5));
        let (x, y) = (p[3].0.round() as i32, p[3].1.round() as i32);
        im.rect(x - 1, y, 3, 1, rgb(0x5a524c));
        im.rect(x - 2, y + 1, 4, 2, rgb(0x342e2c))
    };
    leg(&mut im, [(22.0, 38.0), (23.5, 46.0), (23.5, 52.0), (24.5, 54.0)], true, true);
    leg(&mut im, [(44.5, 38.0), (47.0, 46.0), (47.5, 52.0), (48.5, 54.0)], true, false);
    // the tail, in locks
    for (k, l) in [(-0.9, 0.0), (0.5, 1.4), (-0.2, 2.8)] {
        im.thick(12.5 - l * 0.4, 30.0 + l * 0.5, 8.0 - l * 0.6, 35.0, 1.3, tone(m, k));
        im.thick(8.0 - l * 0.6, 35.0, 7.0 - l * 0.3, 49.0 - l * 1.5, 1.3, tone(m, k))
    }
    // body: croup, a dip for the saddle, withers, a deep chest and a belly that tucks up behind
    let body: [P; 16] = [
        (11.5, 31.5),
        (15.0, 28.0),
        (20.0, 26.8),
        (26.0, 28.4),
        (31.0, 29.0),
        (37.0, 27.0),
        (43.0, 28.0),
        (47.5, 33.0),
        (47.8, 38.0),
        (44.0, 42.0),
        (37.0, 43.6),
        (30.0, 43.4),
        (23.0, 41.0),
        (19.0, 41.5),
        (13.0, 40.0),
        (11.0, 36.0),
    ];
    // one long neck, broad where it leaves the shoulder and narrow behind the ears, then a long plain head
    let (crest, throat, head, muzzle, eye, ear): ([P; 4], [P; 4], [P; 7], P, (i32, i32), P) = if up {
        (
            [(35.0, 28.0), (41.0, 22.0), (45.5, 14.0), (50.0, 9.5)],
            [(54.0, 18.0), (52.0, 22.5), (50.0, 29.0), (47.5, 36.0)],
            [(49.5, 10.0), (52.5, 8.8), (55.5, 11.0), (62.0, 20.5), (61.0, 23.5), (57.5, 23.5), (52.5, 18.5)],
            (60.0, 21.6),
            (54, 12),
            (51.0, 10.0),
        )
    } else {
        (
            [(36.0, 27.5), (45.0, 28.5), (51.5, 33.0), (56.5, 39.5)],
            [(53.5, 46.5), (49.5, 42.5), (46.5, 40.5), (43.0, 40.0)],
            [(54.5, 39.5), (57.5, 38.0), (60.5, 41.0), (62.0, 52.5), (60.0, 55.0), (56.8, 54.0), (53.5, 46.0)],
            (59.6, 53.0),
            (57, 42),
            (56.5, 39.5),
        )
    };
    let neck: Vec<P> = crest.into_iter().chain(throat).collect();
    im.poly(&neck, rgb(0xff00ff));
    im.poly(&body, rgb(0xff00ff));
    for y in 0..im.h {
        for x in 0..im.w {
            if im.get(x, y) != rgb(0xff00ff) {
                continue;
            }
            let (fx, fy) = (x as f32, y as f32);
            let near = |cx: f32, cy: f32, rx: f32, ry: f32| (1.0 - ((fx - cx) / rx).powi(2) - ((fy - cy) / ry).powi(2)).max(0.0);
            // light from above, rounder over the haunch and the shoulder
            let low = ((fy - 28.0) / 15.0).clamp(0.0, 1.0);
            let mut l = 0.9 - low * low * 2.3 - low * 0.4 + near(16.5, 32.0, 6.5, 6.0) * 0.9 + near(41.0, 32.5, 5.5, 7.0) * 0.6;
            l -= near(23.5, 39.0, 2.5, 6.0) * 0.5 + near(36.0, 39.0, 2.0, 5.0) * 0.4;
            if up && fy < 30.0 && fx > 40.0 {
                // the throat side is turned down
                l = 0.5 - ((fx - 44.0 + (fy - 20.0) * 0.45) / 6.0).clamp(-0.2, 1.3)
            } else if !up && fx > 46.0 {
                l = 0.7 - ((fy - 31.0 - (fx - 46.0) * 0.6) / 5.0).clamp(0.0, 1.6)
            }
            if (bayer(x, y) - 0.5) * 0.35 + l > 1.25 {
                l = 1.25
            }
            im.set(x, y, tone(g, (l * 2.5).round() / 2.5))
        }
    }
    // the near legs grow out of her
    leg(&mut im, [(16.0, 39.0), (14.0, 46.5), (13.5, 52.0), (14.5, 54.0)], false, true);
    leg(&mut im, [(40.5, 40.0), (39.5, 47.0), (38.5, 52.0), (39.0, 54.0)], false, false);
    for k in 0..4 {
        im.set(20 - k / 2, 39 + k, tone(g, -1.0));
        im.set(44, 39 + k - 1, tone(g, -1.0))
    }
    // dapples, like rain on a stone
    for (x, y) in
        [(14, 32), (18, 34), (15, 36), (21, 31), (21, 37), (35, 38), (31, 40), (38, 34), (42, 36), (40, 30), (27, 40), (44, 32)]
    {
        im.rect(x, y, 2, 1, tone(g, 1.1));
        im.set(x + (x + y) % 2, y + 1, tone(g, 0.8))
    }
    // the head
    im.poly(&head, tone(g, 0.5));
    im.thick(head[5].0, head[5].1 - 1.0, head[6].0 + 1.0, head[6].1, 0.9, tone(g, -0.8));
    im.line(head[2].0 as i32, head[2].1 as i32 + 1, head[3].0 as i32 - 1, head[3].1 as i32 - 1, tone(g, 1.7));
    im.ell(muzzle.0, muzzle.1, 2.6, 2.4, tone(g, -1.5));
    im.set(muzzle.0 as i32 + 1, muzzle.1 as i32 - 1, rgb(0x2c2624));
    im.rect(eye.0, eye.1, 2, 2, rgb(0x201a18));
    im.set(eye.0, eye.1, rgb(0xe8e4dc));
    im.line(eye.0 - 1, eye.1 - 1, eye.0 + 1, eye.1 - 1, tone(g, -1.0));
    for (d, k) in [(2.2, -1.0), (0.0, 0.3)] {
        let (x, y) = (ear.0 + d, ear.1);
        im.poly(&[(x - 1.5, y + 1.5), (x - 0.4, y - 4.8), (x + 1.8, y + 0.8)], tone(g, k))
    }
    // the mane falls over the crest in locks, and a forelock between the ears
    let locks = 15;
    for i in 0..=locks {
        let t = i as f32 / locks as f32 * 2.999;
        let (a, b, u) = (crest[t as usize], crest[t as usize + 1], t.fract());
        let (x, y) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
        if x < 38.0 {
            continue;
        }
        let long = 4.0 + (i % 3) as f32 * 1.4;
        im.thick(x - 0.5, y - 0.6, x + if up { 1.5 } else { -0.5 }, y + long, 0.9, tone(m, [0.7, -0.4, 0.1][i as usize % 3]))
    }
    im.thick(ear.0 + 1.5, ear.1, ear.0 + 3.0, ear.1 + 3.0, 0.8, tone(m, 0.3));
    // bridle, and the reins back to the saddle
    let strap = rgb(0x5c3a28);
    let (a, b) =
        ((head[6].0 + 2.5, head[6].1 + if up { 1.0 } else { 2.5 }), (head[3].0 - 2.5, head[3].1 - if up { 4.0 } else { 5.5 }));
    im.line(a.0 as i32, a.1 as i32, b.0 as i32 + 1, b.1 as i32, strap);
    im.line(ear.0 as i32 + 1, ear.1 as i32 + 2, a.0 as i32, a.1 as i32, strap);
    let mut last = (a.0 as i32, a.1 as i32);
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let sag = (t * std::f32::consts::PI).sin() * 3.0;
        let p = ((a.0 + (35.0 - a.0) * t) as i32, (a.1 + (26.0 - a.1) * t + sag) as i32);
        im.line(last.0, last.1, p.0, p.1, strap);
        last = p
    }
    // a blanket that hangs over the curve of her, the saddle on it, and a bedroll strapped on behind
    for x in 24..36 {
        let top = 27 + (x > 25 && x < 35) as i32;
        let end = 36 + ((x - 24) * (35 - x) / 9).min(2);
        for y in top..end {
            let l = 0.5 - (y - top) as f32 * 0.13 - if x == 24 || x == 35 { 0.5 } else { 0.0 };
            let c = if y == end - 2 { rgb(0xb09058) } else { rgb(0x6c3c36) };
            im.set(x, y, tone(c, l))
        }
    }
    let hide = |l: f32| tone(rgb(0x7c5236), l);
    im.poly(&[(25.0, 28.0), (35.0, 28.0), (34.0, 34.5), (30.5, 36.0), (27.5, 34.0)], hide(-0.3));
    im.poly(
        &[(23.5, 24.5), (26.0, 25.5), (30.0, 27.3), (33.5, 25.5), (35.0, 23.5), (36.5, 25.0), (35.5, 29.0), (25.0, 29.0)],
        hide(0.5),
    );
    im.line(26, 26, 33, 26, hide(1.4));
    im.rect(30, 33, 1, 6, rgb(0x402c22));
    im.rect(29, 39, 3, 1, rgb(0xb0aca0));
    im.rect(29, 40, 1, 1, rgb(0x8c887c));
    im.rect(31, 40, 1, 1, rgb(0x8c887c));
    im.rect(29, 41, 3, 1, rgb(0x6c685e));
    im.ell_with(20.0, 25.0, 3.8, 3.0, |_, v, _, _| tone(rgb(0x6c7458), 0.7 - v));
    im.ell(19.5, 25.0, 1.6, 1.3, rgb(0x4c5440));
    im.set(19, 25, rgb(0x8c9474));
    im.rect(22, 22, 1, 7, rgb(0x4a3428));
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
