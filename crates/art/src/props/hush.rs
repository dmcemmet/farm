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

pub(super) fn draw(a: &Ask) -> Option<Img> {
    let im = match a.kind {
        "briar" => briar(a.season),
        "harker" => harker(a.var == 1, a.season),
        "drum" => drum(a.season),
        "waitseat" => waitseat(a.season),
        _ => return None,
    };
    Some(finish(im, false))
}
