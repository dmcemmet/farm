//! Trees, crops, rocks, placeable machines, street furniture and interior furniture.
//! Every image is anchored bottom-centre on its tile footprint.
use crate::build::snow;
use crate::canvas::*;

const WOOD: u32 = 0xa8703c;
const IRON: u32 = 0x4a4858;

fn beam(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let r = ramp(c);
    im.rect(x, y, w, h, r[2]);
    im.rect(x, y, w, 1, r[3]);
    if w > 2 { im.rect(x, y, 1, h, r[3]); im.rect(x + w - 1, y, 1, h, r[1]) }
    if h > 1 { im.rect(x, y + h - 1, w, 1, r[1]) }
}
fn cyl(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let r = ramp(c);
    for i in 0..w { let t = i as f32 / w as f32; im.rect(x + i, y, 1, h, if t < 0.12 { r[2] } else if t < 0.35 { r[3] } else if t < 0.7 { r[2] } else { r[1] }) }
}
/// Leafy mass made of overlapping clumps, lit as one volume.
fn foliage(im: &mut Img, clumps: &[(f32, f32, f32)], col: u32, seed: u32, bounds: (f32, f32, f32, f32)) {
    let (cx, cy, rx, ry) = bounds;
    let r = [tone(rgb(col), -2.6), tone(rgb(col), -1.5), tone(rgb(col), -0.5), rgb(col), tone(rgb(col), 0.9), tone(rgb(col), 1.9)];
    let mut depth = vec![-9.0f32; (im.w * im.h) as usize];
    for (i, &(x, y, s)) in clumps.iter().enumerate() {
        im.ell_with(x, y, s, s * 0.88, |_, _, _, _| 0);
        for py in (y - s) as i32 - 1..=(y + s) as i32 + 1 { for px in (x - s) as i32 - 1..=(x + s) as i32 + 1 {
            if px < 0 || py < 0 || px >= im.w || py >= im.h { continue }
            let (dx, dy) = ((px as f32 + 0.5 - x) / s, (py as f32 + 0.5 - y) / (s * 0.88));
            let ang = dy.atan2(dx);
            let edge = 1.0 + (hf((ang * 4.0) as i32, i as i32, seed) - 0.5) * 0.22;
            let d = dx * dx + dy * dy;
            if d > edge { continue }
            let z = (1.0 - d.min(1.0)).sqrt() + i as f32 * 0.02;
            let k = (py * im.w + px) as usize;
            if z < depth[k] { continue }
            depth[k] = z;
            let glob = -((px as f32 - cx) / rx * 0.45 + (py as f32 - cy) / ry * 0.75);
            let loc = -(dx * 0.4 + dy * 0.8);
            // leaf texture: small 3px strokes
            let (lx, ly) = ((px + (py / 3) * 2) / 3, py / 3);
            let leaf = (hf(lx, ly, seed + 5) - 0.5) * 0.95 + if py % 3 == 0 { 0.18 } else if py % 3 == 2 { -0.2 } else { 0.0 };
            let l = 2.7 + glob * 1.3 + loc * 1.15 + leaf - if d > 0.82 { 0.7 } else { 0.0 };
            im.px[k] = r[l.clamp(0.0, 5.0) as usize];
        } }
    }
}

pub fn leaf_col(kind: u8, season: usize) -> u32 {
    match (kind, season) {
        (1, 3) => 0x4a8a78, (1, 2) => 0x3f7a50, (1, _) => 0x3a8058,
        (_, 3) => 0, // bare
        (0, 0) => 0x6cb848, (0, 1) => 0x4c9c40, (0, _) => 0xd8963a,
        (2, 0) => 0x98cc58, (2, 1) => 0x78b44c, (2, _) => 0xf0c848,
        (3, 0) => 0x7cc060, (3, 1) => 0x58a04c, (3, _) => 0xd8502e,
        (11, 0) => 0xf8b8d0, (12, 0) => 0xf8a8b0, (13, 0) => 0x88c868,
        (_, 0) => 0x80c454, (_, 1) => 0x5ca848, _ => 0xc8a040,
    }
}

/// Canopy only, 56x60; its bottom centre sits 20 px above the tile's bottom edge. Sways separately from the trunk.
pub fn tree_top(kind: u8, season: usize, fruit: u8) -> Img {
    let mut im = Img::new(56, 60);
    let col = leaf_col(kind, season);
    if kind == 1 {
        for (i, (y, w)) in [(48.0, 21.0), (37.0, 18.5), (27.0, 15.0), (17.0, 11.0), (9.0, 6.5)].iter().enumerate() {
            let r = [tone(rgb(col), -2.4), tone(rgb(col), -1.2), rgb(col), tone(rgb(col), 1.0), tone(rgb(col), 1.9)];
            for x in -(*w as i32)..=*w as i32 { let t = x as f32 / w; let drop = t.abs().powf(1.6) * 5.0 + (hash(x / 3, i as i32, 3) % 3) as f32; let top = y - 17.0 * (1.0 - t.abs()) - 2.0; for py in top as i32..(y + drop) as i32 { let v = (py as f32 - top) / (y + drop - top); let l = 3.6 - v * 2.6 - t * 1.0 + (hf(28 + x + py % 2, py / 2, 7) - 0.5) * 1.7; im.set(28 + x, py, r[l.clamp(0.0, 4.0) as usize]) } }
        }
        im.outline();
        if season == 3 { let s = im.clone(); for y in 0..60 { for x in 0..56 { if s.on(x, y) && hf(x / 2, y / 2, 12) > 0.42 + (y % 11) as f32 * 0.05 { im.set(x, y, if hf(x, y, 1) > 0.3 { rgb(0xf4f8ff) } else { rgb(0xc8d8f0) }) } } } }
        return im;
    }
    if col == 0 {
        let b = ramp(if kind == 2 { 0xd8d0d4 } else { 0x7a5a50 });
        fn br(im: &mut Img, b: &[u32; 5], x: f32, y: f32, a: f32, l: f32, w: f32, d: i32) {
            let (nx, ny) = (x + a.cos() * l, y + a.sin() * l);
            im.thick(x, y, nx, ny, w, b[2]); im.line(x as i32 + 1, y as i32, nx as i32 + 1, ny as i32, b[1]);
            im.set(nx as i32, ny as i32 - 1, rgb(0xf4f8ff)); im.set(nx as i32 - 1, ny as i32 - 1, rgb(0xf4f8ff));
            if d > 0 { let h = hf(x as i32 * 7 + d, y as i32, 5); br(im, b, nx, ny, a - 0.35 - h * 0.35, l * 0.76, w * 0.68, d - 1); br(im, b, nx, ny, a + 0.35 + (1.0 - h) * 0.35, l * 0.72, w * 0.68, d - 1) }
        }
        br(&mut im, &b, 28.0, 59.0, -1.57, 13.0, 2.4, 4);
        im.outline();
        let s = im.clone(); for y in 1..60 { for x in 0..56 { if s.on(x, y) && !s.on(x, y - 1) && hash(x, y, 4) % 3 != 0 { im.set(x, y, rgb(0xeef4ff)) } } }
        return im;
    }
    let s = kind as u32 * 13 + 3;
    let mut c = vec![(28.0, 48.0, 11.0), (14.0, 44.0, 10.5), (42.0, 44.0, 10.5), (9.0, 32.0, 8.5), (47.0, 32.0, 8.5), (28.0, 34.0, 14.0), (17.0, 22.0, 11.0), (39.0, 22.0, 11.0), (28.0, 14.0, 12.0)];
    if kind == 2 { for p in &mut c { p.0 = 28.0 + (p.0 - 28.0) * 0.78; } }
    if kind >= 10 { for p in &mut c { p.1 = 58.0 - (58.0 - p.1) * 0.84; p.0 = 28.0 + (p.0 - 28.0) * 1.05 } }
    foliage(&mut im, &c, col, s, (28.0, 32.0, 27.0, 28.0));
    im.outline();
    if kind >= 10 {
        let fc = [0xe03c38u32, 0xc8203c, 0xffb088, 0xff9a30, 0x7a4ab0, 0xc8d850][(kind - 10) as usize % 6];
        for (x, y) in [(16, 40), (38, 42), (28, 26), (14, 28), (43, 30), (27, 48)].iter().take(fruit as usize * 2) { im.ball(*x as f32, *y as f32, 3.0, 3.0, fc); im.set(x - 1, y - 2, rgb(0xffffff)); im.set(*x, y - 4, rgb(0x4a3428)) }
        if season == 0 && kind != 11 && kind != 12 { for i in 0..24 { let (x, y) = (8 + (hash(i, 1, s) % 40) as i32, 12 + (hash(i, 2, s) % 40) as i32); if im.on(x, y) && im.on(x + 1, y + 1) { im.set(x, y, rgb(0xffffff)); im.set(x + 1, y, rgb(0xffe0ec)) } } }
    } else if season == 0 && kind == 3 { for i in 0..12 { let (x, y) = (8 + (hash(i, 1, s) % 40) as i32, 12 + (hash(i, 2, s) % 40) as i32); im.over(x, y, rgb(0xf8d0a0)) } }
    im
}
/// Trunk, 28x30.
pub fn tree_trunk(kind: u8) -> Img {
    let mut im = Img::new(28, 30);
    let r = ramp(match kind { 1 => 0x6a4838, 2 => 0xe0d8d8, 3 => 0x8a5a48, _ => 0x8a6040 });
    for y in 0..29 { let t = y as f32 / 29.0; let w = 4.2 + (t * t * t) * 5.0; for x in (14.0 - w) as i32..=(14.0 + w - 1.0) as i32 { if y > 26 && (x + 1) % 5 == 0 { continue } let d = (x as f32 - 14.0) / w; let bark = hf(x, y / 4, 6 + kind as u32) - 0.5; let l = 2.6 - d * 1.5 + bark * 1.7 - if y < 9 { 1.4 } else { 0.0 }; im.set(x, y, r[l.clamp(0.0, 4.0) as usize]) } }
    if kind == 2 { for i in 0..9 { let y = 5 + (hash(i, 3, 3) % 22) as i32; let x = 10 + (hash(i, 4, 3) % 6) as i32; im.over(x, y, rgb(0x4a4048)); im.over(x + 1, y, rgb(0x4a4048)) } }
    im.outline();
    im
}
/// Growth stages 0..=3 of a tree, 24x32.
pub fn sapling(kind: u8, stage: u8, season: usize) -> Img {
    let mut im = Img::new(24, 34);
    let col = match leaf_col(kind, season) { 0 => 0xa89080, c => c };
    let w = ramp(0x8a6040);
    match stage {
        0 => { im.ell(12.0, 31.0, 4.0, 1.8, rgb(0x7a5038)); im.rect(12, 27, 1, 4, ramp(0x6cb848)[1]); im.rect(10, 26, 2, 2, ramp(0x6cb848)[3]); im.rect(13, 25, 2, 2, ramp(0x6cb848)[2]) }
        1 => { im.line(12, 32, 12, 22, w[1]); foliage(&mut im, &[(9.0, 25.0, 3.6), (15.0, 24.0, 3.6), (12.0, 20.0, 4.0)], col, 4, (12.0, 23.0, 7.0, 7.0)) }
        2 => { im.rect(11, 20, 3, 13, w[2]); im.rect(13, 20, 1, 13, w[1]); foliage(&mut im, &[(7.0, 21.0, 5.0), (17.0, 21.0, 5.0), (12.0, 14.0, 6.5)], col, 4, (12.0, 18.0, 11.0, 10.0)) }
        _ => { im.rect(10, 20, 4, 13, w[2]); im.rect(13, 20, 1, 13, w[1]); foliage(&mut im, &[(7.0, 20.0, 6.0), (17.0, 20.0, 6.0), (6.0, 13.0, 5.5), (18.0, 13.0, 5.5), (12.0, 9.0, 7.5)], col, 4, (12.0, 14.0, 12.0, 14.0)) }
    }
    im.outline();
    im
}

/// kind follows `sim::world::ROCKS`; `biome` tints the stone.
pub fn rock(kind: u8, biome: u32, alt: bool) -> Img {
    let base = [0x9a98a8u32, 0x7a98a8, 0x988878, 0x7a5a60, 0x8a84b0][biome.min(4) as usize];
    let big = kind == 9;
    let mut im = if big { Img::new(36, 34) } else { Img::new(20, 20) };
    let r = ramp(base);
    let k = if big { 1.8 } else { 1.0 };
    let p = |x: f32, y: f32| (x * k, y * k);
    if alt { im.blob(&[p(1.5, 15.0), p(2.5, 10.0), p(6.0, 7.5), p(9.0, 3.5), p(14.0, 3.0), p(16.5, 8.0), p(18.5, 12.0), p(17.5, 17.0), p(10.0, 18.5), p(4.0, 18.0)], r[2]) } else { im.blob(&[p(2.0, 14.0), p(3.0, 8.0), p(7.0, 4.0), p(13.0, 4.5), p(17.5, 9.0), p(18.0, 15.0), p(13.0, 18.0), p(5.0, 18.0)], r[2]) }
    let s = im.clone();
    for y in 0..im.h { for x in 0..im.w { if s.on(x, y) { let (fx, fy) = (x as f32 / k, y as f32 / k); let facet = if fx + fy < 15.0 { 1.4 } else if fx > 12.5 { -1.0 } else if fy > 14.0 { -0.6 } else { 0.1 }; let l = 2.0 + facet + (hf(x / 2, y / 2, 8) - 0.5) * 0.9; im.set(x, y, r[l.clamp(0.0, 4.0) as usize]) } } }
    // planes meeting in a ridge, then a hairline crack low on the shaded side
    let q = |a: f32, b: f32| ((a * k) as i32, (b * k) as i32);
    let ln = |im: &mut Img, a: (i32, i32), b: (i32, i32), c: u32| im.line(a.0, a.1, b.0, b.1, c);
    if alt { ln(&mut im, q(9.0, 4.5), q(11.5, 9.0), r[4]); ln(&mut im, q(11.5, 9.0), q(9.5, 16.0), r[1]); ln(&mut im, q(11.5, 9.0), q(16.5, 11.0), r[1]); ln(&mut im, q(3.5, 11.0), q(6.0, 9.0), r[4]) }
    else { ln(&mut im, q(4.5, 9.0), q(8.0, 5.5), r[4]); ln(&mut im, q(12.0, 6.0), q(13.5, 11.0), r[1]); ln(&mut im, q(13.5, 11.0), q(12.0, 17.0), r[1]); ln(&mut im, q(5.0, 14.0), q(7.0, 15.0), r[1]) }
    let ore = match kind { 1 => Some(0xe07838u32), 2 => Some(0xc8b8b0), 3 => Some(0xdce8f8), 4 => Some(0xffd040), 5 => Some(0x58e8d0), 7 => Some(0x2a2634), _ => None };
    if let Some(c) = ore { for (x, y, s) in [(6.0, 8.5, 2.2), (12.5, 7.0, 1.9), (14.0, 12.5, 2.2), (8.0, 14.5, 1.9)] { im.ball(x, y, s, s * 0.9, c); im.set(x as i32 - 1, y as i32 - 1, if kind == 7 { rgb(0x6a6478) } else { rgb(0xffffff) }) } }
    if kind == 6 { for (x, y, h, c) in [(6.0, 9.0, 6.0, 0xe860a0u32), (10.0, 7.0, 7.0, 0x70b8f8), (14.0, 9.5, 5.5, 0x80e890)] { im.poly(&[(x, y - h), (x + 2.4, y - 2.0), (x + 1.4, y + 2.0), (x - 1.4, y + 2.0), (x - 2.4, y - 2.0)], rgb(c)); im.line(x as i32 - 1, (y - h) as i32 + 3, x as i32 - 1, y as i32, tone(rgb(c), 2.0)) } }
    if kind == 8 { im.ball(10.0, 11.0, 5.0, 4.6, 0xb8a088); for (x, y) in [(8, 9), (11, 12), (12, 9)] { im.rect(x, y, 2, 2, rgb(0x7a6458)) } }
    if big { for i in 0..14 { let (x, y) = (6 + (hash(i, 1, 9) % 22) as i32, 7 + (hash(i, 2, 9) % 8) as i32); im.over(x, y, rgb(0x7aa858)); im.over(x + 1, y, rgb(0x98c868)) } }
    im.outline();
    im
}

