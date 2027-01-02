//! Everything people keep indoors. Furniture is drawn as boxes with a top you look down on and a front you look at,
//! so a room full of it has some depth.
use crate::canvas::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

mod aboard;
mod byre;
mod exhibit;
mod furniture;
mod hearing;
mod keepsakes;
pub mod suite;
pub use keepsakes::bunch;
mod trades;
mod vaults;
mod walls;

const OAK: u32 = 0xb07c48;
const DARK: u32 = 0x86583a;
const PALE: u32 = 0xcaa06c;

/// A box: `d` pixels of top, `h` pixels of front.
fn bx(im: &mut Img, x: i32, y: i32, w: i32, d: i32, h: i32, c: u32) {
    let r = ramp(c);
    im.rect(x, y, w, d, r[3]);
    im.rect(x, y, w, 1, tone(rgb(c), 0.4));
    im.rect(x, y + d - 1, w, 1, r[4]);
    im.rect(x, y + d, w, h, r[2]);
    im.rect(x, y + d, w, 1, r[0]);
    im.rect(x, y + d + 1, 1, h - 1, r[3]);
    im.rect(x + w - 1, y + d, 1, h, r[1]);
    im.rect(x, y + d + h - 1, w, 1, r[1]);
}
/// Outline a piece all the way round, including where it fills its canvas to the edge.
fn edged(im: Img) -> Img {
    let mut o = Img::new(im.w + 2, im.h + 2);
    o.blit(&im, 1, 1);
    o.outline();
    o
}
/// A door or a drawer front, let into its frame, with a knob at `k`.
fn panel(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32, k: Option<(i32, i32)>) {
    let r = ramp(c);
    im.rect(x, y, w, h, r[3]);
    im.rect(x, y, w, 1, r[1]);
    im.rect(x, y, 1, h, r[1]);
    im.rect(x + 1, y + h - 1, w - 1, 1, r[4]);
    if w > 5 && h > 6 {
        im.rect(x + 2, y + 2, w - 4, h - 4, r[2]);
        im.rect(x + 2, y + 2, w - 4, 1, r[1])
    }
    if let Some((a, b)) = k {
        im.set(x + a, y + b, rgb(0xecc870));
        im.set(x + a, y + b + 1, r[0])
    }
}
fn post(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let r = ramp(c);
    im.rect(x, y, w, h, r[2]);
    im.rect(x, y, 1, h, r[3]);
    im.rect(x + w - 1, y, 1, h, r[1]);
    im.rect(x, y, w, 1, r[4])
}
fn books(im: &mut Img, x: i32, y: i32, w: i32, seed: i32) {
    let mut i = x;
    let mut k = 0;
    while i < x + w {
        let v = hash(k, seed, 5);
        k += 1;
        let c = [0xa84c44u32, 0x4c7488, 0x5c8a58, 0xd0a04c, 0x8a6450, 0xe4d8c0, 0x3f6460][(v / 7 % 7) as usize];
        let h = 5 + (v % 3) as i32;
        let bw = 2 + (v / 50 % 2) as i32;
        if v % 11 == 0 {
            i += 2;
            continue;
        }
        let bw = bw.min(x + w - i);
        im.rect(i, y - h, bw, h, rgb(c));
        im.rect(i, y - h, 1, h, tone(rgb(c), 1.0));
        im.rect(i, y - h + 2, bw, 1, tone(rgb(c), 1.7));
        i += bw;
    }
}
fn jar(im: &mut Img, x: i32, y: i32, h: i32, c: u32) {
    im.rect(x, y - h, 4, h, rgb(c));
    im.rect(x, y - h, 1, h, tone(rgb(c), 1.5));
    im.rect(x + 3, y - h, 1, h, tone(rgb(c), -1.0));
    im.rect(x, y - h - 1, 4, 1, rgb(0xe8d8b8));
    im.rect(x + 1, y - h / 2 - 1, 2, 2, rgb(0xf4ead4))
}
fn pot(im: &mut Img, x: i32, y: i32, c: u32) {
    let r = ramp(c);
    im.rect(x, y - 5, 6, 5, r[2]);
    im.rect(x, y - 5, 2, 5, r[3]);
    im.rect(x + 5, y - 5, 1, 5, r[1]);
    im.rect(x - 1, y - 6, 8, 1, r[4])
}
fn leafy(im: &mut Img, cx: f32, cy: f32, rx: f32, ry: f32, c: u32, seed: i32) {
    let r = ramp(c);
    for i in 0..(rx * ry * 0.9) as i32 {
        let (a, d) = (hf(i, 1, seed as u32) * TAU, hf(i, 2, seed as u32).sqrt());
        let (x, y) = (cx + a.cos() * d * rx, cy + a.sin() * d * ry);
        let l = if y < cy - ry * 0.3 {
            4
        } else if y < cy + ry * 0.2 {
            3
        } else {
            2
        } as usize;
        let l = if hash(i, 3, seed as u32) % 3 == 0 { l - 1 } else { l };
        im.ell(x, y, 1.6, 1.2, r[l]);
        im.set(x as i32 - 1, y as i32 - 1, r[4])
    }
}
fn drum2(im: &mut Img, cx: f32, cy: f32, rx: f32, h: i32, c: u32) {
    let r = ramp(c);
    for k in (0..=h).rev() {
        im.ell(cx, cy + k as f32, rx, rx * 0.36, r[1])
    }
    for k in (0..=h).rev() {
        im.ell(cx - rx * 0.25, cy + k as f32, rx * 0.7, rx * 0.3, r[2])
    }
    im.ell(cx, cy, rx, rx * 0.36, r[4]);
    im.ell(cx, cy, rx - 1.4, rx * 0.3, r[3])
}
/// Hung on a wall, or let into one: it goes behind whatever stands in front.
pub fn hung(k: &str) -> bool {
    matches!(
        k,
        "window"
            | "wallclock"
            | "houseplan"
            | "calendar"
            | "epitaph"
            | "niches"
            | "porthole"
            | "breach"
            | "pigeonholes"
            | "hooks"
            | "fivehooks"
            | "pans"
            | "herbs"
            | "wallmap"
            | "toolboard"
            | "blackboard"
            | "netwall"
            | "lifering"
            | "swords"
            | "mirror"
            | "sconce"
            | "papers"
            | "innboard"
            | "wallshelf"
            | "caseboard"
            | "honeyshelf"
            | "portrait"
            | "carvings"
            | "anatomy"
            | "banner"
            | "chain"
            | "specimens"
            | "rosettes"
            | "tapestry"
            | "shipswheel"
            | "starchart"
            | "oldpick"
            | "kidart"
            | "oilskin"
            | "clocks"
            | "stablelamp"
            | "tack"
            | "pitchforks"
            | "hangbasket"
    )
}
fn cloth(style: &str) -> u32 {
    match style {
        "inn" => 0xb85850,
        "meadow" => 0x88a27c,
        "harbour" => 0x54809c,
        "fenland" => 0xb07c44,
        "manor" => 0x5a7c80,
        "witch" => 0x6c7c50,
        "stone" | "vault" => 0x9a6448,
        "hollow" => 0x6c7c5c,
        "hull" => 0x5c7474,
        "clinic" => 0x78a4a8,
        "shop" => 0x5c8a64,
        "museum" => 0x4c7464,
        _ => 0xc07850,
    }
}

