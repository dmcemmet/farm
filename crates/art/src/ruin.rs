//! The same buildings before and during their mending: holed roofs, boarded windows, scaffolding, bare plots.
use crate::build::building;
use crate::canvas::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const PLANK: [u32; 3] = [0xa88460, 0x987450, 0xb8946c];
const NEW: u32 = 0xd8b078;

/// Doorway offset in tiles for houses that can be boarded up, and the height of their front wall.
fn front(kind: &str) -> (i32, i32) {
    match kind {
        "tearoom" => (2, 84),
        "school" => (4, 60),
        "museum" => (4, 72),
        "harbour" => (4, 62),
        "netloft" => (3, 56),
        "bakery" => (3, 58),
        "farmhouse" => (4, 62),
        "coop" => (2, 52),
        "barn" => (3, 64),
        "presshouse" => (6, 56),
        _ => (3, 58),
    }
}

fn board(im: &mut Img, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
    let r = ramp(c);
    for d in 0..4 {
        im.line(x0, y0 + d, x1, y1 + d, r[[4, 2, 2, 0][d as usize]])
    }
    for (x, y) in [(x0 + 1, y0 + 1), (x1 - 1, y1 + 1)] {
        im.set(x, y, rgb(0x3a3038))
    }
}
/// The open stretches of roof either side of the middle, as (centre x, centre y, half width, half height).
struct Roof {
    w: i32,
    h: i32,
    bare: Vec<bool>,
    left: Option<Patch>,
    right: Option<Patch>,
}
type Patch = (i32, i32, i32, i32);
impl Roof {
    fn of(kind: &str, var: u32, w: i32, h: i32) -> Roof {
        let bare = crate::build::roof_mask(kind, var).unwrap();
        let mut r = Roof { w, h, bare, left: None, right: None };
        r.left = r.open(8, w / 2);
        r.right = r.open(w / 2, w - 8);
        r
    }
    fn at(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.bare[(y * self.w + x) as usize]
    }
    /// The largest oval that fits between `x0` and `x1` with whole tiles left all round it.
    fn open(&self, x0: i32, x1: i32) -> Option<Patch> {
        let fits = |cx: i32, cy: i32, rx: i32, ry: i32| {
            (0..24).all(|k| {
                let a = k as f32 * TAU / 24.0;
                [0.55, 1.0].iter().all(|q| self.at(cx + (a.cos() * rx as f32 * q) as i32, cy + (a.sin() * ry as f32 * q) as i32))
            })
        };
        let mut best = None;
        for ry in (4..=13).rev() {
            let rx = ry * 3 / 2;
            // a margin of two tiles' width, then the middle of whatever is left
            let v: Vec<(i32, i32)> = (0..self.h)
                .flat_map(|y| (x0 + rx..x1 - rx).map(move |x| (x, y)))
                .filter(|p| fits(p.0, p.1, rx + 3, ry + 3))
                .collect();
            if v.is_empty() {
                continue;
            }
            let (mx, my) =
                (v.iter().map(|p| p.0).sum::<i32>() / v.len() as i32, v.iter().map(|p| p.1).sum::<i32>() / v.len() as i32);
            let p = v.iter().min_by_key(|p| (p.0 - mx).pow(2) + (p.1 - my).pow(2)).unwrap();
            best = Some((p.0, p.1, rx, ry));
            break;
        }
        best
    }
}
/// A broken place in the roof: rafters over the dark, and jagged slates round the edge. Only ever eats roof.
fn hole(im: &mut Img, roof: &Roof, at: Option<Patch>, seed: u32, patch: Option<u32>) {
    let Some((cx, cy, rx, ry)) = at else { return };
    let inside = |x: i32, y: i32| {
        if !roof.at(x, y) || !roof.at(x - 2, y) || !roof.at(x + 2, y) || !roof.at(x, y - 2) || !roof.at(x, y + 2) {
            return false;
        }
        // whole slates have gone, so the edge steps along the courses
        let (sy, sx) = (y.div_euclid(3) * 3 + 1, (x + y.div_euclid(3) % 2 * 2).div_euclid(4) * 4 + 1);
        let (dx, dy) = ((sx - cx) as f32 / rx as f32, (sy - cy) as f32 / ry as f32);
        (dx * dx + dy * dy).sqrt() + (noise(sx as f32 / 5.0, sy as f32 / 4.0, seed) - 0.5) * 0.45 < 1.0
    };
    for y in cy - ry * 2..=cy + ry * 2 {
        for x in cx - rx * 2..=cx + rx * 2 {
            if !inside(x, y) {
                // the slates left hanging along the top edge catch the light
                if patch.is_none() && roof.at(x, y) && inside(x, y - 1) {
                    let c = im.get(x, y);
                    im.set(x, y, tone(c, 1.3))
                }
                continue;
            }
            let shade = !inside(x, y - 1) || !inside(x, y - 2) || !inside(x - 1, y);
            let c = match patch {
                // fresh boards nailed across
                Some(p) => {
                    let k = (y - cy + 60) % 5;
                    tone(
                        rgb(p),
                        if k == 0 {
                            0.9
                        } else if k == 4 {
                            -1.5
                        } else {
                            (hf((x + y / 5 * 17) / 19, y / 5, 3) - 0.5) * 0.8
                        },
                    )
                }
                None if shade => rgb(0x1c161c),
                None => {
                    let k = (x - cx + 60) % 8;
                    let batten = (y - cy + 60) % 7 == 0;
                    if k < 2 {
                        rgb(if k == 0 { 0x8a6a4e } else { 0x5e4636 })
                    } else if batten {
                        rgb(0x4e3a30)
                    } else {
                        mix(rgb(0x241e24), rgb(0x3a2e30), (y - cy + ry) as f32 / (ry * 2) as f32)
                    }
                }
            };
            im.set(x, y, c);
        }
    }
}
fn weeds(im: &mut Img, x0: i32, x1: i32, base: i32, season: usize, seed: u32) {
    let g = ramp([0x6a9a50u32, 0x5c8c48, 0xa89050, 0x8c9484][season]);
    for x in x0..x1 {
        let n = noise(x as f32 / 6.0, 1.0, seed);
        if n < 0.38 {
            continue;
        }
        let h = ((n - 0.3) * 17.0) as i32 + (hash(x, 3, seed) % 3) as i32;
        for j in 0..h {
            im.set(
                x + (j > h / 2 && hash(x, 5, seed) % 2 == 0) as i32,
                base - 1 - j,
                g[if j > h - 2 {
                    3
                } else if x % 2 == 0 {
                    2
                } else {
                    1
                }],
            )
        }
    }
}
fn pole(im: &mut Img, x: i32, y0: i32, y1: i32) {
    let r = ramp(0xb89468);
    for y in y0..y1 {
        im.set(x, y, r[3]);
        im.set(x + 1, y, r[2]);
        im.set(x + 2, y, r[0])
    }
}
fn deck(im: &mut Img, x0: i32, x1: i32, y: i32) {
    let r = ramp(NEW);
    im.rect(x0, y, x1 - x0, 1, r[3]);
    im.rect(x0, y + 1, x1 - x0, 2, r[2]);
    im.rect(x0, y + 3, x1 - x0, 1, r[0]);
    let mut x = x0 + 14;
    while x < x1 {
        im.rect(x, y + 1, 1, 2, r[1]);
        x += 19
    }
}
/// Poles, planks to stand on and a ladder, across the front of something `w` wide.
fn scaffold(im: &mut Img, x0: i32, x1: i32, top: i32, base: i32) {
    let n = ((x1 - x0) / 34).max(2);
    let mid = top + (base - top) * 45 / 100;
    for y in [top + 8, mid + 6] {
        deck(im, x0 - 2, x1 + 3, y)
    }
    for k in 0..=n {
        pole(im, x0 + (x1 - x0 - 3) * k / n, top, base)
    }
    im.line(x0 + 2, base - 4, x0 + (x1 - x0) / n, mid + 10, rgb(0xa88458));
    im.line(x0 + 2, base - 3, x0 + (x1 - x0) / n, mid + 11, rgb(0x6e5438));
    // ladder up the last bay
    let lx = x1 - (x1 - x0) / n / 2 - 5;
    for y in mid..base {
        im.set(lx, y, rgb(0xe0bc88));
        im.set(lx + 1, y, rgb(0x8a6844));
        im.set(lx + 9, y, rgb(0xe0bc88));
        im.set(lx + 10, y, rgb(0x8a6844));
        if y % 5 == 0 {
            im.rect(lx + 2, y, 7, 1, rgb(0xd0a874));
            im.rect(lx + 2, y + 1, 7, 1, rgb(0x6e5438))
        }
    }
    // a bucket and a cloth left on the boards
    let bx = x0 + (x1 - x0) / 3;
    im.rect(bx, mid + 1, 6, 5, rgb(0x7a8488));
    im.rect(bx, mid + 1, 6, 1, rgb(0xb8c4c8));
    im.rect(bx + 5, mid + 2, 1, 4, rgb(0x525a60));
    im.rect(bx + 18, top + 9, 9, 8, rgb(0xc8b088));
    im.rect(bx + 18, top + 16, 9, 1, rgb(0x8c7a5c));
    im.rect(bx + 21, top + 9, 1, 7, rgb(0xa89470));
}
fn timber(im: &mut Img, x: i32, base: i32, n: i32) {
    for j in 0..n {
        for i in 0..(n - j) {
            let (cx, cy) = (x + j * 3 + i * 6, base - 3 - j * 5);
            im.ell(cx as f32 + 3.0, cy as f32, 3.4, 3.0, rgb(0x6e5038));
            im.ell(cx as f32 + 3.0, cy as f32, 2.4, 2.0, rgb(NEW));
            im.set(cx + 3, cy, rgb(0xa07c50))
        }
    }
}