/// A growing crop, 20x36 (gourds and heads are wider at the base).
pub fn crop(form: &str, id: &str, stage: usize, n: usize, ripe: bool, dead: bool, a: u32, b: u32) -> Img {
    let mut im = Img::new(20, 36);
    let gy = 32;
    let gcol = match id { "winterroot" | "icemelon" | "snowpea" => 0x68b0a0, "frostkale" => 0x4a9090, "eggplant" => 0x6a9a50, "beet" => 0x6a9a4c, _ => 0x5cae48 };
    if dead {
        let r = ramp(0x9a7a58);
        for (x, dx, h) in [(8, -3, 6), (10, 0, 9), (12, 3, 5)] { im.line(x, gy, x + dx, gy - h, r[2]); im.line(x + dx, gy - h, x + dx * 2, gy - h + 2, r[1]) }
        im.outline(); return im;
    }
    let g = ramp(gcol);
    let t = if n == 0 { 1.0 } else { stage as f32 / n as f32 };
    if stage == 0 { for (x, y) in [(5, 31), (10, 32), (14, 31), (8, 33)] { im.rect(x, y, 2, 1, rgb(0xe8d8a0)); im.set(x, y + 1, rgb(0xa08858)) } return im }
    if stage == 1 && n > 2 && form != "trellis" { im.line(10, gy, 10, gy - 4, g[1]); im.poly(&[(10.0, 28.0), (5.0, 25.0), (6.0, 29.0)], g[3]); im.poly(&[(10.0, 28.0), (15.0, 25.0), (14.0, 29.0)], g[2]); im.outline(); return im }
    let ball = |im: &mut Img, x: f32, y: f32, s: f32, c: u32| { im.ball(x, y, s, s, c); im.set(x as i32 - 1, y as i32 - 1, tone(rgb(c), 2.4)) };
    let leaf = |im: &mut Img, x: f32, y: f32, dx: f32, dy: f32, w: f32, sh: usize| { im.poly(&[(x, y), (x + dx * 0.5 - dy.abs() * 0.15 * w, y + dy * 0.6 - w), (x + dx, y + dy), (x + dx * 0.55, y + dy * 0.4 + w)], g[sh]); im.line(x as i32, y as i32, (x + dx * 0.8) as i32, (y + dy * 0.8) as i32, g[sh.saturating_sub(1)]) };
    match form {
        "root" => {
            let h = 6.0 + t * 8.0;
            for (dx, k, s) in [(-7.0, 0.6, 1), (7.0, 0.6, 1), (-4.5, 0.9, 2), (4.5, 0.9, 2), (0.0, 1.1, 3)] { leaf(&mut im, 10.0, gy as f32 - 1.0, dx * (0.5 + t * 0.5), -h * k, 1.6 + t, s) }
            if id == "beet" { im.line(10, gy, 10, gy - 6, rgb(0xc03060)); im.line(9, gy, 6, gy - 6, rgb(0xc03060)) }
            if ripe { im.ball(10.0, gy as f32, 4.4, 3.4, a); im.rect(7, gy - 3, 6, 1, ramp(b)[2]) }
        }
        "head" => {
            let s = 3.0 + t * 5.0;
            for i in 0..7 { let an = 3.4 + i as f32 / 6.0 * 2.6; im.ell(10.0 + an.cos() * s * 0.72, gy as f32 - 2.0 + an.sin() * s * 0.6, s * 0.5, s * 0.5, ramp(if ripe { b } else { gcol })[1 + (i % 2) as usize]) }
            im.ball(10.0, gy as f32 - s * 0.6, s * 0.82, s * 0.8, if ripe { a } else { gcol });
            if ripe { let r = ramp(b); im.line(10, gy - 9, 10, gy - 1, r[2]); im.line(10, gy - 5, 6, gy - 8, r[2]); im.line(10, gy - 4, 14, gy - 7, r[2]); if id == "artichoke" { for i in 0..4 { for j in 0..3 { im.over(5 + i * 3 + j % 2, gy - 8 + j * 3, r[3]) } } } }
        }
        "bush" => {
            let s = 4.0 + t * 4.0;
            foliage(&mut im, &[(6.5, gy as f32 - s * 0.6, s * 0.75), (13.5, gy as f32 - s * 0.6, s * 0.75), (10.0, gy as f32 - s * 1.3, s * 0.85)], gcol, 9, (10.0, gy as f32 - s, 10.0, 10.0));
            if t > 0.7 && !ripe { for (x, y) in [(6, 24), (13, 25), (10, 19)] { im.rect(x, y, 2, 2, rgb(0xffffff)); im.set(x, y, rgb(0xffe880)) } }
            if ripe { let big = matches!(id, "pepper" | "eggplant" | "starfruit"); for (x, y) in [(5.5, 26.0), (13.5, 27.0), (10.0, 21.0), (9.0, 30.0), (15.0, 22.0)] { if big { im.ball(x, y + 0.5, 2.0, 3.0, a) } else { ball(&mut im, x, y, 2.2, a) } } }
        }
        "trellis" => {
            let w = ramp(0xb08050);
            for x in [3, 16] { im.rect(x, 6, 2, 27, w[2]); im.rect(x + 1, 6, 1, 27, w[1]) }
            for y in [9, 17, 25] { im.rect(2, y, 17, 1, w[3]); im.rect(2, y + 1, 17, 1, w[1]) }
            let top = gy as f32 - 4.0 - t * 20.0;
            let mut c = vec![]; let mut y = gy as f32 - 3.0; let mut i = 0; while y > top { c.push((6.0 + (i % 3) as f32 * 4.0, y, 3.0 + t)); y -= 2.4; i += 1 }
            foliage(&mut im, &c, gcol, 11, (10.0, 20.0, 10.0, 16.0));
            if t > 0.7 && !ripe { for (x, y) in [(6, 14), (13, 19), (9, 24)] { im.rect(x, y, 2, 2, rgb(0xfff4c0)) } }
            if ripe { for (x, y) in [(6.0, 12.0), (13.5, 15.0), (7.5, 20.0), (14.0, 24.0), (6.0, 28.0)] { match id { "pea" | "snowpea" => { im.thick(x - 1.0, y - 2.0, x + 1.0, y + 3.0, 1.2, ramp(a)[3]); im.line(x as i32, y as i32 - 1, x as i32 + 1, y as i32 + 2, ramp(b)[1]) } "grape" => { for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, 2.0), (0.0, 4.0)] { ball(&mut im, x + dx, y + dy, 1.7, a) } } _ => ball(&mut im, x, y, 2.9, a) } } }
        }
        "flower" => {
            let h = (5.0 + t * 11.0) as i32;
            for (x, k) in [(10, 0), (5, 4), (15, 3)] {
                let top = gy - h + k; im.line(x, gy, x, top, g[1]); leaf(&mut im, x as f32, gy as f32 - 2.0, -3.0, -3.0, 1.2, 2); leaf(&mut im, x as f32, gy as f32 - 3.0, 3.0, -3.0, 1.2, 3);
                let (fx, fy) = (x as f32 + 0.5, top as f32);
                if !ripe { if t > 0.6 { im.ball(fx, fy, 1.8, 2.2, a) } continue }
                let r = ramp(a);
                match id {
                    "tulip" => { im.poly(&[(fx - 3.0, fy - 3.0), (fx - 1.0, fy - 1.5), (fx, fy - 4.5), (fx + 1.0, fy - 1.5), (fx + 3.0, fy - 3.0), (fx + 2.5, fy + 2.0), (fx, fy + 3.0), (fx - 2.5, fy + 2.0)], r[2]); im.rect(fx as i32 - 1, fy as i32 - 2, 2, 4, r[3]) }
                    "lavender" => for q in 0..4 { im.ball(fx, fy - 2.0 + q as f32 * 2.2, 1.9, 1.5, a) },
                    "snowdrop" => { im.poly(&[(fx, fy - 2.0), (fx + 3.0, fy + 3.0), (fx, fy + 4.0), (fx - 3.0, fy + 3.0)], r[2]); im.set(fx as i32, fy as i32 - 2, g[2]) }
                    "sunflower" => { for q in 0..10 { let an = q as f32 * 0.628; im.ell(fx + an.cos() * 3.4, fy + an.sin() * 3.4, 1.4, 1.4, r[2 + (q % 2) as usize]) } im.ball(fx, fy, 2.3, 2.3, b) }
                    _ => { for q in 0..5 { let an = q as f32 * 1.256 - 1.57; im.ball(fx + an.cos() * 2.3, fy + an.sin() * 2.3, 1.7, 1.7, a) } im.ell(fx, fy, 1.4, 1.4, ramp(b)[3]) }
                }
            }
        }
        "stalks" => { let h = 5.0 + t * 12.0; let c = ramp(if t > 0.5 { a } else { gcol }); for (x, dx) in [(7.0, -3.0), (10.0, 0.0), (13.0, 3.0)] { im.thick(x, gy as f32, x + dx, gy as f32 - h, 1.2, c[2]); im.line(x as i32, gy, (x + dx) as i32, (gy as f32 - h) as i32, c[3]); im.ball(x + dx, gy as f32 - h, 3.0 + t * 1.6, 2.4 + t * 1.4, if t > 0.5 { b } else { gcol }) } }
        "corn" => {
            let h = 6.0 + t * 24.0; im.rect(9, gy - h as i32, 3, h as i32, g[2]); im.rect(11, gy - h as i32, 1, h as i32, g[1]);
            let mut y = 3.0; let mut s = 1.0; while y < h - 1.0 { leaf(&mut im, 10.0 + s, gy as f32 - y, s * 7.0, -4.0, 1.3, if s > 0.0 { 2 } else { 3 }); y += 5.0; s = -s }
            if t > 0.7 { for i in 0..3 { im.line(10, gy - h as i32, 8 + i * 2, gy - h as i32 - 3, rgb(0xe8d080)) } }
            if ripe { for (x, y) in [(7.0, 20.0), (14.0, 14.0)] { im.ball(x, y, 2.2, 4.2, a); for k in 0..3 { im.over(x as i32 - 1 + k % 2, y as i32 - 2 + k * 2, rgb(0xfff4b0)) } im.poly(&[(x - 2.5, y), (x, y + 5.0), (x + 2.5, y), (x, y + 2.0)], g[1]) } }
        }
        "grain" => { let h = 5.0 + t * 15.0; for i in 0..6 { let x = 3 + i * 3; let dx = ((i % 3) - 1) as i32; let c = if ripe { ramp(if id == "amaranth" { 0x9a8a48 } else { 0xd0a848 }) } else { g }; let k = h as i32 - (i % 2) as i32 * 2; im.line(x, gy, x + dx, gy - k, c[1 + (i % 2) as usize]); if t > 0.7 { let e = ramp(if ripe { a } else { gcol }); for q in 0..5 { im.rect(x + dx - (q % 2), gy - k + q, 2, 1, e[3 - (q % 2) as usize]) } } } }
        _ => {
            let s = 4.0 + t * 3.0;
            for (x, y) in [(6.0, 0.0), (14.0, 0.0), (10.0, -3.0)] { im.ell(x, gy as f32 + y - 3.0, s * 0.8, s * 0.6, g[1]); im.ell(x - 0.5, gy as f32 + y - 3.7, s * 0.65, s * 0.45, g[2]); im.set(x as i32 - 1, gy + y as i32 - 5, g[4]) }
            if t > 0.7 && !ripe { im.ball(10.0, gy as f32 - 4.0, 3.5, 3.0, gcol); im.rect(4, gy - 7, 3, 3, rgb(0xffd850)) }
            if ripe { let r = ramp(a); im.ball(10.0, gy as f32 - 4.5, 8.5, 6.8, a); for (x, k) in [(4, 1), (7, 0), (13, 0), (16, -1)] { im.line(x, gy - 9, x - k * 1, gy, if id == "pumpkin" { r[1] } else { ramp(b)[if x > 10 { 1 } else { 2 }] }) } im.rect(5, gy - 9, 2, 2, r[4]); im.rect(9, gy - 13, 3, 3, g[1]); im.rect(9, gy - 13, 2, 1, g[3]) }
        }
    }
    im.outline();
    im
}