/// A fire of any size that keeps to its own hearth: frame `f` of four.
fn fire(im: &mut Img, x0: i32, y0: i32, w: i32, h: i32, f: i32) {
    for y in 0..h {
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            let up = 1.0 - (y as f32 + 0.5) / h as f32;
            let a = f as f32 * FRAC_PI_2;
            let lick = (u * 7.0 + a).sin() * 0.16 + (u * 12.0 - a + up * 5.0).sin() * 0.13;
            let top = (1.0 - u * u) * 0.86 + lick;
            let v = top - up;
            let c = if v > 0.62 {
                0xfff0b8
            } else if v > 0.42 {
                0xffcc58
            } else if v > 0.2 {
                0xf59838
            } else if v > 0.04 {
                0xdc6428
            } else if v > -0.06 {
                0x9a3820
            } else {
                continue;
            };
            im.set(x0 + x, y0 + y, rgb(c));
        }
    }
}

/// A fireplace two tiles wide. `stage`: 0 fallen in and cold, 1 half mended, 2 burning.
pub fn hearth(style: &str, stage: u8, f: u8) -> Img {
    let mut im = Img::new(40, 47);
    let (brick, trim) = match style {
        "stone" => (0x8c8880u32, 0xa8a49a),
        "meadow" => (0xd4c8ac, 0xe8dec4),
        "harbour" => (0xc4c8c4, 0xe0e2dc),
        "fenland" => (0x7c6c5a, 0x9a8a70),
        "manor" => (0xc4b8a0, 0xdcd4c0),
        "clinic" => (0xd0d8d4, 0xe8ece8),
        "witch" => (0x6c6a5c, 0x8a8672),
        "museum" => (0xa89c88, 0xc4bca8),
        _ => (0x9c6450, 0xb88468),
    };
    let course = |im: &mut Img, x0: i32, y0: i32, x1: i32, y1: i32, l: f32| {
        for y in y0..y1 {
            for x in x0..x1 {
                let row = y.div_euclid(5);
                let q = x + row % 2 * 4;
                let (kx, ky) = (q.rem_euclid(9), y.rem_euclid(5));
                let v = hf(q.div_euclid(9), row, 31) - 0.5;
                im.set(
                    x,
                    y,
                    tone(
                        rgb(brick),
                        l + if kx == 0 || ky == 4 {
                            -1.6
                        } else if ky == 0 {
                            0.6 + v
                        } else {
                            v * 0.9
                        },
                    ),
                );
            }
        }
    };
    // chimney breast, narrower than what stands under it; the light comes from the left
    course(&mut im, 8, 1, 32, 15, 0.0);
    for y in 1..15 {
        let c = im.get(31, y);
        im.set(31, y, tone(c, -1.0));
        im.set(30, y, tone(im.get(30, y), -0.5));
    }
    course(&mut im, 3, 18, 37, 42, 0.0);
    for y in 18..42 {
        for x in 34..37 {
            let c = im.get(x, y);
            im.set(x, y, tone(c, -0.8))
        }
    }
    // the opening: soot at the back, a lit cheek of brick down each side
    let arch = |x: i32, y: i32| {
        let u = (x as f32 - 19.5) / 11.5;
        u.abs() <= 1.0 && y >= 30 - (4.6 * (1.0 - u * u).max(0.0).sqrt()) as i32 && y < 42
    };
    for y in 22..42 {
        for x in 6..34 {
            if arch(x, y) {
                let e = (x - 8).min(31 - x);
                im.set(
                    x,
                    y,
                    if stage < 2 {
                        rgb(if e < 3 { 0x4a3c38 } else { 0x261e20 })
                    } else if e < 3 {
                        mix(im.get(x, y), rgb(0x6a2c18), 0.55)
                    } else if y < 32 {
                        rgb(0x1c1416)
                    } else {
                        rgb(0x34191a)
                    },
                )
            } else if arch(x - 1, y) || arch(x + 1, y) || arch(x, y + 1) || arch(x - 2, y) || arch(x + 2, y) || arch(x, y + 2) {
                let v = hash((x * 3 + y) / 4, 1, 9) % 3;
                im.set(x, y, tone(rgb(trim), v as f32 * 0.4 - 0.4))
            }
        }
    }
    if stage == 2 {
        fire(&mut im, 11, 25, 18, 15, f as i32);
        let w = ramp(0x6a4630);
        im.rect(11, 38, 18, 3, w[0]);
        im.rect(12, 38, 16, 2, w[2]);
        im.rect(12, 38, 16, 1, rgb(0xd88040));
        for x in [13, 18, 24] {
            im.rect(x, 39, 2, 1, rgb(0xf0a040))
        }
        im.ell(12.0, 39.0, 1.6, 1.6, w[4]);
        im.ell(28.0, 39.0, 1.6, 1.6, w[3]);
        for x in [13, 26] {
            im.rect(x, 35, 1, 6, rgb(0x2c282c));
            im.set(x, 34, rgb(0xc89c50))
        }
        im.rect(11, 41, 18, 1, rgb(0x2c282c));
    }
    // the slab it stands on, and the mantel
    let t = ramp(trim);
    im.rect(1, 42, 38, 3, t[3]);
    im.rect(1, 42, 38, 1, t[4]);
    im.rect(1, 44, 38, 2, t[1]);
    for x in [13, 26] {
        im.rect(x, 42, 1, 4, t[1])
    }
    if stage > 0 {
        let m = if matches!(style, "manor" | "clinic") { 0xd8ccb4 } else { DARK };
        bx(&mut im, 1, 14, 38, 3, 3, m);
        for x in 3..37 {
            let c = im.get(x, 20);
            im.set(x, 20, tone(c, -1.3));
            let c = im.get(x, 21);
            im.set(x, 21, tone(c, -0.6))
        }
        for x in [4, 33] {
            im.rect(x, 20, 3, 4, ramp(m)[2]);
            im.rect(x, 20, 1, 4, ramp(m)[3])
        }
    }
    if stage == 2 {
        match style {
            "stone" => {
                im.rect(16, 6, 8, 8, rgb(0x5a3e2c));
                im.ell(20.0, 10.0, 3.0, 3.0, rgb(0xe8dcc0));
                im.line(20, 10, 20, 8, rgb(0x3a2828));
                im.rect(8, 9, 3, 5, rgb(0xb08850));
                im.rect(29, 10, 4, 4, rgb(0x6a747c))
            }
            "manor" => {
                im.rect(14, 3, 12, 10, rgb(0xb08c4c));
                im.rect(15, 4, 10, 8, rgb(0x8fa89c));
                im.rect(15, 9, 10, 3, rgb(0x6c8a5c));
                for x in [6, 31] {
                    im.rect(x, 9, 2, 5, rgb(0xf0e4c8));
                    im.set(x, 8, rgb(0xf8c050))
                }
            }
            "witch" => {
                for (x, c) in [(6, 0x8a9a50u32), (11, 0xb87840), (27, 0x5c8078), (32, 0xa85848)] {
                    jar(&mut im, x, 14, 5, c)
                }
                im.ell(20.0, 10.0, 3.0, 3.0, rgb(0xe4dcc8));
                im.set(19, 10, rgb(0x3a2c2c));
                im.set(21, 10, rgb(0x3a2c2c))
            }
            _ => {
                im.ell(20.0, 7.5, 5.0, 4.6, rgb(0xb08c4c));
                im.ell(20.0, 7.5, 3.9, 3.5, rgb(0xc4d8d8));
                im.line(18, 9, 21, 5, rgb(0xf0f8f8));
                im.rect(5, 9, 3, 5, rgb(0x6c9088));
                im.rect(4, 6, 2, 3, rgb(0xd88868));
                im.rect(7, 5, 2, 3, rgb(0xe8c868));
                im.rect(31, 8, 2, 6, rgb(0xf0e4c8));
                im.set(31, 7, rgb(0xf8c050));
                im.rect(34, 11, 3, 3, rgb(0xa8643c))
            }
        }
    } else {
        // what came down the chimney, and what the jackdaws brought
        for i in 0..if stage == 0 { 26 } else { 9 } {
            let (x, y) = (11 + (hash(i, 1, 6) % 18) as i32, 37 + (hash(i, 2, 6) % 5) as i32);
            im.line(x, y, x + 3, y - (i % 3), rgb([0x6a5440u32, 0x8a7050, 0x4a3c34][i as usize % 3]))
        }
        if stage == 0 {
            for (x, y) in [(4, 40), (9, 41), (30, 40), (34, 42)] {
                im.rect(x, y, 6, 4, tone(rgb(brick), -0.6));
                im.rect(x, y, 6, 1, tone(rgb(brick), 0.8))
            }
            im.line(24, 20, 27, 27, rgb(0x3a2c2c));
            im.line(27, 27, 25, 32, rgb(0x3a2c2c));
            for y in 1..6 {
                for x in 18..32 {
                    if (x - 18) > y * 2 {
                        im.set(x, y, 0)
                    }
                }
            }
            bx(&mut im, 1, 15, 21, 3, 3, 0x6a5444);
            im.line(23, 19, 36, 30, rgb(0x6a5444));
            im.line(23, 20, 36, 31, rgb(0x4a3a30));
            im.line(23, 21, 36, 32, rgb(0x4a3a30))
        }
    }
    edged(im)
}