/// A shop with nobody in it has nothing in the window and no flowers out.
fn shut(kind: &str, var: u32) -> u32 {
    if kind == "tearoom" {
        crate::build::terrace::EMPTY
    } else {
        var
    }
}

/// The house as nobody left it: `empty` and boarded up, or lived in but leaking.
pub fn ruined(kind: &str, var: u32, season: usize, lit: bool, empty: bool) -> Option<Img> {
    let var = shut(kind, var);
    let (mut im, _) = building(kind, var, season, lit)?;
    let (w, h) = (im.w, im.h);
    let (door, wall_h) = front(kind);
    let wy = h - wall_h;
    let dx = 8 + door * 16;
    let sd = kind.len() as u32 * 7;
    // years of weather: colour gone, streaks under the eaves, damp rising from the ground
    let amt = if empty { 0.42 } else { 0.18 };
    for y in 0..h {
        for x in 0..w {
            if !im.on(x, y) {
                continue;
            }
            let c = im.get(x, y);
            let streak =
                if y > wy { noise(x as f32 / 2.2, y as f32 / 24.0, sd) } else { noise(x as f32 / 7.0, y as f32 / 6.0, sd + 1) };
            let damp = if y > h - 14 { (y - h + 14) as f32 / 14.0 * 0.9 } else { 0.0 };
            im.set(
                x,
                y,
                tone(mix(c, rgb(0x6c6660), amt), -(streak - 0.45).max(0.0) * 2.6 * if empty { 1.0 } else { 0.5 } - damp * amt),
            );
        }
    }
    let roof = Roof::of(kind, var, w, h);
    if empty {
        hole(&mut im, &roof, roof.left, sd + 3, None);
        // the far side has gone in a smaller way
        hole(
            &mut im,
            &roof,
            roof.right.filter(|p| p.3 >= 6).map(|p| (p.0 + p.2 / 4, p.1, p.2 * 2 / 3, p.3 * 2 / 3)),
            sd + 5,
            None,
        );
        // glass out; boards over the windows anybody could climb through
        for (n, (x, y, pw, ph)) in crate::build::panes(kind, var).into_iter().enumerate() {
            for j in y..y + ph {
                for i in x..x + pw {
                    if im.on(i, j) {
                        let c = im.get(i, j);
                        im.set(i, j, mix(c, rgb(0x1e1a20), 0.72))
                    }
                }
            }
            if y < wy - 2 {
                continue;
            }
            let (a, b, tilt) = (x - 3, x + pw + 2, n as i32 % 3 - 1);
            board(&mut im, a, y + ph / 4 - 1 + tilt, b, y + ph / 4 - 1 - tilt, PLANK[n % 3]);
            board(&mut im, a, y + ph * 3 / 4 - 1 - tilt, b, y + ph * 3 / 4 - 1 + tilt, PLANK[(n + 1) % 3]);
        }
        let (a, b) = if matches!(kind, "barn" | "museum") { (im.w / 2 - 22, im.w / 2 + 21) } else { (dx - 4, dx + 19) };
        board(&mut im, a, h - 31, b, h - 27, PLANK[0]);
        board(&mut im, a, h - 14, b, h - 18, PLANK[2]);
        // slates in the grass
        for k in 0..7 {
            let x = 10 + (hash(k, 2, sd) % (w - 24) as u32) as i32;
            if (x - dx - 8).abs() < 16 {
                continue;
            }
            let c = im.get(w / 2, wy - 6);
            im.rect(x, h - 3 - k % 3, 5, 2, tone(c, 0.3));
            im.rect(x, h - 2 - k % 3, 5, 1, tone(c, -1.6))
        }
        weeds(&mut im, 4, dx - 4, h, season, sd);
        weeds(&mut im, dx + 22, w - 4, h, season, sd + 9);
    } else {
        hole(&mut im, &roof, roof.left, sd + 3, None);
        // a tarpaulin, roped down, doing its best
        if let Some((cx, cy, rx, ry)) = roof.right {
            let (tw, th) = (rx * 2, ry * 2);
            for j in -1..=th {
                for i in -1..=tw {
                    let (x, y) = (cx - rx + i + j / 6, cy - ry + j);
                    if !roof.at(x, y) {
                        continue;
                    }
                    let edge = i < 0 || j < 0 || i == tw || j == th;
                    let fold = ((i as f32 * 0.5 + j as f32 * 0.12).sin() * 0.7) - j as f32 / th as f32 * 0.8;
                    im.set(x, y, if edge { rgb(0x4a4a3c) } else { tone(rgb(0x8a8c6a), fold + if j == 0 { 1.2 } else { 0.0 }) });
                }
            }
            for (x, y) in
                [(cx - rx + 1, cy - ry + 1), (cx + rx - 2, cy - ry + 1), (cx - rx + 3, cy + ry - 2), (cx + rx, cy + ry - 2)]
            {
                if roof.at(x, y) {
                    im.set(x, y, rgb(0xe8dcb8))
                }
            }
        }
        weeds(&mut im, 4, 40, h, season, sd);
        if kind == "farmhouse" {
            for (a, b, y) in [(4, 52, wy), (w - 52, w - 3, wy), (dx - 24, dx - 1, h - 38), (dx + 17, dx + 40, h - 38)] {
                wither(&mut im, a, y, b, h)
            }
        }
    }
    Some(im)
}

