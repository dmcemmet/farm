//! Ground baking: the whole map becomes one image with organic borders, banks, cliffs and scattered detail.
//! Water and lava stay transparent so that animated tiles can show through from below.
use crate::canvas::*;
use sim::map::{Map, G};

pub struct Pal { grass: u32, blade: u32, meadow: u32, dirt: u32, sand: u32, leaf: [u32; 3] }
fn pal(season: usize) -> Pal {
    match season {
        0 => Pal { grass: 0x86c850, blade: 0x68ac40, meadow: 0x9ad45c, dirt: 0xc89c68, sand: 0xf0d8a0, leaf: [0xf8b8d0, 0xffffff, 0xffe468] },
        1 => Pal { grass: 0x62b048, blade: 0x4a943c, meadow: 0x78c050, dirt: 0xc49862, sand: 0xf4dca0, leaf: [0xffffff, 0xf8d848, 0xf08070] },
        2 => Pal { grass: 0xc8a848, blade: 0xa88638, meadow: 0xd8b858, dirt: 0xb0845a, sand: 0xe8cc98, leaf: [0xd85830, 0xe88838, 0xa84830] },
        _ => Pal { grass: 0xe4eef8, blade: 0xc4d4ea, meadow: 0xf0f6fc, dirt: 0xc0b4b8, sand: 0xe8e4e4, leaf: [0xc4d4ea, 0xffffff, 0xb0c4e0] },
    }
}
const CAVE: [(u32, u32, u32); 5] = [(0x8a7868, 0x5c5060, 0x382e44), (0x6a8a98, 0x3e6078, 0x263850), (0x7a7450, 0x4c5a40, 0x2c3430), (0x8a5850, 0x5c3438, 0x34202c), (0x807ca0, 0x54507c, 0x2c2848)];

fn is_wet(g: G) -> bool { matches!(g, G::Water | G::Lava) }
fn rank(g: G) -> i32 { match g { G::Water | G::Lava => 0, G::Sand => 1, G::Dirt => 2, G::Cobble => 3, G::Rock => 4, G::CaveFloor => 2, _ => 5 } }
/// Tiles whose outline follows the grid exactly.
fn hard(g: G) -> bool { matches!(g, G::Plank | G::Floor | G::Rug | G::Wall | G::Void | G::Cliff | G::CaveWall) }