/// A bed: turned posts, a proper mattress, and somebody's grandmother's quilt. The head is against the wall, so the
/// headboard is seen from the front, the bedding from above, and the footboard from the front again.
fn bed(double: bool, var: u32, style: &str) -> Img {
    let ww = if double { 34 } else { 20 };
    let mut im = Img::new(ww, 47);
    let wood = match style {
        "clinic" => 0xd8dcd8,
        "manor" => DARK,
        "witch" => 0x6a5040,
        "stone" => 0x8a6a4c,
        _ => OAK,
    };
    let f = ramp(wood);
    let quilt = match style {
        "clinic" => 0x90b4b8u32,
        "inn" => [0xb05c50, 0x6a8c74, 0x5c7c8c, 0xc09a50][var as usize % 4],
        _ => [0xb86850, 0x54788c, 0x6a8c5c, 0xc09a50, 0x7c8c8c][var as usize % 5],
    };
    for x in 1..ww - 1 {
        let h = (((x as f32 + 0.5) / ww as f32 * PI).sin() * 3.5) as i32;
        im.rect(x, 5 - h, 1, 10 + h, f[2]);
        im.set(x, 5 - h, f[4]);
        im.set(x, 6 - h, f[3])
    }
    let n = if double { 4 } else { 2 };
    let pw = (ww - 8) / n;
    for k in 0..n {
        panel(&mut im, 4 + k * pw, 5, pw - 1, 6, wood, None)
    }
    for x in [0, ww - 3] {
        post(&mut im, x, 3, 3, 12, wood);
        im.rect(x, 1, 3, 2, f[4]);
        im.set(x + 2, 2, f[2])
    }
    // side rails, then the mattress lying between them
    for x in [1, ww - 3] {
        im.rect(x, 13, 2, 26, f[if x == 1 { 3 } else { 1 }])
    }
    im.rect(3, 11, ww - 6, 28, rgb(0xf0e8da));
    im.rect(3, 11, ww - 6, 1, rgb(0xb8a898));
    for k in 0..if double { 2 } else { 1 } {
        let p = 4 + k * 14;
        let pw = 12;
        im.rect(p, 12, pw, 6, rgb(0xfffaf0));
        im.rect(p + 1, 11, pw - 2, 1, rgb(0xfffaf0));
        im.rect(p, 17, pw, 1, rgb(0xd4c8bc));
        im.rect(p + 1, 18, pw - 2, 1, rgb(0xb8aca4));
        im.rect(p + pw - 1, 13, 1, 4, rgb(0xe0d4c8));
        im.rect(p + 3, 14, 4, 1, rgb(0xe8dcd0));
        im.set(p + 7, 15, rgb(0xe8dcd0))
    }
    // the quilt: patches, a turned-down edge, and a roll-off at both sides
    let q = [rgb(quilt), tone(rgb(quilt), 0.8), mix(rgb(quilt), rgb(0xf0e4cc), 0.5)];
    for y in 20..40 {
        for x in 1..ww - 1 {
            let u = (x as f32 - 0.5) / (ww - 2) as f32 * 2.0 - 1.0;
            let (i, j) = ((x - 1) / 6, (y - 20) / 6);
            let (a, b) = ((x - 1) % 6, (y - 20) % 6);
            let c = if style == "clinic" {
                if b == 5 {
                    q[1]
                } else {
                    q[0]
                }
            } else {
                q[[0, 2, 1][((i + j * 2) % 3) as usize]]
            };
            let l = 0.3
                - u * 0.4
                - if u.abs() > 0.84 { 0.9 } else { 0.0 }
                - if a == 0 || b == 0 {
                    0.6
                } else if a == 1 || b == 1 {
                    -0.25
                } else {
                    0.0
                }
                - if y > 37 { 0.7 } else { 0.0 };
            im.set(x, y, tone(c, l));
        }
    }
    im.rect(1, 19, ww - 2, 3, rgb(0xf8f0e2));
    im.rect(1, 22, ww - 2, 1, tone(rgb(quilt), -1.6));
    im.rect(1, 21, ww - 2, 1, rgb(0xd8ccbc));
    bx(&mut im, 1, 38, ww - 2, 2, 6, wood);
    im.rect(1, 45, ww - 2, 1, f[0]);
    im.rect(4, 42, ww - 8, 1, f[1]);
    for x in [0, ww - 3] {
        post(&mut im, x, 36, 3, 11, wood);
        im.rect(x, 35, 3, 1, f[4])
    }
    edged(im)
}