/// Builders in: scaffolding across the front, and new boards on the roof if it was `old`.
pub fn raising(kind: &str, var: u32, season: usize, lit: bool, old: bool) -> Option<Img> {
    if kind == "bakery" {
        return Some(frame(season));
    }
    let var = if old { shut(kind, var) } else { var };
    let (mut im, _) = building(kind, var, season, lit)?;
    let (w, h) = (im.w, im.h);
    let wy = h - front(kind).1;
    let sd = kind.len() as u32 * 7;
    for y in 0..h {
        for x in 0..w {
            if im.on(x, y) {
                let c = im.get(x, y);
                im.set(x, y, mix(c, rgb(0x8a8078), 0.12))
            }
        }
    }
    if old {
        let roof = Roof::of(kind, var, w, h);
        hole(&mut im, &roof, roof.left, sd + 3, Some(NEW));
        hole(
            &mut im,
            &roof,
            roof.right.filter(|p| p.3 >= 6).map(|p| (p.0 + p.2 / 4, p.1, p.2 * 2 / 3, p.3 * 2 / 3)),
            sd + 5,
            Some(NEW),
        )
    }
    // a house in a row keeps its builders off the neighbour's front
    let left = if kind == "tearoom" { 11 } else { 5 };
    scaffold(&mut im, left, w - 6, wy - 10, h);
    timber(&mut im, (w / 2 - 34).max(left + 1), h, 3);
    Some(im)
}