pub fn weed(v: u8, season: usize) -> Img {
    let mut im = Img::new(18, 18);
    let g = ramp([0x5a9c40, 0x4a8a3c, 0xa8803c, 0x98a898][season]);
    match v { 0 => for (dx, h) in [(-6, 8), (-3, 12), (0, 14), (3, 11), (6, 8)] { im.line(9, 17, 9 + dx, 17 - h, g[2 + (dx.abs() % 2) as usize]); im.line(10, 17, 10 + dx, 17 - h, g[1]) },
        1 => { for (x, y) in [(5.0, 12.0), (13.0, 12.0), (9.0, 8.0)] { im.ball(x, y, 4.2, 3.6, [0x5a9c40, 0x4a8a3c, 0xa8803c, 0x98a898][season]) } for (x, y) in [(4, 9), (12, 9), (9, 5)] { im.rect(x, y, 2, 2, rgb([0xf0a0d0, 0xb080e0, 0xd05840, 0xd8e8f8][season])) } }
        _ => { im.line(9, 17, 9, 6, g[1]); for y in [7, 10, 13] { im.poly(&[(9.0, y as f32), (3.0, y as f32 - 3.0), (4.0, y as f32 + 2.0)], g[3]); im.poly(&[(10.0, y as f32), (16.0, y as f32 - 3.0), (15.0, y as f32 + 2.0)], g[2]) } im.rect(8, 3, 3, 3, rgb([0xffe060, 0xffffff, 0xd87838, 0xe8f0f8][season])) } }
    im.outline(); im
}
pub fn grass(v: u8, season: usize) -> Img {
    let mut im = Img::new(18, 18);
    let g = ramp([0x78c048, 0x58a03c, 0xc89840, 0xb8c8c0][season]);
    for i in 0..9 { let x = 1 + i * 2; let h = 6 + (hash(i, v as i32, 3) % 8) as i32; let d = (hash(i, v as i32, 5) % 3) as i32 - 1; im.line(x, 17, x + d, 17 - h, g[1 + (i % 3) as usize]); im.set(x + d, 17 - h, g[4]) }
    im.outline(); im
}
/// Twig, stumps, diggable spots and everything else that can lie on the ground.
pub fn ground_obj(kind: &str, biome: u32, on: bool, frame: u8) -> Img {
    let w = ramp(WOOD);
    let mut im = Img::new(20, 24);
    match kind {
        "twig" => { im.thick(3.0, 19.0, 16.0, 14.0, 1.6, w[2]); im.line(3, 20, 16, 15, w[1]); im.line(9, 17, 7, 12, w[2]); im.line(12, 15, 15, 10, w[1]); im.ell(3.5, 19.5, 1.6, 1.6, rgb(0xe8c890)); im.rect(14, 9, 2, 2, rgb(0x7ab850)) }
        "stump" => { cyl(&mut im, 4, 13, 12, 9, 0x8a6040); im.rect(2, 19, 3, 3, w[1]); im.rect(15, 19, 3, 3, w[0]); im.ell(10.0, 13.0, 6.5, 3.6, rgb(0xe0b880)); im.ell(10.0, 13.0, 4.2, 2.2, rgb(0xc89860)); im.ell(10.0, 13.0, 2.0, 1.0, rgb(0xe8c890)) }
        "bigstump" => { im = Img::new(36, 32); cyl(&mut im, 6, 14, 24, 15, 0x7a5840); im.poly(&[(6.0, 22.0), (1.0, 30.0), (10.0, 30.0)], w[1]); im.poly(&[(29.0, 22.0), (35.0, 30.0), (24.0, 30.0)], w[0]); im.ell(18.0, 14.0, 12.5, 6.5, rgb(0xd8a870)); im.ell(18.0, 14.0, 9.0, 4.5, rgb(0xc08e58)); im.ell(18.0, 14.0, 6.0, 3.0, rgb(0xd8a870)); im.ell(18.0, 14.0, 2.6, 1.4, rgb(0xa87848)); for (x, y) in [(8, 17), (11, 24), (26, 20)] { im.rect(x, y, 3, 2, rgb(0x78b050)); im.rect(x + 1, y + 2, 2, 1, rgb(0x588c40)) } im.ball(28.0, 24.0, 3.0, 2.0, 0xd86048) }
        "dig" => { let c = ramp(0xb88a5c); for (x, dy) in [(6, 0), (10, 2), (13, 0)] { let s = if (frame as i32 + x) % 2 == 0 { 0 } else { 1 }; im.line(x, 21, x + s, 16 - dy, c[3]); im.line(x + 1, 21, x + s + 1, 17 - dy, c[1]); im.set(x + s, 15 - dy, rgb(0xf0d0a0)) } }
        "crate" => { let c = [WOOD, 0x7a98a0, 0x8a7a50, 0x8a4a3c, 0x7a70a0][biome.min(4) as usize]; let r = ramp(c); im.rect(2, 7, 16, 15, r[2]); for k in 0..3 { im.rect(2, 7 + k * 5, 16, 1, r[3]); im.rect(2, 11 + k * 5, 16, 1, r[1]) } im.line(4, 20, 15, 9, r[3]); im.line(5, 20, 16, 9, r[1]); beam(&mut im, 2, 7, 3, 15, c); beam(&mut im, 15, 7, 3, 15, c); im.rect(2, 5, 16, 2, r[4]) }
        "ladder" => { im.rect(2, 6, 16, 16, rgb(0x120c1c)); im.rect(1, 5, 18, 2, rgb(0x6a6478)); im.rect(1, 21, 18, 2, rgb(0x4a4458)); beam(&mut im, 5, 3, 2, 19, 0xc89058); beam(&mut im, 13, 3, 2, 19, 0xc89058); for y in [6, 10, 14, 18] { im.rect(7, y, 6, 1, w[4]); im.rect(7, y + 1, 6, 1, w[1]) } }
        "lever" => { im.rect(4, 17, 12, 5, rgb(0x7a7688)); im.rect(4, 17, 12, 1, rgb(0xb0acc0)); im.rect(8, 15, 4, 3, rgb(0x4a4658)); if on { im.thick(10.0, 16.0, 15.0, 8.0, 1.0, rgb(0xc8c4d4)); im.ball(15.0, 7.0, 2.5, 2.5, 0x58d878) } else { im.thick(10.0, 16.0, 5.0, 8.0, 1.0, rgb(0xc8c4d4)); im.ball(5.0, 7.0, 2.5, 2.5, 0xe84848) } }
        "treasure" => { beam(&mut im, 2, 12, 16, 10, 0xa85c30); im.ell_with(10.0, 12.0, 8.0, 6.0, |_, dy, _, y| if dy > 0.0 { 0 } else { ramp(0xc87840)[if y < 8 { 3 } else { 2 }] }); for x in [4, 14] { im.rect(x, 7, 2, 15, rgb(0xf0c040)); im.rect(x + 1, 7, 1, 15, rgb(0xb88420)) } im.rect(2, 12, 16, 1, rgb(0xf0c040)); im.rect(8, 11, 4, 5, rgb(0xffe080)); im.rect(9, 13, 2, 2, rgb(0x4a2c20)) }
        "fountain" => { im = Img::new(28, 34); im.ell(14.0, 26.0, 12.5, 6.0, rgb(0x8a88a0)); im.ell(14.0, 24.5, 12.5, 6.0, rgb(0xb8b4cc)); im.ell(14.0, 24.5, 10.0, 4.4, rgb(if on { 0x5a586a } else { 0x58c8e8 })); if !on { im.ell(12.0, 24.0, 5.0, 1.6, rgb(0xa8f0ff)) } cyl(&mut im, 11, 12, 6, 13, 0xb8b4cc); im.ell(14.0, 12.0, 6.5, 3.0, rgb(0xd0cce0)); im.ball(14.0, 7.0, 3.0, 3.6, 0xd8d4e8); if !on { let o = (frame % 2) as i32; for x in [7, 20] { im.rect(x, 13 + o, 1, 10, rgb(0xc8f4ff)); im.rect(x + 1, 14 - o, 1, 9, rgb(0x78d8f0)) } } }
        "lift" => { im = Img::new(24, 38); im.rect(2, 6, 20, 30, rgb(0x2a2434)); beam(&mut im, 2, 4, 3, 32, 0x8a6a4a); beam(&mut im, 19, 4, 3, 32, 0x8a6a4a); beam(&mut im, 0, 2, 24, 4, 0x9a7a54); for x in [8, 12, 16] { im.rect(x, 12, 1, 21, rgb(0x8a88a0)) } im.rect(5, 12, 14, 1, rgb(0xb0aec0)); im.rect(5, 22, 14, 1, rgb(0xb0aec0)); im.rect(5, 33, 14, 2, rgb(0x6a6878)); im.line(12, 6, 12, 12, rgb(0xd0c8b0)); im.rect(19, 18, 4, 6, rgb(0x5a586a)); im.set(20, 20, rgb(0x60f080)); im.set(20, 22, rgb(0xf06050)) }
        _ => {}
    }
    if kind != "dig" { im.outline() }
    im
}
/// Tilled soil with neighbours joined up. mask bits: 1 up, 2 right, 4 down, 8 left.
pub fn soil(mask: u8, wet: bool, fert: bool) -> Img {
    let mut im = Img::new(16, 16);
    let r = ramp(if wet { 0x74492f } else { 0xb07c4c });
    for y in 0..16 { for x in 0..16 {
        let edge = |on: bool, d: i32| on || d >= 1 + (hash(x / 2 + y / 2, d, 3) % 2) as i32;
        if !(edge(mask & 1 != 0, y) && edge(mask & 8 != 0, x) && edge(mask & 2 != 0, 15 - x) && edge(mask & 4 != 0, 15 - y)) { continue }
        let k = (y + (hash(x / 4, 0, 6) % 2) as i32) % 5;
        let l = match k { 0 => 1, 1 => 3, 2 => 2, 3 => 2, _ => 1 };
        im.set(x, y, if hash(x, y, 31) % 23 == 0 { r[3] } else if hash(x, y, 37) % 19 == 0 { r[1] } else { r[l] });
        if (mask & 1 == 0 && y < 3) || (mask & 8 == 0 && x < 3) { im.set(x, y, r[0]) }
    } }
    if fert { for i in 0..7 { im.over((hash(i, 1, 8) % 16) as i32, (hash(i, 2, 8) % 16) as i32, rgb(0xe8e0b0)) } }
    im
}
/// mask bits: 1 left, 2 right.
pub fn fence(mask: u8, col: u32) -> Img {
    let mut im = Img::new(18, 22);
    let c = col;
    for y in [9, 15] { if mask & 1 != 0 { beam(&mut im, 0, y, 9, 3, c) } if mask & 2 != 0 { beam(&mut im, 9, y, 9, 3, c) } }
    beam(&mut im, 7, 5, 4, 16, c); im.rect(7, 4, 4, 1, ramp(c)[4]); im.rect(8, 3, 2, 1, ramp(c)[3]);
    let l = mask & 1 != 0; let r = mask & 2 != 0;
    im.outline();
    if l { for y in 0..22 { if y < 8 || y > 18 { im.set(0, y, 0) } } } if r { for y in 0..22 { if y < 8 || y > 18 { im.set(17, y, 0) } } }
    im
}

