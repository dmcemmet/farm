//! Ground baking: the whole map becomes one image with organic borders, banks, cliffs and scattered detail.
//! Water and lava stay transparent so that animated tiles can show through from below.
use crate::canvas::*;
use sim::map::{Map, G};
use std::f32::consts::TAU;

/// The colours of the ground in a season.
pub struct Pal {
    grass: u32,
    blade: u32,
    meadow: u32,
    dirt: u32,
    sand: u32,
    leaf: [u32; 3],
}
fn pal(season: usize) -> Pal {
    match season {
        0 => Pal {
            grass: 0x86c850,
            blade: 0x68ac40,
            meadow: 0x9ad45c,
            dirt: 0xc89c68,
            sand: 0xf0d8a0,
            leaf: [0xf8b8d0, 0xffffff, 0xffe468],
        },
        1 => Pal {
            grass: 0x62b048,
            blade: 0x4a943c,
            meadow: 0x78c050,
            dirt: 0xc49862,
            sand: 0xf4dca0,
            leaf: [0xffffff, 0xf8d848, 0xf08070],
        },
        2 => Pal {
            grass: 0xc8a848,
            blade: 0xa88638,
            meadow: 0xd8b858,
            dirt: 0xb0845a,
            sand: 0xe8cc98,
            leaf: [0xd85830, 0xe88838, 0xa84830],
        },
        _ => Pal {
            grass: 0xe4eef8,
            blade: 0xc4d4ea,
            meadow: 0xf0f6fc,
            dirt: 0xc0b4b8,
            sand: 0xe8e4e4,
            leaf: [0xc4d4ea, 0xffffff, 0xb0c4e0],
        },
    }
}
const CAVE: [(u32, u32, u32); 5] = [
    (0x8a7868, 0x5c5060, 0x382e44),
    (0x6a8a98, 0x3e6078, 0x263850),
    (0x7a7450, 0x4c5a40, 0x2c3430),
    (0x8a5850, 0x5c3438, 0x34202c),
    (0x918c84, 0x5f5c5e, 0x2e2c30),
];

/// What a cave is made of: floor, face and top. The drains were bricked.
fn cave(m: &Map) -> (u32, u32, u32) {
    if m.style == "drain" {
        return (0x8a8278, 0x845e4c, 0x38302e);
    }
    CAVE[m.biome.min(4) as usize]
}

fn is_wet(g: G) -> bool {
    matches!(g, G::Water | G::Lava)
}
fn rank(g: G) -> i32 {
    match g {
        G::Water | G::Lava | G::Chasm => 0,
        G::Sand => 1,
        G::Dirt => 2,
        G::Cobble => 3,
        G::Rock => 4,
        G::CaveFloor => 2,
        G::Cliff | G::CaveWall => 6,
        _ => 5,
    }
}
/// Tiles whose outline follows the grid exactly.
fn hard(g: G) -> bool {
    matches!(g, G::Plank | G::Floor | G::Rug | G::Wall | G::Void)
}

/// Tone with ordered dithering between half steps, so gradients keep a hand-placed texture.
fn dt(c: u32, l: f32, x: i32, y: i32) -> u32 {
    tone(c, (l * 2.0 + bayer(x, y) - 0.5).round() / 2.0)
}

/// Go over a picture a row at a time, on as many threads as asked. `f` gets the row's number and its pixels.
fn rows<T: Send>(v: &mut [T], w: i32, threads: usize, f: impl Fn(i32, &mut [T]) + Sync) {
    const BAND: usize = 16;
    let w = w as usize;
    let work = std::sync::Mutex::new(v.chunks_mut(w * BAND).enumerate());
    let go = || loop {
        let next = work.lock().unwrap().next();
        let Some((i, band)) = next else { break };
        for (j, row) in band.chunks_mut(w).enumerate() {
            f((i * BAND + j) as i32, row)
        }
    };
    if threads < 2 {
        return go();
    }
    std::thread::scope(|s| {
        for _ in 1..threads {
            s.spawn(go);
        }
        go()
    })
}