/// A new house with its bones showing.
fn frame(season: usize) -> Img {
    let (full, _) = building("bakery", 0, season, false).unwrap();
    let (w, h) = (full.w, full.h);
    let wy = h - 58;
    let mut im = Img::new(w, h);
    // the far side of the frame, in shade, then the near one
    for x in (14..w - 14).step_by(18) {
        im.rect(x, wy - 8, 2, 58, rgb(0x7a5e42))
    }
    im.rect(10, wy - 9, w - 20, 2, rgb(0x7a5e42));
    for i in 10..w - 10 {
        for j in 0..8 {
            let r = ramp(0x9c9894);
            im.set(
                i,
                h - 8 + j,
                if j == 0 {
                    r[4]
                } else if j == 7 || (i + j / 4 * 5) % 10 == 0 {
                    r[0]
                } else if j == 4 {
                    r[1]
                } else {
                    r[2]
                },
            )
        }
    }
    // half the wall is up
    for y in wy + 22..h - 8 {
        for x in 12..w / 2 - 14 {
            let k = (y - wy) % 5;
            let r = ramp(NEW);
            im.set(
                x,
                y,
                if k == 4 {
                    r[0]
                } else if k == 0 {
                    r[3]
                } else {
                    r[2]
                },
            )
        }
    }
    for x in [10, 44, w / 2 - 14, w / 2 + 8, w - 46, w - 13] {
        pole(&mut im, x, wy, h - 8);
        im.rect(x + 3, wy + 3, 1, h - wy - 11, rgb(0x6e5438))
    }
    deck(&mut im, 8, w - 8, wy);
    deck(&mut im, 8, w - 8, wy + 20);
    // rafters
    let ridge = 26;
    let r = ramp(NEW);
    for k in 0..8 {
        let x = 12 + (w - 27) * k / 7;
        let t = (x - w / 2) as f32 * 0.12;
        for y in ridge..wy {
            let xx = x - (t * (1.0 - (y - ridge) as f32 / (wy - ridge) as f32)) as i32;
            im.set(xx, y, r[3]);
            im.set(xx + 1, y, r[2]);
            im.set(xx + 2, y, r[0])
        }
    }
    deck(&mut im, 16, w - 16, ridge - 2);
    deck(&mut im, 11, w - 11, (ridge + wy) / 2);
    im.outline();
    scaffold(&mut im, w / 2 + 4, w - 4, wy - 14, h);
    timber(&mut im, 14, h, 4);
    im
}