fn table(tw: i32, th: i32, style: &str, seed: u32) -> Img {
    let mut im = Img::new(tw, th + 9);
    let c = match style {
        "manor" => DARK,
        "witch" => 0x7a5c44,
        "stone" => 0x9a7450,
        _ => OAK,
    };
    let r = ramp(c);
    for x in [2, tw - 5] {
        im.rect(x, th + 1, 3, 7, ramp(DARK)[1]);
        im.rect(x, th + 1, 1, 7, ramp(DARK)[3])
    }
    im.rect(5, th, tw - 10, 2, r[0]);
    bx(&mut im, 0, 2, tw, th - 3, 4, c);
    for k in 1..th / 6 {
        im.rect(1, 2 + k * 6, tw - 2, 1, r[2])
    }
    for i in 0..tw * th / 60 {
        let (x, y) = (2 + (hash(i, 1, seed) % (tw as u32 - 8)) as i32, 3 + (hash(i, 2, seed) % (th as u32 - 6)) as i32);
        im.rect(x, y, 4, 1, tone(rgb(c), 0.2))
    }
    // a runner that hangs over the front
    if tw > 16 {
        let k = ramp(cloth(style));
        let (a, b) = (tw / 2 - 6, 12);
        im.rect(a, 2, b, th + 1, k[2]);
        im.rect(a, 2, 1, th + 1, k[3]);
        im.rect(a + b - 1, 2, 1, th + 1, k[1]);
        im.rect(a, th - 1, b, 1, k[4]);
        im.rect(a, th, b, 3, k[1]);
        for x in (a..a + b).step_by(2) {
            im.set(x, th + 3, k[3])
        }
        im.rect(a + 2, 2, 1, th - 3, k[4]);
        im.rect(a + b - 3, 2, 1, th - 3, k[4])
    }
    let (cx, cy) = (tw as f32 / 2.0, th as f32 / 2.0 + 1.0);
    match seed % 4 {
        _ if style == "museum" => {
            im.rect(cx as i32 - 6, cy as i32 - 2, 6, 5, rgb(0xf4ead4));
            im.rect(cx as i32, cy as i32 - 2, 6, 5, rgb(0xe8dcc0));
            im.rect(cx as i32, cy as i32 - 2, 1, 5, rgb(0xb0a080));
            for k in 0..2 {
                im.rect(cx as i32 - 5, cy as i32 - 1 + k * 2, 4, 1, rgb(0xa89880));
                im.rect(cx as i32 + 2, cy as i32 - 1 + k * 2, 3, 1, rgb(0xa89880))
            }
        }
        0 => {
            im.ell(cx, cy + 1.0, 4.6, 2.6, rgb(0x8a6a50));
            im.ell(cx, cy, 4.6, 2.4, rgb(0xe8dcc8));
            for (x, y, c) in [(-2.0, -1.0, 0xc85040u32), (1.5, -1.0, 0xd8a040), (0.0, -2.6, 0x8aa04c)] {
                im.ball(cx + x, cy + y, 2.0, 1.9, c)
            }
        }
        1 => {
            pot(&mut im, cx as i32 - 3, cy as i32 + 2, 0x6c9088);
            for (x, y, c) in [(-3, -7, 0xd88868u32), (0, -9, 0xe8c868), (3, -7, 0xe8dcc8), (0, -6, 0xd88868)] {
                im.line(cx as i32, cy as i32 - 3, cx as i32 + x, cy as i32 + y, rgb(0x5c8a50));
                im.ell(cx + x as f32, cy + y as f32, 1.6, 1.4, rgb(c))
            }
        }
        2 => {
            im.ell(cx, cy + 1.0, 5.0, 2.4, rgb(0xe8dcc8));
            im.ell(cx, cy - 1.0, 4.4, 2.8, rgb(0xb87838));
            im.ell(cx - 0.8, cy - 1.8, 3.0, 1.4, rgb(0xdca45c));
            im.line(cx as i32 - 2, cy as i32 - 3, cx as i32, cy as i32 - 1, rgb(0x8a5428))
        }
        _ => {
            im.ell(cx, cy, 4.0, 3.2, rgb(0x5c7c84));
            im.ell(cx - 0.8, cy - 0.8, 2.4, 1.6, rgb(0x8cacb0));
            im.rect(cx as i32 + 3, cy as i32 - 1, 3, 1, rgb(0x5c7c84));
            im.rect(cx as i32 - 1, cy as i32 - 4, 2, 1, rgb(0x3a5058));
            im.rect(cx as i32 - 6, cy as i32 - 2, 2, 3, rgb(0x5c7c84))
        }
    }
    // a place laid at each end
    if tw > 16 && style != "museum" {
        for k in 0..(th / 16) {
            let y = k * 16 + 9;
            for (x, m) in [(6, 11), (tw - 7, tw - 12)] {
                im.ell(x as f32 + 0.5, y as f32 + 0.5, 3.4, 2.4, rgb(0xb8a890));
                im.ell(x as f32 + 0.5, y as f32, 3.4, 2.3, rgb(0xf4ece0));
                im.ell(x as f32 + 0.5, y as f32, 1.8, 1.1, rgb(0xdcd0c0));
                if tw > 34 || k % 2 == 0 {
                    im.rect(m - 1, y - 5, 3, 3, rgb([0xa8643cu32, 0x6c9088][k as usize % 2]));
                    im.rect(m - 1, y - 5, 3, 1, rgb(0xe8dcc0))
                }
            }
        }
    }
    edged(im)
}