/// Placeable machines and decor. `frame` animates while working.
pub fn machine(id: &str, frame: u8, on: bool) -> Img {
    let mut im = Img::new(18, 30);
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    match id {
        "chest" => { beam(&mut im, 1, 17, 16, 11, 0xb07840); im.rect(1, 12, 16, 6, ramp(0xc88c50)[2]); im.rect(1, 12, 16, 1, ramp(0xc88c50)[4]); im.rect(1, 17, 16, 1, rgb(0x5a3420)); for x in [3, 13] { im.rect(x, 12, 2, 16, rgb(0x8a8898)); im.rect(x, 12, 2, 1, rgb(0xd0cede)) } im.rect(7, 16, 4, 4, rgb(0xf0c848)); im.rect(8, 18, 2, 1, rgb(0x6a4420)) }
        "furnace" => { for y in 0..18 { for x in 0..16 { let v = hf((x + y / 4 % 2 * 3) / 5, y / 4, 4); let r = ramp(0x8a8c98); im.set(1 + x, 10 + y, if y % 4 == 3 || (x + y / 4 % 2 * 3) % 5 == 4 { r[1] } else if v > 0.6 { r[3] } else { r[2] }) } } im.rect(3, 6, 12, 4, rgb(0x7a7888)); im.rect(3, 6, 12, 1, rgb(0xb8b4c4)); im.rect(6, 3, 6, 3, rgb(0x5a5868)); im.rect(5, 18, 8, 8, rgb(0x2a1c24)); im.rect(5, 17, 8, 1, rgb(0x5a5868)); if on { im.rect(6, 21 - o, 6, 5 + o, rgb(0xf06828)); im.rect(7, 22, 4, 4, rgb(0xffc040)); im.rect(8 + o, 23, 1, 3, rgb(0xfff4b0)) } }
        "preserves" => { im.ball(9.0, 20.0, 7.5, 8.0, 0xb06848); im.rect(4, 10, 10, 3, rgb(0xf0d8a8)); im.rect(4, 12, 10, 1, rgb(0xb89868)); im.rect(6, 17, 6, 5, rgb(0xfff0d0)); im.ball(9.0, 19.5, 1.8, 1.6, 0xd83848); if on { im.rect(6 + o * 4, 7, 2, 2, rgb(0xffffff)) } }
        "keg" => { for x in 0..15 { let t = x as f32 / 14.0 * 2.0 - 1.0; let b = ((1.0 - t * t).sqrt() * 2.0) as i32; let r = ramp(0x9a6438); im.rect(1 + x, 12 - b / 2, 1, 15 + b, if x % 4 == 3 { r[1] } else if x < 5 { r[3] } else if x > 11 { r[1] } else { r[2] }) } for y in [14, 23] { im.rect(1, y, 15, 2, rgb(0x6a6878)); im.rect(1, y, 15, 1, rgb(0xa8a6b8)) } im.rect(8, 18, 2, 3, rgb(0xe0b048)); if on { im.rect(8, 8 - o, 1, 2, rgb(0xe8f4ff)); im.rect(6 + o * 3, 6, 1, 1, rgb(0xe8f4ff)) } }
        "cheese_press" | "mayo_maker" | "mill" | "seed_maker" => {
            let c = match id { "mayo_maker" => 0xc8c8d8, "mill" => 0xa8a8b0, "seed_maker" => 0x78a058, _ => 0xa87848 };
            beam(&mut im, 2, 24, 14, 4, 0x7a5438); beam(&mut im, 2, 6, 2, 20, 0x9a6c44); beam(&mut im, 14, 6, 2, 20, 0x9a6c44); beam(&mut im, 1, 4, 16, 3, 0x9a6c44);
            if id == "mill" { im.ball(9.0, 20.0, 6.0, 3.6, c); im.ell(9.0, 15.0 + o as f32 * on as i32 as f32, 6.0, 3.0, ramp(c)[3]); im.ell(9.0, 15.0, 1.5, 0.8, rgb(0x302838)); im.line(9, 14, 14, 9 + o, w[1]) }
            else { cyl(&mut im, 5, 16, 8, 8, c); im.ell(9.0, 16.0, 4.0, 1.6, ramp(match id { "mayo_maker" => 0xfff8dc, "seed_maker" => 0xe0f0a0, _ => 0xf8d050 })[2]); im.rect(8, 7, 2, if on { 7 + o } else { 6 }, rgb(0xb0aec0)); im.rect(5, if on { 13 + o } else { 12 }, 8, 2, rgb(0x8a6a50)); im.rect(6, 2, 6, 2, rgb(0xb0aec0)) }
        }
        "loom" => { beam(&mut im, 1, 5, 3, 23, WOOD); beam(&mut im, 14, 5, 3, 23, WOOD); beam(&mut im, 1, 4, 16, 3, WOOD); beam(&mut im, 1, 22, 16, 3, WOOD); for x in 4..14 { im.rect(x, 7, 1, 15, rgb(if x % 2 == 0 { 0xf4ecf8 } else { 0xc8b8e0 })) } im.rect(4, 15, 10, 7, rgb(0xb8a0e0)); for x in 4..14 { if (x / 2) % 2 == 0 { im.rect(x, 17, 1, 2, rgb(0xf0c0e0)) } } if on { im.rect(5 + o * 5, 13, 4, 2, w[4]) } }
        "bee_house" => { beam(&mut im, 3, 24, 2, 4, 0x7a5438); beam(&mut im, 13, 24, 2, 4, 0x7a5438); beam(&mut im, 2, 15, 14, 5, 0xf0c050); beam(&mut im, 2, 20, 14, 5, 0xe8b440); im.poly(&[(0.0, 15.0), (3.0, 9.0), (15.0, 9.0), (18.0, 15.0)], ramp(0xa87038)[2]); im.rect(3, 9, 12, 1, ramp(0xa87038)[4]); im.rect(6, 22, 6, 1, rgb(0x3a2430)); im.rect(7, 17, 4, 1, rgb(0x3a2430)); for (x, y) in [(3 + o * 2, 6), (14 - o, 12)] { im.rect(x, y, 2, 1, rgb(0xffd840)); im.set(x + 1, y, rgb(0x2a2030)) } }
        "sprinkler" | "sprinkler2" | "sprinkler3" => { let c = match id { "sprinkler" => 0xc8703c, "sprinkler2" => 0xc4d0e4, _ => 0x58d8c8 }; im.ell(9.0, 26.0, 5.5, 2.4, ramp(c)[1]); cyl(&mut im, 7, 19, 4, 7, c); beam(&mut im, 3, 17, 12, 2, c); im.ball(9.0, 16.0, 2.8, 2.4, c); im.rect(2, 16, 2, 4, rgb(0xa0d8f0)); im.rect(14, 16, 2, 4, rgb(0xa0d8f0)) }
        "scarecrow" => { im = Img::new(24, 40); beam(&mut im, 11, 14, 2, 25, 0x9a6c44); beam(&mut im, 2, 18, 20, 2, 0x9a6c44); im.poly(&[(5.0, 16.0), (19.0, 16.0), (18.0, 30.0), (6.0, 30.0)], rgb(0xc05838)); for y in [19, 24, 29] { im.rect(6, y, 12, 1, rgb(0xe8a060)) } for x in [8, 14] { im.rect(x, 16, 1, 14, rgb(0x8a3a28)) } for x in [1, 2, 21, 22] { im.rect(x, 17 + x % 2, 1, 5, rgb(0xf0d070)) } im.ball(12.0, 10.0, 5.0, 5.0, 0xe8d0a0); im.set(10, 10, rgb(0x2a2030)); im.set(14, 10, rgb(0x2a2030)); im.rect(10, 12, 5, 1, rgb(0x7a4a3a)); im.ell(12.0, 6.5, 8.0, 2.2, rgb(0xe0bc50)); im.ball(12.0, 4.5, 4.4, 3.8, 0xe0bc50); im.rect(8, 6, 9, 1, rgb(0xa03c38)) }
        "torch" => { beam(&mut im, 8, 14, 3, 14, 0xa87040); im.rect(7, 12, 5, 3, rgb(0x5a4a50)); let f = o as f32; im.blob(&[(9.5, 1.0 + f), (12.5, 7.0), (12.0, 11.0), (9.5, 13.0), (7.0, 11.0), (6.5, 7.0 + f)], rgb(0xf07828)); im.blob(&[(9.5 + f, 5.0), (11.0, 9.0), (9.5, 12.0), (8.0, 9.0)], rgb(0xffd860)) }
        "lamp_post" => return prop("lamppost", 0, 0, frame, on, ""),
        "fence" => return fence(3, 0xb8804c),
        "stone_path" | "wood_path" => { im = Img::new(16, 16); if id == "stone_path" { im.rect(0, 0, 16, 16, rgb(0x8a8c98)); for (x, y, w, h) in [(0, 0, 9, 7), (10, 0, 6, 5), (0, 8, 5, 8), (6, 8, 10, 8), (10, 6, 6, 1)] { beam(&mut im, x, y, w, h, 0xb0b4c0) } } else { for y in 0..4 { beam(&mut im, 0, y * 4, 16, 4, if y % 2 == 0 { 0xb8804c } else { 0xc48c58 }); im.set(1, y * 4 + 2, rgb(0x5a3a28)); im.set(14, y * 4 + 2, rgb(0x5a3a28)) } } return im }
        "flower_pot" => { im.poly(&[(3.0, 18.0), (15.0, 18.0), (13.0, 28.0), (5.0, 28.0)], ramp(0xc87850)[2]); im.rect(2, 17, 14, 3, ramp(0xc87850)[3]); im.rect(11, 20, 3, 7, ramp(0xc87850)[1]); for (x, y) in [(5.0, 13.0), (9.0, 11.0), (13.0, 13.0)] { im.ball(x, y + 2.0, 3.4, 3.0, 0x5aae48); im.ball(x, y, 2.4, 2.2, [0xf07090, 0xffd850, 0xf08838, 0xe8f4ff][frame as usize % 4]); im.set(x as i32, y as i32, rgb(0xfff4c0)) } }
        "garden_bench" => return prop("bench", 0, 0, 0, false, ""),
        "moth_statue" => { im = Img::new(24, 36); beam(&mut im, 5, 28, 14, 6, 0xa8a8c0); beam(&mut im, 7, 24, 10, 4, 0xb8b8d0); let r = ramp(0xc4c4dc); for s in [-1.0, 1.0] { im.poly(&[(12.0, 14.0), (12.0 + s * 10.0, 4.0), (12.0 + s * 11.0, 13.0), (12.0 + s * 7.0, 22.0)], r[if s < 0.0 { 3 } else { 2 }]); im.ell(12.0 + s * 7.0, 11.0, 2.2, 2.2, rgb(0xfff0a0)) } im.ball(12.0, 15.0, 2.8, 8.0, 0xc4c4dc); im.line(11, 7, 8, 2, r[3]); im.line(13, 7, 16, 2, r[2]) }
        _ => im.ball(9.0, 20.0, 7.0, 7.0, 0xff00ff),
    }
    im.outline();
    im
}

fn blossom(im: &mut Img, x0: i32, y0: i32, w: i32, h: i32, season: usize, seed: u32) {
    let pal = [[0xf07898u32, 0xffe070, 0xffffff, 0xb088f0], [0xf05048, 0xffb030, 0xffffff, 0x6090f0], [0xf09030, 0xc84878, 0xffd860, 0xa04838], [0xf4f8ff, 0xd83848, 0xc0e0f0, 0xf4f8ff]][season];
    let g = ramp([0x5cb048, 0x489840, 0x8a9a40, 0x6a9080][season]);
    for i in 0..w * h / 5 { let (x, y) = (x0 + (hash(i, 1, seed) % w as u32) as i32, y0 + (hash(i, 2, seed) % h as u32) as i32); im.line(x, y + 3, x + (i % 3) - 1, y, g[1 + (i % 3) as usize]) }
    let mut pts: Vec<_> = (0..w * h / 26).map(|i| (y0 - 1 + (hash(i, 3, seed) % h as u32) as i32, x0 + 1 + (hash(i, 4, seed) % (w - 2) as u32) as i32, i)).collect(); pts.sort();
    for (y, x, i) in pts { let c = pal[(hash(i, 5, seed) % 4) as usize]; let r = ramp(c); im.rect(x - 1, y, 3, 1, r[2]); im.rect(x, y - 1, 1, 3, r[2]); im.set(x - 1, y - 1, r[3]); im.set(x + 1, y + 1, r[1]); im.set(x, y, rgb(if c == 0xffe070 || c == 0xffd860 { 0xc87830 } else { 0xffe880 })) }
}