/// A plot marked out with pegs and string. `w`, `h` in tiles.
pub fn plot(w: i32, h: i32, season: usize) -> Img {
    let (pw, ph) = (w * 16, h * 16);
    let mut im = Img::new(pw, ph + 10);
    for y in 14..ph + 4 {
        for x in 4..pw - 4 {
            let n = noise(x as f32 / 9.0, y as f32 / 7.0, 5)
                - ((x - pw / 2).abs() as f32 / pw as f32 * 1.1).powi(4) * 4.0
                - ((y - ph / 2 - 8).abs() as f32 / ph as f32 * 1.1).powi(4) * 5.0;
            if n > 0.46 {
                let r = ramp([0xa88860u32, 0xb0905e, 0xa08058, 0xc8c4c0][season]);
                im.set(
                    x,
                    y,
                    if n < 0.5 {
                        r[1]
                    } else if hash(x, y, 3) % 17 == 0 {
                        r[0]
                    } else if hash(x, y, 4) % 13 == 0 {
                        r[3]
                    } else {
                        r[2]
                    },
                )
            }
        }
    }
    let pegs = [(5, 12), (pw - 9, 12), (pw - 9, ph + 2), (5, ph + 2)];
    for k in 0..4 {
        let (a, b) = (pegs[k], pegs[(k + 1) % 4]);
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs());
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let sag = if a.1 == b.1 { (t * PI).sin() * 2.0 } else { 0.0 };
            im.set(a.0 + 1 + ((b.0 - a.0) as f32 * t) as i32, a.1 - 4 + ((b.1 - a.1) as f32 * t + sag) as i32, rgb(0xf0e4c8))
        }
    }
    for (x, y) in pegs {
        let r = ramp(0xb08860);
        im.rect(x, y - 8, 3, 12, r[2]);
        im.rect(x, y - 8, 1, 12, r[4]);
        im.rect(x + 2, y - 7, 1, 11, r[0]);
        im.rect(x, y - 8, 3, 2, rgb(0xb85c48))
    }
    if h > 3 {
        timber(&mut im, pw - 44, ph - 6, 3);
        for (i, (x, y)) in [(18, 44), (28, 47), (22, 51)].into_iter().enumerate() {
            let r = ramp(0x9c9894);
            im.ell(x as f32 + 5.0, y as f32, 6.0, 3.6, r[0]);
            im.ell(x as f32 + 5.0, y as f32 - 0.8, 5.2, 2.8, r[2 + (i == 0) as usize])
        }
    }
    im
}