pub fn bake(m: &Map, season: usize) -> Img {
    let (w, h) = (m.w * 16, m.h * 16);
    let at = |x: i32, y: i32| m.at(x.clamp(0, m.w - 1), y.clamp(0, m.h - 1));
    // 1. which material covers each pixel
    let mut t = vec![G::Void; (w * h) as usize];
    for y in 0..h { for x in 0..w {
        let c = at(x / 16, y / 16);
        let i = (y * w + x) as usize;
        if hard(c) { t[i] = c; continue }
        let (fx, fy) = (x as f32 / 16.0 - 0.5, y as f32 / 16.0 - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (ax, ay) = (fx - x0, fy - y0);
        let mut best = (c, -9.0);
        let corners = [(x0 as i32, y0 as i32, (1.0 - ax) * (1.0 - ay)), (x0 as i32 + 1, y0 as i32, ax * (1.0 - ay)), (x0 as i32, y0 as i32 + 1, (1.0 - ax) * ay), (x0 as i32 + 1, y0 as i32 + 1, ax * ay)].map(|(a, b, k)| (at(a, b), k));
        if corners.iter().all(|q| q.0 == c || hard(q.0)) { t[i] = c; continue }
        for (g, _) in corners { if hard(g) { continue } let s: f32 = corners.iter().filter(|q| q.0 == g).map(|q| q.1).sum::<f32>() + (noise(x as f32 / 5.0, y as f32 / 5.0, 11 + rank(g) as u32) - 0.5) * 0.24 + rank(g) as f32 * 0.004; if s > best.1 { best = (g, s) } }
        t[i] = best.0;
    } }
    let tg = |x: i32, y: i32| t[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
    let p = pal(season);
    let mut im = Img::new(w, h);
    let grass = |x: i32, y: i32, base: u32, blade: u32| -> u32 {
        let n = noise(x as f32 / 34.0, y as f32 / 26.0, 5) + (noise(x as f32 / 9.0, y as f32 / 7.0, 6) - 0.5) * 0.35;
        let c = if n > 0.68 { tone(rgb(base), 0.45) } else if n < 0.3 { mix(rgb(base), rgb(blade), 0.38) } else { rgb(base) };
        // tufts: little v-shaped strokes on a jittered grid
        let (gx, gy) = (x.div_euclid(9), y.div_euclid(8));
        let k = hash(gx, gy, 21);
        let (ox, oy) = (x - gx * 9 - 1 - (k % 4) as i32, y - gy * 8 - 1 - (k / 5 % 4) as i32);
        if k % 5 < 3 { match (ox, oy) { (0, 0) | (3, 0) | (1, 1) | (3, 1) | (2, 2) | (1, 2) => return if (ox, oy) == (0, 0) || (ox, oy) == (3, 0) { mix(c, rgb(blade), 0.45) } else { mix(c, rgb(blade), 0.85) }, (2, 0) if k % 5 == 0 => return tone(c, 0.7), _ => {} } }
        c
    };
    for y in 0..h { for x in 0..w {
        let g = tg(x, y);
        let (tx, ty) = (x / 16, y / 16);
        let (px, py) = (x % 16, y % 16);
        let c = match g {
            G::Grass => grass(x, y, p.grass, p.blade),
            G::Meadow => grass(x, y, p.meadow, p.blade),
            G::Dirt => {
                let b = rgb(p.dirt); let n = noise(x as f32 / 12.0, y as f32 / 8.0, 9);
                let mut c = if n > 0.62 { tone(b, 0.4) } else if n < 0.33 { tone(b, -0.4) } else { b };
                let k = hash(x / 5, y / 4, 13); if k % 13 == 0 && x % 5 < 3 && y % 4 < 2 { c = if y % 4 == 0 { tone(b, 1.3) } else { tone(b, -1.2) } }
                if hash(x, y, 14) % 41 == 0 { c = tone(b, -0.8) } c
            }
            G::Sand => { let b = rgb(p.sand); let r = ((y as f32 + (x as f32 / 9.0).sin() * 2.4 + noise(x as f32 / 20.0, y as f32 / 20.0, 3) * 14.0) / 7.0).fract(); let mut c = if r < 0.16 { tone(b, -0.5) } else if r < 0.3 { tone(b, 0.5) } else { b }; if hash(x, y, 15) % 67 == 0 { c = tone(b, -1.1) } c }
            G::Cobble => {
                let row = y.div_euclid(7); let off = (hash(row, 3, 5) % 8) as i32; let cw = 9; let q = x + off; let id = q.div_euclid(cw);
                let (sx, sy) = (q.rem_euclid(cw), y.rem_euclid(7)); let v = hf(id, row, 17);
                let b = rgb(match season { 3 => 0xb4b8cc, _ => 0xb0a498 }); let b = mix(b, rgb(if v > 0.7 { 0x98a0b0 } else { 0xc4a890 }), 0.35);
                let corner = (sx == 1 || sx == cw - 1) && (sy == 1 || sy == 6);
                if sx == 0 || sy == 0 || corner { tone(b, -2.0) } else if sy == 1 || sx == 1 { tone(b, 0.9 + v * 0.4) } else if sy == 6 || sx == cw - 1 { tone(b, -0.9) } else { tone(b, (v - 0.5) * 1.1 + if hash(x, y, 2) % 13 == 0 { -0.6 } else { 0.0 }) }
            }
            G::Rock => { let b = rgb(if season == 3 { 0xc4c8d8 } else { 0xa8a098 }); let n = noise(x as f32 / 8.0, y as f32 / 6.0, 19); let e = noise(x as f32 / 8.0 + 0.15, y as f32 / 6.0 + 0.2, 19) - n; let mut c = tone(b, (n - 0.5) * 0.9 + if e.abs() > 0.06 { e * 5.0 } else { 0.0 }); if hash(x / 3, y / 2, 23) % 29 == 0 { c = tone(b, -1.4) } c }
            G::Plank => { let vert = is_wet(at(tx - 1, ty)) || is_wet(at(tx + 1, ty)) || at(tx - 1, ty) != G::Plank || at(tx + 1, ty) != G::Plank; let indoor = !m.id.outdoor(); let b = rgb(if indoor { 0x9a6844 } else { 0xb48450 });
                let run_v = m.id == sim::MapId::Beach && ty < 34; let _ = vert;
                let (a, q) = if run_v || indoor { (y, x) } else { (x, y) };
                let k = a.rem_euclid(6); let v = hf(a.div_euclid(6), (q / 40) * 3, 7) - 0.5;
                if k == 0 { tone(b, -2.0) } else if k == 1 { tone(b, 0.9) } else if hash(a, q / 9, 8) % 9 == 0 { tone(b, -0.7 + v) } else { tone(b, v) } }
            G::Water | G::Lava => 0,
            G::Floor | G::Rug => floor(m, x, y),
            G::Wall => wall(m, tx, ty, px, py, x, y),
            G::Void => rgb(if m.id.outdoor() { 0x101018 } else { 0x140f1c }),
            G::Cliff => cliff(m, tx, ty, x, y, season),
            G::CaveFloor => { let b = rgb(CAVE[m.biome.min(4) as usize].0); let n = noise(x as f32 / 10.0, y as f32 / 8.0, 29 + m.biome); let e = noise(x as f32 / 10.0 + 0.12, y as f32 / 8.0 + 0.15, 29 + m.biome) - n; let mut l = (n - 0.5) * 0.9 + if e.abs() > 0.05 { e * 9.0 } else { 0.0 };
                if m.biome == 4 { let (kx, ky) = ((x + (y / 16 % 2) * 8) % 16, y % 16); if kx == 0 || ky == 0 { l -= 1.3 } else if kx == 1 || ky == 1 { l += 0.5 } } let k = hash(x / 4, y / 3, 31); if k % 17 == 0 && x % 4 < 3 { l += if y % 3 == 0 { 0.9 } else { -0.8 } } tone(b, l) }
            G::CaveWall => cave_wall(m, tx, ty, x, y),
        };
        im.px[(y * w + x) as usize] = c;
    } }
    // 2. lips, banks and shadows where materials meet
    let src = im.clone();
    for y in 0..h { for x in 0..w {
        let g = tg(x, y);
        let i = (y * w + x) as usize;
        if hard(g) && g != G::Plank { continue }
        if is_wet(g) {
            // earth bank under land that lies above, foam and depth further out
            let mut d = 99; for k in 1..=9 { if y - k >= 0 && !is_wet(tg(x, y - k)) { d = k; break } }
            let above = if d < 99 { tg(x, y - d) } else { G::Water };
            let bank = match above { G::Sand => 0, G::Plank => 5, _ => 6 } + (noise(x as f32 / 4.0, y as f32 / 30.0, 41) * 2.0) as i32;
            if d <= bank && above != G::Sand && d < 99 {
                let b = rgb(match above { G::Plank => 0x6a4830, G::Rock | G::Cobble => 0x8a8290, G::CaveFloor | G::CaveWall => CAVE[m.biome.min(4) as usize].1, _ => if season == 3 { 0x8a7a88 } else { 0x9a6c48 } });
                let v = hf(x / 4, (y / 3) as i32, 43); im.px[i] = tone(b, if d == bank { -2.2 } else if d == 1 { -1.6 } else { 0.4 - d as f32 * 0.25 + (v - 0.5) * 1.2 });
                continue;
            }
            let mut near = 99.0f32; for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] { for k in 1..=14 { if !is_wet(tg(x + dx * k, y + dy * k)) { near = near.min(k as f32 * if dx != 0 && dy != 0 { 1.41 } else { 1.0 }); break } } }
            let near = near.min((d - bank).max(1) as f32) + (noise(x as f32 / 6.0, y as f32 / 6.0, 47) - 0.5) * 2.5;
            im.px[i] = if g == G::Lava { if near < 2.0 { rgb(0xffe070) } else if near < 5.0 { 0x70ffc040 } else { 0 } }
                else if near < 1.3 { 0xe0ffffff } else if near < 3.0 { 0x60e8fcff } else if near < 7.0 { 0x38c8f4f4 } else if near > 13.0 { 0x30102868 } else { 0 };
            continue;
        }
        let (up, le, ri, dn) = (tg(x, y - 1), tg(x - 1, y), tg(x + 1, y), tg(x, y + 1));
        let gr = |g: G| matches!(g, G::Grass | G::Meadow);
        if gr(g) {
            let blade = rgb(p.blade);
            if [up, le, ri, dn].iter().any(|q| !gr(*q) && !hard(*q)) { im.px[i] = if gr(dn) { tone(blade, 0.1) } else { tone(blade, -1.1) } }
            else if !gr(tg(x, y + 2)) && !hard(tg(x, y + 2)) { im.px[i] = blade }
        } else if !hard(g) || g == G::Plank {
            // land above casts a thin shadow down onto paths
            for k in 1..=2 { if gr(tg(x, y - k)) { im.px[i] = tone(src.px[i], if k == 1 { -1.7 } else { -0.8 }); break } }
            if g == G::Sand { let mut wet = false; for k in 1..=5 { if is_wet(tg(x, y + k)) || is_wet(tg(x + k, y)) || is_wet(tg(x - k, y)) || is_wet(tg(x, y - k)) { wet = true } } if wet { im.px[i] = tone(src.px[i], -1.0) } }
            if g == G::Plank && (is_wet(dn) || is_wet(tg(x, y + 2)) || is_wet(tg(x, y + 3))) { im.px[i] = tone(rgb(0x7a5434), if is_wet(dn) { -2.0 } else { 0.0 }) }
            else if g == G::Plank && (is_wet(le) || is_wet(ri)) { im.px[i] = tone(src.px[i], -1.5) }
        }
        // foot of walls and cliffs
        for k in 1..=5 { let q = tg(x, y - k); if matches!(q, G::Cliff | G::CaveWall | G::Wall) { im.px[i] = tone(im.px[i], -1.9 + k as f32 * 0.32); break } }
    } }
    // 3. scattered decoration on open grass
    if m.id.outdoor() { for ty in 0..m.h { for tx in 0..m.w {
        let k = hash(tx, ty, 77);
        let g = m.at(tx, ty);
        let (x, y) = (tx * 16 + 3 + (k / 7 % 9) as i32, ty * 16 + 3 + (k / 63 % 9) as i32);
        if matches!(g, G::Grass | G::Meadow) && k % 9 == 0 && [(-3, -3), (4, 4), (-3, 4), (4, -3)].iter().all(|(a, b)| matches!(tg(x + a, y + b), G::Grass | G::Meadow)) {
            let c = p.leaf[(k / 600 % 3) as usize]; let r = ramp(c);
            match season {
                0 | 1 => for (dx, dy) in [(0, 0), (4, 2), (1, 5)].iter().take(1 + (k / 900 % 3) as usize) { let (x, y) = (x + dx, y + dy); im.set(x, y + 2, rgb(p.blade)); im.set(x, y - 1, r[2]); im.set(x - 1, y, r[2]); im.set(x + 1, y, r[1]); im.set(x, y + 1, r[1]); im.set(x, y, rgb(if c == 0xffe468 || c == 0xf8d848 { 0xe88830 } else { 0xffe060 })) },
                2 => for (dx, dy) in [(0, 0), (5, 1), (2, 5), (-2, 3)] { im.set(x + dx, y + dy, r[2]); im.set(x + dx + 1, y + dy, r[3]); im.set(x + dx, y + dy + 1, r[1]) },
                _ => { im.ell(x as f32, y as f32, 4.0, 1.8, rgb(0xffffff)); im.line(x - 3, y + 2, x + 3, y + 2, rgb(0xb8cce6)) }
            }
        }
        if g == G::Sand && k % 23 == 0 && !m.is_solid(tx, ty) { if k % 2 == 0 { im.ell(x as f32, y as f32, 1.8, 1.4, rgb(0xfff4e8)); im.set(x, y + 1, rgb(0xd8a898)) } else { for i in 0..3 { im.set(x + i, y + i % 2, rgb(0xb8d8c0)) } } }
        if g == G::Water && k % 37 == 0 && m.at(tx, ty - 1) != G::Water && m.id != sim::MapId::Beach && season != 3 { let y = ty * 16 + 12; for i in 0..4 { let xx = tx * 16 + 3 + i * 3; im.line(xx, y + 6, xx + (i % 2), y - 5 - (i % 3) * 2, rgb(0x4a8a48)); im.rect(xx + (i % 2), y - 7 - (i % 3) * 2, 1, 3, rgb(0x8a5a38)) } }
    } } }
    im
}

fn cliff(m: &Map, tx: i32, ty: i32, x: i32, y: i32, season: usize) -> u32 {
    let is = |yy: i32| yy < 0 || m.at(tx, yy) == G::Cliff;
    let mut below = 0; while below < 4 && ty + below + 1 < m.h && is(ty + below + 1) { below += 1 }
    let base = rgb(if season == 3 { 0x9a98b0 } else { 0x9a8878 });
    let py = y % 16;
    if below < 3 {
        let from_bottom = below * 16 + 15 - py;
        let strat = y as f32 + (noise(x as f32 / 14.0, y as f32 / 40.0, 51) - 0.5) * 9.0;
        let k = strat.rem_euclid(11.0);
        let col = noise(x as f32 / 5.0, (strat / 11.0).floor() * 3.0, 53);
        let col2 = noise(x as f32 / 5.0 + 0.25, (strat / 11.0).floor() * 3.0, 53);
        let mut l = (col - 0.5) * 2.0 + (col2 - col) * 5.0 - 0.6 + from_bottom as f32 * 0.014;
        if k < 1.0 { l -= 1.6 } else if k < 2.4 { l += 1.1 }
        if from_bottom < 4 { l -= 1.0 }
        // grassy lip at the top of the face
        if below == 2 || !is(ty - 1) { let lip = 3 + (hash(x / 3, ty, 55) % 4) as i32; let top_row = if below == 2 { py } else { 99 }; if top_row < lip { let g = rgb(pal(season).grass); return if top_row == lip - 1 { tone(rgb(pal(season).blade), -0.6) } else { tone(g, 0.3) } } if top_row < lip + 3 { l -= 1.1 } }
        tone(base, l)
    } else {
        // plateau: dark grass with boulders
        let b = rgb(match season { 3 => 0xd4dff0, 2 => 0xa08a48, _ => 0x5a9450 });
        let n = noise(x as f32 / 13.0, y as f32 / 10.0, 57); let e = noise(x as f32 / 13.0 + 0.1, y as f32 / 10.0 + 0.13, 57) - n;
        if n > 0.7 { tone(base, e * 9.0 + 0.2) } else if n > 0.665 { tone(b, -1.7) } else { let k = hash(x / 3, y / 3, 59); tone(b, (n - 0.5) * 0.9 + if k % 23 == 0 { -0.6 } else if k % 31 == 0 { 0.5 } else { 0.0 }) }
    }
}
fn cave_wall(m: &Map, tx: i32, ty: i32, x: i32, y: i32) -> u32 {
    let (_, face, cap) = CAVE[m.biome.min(4) as usize];
    let wall = |a: i32, b: i32| !m.inside(a, b) || m.at(a, b) == G::CaveWall;
    let py = y % 16;
    let d = if !wall(tx, ty + 1) { 15 - py } else if !wall(tx, ty + 2) { 31 - py } else { 99 };
    let edge = 24 + (noise(x as f32 / 6.0, ty as f32, 61) * 5.0) as i32;
    if d < edge {
        let b = rgb(face);
        if m.biome == 4 { let (kx, ky) = ((x + (y / 8 % 2) * 7) % 14, y % 8); let mut l = (hf((x + (y / 8 % 2) * 7) / 14, y / 8, 63) - 0.5) + d as f32 * 0.03; if kx == 0 || ky == 7 { l -= 1.7 } else if ky == 0 || kx == 1 { l += 0.9 } return tone(b, l) }
        let n = noise(x as f32 / 6.0, y as f32 / 9.0, 65); let e = noise(x as f32 / 6.0 + 0.2, y as f32 / 9.0 + 0.1, 65) - n;
        let mut l = (n - 0.5) * 1.6 + e * 8.0 + d as f32 * 0.035 - 0.3; if d < 3 { l -= 1.0 } if d > edge - 4 { l += 1.3 } if d == edge - 1 { l += 0.6 }
        let k = hash(x / 5, y / 6, 67); if m.biome == 2 && k % 6 == 0 && x % 5 < 2 { return tone(rgb(0x6a5038), 0.6 - (x % 5) as f32) } if m.biome == 3 && k % 23 == 0 && (x + y) % 5 < 2 { return rgb(0xf07830) } if m.biome == 1 && k % 9 == 0 && x % 5 == 1 { return tone(rgb(0x68b8c8), -0.4) }
        tone(b, l)
    } else {
        let b = rgb(cap); let mut l = (noise(x as f32 / 9.0, y as f32 / 9.0, 69) - 0.5) * 0.9;
        // rim light along the edges of the mass
        for k in 1..=3 { if !wall((x - k).div_euclid(16), ty) || !wall((x + k).div_euclid(16), ty) || !wall(tx, (y - k).div_euclid(16)) { l += 1.7 - k as f32 * 0.4; break } }
        if d < edge + 2 { l += 1.0 } tone(b, l)
    }
}
fn floor(m: &Map, x: i32, y: i32) -> u32 {
    let g = m.at(x / 16, y / 16);
    let plank = |b: u32, wd: i32| { let r = y.div_euclid(wd); let k = y.rem_euclid(wd); let off = (hash(r, 1, 71) % 48) as i32; let q = (x + off).rem_euclid(48); let v = hf((x + off).div_euclid(48), r, 73) - 0.5; let grain = noise(x as f32 / 9.0, y as f32 * 0.9, 75); let b = rgb(b); if k == 0 || q == 0 { tone(b, -1.5) } else if k == 1 { tone(b, 0.6 + v) } else { tone(b, v * 0.9 + if grain > 0.7 { -0.5 } else { 0.0 }) } };
    let tile = |a: u32, b: u32, s: i32| { let (i, j) = (x.div_euclid(s), y.div_euclid(s)); let (kx, ky) = (x.rem_euclid(s), y.rem_euclid(s)); let c = rgb(if (i + j) % 2 == 0 { a } else { b }); if kx == 0 || ky == 0 { tone(c, 0.8) } else if kx == s - 1 || ky == s - 1 { tone(c, -0.9) } else { tone(c, (hf(i, j, 79) - 0.5) * 0.5) } };
    if g == G::Rug {
        let same = |a: i32, b: i32| m.at(a, b) == G::Rug;
        let (tx, ty, px, py) = (x / 16, y / 16, x % 16, y % 16);
        let mut d = 16; if !same(tx - 1, ty) { d = d.min(px) } if !same(tx + 1, ty) { d = d.min(15 - px) } if !same(tx, ty - 1) { d = d.min(py) } if !same(tx, ty + 1) { d = d.min(15 - py) }
        let (a, b, c) = match m.style.as_str() { "inn" => (0xb04040, 0xe8c070, 0x8a2c38), "manor" => (0x3f5494, 0xe8d088, 0x2c3a70), "museum" => (0x7a4a8a, 0xe8d0a0, 0x5a346a), "witch" => (0x4a3a7a, 0xb0a0f0, 0x342858), "clinic" => (0x78b8c0, 0xf0f8f8, 0x5898a4), "stone" => (0x9a5a40, 0xe8b878, 0x743e30), "shop" => (0x4a8a60, 0xf0e0b0, 0x34684a), _ => (0xc06848, 0xf4dca8, 0x94483a) };
        return if d == 0 { if (x + y) % 2 == 0 { rgb(b) } else { tone(rgb(a), -1.5) } } else if d == 2 || d == 3 { rgb(b) } else if d < 5 { rgb(a) } else { let q = ((x.rem_euclid(16) - 8).abs() + (y.rem_euclid(16) - 8).abs()) as i32; if q == 6 { rgb(b) } else if q < 3 { rgb(b) } else if q < 6 { rgb(c) } else if (x + y) % 2 == 0 { rgb(a) } else { tone(rgb(a), -0.3) } };
    }
    match m.style.as_str() {
        "inn" => plank(0xa8683c, 6), "shop" => plank(0xc89c68, 8), "stone" => { let (i, j) = ((x + y.div_euclid(12) % 2 * 9).div_euclid(18), y.div_euclid(12)); let (kx, ky) = ((x + y.div_euclid(12) % 2 * 9).rem_euclid(18), y.rem_euclid(12)); let b = rgb(0x8c8894); if kx == 0 || ky == 0 { tone(b, -1.6) } else if kx == 1 || ky == 1 { tone(b, 0.9) } else { tone(b, (hf(i, j, 81) - 0.5) * 1.3) } }
        "clinic" => tile(0xf0f0ec, 0xc4dce0, 16), "museum" => tile(0xd8d0dc, 0x9088a8, 16), "manor" => plank(0x8a5038, 5), "witch" => plank(0x6a4a5c, 7),
        "barn" => { let c = plank(0xa87c50, 8); let k = hash(x / 3, y, 83); if k % 15 == 0 { rgb(0xe8c860) } else if k % 31 == 0 { rgb(0xf8e090) } else { c } }
        _ => plank(0xc08c58, 7),
    }
}
fn wall(m: &Map, tx: i32, ty: i32, px: i32, py: i32, x: i32, y: i32) -> u32 {
    let solid = |a: i32, b: i32| matches!(m.at(a, b), G::Wall | G::Void);
    let cap = rgb(match m.style.as_str() { "stone" => 0x4a4454, "museum" => 0x4a3c5c, "witch" => 0x34243c, "clinic" => 0x5a7080, "barn" => 0x5a3428, _ => 0x4c3230 });
    let open = |a: i32, b: i32| m.inside(a, b) && !solid(a, b);
    let mut k = -1; if open(tx, ty + 1) { k = 15 - py } else if ty == 0 && open(tx, ty + 2) || ty > 0 && open(tx, ty + 2) && m.at(tx, ty + 1) == G::Wall && ty <= 1 { k = 31 - py } else if ty == 0 && m.at(tx, 1) == G::Wall && (open(tx, 2)) { k = 31 - py }
    if k < 0 || k > 28 {
        let d = [(open(tx - 1, ty), px), (open(tx + 1, ty), 15 - px), (open(tx, ty - 1), py)].iter().filter(|q| q.0).map(|q| q.1).min().unwrap_or(9);
        return if d == 0 { tone(cap, -1.6) } else if d < 3 { tone(cap, 1.3) } else if k > 28 { tone(cap, if k == 29 { -1.0 } else { 1.0 }) } else { cap };
    }
    // wallpaper above, wainscot below
    let (paper, wood) = match m.style.as_str() { "inn" => (0xe8c890, 0x8a5434), "shop" => (0xc8dcb0, 0xa87848), "stone" => (0x9a94a0, 0x6a6474), "clinic" => (0xe8f4f4, 0x88b8c0), "museum" => (0xc8b8d8, 0x6a4a78), "manor" => (0xb8c4dc, 0x7a4834), "witch" => (0x7a5a8a, 0x4a3040), "barn" => (0xb86848, 0x8a4a34), _ => (0xf4dcae, 0xa87048) };
    if m.style == "stone" { let row = y.div_euclid(7); let q = x + row * 5; let (kx, ky) = (q.rem_euclid(12), y.rem_euclid(7)); let v = hf(q.div_euclid(12), row, 85) - 0.5; let b = rgb(paper); return if kx == 0 || ky == 0 { tone(b, -1.8) } else if ky == 1 { tone(b, 0.8) } else { tone(b, v * 1.4 - if k < 3 { 0.9 } else { 0.0 }) } }
    if m.style == "barn" { let b = rgb(paper); let kx = x.rem_euclid(8); return if k < 2 { tone(b, -2.0) } else if kx == 0 { tone(b, -1.7) } else if kx == 1 { tone(b, 0.6) } else { tone(b, (hf(x.div_euclid(8), 1, 87) - 0.5) * 0.9 - (k > 25) as i32 as f32) } }
    if k < 11 { let b = rgb(wood); let kx = x.rem_euclid(16); if k == 10 { tone(b, 1.8) } else if k == 9 { tone(b, -1.2) } else if k < 2 { tone(b, -1.2 + k as f32 * 0.6) } else if (kx == 2 || kx == 13) && (3..8).contains(&k) || (k == 7 || k == 3) && (2..14).contains(&kx) { tone(b, if kx == 2 || k == 7 { -1.3 } else { 0.9 }) } else { b } }
    else { let b = rgb(paper); let shade = if k > 26 { -1.3 } else if k > 24 { -0.6 } else { 0.0 }; match m.style.as_str() {
        "manor" | "museum" => { let kx = x.rem_euclid(12); tone(b, shade + if kx < 2 { -0.7 } else if kx == 6 && k % 6 == 0 { 1.0 } else { 0.0 }) }
        "witch" => { if hash(x, y, 89) % 61 == 0 { rgb(0xf0e0a0) } else { tone(b, shade) } }
        "clinic" => tone(b, shade + if k == 14 { -1.0 } else { 0.0 }),
        _ => { let (kx, ky) = (x.rem_euclid(10), (k + x.div_euclid(10) % 2 * 4).rem_euclid(8)); tone(b, shade + if kx == 5 && ky < 3 || ky == 1 && (4..7).contains(&kx) { -0.6 } else { 0.0 }) }
    } }
}

/// Tileable 32x32 animated liquid. `f` in 0..8.
pub fn liquid(kind: u8, f: u8) -> Img {
    let mut im = Img::new(32, 32);
    let t = f as f32 / 8.0 * 6.283;
    // 0 river/lake, 1 sea, 2 cave, 3 lava, 4 winter
    let (a, b, c) = [(0x4a9ad8u32, 0x62b0e4, 0xb8ecff), (0x3488c8, 0x48a4d8, 0xb0f0f8), (0x2e6480, 0x3a7890, 0x80d0d8), (0xd84820, 0xf07828, 0xffe070), (0x70a8d0, 0x88bcdc, 0xe0f8ff)][kind as usize];
    let k = 6.2832 / 32.0;
    for y in 0..32 { for x in 0..32 {
        let (fx, fy) = (x as f32 * k, y as f32 * k);
        let v = (fx * 2.0 + (fy * 1.0 + t).sin() * 1.3).sin() + (fy * 3.0 + (fx * 2.0 - t).sin() * 1.1).sin() * 0.9 + (fx + fy * 2.0 + t).sin() * 0.5;
        im.set(x, y, if v > 1.75 { rgb(c) } else if v > 1.3 { mix(rgb(b), rgb(c), 0.4) } else if v > 0.1 { rgb(b) } else if v < -1.5 { tone(rgb(a), -0.6) } else { rgb(a) });
    } }
    im
}