fn plant(var: u32, style: &str) -> Img {
    let mut im = Img::new(20, 36);
    let p = [0xb87050u32, 0x6c9088, 0xc8b490, 0x8a6450][var as usize % 4];
    let r = ramp(p);
    for y in 0..9 {
        let i = y / 4;
        im.rect(5 + i, 25 + y, 10 - i * 2, 1, r[2]);
        im.rect(5 + i, 25 + y, 3, 1, r[3]);
        im.rect(13 - i, 25 + y, 2, 1, r[1])
    }
    im.rect(4, 24, 12, 3, r[3]);
    im.rect(4, 24, 12, 1, r[4]);
    im.rect(4, 26, 12, 1, r[1]);
    im.rect(5, 24, 10, 1, rgb(0x4a3428));
    match var % 5 {
        // a rubber plant
        0 => {
            im.line(10, 24, 10, 7, rgb(0x6a5038));
            for (x, y, s) in [(5, 19, -1), (15, 16, 1), (4, 12, -1), (15, 9, 1), (6, 6, -1), (12, 4, 1)] {
                let g = ramp(0x4c7c4c);
                im.line(10, y + 3, x, y, g[1]);
                im.ell(x as f32, y as f32, 3.6, 2.2, g[2]);
                im.ell(x as f32 - 0.4, y as f32 - 0.6, 2.6, 1.0, g[4]);
                im.set(x + s * 3, y + 1, g[1])
            }
        }
        // a fern
        1 => {
            let g = ramp(0x6a9a54);
            for i in 0..9 {
                let u = i as f32 / 4.0 - 1.0;
                let mut px = 10.0;
                let mut py = 24.0;
                for k in 0..9 {
                    let t = k as f32 / 8.0;
                    let x = 10.0 + u * t * 9.0;
                    let y = 24.0 - t * (16.0 - u.abs() * 7.0) + t * t * u.abs() * 5.0;
                    im.line(px as i32, py as i32, x as i32, y as i32, g[2 + i % 2]);
                    im.set(x as i32, y as i32 + 1, g[1]);
                    im.set(x as i32, y as i32 - 1, g[4]);
                    px = x;
                    py = y
                }
            }
        }
        // geraniums
        2 => {
            leafy(&mut im, 10.0, 19.0, 7.0, 5.0, 0x5c8c50, 4);
            for (x, y) in [(5, 14), (10, 11), (15, 14), (8, 17), (13, 18)] {
                let c = if style == "manor" { 0xe8dcc8 } else { 0xc85c50 };
                im.ell(x as f32, y as f32, 2.0, 1.6, rgb(c));
                im.set(x - 1, y - 1, tone(rgb(c), 1.4))
            }
        }
        // a lemon tree
        3 => {
            im.rect(9, 14, 2, 10, rgb(0x7a5a3c));
            leafy(&mut im, 10.0, 9.0, 7.5, 7.0, 0x54844c, 7);
            for (x, y) in [(6, 9), (12, 6), (13, 12), (8, 13)] {
                im.ell(x as f32, y as f32, 1.5, 1.8, rgb(0xe8c850));
                im.set(x - 1, y - 1, rgb(0xf8ec9c))
            }
        }
        // something with long striped leaves
        _ => {
            let g = ramp(0x6c9468);
            for (x, h) in [(5, 12), (8, 19), (11, 21), (14, 15), (16, 9)] {
                im.thick(10.0, 24.0, x as f32, 24.0 - h as f32, 1.0, g[2]);
                im.line(10, 24, x, 24 - h, rgb(0xd0d49c))
            }
        }
    }
    edged(im)
}