/// An eight-sided shelter for the town band. 0 pegged out, 1 going up, 2 finished.
pub fn bandstand(stage: u8, season: usize, lit: bool) -> Img {
    if stage == 0 {
        return plot(5, 3, season);
    }
    let (w, h) = (92, 104);
    let mut im = Img::new(w, h);
    let cx = 46.0;
    // stone drum with steps
    let st = ramp(0xc0b6a4);
    for j in 0..14 {
        im.ell(
            cx,
            h as f32 - 16.0 - j as f32 + 4.0,
            42.0,
            11.0,
            if j == 13 {
                st[3]
            } else if j > 10 {
                st[2]
            } else {
                st[1]
            },
        )
    }
    for x in 6..86 {
        for y in h - 28..h {
            if im.on(x, y) && y > h - 18 && (x + (y / 5) * 6) % 12 == 0 && y % 5 != 0 {
                im.set(x, y, st[0])
            }
        }
    }
    im.ell(cx, h as f32 - 25.0, 38.0, 8.6, rgb(0xb08a60));
    for x in (12..80).step_by(6) {
        for y in h - 34..h - 16 {
            if im.get(x, y) == rgb(0xb08a60) {
                im.set(x, y, rgb(0x8c6a48))
            }
        }
    }
    for j in 0..3 {
        im.rect(36 - j * 2, h - 14 + j * 4, 20 + j * 4, 4, st[3]);
        im.rect(36 - j * 2, h - 11 + j * 4, 20 + j * 4, 1, st[0])
    }
    let posts = [(9, 0), (24, 5), (65, 5), (80, 0)];
    let wood = if stage == 1 { NEW } else { 0xf0e6d0 };
    for x in [28, 61] {
        let r = ramp(wood);
        im.rect(x, 40, 2, h - 72, r[1])
    }
    for (x, d) in posts {
        let r = ramp(wood);
        im.rect(x, 38, 4, h - 64 + d, r[2]);
        im.rect(x, 38, 1, h - 64 + d, r[4]);
        im.rect(x + 3, 38, 1, h - 64 + d, r[0])
    }
    if stage == 2 {
        // railings, bunting and the roof
        for (a, b, y) in [(12, 24, h - 33), (68, 80, h - 33)] {
            for x in a..=b {
                let yy = y + if a < 40 { (x - a) / 3 } else { (b - x) / 3 };
                im.set(x, yy, rgb(0xf0e6d0));
                im.set(x, yy + 1, rgb(0xa89c88));
                if x % 3 == 0 {
                    im.rect(x, yy + 2, 1, 7, rgb(0xd8ccb4))
                }
            }
        }
        let col = 0x4f7f78;
        let r = ramp(col);
        for j in 0..32 {
            let t = j as f32 / 32.0;
            let half = (4.0 + t.powf(0.82) * 41.0) as i32;
            for i in -half..=half {
                let u = i as f32 / half as f32;
                let panel = ((u * 0.98).asin() / FRAC_PI_2 * 4.0 + 4.0).floor() as i32;
                let seam = ((u * 0.98).asin() / FRAC_PI_2 * 4.0 + 4.0).fract() < 0.09;
                let l = [1.3, 1.0, 0.5, 0.1, -0.2, -0.6, -1.0, -1.4][panel.clamp(0, 7) as usize]
                    + if j % 5 == 4 { -0.8 } else { 0.0 };
                im.set(46 + i, 8 + j, if seam { r[0] } else { tone(rgb(col), l) })
            }
        }
        for i in -45..=45i32 {
            let y = 40 + ((1.0 - (i as f32 / 46.0).powi(2)).max(0.0).sqrt() * 6.0) as i32;
            for y0 in 38..y {
                im.over(46 + i, y0, r[1]);
                if !im.on(46 + i, y0) {
                    im.set(46 + i, y0, r[1])
                }
            }
            im.rect(46 + i, y, 1, 2, rgb(0xf0e6d0));
            im.set(46 + i, y + 2, rgb(0x8c8070));
            if (i + 45) % 6 < 5 {
                let e = ((i + 45) % 6 - 2).abs();
                let c = [0xc06050u32, 0xe0b050, 0x5c8c84, 0xf0e6d0][((i + 45) / 6 % 4) as usize];
                im.rect(46 + i, y + 3, 1, 4 - e, rgb(c))
            }
        }
        im.rect(44, 1, 4, 8, rgb(0xd8b050));
        im.rect(44, 1, 1, 8, rgb(0xf8e090));
        im.ball(46.0, 2.5, 3.0, 2.6, 0xe0b850);
        for x in [27, 63] {
            im.rect(x, 50, 5, 6, rgb(if lit { 0xffe090 } else { 0xc8b888 }));
            im.rect(x, 49, 5, 1, rgb(0x4a4038));
            im.rect(x, 56, 5, 1, rgb(0x4a4038))
        }
        // a music stand somebody has left
        im.line(46, h - 24, 46, h - 38, rgb(0x4a4038));
        im.rect(42, h - 43, 9, 6, rgb(0xf8f0dc));
        im.rect(43, h - 41, 7, 1, rgb(0x8a8078));
        im.rect(43, h - 39, 5, 1, rgb(0x8a8078));
        im.outline();
        if season == 3 {
            crate::build::snow(&mut im, 5)
        }
    } else {
        for k in 0..7 {
            let x = 8 + k * 12;
            im.line(46, 14, x, 40, rgb(NEW));
            im.line(47, 14, x + 1, 40, rgb(0x8a6844))
        }
        deck(&mut im, 5, 88, 38);
        im.outline();
        scaffold(&mut im, 2, 44, 34, h);
        timber(&mut im, 62, h, 3);
    }
    im
}

/// The fountain with no water in it: cracked stone and last autumn's leaves.
pub fn dry(stage: u8) -> Img {
    let mut im = crate::props::prop("fountain", 0, 0, 0, false, "");
    for y in 0..im.h {
        for x in 0..im.w {
            if !im.on(x, y) {
                continue;
            }
            let c = im.get(x, y);
            let (r, b) = ((c >> 16 & 255) as i32, (c & 255) as i32);
            if b > r + 12 {
                im.set(
                    x,
                    y,
                    if y < 36 {
                        rgb(0x8c8478)
                    } else {
                        tone(rgb(0x7a7268), (noise(x as f32 / 4.0, y as f32 / 2.5, 6) - 0.5) * 2.0)
                    },
                )
            } else {
                im.set(x, y, tone(mix(c, rgb(0x7c7668), 0.25), (noise(x as f32 / 6.0, y as f32 / 5.0, 9) - 0.6).min(0.0) * 1.4))
            }
        }
    }
    if stage == 0 {
        for (x, y, c) in [(18, 41, 0xb08038u32), (24, 44, 0x9a5c34), (38, 42, 0xb89048), (43, 39, 0x8a6a3c), (31, 45, 0xa87038)] {
            im.rect(x, y, 3, 2, rgb(c));
            im.set(x, y, tone(rgb(c), 1.0))
        }
        for (a, b, c, d) in [(36, 46, 39, 53), (39, 53, 37, 58), (37, 58, 41, 64), (14, 44, 17, 51), (17, 51, 14, 57)] {
            im.line(a, b, c, d, rgb(0x3c3634));
            im.line(a + 1, b, c + 1, d, rgb(0x948c80))
        }
        weeds(&mut im, 6, 26, 62, 1, 31);
    } else {
        scaffold(&mut im, 1, 58, 14, 64)
    }
    im
}