/// The ground of a whole map, as fast as the machine can.
pub fn bake(m: &Map, season: usize) -> Img {
    bake_on(m, season, std::thread::available_parallelism().map_or(1, |n| n.get()).min(8))
}
/// The same without getting in anybody's way.
pub fn bake_quietly(m: &Map, season: usize) -> Img {
    bake_on(m, season, 1)
}
/// Draws the whole ground of a map, pixel by pixel. The work is shared out among threads, and comes out the same
/// however many there are.
fn bake_on(m: &Map, season: usize, threads: usize) -> Img {
    let (w, h) = (m.w * 16, m.h * 16);
    let n = (w * h) as usize;
    let at = |x: i32, y: i32| m.at(x.clamp(0, m.w - 1), y.clamp(0, m.h - 1));
    // 1. Which material covers each pixel: neighbouring tiles vote with a round kernel,
    //    looked up through a wobbly lens, so nothing natural follows the grid.
    let mut t = vec![G::Void; n];
    let outdoor = m.id.outdoor();
    let mut plain = vec![false; (m.w * m.h) as usize];
    for ty in 0..m.h {
        for tx in 0..m.w {
            let c = at(tx, ty);
            plain[(ty * m.w + tx) as usize] = hard(c) || (-2..=2).all(|a| (-2..=2).all(|b| at(tx + a, ty + b) == c))
        }
    }
    // a path runs true where it meets a flight of steps
    let flights: Vec<_> = m.props.iter().filter(|p| outdoor && p.kind == "ladder").collect();
    let calm = |x: i32, y: i32| {
        let near = |p: &&sim::map::Prop| {
            let (cx, cy) = (p.x * 16 + p.w * 8, p.y * 16 + 8);
            ((x - cx).abs() - p.w * 8).max((y - cy).abs() - 12)
        };
        flights.iter().map(near).min().map_or(1.0, |d| (d as f32 / 36.0).clamp(0.08, 1.0))
    };
    rows(&mut t, w, threads, |y, t| {
        for x in 0..w {
            let c = at(x / 16, y / 16);
            let i = x as usize;
            if plain[((y / 16) * m.w + x / 16) as usize] {
                t[i] = c;
                continue;
            }
            let amp = if outdoor { 15.0 } else { 9.0 };
            let wx = (noise(x as f32 / 23.0, y as f32 / 23.0, 101) - 0.5) * amp
                + (noise(x as f32 / 7.0, y as f32 / 7.0, 103) - 0.5) * 4.5;
            let wy = (noise(x as f32 / 23.0, y as f32 / 23.0, 102) - 0.5) * amp
                + (noise(x as f32 / 7.0, y as f32 / 7.0, 104) - 0.5) * 4.5;
            // keep things true right beside carpentry
            let near_hard = (-1..=1).any(|a| (-1..=1).any(|b| hard(at(x / 16 + a, y / 16 + b))));
            // and roads near the houses keep a trim edge, so it's plain where you can build; banks still meander
            let trim = matches!(m.id, sim::map::MapId::Farm | sim::map::MapId::Town)
                && !(-2..=2).any(|a| (-2..=2).any(|b| at(x / 16 + a, y / 16 + b) == G::Water));
            // dressed stone: the harbour wall runs dead straight
            let quay = (-1..=1).any(|a| (-1..=1).any(|b| at(x / 16 + a, y / 16 + b) == G::Cobble))
                && (-1..=1).any(|a| at(x / 16 + a, y / 16) == G::Water);
            let k = if quay {
                0.0
            } else if m.style == "drain" {
                0.12
            } else if near_hard {
                0.25
            } else if trim {
                0.3
            } else {
                calm(x, y)
            };
            let (fx, fy) = ((x as f32 + 0.5 + wx * k) / 16.0, (y as f32 + 0.5 + wy * k) / 16.0);
            let (tx, ty) = (fx.floor() as i32, fy.floor() as i32);
            let mut votes: [(G, f32); 9] = [(G::Void, 0.0); 9];
            let mut cnt = 0;
            for b in -1..=1 {
                for a in -1..=1 {
                    let g = at(tx + a, ty + b);
                    if hard(g) {
                        continue;
                    }
                    let (dx, dy) = (fx - (tx + a) as f32 - 0.5, fy - (ty + b) as f32 - 0.5);
                    let q = (1.0 - (dx * dx + dy * dy) / 2.1).max(0.0);
                    let q = q * q;
                    if let Some(v) = votes[..cnt].iter_mut().find(|v| v.0 == g) {
                        v.1 += q
                    } else {
                        votes[cnt] = (g, q);
                        cnt += 1
                    }
                }
            }
            t[i] = votes[..cnt]
                .iter()
                .max_by(|a, b| (a.1 + rank(a.0) as f32 * 0.01).total_cmp(&(b.1 + rank(b.0) as f32 * 0.01)))
                .map(|v| v.0)
                .unwrap_or(c);
        }
    });
    // cobbles are laid whole: a stone belongs to the road or it doesn't
    let stone = |x: i32, y: i32| -> (i32, i32, i32, i32) {
        let row = y.div_euclid(7);
        let off = (hash(row, 3, 5) % 9) as i32;
        let q = x + off;
        let id = q.div_euclid(9);
        (id, row, q.rem_euclid(9), y.rem_euclid(7))
    };
    if t.contains(&G::Cobble) {
        let old = t.clone();
        rows(&mut t, w, threads, |y, t| {
            for x in 0..w {
                let i = x as usize;
                let c = old[(y * w + x) as usize];
                if hard(c) || is_wet(c) {
                    continue;
                }
                let (_, _, sx, sy) = stone(x, y);
                let (mx, my) = ((x - sx + 4).clamp(0, w - 1), (y - sy + 3).clamp(0, h - 1));
                let mid = old[(my * w + mx) as usize];
                if mid == G::Cobble {
                    t[i] = G::Cobble
                } else if c == G::Cobble {
                    t[i] = G::Dirt
                }
            }
        });
    }
    let tg = |x: i32, y: i32| t[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
    let p = pal(season);
    let mut im = Img::new(w, h);
    let grass = |x: i32, y: i32, base: u32, blade: u32| -> u32 {
        // three overlapping scales of light and dark, dithered into one another
        let a = noise(x as f32 / 62.0, y as f32 / 46.0, 5);
        let b = noise(x as f32 / 21.0, y as f32 / 15.0, 6);
        let c3 = noise(x as f32 / 6.0, y as f32 / 4.0, 7);
        let l = (a - 0.5) * 2.4 + (b - 0.5) * 1.5 + (c3 - 0.5) * 0.5;
        // never so dark that it could be taken for the shadow of something
        let l = if l < 0.0 { l * 0.5 } else { l };
        let mut c = dt(rgb(base), l.clamp(-0.6, 1.1), x, y);
        if l < -0.25 {
            c = mix(c, rgb(blade), 0.12)
        }
        // blades: three stroke shapes on a jittered grid, denser in the lush parts
        let (gx, gy) = (x.div_euclid(8), y.div_euclid(7));
        let k = hash(gx, gy, 21);
        let (ox, oy) = (x - gx * 8 - (k % 4) as i32, y - gy * 7 - (k / 5 % 3) as i32);
        if (k % 100) as f32 > 38.0 + l * 34.0 {
            let dk = mix(c, rgb(blade), 0.75);
            let lt = tone(c, 0.9);
            match k / 128 % 3 {
                0 => match (ox, oy) {
                    (0, 0) | (3, 0) | (1, 1) | (3, 1) | (2, 2) | (1, 2) => return dk,
                    (1, 0) | (2, 1) => return lt,
                    _ => {}
                },
                1 => match (ox, oy) {
                    (1, 0) | (1, 1) | (0, 2) | (1, 2) => return dk,
                    (2, 1) => return lt,
                    _ => {}
                },
                _ => match (ox, oy) {
                    (0, 1) | (1, 2) | (2, 2) | (3, 1) | (4, 0) => return dk,
                    (0, 0) | (3, 0) => return lt,
                    _ => {}
                },
            }
        }
        c
    };
    // how far to the nearest pixel of open ground below, for faces of rock
    let mut drop = vec![999i32; n];
    let mut rise = vec![999i32; n];
    if m.g.iter().any(|g| matches!(g, G::Cliff | G::CaveWall)) {
        let wallish = |g: G| matches!(g, G::Cliff | G::CaveWall);
        for x in 0..w {
            for y in (0..h - 1).rev() {
                let i = (y * w + x) as usize;
                if wallish(t[i]) {
                    drop[i] = if wallish(t[i + w as usize]) { (drop[i + w as usize] + 1).min(999) } else { 0 }
                }
            }
            for y in 1..h {
                let i = (y * w + x) as usize;
                if wallish(t[i]) {
                    rise[i] = if wallish(t[i - w as usize]) { (rise[i - w as usize] + 1).min(999) } else { 0 }
                }
            }
        }
    }
    // centre of a plaza gets a laid pattern
    let hub = m.props.iter().find(|q| q.kind == "fountain").map(|q| ((q.x * 16 + q.w * 8) as f32, ((q.y + q.h) * 16 - 2) as f32));
    rows(&mut im.px, w, threads, |y, px_row| {
        for x in 0..w {
            let g = tg(x, y);
            let (tx, ty) = (x / 16, y / 16);
            let (px, py) = (x % 16, y % 16);
            let i = (y * w + x) as usize;
            let c = match g {
                _ if m.style == "greenhouse" && at(tx, ty) == G::Dirt => bed(m, x, y),
                _ if m.style == "greenhouse" && at(tx, ty) == G::Floor => floor(m, x, y),
                G::Grass => grass(x, y, p.grass, p.blade),
                G::Meadow => grass(x, y, p.meadow, p.blade),
                G::Dirt if m.style == "drain" => {
                    // the bottom of a channel: a drop of brick from the walk above, then silt with a wet line down it
                    let up = (1..=9).find(|k| !matches!(tg(x, y - k), G::Dirt | G::Water));
                    let side = (1..=4).find(|k| tg(x - k, y) == G::CaveFloor || tg(x + k, y) == G::CaveFloor);
                    let c = if let Some(d) = up.filter(|d| *d < 9) {
                        let q = x + d / 4 * 5;
                        let l = if d % 4 == 0 || q % 9 == 0 { -1.5 } else { hf(q / 9, y / 16, 36) - 0.4 };
                        px_row[x as usize] = tone(rgb(0x845e4c), l - if d == 1 { 1.2 } else { 0.5 });
                        continue;
                    } else {
                        rgb(0x605c50)
                    };
                    let n = noise(x as f32 / 21.0, y as f32 / 13.0, 37);
                    let wet = noise(x as f32 / 26.0, y as f32 / 17.0, 38);
                    let mut l = (n - 0.5) * 1.8 - side.map_or(0.0, |k| 1.3 - k as f32 * 0.3) - up.map_or(0.0, |_| 0.7);
                    if (wet - 0.5).abs() < 0.045 {
                        px_row[x as usize] = dt(rgb(0x5c7c80), l + 0.5, x, y);
                        continue;
                    }
                    if hash(x / 3, y / 2, 39) % 43 == 0 {
                        l += 1.0
                    }
                    dt(c, l, x, y)
                }
                G::Dirt => {
                    let b = rgb(p.dirt);
                    let l = (noise(x as f32 / 26.0, y as f32 / 15.0, 9) - 0.5) * 2.0
                        + (noise(x as f32 / 7.0, y as f32 / 4.0, 10) - 0.5) * 1.3;
                    let mut c = dt(b, l, x, y);
                    // pebbles and little hollows
                    let (gx, gy) = (x.div_euclid(11), y.div_euclid(9));
                    let k = hash(gx, gy, 13);
                    let (ox, oy) = (x - gx * 11 - (k % 6) as i32, y - gy * 9 - (k / 7 % 5) as i32);
                    if k % 5 == 0 {
                        match (ox, oy) {
                            (1, 0) | (2, 0) | (0, 1) | (1, 1) => c = tone(rgb(0xc8b8a8), 0.9),
                            (2, 1) | (3, 1) => c = tone(rgb(0xb0a090), 0.0),
                            (1, 2) | (2, 2) | (3, 2) => c = tone(b, -1.5),
                            _ => {}
                        }
                    } else if k % 5 == 1 && oy == 0 && (0..4).contains(&ox) {
                        c = tone(b, -1.0)
                    } else if k % 5 == 1 && oy == 1 && (0..3).contains(&ox) {
                        c = tone(b, 0.9)
                    }
                    c
                }
                G::Sand if m.style == "low" => {
                    // what thirty years of water leaves behind, still draining
                    let b = rgb([0x746a58, 0x7c6e58, 0x6c6252, 0x7c7468][season.min(3)]);
                    let n = noise(x as f32 / 24.0, y as f32 / 15.0, 131);
                    let mut l = (n - 0.5) * 2.2 + (noise(x as f32 / 6.0, y as f32 / 4.0, 132) - 0.5) * 0.9;
                    let pool = noise(x as f32 / 19.0, y as f32 / 12.0, 133);
                    if pool > 0.74 {
                        // a puddle, with the sky in it
                        let c = if season == 3 { 0xb8ccd8 } else { 0x58747c };
                        px_row[x as usize] = dt(rgb(c), (pool - 0.8) * 5.0 + if pool < 0.755 { 1.0 } else { 0.0 }, x, y);
                        continue;
                    }
                    if pool > 0.72 {
                        l -= 1.0
                    }
                    // little runnels, all going the same way
                    let r = (y as f32 + noise(x as f32 / 15.0, y as f32 / 9.0, 134) * 14.0 + x as f32 * 0.4) / 7.0;
                    if r.fract() < 0.14 && noise(x as f32 / 30.0, y as f32 / 24.0, 135) > 0.5 {
                        l -= 0.8
                    }
                    let c = if noise(x as f32 / 12.0, y as f32 / 8.0, 136) > 0.7 { mix(b, rgb(0x667048), 0.4) } else { b };
                    if hash(x / 2, y / 2, 137) % 97 == 0 {
                        tone(c, 1.5)
                    } else {
                        dt(c, l, x, y)
                    }
                }
                G::Sand => {
                    let b = rgb(p.sand);
                    let wave =
                        (y as f32 + (x as f32 / 13.0).sin() * 3.0 + noise(x as f32 / 26.0, y as f32 / 26.0, 3) * 26.0) / 8.0;
                    let r = wave.fract();
                    let strength = noise(x as f32 / 40.0, y as f32 / 30.0, 4);
                    let l = (noise(x as f32 / 50.0, y as f32 / 30.0, 8) - 0.5) * 1.2
                        + if strength > 0.45 {
                            if r < 0.16 {
                                -0.7
                            } else if r < 0.32 {
                                0.6
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        };
                    if hash(x, y, 15) % 71 == 0 {
                        tone(b, -1.1)
                    } else {
                        dt(b, l, x, y)
                    }
                }
                G::Cobble => {
                    // big pale coping stones along the water
                    if let Some(d) = (1..=7).find(|d| is_wet(tg(x + d, y))) {
                        let r = ramp(if season == 3 { 0xc4c8d0 } else { 0xb8ac98 });
                        let k = y.rem_euclid(12);
                        px_row[x as usize] = if d == 7 || k == 11 {
                            r[0]
                        } else if d == 1 {
                            r[1]
                        } else if k == 0 || d == 6 {
                            r[4]
                        } else {
                            tone(r[3], (hf(y.div_euclid(12), 3, 61) - 0.5) * 0.8)
                        };
                        continue;
                    }
                    let (id, row, sx, sy) = stone(x, y);
                    let v = hf(id, row, 17);
                    let warm = noise(x as f32 / 70.0, y as f32 / 60.0, 18);
                    let mut b = mix(
                        rgb(if season == 3 { 0xb4b8cc } else { 0xb4a898 }),
                        rgb([0x98a0b4u32, 0xc8ac90, 0xa89c94, 0xb8a0a0][(v * 3.99) as usize]),
                        0.45,
                    );
                    if warm > 0.6 {
                        b = mix(b, rgb(0xc89c80), 0.2)
                    }
                    // two rings of paler paving around the tower
                    if let Some((hx, hy)) = hub {
                        let (mx, my) = ((x - sx + 4) as f32 - hx, ((y - sy + 3) as f32 - hy) * 1.25);
                        let d = (mx * mx + my * my).sqrt();
                        if (66.0..75.0).contains(&d) || (108.0..117.0).contains(&d) {
                            b = mix(b, rgb(0xe8d8b8), 0.75)
                        } else if d < 66.0 {
                            b = mix(b, rgb(0x9c94b0), 0.3)
                        }
                    }
                    let corner = (sx <= 1 || sx == 8) && (sy <= 1 || sy == 6);
                    let mossy = noise(x as f32 / 18.0, y as f32 / 18.0, 20) > 0.68;
                    if sx == 0 || sy == 0 || corner && v > 0.2 {
                        if mossy && season != 3 {
                            mix(tone(rgb(p.blade), -1.4), tone(b, -2.0), 0.35)
                        } else {
                            tone(b, -2.1)
                        }
                    } else if sy == 1 || sx == 1 {
                        tone(b, 1.0 + v * 0.4)
                    } else if sy == 6 || sx == 8 {
                        tone(b, -0.9)
                    } else {
                        dt(b, (v - 0.5) * 1.2 + (noise(x as f32 / 3.0, y as f32 / 3.0, 22) - 0.5) * 1.2, x, y)
                    }
                }
                G::Rock => {
                    let b = rgb(if season == 3 { 0xc4c8d8 } else { 0xb0a498 });
                    // flat slabs with cracks between
                    let q = noise(x as f32 / 17.0, y as f32 / 10.0, 19);
                    let e = noise(x as f32 / 17.0 + 0.08, y as f32 / 10.0 + 0.12, 19) - q;
                    let slab = (q * 5.0).fract();
                    let mut l = (noise(x as f32 / 40.0, y as f32 / 30.0, 24) - 0.5) * 1.4
                        + (noise(x as f32 / 5.0, y as f32 / 4.0, 25) - 0.5) * 0.7;
                    if slab < 0.07 {
                        l -= 1.6
                    } else if slab < 0.2 && e > 0.0 {
                        l += 0.8
                    }
                    dt(b, l, x, y)
                }
                G::Plank => {
                    let indoor = !outdoor;
                    let b = rgb(if m.id == sim::MapId::Mine {
                        0x7c5c40
                    } else if indoor {
                        0x9a6844
                    } else {
                        0xb48450
                    });
                    let over = |a: i32, b: i32| matches!(at(tx + a, ty + b), G::Water | G::Lava | G::Chasm);
                    let bridge = m.id == sim::MapId::Mine;
                    let run_v = m.id == sim::MapId::Beach && ty < 34 && tx > 20 || bridge && (over(-1, 0) || over(1, 0));
                    let (a, q) = if run_v || indoor { (y, x) } else { (x, y) };
                    let k = a.rem_euclid(6);
                    let v = hf(a.div_euclid(6), (q / 40) * 3, 7) - 0.5;
                    // a beam along each side of a bridge, with a stump in it every other plank
                    let edge = (0..=2).find(|k| {
                        let off =
                            |d: i32| matches!(if run_v { tg(x + d, y) } else { tg(x, y + d) }, G::Water | G::Lava | G::Chasm);
                        bridge && (off(k + 1) || off(-k - 1))
                    });
                    if let Some(e) = edge {
                        let post = a.rem_euclid(18) < 4;
                        tone(b, [-2.6, if post { 1.8 } else { 0.5 }, if post { 0.9 } else { -1.5 }][e as usize])
                    } else if k == 0 {
                        tone(b, -2.0)
                    } else if k == 1 {
                        tone(b, 0.9)
                    } else if hash(a, q / 9, 8) % 9 == 0 {
                        tone(b, -0.7 + v)
                    } else {
                        tone(b, v)
                    }
                }
                G::Water | G::Lava => 0,
                G::Floor | G::Rug => floor(m, x, y),
                G::Wall => wall(m, tx, ty, px, py, x, y),
                G::Void => rgb(if outdoor { 0x101018 } else { 0x140f1c }),
                G::Cliff => cliff(x, y, season, drop[i], rise[i]),
                G::CaveFloor => {
                    let b = rgb(cave(m).0);
                    let q = noise(x as f32 / 15.0, y as f32 / 11.0, 29 + m.biome);
                    let e = noise(x as f32 / 15.0 + 0.1, y as f32 / 11.0 + 0.13, 29 + m.biome) - q;
                    let mut l = (noise(x as f32 / 48.0, y as f32 / 36.0, 30) - 0.5) * 1.8
                        + (noise(x as f32 / 5.0, y as f32 / 4.0, 32) - 0.5) * 0.8;
                    let slab = (q * 4.0).fract();
                    if slab < 0.06 {
                        l -= 1.1
                    } else if slab < 0.16 && e > 0.0 {
                        l += 0.7
                    }
                    if m.style == "drain" {
                        // bricks laid flat, worn hollow, with a kerb along the edge of anything you could fall into
                        let (row, k) = (y / 8, y % 8);
                        let q = x + row % 2 * 8;
                        let v = hf(q / 16, row, 34) - 0.5;
                        let mut l = v * 0.9 + (noise(x as f32 / 44.0, y as f32 / 30.0, 35) - 0.5) * 1.6;
                        if k == 0 || q % 16 == 0 {
                            l -= 1.1
                        } else if k == 1 {
                            l += 0.4
                        }
                        let off = |a: i32, b: i32| matches!(tg(x + a, y + b), G::Dirt | G::Water);
                        let kerb = (1..=5).find(|k| off(*k, 0) || off(-k, 0) || off(0, *k) || off(0, -k));
                        if let Some(k) = kerb {
                            let joint = if off(0, 5) || off(0, -5) { x % 16 == 0 } else { y % 16 == 0 };
                            l = if k == 5 || joint { -1.2 } else { 1.0 - k as f32 * 0.2 + v * 0.4 };
                        }
                        let damp = noise(x as f32 / 17.0, y as f32 / 12.0, 40);
                        let c = if damp > 0.68 { mix(b, rgb(0x66744e), 0.4) } else { b };
                        px_row[x as usize] = dt(c, l, x, y);
                        continue;
                    }
                    if m.style == "temple" {
                        // pale slabs laid by hand, and a darker walk up the middle with a bronze line on either side
                        let mid = (x - 15 * 16 - 8).abs();
                        let walk = mid < 26 && y > 8 * 16;
                        let (kx, ky) = if walk { (x % 16, y % 16) } else { ((x + (y / 24 % 2) * 16) % 32, y % 24) };
                        let c = rgb(if walk { 0x6c7468 } else { 0x8c8474 });
                        let slab =
                            hf(if walk { x / 16 } else { (x + (y / 24 % 2) * 16) / 32 }, y / if walk { 16 } else { 24 }, 34);
                        let mut l = (slab - 0.5) * 1.1 + (noise(x as f32 / 40.0, y as f32 / 30.0, 35) - 0.5) * 1.6;
                        if kx == 0 || ky == 0 {
                            l -= 1.5
                        } else if kx == 1 || ky == 1 {
                            l += 0.5
                        }
                        if (26..28).contains(&mid) && y > 8 * 16 {
                            px_row[x as usize] = dt(rgb(0xa08448), l * 0.5, x, y);
                            continue;
                        }
                        px_row[x as usize] = dt(c, l, x, y);
                        continue;
                    }
                    if m.biome == 4 {
                        let (kx, ky) = ((x + (y / 16 % 2) * 8) % 16, y % 16);
                        if noise(x as f32 / 30.0, y as f32 / 30.0, 33) > 0.38 {
                            if kx == 0 || ky == 0 {
                                l -= 1.3
                            } else if kx == 1 || ky == 1 {
                                l += 0.5
                            }
                        }
                    }
                    let k = hash(x / 5, y / 4, 31);
                    if k % 19 == 0 {
                        match (x % 5, y % 4) {
                            (1, 0) | (2, 0) | (0, 1) | (1, 1) => l += 1.3,
                            (2, 1) | (3, 1) => l += 0.3,
                            (1, 2) | (2, 2) | (3, 2) => l -= 1.3,
                            _ => {}
                        }
                    }
                    dt(b, l, x, y)
                }
                G::Chasm => {
                    // the far side shows its face, in ledges, and then it is too dark to see
                    let (_, face, deep) = cave(m);
                    let lip = (1..=34).find(|k| tg(x, y - k) != G::Chasm).unwrap_or(99);
                    let lip = lip + ((noise(x as f32 / 9.0, 3.0, 51) - 0.5) * 9.0) as i32;
                    let side = (1..=5).find(|k| tg(x - k, y) != G::Chasm || tg(x + k, y) != G::Chasm);
                    let ledge = lip + ((noise(x as f32 / 6.0, y as f32 / 15.0, 52) - 0.5) * 7.0) as i32;
                    let dark = mix(rgb(deep), rgb(0x08060c), 0.72);
                    let mut c = if lip < 34 {
                        let crack = hash(x / 3 + ledge / 9 * 5, ledge / 9, 53) % 5 == 0 && ledge % 9 > 2;
                        let l = 0.5 - lip as f32 * 0.085
                            + match ledge.rem_euclid(9) {
                                0 => 1.1,
                                1 => 0.4,
                                8 => -1.0,
                                _ => 0.0,
                            }
                            - if crack { 0.7 } else { 0.0 };
                        mix(dt(rgb(face), l, x, y), dark, (lip as f32 / 30.0 + bayer(x, y) * 0.16 - 0.08).clamp(0.0, 1.0))
                    } else {
                        // a breath of whatever is down there
                        let n = noise(x as f32 / 34.0, y as f32 / 18.0, 54);
                        let glow = [0x3a3044u32, 0x20384a, 0x26382c, 0x58241c, 0x343040][m.biome.min(4) as usize];
                        mix(dark, rgb(glow), ((n - 0.45) * 1.6 + bayer(x, y) * 0.14).clamp(0.0, 0.5))
                    };
                    if let Some(k) = side {
                        c = mix(c, rgb(face), 0.34 - k as f32 * 0.06)
                    }
                    if lip <= 1 {
                        c = tone(rgb(face), -2.0)
                    }
                    c
                }
                G::CaveWall => cave_wall(m, x, y, drop[i], rise[i], &|a, b| matches!(tg(a, b), G::CaveWall)),
            };
            px_row[x as usize] = c;
        }
    });
    // 2. lips, banks and shadows where materials meet
    let src = im.clone();
    let gr = |g: G| matches!(g, G::Grass | G::Meadow);
    rows(&mut im.px, w, threads, |y, px| {
        for x in 0..w {
            let g = tg(x, y);
            let i = x as usize;
            let under = src.px[(y * w + x) as usize];
            if hard(g) && g != G::Plank || matches!(g, G::Cliff | G::CaveWall | G::Chasm) {
                continue;
            }
            if is_wet(g) {
                let mut d = 99;
                for k in 1..=9 {
                    if y - k >= 0 && !is_wet(tg(x, y - k)) {
                        d = k;
                        break;
                    }
                }
                let above = if d < 99 { tg(x, y - d) } else { G::Water };
                let bank = match above {
                    G::Sand => 0,
                    G::Plank => 5,
                    _ => 6,
                } + (noise(x as f32 / 4.0, y as f32 / 30.0, 41) * 2.0) as i32;
                if d <= bank && above != G::Sand && d < 99 {
                    let b = rgb(match above {
                        G::Plank => 0x6a4830,
                        G::Rock | G::Cobble => 0x8a8290,
                        G::CaveFloor | G::CaveWall => cave(m).1,
                        _ => {
                            if season == 3 {
                                0x8a7a88
                            } else {
                                0x9a6c48
                            }
                        }
                    });
                    let v = hf(x / 4, y / 3, 43);
                    px[i] = tone(
                        b,
                        if d == bank {
                            -2.2
                        } else if d == 1 {
                            -1.6
                        } else {
                            0.4 - d as f32 * 0.25 + (v - 0.5) * 1.2
                        },
                    );
                    // grass hangs over the edge
                    if gr(above) && d <= (hash(x, 0, 44) % 4) as i32 {
                        px[i] = tone(rgb(p.blade), if d == 1 { 0.3 } else { -0.4 })
                    }
                    continue;
                }
                let mut near = 99.0f32;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    for k in 1..=14 {
                        if !is_wet(tg(x + dx * k, y + dy * k)) {
                            near = near.min(k as f32 * if dx != 0 && dy != 0 { 1.41 } else { 1.0 });
                            break;
                        }
                    }
                }
                // where you can stand, the bottom shows through; the edge of it wanders like everything else
                let shelf = !m.deep.is_empty() && {
                    let wob = |s: u32| {
                        (noise(x as f32 / 19.0, y as f32 / 19.0, s) - 0.5) * 18.0
                            + (noise(x as f32 / 5.0, y as f32 / 5.0, s + 2) - 0.5) * 6.0
                            + bayer(x, y) * 3.0
                    };
                    let (a, b) = (wob(111), wob(112));
                    let (sx, sy) = ((x + a as i32) / 16, (y + b as i32) / 16);
                    !m.is_deep(sx, sy)
                };
                let near = near.min((d - bank).max(1) as f32) + (noise(x as f32 / 6.0, y as f32 / 6.0, 47) - 0.5) * 2.5;
                let th = bayer(x, y) * 3.0;
                px[i] = if g == G::Lava {
                    if near < 2.0 {
                        rgb(0xffe070)
                    } else if near < 5.0 {
                        0x70ffc040
                    } else {
                        0
                    }
                } else if near < 1.2 {
                    0xd8ffffff
                } else if near < 2.6 {
                    0x58e8fcff
                } else if near + th < 9.0 {
                    0x3cc8f4f4
                } else if shelf {
                    0x22c8ecdc
                } else if near - th > 10.5 {
                    0x30102868
                } else {
                    0
                };
                continue;
            }
            // a worn lip where the ground stops, and it is darker just before it
            if matches!(g, G::CaveFloor) && m.id == sim::MapId::Mine {
                let e = (1..=3).find(|k| [(*k, 0), (-k, 0), (0, *k), (0, -k)].iter().any(|(a, b)| tg(x + a, y + b) == G::Chasm));
                if let Some(k) = e {
                    px[i] = tone(under, [1.5, 0.5, -0.5][k as usize - 1])
                }
            }
            if gr(g) {
                // the last few pixels before an edge darken, and end in uneven blades
                let mut e = 9;
                for k in 1..=3 {
                    for (a, b) in [(k, 0), (-k, 0), (0, k), (0, -k)] {
                        let q = tg(x + a, y + b);
                        if !gr(q) && !hard(q) {
                            e = e.min(k)
                        }
                    }
                }
                if e == 1 {
                    px[i] = tone(rgb(p.blade), if gr(tg(x, y + 1)) { 0.2 } else { -1.2 })
                } else if e == 2 && hash(x, y, 45) % 3 != 0 {
                    px[i] = mix(under, rgb(p.blade), 0.7)
                } else if e == 3 && bayer(x, y) > 0.5 {
                    px[i] = mix(under, rgb(p.blade), 0.4)
                }
            } else if !hard(g) || g == G::Plank {
                // fringe of blades leaning onto the path, longer from above
                let long = (hash(x, y / 64, 46) % 5) as i32;
                let mut done = false;
                if g != G::Plank {
                    for k in 1..=long {
                        if gr(tg(x, y - k)) {
                            px[i] = tone(rgb(p.blade), if k == long { -1.3 } else { 0.1 });
                            done = true;
                            break;
                        }
                    }
                    if !done {
                        let s = (hash(x / 2, y, 48) % 4) as i32;
                        for k in 1..=s.min(2) {
                            if gr(tg(x - k, y)) || gr(tg(x + k, y)) || gr(tg(x, y + k)) {
                                px[i] = tone(rgb(p.blade), -0.3);
                                done = true;
                                break;
                            }
                        }
                    }
                }
                if !done {
                    for k in 1..=7 {
                        if gr(tg(x, y - k)) || k < 5 && (gr(tg(x - k, y)) || gr(tg(x + k, y))) {
                            let q = 1.5 - k as f32 * 0.22 + bayer(x, y) * 0.6 - 0.3;
                            if q > 0.0 {
                                px[i] = mix(tone(under, -q), rgb(p.blade), 0.12)
                            }
                            break;
                        }
                    }
                }
                if g == G::Sand {
                    let mut wet = 99;
                    for k in 1..=9 {
                        for (a, b) in [(k, 0), (-k, 0), (0, k), (0, -k)] {
                            if is_wet(tg(x + a, y + b)) {
                                wet = wet.min(k)
                            }
                        }
                    }
                    if wet < 99 {
                        let q = wet as f32 + bayer(x, y) * 3.0;
                        px[i] = if q < 6.0 {
                            mix(tone(under, -1.3), rgb(0xb8a890), 0.2)
                        } else if q < 9.5 {
                            tone(under, -0.6)
                        } else {
                            under
                        }
                    }
                }
                let is_wet = |g: G| is_wet(g) || g == G::Chasm;
                let (le, ri, dn) = (tg(x - 1, y), tg(x + 1, y), tg(x, y + 1));
                if g == G::Plank && (is_wet(dn) || is_wet(tg(x, y + 2)) || is_wet(tg(x, y + 3))) {
                    px[i] = tone(rgb(0x7a5434), if is_wet(dn) { -2.0 } else { 0.0 })
                } else if g == G::Plank && (is_wet(le) || is_wet(ri)) {
                    px[i] = tone(under, -1.5)
                }
            }
            for k in 1..=9 {
                let q = tg(x, y - k);
                if matches!(q, G::Cliff | G::CaveWall) || q == G::Wall && k <= 5 {
                    let v = 2.2 - k as f32 * 0.24 + bayer(x, y) * 0.5 - 0.25;
                    if v > 0.0 {
                        px[i] = tone(px[i], -v)
                    }
                    break;
                }
            }
        }
    });
    if outdoor && season == 3 {
        // snow drifts over the paving and the tracks, and is trodden thin where people walk
        rows(&mut im.px, w, threads, |y, px| {
            for x in 0..w {
                let g = tg(x, y);
                let bare = match g {
                    G::Cobble => 0.47,
                    G::Dirt => 0.56,
                    G::Sand if m.style == "low" => 0.5,
                    G::Plank => 0.6,
                    _ => continue,
                };
                let n = noise(x as f32 / 38.0, y as f32 / 26.0, 221) * 0.7 + noise(x as f32 / 9.0, y as f32 / 7.0, 222) * 0.3;
                let p = px[x as usize];
                let c = if (n - bare) * 7.0 > bayer(x, y) {
                    mix(rgb(if n > bare + 0.16 { 0xf0f6fc } else { 0xe0eaf6 }), p, 0.12)
                } else {
                    mix(p, rgb(0xd8e4f4), 0.14)
                };
                px[x as usize] = c
            }
        });
    }
    if outdoor {
        scatter(m, season, &mut im, &|x, y| tg(x, y))
    }
    im
}

/// A spring bulb in flower, its foot at `x`, `y`: tulip, daffodil, crocus or bluebell.
fn bulb(im: &mut Img, x: i32, y: i32, kind: usize, leaf: u32) {
    let c = rgb([[0xe85a50u32, 0xf4a0b0, 0xf4c848][(x + y).rem_euclid(3) as usize], 0xf8dc58, 0xa888d8, 0x6c88d0][kind]);
    let (hi, lo) = (tone(c, 0.9), tone(c, -1.0));
    let h = [6, 6, 3, 6][kind];
    im.line(x, y, x, y - h, tone(leaf, -0.4));
    im.line(x - 1, y, x - 2, y - h / 2, tone(leaf, 0.8));
    im.line(x + 1, y, x + 2, y - h / 2 + 1, leaf);
    let t = y - h;
    match kind {
        0 => {
            im.rect(x - 1, t - 2, 3, 3, c);
            im.set(x, t - 2, lo);
            im.set(x - 1, t - 1, hi);
            im.set(x + 1, t, lo)
        }
        1 => {
            im.rect(x - 1, t - 1, 3, 1, hi);
            im.rect(x, t - 2, 1, 3, hi);
            im.set(x, t - 1, rgb(0xe88c30))
        }
        2 => {
            im.rect(x - 1, t - 1, 3, 2, c);
            im.set(x - 1, t - 2, hi);
            im.set(x + 1, t - 2, lo);
            im.set(x, t - 1, rgb(0xf8c850))
        }
        _ => {
            for (a, b, p) in [(0, -1, c), (1, 0, hi), (2, 1, lo), (-1, 1, c), (1, 2, c)] {
                im.set(x + a, t + b, p)
            }
        }
    }
}

/// Small sprites pressed into the ground: flowers in drifts, clover, leaves, mushrooms, pebbles, reeds.
fn scatter(m: &Map, season: usize, im: &mut Img, tg: &dyn Fn(i32, i32) -> G) {
    let p = pal(season);
    let bl = rgb(p.blade);
    let trees: Vec<(i32, i32)> =
        m.props.iter().filter(|q| q.kind.ends_with("tree")).map(|q| (q.x * 16 + q.w * 8, (q.y + q.h) * 16)).collect();
    let mut pts: Vec<(i32, i32, u32)> = vec![];
    for gy in 0..m.h * 16 / 11 {
        for gx in 0..m.w * 16 / 11 {
            let k = hash(gx, gy, 201);
            pts.push((gx * 11 + (k % 11) as i32, gy * 11 + (k / 11 % 11) as i32, k / 121))
        }
    }
    for (x, y, k) in pts {
        let g = tg(x, y);
        let all = |g: &dyn Fn(G) -> bool| [(-4, -3), (4, 3), (-4, 3), (4, -3)].iter().all(|(a, b)| g(tg(x + a, y + b)));
        let green = |q: G| matches!(q, G::Grass | G::Meadow);
        if green(g) && all(&green) {
            let drift = noise(x as f32 / 58.0, y as f32 / 44.0, 203);
            let shady = trees.iter().any(|t| (t.0 - x).abs() < 34 && (t.1 - y).abs() < 22);
            match season {
                0 | 1 => {
                    // spring is the time for flowers: the drifts reach further, and bulbs come up among them
                    let spring = season == 0;
                    if spring && k % 23 < 2 + 3 * (drift > 0.5) as u32 {
                        let sp = (noise(x as f32 / 70.0, y as f32 / 70.0, 209) * 9.0) as usize;
                        for i in 0..2 + (k % 3) as i32 {
                            let (a, b) = (i * 4 - 4 + (hash(i, k as i32, 11) % 2) as i32, (hash(i, k as i32, 12) % 5) as i32 - 2);
                            bulb(im, x + a, y + b, sp % 4, bl)
                        }
                    } else if drift > if spring { 0.47 } else { 0.58 } && k % 10 < 7 {
                        // one species to a drift
                        let sp = (noise(x as f32 / 90.0, y as f32 / 90.0, 205) * 7.0) as usize % 6;
                        let (c, heart) = [
                            (0xffffffu32, 0xffd040u32),
                            (0xf8a8c8, 0xffe890),
                            (0xffe060, 0xe89030),
                            (0xb898f0, 0xfff0a0),
                            (0xf07868, 0x702838),
                            (0x88b8f8, 0xffffff),
                        ][sp];
                        let r = ramp(c);
                        for i in 0..2 + (k % 3) as i32 {
                            let (a, b) = ((hash(i, k as i32, 1) % 9) as i32 - 4, (hash(i, k as i32, 2) % 7) as i32 - 3);
                            let (x, y) = (x + a, y + b);
                            im.set(x, y + 2, bl);
                            im.set(x + 1, y + 3, bl);
                            im.set(x - 1, y + 2, tone(bl, 1.2));
                            im.set(x, y - 1, r[3]);
                            im.set(x - 1, y, r[2]);
                            im.set(x + 1, y, r[1]);
                            im.set(x, y + 1, r[1]);
                            im.set(x, y, rgb(heart))
                        }
                    } else if drift < 0.36 && k % 7 < 2 {
                        // clover
                        for i in 0..9 {
                            let (a, b) = ((hash(i, k as i32, 3) % 12) as i32 - 6, (hash(i, k as i32, 4) % 7) as i32 - 3);
                            let c = tone(rgb(p.grass), -0.9);
                            im.set(x + a, y + b, c);
                            im.set(x + a + 1, y + b, c);
                            im.set(x + a, y + b + 1, tone(c, -0.8));
                            im.set(x + a + 1, y + b - 1, tone(c, 1.5))
                        }
                        if k % 3 == 0 {
                            im.rect(x, y - 1, 2, 2, rgb(0xf8f0f8));
                            im.set(x, y + 1, rgb(0xd8b8d8))
                        }
                    } else if k % 13 == 0 {
                        stones(im, x, y, k, season)
                    }
                }
                2 => {
                    let dense = shady || drift > 0.6;
                    if k % 10 < if dense { 8 } else { 2 } {
                        for i in 0..3 + (k % 4) as i32 {
                            let (a, b) = ((hash(i, k as i32, 5) % 13) as i32 - 6, (hash(i, k as i32, 6) % 9) as i32 - 4);
                            let c = rgb(p.leaf[(hash(i, k as i32, 7) % 3) as usize]);
                            im.set(x + a, y + b, c);
                            im.set(x + a + 1, y + b, tone(c, 1.0));
                            im.set(x + a, y + b + 1, tone(c, -1.2));
                            if i % 2 == 0 {
                                im.set(x + a - 1, y + b, tone(c, -0.6))
                            }
                        }
                    } else if k % 17 == 0 {
                        stones(im, x, y, k, season)
                    }
                }
                _ => {
                    if k % 9 == 0 {
                        im.ell(x as f32, y as f32, 6.0, 2.4, rgb(0xffffff));
                        im.line(x - 5, y + 2, x + 5, y + 2, rgb(0xc0d2ec));
                        im.line(x - 3, y + 3, x + 3, y + 3, rgb(0xb0c4e4))
                    } else if k % 11 == 0 {
                        for i in 0..3 {
                            im.line(x + i * 2, y + 2, x + i * 2 - 1 + i, y - 1, rgb(0xa89878))
                        }
                    } else if k % 23 == 0 {
                        stones(im, x, y, k, season)
                    }
                }
            }
            if shady && season != 3 && k % 11 == 1 {
                for i in 0..2 {
                    let (x, y) = (x + i * 5, y + i * 2);
                    let c = if k % 2 == 0 { 0xd85040u32 } else { 0xc89868 };
                    im.rect(x, y, 2, 3, rgb(0xf4e8d4));
                    im.rect(x - 1, y - 2, 4, 2, rgb(c));
                    im.rect(x, y - 3, 2, 1, tone(rgb(c), 1.0));
                    im.set(x, y - 2, rgb(0xfff4e8));
                    im.set(x + 1, y + 2, rgb(0xc8b8a0))
                }
            }
        }
        if matches!(g, G::Cobble | G::Dirt | G::Plank) && all(&|q| q != G::Water) {
            // blown in from the trees: leaves in autumn, a few petals in spring
            let n = match season {
                2 if k % 10 < 3 => 2 + (k % 3) as i32,
                0 if k % 14 == 5 => 2,
                _ => 0,
            };
            for i in 0..n {
                let (a, b) = ((hash(i, k as i32, 15) % 13) as i32 - 6, (hash(i, k as i32, 16) % 9) as i32 - 4);
                let c = rgb(if season == 2 {
                    p.leaf[(hash(i, k as i32, 17) % 3) as usize]
                } else {
                    [0xf8c0d4, 0xfce4ec][i as usize % 2]
                });
                im.set(x + a, y + b, c);
                im.set(x + a + 1, y + b, tone(c, 0.9));
                if season == 2 {
                    im.set(x + a, y + b + 1, tone(c, -1.2));
                    im.set(x + a + 1, y + b + 1, tone(c, -0.5))
                }
            }
        }
        if g == G::Dirt && k % 9 == 0 && all(&|q| q == G::Dirt) {
            stones(im, x, y, k, season)
        }
        if g == G::Dirt && k % 14 == 1 && season != 3 {
            for i in 0..3 {
                im.line(x + i * 2 - 2, y + 1, x + i * 2 - 3 + i, y - 2 - (i % 2), if i == 1 { rgb(p.grass) } else { bl })
            }
        }
        if g == G::Sand && m.style != "low" && all(&|q| q == G::Sand) {
            match k % 31 {
                0 => {
                    im.ell(x as f32, y as f32, 2.4, 1.9, rgb(0xfff0e0));
                    for i in -1..=1 {
                        im.set(x + i, y - 1, rgb(0xe0a898))
                    }
                    im.line(x - 2, y + 2, x + 2, y + 2, rgb(0xc8a878))
                }
                1 => {
                    let c = rgb(0xf08858);
                    for (a, b) in [(0, -2), (0, -1), (0, 0), (-2, -1), (-1, 0), (1, 0), (2, -1), (-1, 1), (1, 1), (-2, 2), (2, 2)]
                    {
                        im.set(x + a, y + b, c)
                    }
                    im.set(x, y, tone(c, 1.5))
                }
                2 | 3 => stones(im, x, y, k, season),
                4 => {
                    for i in 0..7 {
                        im.set(x + i - 3, y + (i * 2 % 3) - 1, rgb(0x6a9870));
                        im.set(x + i - 3, y + (i * 2 % 3), rgb(0x4a7858))
                    }
                }
                _ => {}
            }
        }
    }
    // reeds and lily pads along quiet banks
    if !matches!(m.id, sim::MapId::Beach | sim::MapId::Cove) {
        for tx in 0..m.w {
            for ty in 1..m.h {
                if m.at(tx, ty) != G::Water || m.id.sea(tx, ty) {
                    continue;
                }
                let k = hash(tx, ty, 207);
                let up = m.at(tx, ty - 1);
                let side = matches!(m.at(tx - 1, ty), G::Grass) || matches!(m.at(tx + 1, ty), G::Grass);
                // nothing roots in a torrent
                if (-5..6).any(|d| matches!(m.at(tx - 3, ty + d), G::Cliff) || matches!(m.at(tx + 3, ty + d), G::Cliff)) {
                    continue;
                }
                if (matches!(up, G::Grass) || side) && k % 3 == 0 {
                    for i in 0..5 {
                        let x = tx * 16 + 2 + i * 3 + (k % 3) as i32;
                        let y = ty * 16 + 13;
                        let ht = 9 + (hash(i, k as i32, 9) % 9) as i32;
                        let lean = (hash(i, k as i32, 10) % 3) as i32 - 1;
                        let c = rgb(if season == 3 {
                            0xb8a888
                        } else if season == 2 {
                            0xb09848
                        } else {
                            0x4e9048
                        });
                        im.line(x, y, x + lean, y - ht, tone(c, -0.8));
                        im.line(x + 1, y, x + 1 + lean, y - ht + 3, c);
                        if i % 2 == 0 {
                            im.rect(x + lean, y - ht - 2, 2, 5, rgb(0x7a4a30));
                            im.set(x + lean, y - ht - 2, rgb(0xa87048))
                        }
                    }
                } else if k % 9 == 1 && season != 3 && m.id != sim::MapId::Mountain {
                    for i in 0..2 {
                        let (x, y) = ((tx * 16 + 4 + i * 7) as f32, (ty * 16 + 5 + i * 5) as f32);
                        im.ell(x, y + 0.6, 4.0, 2.6, rgb(0x2e6a48));
                        im.ell(x, y, 3.8, 2.3, rgb(0x58a850));
                        im.line(x as i32, y as i32, x as i32 + 3, y as i32 - 1, rgb(0x3c8040));
                        if i == 0 && k % 2 == 0 && season == 1 {
                            im.ell(x - 1.0, y - 1.5, 2.0, 1.6, rgb(0xf8c0d8));
                            im.set(x as i32 - 1, y as i32 - 2, rgb(0xfff0a0))
                        }
                    }
                }
            }
        }
    }
}
fn stones(im: &mut Img, x: i32, y: i32, k: u32, season: usize) {
    for i in 0..1 + (k / 32 % 3) as i32 {
        let (a, b, s) = ((i * 5) - 3, (i * 3 % 4) - 1, 1.6 + (hash(i, k as i32, 11) % 3) as f32 * 0.6);
        let r = ramp(if season == 3 { 0xb8c0d4 } else { 0xb0a8a4 });
        let (cx, cy) = ((x + a) as f32, (y + b) as f32);
        im.ell(cx + 0.6, cy + 1.2, s + 0.8, s * 0.7, tone(im.get(x + a, y + b), -1.6));
        im.ell(cx, cy, s + 0.4, s * 0.85, r[1]);
        im.ell(cx - 0.3, cy - 0.5, s, s * 0.6, r[2]);
        im.set((cx - 1.0) as i32, (cy - 1.0) as i32, r[4]);
    }
}

const FACE: i32 = 40;
/// `drop`: pixels of cliff below this one. `rise`: pixels of cliff above it.
fn cliff(x: i32, y: i32, season: usize, drop: i32, rise: i32) -> u32 {
    let base = rgb(if season == 3 { 0x9a98b0 } else { 0xa08c78 });
    let p = pal(season);
    let top = FACE + ((noise(x as f32 / 19.0, 0.0, 50) - 0.5) * 12.0) as i32;
    let on_face = drop < top;
    let from_top = if on_face { rise.min(top - 1 - drop) } else { 99 };
    if on_face {
        // tall leaning blocks, lit from the left, with ledges
        let lean = x as f32 + drop as f32 * 0.22 + (noise(x as f32 / 30.0, y as f32 / 30.0, 51) - 0.5) * 16.0;
        let col = lean / 13.0;
        let ci = col.floor();
        let cf = col - ci;
        let jut = hf(ci as i32, 3, 52);
        let ledge = ((drop as f32 + jut * 23.0) / 15.0).fract();
        let mut l = (jut - 0.5) * 1.5 - 0.5 + drop as f32 * 0.024 + (noise(x as f32 / 4.0, y as f32 / 6.0, 53) - 0.5) * 1.3;
        if cf < 0.1 {
            l -= 1.7
        } else if cf < 0.32 {
            l += 0.9
        } else if cf > 0.82 {
            l -= 0.8
        }
        if ledge < 0.09 {
            l -= 1.3
        } else if ledge < 0.2 {
            l += 0.9
        }
        if drop < 5 {
            l -= 1.0 - drop as f32 * 0.15
        }
        // turf draped over the brow, trailing down in places
        let hang = 3 + (noise(x as f32 / 5.0, 1.0, 55) * 7.0) as i32 + (hash(x, 2, 56) % 3) as i32;
        if from_top < hang {
            return if from_top >= hang - 2 {
                tone(rgb(p.blade), -0.9)
            } else {
                dt(rgb(p.grass), 0.5 - from_top as f32 * 0.14, x, y)
            };
        }
        if from_top < hang + 4 {
            l -= 1.3
        }
        if season != 3 && noise(x as f32 / 9.0, y as f32 / 15.0, 58) > 0.7 {
            return mix(dt(base, l, x, y), rgb(p.blade), 0.5);
        }
        dt(base, l, x, y)
    } else {
        // the plateau above, fading into distance
        let b = rgb(match season {
            3 => 0xd4dff0,
            2 => 0xb09850,
            _ => 0x68a058,
        });
        let far = ((drop - top) as f32 / 90.0).min(1.0);
        let q = noise(x as f32 / 15.0, y as f32 / 11.0, 57);
        let e = noise(x as f32 / 15.0 + 0.1, y as f32 / 11.0 + 0.13, 57) - q;
        let c = if q > 0.72 {
            dt(base, e * 9.0 + 0.4, x, y)
        } else if q > 0.69 {
            tone(b, -1.8)
        } else {
            dt(
                b,
                (noise(x as f32 / 34.0, y as f32 / 24.0, 59) - 0.5) * 2.0
                    + (noise(x as f32 / 4.0, y as f32 / 3.0, 60) - 0.5) * 0.8,
                x,
                y,
            )
        };
        mix(c, rgb(if season == 3 { 0xa8b8dc } else { 0x4a6a78 }), far * 0.4)
    }
}
/// A pixel of the mine's wall.
fn cave_wall(m: &Map, x: i32, y: i32, drop: i32, rise: i32, wall: &dyn Fn(i32, i32) -> bool) -> u32 {
    let (_, face, cap) = cave(m);
    let edge = 25 + ((noise(x as f32 / 9.0, 0.0, 61) - 0.5) * 9.0) as i32;
    if drop < edge {
        let b = rgb(face);
        let lit = drop as f32 * 0.045 - 0.4;
        if m.style == "drain" {
            let (row, k) = (drop / 5, drop % 5);
            let q = x + row % 2 * 5;
            // what the water has done to it, highest at the bottom
            let tide = (drop as f32 + noise(x as f32 / 11.0, 0.0, 62) * 9.0 - 9.0) / 9.0;
            let c = if tide < 0.0 { mix(b, rgb(0x56664c), 0.45) } else { b };
            let mut l = lit + (hf(q / 10, row, 63) - 0.5) * 1.3;
            if k == 0 || q % 10 == 0 {
                l -= 1.2
            }
            if drop > edge - 5 {
                // a course of them on end along the top
                l = if x % 5 == 0 { -0.9 } else { 1.2 + (hf(x / 5, 1, 64) - 0.5) * 0.8 }
            }
            return dt(c, l, x, y);
        }
        if m.biome == 4 {
            let ky = drop.rem_euclid(9);
            let row = drop / 9;
            let q = x + row * 8;
            let (kx, id) = (q.rem_euclid(15), q.div_euclid(15));
            let v = hf(id, row, 63);
            if v > 0.9 {
                return dt(b, -1.6, x, y);
            }
            let mut l = (v - 0.5) * 1.2 + lit + (noise(x as f32 / 3.0, y as f32 / 3.0, 64) - 0.5) * 0.8;
            if kx == 0 || ky == 0 {
                l -= 1.7
            } else if ky == 8 || kx == 1 {
                l += 0.9
            }
            return dt(b, l, x, y);
        }
        // bulging boulders
        let q = noise(x as f32 / 10.0, y as f32 / 13.0, 65);
        let e = noise(x as f32 / 10.0 + 0.16, y as f32 / 13.0 + 0.12, 65) - q;
        let crack = (q * 4.0).fract();
        let mut l = lit + e * 6.0 + (noise(x as f32 / 4.0, y as f32 / 4.0, 66) - 0.5) * 0.9;
        if crack < 0.07 {
            l -= 1.6
        }
        if drop < 4 {
            l -= 1.1
        }
        if drop > edge - 4 {
            l += 1.0
        }
        let k = hash(x / 6, y / 7, 67);
        if m.biome == 2 && noise(x as f32 / 4.0, y as f32 / 40.0, 68) > 0.74 {
            return tone(rgb(0x6a5038), 0.8 - (x % 3) as f32);
        }
        if m.biome == 2 && noise(x as f32 / 9.0, y as f32 / 9.0, 70) > 0.66 {
            return mix(dt(b, l, x, y), rgb(0x6a9848), 0.5);
        }
        if m.biome == 3 && crack < 0.05 && noise(x as f32 / 22.0, y as f32 / 22.0, 71) > 0.55 {
            return rgb(0xf88038);
        }
        if m.biome == 1 && noise(x as f32 / 3.0, y as f32 / 30.0, 72) > 0.78 {
            return tone(rgb(0x68b8c8), 0.3 - (drop % 7) as f32 * 0.1);
        }
        if k % 37 == 0 && (x % 6 - 2).abs() + (y % 7 - 3).abs() < 2 {
            return tone(rgb([0xd88848, 0x68d8e8, 0xb0d870, 0xffb050, 0xb8a8ff][m.biome.min(4) as usize]), 0.6);
        }
        dt(b, l, x, y)
    } else {
        let b = rgb(cap);
        let q = noise(x as f32 / 13.0, y as f32 / 13.0, 69);
        let e = noise(x as f32 / 13.0 + 0.15, y as f32 / 13.0 + 0.15, 69) - q;
        let mut l = (q - 0.5) * 0.8 + e * 2.5;
        let mut rim = 9;
        for k in 1..=5 {
            if !wall(x - k, y) || !wall(x + k, y) || rise < k {
                rim = k;
                break;
            }
        }
        if rim < 9 {
            l += 1.9 - rim as f32 * 0.32
        }
        if drop < edge + 4 {
            l += 1.3 - (drop - edge) as f32 * 0.25
        }
        dt(b, l, x, y)
    }
}
/// Floors are darker where a wall stands over them, and a little warmer in the middle of the room.
/// Sun through the panes: bright squares on the floor, with the shadows of the bars between them.
fn sunny(x: i32, y: i32) -> f32 {
    let (u, v) = ((x + y / 2).rem_euclid(24), (y - x / 6).rem_euclid(30));
    if u < 3 || v < 3 {
        -0.35
    } else if noise(x as f32 / 50.0, y as f32 / 40.0, 95) > 0.4 {
        0.55
    } else {
        0.1
    }
}
/// A bed under glass: dark earth with a board round it.
fn bed(m: &Map, x: i32, y: i32) -> u32 {
    let (tx, ty, px, py) = (x / 16, y / 16, x % 16, y % 16);
    let end = |a: i32, b: i32| m.at(tx + a, ty + b) != G::Dirt;
    let rim = [(-1, 0, px), (1, 0, 15 - px), (0, -1, py), (0, 1, 15 - py)];
    let wood = rgb(0x94704c);
    for (a, b, d) in rim {
        if end(a, b) && d < 3 {
            // lit from above, with the grain along it
            let along = if a == 0 { x } else { y };
            let grain = (hf(along / 7, d, 97) - 0.5) * 0.7;
            return tone(wood, [0.9, 0.1, -1.3][d as usize] + grain - (b == 1) as i32 as f32 * 0.5);
        }
    }
    let l = sunny(x, y) * 0.6 + (noise(x as f32 / 9.0, y as f32 / 6.0, 98) - 0.5) * 1.1 + (hf(x / 2, y / 2, 99) - 0.5) * 0.7;
    let shade = if end(0, -1) && py < 6 { -0.8 } else { 0.0 };
    tone(rgb(0x7a5840), l + shade)
}
fn floor(m: &Map, x: i32, y: i32) -> u32 {
    let c = flat(m, x, y);
    let w = |a: i32, b: i32| m.at(a, b) == G::Wall;
    let (tx, ty, px, py) = (x / 16, y / 16, x % 16, y % 16);
    let mut l = if m.style == "greenhouse" { sunny(x, y) } else { 0.0f32 };
    if w(tx, ty - 1) {
        l -= (1.5 - py as f32 * 0.17).max(0.0)
    }
    if w(tx - 1, ty) {
        l -= (1.0 - px as f32 * 0.16).max(0.0)
    }
    if w(tx + 1, ty) {
        l -= (0.5 - (15 - px) as f32 * 0.16).max(0.0)
    }
    if l < 0.0 {
        tone(c, l)
    } else {
        c
    }
}
/// A pixel of floor indoors, by the style of the room.
fn flat(m: &Map, x: i32, y: i32) -> u32 {
    let g = m.at(x / 16, y / 16);
    let plank = |b: u32, wd: i32| {
        let r = y.div_euclid(wd);
        let k = y.rem_euclid(wd);
        let off = (hash(r, 1, 71) % 48) as i32;
        let q = (x + off).rem_euclid(48);
        let v = hf((x + off).div_euclid(48), r, 73) - 0.5;
        let grain = noise(x as f32 / 9.0, y as f32 * 0.9, 75);
        let b = rgb(b);
        if k == 0 || q == 0 {
            tone(b, -1.5)
        } else if k == 1 {
            tone(b, 0.6 + v)
        } else {
            tone(b, v * 0.9 + if grain > 0.7 { -0.5 } else { 0.0 })
        }
    };
    let tile = |a: u32, b: u32, s: i32| {
        let (i, j) = (x.div_euclid(s), y.div_euclid(s));
        let (kx, ky) = (x.rem_euclid(s), y.rem_euclid(s));
        let c = rgb(if (i + j) % 2 == 0 { a } else { b });
        if kx == 0 || ky == 0 {
            tone(c, 0.8)
        } else if kx == s - 1 || ky == s - 1 {
            tone(c, -0.9)
        } else {
            tone(c, (hf(i, j, 79) - 0.5) * 0.5)
        }
    };
    if let Some(d) = m.decor.get(sim::home::room_of(x / 16, y / 16)).filter(|d| d.floor > 0) {
        return match sim::home::FLOORS[d.floor as usize % sim::home::FLOORS.len()].0 {
            "pale" => plank(0xdcc8a0, 7),
            "walnut" => plank(0x7c4e36, 6),
            "parquet" => {
                // blocks of four, laid across one another
                let (i, j) = (x.div_euclid(12), y.div_euclid(12));
                let (kx, ky) = (x.rem_euclid(12), y.rem_euclid(12));
                let (a, b) = if (i + j) % 2 == 0 { (kx, ky) } else { (ky, kx) };
                let v = hf(i * 3 + b / 3, j * 5, 95) - 0.5;
                let c = rgb(0xb4804c);
                if b % 3 == 0 || a == 0 {
                    tone(c, -1.3)
                } else {
                    tone(c, v * 1.1 + if b % 3 == 1 { 0.5 } else { 0.0 })
                }
            }
            "check" => tile(0xe8e0cc, 0x7c8c80, 12),
            "brickf" => {
                let row = y.div_euclid(6);
                let q = x + row % 2 * 7;
                let c = rgb(0xb07458);
                if y.rem_euclid(6) == 0 || q.rem_euclid(14) == 0 {
                    tone(rgb(0xbca890), -0.6)
                } else {
                    tone(c, (hf(q.div_euclid(14), row, 96) - 0.5) * 1.5 + if y.rem_euclid(6) == 1 { 0.6 } else { 0.0 })
                }
            }
            "slate" => {
                let (i, j) = ((x + y.div_euclid(14) % 2 * 9).div_euclid(20), y.div_euclid(14));
                let (kx, ky) = ((x + y.div_euclid(14) % 2 * 9).rem_euclid(20), y.rem_euclid(14));
                let b = rgb(0x7c8688);
                if kx == 0 || ky == 0 {
                    tone(b, -1.4)
                } else if kx == 1 || ky == 1 {
                    tone(b, 0.8)
                } else {
                    tone(b, (hf(i, j, 97) - 0.5) * 1.2)
                }
            }
            _ => {
                // rush, plaited over and under
                let (a, b) = (x.div_euclid(4), y.div_euclid(3));
                let c = rgb(0xc4ac74);
                tone(
                    c,
                    if (a + b) % 2 == 0 {
                        [0.9, 0.0, -0.5][y.rem_euclid(3) as usize]
                    } else {
                        [0.3, 0.0, -0.4, -1.1][x.rem_euclid(4) as usize]
                    },
                )
            }
        };
    }
    if g == G::Rug {
        let same = |a: i32, b: i32| m.at(a, b) == G::Rug;
        let (tx, ty, px, py) = (x / 16, y / 16, x % 16, y % 16);
        let mut d = 16;
        if !same(tx - 1, ty) {
            d = d.min(px)
        }
        if !same(tx + 1, ty) {
            d = d.min(15 - px)
        }
        if !same(tx, ty - 1) {
            d = d.min(py)
        }
        if !same(tx, ty + 1) {
            d = d.min(15 - py)
        }
        let (a, b, c) = match m.style.as_str() {
            "inn" => (0xb04040, 0xe8c070, 0x8a2c38),
            "manor" => (0x4a6e70, 0xe0cc94, 0x35545a),
            "museum" => (0x44705e, 0xe4d0a0, 0x305446),
            "witch" => (0x56683e, 0xd8c078, 0x3e4e2e),
            "clinic" => (0x78b8c0, 0xf0f8f8, 0x5898a4),
            "stone" => (0x9a5a40, 0xe8b878, 0x743e30),
            "shop" => (0x4a8a60, 0xf0e0b0, 0x34684a),
            "office" => (0x6a7a5c, 0xd8cca0, 0x4c5a44),
            _ => (0xc06848, 0xf4dca8, 0x94483a),
        };
        return if d == 0 {
            if (x + y) % 2 == 0 {
                rgb(b)
            } else {
                tone(rgb(a), -1.5)
            }
        } else if d == 2 || d == 3 {
            rgb(b)
        } else if d < 5 {
            rgb(a)
        } else {
            let q = (x.rem_euclid(16) - 8).abs() + (y.rem_euclid(16) - 8).abs();
            if q == 6 {
                rgb(b)
            } else if q < 3 {
                rgb(b)
            } else if q < 6 {
                rgb(c)
            } else if (x + y) % 2 == 0 {
                rgb(a)
            } else {
                tone(rgb(a), -0.3)
            }
        };
    }
    match m.style.as_str() {
        "inn" => plank(0xa8683c, 6),
        "shop" => plank(0xc89c68, 8),
        "hull" => {
            let c = plank(0x75604c, 6);
            let wet = noise(x as f32 / 23.0, y as f32 / 15.0, 91);
            if hash(x.div_euclid(21), y.div_euclid(6), 92) % 23 == 0 && y.rem_euclid(6) > 0 {
                rgb(0x241f20)
            } else if wet > 0.6 {
                mix(c, rgb(0x46503e), ((wet - 0.6) * 2.2).min(0.5))
            } else {
                c
            }
        }
        // a groundsheet, in strips, with the grass making lumps in it
        "tent" => {
            let lump = noise(x as f32 / 9.0, y as f32 / 7.0, 93) - 0.5;
            let seam = y.rem_euclid(30);
            tone(
                rgb(0xa08c68),
                lump * 1.5 - (seam == 0) as i32 as f32 * 1.5
                    + (seam == 1) as i32 as f32 * 0.7
                    + (hash(x, y, 94) % 5) as f32 * 0.06,
            )
        }
        "storehouse" => plank(0x9c7c58, 8),
        "stone" | "vault" | "hollow" | "cellar" | "greenhouse" => {
            let (i, j) = ((x + y.div_euclid(12) % 2 * 9).div_euclid(18), y.div_euclid(12));
            let (kx, ky) = ((x + y.div_euclid(12) % 2 * 9).rem_euclid(18), y.rem_euclid(12));
            let b = rgb(match m.style.as_str() {
                "vault" => 0x78767a,
                "cellar" => 0x94866e,
                "greenhouse" => 0xb4ac98,
                "hollow" => 0x9c8c70,
                _ => 0x8c8894,
            });
            if kx == 0 || ky == 0 {
                tone(b, -1.6)
            } else if kx == 1 || ky == 1 {
                tone(b, 0.9)
            } else {
                tone(b, (hf(i, j, 81) - 0.5) * 1.3)
            }
        }
        "clinic" => tile(0xf0f0ec, 0xc4dce0, 16),
        "museum" => tile(0xdcd6c6, 0xa4aea0, 16),
        "manor" => plank(0x8a5038, 5),
        "office" => plank(0x80684c, 5),
        "witch" => plank(0x745848, 7),
        "barn" => {
            let c = plank(0xa87c50, 8);
            let k = hash(x / 3, y, 83);
            if k % 15 == 0 {
                rgb(0xe8c860)
            } else if k % 31 == 0 {
                rgb(0xf8e090)
            } else {
                c
            }
        }
        _ => plank(0xc08c58, 7),
    }
}
/// How far up the face of a wall this is, from the skirting board; -1 where there is no face, only the top.
fn face(m: &Map, tx: i32, ty: i32, py: i32) -> i32 {
    let solid = |a: i32, b: i32| matches!(m.at(a, b), G::Wall | G::Void);
    let open = |a: i32, b: i32| m.inside(a, b) && !solid(a, b);
    if open(tx, ty + 1) {
        15 - py
    } else if open(tx, ty + 2) && m.at(tx, ty + 1) == G::Wall && (ty <= 1 || solid(tx - 1, ty + 1) || solid(tx + 1, ty + 1)) {
        31 - py
    } else {
        -1
    }
}
/// Whether the top of a wall shows at this pixel of an indoor map, rather than its face or the room.
pub fn wall_top(m: &Map, x: i32, y: i32) -> bool {
    let (tx, ty) = (x.div_euclid(16), y.div_euclid(16));
    m.at(tx, ty) == G::Wall && !(0..=28).contains(&face(m, tx, ty, y.rem_euclid(16)))
}
/// A pixel of wall indoors: the same, by its style.
fn wall(m: &Map, tx: i32, ty: i32, px: i32, py: i32, x: i32, y: i32) -> u32 {
    let solid = |a: i32, b: i32| matches!(m.at(a, b), G::Wall | G::Void);
    let cap = rgb(match m.style.as_str() {
        "stone" => 0x4a4454,
        "vault" => 0x3a383e,
        "cellar" => 0x4c3e36,
        "greenhouse" => 0x88988c,
        "storehouse" => 0x4a3a2c,
        "hollow" => 0x54483a,
        "hull" => 0x332a28,
        "tent" => 0x6c6044,
        "museum" => 0x3e4640,
        "witch" => 0x342a26,
        "clinic" => 0x5a7080,
        "barn" => 0x5a3428,
        _ => 0x4c3230,
    });
    let open = |a: i32, b: i32| m.inside(a, b) && !solid(a, b);
    if ty > 1 && !m.style.is_empty() {
        // the end of a partition, or the side of a doorway: one stout post
        let k = if open(tx, ty + 1) {
            15 - py
        } else if open(tx, ty + 2) && m.at(tx, ty + 1) == G::Wall {
            31 - py
        } else {
            -1
        };
        let by = if open(tx, ty + 1) { ty } else { ty + 1 };
        if (0..28).contains(&k) && !(solid(tx - 1, by) || solid(tx + 1, by)) {
            let w = rgb(if m.style == "stone" {
                0x7a5a40
            } else if m.style == "clinic" {
                0xb8c4c0
            } else {
                0x86583a
            });
            return if px == 0 || px == 15 {
                tone(w, -2.0)
            } else if k > 25 {
                tone(w, 1.6)
            } else if k == 24 || k == 4 {
                tone(w, -1.4)
            } else if px < 3 {
                tone(w, 1.0)
            } else if px > 12 {
                tone(w, -0.9)
            } else if (px * 7 + y / 5) % 9 == 0 {
                tone(w, -0.5)
            } else {
                w
            };
        }
    }
    let k = face(m, tx, ty, py);
    if !(0..=28).contains(&k) {
        // seen from above, with one unbroken edge wherever the top of the wall stops
        let near = (1..=3).find(|r| {
            [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
                .iter()
                .any(|(a, b)| !wall_top(m, x + a * r, y + b * r))
        });
        if m.style == "greenhouse" && near.is_none_or(|n| n > 2) {
            // the roof comes down all round: more glass, and the garden on the other side of it
            let side = tx < 2 || tx >= m.w - 2;
            let along = (if side { y } else { x }).rem_euclid(16);
            let bar = rgb(0xdce8e0);
            if along < 2 || (if side { x } else { y }).rem_euclid(32) == 15 {
                return tone(bar, if along == 1 { -1.0 } else { 0.3 });
            }
            let green = noise(x as f32 / 13.0, y as f32 / 9.0, 96);
            let c = mix(rgb(0x8cbcc0), rgb(0x6ca084), ((green - 0.45) * 3.0).clamp(0.0, 1.0));
            return if (x - y).rem_euclid(53) < 4 { tone(c, 1.0) } else { c };
        }
        return match near {
            Some(1) => tone(cap, -1.6),
            Some(_) => tone(cap, 1.3),
            None => cap,
        };
    }
    // wallpaper above, wainscot below
    let (paper, wood) = match m.style.as_str() {
        "inn" => (0xe8c890, 0x8a5434),
        "shop" => (0xc8dcb0, 0xa87848),
        "stone" => (0x9a94a0, 0x6a6474),
        "vault" => (0x84807e, 0x5c5a5e),
        "cellar" => (0xb0a088, 0x7a6c5a),
        "hollow" => (0xb4a488, 0x7c6c54),
        "hull" => (0x6c5846, 0x4c3e34),
        "tent" => (0xd8c69c, 0x8c6c48),
        "clinic" => (0xe8f4f4, 0x88b8c0),
        "museum" => (0xc6ceb4, 0x6e5844),
        "office" => (0xb8b898, 0x5e4c3a),
        "manor" => (0xc2cebe, 0x7a4e38),
        "witch" => (0x707658, 0x4a3a30),
        "barn" => (0xb86848, 0x8a4a34),
        "storehouse" => (0xa4845c, 0x7c6044),
        _ => (0xf4dcae, 0xa87048),
    };
    if matches!(m.style.as_str(), "stone" | "vault" | "hollow" | "cellar") {
        let row = y.div_euclid(7);
        let q = x + row * 5;
        let (kx, ky) = (q.rem_euclid(12), y.rem_euclid(7));
        let v = hf(q.div_euclid(12), row, 85) - 0.5;
        let b = rgb(paper);
        return if kx == 0 || ky == 0 {
            tone(b, -1.8)
        } else if ky == 1 {
            tone(b, 0.8)
        } else {
            tone(b, v * 1.4 - if k < 3 { 0.9 } else { 0.0 })
        };
    }
    if m.style == "tent" {
        // canvas hung from a pole every two tiles, slack in between
        let u = x.rem_euclid(32) as f32 / 32.0;
        let sag = (u * std::f32::consts::PI).sin();
        if x.rem_euclid(32) < 3 {
            return tone(rgb(wood), [1.0, 0.0, -1.4][x.rem_euclid(32) as usize]);
        }
        let fold = ((u * 19.0 + k as f32 * 0.05).sin()) * 0.45 * (0.4 + sag);
        let hem = k == 3 || k == 24;
        return tone(rgb(paper), fold - 0.5 * sag - (k < 3) as i32 as f32 * 1.2 - hem as i32 as f32 * 0.9);
    }
    if m.style == "hull" {
        // her own planks, running fore and aft, with a rib every so often
        let b = rgb(paper);
        if x.rem_euclid(28) < 4 {
            return tone(rgb(wood), [1.0, 0.2, -0.4, -1.6][x.rem_euclid(28) as usize]);
        }
        // some have sprung, and some have gone, and the wet has got into the rest
        let gone = hash(x.div_euclid(19), k / 5, 89) % 11 == 0 && x.rem_euclid(19) > (k / 5 % 3) && k > 4;
        if gone {
            return if k % 5 == 0 { tone(b, 1.4) } else { rgb(0x1c1a1e) };
        }
        let b = if noise(x as f32 / 11.0, k as f32 / 6.0, 90) > 0.62 { mix(b, rgb(0x54644c), 0.5) } else { b };
        return tone(
            b,
            (hf(x.div_euclid(37), k / 5, 88) - 0.5) * 1.0 - (k % 5 == 0) as i32 as f32 * 1.6 - (k > 25) as i32 as f32,
        );
    }
    if m.style == "greenhouse" {
        // panes in white bars, standing on a low wall of brick
        if k < 9 {
            let row = k / 3;
            let (kx, c) = ((x + row * 5).rem_euclid(10), rgb(0xb4705a));
            return tone(c, if kx == 0 || k % 3 == 0 { -1.5 } else { (hf((x + row * 5).div_euclid(10), row, 86) - 0.5) * 1.2 });
        }
        let bar = rgb(0xe8f0e8);
        return if k == 9 || k == 10 || k > 26 {
            tone(bar, if k == 9 { -1.4 } else { 0.6 })
        } else if x.rem_euclid(16) < 2 {
            tone(bar, if x.rem_euclid(16) == 0 { 0.5 } else { -0.8 })
        } else if k == 19 {
            tone(bar, -0.5)
        } else {
            let c = mix(rgb(0xa8d4d4), rgb(0xd4ecec), (k - 10) as f32 / 16.0);
            if (x + k).rem_euclid(37) < 3 {
                tone(c, 1.0)
            } else {
                c
            }
        };
    }
    if matches!(m.style.as_str(), "barn" | "storehouse") {
        let b = rgb(paper);
        let kx = x.rem_euclid(8);
        return if k < 2 {
            tone(b, -2.0)
        } else if kx == 0 {
            tone(b, -1.7)
        } else if kx == 1 {
            tone(b, 0.6)
        } else {
            tone(b, (hf(x.div_euclid(8), 1, 87) - 0.5) * 0.9 - (k > 25) as i32 as f32)
        };
    }
    let decor = m.decor.get(sim::home::room_of(tx, ty)).filter(|d| d.paper > 0);
    if let Some(d) = decor {
        return papered(sim::home::PAPERS[d.paper as usize % sim::home::PAPERS.len()].0, x, k);
    }
    if k < 11 {
        let b = rgb(wood);
        let kx = x.rem_euclid(16);
        if k == 10 {
            tone(b, 1.8)
        } else if k == 9 {
            tone(b, -1.2)
        } else if k < 2 {
            tone(b, -1.2 + k as f32 * 0.6)
        } else if (kx == 2 || kx == 13) && (3..8).contains(&k) || (k == 7 || k == 3) && (2..14).contains(&kx) {
            tone(b, if kx == 2 || k == 7 { -1.3 } else { 0.9 })
        } else {
            b
        }
    } else {
        let b = rgb(paper);
        let shade = if k > 26 {
            -1.3
        } else if k > 24 {
            -0.6
        } else {
            0.0
        };
        match m.style.as_str() {
            "manor" | "museum" => {
                let kx = x.rem_euclid(12);
                tone(
                    b,
                    shade
                        + if kx < 2 {
                            -0.7
                        } else if kx == 6 && k % 6 == 0 {
                            1.0
                        } else {
                            0.0
                        },
                )
            }
            "witch" => {
                if hash(x, y, 89) % 61 == 0 {
                    rgb(0xf0e0a0)
                } else {
                    tone(b, shade)
                }
            }
            "clinic" => tone(b, shade + if k == 14 { -1.0 } else { 0.0 }),
            _ => {
                let (kx, ky) = (x.rem_euclid(10), (k + x.div_euclid(10) % 2 * 4).rem_euclid(8));
                tone(b, shade + if kx == 5 && ky < 3 || ky == 1 && (4..7).contains(&kx) { -0.6 } else { 0.0 })
            }
        }
    }
}

/// What you have put on your own walls, `k` pixels above the floor.
fn papered(id: &str, x: i32, k: i32) -> u32 {
    let shade = if k > 26 {
        -1.3
    } else if k > 24 {
        -0.6
    } else {
        0.0
    };
    // a skirting board, or a panelled dado, in the wood that goes with it
    let (low, wood) = match id {
        "lime" => (4, 0x9a7450u32),
        "stripe" => (9, 0xe4dcc4),
        "rose" => (9, 0xf0e6d4),
        "sea" => (9, 0xe8ece4),
        "boards" => (3, 0xb8c0b8),
        "damask" => (11, 0x6a4030),
        "moth" => (11, 0x5c4c3c),
        "brick" => (3, 0x6a4c3c),
        _ => (4, 0x5c4c3e),
    };
    if k < low {
        let b = rgb(wood);
        let kx = x.rem_euclid(16);
        return if k == low - 1 {
            tone(b, 1.4)
        } else if k == low - 2 {
            tone(b, -1.1)
        } else if k == 0 {
            tone(b, -1.4)
        } else if low > 8 && (kx == 2 || kx == 13) && (3..low - 3).contains(&k) {
            tone(b, if kx == 2 { -1.0 } else { 0.8 })
        } else if low > 8 && (k == 3 || k == low - 4) && (2..14).contains(&kx) {
            tone(b, if k == 3 { 0.8 } else { -1.0 })
        } else {
            b
        };
    }
    let u = k - low;
    match id {
        "lime" => {
            let n = noise(x as f32 / 9.0, k as f32 / 6.0, 98) - 0.5;
            tone(rgb(0xf0e8d8), shade + (n * 3.0).round() * 0.3)
        }
        "stripe" => {
            let kx = x.rem_euclid(8);
            tone(rgb(if kx < 4 { 0xb4c4a4 } else { 0xe8e6d0 }), shade + if kx == 0 || kx == 4 { -0.3 } else { 0.0 })
        }
        "rose" => {
            let b = tone(rgb(0xf0e4cc), shade);
            // a stem that wanders up, with a flower every so often
            let col = x.div_euclid(16);
            let kx = x.rem_euclid(16);
            let v = u + (col % 2) * 6;
            let stem = 8 + ((v as f32 * 0.55).sin() * 2.6).round() as i32;
            let (fx, fy) = if v.rem_euclid(12) < 6 { (5, 3) } else { (11, 9) };
            let (dx, dy) = (kx - fx, v.rem_euclid(12) - fy);
            if dx == 0 && dy == 0 {
                rgb(0xf4d890)
            } else if dx * dx + dy * dy <= 2 {
                rgb(if dx + dy > 0 { 0xc88474 } else { 0xdca090 })
            } else if kx == stem {
                rgb(0x94a87c)
            } else if (kx - stem).abs() == 1 && v.rem_euclid(5) == 1 {
                rgb(0xa8b890)
            } else {
                b
            }
        }
        "sea" => {
            let b = tone(rgb(0xbcd0d0), shade);
            let kx = x.rem_euclid(14);
            let wave = ((kx as f32 / 14.0 * std::f32::consts::TAU).sin() * 1.3).round() as i32;
            let gull = (x + u / 8 * 11).rem_euclid(22);
            if u < 7 && (u - 3 == wave || u - 5 == wave) {
                rgb(if u - 3 == wave { 0x7ca0ac } else { 0x94b4bc })
            } else if u > 7 && (matches!((gull, u % 8), (3, 4) | (4, 5) | (5, 4) | (6, 5) | (7, 4))) {
                rgb(0xf6f4ea)
            } else {
                b
            }
        }
        "boards" => {
            let kx = x.rem_euclid(7);
            let v = hf(x.div_euclid(7), 2, 99) - 0.5;
            tone(rgb(0xdce0d6), shade + v * 0.6 + [-1.3, 0.6, 0.0, 0.0, 0.0, 0.0, -0.2][kx as usize])
        }
        "damask" => {
            let (kx, ky) = (x.rem_euclid(12) - 6, (u + x.div_euclid(12) % 2 * 6).rem_euclid(12) - 6);
            let d = kx.abs() + ky.abs();
            tone(
                rgb(0x4c6c58),
                shade
                    + if d == 4 || d == 1 {
                        1.1
                    } else if d < 4 {
                        0.5
                    } else {
                        0.0
                    },
            )
        }
        "moth" => {
            let (i, j) = ((x + u / 11 * 9).div_euclid(18), u / 11);
            let (kx, ky) = ((x + u / 11 * 9).rem_euclid(18) - 9, u % 11 - 5);
            let wing = match (kx.abs(), ky) {
                (0, -2..=1) => 2,
                (1..=2, -1..=1) | (3, 0..=2) => 1,
                _ => 0,
            };
            if wing > 0 {
                rgb(if wing == 2 { 0x8a7450 } else { 0xd8c894 })
            } else if hash(x, k + i + j, 100) % 53 == 0 {
                rgb(0xb8b48c)
            } else {
                tone(rgb(0x46564f), shade)
            }
        }
        "brick" => {
            let row = k.div_euclid(5);
            let q = x + row % 2 * 5;
            if k.rem_euclid(5) == 0 || q.rem_euclid(11) == 0 {
                tone(rgb(0xcbb8a0), shade - 0.4)
            } else {
                tone(
                    rgb(0xb47860),
                    shade + (hf(q.div_euclid(11), row, 101) - 0.5) * 1.6 + if k.rem_euclid(5) == 4 { 0.5 } else { 0.0 },
                )
            }
        }
        _ => {
            let (a, b) = (x.div_euclid(5), k.div_euclid(3));
            tone(
                rgb(0xc4a870),
                shade
                    + if (a + b) % 2 == 0 {
                        [-0.2, 0.3, 0.9][k.rem_euclid(3) as usize]
                    } else {
                        [-1.0, 0.0, 0.3, 0.0, -0.6][x.rem_euclid(5) as usize]
                    },
            )
        }
    }
}

/// Tileable 64x64 animated liquid. `f` in 0..8.
pub fn liquid(kind: u8, f: u8) -> Img {
    if kind == 3 {
        return lava(f);
    }
    if kind == 6 {
        return ice();
    }
    // 0 river/lake, 1 sea, 2 cave, 4 winter, 5 the fen: the water, its darker patches, and the light on a wave
    let (a, deep, c) = [
        (0x4c93c4u32, 0x468bbc, 0x9cd0e4),
        (0x3a82b4, 0x347aac, 0x8cc8dc),
        (0x2e6076, 0x29586e, 0x6cacb4),
        (0, 0, 0),
        (0x74a4c0, 0x6c9cba, 0xc4e0ec),
        (0x3e5a58, 0x385250, 0x7c9c90),
    ][kind as usize];
    let mut im = Img::new(64, 64);
    let k = TAU / 64.0;
    for y in 0..64 {
        for x in 0..64 {
            let (fx, fy) = (x as f32 * k, y as f32 * k);
            let v = (fx + (fy * 2.0).sin() * 0.9).sin() + (fy * 2.0 + (fx + 1.0).sin() * 1.2).sin();
            im.set(x, y, rgb(if v > 0.55 { deep } else { a }))
        }
    }
    // a few small waves, well apart, each rising and sinking in its own time
    let (lit, dark) = (mix(rgb(a), rgb(c), 0.62), tone(rgb(deep), -0.35));
    for (i, (x, y, w)) in [(8, 6, 7), (39, 11, 9), (21, 20, 5), (54, 27, 7), (5, 34, 6), (32, 38, 8), (17, 49, 8), (49, 53, 6)]
        .into_iter()
        .enumerate()
    {
        let age = (f as i32 + i as i32 * 3) % 8;
        let w = [2, w - 3, w - 1, w, w, w - 2, 2, 0][age as usize];
        let x = x + age / 3;
        for d in 0..w {
            // the ends of a crest hang a little lower than its middle
            let end = (d == 0 || d == w - 1) as i32;
            let (px, py) = ((x - w / 2 + d) & 63, (y + end) & 63);
            im.set(px, py, lit);
            if end == 0 && w > 3 {
                im.set(px, (py + 1) & 63, dark)
            }
        }
    }
    im
}
/// A tile of lava, moving.
fn lava(f: u8) -> Img {
    let mut im = Img::new(64, 64);
    let t = f as f32 / 8.0 * TAU;
    let (a, b, c) = (0xd84820u32, 0xf07828, 0xffe070);
    let k = TAU / 32.0;
    for y in 0..64 {
        for x in 0..64 {
            let (fx, fy) = (x as f32 * k, y as f32 * k);
            let v = (fx * 2.0 + (fy * 1.0 + t).sin() * 1.3).sin()
                + (fy * 3.0 + (fx * 2.0 - t).sin() * 1.1).sin() * 0.9
                + (fx + fy * 2.0 + t).sin() * 0.5;
            im.set(
                x,
                y,
                if v > 1.75 {
                    rgb(c)
                } else if v > 1.3 {
                    mix(rgb(b), rgb(c), 0.4)
                } else if v > 0.1 {
                    rgb(b)
                } else if v < -1.5 {
                    tone(rgb(a), -0.6)
                } else {
                    rgb(a)
                },
            );
        }
    }
    im
}

/// Black ice with the water dark under it: old cracks that have healed white, and bubbles on their way up since autumn.
fn ice() -> Img {
    let mut im = Img::new(64, 64);
    let k = TAU / 64.0;
    for y in 0..64 {
        for x in 0..64 {
            let (fx, fy) = (x as f32 * k, y as f32 * k);
            let v = (fx + (fy * 2.0).sin()).sin() + (fy * 2.0 - (fx + 2.0).sin() * 1.3).sin();
            let c = if v > 1.0 {
                0xaabab8
            } else if v > -0.4 {
                0x9eb0b0
            } else {
                0x92a6a8
            };
            im.set(x, y, rgb(c))
        }
    }
    let crack = |im: &mut Img, pts: &[(i32, i32)]| {
        for p in pts.windows(2) {
            let n = (p[1].0 - p[0].0).abs().max((p[1].1 - p[0].1).abs()).max(1);
            for i in 0..=n {
                let (x, y) = (p[0].0 + (p[1].0 - p[0].0) * i / n, p[0].1 + (p[1].1 - p[0].1) * i / n);
                im.set(x & 63, y & 63, rgb(0xd8e2de));
                if i % 3 != 0 {
                    im.set(x & 63, (y + 1) & 63, rgb(0x8299a0))
                }
            }
        }
    };
    crack(&mut im, &[(4, 10), (15, 14), (22, 23), (36, 26), (47, 35)]);
    crack(&mut im, &[(22, 23), (19, 33), (24, 41)]);
    crack(&mut im, &[(50, 3), (55, 12), (66, 17)]);
    crack(&mut im, &[(30, 52), (41, 49), (52, 55)]);
    for (x, y) in [(9, 27), (12, 30), (43, 12), (40, 15), (57, 42), (28, 8), (15, 52), (17, 49), (35, 39)] {
        im.set(x, y, rgb(0xdee8e4));
        im.set(x + 1, y + 1, rgb(0x8299a0))
    }
    // where the wind has polished it
    for (x, y, w) in [(6, 44, 9), (36, 6, 7), (46, 27, 8), (20, 60, 6)] {
        for i in 0..w {
            im.set(x + i, y - i / 3, rgb(0xc0cecb))
        }
    }
    im
}

/// A square hole cut in the ice, with black water in it and the crumbs thrown up round the edge.
pub fn ice_hole(f: u8) -> Img {
    let mut im = Img::new(20, 20);
    for y in 1..19 {
        for x in 1..19 {
            let edge = x < 3 || y < 3 || x > 16 || y > 16;
            if !edge {
                // you see how thick it is on the far side
                im.set(x, y, rgb(if y < 7 { [0xb4ccd6, 0x94b4c4, 0x7c9cb0][((y - 3) / 2).min(2) as usize] } else { 0x2c4446 }))
            } else if hash(x / 2, y / 2, 881) % 3 != 0 {
                im.set(x, y, rgb(if hash(x, y, 882) % 2 == 0 { 0xf0f6f8 } else { 0xd4e2e8 }))
            }
        }
    }
    let n = 5 + (f as i32 % 4);
    im.rect(10 - n / 2, 11 + f as i32 % 2, n, 1, rgb(0x648084));
    im
}