/// What goods look like on a shelf in this sort of place.
fn stock(im: &mut Img, x: i32, y: i32, w: i32, style: &str, k: i32) {
    match (style, k % 4) {
        ("shop", 0) => {
            let mut i = x;
            for (j, c) in [0xc87848u32, 0x8aa04c, 0xa84c44, 0xd8b050, 0x6c9088].iter().enumerate() {
                if i + 4 <= x + w {
                    jar(im, i, y, 5 + j as i32 % 2, *c);
                    i += 5
                }
            }
        }
        ("shop", 1) => {
            for i in 0..w / 6 {
                let c = [0xb86850u32, 0x5c808c, 0xd0b078][((i + k) % 3) as usize];
                im.rect(x + i * 6, y - 6, 5, 6, rgb(c));
                im.rect(x + i * 6, y - 6, 5, 2, tone(rgb(c), 1.0));
                im.rect(x + i * 6, y - 3, 5, 1, rgb(0xf0e4cc))
            }
        }
        ("shop", 2) => {
            for i in 0..w / 7 {
                let x = x + i * 7;
                im.ell(x as f32 + 3.0, y as f32 - 2.5, 3.0, 2.6, rgb(0xd4c0a0));
                im.rect(x + 2, y - 7, 3, 3, rgb(0xc4ac88));
                im.rect(x + 1, y - 5, 5, 1, rgb(0x8a6a4c))
            }
        }
        ("shop", _) => {
            for i in 0..w / 5 {
                let x = x + i * 5;
                let c = [0xe0c060u32, 0xa8643c, 0xd8d0c0][((i * 2 + k) % 3) as usize];
                im.rect(x, y - 3, 4, 3, rgb(c));
                im.rect(x, y - 6, 4, 2, rgb(c));
                im.rect(x, y - 6, 4, 1, tone(rgb(c), 1.2));
                im.rect(x, y - 3, 4, 1, tone(rgb(c), 1.2))
            }
        }
        ("bread", _) => {
            for i in 0..w / 7 {
                let x = x + i * 7;
                im.ell(x as f32 + 3.0, y as f32 - 2.4, 3.4, 2.5, rgb(0xb87838));
                im.ell(x as f32 + 2.6, y as f32 - 3.2, 2.2, 1.2, rgb(0xe0ac60));
                im.set(x + 3, y - 3, rgb(0x8a5428))
            }
        }
        ("clinic", _) | ("witch", _) => {
            let mut i = x;
            let mut j = k;
            while i + 3 <= x + w {
                let c = [0x8ab4a8u32, 0xb88850, 0x9a5c4c, 0xd8dcc8, 0x7a9450][(hash(j, k, 3) % 5) as usize];
                let h = 4 + (hash(j, k, 4) % 3) as i32;
                im.rect(i, y - h, 3, h, rgb(c));
                im.rect(i, y - h, 1, h, tone(rgb(c), 1.4));
                im.rect(i + 1, y - h - 1, 1, 1, rgb(0x8a6a4c));
                i += 4;
                j += 1
            }
        }
        (_, 0) => {
            for i in 0..w / 6 {
                let x = x + i * 6;
                im.ell(x as f32 + 2.5, y as f32 - 3.0, 2.8, 2.8, rgb([0xe8e0d0u32, 0x9cb8b8][i as usize % 2]));
                im.ell(x as f32 + 2.5, y as f32 - 3.0, 1.5, 1.5, rgb(0xc8bca8))
            }
        }
        (_, 2) => {
            pot(im, x + 1, y, 0xb87050);
            leafy(im, x as f32 + 4.0, y as f32 - 8.0, 3.6, 2.6, 0x5c8c50, k + 2);
            if w > 9 {
                jar(im, x + w - 5, y, 5, 0xc87848)
            }
        }
        _ => books(im, x, y, w, k + 11),
    }
}