/// The post a job is pinned to.
pub fn notice() -> Img {
    let mut im = Img::new(22, 32);
    let r = ramp(0xa87c54);
    im.rect(10, 6, 3, 25, r[2]);
    im.rect(10, 6, 1, 25, r[4]);
    im.rect(12, 6, 1, 25, r[0]);
    im.rect(1, 5, 20, 15, r[0]);
    im.rect(2, 5, 18, 14, r[2]);
    im.rect(2, 5, 18, 1, r[4]);
    im.rect(2, 12, 18, 1, r[1]);
    im.poly(&[(0.0, 5.0), (11.0, 0.0), (22.0, 5.0)], r[1]);
    im.line(1, 4, 11, 0, r[4]);
    im.rect(5, 7, 11, 11, rgb(0xf4e8cc));
    im.rect(15, 8, 1, 10, rgb(0xc8b894));
    im.rect(10, 6, 2, 2, rgb(0xb84c40));
    // a little house, sketched
    im.line(7, 12, 10, 9, rgb(0x6a5a50));
    im.line(10, 9, 13, 12, rgb(0x6a5a50));
    im.rect(8, 12, 5, 1, rgb(0x6a5a50));
    im.rect(8, 12, 1, 4, rgb(0x6a5a50));
    im.rect(12, 12, 1, 4, rgb(0x6a5a50));
    im.rect(8, 16, 5, 1, rgb(0x6a5a50));
    im.outline();
    im
}