/// Outdoor and indoor set dressing.
pub fn prop(kind: &str, var: u32, season: usize, frame: u8, lit: bool, style: &str) -> Img {
    let w = ramp(WOOD);
    let o = (frame % 2) as i32;
    let mut im = Img::new(20, 28);
    let mut snowy = season == 3;
    let glow = rgb(if lit { 0xffe890 } else { 0xc8d8d8 });
    match kind {
        "vesper_shrine" => { im = Img::new(52, 66); beam(&mut im, 2, 56, 48, 8, 0x9a98b0); beam(&mut im, 6, 50, 40, 7, 0xb0aec8); for y in [52, 59] { for x in 0..5 { im.rect(6 + x * 9 + y % 2, y, 1, 3, rgb(0x7a7890)) } } let r = ramp(0xc8c4e0); for s in [-1.0f32, 1.0] { im.blob(&[(26.0 + s * 2.0, 28.0), (26.0 + s * 12.0, 6.0), (26.0 + s * 23.0, 8.0), (26.0 + s * 20.0, 24.0), (26.0 + s * 9.0, 32.0)], r[if s < 0.0 { 3 } else { 2 }]); im.blob(&[(26.0 + s * 2.0, 30.0), (26.0 + s * 17.0, 30.0), (26.0 + s * 14.0, 46.0), (26.0 + s * 5.0, 44.0)], r[if s < 0.0 { 2 } else { 1 }]); im.ell(26.0 + s * 15.0, 15.0, 3.6, 3.6, rgb(0x7a6aa8)); im.ell(26.0 + s * 15.0, 15.0, 1.8, 1.8, rgb(if lit { 0xfff4b0 } else { 0xe8e0f8 })) } im.ball(26.0, 34.0, 4.6, 16.0, 0xd8d4ec); im.ball(26.0, 18.0, 5.0, 5.0, 0xd8d4ec); im.line(24, 13, 18, 5, r[3]); im.line(28, 13, 34, 5, r[2]); im.rect(23, 17, 2, 2, rgb(0x4a3a70)); im.rect(28, 17, 2, 2, rgb(0x4a3a70)); im.ball(26.0, 48.0, 5.0, 3.0, 0xf0c050); for i in 0..14 { let (x, y) = (4 + (hash(i, 1, 4) % 44) as i32, 50 + (hash(i, 2, 4) % 12) as i32); im.over(x, y, rgb(0x78a860)); im.over(x + 1, y, rgb(0x5a8c50)) } }
        "shipbin" => { im = Img::new(36, 30); beam(&mut im, 2, 12, 32, 16, 0xb8804c); for x in [10, 18, 26] { im.rect(x, 13, 1, 14, w[1]) } im.rect(1, 7, 34, 6, ramp(0xc89058)[2]); im.rect(1, 7, 34, 1, ramp(0xc89058)[4]); im.rect(1, 12, 34, 1, w[0]); for x in [4, 29] { im.rect(x, 7, 3, 21, rgb(0x6a6878)); im.rect(x, 7, 3, 1, rgb(0xa8a6b8)) } im.rect(13, 16, 10, 8, rgb(0xf4e4c0)); im.rect(15, 19, 5, 2, rgb(0xc85838)); im.poly(&[(19.0, 17.0), (22.0, 20.0), (19.0, 23.0)], rgb(0xc85838)) }
        "well" => { im = Img::new(38, 50); for y in 0..14 { for x in 0..32 { let r = ramp(0xa09cac); let k = (x + y / 5 % 2 * 4) % 8; im.set(3 + x, 34 + y, if y % 5 == 4 || k == 7 { r[1] } else if k < 2 || y % 5 == 0 { r[3] } else { r[2] }) } } im.ell(19.0, 34.0, 16.0, 5.0, rgb(0xc8c4d4)); im.ell(19.0, 34.0, 12.5, 3.6, rgb(0x2a3a5a)); im.ell(17.0, 34.5, 6.0, 1.4, rgb(0x5890c0)); beam(&mut im, 5, 12, 3, 23, 0x8a5c3c); beam(&mut im, 30, 12, 3, 23, 0x8a5c3c); beam(&mut im, 5, 19, 28, 2, 0x9a6c44); im.rect(18, 21, 1, 7, rgb(0xd8c8a0)); beam(&mut im, 15, 27, 7, 6, 0xa87040); let r = ramp(0xb84c44); im.poly(&[(0.0, 14.0), (8.0, 3.0), (30.0, 3.0), (38.0, 14.0)], r[2]); for k in 0..3 { im.rect(8 - k * 3, 5 + k * 4, 22 + k * 6, 1, r[1]) } im.rect(8, 3, 22, 1, r[4]) }
        "flowerbed" => { let ww = if var >= 3000 { 48 } else { 32 }; im = Img::new(ww, 22); im.rect(1, 13, ww - 2, 8, rgb(0x7a4c34)); for x in 0..ww / 5 { beam(&mut im, x * 5, 18, 5, 4, 0xb0a8a8) } blossom(&mut im, 2, 9, ww - 4, 8, season, var); snowy = false }
        // ---- village clutter ----
        "planter" => { im = Img::new(20, 28); cyl(&mut im, 3, 16, 14, 11, 0xa06a40); for y in [18, 24] { im.rect(3, y, 14, 1, rgb(0x5a5468)); im.set(6, y, rgb(0xa8a4b8)) } im.rect(4, 15, 12, 2, rgb(0x5a3a28)); blossom(&mut im, 2, 5, 16, 11, season, var) }
        "barrels" => { im = Img::new(26, 34); let b = machine("keg", 0, false); im.blit(&b, 7, -2); im.blit(&b, -2, 3); im.blit(&ground_obj("crate", 0, false, 0).crop(0, 6, 20, 18), 9, 16); return im }
        "hedge" => { let ww = 16; im = Img::new(ww + 2, 24); let c = [0x4f9c48, 0x3f8840, 0x8a8a40, 0x5a7a70][season]; let g = ramp(c); for y in 4..23 { for x in 0..ww + 2 { let q = noise(x as f32 / 2.6 + var as f32, y as f32 / 2.2, 5); let edge = y == 4 && hash(x, var as i32, 3) % 3 == 0; if edge { continue } im.set(x, y, if y < 8 { if q > 0.45 { g[4] } else { g[3] } } else if y > 20 { g[0] } else if q > 0.6 { g[3] } else if q > 0.35 { g[2] } else { g[1] }) } } if season < 2 { for i in 0..4 { let (x, y) = (2 + (hash(i, var as i32, 7) % 13) as i32, 6 + (hash(i, var as i32, 8) % 12) as i32); im.rect(x, y, 2, 2, rgb([0xffffff, 0xf8a0b8][season])); } } im.rect(0, 23, ww + 2, 1, ink(c)); if snowy { snow(&mut im, 4) } return im }
        "picket" => { im = Img::new(18, 20); for x in [1, 5, 9, 13] { im.rect(x, 4, 3, 15, rgb(0xf8f0e4)); im.rect(x + 2, 5, 1, 14, rgb(0xcabfb8)); im.set(x + 1, 3, rgb(0xf8f0e4)) } for y in [8, 14] { im.rect(0, y, 18, 2, rgb(0xe8dcd0)); im.rect(0, y + 1, 18, 1, rgb(0xb8aca8)) } }
        "cart" => { im = Img::new(40, 32); let r = ramp(0xb07844); im.poly(&[(3.0, 9.0), (34.0, 9.0), (31.0, 20.0), (6.0, 20.0)], r[2]); im.rect(3, 9, 31, 2, r[4]); im.rect(5, 14, 27, 1, r[1]); im.rect(6, 19, 26, 2, r[1]); im.line(32, 18, 39, 25, r[2]); im.line(32, 19, 38, 26, r[1]); for i in 0..9 { let c = [0xe85848u32, 0xf0a038, 0x68b850, 0xe8c040][(hash(i, var as i32, 4) % 4) as usize]; im.ball(7.0 + i as f32 * 3.0, 8.0 - (i % 3) as f32, 2.8, 2.6, c) } for x in [11.0, 25.0] { im.ell(x, 23.0, 7.0, 7.0, rgb(0x5a3a2c)); im.ell(x, 23.0, 5.2, 5.2, 0); for a in 0..4 { let a = a as f32 * 0.785; im.line((x + a.cos() * 5.5) as i32, (23.0 + a.sin() * 5.5) as i32, (x - a.cos() * 5.5) as i32, (23.0 - a.sin() * 5.5) as i32, rgb(0x8a5a3c)) } im.ell(x, 23.0, 1.8, 1.8, rgb(0xb8b0a8)) } }
        "birdbath" => { im = Img::new(20, 30); cyl(&mut im, 8, 12, 4, 13, 0xb8b4c4); im.ell(10.0, 26.0, 6.0, 2.6, rgb(0x9894a8)); im.ell(10.0, 11.0, 8.5, 4.4, rgb(0x8a869c)); im.ell(10.0, 9.6, 8.5, 3.8, rgb(0xd0ccdc)); im.ell(10.0, 9.8, 6.6, 2.6, rgb(if snowy { 0xd8ecf8 } else { 0x60b8e8 })); im.line(6, 9, 10, 9, rgb(0xd8f4ff)); if !snowy && var % 2 == 0 { im.blit(&crate::critters::ambient("bird", 0), 11, 1) } }
        "woodpile" => { im = Img::new(36, 26); for (y, n, o) in [(19, 5, 0), (12, 4, 3), (5, 3, 6)] { for x in 0..n { let (cx, cy) = ((4 + o + x * 7) as f32, y as f32); im.ell(cx + 0.5, cy + 0.5, 4.0, 4.0, rgb(0x6a4430)); im.ell(cx, cy, 3.3, 3.3, rgb(0xe0b47c)); im.ell(cx, cy, 1.8, 1.8, rgb(0xc08c58)); im.set(cx as i32, cy as i32, rgb(0x8a5c3c)) } } im.rect(33, 6, 2, 19, w[1]) }
        "log" => { im = Img::new(36, 22); let r = ramp(0x8a6244); for y in 0..11 { let k = ((y as f32 - 5.0) / 6.0).powi(2); let l = (k * 3.0) as i32; for x in 3 + l..32 - l / 2 { let b = hash(x / 5, y / 2, 8 + var) % 5; im.set(x, 8 + y, if y < 3 { r[3] } else if y > 8 { r[0] } else if b == 0 { r[1] } else { r[2] }) } } im.ell(31.0, 13.0, 3.6, 5.6, rgb(0xd8ac78)); im.ell(31.0, 13.0, 2.2, 3.6, rgb(0xb88858)); im.ell(31.0, 13.0, 0.9, 1.6, rgb(0x7a5438)); let g = ramp([0x68a848, 0x58983c, 0x9a9440, 0x7a9a80][season]); for i in 0..26 { let (x, y) = (4 + (hash(i, 1, 12 + var) % 20) as i32, 7 + (hash(i, 2, 12 + var) % 4) as i32); im.over(x, y, g[2 + (i % 2) as usize]); im.over(x + 1, y, g[3]) } for (x, c) in [(9, 0xe0a060u32), (13, 0xf0c080)] { im.rect(x, 12, 5, 2, rgb(c)); im.rect(x + 1, 14, 3, 1, tone(rgb(c), -1.4)) } }
        "haybale" => { im = Img::new(22, 24); let r = ramp(0xe0b850); im.rect(1, 6, 20, 17, r[2]); im.rect(1, 6, 20, 4, r[3]); for i in 0..60 { let (x, y) = (1 + (hash(i, 1, 6) % 19) as i32, 6 + (hash(i, 2, 6) % 16) as i32); im.over(x, y, r[(hash(i, 3, 6) % 3) as usize + 1]); im.over(x + 1, y, r[4 - (i % 2) as usize]) } for x in [6, 15] { im.rect(x, 6, 1, 17, rgb(0xa04038)) } }
        "laundry" => { im = Img::new(52, 40); for x in [2, 48] { beam(&mut im, x, 5, 2, 34, 0x9a6c44) } im.line(3, 7, 25, 10, rgb(0xe8e0d0)); im.line(25, 10, 49, 7, rgb(0xe8e0d0)); for (i, (x, ww, h, c)) in [(7, 9, 15, 0x78a8d8u32), (18, 8, 10, 0xf4ecdc), (28, 10, 17, 0xe88878), (40, 6, 9, 0xf0cc68)].iter().enumerate() { let r = ramp(*c); let s = if (frame as usize + i) % 2 == 0 { 1 } else { 0 }; im.rect(*x, 9, *ww, h - 4, r[2]); im.rect(x + s, 9 + h - 4, *ww, 4, r[2]); im.rect(*x, 9, 1, h - 3, r[3]); im.rect(x + ww - 2, 9, 1, *h, r[1]); im.set(x + 1, 8, w[2]); im.set(x + ww - 2, 8, w[2]) } }
        "vegbed" => { im = Img::new(48, 22); beam(&mut im, 0, 10, 48, 11, 0x9a6c44); im.rect(2, 8, 44, 10, rgb(0x6a4430)); im.rect(2, 8, 44, 1, w[3]); for i in 0..5 { let (x, y) = (3 + i * 9, 1 + i % 2); let g = ramp([0x68b848, 0x50a040, 0x88a040, 0x7aa8a0][season]); for a in 0..5 { im.thick(x as f32 + 4.0, y as f32 + 13.0, x as f32 + a as f32 * 2.2, y as f32 + 5.0 - (2 - (a - 2i32).abs()) as f32 * 1.5, 0.7, g[2 + (a % 2) as usize]) } if var % 3 == 0 { im.ball(x as f32 + 4.0, y as f32 + 13.0, 2.2, 2.0, 0xe87830) } else if var % 3 == 1 { im.ball(x as f32 + 4.0, y as f32 + 10.0, 4.0, 3.4, [0xa8d870, 0x90c860, 0xb07ac0, 0xd0e8e0][season]) } } }
        "scarecrow_prop" => return machine("scarecrow", frame, false),
        "campfire" => { im = Img::new(24, 26); for a in 0..7 { let a = a as f32 * 0.9; im.ball(12.0 + a.cos() * 8.0, 20.0 + a.sin() * 3.6, 2.4, 2.0, 0x9a98a8) } im.thick(6.0, 21.0, 17.0, 17.0, 1.4, w[2]); im.thick(7.0, 17.0, 18.0, 21.0, 1.4, w[1]); if lit { let f = o as f32; im.blob(&[(12.0, 3.0 + f), (17.0, 12.0), (15.0, 18.0), (9.0, 18.0), (7.0, 11.0 - f)], rgb(0xf08030)); im.blob(&[(12.0, 8.0 - f), (14.5, 14.0), (13.0, 18.0), (10.5, 18.0), (9.5, 13.0)], rgb(0xffe070)) } }
        "driftwood" => { im = Img::new(34, 18); let r = ramp(0xb8a894); im.thick(3.0, 13.0, 29.0, 10.0, 2.4, r[2]); im.thick(5.0, 12.0, 27.0, 9.0, 0.8, r[4]); im.thick(19.0, 10.0, 25.0, 3.0, 1.3, r[2]); im.thick(10.0, 12.0, 6.0, 5.0, 1.1, r[1]); im.line(8, 15, 24, 13, r[0]) }
        "nets" => { im = Img::new(38, 34); for (a, b) in [(3, 8), (34, 29)] { im.thick(a as f32, 32.0, b as f32, 5.0, 1.0, w[2]) } im.thick(7.0, 6.0, 30.0, 6.0, 1.0, w[3]); for y in 0..22 { for x in 6..32 { let sag = ((x as f32 - 19.0) / 13.0).powi(2) * -5.0 + 5.0; if (y as f32) < 15.0 + sag && ((x + y) % 5 == 0 || (x - y + 40) % 5 == 0) { im.set(x, 7 + y, rgb(0xd8c8a0)) } } } for x in [10, 18, 26] { im.ball(x as f32, 24.0, 2.4, 2.4, 0xe85848) } }
        "anchor" => { im = Img::new(22, 30); let r = ramp(0x5a6078); im.thick(11.0, 5.0, 11.0, 24.0, 1.4, r[2]); im.ell(11.0, 4.5, 3.0, 3.0, r[2]); im.ell(11.0, 4.5, 1.2, 1.2, 0); im.rect(5, 9, 12, 2, r[3]); for s in [-1.0, 1.0] { im.thick(11.0, 25.0, 11.0 + s * 7.0, 21.0, 1.4, r[2]); im.thick(11.0 + s * 7.0, 21.0, 11.0 + s * 8.0, 17.0, 1.2, r[1]) } }
        "rocks" => { im = Img::new(26, 22); let a = rock(0, 0, var % 3 == 0); im.blit(&a.crop(0, 0, a.w, a.h), -4 + (var % 3) as i32, 22 - a.h); im.ball(18.5, 16.5, 5.5, 4.8, if var % 2 == 0 { 0xa8a4b4 } else { 0xa89c90 }); im.ball(12.5, 19.0, 3.0, 2.4, 0xb8b0b0); if season < 3 { let g = ramp([0x68a848, 0x58983c, 0xa09440, 0][season]); for i in 0..16 { let (x, y) = (4 + (hash(i, 1, 9 + var) % 18) as i32, 7 + (hash(i, 2, 9 + var) % 8) as i32); if im.on(x, y) && !im.on(x, y - 3) { im.set(x, y, g[3]); im.over(x + 1, y, g[2]); im.over(x, y + 1, g[1]) } } } }
        "hydrangea" => { im = Img::new(26, 26); let c = [0x4f9c48, 0x3f8840, 0x9a8a40, 0x6a8a78][season]; foliage(&mut im, &[(7.0, 18.0, 6.5), (19.0, 18.0, 6.5), (13.0, 12.0, 8.5), (13.0, 19.0, 6.5)], c, var, (13.0, 14.0, 12.0, 11.0)); if season < 3 { let c = [0x88a8f0u32, 0xe890c0, 0xb890e8, 0xf4f0f8][var as usize % 4]; let r = ramp(if season == 2 { 0xb89080 } else { c }); for (x, y) in [(7, 9), (15, 5), (20, 13), (11, 15), (4, 17), (17, 20)] { im.ell(x as f32, y as f32, 3.6, 3.0, r[1]); im.ell(x as f32 - 0.4, y as f32 - 0.6, 3.0, 2.4, r[2]); for k in 0..5 { let (a, b) = ((hash(k, x, 4) % 5) as i32 - 2, (hash(k, y, 5) % 4) as i32 - 2); im.over(x + a, y + b, r[3 + (k % 2) as usize]) } } } else { for i in 0..7 { im.ball((4 + hash(i, 1, 3) % 18) as f32, (6 + hash(i, 2, 3) % 14) as f32, 1.5, 1.5, 0xd83848) } } }
        "wildflowers" => { im = Img::new(18, 20); blossom(&mut im, 1, 5, 16, 11, season, var); if snowy { return grass(var as u8 % 4, 3) } }
        "tallgrass" | "beachgrass" => { im = Img::new(18, 22); let g = ramp(if kind == "beachgrass" { 0xb8b860 } else { [0x70b848, 0x54a040, 0xc09840, 0xa8a898][season] }); for i in 0..13 { let x = 2 + i + (hash(i, 1, var) % 2) as i32; let ht = 8 + (hash(i, 2, var) % 10) as i32 - ((i - 6).abs() / 2); let l = (i - 6) / 2 + (hash(i, 3, var) % 3) as i32 - 1; im.line(x, 21, x + l / 2, 21 - ht / 2, g[1]); im.line(x + l / 2, 21 - ht / 2, x + l, 21 - ht, g[2 + (hash(i, 4, var) % 2) as usize]); if hash(i, 5, var) % 4 == 0 { im.rect(x + l, 20 - ht, 1, 3, g[4]) } } if snowy { snow(&mut im, 3) } return im }
        "fern" => { im = Img::new(24, 18); let g = ramp([0x4f9a50, 0x3f8a48, 0x9a8840, 0x8a9a90][season]); for a in 0..7 { let an = 3.35 + a as f32 * 0.43; for s in 0..11 { let t = s as f32 / 10.0; let (x, y) = (12.0 + an.cos() * t * 11.0, 16.0 + an.sin() * t * 12.0 + t * t * 7.0); let c = g[2 + ((a + s) % 2) as usize]; im.set(x as i32, y as i32, c); if s > 1 && s % 2 == 0 { im.set(x as i32, y as i32 - 1, g[3]); im.set(x as i32, y as i32 + 1, g[1]) } } } return im }
        "shrooms" => { im = Img::new(18, 18); for (x, y, s, c) in [(5.0, 9.0, 3.4, 0xd85040u32), (12.0, 7.0, 4.2, 0xd85040), (9.0, 13.0, 2.4, 0xe88858)] { let c = if var % 2 == 0 { c } else { 0xb88858 }; im.rect(x as i32 - 1, y as i32, 3, 6, rgb(0xf4ead8)); im.set(x as i32 + 1, y as i32 + 3, rgb(0xc8b8a0)); im.ell_with(x, y, s, s, |_, dy, _, _| if dy > 0.25 { 0 } else if dy < -0.5 { tone(rgb(c), 0.9) } else { rgb(c) }); im.set(x as i32 - 1, y as i32 - 2, rgb(0xfff4e8)); im.set(x as i32 + 1, y as i32 - 1, rgb(0xfff4e8)) } }
        "flowers" => { im = Img::new(16, 18); blossom(&mut im, 1, 6, 14, 9, season, var); snowy = false }
        "sign" => { beam(&mut im, 9, 12, 3, 15, 0x8a5c3c); beam(&mut im, 1, 5, 18, 10, 0xc89058); im.rect(4, 8, 10, 1, w[0]); im.rect(4, 11, 7, 1, w[0]); im.poly(&[(15.0, 7.0), (18.0, 9.5), (15.0, 12.0)], w[0]) }
        "lantern_tower" => {
            im = Img::new(60, 152);
            for y in 0..14 { let ww = 48 - (y < 7) as i32 * 6; for x in 0..ww { let r = ramp(0x9a96ac); let k = (x + y / 7 * 5) % 11; im.set(30 - ww / 2 + x, 136 + y, if y % 7 == 6 || k == 10 { r[0] } else if y % 7 == 0 { r[4] } else if x > ww * 3 / 4 { r[1] } else { r[2] }) } }
            for y in 0..88 { let t = y as f32 / 88.0; let hw = 10.5 + t * 6.5; for x in (30.0 - hw) as i32..(30.0 + hw) as i32 { let d = (x as f32 - 30.0) / hw; let row = y / 6; let off = if row % 2 == 0 { 0 } else { 4 }; let k = (x + off).rem_euclid(9); let r = ramp(0xb0a8c0); let mut l = 2.6 - d * 1.4 + (hf((x + off) / 9, row, 5) - 0.5) * 1.3; if y % 6 == 5 || k == 8 { l -= 1.6 } im.set(x, 48 + y, r[l.clamp(0.0, 4.0) as usize]) } }
            for (x, y) in [(27, 66), (27, 92)] { im.rect(x - 1, y - 2, 8, 16, rgb(0x6a647c)); im.rect(x, y, 6, 13, if lit { rgb(0xffd870) } else { rgb(0x3a4468) }); im.rect(x + 1, y - 1, 4, 1, if lit { rgb(0xffe8a0) } else { rgb(0x3a4468) }); im.rect(x + 2, y, 1, 13, rgb(0x6a647c)) }
            im.rect(24, 118, 12, 18, rgb(0x5a3c34)); im.rect(25, 119, 10, 17, rgb(0x7a5240)); for x in [28, 31] { im.rect(x, 119, 1, 17, rgb(0x5a3c34)) } im.set(33, 128, rgb(0xf0c040));
            beam(&mut im, 14, 44, 32, 5, 0xc8c0d4); beam(&mut im, 16, 40, 28, 4, 0x8a5c3c); for x in 0..8 { im.rect(16 + x * 4, 34, 1, 7, rgb(0x5a4a5a)) } im.rect(15, 33, 30, 1, rgb(0x8a7a8a));
            // the lamp room
            let f = var == 1; let g = if f { [0xfff8c8u32, 0xffd860] } else { [0x7a90a8, 0x4a5a78] };
            im.rect(19, 17, 22, 23, rgb(g[1])); im.ell(30.0, 29.0, 8.0, 9.0, rgb(g[0])); if f { im.ell(30.0, 29.0, 3.0 + o as f32, 5.0, rgb(0xffffff)) } else { im.rect(28, 30, 4, 6, rgb(0x3a3448)) }
            for x in [18, 25, 34, 41] { im.rect(x, 17, 1, 23, rgb(0x4a3a4a)) } im.rect(18, 28, 24, 1, rgb(0x4a3a4a));
            let r = ramp(0x4a7a88); im.poly(&[(12.0, 18.0), (24.0, 7.0), (36.0, 7.0), (48.0, 18.0)], r[2]); im.poly(&[(36.0, 7.0), (48.0, 18.0), (34.0, 18.0)], r[1]); im.rect(12, 17, 36, 2, r[0]); im.line(24, 8, 15, 16, r[4]); im.ball(30.0, 5.0, 3.0, 3.0, 0xf0c848); im.rect(30, 0, 1, 4, rgb(0xf0c848));
            for i in 0..60 { let (x, y) = (14 + (hash(i, 1, 14) % 12) as i32, 92 + (hash(i, 2, 14) % 52) as i32); im.over(x, y, rgb([0x6aa858, 0x4a9048, 0xc07838, 0x8a9a90][season])); im.over(x + 1, y, rgb([0x88c068, 0x68a858, 0xd89848, 0xb0bcb0][season])) }
        }
        "board" => { im = Img::new(36, 38); for x in [3, 30] { beam(&mut im, x, 8, 3, 29, 0x7a5238) } beam(&mut im, 2, 10, 32, 19, 0xb8804c); im.rect(4, 12, 28, 15, rgb(0xd8b078)); for (x, y, c) in [(6, 13, 0xfff8e8), (14, 15, 0xffe8a0), (22, 13, 0xf8f4f0), (8, 21, 0xe0f0f8), (17, 22, 0xfff8e8), (25, 21, 0xf8d8d0)] { im.rect(x, y, 6, 5, rgb(c)); im.rect(x + 1, y + 2, 4, 1, rgb(0x9a8a88)); im.set(x + 3, y, rgb(0xe04848)) } let r = ramp(0x4a7a88); im.poly(&[(0.0, 10.0), (5.0, 3.0), (31.0, 3.0), (36.0, 10.0)], r[2]); im.rect(5, 3, 26, 1, r[4]); im.rect(0, 9, 36, 1, r[0]) }
        "board_chest" => return machine("chest", 0, false),
        "memorial" => { im = Img::new(36, 34); beam(&mut im, 2, 26, 32, 7, 0x9a98a8); for y in 0..22 { let e = if y < 6 { (6 - y) * (6 - y) / 6 } else { 0 }; im.rect(8 + e, 5 + y, 20 - e * 2, 1, ramp(0xb0aec0)[2]); im.rect(8 + e, 5 + y, 2, 1, ramp(0xb0aec0)[4]); im.rect(26 - e, 5 + y, 2, 1, ramp(0xb0aec0)[1]) } im.ell(18.0, 13.0, 3.4, 3.4, rgb(0x7a7890)); im.ell(18.0, 13.0, 2.0, 2.0, glow); for k in 0..3 { im.rect(12, 19 + k * 2, 12, 1, rgb(0x7a7890)) } for (x, c) in [(4, 0xf07898), (29, 0xffe070), (32, 0xffffff)] { im.rect(x, 24, 2, 2, rgb(c)); im.rect(x, 26, 1, 3, rgb(0x5aa848)) } }
        "bench" => { let ww = if style.is_empty() && var == 0 { 18 } else { 34 }; im = Img::new(ww, 23); let s = ramp(0xc89058);
            for x in [2, ww - 5] { beam(&mut im, x, 1, 3, 13, IRON); beam(&mut im, x, 17, 3, 5, IRON) }
            for y in [1, 5] { beam(&mut im, 1, y, ww - 2, 3, 0xb8804c) } im.rect(2, 8, ww - 4, 2, rgb(0x4a3034));
            // slatted seat, seen from above
            for k in 0..3 { im.rect(0, 10 + k * 3, ww, 2, s[3]); im.rect(0, 10 + k * 3, ww, 1, s[4]); im.rect(0, 12 + k * 3, ww, 1, s[0]) } im.rect(0, 18, ww, 1, s[1]);
            for x in [0, ww - 3] { im.rect(x, 7, 3, 11, rgb(0x4a4858)); im.rect(x, 7, 3, 1, rgb(0x9a98b0)); im.rect(x, 8, 1, 9, rgb(0x7a7890)) } }
        "swing" => { im = Img::new(52, 42); beam(&mut im, 2, 4, 48, 3, 0xc85848); for (a, b) in [(4, 0), (4, 8), (47, 43), (47, 51)] { im.line(a, 6, b, 40, rgb(0xc85848)); im.line(a + 1, 6, b + 1, 40, rgb(0x8a3438)) } for (x, k) in [(14, o), (32, 1 - o)] { im.line(x, 6, x - k, 31, rgb(0xb8b4c4)); im.line(x + 7, 6, x + 7 - k, 31, rgb(0xb8b4c4)); beam(&mut im, x - 1 - k, 31, 10, 3, 0x5a90b8) } }
        "slide" => { im = Img::new(36, 40); beam(&mut im, 3, 8, 3, 31, 0x5a90b8); beam(&mut im, 11, 8, 3, 31, 0x5a90b8); for y in [14, 20, 26, 32] { im.rect(6, y, 5, 2, rgb(0xe8e0d0)) } beam(&mut im, 2, 10, 14, 3, 0xf0c048); for k in 0..20 { im.rect(14 + k, 12 + k * 5 / 4, 2, 7, rgb(0xf0a838)); im.rect(14 + k, 12 + k * 5 / 4, 2, 2, rgb(0xffe080)); im.rect(14 + k, 18 + k * 5 / 4, 2, 1, rgb(0xb06820)) } }
        "stall" => { im = Img::new(52, 50); let c = [0xd84c48u32, 0x4a9a68, 0x5a80c8, 0x9a60b0][var as usize % 4]; for x in [3, 46] { beam(&mut im, x, 12, 3, 37, 0x9a6c44) } beam(&mut im, 2, 32, 48, 5, 0xc89058); beam(&mut im, 3, 37, 46, 11, 0xa87444); for i in 0..50 { for j in 0..13 { if j > 10 && i % 7 == 6 { continue } let s = (i / 7) % 2 == 0; im.set(1 + i, 6 + j, tone(rgb(if s { c } else { 0xf8f0e0 }), 1.0 - j as f32 * 0.17)) } } im.rect(1, 5, 50, 1, tone(rgb(c), 2.0)); for i in 0..7 { let cc = [0xe04838u32, 0xf09830, 0x68b850, 0xf0d850, 0x8a50b0, 0xf07898][(i as usize + var as usize) % 6]; im.ball(7.0 + i as f32 * 6.2, 30.0, 3.2, 3.0, cc) } for x in 0..4 { im.rect(6 + x * 11, 39, 8, 6, ramp(0xc89058)[3]); im.rect(6 + x * 11, 44, 8, 1, w[0]) } }
        "lamppost" => { im = Img::new(18, 48); let r = ramp(IRON); im.rect(8, 16, 3, 28, r[2]); im.rect(8, 16, 1, 28, r[4]); im.rect(6, 42, 7, 5, r[2]); im.rect(6, 42, 7, 1, r[4]); im.rect(7, 26, 5, 1, r[3]); im.rect(5, 6, 9, 10, if lit { rgb(0xffe890) } else { rgb(0xb0c8d0) }); im.rect(7, 8, 4, 6, if lit { rgb(0xffffff) } else { rgb(0xd8e8ec) }); im.rect(5, 6, 1, 10, r[1]); im.rect(13, 6, 1, 10, r[1]); im.rect(4, 15, 11, 2, r[2]); im.poly(&[(3.0, 6.0), (9.5, 0.0), (16.0, 6.0)], r[2]); im.rect(3, 5, 13, 1, r[3]) }
        "rail" | "railv" => { im = fence(if kind == "rail" { 3 } else { 0 }, 0xc8a078); if kind == "railv" { im = Img::new(18, 24); beam(&mut im, 7, 2, 4, 21, 0xc8a078); im.outline() } }
        "oaktree" | "birchtree" | "mapletree" | "bigtree" | "pinetree" | "ancienttree" => unreachable!("drawn as trees"),
        "bush" => { im = Img::new(26, 24); let c = [0x58a848, 0x3f8f40, 0xc07838, 0x6a8a78][season]; foliage(&mut im, &[(7.0, 16.0, 6.5), (19.0, 16.0, 6.5), (13.0, 11.0, 8.0), (13.0, 17.0, 6.0)], c, var, (13.0, 13.0, 12.0, 10.0)); if season != 3 && var % 3 == 0 { for i in 0..5 { let (x, y) = (5 + (hash(i, var as i32, 2) % 16) as i32, 7 + (hash(i, var as i32, 3) % 12) as i32); im.rect(x, y, 2, 2, rgb([0xf8b0d0, 0x5a70e0, 0xd83840, 0][season])) } } }
        "flame_shrine" => { im = Img::new(52, 56); beam(&mut im, 2, 44, 48, 10, 0x7a8a84); beam(&mut im, 7, 36, 38, 9, 0x8a9a94); beam(&mut im, 14, 26, 24, 11, 0x9aaaa4); im.ell(26.0, 25.0, 13.0, 4.0, rgb(0x5a6a68)); for i in 0..4 { let c = [0xf08838u32, 0x58c878, 0xf0d048, 0x80c8f8][i as usize]; im.rect(11 + i * 8, 39, 4, 4, rgb(0x3a4448)); if var >> i & 1 == 1 { im.rect(12 + i * 8, 40, 2, 2, rgb(c)) } } if var & 15 != 0 { let f = o as f32; im.blob(&[(26.0 + f, 4.0), (32.0, 14.0), (31.0, 22.0), (26.0, 25.0), (21.0, 22.0), (20.0, 14.0 - f)], rgb(0x58c8a8)); im.blob(&[(26.0, 11.0), (29.0, 17.0), (26.0, 23.0), (23.0, 17.0)], rgb(0xe8fff0)) } for i in 0..20 { let (x, y) = (3 + (hash(i, 1, 6) % 46) as i32, 28 + (hash(i, 2, 6) % 24) as i32); im.over(x, y, rgb(0x68a060)); im.over(x, y + 1, rgb(0x4a8050)) } }
        "standing_stone" => { im = Img::new(20, 36); let r = ramp(0x8a9494); im.blob(&[(3.0, 34.0), (4.0, 12.0), (8.0, 3.0), (14.0, 5.0), (17.0, 16.0), (17.0, 34.0)], r[2]); for y in 0..36 { for x in 0..20 { if im.on(x, y) { let l = if x < 7 { 3 } else if x > 13 { 1 } else { 2 }; im.set(x, y, r[(l + (hash(x / 2, y / 3, var) % 3) as i32 - 1).clamp(0, 4) as usize]) } } } im.line(10, 12, 10, 22, glow); im.line(10, 14, 7, 11, glow); im.line(10, 17, 13, 14, glow); for x in 3..17 { if hash(x, 1, var) % 2 == 0 { im.over(x, 31 + (x % 3), rgb(0x68a060)) } } }
        "old_stump" => return ground_obj("bigstump", 0, false, 0),
        "mushring" => { im = Img::new(24, 20); for i in 0..7 { let a = i as f32 * 0.9; let (x, y) = (12.0 + a.cos() * 9.0, 12.0 + a.sin() * 5.0); im.rect(x as i32, y as i32, 2, 4, rgb(0xf4ead8)); im.ell(x + 1.0, y, 2.8, 2.0, rgb([0xd84848, 0xe8a060, 0xb070c0][(var as usize + i) % 3])); im.set(x as i32, y as i32 - 1, rgb(0xfff8f0)) } }
        "lilypad" => { im = Img::new(16, 14); let g = ramp(0x58a858); im.ell(8.0, 8.0, 6.5, 4.2, g[1]); im.ell(7.5, 7.4, 6.2, 3.8, g[2]); im.poly(&[(8.0, 7.0), (15.0, 5.0), (15.0, 9.0)], 0); im.line(3, 7, 7, 7, g[3]); if var % 2 == 0 && season != 3 { im.ball(6.0, 5.0, 2.6, 2.2, 0xf8b0d0); im.set(6, 4, rgb(0xffe880)) } return im }
        "palm" => { im = Img::new(56, 72); let r = ramp(0xb08858); for y in 0..46 { let t = y as f32 / 46.0; let x = 28.0 + (1.0 - t) * (1.0 - t) * 8.0; let hw = 2.0 + t * 1.6; for k in (x - hw) as i32..=(x + hw) as i32 { im.set(k, 24 + y, if y % 5 == 4 { r[0] } else if (k as f32) < x - 0.5 { r[3] } else { r[1 + (y % 5 < 2) as usize] }) } } let g = ramp([0x58b058, 0x4aa850, 0x78a848, 0x5a9a80][season]); for (i, a) in [3.5f32, 2.7, 4.3, 5.1, 5.9, 0.4].iter().enumerate() { for s in 0..24 { let t = s as f32 / 24.0; let x = 36.0 + a.cos() * t * 24.0; let y = 22.0 + a.sin() * t * 15.0 + t * t * 14.0 + (o as f32) * t; let ww = (3.14 * t).sin() * 3.6 + 0.8; im.rect(x as i32, (y - ww * 0.4) as i32, 2, (ww * 1.5) as i32 + 1, g[if (s + i) % 3 == 0 { 1 } else { 2 }]); im.set(x as i32, (y - ww * 0.4) as i32, g[4]) } } for (x, y) in [(33.0, 25.0), (37.5, 26.0), (35.0, 28.0)] { im.ball(x, y, 2.6, 2.6, 0x8a5a38) } }
        "palmbush" => { im = Img::new(26, 24); let g = ramp([0x58b058, 0x4aa850, 0x78a848, 0x5a9a80][season]); for a in 0..7 { let an = 3.3 + a as f32 * 0.47; for s in 0..12 { let t = s as f32 / 12.0; im.rect((13.0 + an.cos() * t * 12.0) as i32, (20.0 + an.sin() * t * 15.0 + t * t * 5.0) as i32, 2, 3, g[1 + (s % 3) as usize]) } } }
        "searock" => { im = rock(9, 1, false); for x in 2..34 { im.over(x, 30, rgb(0xe8f8ff)); if x % 3 != o { im.over(x, 29, rgb(0xc8ecf8)) } } return im }
        "boat" | "rowboat" => {
            // Hull seen from above the near side: gunwale ellipse, planked inside with thwarts, then the flank.
            let big = kind == "boat"; let (ww, hh) = if big { (68, 72) } else { (38, 26) }; im = Img::new(ww, hh);
            let r = ramp(if big { 0xc85c44 } else { 0xb07a48 }); let n = ramp(0xc89c68);
            let (len, dep, side) = if big { (66.0f32, 9.0f32, 10.0f32) } else { (36.0, 6.5, 6.5) };
            let cy = hh as f32 - side - dep - 1.0; let cx = ww as f32 / 2.0;
            for x in 0..ww { let u = (x as f32 + 0.5 - cx) / (len / 2.0); if u.abs() >= 1.0 { continue }
                // blunt stern on the left, pointed bow on the right
                let half = dep * if u < 0.0 { (1.0 - u.powi(4)).sqrt() * 0.92 } else { (1.0 - u.powf(2.2)).max(0.0) };
                let rise = u.max(0.0).powi(3) * 5.0; let keel = (1.0 - u.abs().powi(3)) * side;
                let (t, b) = (cy - half - rise, cy + half - rise);
                for y in t as i32..=(b + keel) as i32 { let yf = y as f32; let c = if yf <= b { let v = (yf - t) / (b - t).max(1.0); if v < 0.16 || v > 0.86 || u.abs() > 0.94 { rgb(0xf4e4c4) } else if v < 0.42 { n[if (y - t as i32) % 2 == 0 { 1 } else { 0 }] } else { n[if (x + 40) % 7 == 0 { 1 } else { 2 }] } } else { let k = (yf - b) / keel.max(1.0); if k < 0.14 { r[0] } else if ((yf - b) as i32) % 4 == 3 { r[1] } else if k > 0.8 { r[1] } else if u < -0.5 { r[3] } else { r[2] } }; im.set(x, y, c) } }
            for u in if big { vec![-0.55f32, 0.45] } else { vec![-0.35, 0.3] } { let x = (cx + u * len / 2.0) as i32; let h = (dep * 1.5) as i32; im.rect(x - 2, cy as i32 - h / 2 - 1, 4, h, n[3]); im.rect(x - 2, cy as i32 - h / 2 - 1, 1, h, n[4]); im.rect(x + 2, cy as i32 - h / 2, 1, h, n[0]) }
            if big {
                beam(&mut im, 31, 3, 3, cy as i32 - 1, 0x9a6c44); im.line(32, 4, 64, cy as i32 - 6, rgb(0xb8a890)); im.line(32, 4, 3, cy as i32 - 6, rgb(0xb8a890));
                for y in 0..38 { let t = y as f32 / 38.0; let e = 4.0 + t * 20.0 + (t * 3.14).sin() * 3.0; for x in 0..e as i32 { let k = x as f32 / e; im.set(35 + x, 8 + y, tone(rgb(if y / 8 % 2 == 0 { 0xf8f0dc } else { 0xe88a58 }), 0.9 - k * 1.6)) } }
                for y in 0..34 { let e = (y as f32 * 0.52) as i32; for x in 0..e { im.set(29 - x, 12 + y, tone(rgb(0xf4e8d0), -0.2 + x as f32 / e as f32)) } }
                im.poly(&[(32.0, 3.0), (32.0, 0.0), (42.0, 1.5)], rgb(0xf0c040));
                im.ell(52.0, cy + dep + 2.0, 3.4, 3.4, rgb(0xf8f0e4)); im.ell(52.0, cy + dep + 2.0, 1.4, 1.4, r[1]);
            } else { im.thick(9.0, cy - 4.0, 30.0, cy + 3.0, 0.8, rgb(0xe8c898)); im.ell(30.0, cy + 3.0, 2.6, 1.6, rgb(0xd8b078)) }
        }
        "crates" => { im = Img::new(36, 38); let c = ground_obj("crate", 0, false, 0); im.blit(&c, 0, 13); im.blit(&c, 16, 14); im.blit(&c, 7, 0); return im }
        "umbrella" => {
            // Seen from above and in front, like everything else: a round towel lying flat, the
            // canopy's crown facing us, its near rim hanging down.
            im = Img::new(48, 54);
            let c = [0xe85848u32, 0x4a90c8][var as usize % 2];
            for y in 0..13 { for x in 0..30 { let sk = x + 15 + (12 - y) / 3; let s = (x / 4) % 2 == 0; im.set(sk, 40 + y, if y == 0 || y == 12 { rgb(0xfff8e8) } else { tone(rgb(if s { [0x58b0a8, 0xf0b858][var as usize % 2] } else { 0xf8ecd0 }), if y > 10 { -0.8 } else { 0.0 }) }) } }
            im.ell(38.0, 44.0, 3.2, 2.2, rgb(0xf8f0e0)); im.rect(35, 44, 7, 2, rgb(0xd8c8b0));
            im.rect(20, 28, 2, 18, rgb(0xe8dcc8)); im.rect(21, 28, 1, 18, rgb(0xa89880)); im.ell(21.0, 46.0, 4.0, 1.6, rgb(0xd8b878));
            let (cx, cy, rx, ry) = (21.0f32, 20.0f32, 20.5f32, 14.0f32);
            let (tx, ty) = (cx - 0.5, cy - 9.0); // where the ribs meet, tipped away from us
            for y in 0..40 { for x in 0..44 {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                let d = dx * dx + dy * dy;
                if d <= 1.0 {
                    let a = ((y as f32 - ty) * 1.5).atan2(x as f32 - tx);
                    let g = (a / std::f32::consts::TAU + 1.0) * 8.0;
                    let f = g.fract();
                    let mut l = 0.7 - dx * 0.9 - dy * 0.7 - (f - 0.5) * 0.5;
                    if f < 0.09 { l -= 0.8 }
                    im.set(x, y, tone(rgb(if g as i32 % 2 == 0 { c } else { 0xfff4e4 }), l));
                }
            } }
            // valance along the near edge
            for x in 1..42 { let dx = (x as f32 + 0.5 - cx) / rx; if dx.abs() > 0.99 { continue } let y0 = cy + ry * (1.0 - dx * dx).sqrt(); let a = ((y0 - ty) * 1.5).atan2(x as f32 - tx); let g = (a / std::f32::consts::TAU + 1.0) * 8.0; let hang = 2 + ((g.fract() * 3.14).sin() * 2.4) as i32; for k in 0..hang { im.set(x, y0 as i32 + k, tone(rgb(if g as i32 % 2 == 0 { c } else { 0xfff4e4 }), -0.9 - dx * 0.5)) } }
            im.ell(tx, ty, 2.0, 1.6, rgb(0xf8d878)); im.set(tx as i32, ty as i32 - 2, rgb(0xfff4c8));
        }
        "mine_gate" => { im = Img::new(56, 60); let r = ramp(0x7a7484); im.blob(&[(1.0, 59.0), (2.0, 22.0), (14.0, 4.0), (40.0, 3.0), (54.0, 22.0), (55.0, 59.0)], r[2]); for y in 0..60 { for x in 0..56 { if im.on(x, y) { let l = 2.4 - (x as f32 - 28.0) / 28.0 - (y as f32 - 20.0) / 40.0 + (hf(x / 4, y / 4, 6) - 0.5) * 2.0; im.set(x, y, r[l.clamp(0.0, 4.0) as usize]) } } } im.ell(28.0, 34.0, 15.0, 17.0, rgb(0x140e20)); im.rect(13, 34, 30, 26, rgb(0x140e20)); beam(&mut im, 10, 24, 5, 36, 0x8a5c3c); beam(&mut im, 41, 24, 5, 36, 0x8a5c3c); beam(&mut im, 7, 19, 42, 6, 0x9a6c44); if var == 0 { for k in 0..6 { im.rect(16 + k * 5, 26, 2, 33, rgb(0x8a6050)); im.rect(16 + k * 5, 26, 1, 33, rgb(0xb88068)) } for y in [32, 46] { im.rect(15, y, 26, 2, rgb(0x8a6050)) } im.rect(26, 40, 5, 6, rgb(0xc8a850)) } else { for k in 0..5 { im.rect(20 - k, 40 + k * 4, 16 + k * 2, 2, tone(rgb(0x5a5060), -2.0 + k as f32 * 0.5)) } im.rect(26, 26, 5, 7, rgb(0xffe890)); im.rect(26, 25, 5, 1, rgb(0x3a3040)); im.rect(26, 33, 5, 1, rgb(0x3a3040)) } }
        "telescope" => { im = Img::new(28, 40); for (a, b) in [(14, 4), (14, 14), (14, 24)] { im.thick(a as f32, 22.0, b as f32, 38.0, 1.0, w[2]) } let r = ramp(0xd8a848); im.thick(7.0, 24.0, 22.0, 8.0, 3.2, r[2]); im.thick(6.0, 23.0, 20.0, 8.0, 1.0, r[4]); im.thick(20.0, 10.0, 24.0, 5.0, 4.0, r[1]); im.ell(24.0, 5.0, 2.6, 2.6, rgb(0x88c8f0)); im.thick(5.0, 26.0, 7.0, 24.0, 2.0, rgb(0x4a4858)) }
        "minecart" => { im = Img::new(36, 28); im.rect(0, 25, 36, 1, rgb(0xa8a6b8)); for x in 0..6 { im.rect(x * 6 + 1, 26, 4, 2, w[1]) } im.poly(&[(3.0, 8.0), (33.0, 8.0), (29.0, 22.0), (7.0, 22.0)], ramp(0x7a7888)[2]); im.rect(2, 7, 32, 2, ramp(0x7a7888)[4]); im.poly(&[(27.0, 8.0), (33.0, 8.0), (29.0, 22.0), (25.0, 22.0)], ramp(0x7a7888)[1]); for x in [11.0, 25.0] { im.ball(x, 22.5, 3.2, 3.2, 0x4a4858) } for (x, y, c) in [(9.0, 6.0, 0x9a98a8), (16.0, 4.0, 0xe07838), (23.0, 5.5, 0x9a98a8), (28.0, 6.5, 0xffd040)] { im.ball(x, y, 3.6, 3.2, c) } }
        "boulder" => { let mut b = rock(9, 0, false); if var % 2 == 0 { b = b.flip() } if snowy { snow(&mut b, 5) } return b }
        "mineexit" => { im = Img::new(16, 32); im.rect(1, 0, 14, 32, rgb(0xb8d8f0)); im.rect(3, 0, 10, 32, rgb(0xe8f8ff)); beam(&mut im, 3, 0, 2, 32, 0xc89058); beam(&mut im, 11, 0, 2, 32, 0xc89058); for y in 0..8 { im.rect(5, y * 4 + 1, 6, 1, w[4]); im.rect(5, y * 4 + 2, 6, 1, w[1]) } return im }
        "cavelight" => { im = Img::new(14, 18); let c = [0xffb84au32, 0x60e0f8, 0xa0f070, 0xff7838, 0xb0a0ff][var as usize % 5]; let r = ramp(c); for (x, y, h) in [(4.0, 15.0, 8.0), (8.0, 16.0, 12.0), (11.0, 15.0, 6.0)] { im.poly(&[(x, y - h), (x + 2.0, y - h * 0.5), (x + 1.4, y), (x - 1.4, y), (x - 2.0, y - h * 0.5)], r[2]); im.line(x as i32 - 1, (y - h * 0.7) as i32, x as i32 - 1, y as i32 - 1, r[4]) } }
        // ---- interiors ----
        "window" => { im = Img::new(16, 26); beam(&mut im, 1, 3, 14, 17, if style == "witch" { 0x6a4a7a } else { 0xd8b888 }); let (a, b) = if lit { (0x2a3060u32, 0x4a5090) } else { ([0x98d8f8, 0x88d0ff, 0xf0c890, 0xc8dcf0][season], [0xd8f4ff, 0xc8f0ff, 0xffe8c0, 0xf0f8ff][season]) }; for j in 0..13 { for i in 0..10 { im.set(3 + i, 5 + j, if (i + j) % 11 < 3 { rgb(b) } else { rgb(a) }) } } if lit { im.set(5, 7, rgb(0xffffff)); im.set(10, 9, rgb(0xffffff)) } im.rect(7, 5, 2, 13, rgb(0xb89060)); im.rect(3, 11, 10, 1, rgb(0xb89060)); let c = ramp(match style { "inn" => 0xb84c44, "manor" => 0x4a5a98, "witch" => 0x7a4a98, "shop" => 0x4a9a68, "clinic" => 0x88c0cc, _ => 0xe0a058 }); for x in [0, 12] { im.rect(x, 3, 4, 17, c[2]); im.rect(x + 1, 3, 1, 17, c[3]); im.rect(x + 3, 3, 1, 17, c[1]) } im.rect(0, 2, 16, 2, w[1]); return im }
        "painting" => { im = Img::new(16, 24); beam(&mut im, 1, 5, 14, 13, 0xd8a840); match var % 4 { 0 => { im.rect(3, 7, 10, 9, rgb(0x88c8f0)); im.rect(3, 12, 10, 4, rgb(0x68b050)); im.ball(10.0, 9.0, 1.6, 1.6, 0xffe880) } 1 => { im.rect(3, 7, 10, 9, rgb(0x3a3060)); im.ell(8.0, 11.0, 3.0, 3.0, rgb(0xfff0b0)); im.rect(6, 10, 5, 3, rgb(0xb0a0e0)) } 2 => { im.rect(3, 7, 10, 9, rgb(0xf0d8b0)); im.ball(8.0, 12.0, 3.0, 3.4, 0xc05848) } _ => { im.rect(3, 7, 10, 9, rgb(0x4888b8)); im.poly(&[(5.0, 14.0), (8.0, 8.0), (11.0, 14.0)], rgb(0xf8f0e0)) } } return im }
        "hearth" | "forge" => { im = Img::new(26, 38); let c = if kind == "forge" { 0x6a6474 } else { 0xa86a58 }; for y in 0..36 { for x in 0..24 { let r = ramp(c); let k = (x + y / 4 % 2 * 3) % 7; im.set(1 + x, 1 + y, if y % 4 == 3 || k == 6 { r[1] } else { r[2 + (hash((x + y / 4 % 2 * 3) / 7, y / 4, 4) % 2) as usize] }) } } im.rect(5, 18, 16, 18, rgb(0x1e1420)); im.ell_with(13.0, 18.0, 8.0, 5.0, |_, dy, _, _| if dy < 0.0 { rgb(0x1e1420) } else { 0 }); beam(&mut im, 0, 9, 26, 3, 0x9a6c44); let f = o as f32; im.blob(&[(13.0 - f, 17.0), (18.0, 26.0), (18.0, 33.0), (13.0, 35.0), (8.0, 33.0), (8.0, 25.0 + f)], rgb(0xf06828)); im.blob(&[(13.0 + f, 23.0), (16.0, 29.0), (13.0, 34.0), (10.0, 29.0)], rgb(0xffd860)); im.rect(7, 33, 12, 3, w[0]); im.rect(8, 33, 4, 2, w[2]); im.rect(14, 33, 4, 2, w[2]) ; if kind == "hearth" { for (x, c) in [(3, 0xf0c848), (20, 0x70b0c8)] { im.rect(x, 4, 3, 5, rgb(c)) } im.ball(12.0, 6.0, 2.4, 2.8, 0xf07898) } }
        "wallshelf" | "shelf" | "bookcase" => { let wall = kind == "wallshelf"; im = Img::new(18, if wall { 26 } else { 34 }); let hh = im.h; if !wall { beam(&mut im, 1, 1, 16, hh - 2, 0x8a5c3c); im.rect(3, 3, 12, hh - 6, rgb(0x4a2c28)) } let rows = if wall { 2 } else { 3 }; for k in 0..rows { let y = 10 + k * 9; for i in 0..6 { let v = hash(i, k + var as i32, 5); let (x, h) = (3 + i * 2, 4 + (v % 3) as i32); let c = [0xc84848u32, 0x4a78b8, 0x58a058, 0xe0b048, 0x8a58a8, 0xe8dcc8][(v / 7 % 6) as usize]; if kind == "bookcase" { im.rect(x, y - h, 2, h, rgb(c)); im.rect(x, y - h, 1, h, tone(rgb(c), 1.2)) } else if i % 2 == 0 { im.rect(x, y - h, 3, h, rgb(c)); im.rect(x, y - h, 3, 1, rgb(0xf4e8d0)); im.set(x, y - h + 2, tone(rgb(c), 2.0)) } } beam(&mut im, if wall { 1 } else { 2 }, y, if wall { 16 } else { 14 }, 2, 0xb8804c) } }
        "barrel" => return machine("keg", 0, false),
        "altar" => { im = Img::new(34, 44); beam(&mut im, 1, 32, 32, 11, 0x9a98b0); beam(&mut im, 5, 27, 24, 6, 0xb0aec8); for s in [-1.0, 1.0] { im.poly(&[(17.0, 16.0), (17.0 + s * 13.0, 5.0), (17.0 + s * 11.0, 18.0), (17.0 + s * 5.0, 24.0)], ramp(0xe0d8b0)[if s < 0.0 { 3 } else { 2 }]); im.ell(17.0 + s * 9.0, 12.0, 2.0, 2.0, rgb(0xa080c0)) } im.ball(17.0, 17.0, 2.6, 8.0, 0xf0e8c8); for x in [4, 28] { im.rect(x, 24, 3, 6, rgb(0xfff4e0)); im.rect(x + 1, 21 + o, 1, 3 - o, rgb(0xffb040)); } }
        "kitchen" | "stove" => { im = Img::new(16, 30); let stove = kind == "stove"; if stove { beam(&mut im, 0, 10, 16, 19, 0x5a5868); im.rect(0, 8, 16, 3, rgb(0x8a8898)); im.rect(3, 15, 10, 8, rgb(0x2a2030)); im.rect(4, 17, 8, 5, rgb(0xf07828)); im.rect(5 + o, 18, 5, 3, rgb(0xffd860)); im.rect(3, 12, 2, 1, rgb(0xe8e0e0)); im.rect(10, 12, 2, 1, rgb(0xe8e0e0)); cyl(&mut im, 3, 2, 10, 6, 0xc86848); im.ell(8.0, 2.5, 5.0, 1.6, rgb(0xf0a878)) } else { beam(&mut im, 0, 10, 16, 19, 0xc89c68); im.rect(0, 7, 16, 4, rgb(0xe8e4e8)); im.rect(0, 10, 16, 1, rgb(0xa8a4b0)); im.rect(2, 14, 12, 12, ramp(0xc89c68)[3]); im.rect(2, 25, 12, 1, ramp(0xc89c68)[1]); im.rect(12, 18, 1, 3, w[0]); match var % 3 { 0 => { im.rect(3, 2, 4, 5, rgb(0x70b0c8)); im.ball(11.0, 5.0, 2.5, 2.5, 0xe04838) } 1 => { im.rect(3, 6, 10, 1, rgb(0x9a6c44)); im.ball(6.0, 5.0, 2.0, 1.8, 0xf09030); im.ball(10.0, 5.0, 2.0, 1.8, 0x68b850) } _ => { im.rect(4, 7, 8, 3, rgb(0x88b8d0)); im.rect(7, 1, 2, 6, rgb(0xb8b4c4)) } } } return im }
        "table" => { let (tw, th) = ((var / 100) as i32 * 16, (var % 100) as i32 * 16); im = Img::new(tw, th + 8); for x in [1, tw - 4] { beam(&mut im, x, th - 4, 3, 11, 0x7a5238) } beam(&mut im, 0, 2, tw, th - 3, 0xc08850); im.rect(0, th - 1, tw, 4, ramp(0x9a6838)[2]); im.rect(0, th + 2, tw, 1, w[0]); for k in 1..th / 6 { im.rect(1, 2 + k * 6, tw - 2, 1, ramp(0xc08850)[1]) } let c = match style { "inn" => 0xd85a50u32, "manor" => 0x5a6ab0, "witch" => 0x8a5aa8, _ => 0xf0e4cc }; im.rect(tw / 2 - 6, 2, 12, th, rgb(c)); im.rect(tw / 2 - 6, 2, 1, th, tone(rgb(c), 1.5)); im.rect(tw / 2 + 5, 2, 1, th, tone(rgb(c), -1.0)); im.ell(tw as f32 / 2.0, th as f32 / 2.0 + 1.0, 4.0, 2.8, rgb(0xf4f4fc)); im.ball(tw as f32 / 2.0, th as f32 / 2.0 - 0.5, 2.6, 2.2, [0xe04838, 0xf0a038, 0x88c050][var as usize / 7 % 3]); im.rect(2, 5, 3, 4, rgb(0xb8d8e8)); }
        "chair" => { im = Img::new(16, 24); beam(&mut im, 3, 4, 10, 4, WOOD); beam(&mut im, 3, 4, 2, 12, WOOD); beam(&mut im, 11, 4, 2, 12, WOOD); im.rect(5, 9, 6, 2, w[1]); beam(&mut im, 2, 14, 12, 4, 0xc89058); im.rect(3, 14, 10, 2, rgb(0xd87858)); beam(&mut im, 2, 18, 2, 5, 0x7a5238); beam(&mut im, 12, 18, 2, 5, 0x7a5238) }
        "counter" => { let tw = var as i32 * 16; im = Img::new(tw, 26); let c = match style { "stone" => 0x7a7888, "clinic" => 0xe0e8f0, _ => 0xa87040 }; beam(&mut im, 0, 9, tw, 16, c); for x in 0..tw / 16 { im.rect(x * 16 + 3, 13, 10, 9, ramp(c)[3]); im.rect(x * 16 + 3, 21, 10, 1, ramp(c)[1]); im.rect(x * 16 + 12, 13, 1, 9, ramp(c)[1]) } im.rect(0, 5, tw, 5, ramp(if style == "clinic" { 0xb8dce0 } else { 0xd0985c })[3]); im.rect(0, 5, tw, 1, ramp(0xd0985c)[4]); im.rect(0, 9, tw, 1, ramp(c)[0]); im.rect(4, 2, 7, 4, rgb(0x8a6a50)); im.rect(5, 0, 5, 3, rgb(0xd8d0c0)); im.ball(tw as f32 - 8.0, 3.5, 2.6, 2.6, 0xf0c848) }
        "plant" => { cyl(&mut im, 5, 18, 10, 8, 0xc87850); im.rect(4, 17, 12, 2, ramp(0xc87850)[3]); foliage(&mut im, &[(6.0, 13.0, 4.5), (14.0, 13.0, 4.5), (10.0, 8.0, 5.5)], 0x58a850, 3, (10.0, 11.0, 9.0, 9.0)) }
        "lamp" => { im = Img::new(16, 34); im.rect(7, 12, 2, 18, rgb(0xb88840)); im.rect(4, 30, 8, 3, rgb(0xb88840)); im.rect(4, 30, 8, 1, rgb(0xf0c868)); im.poly(&[(4.0, 2.0), (12.0, 2.0), (15.0, 12.0), (1.0, 12.0)], rgb(0xffe8a8)); im.rect(1, 11, 14, 1, rgb(0xe0a850)); im.rect(5, 4, 2, 6, rgb(0xffffff)) }
        "anvil" => { im = Img::new(20, 22); beam(&mut im, 5, 15, 10, 6, 0x8a5c3c); im.rect(7, 11, 6, 4, rgb(0x4a4858)); im.rect(2, 6, 16, 5, rgb(0x5a5868)); im.poly(&[(2.0, 6.0), (-2.0, 7.0), (2.0, 10.0)], rgb(0x5a5868)); im.rect(1, 6, 17, 1, rgb(0xb0aec0)); im.rect(8, 4, 7, 2, rgb(0xff9040)) }
        "loomprop" => return machine("loom", 0, false),
        "case" => { im = Img::new(16, 26); beam(&mut im, 0, 12, 16, 13, 0x8a5c50); im.rect(1, 3, 14, 9, rgb(0x88b8c8)); im.rect(2, 4, 12, 7, rgb(0xc8e8f0)); im.rect(2, 10, 12, 2, rgb(0x7a3a4a)); if var > 0 { im.ball(8.0, 8.0, 3.0, 2.6, [0xf0c848, 0xc87850, 0xb0a8d0, 0x68c8a0, 0xe8dcc8][var as usize % 5]) } im.line(3, 9, 7, 4, rgb(0xffffff)); im.rect(5, 16, 6, 3, rgb(0xf0d890)) }
        "trough" => { im = Img::new(16, 18); beam(&mut im, 0, 7, 16, 10, 0x9a6c44); im.rect(0, 5, 16, 4, w[0]); if var > 0 { for i in 0..20 { let (x, y) = ((hash(i, 1, 3) % 16) as i32, 2 + (hash(i, 2, 3) % 6) as i32); im.line(x, y, x + 2, y + 1, ramp(0xe8c850)[1 + (i % 4) as usize]) } } return im }
        "cauldron" => { im = Img::new(24, 30); im.ball(12.0, 19.0, 10.0, 8.5, 0x4a4660); im.ell(12.0, 12.0, 9.5, 3.6, rgb(0x6a6680)); im.ell(12.0, 12.0, 7.6, 2.6, rgb(0x70d868)); im.ell(9.0 + o as f32 * 3.0, 11.5, 2.0, 1.0, rgb(0xd0ffb0)); im.rect(5 + o * 9, 6 - o, 2, 2, rgb(0x90f080)); im.rect(12, 3 + o * 2, 2, 2, rgb(0xb8ffa0)); for x in [5, 11, 17] { im.rect(x, 27, 2, 3, rgb(0xf08030)); im.set(x, 26, rgb(0xffd860)) } }
        "cot" | "bed" | "bigbed" => { let ww = if kind == "bigbed" { 32 } else { 16 }; im = Img::new(ww, 40); let c = match style { "clinic" => 0x88c0cc, "inn" => 0xc85850, "manor" => 0x5a6ab0, "witch" => 0x8a5aa8, "stone" => 0x8a7a68, _ => [0xd87058, 0x5a90b8, 0x68a858, 0xc890c0, 0xe0a848][var as usize % 5] }; let r = ramp(c); beam(&mut im, 0, 2, ww, 12, 0x9a6438); im.rect(1, 9, ww - 2, 25, rgb(0xf8f4ec)); for x in 0..ww / 16 { im.rect(3 + x * 16, 10, 10, 6, rgb(0xffffff)); im.rect(3 + x * 16, 15, 10, 1, rgb(0xc8c4d8)) } im.rect(1, 18, ww - 2, 16, r[2]); im.rect(1, 18, ww - 2, 2, rgb(0xfff4e4)); im.rect(1, 20, ww - 2, 1, r[1]); for y in [24, 30] { for x in 0..ww / 4 { im.rect(1 + x * 4, y - (x % 2) * 2, 2, 2, r[3]) } } im.rect(ww - 2, 18, 1, 16, r[1]); beam(&mut im, 0, 33, ww, 6, 0xa87040); return im }
        "desk" => { im = Img::new(32, 28); beam(&mut im, 0, 8, 32, 5, 0xb07844); beam(&mut im, 1, 13, 9, 14, 0x9a6438); beam(&mut im, 22, 13, 9, 14, 0x9a6438); for y in [15, 20] { im.rect(3, y, 5, 3, w[3]); im.rect(24, y, 5, 3, w[3]) } im.rect(9, 5, 9, 5, rgb(0xfff8e8)); im.rect(10, 7, 6, 1, rgb(0x9a90a0)); im.rect(21, 2, 2, 6, rgb(0xe8e8f0)); im.rect(24, 4, 4, 5, rgb(0x4a78b8)); im.rect(4, 3, 3, 6, rgb(0xffe8a8)) }
        "wardrobe" => { im = Img::new(18, 36); beam(&mut im, 1, 3, 16, 32, 0x9a6040); im.rect(0, 1, 18, 3, ramp(0xb87850)[3]); for x in [3, 10] { im.rect(x, 7, 5, 24, ramp(0xb87850)[2]); im.rect(x, 7, 5, 1, ramp(0xb87850)[4]); im.rect(x + 4, 7, 1, 24, ramp(0xb87850)[1]) } im.set(7, 19, rgb(0xf0c848)); im.set(10, 19, rgb(0xf0c848)) }
        "stairs" => { im = Img::new(16, 26); for k in 0..6 { beam(&mut im, k, 22 - k * 4, 16 - k, 4, tone(rgb(0xb8804c), -(k as f32) * 0.35) & 0xffffff) } return im }
        _ => im.rect(2, 4, 16, 22, rgb(0xff00ff)),
    }
    im.outline();
    if snowy && !kind.starts_with("case") { snow(&mut im, 4) }
    im
}