/// Everything that `room` can draw. A test goes through them all.
pub const KINDS: &[&str] = &[
    "table",
    "armchair",
    "hearth",
    "bed",
    "cot",
    "bigbed",
    "plant",
    "window",
    "wallclock",
    "calendar",
    "pigeonholes",
    "postcards",
    "scales",
    "parcels",
    "hooks",
    "fivehooks",
    "pans",
    "herbs",
    "wallmap",
    "toolboard",
    "blackboard",
    "netwall",
    "lifering",
    "swords",
    "mirror",
    "sconce",
    "papers",
    "wallshelf",
    "shelf",
    "goods",
    "bookcase",
    "library",
    "breadrack",
    "cabinet",
    "dresser",
    "drawers",
    "nightstand",
    "radio",
    "wardrobe",
    "gclock",
    "sofa",
    "sidetable",
    "chestbox",
    "toybox",
    "crates",
    "sacks",
    "barrel",
    "basket",
    "logs",
    "screen",
    "washstand",
    "bath",
    "piano",
    "desk",
    "kitchen",
    "stove",
    "bigforge",
    "bellows",
    "quench",
    "coalbin",
    "weaponrack",
    "workbench",
    "lumber",
    "sawhorse",
    "spinwheel",
    "milkcans",
    "nestbox",
    "roost",
    "feedbin",
    "waterbutt",
    "stallrail",
    "stablelamp",
    "tack",
    "pitchforks",
    "breadoven",
    "dough",
    "globe",
    "exhibit",
    "pedestal",
    "fossil",
    "ropecoil",
    "fishcrate",
    "shipmodel",
    "lens",
    "easel",
    "cauldron",
    "counter",
    "caseboard",
    "honeyshelf",
    "skep",
    "portrait",
    "rocker",
    "carvings",
    "carving",
    "anatomy",
    "bookpile",
    "banner",
    "chain",
    "specimens",
    "fossilcrate",
    "rosettes",
    "tapestry",
    "shipswheel",
    "boatribs",
    "starchart",
    "scope",
    "oldpick",
    "candles",
    "kidart",
    "squeezebox",
    "oilskin",
    "gullwings",
    "canvases",
    "clocks",
    "oilcans",
    "blooms",
    "lute",
    "cookbooks",
    "frogtank",
    "mat",
    "doorway",
    "lostrack",
    "umbrellas",
    "trunks",
    "tomb",
    "margery",
    "epitaph",
    "porthole",
    "bunk",
    "seachest",
    "privy",
    "washtub",
    "breach",
    "fallenbeam",
    "rothole",
    "sanddrift",
    "puddle",
    "seaweed",
    "upturned",
    "wrecked_bunk",
    "chartpapers",
    "deckpost",
    "hammock",
    "niches",
    "whisperbowl",
    "hearseat",
    "stonebench",
    "hearwall",
];