// ---------------------------------------------------------------- the farmhouse, indoors
/// Two tiles by two of floor that nobody should trust: 0 broken, 1 with new joists in and half the boards down.
pub fn floor_hole(stage: u8) -> Img {
    let mut im = Img::new(34, 34);
    let (dark, deep) = (rgb(0x1e1618), rgb(0x2e2224));
    for y in 0..34 {
        for x in 0..34 {
            // boards run across and break off at different lengths
            let row = y / 6;
            let (l, rr) = (3 + (hash(row, 1, 5) % 8) as i32, 31 - (hash(row, 2, 5) % 9) as i32);
            if y < 3 || y > 31 || x < l || x > rr {
                continue;
            }
            let edge = x < l + 2 || x > rr - 2;
            let joist = x % 14 < 3;
            im.set(
                x,
                y,
                if y % 6 == 0 && edge {
                    rgb(0xc49468)
                } else if edge {
                    rgb(0x5a4030)
                } else if joist {
                    rgb(if stage == 1 {
                        [0xd8b078, 0xc49a64, 0x8a6844][(x % 14) as usize]
                    } else {
                        [0x5e4636, 0x4e382c, 0x3a2a24][(x % 14) as usize]
                    })
                } else if (x + y) % 9 == 0 {
                    deep
                } else {
                    dark
                },
            );
        }
    }
    if stage == 1 {
        for (y, n) in [(4, 26), (10, 22), (16, 27)] {
            let r = ramp(NEW);
            im.rect(4, y, n, 5, r[2]);
            im.rect(4, y, n, 1, r[3]);
            im.rect(4, y + 5, n, 1, r[0]);
            im.set(6, y + 2, rgb(0x5a4a40));
            im.set(n + 1, y + 2, rgb(0x5a4a40))
        }
        im.rect(24, 24, 9, 2, rgb(0xa8703c));
        im.rect(30, 22, 3, 6, rgb(0x8a94a0));
    } else {
        // a board gone in at one end, splinters, and something green coming up
        let r = ramp(0xa87c54);
        for d in 0..4 {
            im.line(5, 8 + d, 25, 17 + d, r[[3, 2, 2, 0][d as usize]])
        }
        for (x, y) in [(9, 24), (22, 27), (27, 9), (13, 4)] {
            im.line(x, y, x + 3, y - 2, rgb(0xd0a878))
        }
        let g = ramp(0x6a9a50);
        for (x, h) in [(14, 7), (16, 10), (18, 6), (20, 8)] {
            for j in 0..h {
                im.set(x + j / 5 * if x > 16 { 1 } else { -1 }, 31 - j, g[if j > h - 3 { 3 } else { 1 + (j % 2) as usize }])
            }
        }
        im.set(16, 20, rgb(0xf4ecd8));
        im.set(17, 21, rgb(0xf4ecd8));
        im.set(16, 21, rgb(0xe8c050));
    }
    im
}
/// A window with boards where the glass was; or the new frame, waiting for its curtains.
pub fn boarded(stage: u8, seed: u32) -> Img {
    let mut im = Img::new(16, 26);
    im.rect(1, 3, 14, 17, rgb(0x6e5a48));
    im.rect(1, 3, 14, 1, rgb(0x9a8268));
    im.rect(1, 19, 14, 1, rgb(0x4a3a30));
    if stage == 1 {
        im.rect(1, 3, 14, 17, rgb(NEW));
        im.rect(1, 3, 14, 1, rgb(0xf0d0a0));
        im.rect(3, 5, 10, 13, rgb(0xc8e4ec));
        for k in 0..5 {
            im.set(5 + k, 14 - k, rgb(0xf4fcff));
            im.set(5 + k, 15 - k, rgb(0xf4fcff))
        }
        im.rect(7, 5, 2, 13, rgb(NEW));
        im.rect(3, 11, 10, 1, rgb(NEW));
        return im;
    }
    im.rect(3, 5, 10, 13, rgb(0x241e24));
    // daylight at the edges
    for (x, y, h) in [(3, 5, 3), (12, 9, 4), (4, 16, 2)] {
        im.rect(x, y, 1, h, rgb(0xd8ecf0))
    }
    let t = seed as i32 % 2 * 2 - 1;
    board(&mut im, 0, 6 + t, 15, 6 - t, PLANK[0]);
    board(&mut im, 0, 11 - t, 15, 11 + t, PLANK[1]);
    board(&mut im, 0, 15, 15, 15 + t, PLANK[2]);
    im
}
/// The fireplace with half its chimney in it, or swept out and half rebuilt.
pub fn cold_hearth(stage: u8) -> Img {
    crate::room::hearth("cottage", stage, 0)
}
/// A corner nobody has dusted.
pub fn cobweb(left: bool) -> Img {
    let mut im = Img::new(15, 15);
    let c = 0x90e8e4dc;
    for (x, y) in [(14, 0), (12, 6), (6, 12), (0, 14)] {
        im.line(0, 0, x, y, c)
    }
    for k in [5, 9, 13] {
        im.line(k, 0, k * 9 / 10, k * 4 / 10, c);
        im.line(k * 9 / 10, k * 4 / 10, k * 4 / 10, k * 9 / 10, c);
        im.line(k * 4 / 10, k * 9 / 10, 0, k, c)
    }
    if left {
        im
    } else {
        im.flip()
    }
}
/// The bucket under the worst of the roof.
pub fn bucket() -> Img {
    let mut im = Img::new(14, 14);
    let r = ramp(0x8a949a);
    im.poly(&[(1.0, 4.0), (13.0, 4.0), (11.0, 13.0), (3.0, 13.0)], r[2]);
    im.rect(3, 5, 1, 7, r[3]);
    im.rect(10, 5, 1, 7, r[1]);
    im.ell(7.0, 4.0, 6.0, 2.2, r[3]);
    im.ell(7.0, 4.0, 5.0, 1.5, rgb(0x6a9ab0));
    im.rect(4, 9, 6, 1, r[1]);
    im
}
/// Flowers nobody has watered: greens to straw, petals to brown, and some of them gone altogether.
pub fn wither(im: &mut Img, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..y1 {
        for x in x0..x1 {
            if !im.on(x, y) {
                continue;
            }
            let c = im.get(x, y);
            let (r, g, b) = ((c & 255) as i32, (c >> 8 & 255) as i32, (c >> 16 & 255) as i32);
            let (r, g, b) = if rgb(0xff0000) & 255 == 255 { (r, g, b) } else { (b, g, r) };
            let leaf = g > r + 2 && g > b + 12;
            let petal = r >= g && b > g - 8 && r.max(b) - g > 34 || r > 215 && g > 165 && b < 150 || b > r && b > g && b - g > 40;
            if !leaf && !petal {
                continue;
            }
            let v = (r * 3 + g * 5 + b) as f32 / 9.0 / 255.0;
            im.set(x, y, mix(rgb(if leaf { 0x5e4c30 } else { 0x4e3a2c }), rgb(if leaf { 0xbca468 } else { 0xa07c54 }), v));
        }
    }
}
/// A bed, a pot or a bush as the first morning finds it.
pub fn withered(kind: &str, var: u32, season: usize) -> Img {
    let mut im = crate::props::prop(kind, var, season, 0, false, "");
    let (w, h) = (im.w, im.h);
    wither(&mut im, 0, 0, w, h);
    // white petals don't last either, and heads droop
    for y in 0..h {
        for x in 0..w {
            let c = im.get(x, y);
            if im.on(x, y) && y < h - 9 && c == rgb(0xffffff) {
                im.set(x, y, rgb(0xa89878))
            }
        }
    }
    im
}