/// Which piece, and how it should look just now.
struct Ask<'a> {
    kind: &'a str,
    var: u32,
    season: usize,
    f: u8,
    lit: bool,
    style: &'a str,
}
/// What the sky looks like through a window: the pane and its glint.
fn glass(season: usize, lit: bool) -> (u32, u32) {
    if lit {
        (0x262c44, 0x3c4660)
    } else {
        ([0x98d0e8, 0x88c8f0, 0xe8c490, 0xc4d8e4][season], [0xd4f0f8, 0xc8ecfc, 0xf8e4c0, 0xecf4f8][season])
    }
}

/// Draw a piece of furniture, or `None` if it isn't kept here. `f` is one of four frames.
pub fn piece(kind: &str, var: u32, season: usize, f: u8, lit: bool, style: &str) -> Option<Img> {
    let ask = Ask { kind, var, season, f, lit, style };
    suite::draw(&ask)
        .or_else(|| furniture::draw(&ask))
        .or_else(|| byre::draw(&ask))
        .or_else(|| walls::draw(&ask))
        .or_else(|| trades::draw(&ask))
        .or_else(|| vaults::draw(&ask))
        .or_else(|| aboard::draw(&ask))
        .or_else(|| keepsakes::draw(&ask))
        .or_else(|| hearing::draw(&ask))
}
