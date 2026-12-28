//! Everything people keep indoors. Furniture is drawn as boxes with a top you look down on and a front you look at,
//! so a room full of it has some depth.
use crate::canvas::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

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
            | "hooks"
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
    )
}
fn cloth(style: &str) -> u32 {
    match style {
        "inn" => 0xb85850,
        "manor" => 0x5a7c80,
        "witch" => 0x6c7c50,
        "stone" => 0x9a6448,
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
    "hooks",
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
    "breadoven",
    "dough",
    "globe",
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
    "lute",
    "cookbooks",
    "frogtank",
    "mat",
    "doorway",
];

/// Draw a piece of furniture, or `None` if it isn't kept here. `f` is one of four frames.
pub fn piece(kind: &str, var: u32, season: usize, f: u8, lit: bool, style: &str) -> Option<Img> {
    let glass = || {
        if lit {
            (0x262c44u32, 0x3c4660)
        } else {
            ([0x98d0e8, 0x88c8f0, 0xe8c490, 0xc4d8e4][season], [0xd4f0f8, 0xc8ecfc, 0xf8e4c0, 0xecf4f8][season])
        }
    };
    let mut im;
    match kind {
        // one let into an inside wall has its chimney in the thickness of it
        "hearth" => {
            let h = hearth(style, 2, f);
            return Some(if var == 1 {
                let mut im = h.crop(0, 13, h.w, h.h - 13);
                for (x, c) in [(5, 0x6c9088u32), (32, 0xf0e4c8)] {
                    im.rect(x, 0, 3, 2, rgb(c))
                }
                im
            } else {
                h
            });
        }
        "bed" | "cot" => return Some(bed(false, var, if kind == "cot" { "clinic" } else { style })),
        "bigbed" => return Some(bed(true, var, style)),
        "table" if !(lit && style == "inn") => {
            return Some(table((var / 100 % 100) as i32 * 16, (var % 100) as i32 * 16, style, var / 10000))
        }
        "plant" => return Some(plant(var, style)),
        // ---- hung on the wall ----
        "window" => {
            im = Img::new(22, 27);
            let w = match style {
                "witch" | "manor" => 0x7a5a40,
                "clinic" => 0xe0e4e0,
                _ => PALE,
            };
            let (a, b) = glass();
            post(&mut im, 3, 3, 16, 17, w);
            for j in 0..13 {
                for i in 0..12 {
                    im.set(5 + i, 5 + j, if (i + j) % 11 < 3 { rgb(b) } else { rgb(a) })
                }
            }
            im.rect(5, 5, 12, 1, tone(rgb(a), -1.5));
            im.rect(5, 5, 1, 13, tone(rgb(a), -1.0));
            if lit {
                im.set(8, 8, rgb(0xf8f4e0));
                im.set(14, 10, rgb(0xf8f4e0));
                im.set(13, 7, rgb(0xc8d0d8))
            } else {
                im.rect(5, 15, 12, 3, rgb([0x84b468u32, 0x74a858, 0xb8944c, 0xe8f0f4][season]))
            }
            im.rect(10, 5, 2, 13, ramp(w)[2]);
            im.rect(5, 11, 12, 1, ramp(w)[2]);
            bx(&mut im, 2, 19, 18, 2, 2, w);
            let c = ramp(cloth(style));
            for (x, d) in [(1, 1), (16, -1)] {
                for y in 0..16 {
                    let pull = if y > 9 { (y - 9) / 3 } else { 0 };
                    let x = if d > 0 { x } else { x + pull };
                    for i in 0..5 - pull {
                        im.set(x + i, 3 + y, c[[3, 2, 4, 2, 1][i as usize]])
                    }
                }
                im.rect(if d > 0 { x } else { x + 2 }, 13, 3, 1, rgb(0xe8c878))
            }
            im.rect(0, 1, 22, 2, ramp(DARK)[2]);
            im.rect(0, 1, 22, 1, ramp(DARK)[4]);
            for x in 0..22 {
                if im.on(x, 23) || (2..20).contains(&x) {
                    im.set(x, 23, 0x5028_1c18)
                }
            }
            return Some(edged(im));
        }
        "wallclock" => {
            im = Img::new(12, 28);
            post(&mut im, 1, 2, 10, 22, DARK);
            im.ell(6.0, 8.0, 4.0, 4.0, rgb(0xb88c48));
            im.ell(6.0, 8.0, 3.2, 3.2, rgb(0xf4ecd8));
            im.line(6, 8, 6, 6, rgb(0x3a2828));
            im.line(6, 8, 8, 9, rgb(0x3a2828));
            im.rect(3, 14, 6, 8, rgb(0x3a2820));
            im.line(6, 14, 6 + [0, 1, 0, -1][f as usize % 4], 19, rgb(0xd8b060));
            im.ell(6.0 + [0.0, 1.0, 0.0, -1.0][f as usize % 4], 19.5, 1.4, 1.4, rgb(0xe8c468));
            return Some(edged(im));
        }
        "hooks" => {
            im = Img::new(28, 27);
            post(&mut im, 1, 5, 26, 3, OAK);
            for (i, (x, c, h)) in [
                (2, [0x5c7c70u32, 0x7a6450][var as usize % 2], 15),
                (10, 0xb8885c, 12),
                (18, [0xa05448, 0x54788c][var as usize % 2], 16),
            ]
            .into_iter()
            .enumerate()
            {
                let k = ramp(c);
                im.rect(x + 1, 8, 5, 2, k[3]);
                im.rect(x, 9, 7, h, k[2]);
                im.rect(x, 9, 2, h, k[3]);
                im.rect(x + 5, 9, 2, h, k[1]);
                im.rect(x + 3, 11, 1, h - 3, k[1]);
                if i == 1 {
                    im.ell(x as f32 + 3.5, 6.0, 4.0, 1.4, rgb(0xd8b868));
                    im.ell(x as f32 + 3.5, 4.8, 2.2, 1.8, rgb(0xc8a450))
                }
            }
        }
        "pans" => {
            im = Img::new(30, 24);
            im.rect(0, 4, 30, 2, rgb(0x5a4c48));
            im.rect(0, 4, 30, 1, rgb(0x9a8a80));
            for (x, r, c) in [(5, 3.6f32, 0xb87048u32), (14, 4.2, 0x6a6c70), (24, 3.2, 0xb87048)] {
                im.rect(x, 5, 1, 7, rgb(0x4a3c38));
                im.ell(x as f32 + 0.5, 11.0 + r, r, r, rgb(c));
                im.ell(x as f32 + 0.5, 11.0 + r, r - 1.2, r - 1.2, tone(rgb(c), -0.9));
                im.ell(x as f32 - 0.6, 9.8 + r, r - 2.4, r - 2.4, tone(rgb(c), 0.7))
            }
        }
        "herbs" => {
            im = Img::new(28, 24);
            im.rect(0, 3, 28, 1, rgb(0x9a7a50));
            for (i, x) in [3, 9, 15, 21, 25].into_iter().enumerate() {
                let c = [0x7a9450u32, 0xb0885c, 0x8a9c70, 0xc07858, 0x6c8a4c][(i + var as usize) % 5];
                let r = ramp(c);
                im.rect(x, 3, 1, 4, rgb(0xd8c8a0));
                for k in 0..6 {
                    let w = 1 + k / 2;
                    im.rect(x - w / 2 - 1 + 1, 7 + k * 2, w + 1, 2, r[1 + (k as usize + i) % 3])
                }
                im.set(x, 8, r[4])
            }
            return Some(im);
        }
        "wallmap" => {
            im = Img::new(30, 25);
            im.rect(1, 3, 28, 19, rgb(0xe4d4ac));
            im.rect(1, 21, 28, 1, rgb(0xb09868));
            for x in [0, 28] {
                post(&mut im, x, 2, 2, 21, DARK)
            }
            im.poly(&[(4.0, 6.0), (16.0, 5.0), (20.0, 12.0), (12.0, 19.0), (5.0, 15.0)], rgb(0xa8b080));
            im.poly(&[(16.0, 5.0), (27.0, 5.0), (27.0, 20.0), (12.0, 19.0), (20.0, 12.0)], rgb(0x98b8b8));
            im.line(7, 8, 11, 15, rgb(0x8a6a4c));
            im.line(11, 15, 15, 13, rgb(0x8a6a4c));
            im.rect(14, 12, 2, 2, rgb(0xb84c40));
            im.line(22, 9, 24, 9, rgb(0xf0f4f0));
            im.line(20, 15, 23, 15, rgb(0xf0f4f0))
        }
        "toolboard" => {
            im = Img::new(30, 25);
            im.rect(1, 3, 28, 19, ramp(OAK)[2]);
            for x in [8, 15, 22] {
                im.rect(x, 3, 1, 19, ramp(OAK)[1])
            }
            im.rect(1, 3, 28, 1, ramp(OAK)[4]);
            let s = rgb(0xb8bcc0);
            let d = rgb(0x6a5040);
            im.rect(4, 6, 2, 10, d);
            im.rect(2, 5, 6, 3, s);
            im.poly(&[(10.0, 7.0), (20.0, 9.0), (20.0, 12.0), (10.0, 11.0)], s);
            im.rect(9, 6, 3, 5, d);
            im.rect(12, 14, 8, 2, d);
            im.rect(19, 13, 3, 4, s);
            im.rect(25, 5, 2, 7, s);
            im.rect(24, 12, 4, 5, d);
            im.ell(4.5, 19.0, 1.8, 1.8, s)
        }
        "blackboard" => {
            im = Img::new(48, 28);
            im.rect(0, 1, 48, 24, ramp(OAK)[2]);
            im.rect(0, 1, 48, 1, ramp(OAK)[4]);
            im.rect(2, 3, 44, 19, rgb(0x34483c));
            im.rect(2, 3, 44, 1, rgb(0x243028));
            let k = rgb(0xdce4d8);
            for (y, l) in [(6, [6, 4, 7]), (10, [4, 8, 3])] {
                let mut x = 5;
                for w in l {
                    im.rect(x, y, w, 1, k);
                    im.set(x + 1, y - 1, k);
                    x += w + 2
                }
            }
            im.rect(31, 6, 10, 1, k);
            im.rect(31, 6, 1, 9, k);
            im.line(31, 14, 40, 7, rgb(0xe8c878));
            im.ell(12.0, 16.5, 3.0, 3.0, k);
            im.ell(12.0, 16.5, 2.0, 2.0, rgb(0x34483c));
            im.line(15, 17, 20, 14, k);
            bx(&mut im, 1, 22, 46, 2, 2, PALE);
            im.rect(8, 22, 4, 1, rgb(0xf8f4ec));
            im.rect(30, 21, 5, 2, rgb(0xa86850))
        }
        "netwall" => {
            im = Img::new(32, 26);
            let r = rgb(0xb8a078);
            for i in 0..8 {
                im.line(i * 4, 3 + (i - 4).abs() / 2, i * 4 + 4, 10 + i % 2, r);
                for k in 0..4 {
                    let y = 4 + k * 5;
                    let s = ((i as f32 / 7.0 * PI).sin() * 5.0) as i32;
                    im.line(i * 4, y + s, i * 4 + 4, y + s + 3, r);
                    im.line(i * 4 + 4, y + s, i * 4, y + s + 3, r)
                }
            }
            for (x, y, c) in [(3, 6, 0xc86848u32), (11, 9, 0xe0c070), (20, 9, 0x5c8c94), (28, 6, 0xc86848)] {
                im.ball(x as f32, y as f32, 2.4, 2.4, c)
            }
            return Some(im);
        }
        "lifering" => {
            im = Img::new(18, 25);
            im.ell(9.0, 12.0, 7.5, 7.5, rgb(0xf0e8d8));
            for a in 0..4 {
                let a = a as f32 * FRAC_PI_2 + FRAC_PI_4;
                im.ell(9.0 + a.cos() * 5.6, 12.0 + a.sin() * 5.6, 2.3, 2.3, rgb(0xc05c48))
            }
            im.ell(9.0, 12.0, 3.4, 3.4, 0);
            im.ell_with(9.0, 12.0, 7.5, 7.5, |_, _, _, _| 0);
            for y in 0..25 {
                for x in 0..18 {
                    let (dx, dy) = (x as f32 + 0.5 - 9.0, y as f32 + 0.5 - 12.0);
                    let d = (dx * dx + dy * dy).sqrt();
                    if (3.6..7.6).contains(&d) {
                        let red = (dx.abs() - dy.abs()).abs() < 3.0;
                        let l = if d < 4.6 || dy > 3.0 {
                            -0.7
                        } else if dy < -2.0 {
                            0.6
                        } else {
                            0.0
                        };
                        im.set(x, y, tone(rgb(if red { 0xc05c48 } else { 0xece0cc }), l))
                    } else {
                        im.set(x, y, 0)
                    }
                }
            }
        }
        "swords" => {
            im = Img::new(30, 26);
            im.rect(4, 4, 22, 17, ramp(DARK)[2]);
            im.rect(4, 4, 22, 1, ramp(DARK)[4]);
            im.rect(4, 20, 22, 1, ramp(DARK)[0]);
            let s = rgb(0xc4ccd0);
            for (a, b) in [((3, 21), (25, 4)), ((27, 21), (5, 4))] {
                im.thick(a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32, 1.0, s);
                im.line(a.0, a.1, b.0, b.1, rgb(0xeef2f4));
                let u = if b.0 > a.0 { 1 } else { -1 };
                im.thick(a.0 as f32, a.1 as f32, (a.0 + u * 3) as f32, a.1 as f32 - 2.4, 1.0, rgb(0x6a4630));
                im.line(a.0 + u * 3, a.1 - 5, a.0 + u * 6, a.1 - 1, rgb(0xd0a850))
            }
            im.ell(15.0, 12.5, 5.0, 5.4, rgb(0x5c6c64));
            im.ell(15.0, 12.5, 3.8, 4.2, rgb(0x7a9084));
            im.ell(15.0, 12.0, 1.6, 1.6, rgb(0xd0a850))
        }
        "mirror" => {
            im = Img::new(14, 26);
            im.ell(7.0, 12.0, 6.0, 8.5, rgb(0xb08c4c));
            im.ell(6.6, 11.4, 5.4, 7.8, rgb(0xd8b468));
            im.ell(7.0, 12.0, 4.4, 6.9, rgb(0xacc8c8));
            im.thick(5.0, 14.0, 9.0, 8.0, 0.8, rgb(0xe4f0f0));
            im.set(9, 13, rgb(0xe4f0f0))
        }
        "sconce" => {
            im = Img::new(12, 24);
            im.rect(5, 9, 2, 9, rgb(0xb08848));
            im.ell(6.0, 17.0, 2.4, 2.4, rgb(0x8a6838));
            im.rect(3, 9, 6, 1, rgb(0xd8b060));
            im.poly(&[(4.0, 2.0), (8.0, 2.0), (10.0, 9.0), (2.0, 9.0)], rgb(0xf8e4b0));
            im.rect(4, 3, 2, 5, rgb(0xfffaf0))
        }
        "papers" | "innboard" => {
            im = Img::new(24, 24);
            im.rect(1, 3, 22, 17, ramp(OAK)[1]);
            im.rect(2, 4, 20, 15, rgb(0xc09a68));
            for (x, y, w, h, c) in [
                (3, 5, 6, 7, 0xf4ead4u32),
                (10, 6, 5, 6, 0xe8dcb8),
                (16, 5, 5, 8, 0xf4ead4),
                (5, 13, 7, 5, 0xe4d0a8),
                (14, 14, 6, 4, 0xf4ead4),
            ] {
                im.rect(x, y, w, h, rgb(c));
                im.rect(x, y + h, w, 1, rgb(0x8a6a48));
                for k in 0..h / 2 - 1 {
                    im.rect(x + 1, y + 2 + k * 2, w - 2, 1, rgb(0xb0a08c))
                }
                im.set(x + w / 2, y, rgb(0xb84c40))
            }
        }
        "wallshelf" => {
            im = Img::new(18, 26);
            for k in 0..2 {
                let y = 12 + k * 11;
                stock(&mut im, 2, y, 14, style, (var as i32 + k * 3) % 4);
                im.rect(0, y, 18, 2, ramp(OAK)[4]);
                im.rect(0, y + 2, 18, 1, ramp(OAK)[1]);
                for x in [2, 14] {
                    im.rect(x, y + 3, 2, 1, ramp(DARK)[1])
                }
                im.rect(1, y + 3, 16, 1, 0x4028_1c18)
            }
            return Some(edged(im));
        }
        // ---- stood against the wall, or out on the floor ----
        "shelf" | "goods" | "bookcase" | "library" | "breadrack" | "cabinet" => {
            let ww = match kind {
                "library" | "breadrack" | "goods" => 34,
                _ => 18,
            };
            im = Img::new(ww, 38);
            let c = match style {
                "clinic" => 0xc8d0cc,
                "shop" => OAK,
                "manor" | "museum" => DARK,
                "witch" => 0x6a5040,
                _ => 0x96683f,
            };
            let r = ramp(c);
            bx(&mut im, 0, 1, ww, 4, 32, c);
            im.rect(2, 7, ww - 4, 28, rgb(0x3e2a24));
            im.rect(2, 7, ww - 4, 1, rgb(0x2a1c1a));
            im.rect(2, 7, 1, 28, rgb(0x2a1c1a));
            if ww > 20 {
                im.rect(ww / 2 - 1, 7, 2, 28, r[2]);
                im.rect(ww / 2 - 1, 7, 1, 28, r[3])
            }
            for k in 0..3 {
                let y = 15 + k * 9;
                for s in 0..if ww > 20 { 2 } else { 1 } {
                    let x = 3 + s * 16;
                    let w = if ww > 20 { 12 } else { 12 };
                    let q = var as i32 * 3 + k * 5 + s * 7;
                    match kind {
                        "bookcase" | "library" => books(&mut im, x, y, w, q),
                        "breadrack" => stock(&mut im, x, y, w, "bread", q),
                        "cabinet" => stock(&mut im, x, y, w, "clinic", q),
                        _ => stock(&mut im, x, y, w, style, q),
                    }
                }
                im.rect(2, y, ww - 4, 1, r[4]);
                im.rect(2, y + 1, ww - 4, 1, r[1])
            }
            // something on top
            match hash(var as i32, 4, 8) % 4 {
                0 => {
                    im.rect(4, 0, 7, 3, rgb(0xa86850));
                    im.rect(4, 0, 7, 1, rgb(0xd89878))
                }
                1 => im.rect(5, 0, 6, 3, rgb(0xc8b088)),
                _ => {}
            }
            if kind == "cabinet" {
                im.rect(ww / 2, 7, 1, 28, r[3]);
                for y in 8..34 {
                    if y % 9 != 6 {
                        for x in [3 + y % 5, 11 + y % 5] {
                            let q = im.get(x, y);
                            im.set(x, y, mix(q, rgb(0xe8f4f4), 0.4))
                        }
                    }
                }
            }
        }
        "dresser" => {
            im = Img::new(34, 35);
            let c = if style == "manor" { DARK } else { OAK };
            bx(&mut im, 0, 15, 34, 6, 13, c);
            for k in 0..2 {
                panel(&mut im, 2 + k * 15, 23, 15, 4, c, Some((7, 1)));
                panel(&mut im, 2 + k * 15, 27, 15, 6, c, Some((if k == 0 { 12 } else { 2 }, 2)))
            }
            im.rect(2, 1, 30, 15, ramp(c)[1]);
            im.rect(3, 3, 28, 12, tone(rgb(c), -1.6));
            bx(&mut im, 0, 0, 34, 2, 1, c);
            for i in 0..4 {
                let x = 5 + i * 7;
                let q = [0xe8e0d0u32, 0x9cb8b8, 0xe8e0d0, 0xc89070][i as usize % 4];
                im.ell(x as f32 + 1.5, 8.5, 3.0, 3.0, rgb(q));
                im.ell(x as f32 + 1.5, 8.5, 1.6, 1.6, tone(rgb(q), -0.8));
                im.set(x, 7, rgb(0xffffff))
            }
            im.rect(3, 12, 28, 1, ramp(c)[4]);
            for x in [1, 31] {
                im.rect(x, 2, 2, 13, ramp(c)[2])
            }
            pot(&mut im, 4, 20, 0x6c9088);
            im.rect(16, 16, 8, 3, rgb(0xc08848));
            im.rect(16, 16, 8, 1, rgb(0xe0b070));
            im.ell(29.0, 18.0, 2.0, 2.0, rgb(0xc85040))
        }
        "drawers" => {
            im = Img::new(20, 30);
            let c = if style == "manor" { DARK } else { OAK };
            bx(&mut im, 0, 8, 20, 6, 15, c);
            for k in 0..2 {
                panel(&mut im, 2, 16 + k * 6, 16, 5, c, Some((4, 2)));
                im.set(13, 18 + k * 6, rgb(0xecc870))
            }
            match var % 3 {
                0 => {
                    im.rect(3, 4, 6, 8, rgb(0xb08c4c));
                    im.rect(4, 5, 4, 5, rgb(0xd8c8b0));
                    im.rect(12, 9, 5, 3, rgb(0xa86850))
                }
                1 => {
                    pot(&mut im, 3, 12, 0xc8b490);
                    leafy(&mut im, 6.0, 4.0, 4.5, 3.5, 0x6c9450, 5);
                    im.rect(13, 8, 4, 4, rgb(0x5c808c));
                    im.rect(13, 8, 4, 1, rgb(0x8cb0b8))
                }
                _ => {
                    im.rect(4, 9, 9, 2, rgb(0x5c808c));
                    im.rect(4, 7, 8, 2, rgb(0xb86850));
                    im.rect(15, 6, 2, 6, rgb(0xf0e4c8));
                    im.set(15, 5, rgb(0xf8c050))
                }
            }
        }
        "nightstand" => {
            im = Img::new(16, 36);
            bx(&mut im, 1, 18, 14, 5, 12, if style == "manor" { DARK } else { OAK });
            panel(&mut im, 3, 25, 10, 5, OAK, Some((5, 2)));
            im.rect(7, 13, 2, 8, rgb(0xb08848));
            im.ell(8.0, 20.5, 3.0, 1.2, rgb(0x94682c));
            im.poly(&[(5.0, 3.0), (11.0, 3.0), (14.0, 13.0), (2.0, 13.0)], rgb(0xf8e4b0));
            im.rect(5, 4, 3, 8, rgb(0xfffaf0));
            im.rect(2, 12, 12, 1, rgb(0xc89858))
        }
        "wardrobe" => {
            im = Img::new(26, 44);
            let c = match var % 3 {
                0 => 0x96683f,
                1 => DARK,
                _ => 0xb08858,
            };
            bx(&mut im, 0, 1, 26, 5, 36, c);
            im.rect(0, 40, 26, 3, ramp(c)[1]);
            for k in 0..2 {
                panel(&mut im, 2 + k * 11, 9, 11, 21, c, Some((if k == 0 { 9 } else { 1 }, 12)))
            }
            panel(&mut im, 2, 31, 22, 8, c, Some((6, 3)));
            im.set(17, 34, rgb(0xecc870));
            for y in 13..26 {
                im.set(18 + (26 - y) / 5, y, tone(rgb(c), 1.4))
            }
            im.rect(5, 0, 11, 3, rgb(0xa87850));
            im.rect(5, 0, 11, 1, rgb(0xd0a878));
            im.rect(10, 0, 1, 3, rgb(0x5a3c2c))
        }
        "gclock" => {
            im = Img::new(16, 46);
            bx(&mut im, 1, 1, 14, 3, 13, DARK);
            im.ell(8.0, 10.0, 4.6, 4.6, rgb(0xb88c48));
            im.ell(8.0, 10.0, 3.8, 3.8, rgb(0xf4ecd8));
            im.line(8, 10, 8, 7, rgb(0x3a2828));
            im.line(8, 10, 10, 11, rgb(0x3a2828));
            post(&mut im, 3, 17, 10, 21, DARK);
            im.rect(5, 19, 6, 17, rgb(0x32221c));
            let s = [0, 1, 0, -1][f as usize % 4];
            im.line(8, 19, 8 + s, 30, rgb(0xd8b060));
            im.ell(8.0 + s as f32, 31.0, 2.0, 2.0, rgb(0xe8c468));
            bx(&mut im, 1, 37, 14, 2, 6, DARK)
        }
        "sofa" => {
            im = Img::new(36, 30);
            let c = ramp(cloth(style));
            im.rect(3, 2, 30, 14, c[2]);
            im.rect(3, 1, 30, 3, c[4]);
            im.rect(3, 4, 30, 1, c[3]);
            im.rect(18, 4, 1, 12, c[1]);
            im.rect(4, 14, 28, 7, c[3]);
            im.rect(4, 14, 28, 2, c[4]);
            im.rect(4, 20, 28, 5, c[2]);
            im.rect(4, 20, 28, 1, c[1]);
            im.rect(18, 14, 1, 7, c[1]);
            for x in [0, 30] {
                im.rect(x, 9, 6, 16, c[2]);
                im.rect(x, 8, 6, 4, c[4]);
                im.rect(x, 12, 6, 1, c[1]);
                im.rect(x + 5, 12, 1, 13, c[1])
            }
            for x in [2, 31] {
                im.rect(x, 25, 3, 4, ramp(DARK)[1])
            }
            im.rect(7, 8, 8, 7, rgb(0xe8d4a4));
            im.rect(7, 14, 8, 1, rgb(0xb09868));
            im.rect(9, 10, 4, 3, c[2])
        }
        "armchair" if style != "inn" => {
            im = Img::new(24, 29);
            let c = ramp(if var >= 3 { 0x7c8c64 } else { cloth(style) });
            match var {
                1 | 2 => {
                    im.rect(1, 2, 6, 22, c[2]);
                    im.rect(1, 1, 6, 3, c[4]);
                    im.rect(1, 4, 1, 20, c[3]);
                    im.rect(6, 13, 15, 6, c[3]);
                    im.rect(6, 13, 15, 1, c[4]);
                    im.rect(6, 19, 15, 6, c[2]);
                    im.rect(8, 9, 13, 4, c[3]);
                    im.rect(8, 9, 13, 1, c[4]);
                    im.rect(6, 19, 15, 1, c[1]);
                    for x in [2, 17] {
                        im.rect(x, 25, 3, 3, ramp(DARK)[1])
                    }
                    if var == 2 {
                        im = im.flip()
                    }
                }
                _ => {
                    im.rect(3, 2, 18, 13, c[2]);
                    im.rect(3, 1, 18, 3, c[4]);
                    im.rect(5, 13, 14, 6, c[3]);
                    im.rect(5, 13, 14, 1, c[4]);
                    im.rect(5, 19, 14, 6, c[2]);
                    im.rect(5, 19, 14, 1, c[1]);
                    for x in [0, 18] {
                        im.rect(x, 9, 6, 16, c[2]);
                        im.rect(x, 8, 6, 4, c[4]);
                        im.rect(x + 5, 12, 1, 13, c[1]);
                        im.rect(x + 1, 25, 3, 3, ramp(DARK)[1])
                    }
                }
            }
        }
        "sidetable" => {
            im = Img::new(18, 28);
            im.rect(8, 14, 2, 11, ramp(DARK)[2]);
            im.ell(9.0, 25.0, 4.5, 1.6, ramp(DARK)[1]);
            im.ell(9.0, 14.0, 7.5, 3.8, ramp(OAK)[1]);
            im.ell(9.0, 12.5, 7.5, 3.6, ramp(OAK)[3]);
            im.ell(9.0, 12.2, 6.0, 2.6, rgb(0xf0e4cc));
            match var % 3 {
                0 => {
                    im.ell(7.0, 10.5, 3.0, 2.6, rgb(0x6c9088));
                    im.rect(10, 9, 2, 1, rgb(0x6c9088));
                    im.ell(6.4, 9.6, 1.6, 1.1, rgb(0x9cbcb4));
                    im.rect(12, 11, 3, 2, rgb(0xf8f4ec))
                }
                1 => {
                    pot(&mut im, 6, 13, 0xc8b490);
                    for (x, y, c) in [(6, 4, 0xd88868u32), (9, 2, 0xe8c868), (12, 4, 0xe8dcc8)] {
                        im.line(9, 7, x, y, rgb(0x5c8a50));
                        im.ell(x as f32, y as f32, 1.7, 1.5, rgb(c))
                    }
                }
                _ => {
                    im.rect(5, 9, 7, 3, rgb(0xa85c4c));
                    im.rect(5, 9, 7, 1, rgb(0xe8dcc4));
                    im.rect(6, 7, 6, 2, rgb(0x54788c))
                }
            }
        }
        "chestbox" | "toybox" => {
            im = Img::new(22, 26);
            let c = if kind == "toybox" { 0x8aa078 } else { 0x96683f };
            if kind == "toybox" {
                im.ball(7.0, 7.0, 3.4, 3.4, 0xb8885c);
                im.ell(4.6, 4.2, 1.4, 1.4, rgb(0xb8885c));
                im.ell(9.4, 4.2, 1.4, 1.4, rgb(0xb8885c));
                im.set(6, 7, rgb(0x3a2828));
                im.set(8, 7, rgb(0x3a2828));
                im.ball(15.0, 8.0, 3.0, 3.0, 0xc86848);
                im.rect(12, 8, 6, 1, rgb(0xf0e4c8))
            }
            bx(&mut im, 0, 9, 22, 5, 11, c);
            for x in [3, 17] {
                im.rect(x, 9, 2, 16, tone(rgb(c), -1.3));
                im.rect(x, 9, 2, 1, tone(rgb(c), 0.6))
            }
            if kind == "chestbox" {
                im.rect(9, 15, 4, 4, rgb(0xd0a850));
                im.rect(10, 17, 2, 1, rgb(0x4a3428))
            } else {
                im.ell(11.0, 19.0, 2.2, 2.2, rgb(0xe8c868))
            }
        }
        "crates" => {
            im = Img::new(20, 24);
            bx(&mut im, 0, 6, 20, 7, 10, 0xb88a58);
            im.rect(1, 7, 18, 5, rgb(0x3e2a20));
            im.rect(1, 17, 18, 1, ramp(0xb88a58)[0]);
            for x in [1, 17] {
                im.rect(x, 13, 2, 10, ramp(0xb88a58)[4])
            }
            let (a, b, l) = [
                (0xc04c40u32, 0xd8a040u32, 0),
                (0x8ab060, 0x6a9448, 1),
                (0xe08838, 0xd87828, 2),
                (0xc8a878, 0xb89060, 0),
                (0xb05878, 0x8a4460, 2),
            ][var as usize % 5];
            for i in 0..9 {
                let (x, y) = (3.5 + (i % 5) as f32 * 3.3, 9.5 - (i / 5) as f32 * 2.6 + (i % 2) as f32 * 0.6);
                im.ball(x + (i / 5) as f32 * 1.6, y, 2.3, 2.2, if i % 3 == 0 { b } else { a });
                if l == 2 {
                    im.line(x as i32, y as i32 - 2, x as i32 + 1, y as i32 - 5, rgb(0x5c8a48))
                }
            }
        }
        "sacks" => {
            im = Img::new(26, 28);
            for (x, y, c) in [(1, 1, 0xd0bc94u32), (12, 3, 0xc4ac84), (6, 9, 0xe0d0ac)] {
                let mut b = Img::new(15, 19);
                let r = ramp(c);
                for q in 5..18 {
                    let u = (q as f32 - 12.5) / 7.5;
                    let hw = (6.2 * (1.0 - u * u * 0.55)) as i32;
                    b.rect(7 - hw, q, hw * 2 + 1, 1, r[2]);
                    b.rect(7 - hw, q, 2 + hw / 2, 1, r[3]);
                    b.rect(7 + hw - 1, q, 2, 1, r[1])
                }
                b.rect(4, 2, 7, 3, r[3]);
                b.rect(4, 2, 7, 1, r[4]);
                b.rect(5, 3, 5, 1, r[1]);
                b.rect(5, 5, 5, 1, rgb(0x8a5c3c));
                b.rect(5, 10, 5, 4, r[1]);
                b.rect(6, 11, 3, 2, r[4]);
                b.outline();
                im.blit(&b, x - 1, y - 1)
            }
            return Some(im);
        }
        "barrel" => {
            im = Img::new(20, 30);
            let r = ramp(0xa0703f);
            for y in 0..22 {
                let u = (y as f32 - 11.0) / 11.0;
                let hw = 7.0 + (1.0 - u * u) * 1.9;
                for x in 0..20 {
                    let d = (x as f32 + 0.5 - 10.0) / hw;
                    if d.abs() <= 1.0 {
                        let foot = ((1.0 - d * d).max(0.0).sqrt() * 2.6) as i32;
                        if y + foot > 23 {
                            continue;
                        }
                        let l = if d < -0.75 {
                            2
                        } else if d < -0.1 {
                            3
                        } else if d < 0.55 {
                            2
                        } else {
                            1
                        };
                        im.set(x, 4 + y + foot, if (x + 1) % 4 == 0 { r[l - 1] } else { r[l] });
                        if matches!(y, 3 | 4 | 16 | 17) {
                            im.set(x, 4 + y + foot, tone(rgb(0x7a7c80), if y % 2 == 1 { 0.9 } else { 0.0 } - d * 0.9))
                        }
                    }
                }
            }
            if var % 3 == 0 {
                im.ell(10.0, 4.5, 7.4, 3.0, r[4]);
                im.ell(10.0, 4.8, 6.2, 2.2, rgb(0x4a2e22));
                for (x, c) in [(6.0, 0xc04c40u32), (10.0, 0xc85848), (14.0, 0xd8a040), (8.0, 0xd0604c), (12.0, 0xb84438)] {
                    im.ball(x, 3.6 + (x as i32 % 4) as f32 * 0.3, 2.2, 1.9, c)
                }
            } else {
                im.ell(10.0, 4.5, 7.4, 3.0, r[4]);
                im.ell(10.0, 4.8, 6.4, 2.3, r[3]);
                im.rect(5, 4, 10, 1, r[2]);
                im.rect(6, 6, 8, 1, r[2])
            }
        }
        "basket" => {
            im = Img::new(20, 22);
            let r = ramp(0xb8905c);
            match var % 3 {
                0 => {
                    for (x, c) in [(6.0, 0xb86850u32), (10.0, 0xe4d6b8), (14.0, 0x5c808c), (8.0, 0xd0a850), (12.0, 0x7c9464)] {
                        im.ball(x, 8.0 + (x as i32 % 4) as f32, 3.0, 2.8, c)
                    }
                }
                1 => {
                    for (x, c) in [(5, 0xe8e0d0u32), (10, 0x9cb8b8), (13, 0xc89070)] {
                        im.rect(x, 6, 5, 5, rgb(c));
                        im.rect(x, 6, 5, 1, tone(rgb(c), 1.0))
                    }
                }
                _ => {
                    for i in 0..4 {
                        im.thick(4.0 + i as f32 * 3.0, 10.0, 7.0 + i as f32 * 3.0, 5.0, 1.2, rgb([0x8a6040u32, 0xa87850][i % 2]))
                    }
                }
            }
            for y in 0..10 {
                let i = y / 5;
                for x in 2 + i..18 - i {
                    im.set(x, 10 + y, r[if (x / 2 + y / 2) % 2 == 0 { 3 } else { 1 }])
                }
            }
            im.rect(1, 9, 18, 2, r[4]);
            im.rect(1, 11, 18, 1, r[0])
        }
        "logs" => {
            im = Img::new(24, 24);
            im.rect(1, 9, 2, 14, rgb(0x3c383c));
            im.rect(21, 9, 2, 14, rgb(0x3c383c));
            im.rect(1, 22, 22, 1, rgb(0x3c383c));
            for (y, n) in [(19, 4), (14, 3), (9, 2)] {
                for i in 0..n {
                    let x = 12.0 - n as f32 * 2.5 + 2.5 + i as f32 * 5.0;
                    im.ell(x, y as f32, 2.8, 2.6, rgb(0x5e4230));
                    im.ell(x, y as f32, 2.0, 1.8, rgb(0xd0a878));
                    im.ell(x, y as f32, 0.9, 0.8, rgb(0xa87c50))
                }
            }
        }
        "screen" => {
            im = Img::new(34, 38);
            let c = cloth(style);
            for k in 0..3 {
                let x = 1 + k * 11;
                let l = [0.3, -0.5, 0.1][k as usize];
                let y = [0, 2, 0][k as usize];
                im.rect(x, 2 + y, 10, 34 - y, ramp(PALE)[2]);
                im.rect(x, 2 + y, 1, 34 - y, ramp(PALE)[4]);
                im.rect(x + 2, 5 + y, 7, 26 - y, tone(rgb(0xe8e4d8), l));
                im.line(x + 5, 28, x + 4, 12 + y, rgb(0x7a9464));
                for j in 0..4 {
                    im.ell(
                        x as f32 + 4.0 + (j % 2) as f32 * 2.5,
                        12.0 + y as f32 + j as f32 * 4.0,
                        1.5,
                        1.0,
                        rgb(if j % 3 == 0 { c } else { 0x7a9464 }),
                    )
                }
            }
        }
        "washstand" => {
            im = Img::new(20, 32);
            bx(&mut im, 0, 12, 20, 6, 13, PALE);
            panel(&mut im, 2, 20, 8, 10, PALE, Some((6, 4)));
            panel(&mut im, 10, 20, 8, 10, PALE, Some((1, 4)));
            im.ell(8.0, 14.5, 6.0, 2.8, rgb(0xb8c4c0));
            im.ell(8.0, 13.8, 6.0, 2.6, rgb(0xf4f4ec));
            im.ell(8.0, 14.0, 4.4, 1.6, rgb(0x9cc4cc));
            im.rect(14, 6, 4, 8, rgb(0xf0ece0));
            im.rect(14, 6, 1, 8, rgb(0xffffff));
            im.rect(18, 8, 1, 4, rgb(0xd8d4c8));
            im.rect(13, 5, 6, 1, rgb(0x6c9088))
        }
        "bath" => {
            im = Img::new(36, 28);
            im.ell(18.0, 17.0, 17.0, 8.5, rgb(0xb0bcb8));
            im.ell(18.0, 14.0, 17.0, 8.5, rgb(0xd8e0dc));
            im.ell(18.0, 10.5, 17.0, 7.4, rgb(0xf8f8f0));
            im.ell(18.0, 11.0, 14.4, 5.4, rgb(0x8ab4c0));
            for (x, y) in [(12.0, 9.0), (17.0, 11.0), (22.0, 9.5), (15.0, 12.5), (25.0, 12.0)] {
                im.ell(x, y, 2.8, 1.8, rgb(0xf4fafa))
            }
            for x in [7, 26] {
                im.rect(x, 24, 3, 3, rgb(0xb88c48))
            }
            im.rect(30, 1, 2, 8, rgb(0xb88c48));
            im.rect(26, 1, 6, 2, rgb(0xd8b060))
        }
        "piano" => {
            im = Img::new(46, 38);
            bx(&mut im, 0, 2, 46, 5, 17, 0x6a4630);
            panel(&mut im, 4, 9, 38, 11, 0x6a4630, None);
            im.rect(17, 7, 12, 9, rgb(0xf4ead4));
            im.rect(23, 7, 1, 9, rgb(0xc8b898));
            for y in [9, 11, 13] {
                im.rect(18, y, 4, 1, rgb(0x8a7a70));
                im.rect(25, y, 3, 1, rgb(0x8a7a70))
            }
            bx(&mut im, 0, 22, 46, 5, 3, 0x7a5238);
            im.rect(3, 22, 40, 4, rgb(0xf8f4e8));
            for x in 3..43 {
                if x % 3 == 0 {
                    im.rect(x, 22, 1, 4, rgb(0xb8b0a4))
                }
            }
            for x in (4..42).step_by(3) {
                if x % 7 != 0 {
                    im.rect(x, 22, 2, 2, rgb(0x2c2424))
                }
            }
            im.rect(2, 30, 42, 6, ramp(0x6a4630)[1]);
            for x in [1, 42] {
                im.rect(x, 30, 3, 7, ramp(0x6a4630)[3])
            }
            for x in [6, 38] {
                im.rect(x, 0, 2, 4, rgb(0xf0e4c8))
            }
        }
        "desk" => {
            im = Img::new(34, 32);
            let c = if matches!(style, "manor" | "museum") { DARK } else { OAK };
            bx(&mut im, 0, 9, 34, 8, 4, c);
            for x in [1, 23] {
                bx(&mut im, x, 21, 10, 1, 9, c);
                panel(&mut im, x + 1, 23, 8, 3, c, Some((4, 1)));
                panel(&mut im, x + 1, 26, 8, 4, c, Some((4, 1)))
            }
            im.rect(11, 21, 12, 4, rgb(0x2e201c));
            im.poly(&[(10.0, 11.0), (17.0, 11.0), (16.0, 15.5), (9.0, 15.5)], rgb(0xf8f0dc));
            im.poly(&[(18.0, 11.0), (22.0, 11.0), (22.0, 15.5), (17.0, 15.5)], rgb(0xe8dcc0));
            for y in [12, 14] {
                im.rect(11, y, 4, 1, rgb(0xa89c90))
            }
            im.rect(26, 10, 3, 4, rgb(0x34404c));
            im.line(28, 10, 31, 3, rgb(0xe8e4d8));
            im.line(29, 10, 32, 4, rgb(0xb8b0a4));
            match var % 3 {
                0 => {
                    for (k, c) in [0xa85c4cu32, 0x54788c, 0x7c9464].into_iter().enumerate() {
                        im.rect(1, 12 - k as i32 * 3, 7, 3, rgb(c));
                        im.rect(1, 12 - k as i32 * 3, 7, 1, tone(rgb(c), 1.1))
                    }
                }
                1 => {
                    im.rect(3, 7, 2, 7, rgb(0xb08848));
                    im.poly(&[(2.0, 1.0), (6.0, 1.0), (8.0, 8.0), (0.0, 8.0)], rgb(0xf8e4b0))
                }
                _ => {
                    im.ell(4.0, 6.0, 3.6, 3.6, rgb(0x6c98a0));
                    im.ell(3.4, 5.4, 1.8, 1.4, rgb(0x8aa878));
                    im.rect(3, 9, 2, 4, rgb(0xb08848));
                    im.rect(1, 13, 6, 1, rgb(0x8a6838))
                }
            }
        }
        "kitchen" => {
            im = Img::new(16, 36);
            bx(&mut im, 0, 12, 16, 8, 16, PALE);
            im.rect(0, 12, 16, 7, rgb(0xd8d4c8));
            im.rect(0, 12, 16, 1, rgb(0xb0aca0));
            im.rect(0, 19, 16, 2, rgb(0xf0ece0));
            im.rect(0, 21, 16, 1, ramp(PALE)[0]);
            panel(&mut im, 1, 23, 14, 4, PALE, Some((7, 1)));
            panel(&mut im, 1, 27, 14, 8, PALE, Some((if var % 2 == 0 { 11 } else { 2 }, 3)));
            match var % 4 {
                0 => {
                    im.rect(2, 13, 12, 5, rgb(0x8a9498));
                    im.rect(3, 14, 10, 3, rgb(0x9cc4cc));
                    im.rect(7, 7, 2, 6, rgb(0xb8bcb8));
                    im.rect(7, 7, 4, 1, rgb(0xd8dcd8))
                }
                1 => {
                    im.rect(2, 14, 11, 4, rgb(0xb07c48));
                    im.rect(2, 14, 11, 1, rgb(0xd0a070));
                    im.ball(5.0, 14.0, 2.2, 1.8, 0xd87838);
                    im.ball(9.0, 14.0, 1.9, 1.7, 0xc04c40);
                    im.line(11, 16, 14, 13, rgb(0xd8dce0))
                }
                2 => {
                    for (x, c, h) in [(1, 0xc87848u32, 7), (6, 0xe4d6b8, 6), (11, 0x8aa04c, 5)] {
                        jar(&mut im, x, 17, h, c)
                    }
                }
                _ => {
                    im.rect(2, 9, 12, 8, rgb(0xc89058));
                    im.rect(2, 9, 12, 3, rgb(0xe0b078));
                    im.rect(6, 13, 4, 1, rgb(0x6a4630))
                }
            }
            im.rect(0, 12, 1, 24, rgb(0x6a4c34));
            im.rect(15, 12, 1, 24, rgb(0x6a4c34));
            im.rect(0, 35, 16, 1, rgb(0x4a3428));
            return Some(im);
        }
        "stove" => {
            im = Img::new(16, 40);
            let i = ramp(0x565860);
            im.rect(5, 0, 5, 12, i[2]);
            im.rect(5, 0, 1, 12, i[4]);
            im.rect(9, 0, 1, 12, i[0]);
            im.rect(4, 6, 7, 1, i[4]);
            bx(&mut im, 0, 15, 16, 8, 16, 0x565860);
            for x in [4.0, 11.5] {
                im.ell(x, 19.0, 3.0, 2.0, i[1]);
                im.ell(x, 19.0, 1.8, 1.1, rgb(0xc85c30))
            }
            im.rect(1, 12, 7, 6, rgb(0xb06848));
            im.rect(1, 12, 2, 6, rgb(0xd89878));
            im.rect(0, 11, 9, 1, rgb(0xe0b090));
            im.ell(12.0, 16.0, 3.0, 2.4, rgb(0x5c8078));
            im.rect(14, 14, 2, 1, rgb(0x5c8078));
            if f % 2 == 0 {
                im.set(3, 8, 0x80f0f0f0);
                im.set(5, 6, 0x60f0f0f0)
            } else {
                im.set(4, 9, 0x80f0f0f0);
                im.set(3, 6, 0x60f0f0f0)
            }
            im.rect(2, 26, 12, 9, i[1]);
            im.rect(3, 28, 10, 5, rgb(0x2a1a18));
            im.rect(4, 30, 8, 3, rgb(0xdc6428));
            im.rect(5 + (f % 2) as i32 * 2, 30, 4, 2, rgb(0xffcc58));
            im.rect(3, 25, 10, 1, rgb(0xb8b8bc));
            im.rect(0, 37, 3, 2, i[0]);
            im.rect(13, 37, 3, 2, i[0]);
            im.rect(0, 15, 1, 24, rgb(0x24262c));
            im.rect(15, 15, 1, 24, rgb(0x24262c));
            im.rect(0, 39, 16, 1, rgb(0x24262c));
            return Some(im);
        }
        // ---- trades ----
        "bigforge" => {
            im = Img::new(62, 58);
            let s = |im: &mut Img, x0: i32, y0: i32, x1: i32, y1: i32| {
                for y in y0..y1 {
                    for x in x0..x1 {
                        let row = y / 6;
                        let q = x + row % 2 * 5;
                        let v = hf(q / 10, row, 61) - 0.5;
                        im.set(
                            x,
                            y,
                            tone(
                                rgb(0x7c7874),
                                if q % 10 == 0 || y % 6 == 5 {
                                    -1.7
                                } else if y % 6 == 0 {
                                    0.8 + v
                                } else {
                                    v
                                },
                            ),
                        )
                    }
                }
            };
            for y in 0..22 {
                let k = y / 2;
                s(&mut im, 18 - k, y, 44 + k, y + 1)
            }
            im.rect(6, 22, 50, 3, rgb(0x4a484c));
            im.rect(6, 22, 50, 1, rgb(0x8a888c));
            s(&mut im, 6, 25, 12, 40);
            s(&mut im, 50, 25, 56, 40);
            im.rect(12, 25, 38, 14, rgb(0x1e1718));
            fire(&mut im, 18, 25, 26, 15, f as i32);
            im.rect(4, 38, 54, 6, rgb(0x9a9690));
            im.rect(4, 38, 54, 1, rgb(0xc0bcb4));
            im.rect(14, 38, 34, 4, rgb(0x3a2422));
            for i in 0..26 {
                let (x, y) = (15 + (hash(i, 1, 7) % 31) as i32, 38 + (hash(i, 2, 7) % 4) as i32);
                im.rect(x, y, 2, 1, rgb([0xf59838u32, 0xdc6428, 0x54302a, 0xffcc58][((i + f as i32) % 4) as usize]))
            }
            s(&mut im, 4, 44, 58, 56);
            im.rect(4, 44, 54, 1, rgb(0x3c3838));
            im.rect(20, 48, 22, 8, rgb(0x241c1c));
            for i in 0..14 {
                im.ell(
                    22.0 + (hash(i, 3, 7) % 18) as f32,
                    53.0 + (hash(i, 4, 7) % 3) as f32,
                    2.0,
                    1.6,
                    rgb([0x3a3638u32, 0x4c484a][i as usize % 2]),
                )
            }
        }
        "bellows" => {
            im = Img::new(26, 30);
            post(&mut im, 11, 14, 4, 15, DARK);
            let l = ramp(0x8a5c40);
            let o = (f % 4 / 2) as i32;
            im.poly(&[(1.0, 14.0), (14.0, 6.0 + o as f32), (24.0, 8.0 + o as f32), (24.0, 18.0), (14.0, 21.0)], l[2]);
            for k in 0..3 {
                im.line(12 + k * 4, 8 + o, 12 + k * 4, 19, l[1])
            }
            im.poly(
                &[(1.0, 13.0), (14.0, 4.0 + o as f32), (25.0, 6.0 + o as f32), (25.0, 9.0 + o as f32), (14.0, 8.0 + o as f32)],
                ramp(OAK)[3],
            );
            im.rect(0, 13, 4, 2, rgb(0x6a6c70));
            im.rect(23, 3 + o, 3, 3, ramp(OAK)[4])
        }
        "quench" => {
            im = Img::new(34, 25);
            bx(&mut im, 0, 5, 34, 8, 11, 0x86684c);
            im.rect(2, 6, 30, 6, rgb(0x2e4048));
            im.rect(3, 8, 28, 3, rgb(0x54808c));
            im.rect(6 + f as i32 % 2 * 3, 9, 8, 1, rgb(0x9cc4cc));
            for x in [5, 27] {
                im.rect(x, 13, 3, 11, rgb(0x5a5c60));
                im.rect(x, 13, 1, 11, rgb(0x9a9ca0))
            }
            im.thick(20.0, 9.0, 29.0, 1.0, 0.8, rgb(0x3c3c40))
        }
        "coalbin" => {
            im = Img::new(22, 22);
            bx(&mut im, 0, 7, 22, 6, 8, 0x6a5444);
            im.rect(1, 8, 20, 4, rgb(0x1e1a1c));
            for i in 0..12 {
                im.ball(3.0 + (hash(i, 1, 9) % 17) as f32, 5.0 + (hash(i, 2, 9) % 5) as f32, 2.4, 2.0, 0x3c3a40)
            }
        }
        "weaponrack" => {
            im = Img::new(34, 36);
            bx(&mut im, 0, 26, 34, 4, 5, DARK);
            for (i, x) in [4, 11, 18, 25].into_iter().enumerate() {
                match i {
                    0 | 2 => {
                        im.rect(x, 5, 3, 20, rgb(0xb8c0c4));
                        im.rect(x, 5, 1, 20, rgb(0xe8eef0));
                        im.set(x + 1, 4, rgb(0xb8c0c4));
                        im.rect(x - 2, 21, 7, 2, rgb(if i == 0 { 0xd0a850 } else { 0x9a6448 }));
                        im.rect(x, 23, 3, 4, rgb(0x5a3c2c))
                    }
                    1 => {
                        im.rect(x + 1, 3, 2, 25, rgb(0x8a6040));
                        im.poly(
                            &[(x as f32 - 1.0, 4.0), (x as f32 + 5.0, 3.0), (x as f32 + 5.0, 11.0), (x as f32 - 1.0, 9.0)],
                            rgb(0xa0a8ac),
                        )
                    }
                    _ => {
                        im.rect(x + 1, 6, 2, 22, rgb(0x8a6040));
                        im.poly(
                            &[(x as f32 + 2.0, 0.0), (x as f32 + 5.0, 5.0), (x as f32 + 2.0, 9.0), (x as f32 - 1.0, 5.0)],
                            rgb(0xc4ccd0),
                        )
                    }
                }
            }
            im.rect(0, 15, 34, 2, ramp(DARK)[3]);
            im.rect(0, 17, 34, 1, ramp(DARK)[0]);
            for x in [0, 32] {
                post(&mut im, x, 12, 2, 16, DARK)
            }
        }
        "workbench" => {
            im = Img::new(48, 32);
            for x in [2, 42] {
                post(&mut im, x, 19, 4, 12, DARK)
            }
            im.rect(4, 26, 40, 2, ramp(DARK)[1]);
            bx(&mut im, 0, 9, 48, 9, 4, PALE);
            for (x, w) in [(4, 14), (26, 10)] {
                im.rect(x, 11, w, 1, ramp(PALE)[2])
            }
            im.rect(5, 6, 9, 5, rgb(0x8a6040));
            im.rect(5, 6, 9, 2, rgb(0xb88c60));
            im.rect(8, 4, 2, 3, rgb(0x6a4630));
            im.poly(&[(18.0, 12.0), (31.0, 10.0), (31.0, 14.0), (18.0, 14.0)], rgb(0xb8c0c4));
            im.rect(30, 9, 4, 6, rgb(0x6a4630));
            im.rect(38, 5, 7, 7, rgb(0x5c6064));
            im.rect(38, 5, 7, 2, rgb(0x9a9ca0));
            im.rect(40, 19, 3, 5, rgb(0x5c6064));
            for i in 0..9 {
                im.set(16 + (hash(i, 1, 4) % 20) as i32, 15 + i % 2, rgb(0xf0dcb0))
            }
            im.rect(12, 22, 8, 4, rgb(0xa85c4c))
        }
        "lumber" => {
            im = Img::new(34, 24);
            for (y, n) in [(17, 5), (11, 4), (5, 3)] {
                for i in 0..n {
                    let x = 17 - n * 3 + i * 6;
                    im.rect(x, y, 6, 5, ramp([PALE, 0xb88a58, 0xd8b480][(i + y) as usize % 3])[2]);
                    im.rect(x, y, 6, 1, ramp(PALE)[4]);
                    im.rect(x + 5, y, 1, 5, ramp(PALE)[0]);
                    im.rect(x + 2, y + 2, 2, 1, ramp(PALE)[1])
                }
            }
            im.rect(3, 22, 28, 1, ramp(DARK)[0])
        }
        "sawhorse" => {
            im = Img::new(34, 27);
            for x in [5, 25] {
                im.line(x + 2, 12, x - 2, 26, ramp(OAK)[2]);
                im.line(x + 3, 12, x - 1, 26, ramp(OAK)[1]);
                im.line(x + 2, 12, x + 6, 26, ramp(OAK)[3]);
                im.line(x + 3, 12, x + 7, 26, ramp(OAK)[2])
            }
            bx(&mut im, 0, 6, 34, 5, 3, 0xd8b480);
            im.thick(17.0, 8.0, 27.0, 1.0, 1.0, rgb(0xb8c0c4));
            im.rect(26, 0, 4, 4, rgb(0x8a5040))
        }
        "spinwheel" => {
            im = Img::new(28, 34);
            for y in 0..34 {
                for x in 0..28 {
                    let (dx, dy) = (x as f32 + 0.5 - 11.0, y as f32 + 0.5 - 14.0);
                    let d = (dx * dx + dy * dy).sqrt();
                    let a = (dy.atan2(dx) + f as f32 * 0.2).rem_euclid(FRAC_PI_4);
                    if (8.4..10.4).contains(&d) {
                        im.set(x, y, ramp(OAK)[if dy < 0.0 { 4 } else { 2 }])
                    } else if d < 8.4 && (a < 0.13 || a > 0.67 || d < 2.0) {
                        im.set(x, y, ramp(DARK)[3])
                    }
                }
            }
            im.line(11, 14, 6, 32, ramp(DARK)[2]);
            im.line(12, 14, 7, 32, ramp(DARK)[3]);
            im.line(11, 14, 17, 32, ramp(DARK)[2]);
            bx(&mut im, 6, 25, 20, 3, 2, OAK);
            im.rect(23, 12, 2, 14, ramp(DARK)[2]);
            im.ell(24.0, 10.0, 2.6, 4.4, rgb(0xf0e8d8));
            im.ell(23.4, 8.8, 1.4, 2.0, rgb(0xfffcf4));
            im.line(20, 9, 13, 5, rgb(0xe8dcc8))
        }
        "milkcans" => {
            im = Img::new(24, 26);
            for (x, y) in [(3, 5), (13, 7)] {
                let r = ramp(0x9ca4a4);
                im.rect(x, y + 6, 9, 13, r[2]);
                im.rect(x, y + 6, 2, 13, r[4]);
                im.rect(x + 7, y + 6, 2, 13, r[1]);
                im.rect(x + 2, y + 2, 5, 4, r[2]);
                im.rect(x + 2, y + 2, 1, 4, r[4]);
                im.rect(x + 1, y, 7, 2, r[3]);
                im.rect(x, y + 10, 9, 1, r[1]);
                im.rect(x, y + 18, 9, 1, r[0])
            }
        }
        "breadoven" => {
            im = Img::new(62, 54);
            let c = 0xb87c60;
            for y in 6..52 {
                for x in 2..60 {
                    let u = (x as f32 - 31.0) / 29.0;
                    if y < 24 && (y as f32) < 24.0 - 17.0 * (1.0 - u * u).max(0.0).sqrt() {
                        continue;
                    }
                    let row = y / 5;
                    let q = x + row % 2 * 4;
                    let v = hf(q / 9, row, 41) - 0.5;
                    im.set(
                        x,
                        y,
                        tone(
                            rgb(c),
                            -u * 0.5
                                + if q % 9 == 0 || y % 5 == 4 {
                                    -1.4
                                } else if y % 5 == 0 {
                                    0.6 + v
                                } else {
                                    v
                                },
                        ),
                    )
                }
            }
            im.rect(26, 0, 11, 9, rgb(0x9c6450));
            im.rect(26, 0, 2, 9, rgb(0xc89078));
            im.rect(25, 0, 13, 2, rgb(0xd0a488));
            for (cx, w) in [(18.0f32, 8.5f32), (44.0, 8.5)] {
                for y in 20..36 {
                    for x in 0..62 {
                        let u = (x as f32 + 0.5 - cx) / w;
                        if u.abs() <= 1.2 && y as f32 > 29.0 - 9.5 * (1.0 - u * u / 1.44).max(0.0).sqrt() {
                            let inn = u.abs() <= 1.0 && y as f32 > 29.0 - 7.5 * (1.0 - u * u).max(0.0).sqrt();
                            im.set(x, y, if inn { rgb(0x2a1818) } else { rgb(0xd8b090) })
                        }
                    }
                }
            }
            fire(&mut im, 11, 25, 14, 11, f as i32);
            im.rect(37, 33, 14, 2, rgb(0xc85c30));
            for x in [39.0, 44.0, 49.0] {
                im.ell(x, 32.0, 2.8, 2.2, rgb(0xb87838));
                im.ell(x - 0.5, 31.3, 1.6, 0.9, rgb(0xe0ac60))
            }
            bx(&mut im, 0, 36, 62, 4, 3, 0xc8b49c);
            im.rect(22, 44, 18, 8, rgb(0x2a1c1a));
            for i in 0..4 {
                im.ell(25.0 + i as f32 * 4.0, 49.0, 2.4, 2.4, rgb(0x6a4c36));
                im.ell(25.0 + i as f32 * 4.0, 49.0, 1.5, 1.5, rgb(0xc89c6c))
            }
            im.thick(54.0, 50.0, 58.0, 16.0, 0.8, rgb(0xa87c50));
            im.rect(55, 12, 6, 6, rgb(0xc89c6c))
        }
        "dough" => {
            im = Img::new(34, 28);
            for x in [1, 29] {
                post(&mut im, x, 17, 4, 10, DARK)
            }
            im.rect(4, 23, 26, 2, ramp(DARK)[1]);
            im.rect(8, 19, 6, 4, rgb(0xe4d6b8));
            im.rect(18, 19, 7, 4, rgb(0xb06848));
            bx(&mut im, 0, 6, 34, 9, 3, PALE);
            for i in 0..18 {
                im.rect(3 + (hash(i, 1, 5) % 27) as i32, 7 + (hash(i, 2, 5) % 6) as i32, 2, 1, rgb(0xf8f0e0))
            }
            im.ell(10.0, 9.0, 5.5, 3.4, rgb(0xd8c49c));
            im.ell(9.4, 8.0, 4.4, 2.2, rgb(0xf4e8c8));
            im.thick(18.0, 11.0, 27.0, 8.0, 1.3, rgb(0xc08850));
            im.line(16, 12, 29, 7, rgb(0x8a5c3c));
            im.ell(29.0, 12.0, 2.6, 1.6, rgb(0xf8f0e0))
        }
        "globe" => {
            im = Img::new(20, 34);
            im.rect(9, 20, 2, 9, ramp(DARK)[2]);
            im.ell(10.0, 30.0, 6.0, 2.2, ramp(DARK)[2]);
            im.ell(10.0, 29.2, 5.4, 1.6, ramp(DARK)[4]);
            im.ball(10.0, 11.5, 7.6, 7.6, 0x78a0a4);
            im.ell(7.5, 9.0, 3.0, 2.4, rgb(0x9cae7c));
            im.ell(12.5, 14.0, 2.6, 2.8, rgb(0x8aa06c));
            im.set(7, 13, rgb(0x9cae7c));
            for k in 0..14 {
                let a = -1.9 + k as f32 * 0.22;
                im.set((10.0 + a.cos() * 8.8) as i32, (11.5 + a.sin() * 8.8) as i32, rgb(0xb88c48))
            }
        }
        "pedestal" => {
            im = Img::new(20, 42);
            bx(&mut im, 2, 22, 16, 5, 13, 0xc4bcac);
            im.rect(1, 38, 18, 3, rgb(0xa89f90));
            im.rect(1, 38, 18, 1, rgb(0xdcd4c4));
            im.rect(6, 31, 8, 3, rgb(0xd0a850));
            match var % 4 {
                0 => {
                    im.ball(10.0, 14.0, 6.0, 6.6, 0xb87050);
                    im.rect(8, 4, 4, 5, rgb(0xb87050));
                    im.rect(7, 3, 6, 2, rgb(0xd89878));
                    im.rect(5, 13, 10, 1, rgb(0x3a2c2c));
                    im.rect(5, 16, 10, 1, rgb(0x3a2c2c));
                    im.rect(8, 20, 4, 3, rgb(0x8a4c38))
                }
                1 => {
                    im.ball(10.0, 9.0, 4.6, 5.4, 0xdcd8cc);
                    im.rect(8, 14, 4, 4, rgb(0xc8c4b8));
                    im.poly(&[(3.0, 23.0), (5.0, 18.0), (15.0, 18.0), (17.0, 23.0)], rgb(0xdcd8cc));
                    im.set(8, 9, rgb(0x8a8478));
                    im.set(12, 9, rgb(0x8a8478));
                    im.rect(6, 4, 8, 2, rgb(0xb8b4a8))
                }
                2 => {
                    for y in 0..18 {
                        for x in 0..18 {
                            let (dx, dy) = (x as f32 - 8.5, y as f32 - 9.0);
                            let d = (dx * dx + dy * dy).sqrt();
                            if d < 8.0 {
                                let a = dy.atan2(dx);
                                let s = (d * 1.25 - a).sin();
                                im.set(
                                    1 + x,
                                    4 + y,
                                    tone(
                                        rgb(0xb89c78),
                                        if s > 0.3 {
                                            0.8
                                        } else if s < -0.5 {
                                            -1.3
                                        } else {
                                            0.0
                                        },
                                    ),
                                )
                            }
                        }
                    }
                }
                _ => {
                    im.poly(&[(10.0, 2.0), (15.0, 13.0), (12.0, 23.0), (6.0, 23.0), (5.0, 12.0)], rgb(0x7ab0a4));
                    im.poly(&[(10.0, 2.0), (10.0, 23.0), (6.0, 23.0), (5.0, 12.0)], rgb(0xb4dcd0));
                    im.poly(&[(15.0, 12.0), (18.0, 17.0), (16.0, 23.0), (12.0, 23.0)], rgb(0x5c9088))
                }
            }
        }
        "fossil" => {
            im = Img::new(66, 50);
            bx(&mut im, 0, 34, 66, 7, 8, 0x8a7a68);
            im.rect(26, 43, 14, 4, rgb(0xd0a850));
            let b = rgb(0xe8dcc0);
            let d = rgb(0xb09c78); // a long-necked thing that swam here once
            let mut p = (4.0f32, 30.0f32);
            for k in 1..26 {
                let t = k as f32 / 25.0;
                let q = (4.0 + t * 54.0, 30.0 - (t * PI).sin() * 14.0 - if t > 0.78 { (t - 0.78) * 112.0 } else { 0.0 });
                im.thick(p.0, p.1, q.0, q.1, 1.2, d);
                im.thick(p.0, p.1 - 0.6, q.0, q.1 - 0.6, 0.8, b);
                if (7..18).contains(&k) {
                    let h = 13.0 * ((k - 6) as f32 / 12.0 * PI).sin();
                    im.line(q.0 as i32, q.1 as i32, q.0 as i32 - 3, (q.1 + h * 0.6) as i32, b);
                    im.line(q.0 as i32 - 3, (q.1 + h * 0.6) as i32, q.0 as i32 - 1, (q.1 + h) as i32, d)
                }
                p = q
            }
            im.ell(60.0, 4.5, 5.0, 3.4, b);
            im.rect(59, 6, 6, 2, d);
            im.set(58, 4, rgb(0x3a2c2c));
            im.set(59, 4, rgb(0x3a2c2c));
            for x in [60, 62, 64] {
                im.set(x, 8, b)
            }
            for x in [22, 42] {
                im.thick(x as f32, 24.0, x as f32 - 3.0, 33.0, 1.0, b);
                im.thick(x as f32 - 3.0, 33.0, x as f32 + 4.0, 35.0, 1.0, b)
            }
            im.rect(31, 18, 1, 17, rgb(0x5a5c60))
        }
        "ropecoil" => {
            im = Img::new(20, 18);
            for (y, r) in [(13.0f32, 8.0f32), (10.5, 7.4), (8.0, 6.8)] {
                im.ell(10.0, y, r, 3.6, rgb(0x8a6c48));
                im.ell(10.0, y - 0.8, r, 3.2, rgb(0xc8a878));
                for k in 0..7 {
                    im.set((10.0 - r + 2.0 + k as f32 * 2.2) as i32, y as i32 + 1, rgb(0x9a7c54))
                }
            }
            im.ell(10.0, 7.0, 3.4, 1.5, rgb(0x5a4430));
            im.line(16, 14, 19, 17, rgb(0xc8a878))
        }
        "fishcrate" => {
            im = Img::new(22, 22);
            bx(&mut im, 0, 5, 22, 8, 8, 0x9a8468);
            im.rect(1, 6, 20, 6, rgb(0xd4e4e4));
            for (x, y, c) in [(6.0, 7.0, 0x8aa4acu32), (14.0, 8.0, 0xb8906c), (9.0, 10.0, 0x6c909c)] {
                im.ell(x, y, 4.4, 1.7, rgb(c));
                im.rect(x as i32 + 4, y as i32 - 2, 2, 4, rgb(c));
                im.ell(x - 0.5, y + 0.6, 3.0, 0.7, rgb(0xe0e8e4));
                im.set(x as i32 - 3, y as i32 - 1, rgb(0x2a2428))
            }
            im.rect(1, 17, 20, 1, ramp(0x9a8468)[0])
        }
        "shipmodel" => {
            im = Img::new(34, 38);
            bx(&mut im, 0, 22, 34, 5, 10, DARK);
            panel(&mut im, 2, 29, 30, 6, DARK, None);
            im.poly(&[(6.0, 17.0), (28.0, 17.0), (25.0, 23.0), (9.0, 23.0)], rgb(0x9a6440));
            im.rect(6, 17, 22, 1, rgb(0xd0a070));
            im.line(17, 1, 17, 17, ramp(DARK)[2]);
            im.poly(&[(18.0, 2.0), (27.0, 13.0), (18.0, 14.0)], rgb(0xf0e8d4));
            im.poly(&[(16.0, 4.0), (16.0, 14.0), (9.0, 14.0)], rgb(0xdccfb4));
            im.rect(15, 0, 4, 2, rgb(0xb84c40));
            im.rect(14, 23, 6, 2, ramp(OAK)[2])
        }
        "lens" => {
            im = Img::new(26, 40);
            bx(&mut im, 2, 28, 22, 4, 7, 0x8a6a48);
            im.ell(13.0, 15.0, 11.5, 14.0, rgb(0x9a7a40));
            for k in 0..5 {
                let r = 1.0 - k as f32 * 0.19;
                im.ell(13.0, 15.0, 10.4 * r, 12.8 * r, rgb([0x8cb0a8u32, 0xb8d4c8, 0x98bcb0, 0xd0e4d4, 0xf4f4dc][k as usize]))
            }
            im.thick(8.0, 21.0, 16.0, 7.0, 0.8, rgb(0xf8fcf4));
            im.rect(11, 0, 4, 2, rgb(0xc8a058))
        }
        "easel" => {
            im = Img::new(26, 38);
            im.line(13, 2, 4, 36, ramp(OAK)[2]);
            im.line(14, 2, 5, 36, ramp(OAK)[3]);
            im.line(13, 2, 22, 36, ramp(OAK)[2]);
            im.line(12, 2, 21, 36, ramp(OAK)[1]);
            im.rect(4, 7, 18, 15, rgb(0xb8a888));
            im.rect(5, 8, 16, 13, rgb(0xf0e8d4));
            match var % 2 {
                0 => {
                    im.rect(6, 9, 14, 6, rgb(0xe8c08c));
                    im.rect(6, 14, 14, 6, rgb(0x6c98a0));
                    im.ell(14.0, 13.0, 2.0, 2.0, rgb(0xf8ecc0));
                    im.line(9, 16, 12, 16, rgb(0xb4d0cc))
                }
                _ => {
                    im.rect(6, 9, 14, 11, rgb(0xb4c89c));
                    im.ell(10.0, 14.0, 3.0, 3.0, rgb(0x5c8a50));
                    im.rect(14, 13, 4, 5, rgb(0xb86850))
                }
            }
            bx(&mut im, 3, 22, 20, 2, 2, OAK)
        }
        "cauldron" => {
            im = Img::new(30, 36);
            let i = ramp(0x4c4e50);
            for x in [5, 14, 23] {
                im.rect(x, 29, 3, 6, i[0])
            }
            for (x, h) in [(6, 5), (11, 7), (16, 6), (20, 5)] {
                let h = h + (x + f as i32) % 3;
                im.poly(&[(x as f32, 34.0), (x as f32 + 2.5, 34.0 - h as f32), (x as f32 + 5.0, 34.0)], rgb(0xdc6428));
                im.rect(x + 2, 33 - h / 2, 2, 2, rgb(0xffcc58))
            }
            im.ell(15.0, 21.0, 12.5, 9.5, i[1]);
            im.ell(14.0, 20.0, 11.0, 8.4, i[2]);
            im.ell(10.0, 19.0, 4.0, 4.6, i[3]);
            im.ell(15.0, 12.0, 13.0, 4.6, i[4]);
            im.ell(15.0, 12.4, 11.4, 3.6, i[0]);
            im.ell(15.0, 12.8, 10.6, 3.0, rgb(0x7ca854));
            im.ell(12.0 + (f % 4) as f32 * 1.5, 12.4, 3.2, 1.1, rgb(0xb0cc78));
            for k in 0..3 {
                let q = (f as i32 + k) % 4;
                im.ell(9.0 + k as f32 * 5.0, 11.0 - q as f32 * 2.2, 1.4, 1.3, rgb([0xc4dc90u32, 0xa8c878, 0xd8e8b0][k as usize]))
            }
            im.thick(20.0, 12.0, 27.0, 2.0, 0.9, ramp(OAK)[2])
        }
        "counter" => {
            let tw = var as i32 % 100 * 16;
            im = Img::new(tw, 34);
            let (c, top) = match style {
                "stone" => (0x7c7874u32, 0xa8a49a),
                "clinic" => (0xc8d4d0, 0xf0f0e8),
                "manor" | "museum" => (DARK, 0xa87850),
                _ => (0x9a6c40, 0xc89858),
            };
            bx(&mut im, 0, 10, tw, 8, 15, c);
            let t = ramp(top);
            im.rect(0, 10, tw, 8, t[3]);
            im.rect(0, 10, tw, 1, t[2]);
            im.rect(0, 17, tw, 2, t[4]);
            im.rect(0, 19, tw, 2, ramp(c)[0]);
            for x in 0..tw / 16 {
                panel(&mut im, x * 16 + 2, 22, 12, 10, c, None)
            }
            im.rect(0, 32, tw, 2, ramp(c)[0]);
            // scales, a till, the day's ledger
            im.rect(5, 6, 9, 9, rgb(0x8a6040));
            im.rect(5, 6, 9, 3, rgb(0xb88c60));
            im.rect(6, 10, 7, 3, rgb(0xe8dcc0));
            im.rect(8, 4, 3, 2, rgb(0xd0a850));
            if tw > 40 {
                let x = tw - 14;
                im.rect(x + 4, 6, 1, 8, rgb(0xb88c48));
                im.rect(x, 6, 9, 1, rgb(0xd8b060));
                for q in [x, x + 7] {
                    im.line(q + 1, 6, q + 1, 9, rgb(0xb88c48));
                    im.rect(q - 1, 10, 4, 1, rgb(0xe8c878))
                }
                im.rect(x + 2, 14, 5, 1, rgb(0x8a6838));
                im.poly(
                    &[
                        (tw as f32 / 2.0 - 6.0, 11.0),
                        (tw as f32 / 2.0 + 5.0, 11.0),
                        (tw as f32 / 2.0 + 6.0, 15.5),
                        (tw as f32 / 2.0 - 7.0, 15.5),
                    ],
                    rgb(0xf4ead4),
                );
                im.rect(tw / 2, 11, 1, 5, rgb(0xb8a888));
                for y in [12, 14] {
                    im.rect(tw / 2 - 5, y, 4, 1, rgb(0xa89c90));
                    im.rect(tw / 2 + 1, y, 4, 1, rgb(0xa89c90))
                }
            }
        }
        // ---- what only one person in Wickmere would own ----
        // Poppy's case: string, suspects, and one paw print
        "caseboard" => {
            im = Img::new(32, 26);
            im.rect(0, 2, 32, 21, ramp(DARK)[2]);
            im.rect(1, 3, 30, 19, rgb(0xc49c68));
            for (x, y, w, h, c) in [
                (3, 5, 6, 7, 0xf4ead4u32),
                (13, 4, 6, 6, 0xdcd4c0),
                (23, 6, 6, 7, 0xf4ead4),
                (6, 14, 6, 6, 0xe8d8b0),
                (18, 14, 7, 6, 0xf4ead4),
            ] {
                im.rect(x, y, w, h, rgb(c));
                im.rect(x, y + h, w, 1, rgb(0x8a6a48))
            }
            for (x, y, c) in [(6, 8, 0x8a5c40u32), (26, 9, 0x54788c), (16, 7, 0x6a5040)] {
                im.ell(x as f32, y as f32, 1.8, 1.8, rgb(c))
            }
            im.ell(9.0, 17.6, 1.6, 1.3, rgb(0x5a4a40));
            for x in [7, 9, 11] {
                im.set(x, 15, rgb(0x5a4a40))
            }
            for (a, b, c, d) in [(6, 5, 16, 4), (16, 4, 26, 6), (6, 5, 9, 14), (26, 6, 21, 14), (9, 14, 21, 14)] {
                im.line(a, b, c, d, rgb(0xb83c34))
            }
            im.rect(20, 16, 3, 1, rgb(0x6a5a50));
            im.set(21, 18, rgb(0xb83c34))
        }
        "honeyshelf" => {
            im = Img::new(18, 26);
            for k in 0..2 {
                let y = 12 + k * 11;
                for i in 0..3 {
                    let x = 2 + i * 5;
                    let c = [0xe0a030u32, 0xc87c28, 0xf0c058][((i + k) % 3) as usize];
                    im.rect(x, y - 6, 4, 6, rgb(c));
                    im.rect(x, y - 6, 1, 6, tone(rgb(c), 1.6));
                    im.rect(x, y - 7, 4, 1, rgb(0xf4ead4));
                    im.rect(x + 1, y - 4, 2, 2, rgb(0xf8f0dc))
                }
                im.rect(0, y, 18, 2, ramp(OAK)[4]);
                im.rect(0, y + 2, 18, 1, ramp(OAK)[1])
            }
            return Some(edged(im));
        }
        "skep" => {
            im = Img::new(22, 27);
            bx(&mut im, 1, 19, 20, 4, 3, OAK);
            for k in 0..6 {
                let w = [8.6f32, 9.0, 8.4, 7.0, 5.0, 2.6][k as usize];
                let y = 18.5 - k as f32 * 2.9;
                im.ell(11.0, y, w, 2.6, rgb(0xa88040));
                im.ell(11.0, y - 0.7, w, 2.1, rgb(0xd8b468));
                im.ell(9.5, y - 1.2, w * 0.6, 1.0, rgb(0xf0d490))
            }
            im.ell(11.0, 18.5, 2.2, 1.7, rgb(0x3e2a1c));
            for (x, y) in [(3, 6), (18, 10)] {
                im.rect(x, y, 2, 1, rgb(0xe8b838));
                im.set(x + 1, y - 1, rgb(0xf4f8f8))
            }
        }
        // somebody who isn't here
        "portrait" => {
            im = Img::new(16, 25);
            let v = var as usize % 7;
            post(&mut im, 1, 3, 14, 17, 0xb08c4c);
            im.rect(3, 5, 10, 13, rgb([0x8a9c94u32, 0xb8b49c, 0xa89c88, 0x8cacb0, 0xb4a890, 0x7c9ca4, 0xb0ac98][v]));
            let head = |im: &mut Img, x: f32, y: f32, hair: u32, coat: u32, long: bool| {
                if long {
                    im.ell(x, y + 1.2, 3.0, 3.6, rgb(hair))
                }
                im.poly(&[(x - 3.4, 18.0), (x - 2.4, y + 3.4), (x + 2.4, y + 3.4), (x + 3.4, 18.0)], rgb(coat));
                im.ell(x, y, 2.3, 2.7, rgb(0xe8c09c));
                im.rect(x as i32 - 2, y as i32 - 3, 5, 2, rgb(hair));
                im.set(x as i32 - 1, y as i32, rgb(0x3a2828));
                im.set(x as i32 + 1, y as i32, rgb(0x3a2828))
            };
            match v {
                0 => {
                    head(&mut im, 8.0, 10.0, 0x8a8078, 0x6a5040, false);
                    im.rect(6, 11, 5, 2, rgb(0x9a9088))
                }
                1 => head(&mut im, 8.0, 10.0, 0xa85c38, 0x5c8060, true),
                2 => head(&mut im, 8.0, 10.0, 0x5a4030, 0x8a5c50, true),
                3 => head(&mut im, 8.0, 10.0, 0xd8b468, 0x4c7488, true),
                4 => {
                    im.ell(8.0, 12.0, 3.6, 3.0, rgb(0x6c9c58));
                    im.ell(6.0, 9.0, 1.4, 1.4, rgb(0x6c9c58));
                    im.ell(10.0, 9.0, 1.4, 1.4, rgb(0x6c9c58));
                    im.set(6, 9, rgb(0x2a2428));
                    im.set(10, 9, rgb(0x2a2428));
                    im.rect(6, 13, 5, 1, rgb(0x4a6c40))
                }
                5 => {
                    head(&mut im, 8.0, 10.0, 0xb87848, 0xd8b850, false);
                    im.rect(5, 6, 7, 2, rgb(0xd8b850))
                }
                _ => {
                    head(&mut im, 5.6, 10.5, 0x6a5040, 0x4a4c54, false);
                    head(&mut im, 10.4, 10.8, 0xc88850, 0xf0e8d8, true)
                }
            }
            if matches!(v, 1 | 5) {
                im.rect(2, 20, 12, 1, rgb(0x6a4a34));
                im.rect(7, 18, 2, 2, rgb(0xf4ead4));
                im.set(7, 17, rgb(0xf8c050))
            }
            return Some(edged(im));
        }
        "rocker" => {
            im = Img::new(24, 32);
            let r = ramp(OAK);
            for x in [4, 17] {
                im.rect(x, 2, 3, 20, r[2]);
                im.rect(x, 2, 1, 20, r[3])
            }
            im.rect(3, 1, 18, 3, r[3]);
            im.rect(3, 1, 18, 1, r[4]);
            for x in [8, 11, 14] {
                im.rect(x, 4, 1, 11, r[1])
            }
            im.rect(4, 14, 16, 6, rgb(0xb0705c));
            im.rect(4, 14, 16, 1, rgb(0xd8a088));
            im.rect(4, 20, 16, 2, r[1]);
            for x in [4, 18] {
                im.rect(x, 21, 2, 7, r[1])
            }
            for x in [2, 17] {
                im.rect(x, 27, 6, 2, r[2]);
                im.rect(x + 1, 29, 4, 1, r[0])
            }
            im.rect(15, 11, 5, 4, rgb(0x6c9088));
            im.line(14, 9, 19, 13, rgb(0xe8dcc0));
            im.poly(&[(3.0, 4.0), (9.0, 4.0), (9.0, 14.0), (2.0, 16.0)], rgb(0x7c9464));
            for y in (5..14).step_by(3) {
                im.rect(3, y, 6, 1, rgb(0xd8c890))
            }
        }
        "carvings" => {
            im = Img::new(30, 25);
            im.rect(0, 12, 30, 2, ramp(OAK)[4]);
            im.rect(0, 14, 30, 1, ramp(OAK)[1]);
            let c = |k: f32| tone(rgb(0xc89860), k);
            im.ell(4.0, 9.0, 3.0, 2.2, c(0.0));
            im.ell(6.4, 6.0, 1.6, 1.6, c(0.7));
            im.set(8, 6, c(-1.5));
            im.poly(&[(12.0, 12.0), (13.0, 4.0), (16.0, 3.0), (17.0, 12.0)], c(0.0));
            im.ell(14.5, 3.6, 2.0, 1.8, c(0.8));
            im.rect(20, 8, 7, 4, c(-0.3));
            im.rect(20, 8, 7, 1, c(0.9));
            im.line(25, 8, 27, 3, c(0.4));
            im.rect(20, 11, 1, 2, c(-1.2));
            im.rect(3, 21, 24, 1, ramp(OAK)[3]);
            for (x, h) in [(4, 5), (9, 4), (15, 5), (21, 4)] {
                im.rect(x, 21 - h, 2, h, c(0.4));
                im.ell(x as f32 + 1.0, 21.0 - h as f32, 1.7, 1.3, c(0.9))
            }
        }
        // the heron he can't finish
        "carving" => {
            im = Img::new(22, 40);
            drum2(&mut im, 11.0, 34.0, 8.0, 5, 0x8a6040);
            let r = ramp(0xd0a06c);
            im.poly(&[(8.0, 32.0), (6.0, 20.0), (10.0, 14.0), (15.0, 18.0), (15.0, 32.0)], r[2]);
            im.poly(&[(8.0, 32.0), (6.0, 20.0), (9.0, 15.0), (10.0, 32.0)], r[4]);
            im.thick(11.0, 16.0, 13.0, 6.0, 1.4, r[3]);
            im.ell(13.0, 5.0, 2.4, 2.0, r[3]);
            im.line(15, 5, 20, 7, r[1]);
            im.set(13, 5, r[0]);
            for i in 0..10 {
                im.line(3 + (hash(i, 1, 2) % 16) as i32, 36 + i % 3, 5 + (hash(i, 1, 2) % 16) as i32, 35 + i % 3, rgb(0xecd0a0))
            }
        }
        "anatomy" => {
            im = Img::new(16, 27);
            im.rect(2, 2, 12, 22, rgb(0xf0e8d0));
            post(&mut im, 1, 1, 14, 2, OAK);
            post(&mut im, 1, 23, 14, 2, OAK);
            let b = rgb(0x8a5c50);
            im.ell(8.0, 6.0, 1.8, 2.0, b);
            im.line(8, 8, 8, 15, b);
            for y in [9, 11, 13] {
                im.line(6, y, 10, y, b)
            }
            im.line(6, 9, 4, 14, b);
            im.line(10, 9, 12, 14, b);
            im.line(8, 15, 6, 21, b);
            im.line(8, 15, 10, 21, b);
            im.ell(8.6, 10.4, 1.0, 1.0, rgb(0xc84c40));
            return Some(edged(im));
        }
        "bookpile" => {
            im = Img::new(22, 25);
            for (x, n) in [(1, 6), (12, 4)] {
                for k in 0..n {
                    let c = [0xa84c44u32, 0x4c7488, 0xd0a04c, 0x5c8a58, 0x8a6450, 0xe4d8c0, 0x3f6460]
                        [(hash(k, x, var + 2) % 7) as usize];
                    let o = (hash(k, x, 9) % 3) as i32;
                    let y = 21 - k * 3;
                    im.rect(x + o, y, 8, 3, rgb(c));
                    im.rect(x + o, y, 8, 1, tone(rgb(c), 1.2));
                    im.rect(x + o + 6, y + 1, 2, 1, rgb(0xf4ead4))
                }
            }
            im.poly(&[(12.0, 11.0), (16.0, 9.0), (21.0, 11.0), (16.0, 13.0)], rgb(0xf4ead4));
            im.line(16, 9, 16, 12, rgb(0xb0a080))
        }
        "banner" => {
            im = Img::new(16, 29);
            let c = ramp([0x4c7464u32, 0xa86848][var as usize % 2]);
            im.rect(1, 2, 14, 2, rgb(0xb88c48));
            im.rect(2, 4, 12, 18, c[2]);
            im.rect(2, 4, 2, 18, c[3]);
            im.rect(12, 4, 2, 18, c[1]);
            im.poly(&[(2.0, 22.0), (14.0, 22.0), (8.0, 28.0)], c[2]);
            im.ell(8.0, 11.0, 3.0, 3.0, rgb(0xe8cc80));
            im.ell(8.0, 11.0, 1.5, 1.5, c[2]);
            im.rect(4, 17, 8, 1, rgb(0xe8cc80));
            return Some(edged(im));
        }
        // the mayor's chain, which he keeps in a frame so that he won't have to wear it
        "chain" => {
            im = Img::new(18, 25);
            post(&mut im, 1, 3, 16, 17, DARK);
            im.rect(3, 5, 12, 13, rgb(0x4c6c60));
            for k in 0..13 {
                let a = k as f32 * 0.262;
                im.set(
                    (9.0 - a.cos() * 4.6) as i32,
                    (7.0 + a.sin() * 5.6) as i32,
                    rgb(if k % 2 == 0 { 0xf0d080 } else { 0xb88c40 }),
                )
            }
            im.ell(9.0, 14.0, 1.9, 1.9, rgb(0xe8c468));
            im.set(9, 14, rgb(0xa84c44));
            return Some(edged(im));
        }
        "specimens" => {
            im = Img::new(30, 24);
            post(&mut im, 1, 3, 28, 17, OAK);
            im.rect(3, 5, 24, 13, rgb(0xf0e8d4));
            if var % 2 == 0 {
                for (i, c) in [0xc87848u32, 0x5c8c94, 0xd8b050, 0x8a9c60, 0xa86850, 0x6c7c84].into_iter().enumerate() {
                    let (x, y) = (7.0 + (i % 3) as f32 * 8.0, 8.5 + (i / 3) as f32 * 6.0);
                    for s in [-1.0, 1.0] {
                        im.ell(x + s * 1.9, y - 0.7, 1.8, 1.5, rgb(c));
                        im.ell(x + s * 1.4, y + 1.2, 1.2, 1.0, tone(rgb(c), -0.7))
                    }
                    im.rect(x as i32, y as i32 - 2, 1, 4, rgb(0x3a2c28))
                }
            }
            return Some(edged(im));
        }
        "fossilcrate" => {
            im = Img::new(34, 26);
            bx(&mut im, 0, 7, 34, 8, 10, 0xa88458);
            im.rect(1, 8, 32, 6, rgb(0xd8c088));
            for i in 0..16 {
                let (x, y) = (2 + (hash(i, 1, 6) % 28) as i32, 8 + (hash(i, 2, 6) % 6) as i32);
                im.line(x, y, x + 3, y - 1, rgb(0xb89c5c))
            }
            for (x, y, r) in [(8.0f32, 8.0f32, 4.4f32), (25.0, 9.0, 3.8)] {
                im.ell(x, y, r, r * 0.8, rgb(0xb09878));
                for k in 0..14 {
                    let a = k as f32 * 0.8;
                    let d = r * (1.0 - k as f32 / 15.0);
                    im.set((x + a.cos() * d) as i32, (y + a.sin() * d * 0.8) as i32, rgb(0x6a5440))
                }
            }
            im.thick(14.0, 10.0, 20.0, 7.0, 1.0, rgb(0xf0e8d4));
            im.ell(20.0, 6.5, 1.6, 1.4, rgb(0xf0e8d4));
            im.rect(1, 20, 32, 1, ramp(0xa88458)[0])
        }
        // Hollis says they're the cow's
        "rosettes" => {
            im = Img::new(28, 24);
            for (x, y, c) in [(6, 8, 0xb84c40u32), (14, 6, 0x4c7488), (22, 9, 0xd8a840)] {
                im.poly(
                    &[
                        (x as f32 - 2.0, y as f32),
                        (x as f32 - 3.0, y as f32 + 10.0),
                        (x as f32, y as f32 + 8.0),
                        (x as f32 + 3.0, y as f32 + 10.0),
                        (x as f32 + 2.0, y as f32),
                    ],
                    tone(rgb(c), -0.7),
                );
                im.ell(x as f32, y as f32, 3.8, 3.8, rgb(c));
                im.ell(x as f32 - 0.4, y as f32 - 0.4, 2.8, 2.8, tone(rgb(c), 0.9));
                im.ell(x as f32, y as f32, 1.8, 1.8, rgb(0xf4ead4))
            }
            return Some(edged(im));
        }
        "tapestry" => {
            im = Img::new(32, 28);
            im.rect(0, 1, 32, 2, ramp(OAK)[3]);
            im.rect(2, 3, 28, 20, rgb(0xd8c49c));
            im.rect(2, 3, 28, 2, rgb(0xa85c48));
            im.rect(2, 20, 28, 3, rgb(0xa85c48));
            im.rect(3, 13, 26, 7, rgb(0x7c9464));
            im.rect(3, 5, 26, 8, rgb(0x9cbcb8));
            im.ell(22.0, 8.0, 2.2, 2.2, rgb(0xe8c868));
            im.poly(&[(3.0, 14.0), (10.0, 8.0), (17.0, 14.0)], rgb(0x6c8480));
            for (x, y) in [(8, 16), (15, 17), (21, 16)] {
                im.rect(x, y, 4, 2, rgb(0xf4ead8));
                im.set(x + 4, y, rgb(0x4a3c38))
            }
            for x in (2..30).step_by(2) {
                im.set(x, 23, rgb(0xd8c49c));
                im.set(x, 24, rgb(0xd8c49c));
                im.set(x, 4, rgb(0xe8cc80));
                im.set(x, 21, rgb(0xe8cc80))
            }
            return Some(edged(im));
        }
        "shipswheel" => {
            im = Img::new(24, 26);
            let r = ramp(OAK);
            for k in 0..8 {
                let a = k as f32 * FRAC_PI_4;
                im.thick(12.0, 12.0, 12.0 + a.cos() * 11.0, 12.0 + a.sin() * 11.0, 0.7, r[2])
            }
            for y in 0..26 {
                for x in 0..24 {
                    let (dx, dy) = (x as f32 + 0.5 - 12.0, y as f32 + 0.5 - 12.0);
                    let d = (dx * dx + dy * dy).sqrt();
                    if (6.0..8.4).contains(&d) {
                        im.set(
                            x,
                            y,
                            if d > 7.6 {
                                r[1]
                            } else if dy < 0.0 {
                                r[4]
                            } else {
                                r[3]
                            },
                        )
                    }
                }
            }
            im.ell(12.0, 12.0, 2.4, 2.4, rgb(0xd0a850))
        }
        // the boat Maren's mother left half built
        "boatribs" => {
            im = Img::new(68, 40);
            let r = ramp(0xc09058);
            for x in [8, 54] {
                im.line(x, 24, x - 4, 38, ramp(DARK)[2]);
                im.line(x + 1, 24, x - 3, 38, ramp(DARK)[3]);
                im.line(x + 4, 24, x + 8, 38, ramp(DARK)[2]);
                im.line(x + 5, 24, x + 9, 38, ramp(DARK)[1])
            }
            for k in 0..8 {
                let x = 10 + k * 6;
                let h = 15 - ((k - 3) as i32).abs() * 2 / 2;
                im.rect(x, 26 - h, 2, h, r[2]);
                im.rect(x, 26 - h, 1, h, r[4]);
                im.rect(x + 1, 25 - h, 1, h - 6, r[1])
            }
            im.poly(&[(1.0, 9.0), (10.0, 28.0), (56.0, 28.0), (66.0, 7.0), (59.0, 22.0), (10.0, 22.0)], r[2]);
            for (y, a, b) in [(24, 8, 58), (20, 7, 34), (16, 5, 22)] {
                im.rect(a, y, b - a, 3, r[3]);
                im.rect(a, y, b - a, 1, r[4]);
                im.rect(a, y + 3, b - a, 1, r[0])
            }
            im.rect(9, 28, 48, 2, r[1]);
            im.thick(2.0, 8.0, 9.0, 27.0, 1.0, r[2]);
            im.thick(65.0, 6.0, 57.0, 27.0, 1.0, r[2]);
            im.rect(40, 13, 11, 5, rgb(0x8a6040));
            im.rect(41, 11, 3, 4, rgb(0xb8c0c4))
        }
        "starchart" => {
            im = Img::new(30, 25);
            im.rect(1, 2, 28, 20, rgb(0x2c3c44));
            post(&mut im, 0, 1, 30, 2, DARK);
            post(&mut im, 0, 21, 30, 2, DARK);
            for y in 0..19 {
                for x in 0..27 {
                    let (dx, dy) = (x as f32 - 13.0, (y as f32 - 9.0) * 1.3);
                    let d = (dx * dx + dy * dy).sqrt();
                    if (d - 11.5).abs() < 0.5 || (d - 6.5).abs() < 0.4 && x % 2 == 0 {
                        im.set(1 + x, 3 + y, rgb(0x8aa49c))
                    }
                }
            }
            let s = [(6, 7), (10, 10), (14, 8), (19, 11), (23, 8), (16, 16), (9, 16)];
            for w in s.windows(2).take(5) {
                im.line(w[0].0, w[0].1, w[1].0, w[1].1, rgb(0x5c7c78))
            }
            for (x, y) in s {
                im.set(x, y, rgb(0xf8ecb8));
                im.set(x + 1, y, rgb(0xe8cc80))
            }
            return Some(edged(im));
        }
        "scope" => {
            im = Img::new(26, 34);
            for (a, b) in [(13, 3), (13, 13), (13, 23)] {
                im.line(a, 16, b, 33, ramp(DARK)[3]);
                im.line(a + 1, 16, b + 1, 33, ramp(DARK)[1])
            }
            im.thick(5.0, 19.0, 19.0, 7.0, 2.2, rgb(0xb08848));
            im.thick(5.0, 18.0, 18.0, 7.0, 0.8, rgb(0xe8c878));
            im.thick(18.0, 8.0, 23.0, 4.0, 3.0, rgb(0x7a6040));
            im.ell(23.6, 3.6, 2.4, 2.8, rgb(0xa8ccd0));
            im.ell(13.0, 15.0, 2.0, 2.0, rgb(0x6a5030))
        }
        "oldpick" => {
            im = Img::new(24, 26);
            im.line(6, 22, 16, 5, ramp(OAK)[2]);
            im.line(7, 22, 17, 5, ramp(OAK)[3]);
            im.line(8, 5, 14, 3, rgb(0x8a8c90));
            im.thick(8.0, 6.0, 15.0, 4.0, 1.0, rgb(0x8a7c74));
            im.thick(15.0, 4.0, 22.0, 9.0, 1.0, rgb(0x8a7c74));
            im.set(20, 7, rgb(0xb07850));
            im.set(11, 5, rgb(0xb07850));
            im.ell(17.0, 18.0, 3.4, 2.6, rgb(0xb8a050));
            im.rect(14, 19, 7, 2, rgb(0x9a8440));
            im.rect(16, 14, 2, 2, rgb(0xf8f0c0))
        }
        "candles" => {
            im = Img::new(20, 24);
            bx(&mut im, 0, 12, 20, 5, 6, 0xa8a49a);
            for (x, h) in [(2, 8), (6, 5), (10, 10), (15, 6)] {
                im.rect(x, 15 - h, 3, h, rgb(0xf0e4c8));
                im.rect(x + 2, 15 - h, 1, h, rgb(0xc8b490));
                let o = (f as i32 + x) % 2;
                im.rect(x + 1, 12 - h + o, 1, 3 - o, rgb(0xffb848));
                im.set(x + 1, 14 - h, rgb(0xfff0b8))
            }
        }
        "kidart" => {
            im = Img::new(16, 25);
            for (x, y, c) in [(1, 3, 0xf4ead4u32), (8, 5, 0xe8f0e8), (3, 13, 0xf8f0dc)] {
                im.rect(x, y, 7, 8, rgb(c));
                im.rect(x, y + 8, 7, 1, rgb(0x9a8468));
                im.set(x + 3, y, rgb(0xb84c40))
            }
            im.line(2, 7, 4, 5, rgb(0x4c7488));
            im.line(4, 5, 6, 7, rgb(0x4c7488));
            im.rect(9, 11, 5, 1, rgb(0x5c8a50));
            im.ell(12.0, 8.0, 1.5, 1.5, rgb(0xe8b848));
            im.line(4, 18, 6, 16, rgb(0x5a5a60));
            im.line(6, 16, 8, 18, rgb(0x5a5a60));
            im.set(6, 18, rgb(0xe08838));
            return Some(edged(im));
        }
        "squeezebox" => {
            im = Img::new(20, 28);
            bx(&mut im, 1, 15, 18, 5, 7, OAK);
            im.rect(1, 5, 5, 11, rgb(0xa84c44));
            im.rect(1, 5, 5, 1, rgb(0xd88878));
            for x in 6..14 {
                im.rect(x, 6, 1, 9, rgb(if x % 2 == 0 { 0xe8dcc4 } else { 0x6a5048 }))
            }
            im.rect(14, 5, 5, 11, rgb(0xa84c44));
            im.rect(14, 5, 5, 1, rgb(0xd88878));
            for y in [7, 9, 11, 13] {
                im.rect(16, y, 2, 1, rgb(0xf4ead4));
                im.set(3, y, rgb(0xd8b060))
            }
        }
        // Davy's coat. Nobody has moved it.
        "oilskin" => {
            im = Img::new(18, 28);
            post(&mut im, 1, 3, 16, 3, OAK);
            let c = ramp(0xd8b448);
            im.rect(5, 6, 8, 3, c[3]);
            im.poly(&[(4.0, 8.0), (14.0, 8.0), (16.0, 24.0), (2.0, 24.0)], c[2]);
            im.rect(4, 9, 2, 14, c[3]);
            im.rect(12, 9, 2, 14, c[1]);
            im.rect(9, 9, 1, 15, c[0]);
            for y in [11, 15, 19] {
                im.set(8, y, rgb(0x5a4030))
            }
            im.ell(9.0, 5.0, 5.0, 2.0, c[1]);
            im.ell(9.0, 3.6, 3.0, 2.2, c[3])
        }
        "gullwings" => {
            im = Img::new(26, 34);
            bx(&mut im, 9, 27, 8, 2, 4, DARK);
            im.rect(12, 6, 2, 22, ramp(DARK)[2]);
            for s in [-1.0f32, 1.0] {
                for k in 0..5 {
                    let y = 9.0 + k as f32 * 2.6;
                    im.thick(
                        13.0,
                        9.0,
                        13.0 + s * (11.0 - k as f32 * 1.2),
                        y + 3.0,
                        1.5,
                        rgb(if k > 2 { 0xb8c0c0 } else { 0xf0f0e8 }),
                    )
                }
                im.ell(13.0 + s * 10.0, 12.0, 1.8, 1.8, rgb(0x5a6064))
            }
            im.ell(13.0, 6.0, 3.6, 3.4, rgb(0xf8f8f0));
            im.poly(&[(15.0, 5.0), (21.0, 7.0), (15.0, 8.0)], rgb(0xe8a838));
            im.set(14, 5, rgb(0x2a2428))
        }
        "canvases" => {
            im = Img::new(34, 30);
            for (x, y, w, h, a, b) in [
                (14, 1, 18, 22, 0xd8b088u32, 0x8a6a80u32),
                (6, 5, 17, 20, 0x9cc0c4, 0x7c9464),
                (1, 10, 15, 17, 0xe8c07c, 0x54808c),
            ] {
                im.rect(x, y, w, h, rgb(0xc8a878));
                im.rect(x + 1, y + 1, w - 2, h - 2, rgb(a));
                im.rect(x + 1, y + h / 2, w - 2, h / 2 - 1, rgb(b));
                im.rect(x + w - 1, y, 1, h, rgb(0x8a6a48))
            }
            im.ell(6.0, 16.0, 2.4, 2.4, rgb(0xf8ecc0));
            im.line(3, 21, 9, 21, rgb(0x9cc4c4));
            im.ell(26.0, 26.0, 5.0, 2.6, rgb(0xc08850));
            for (x, c) in [(23, 0xc84c40u32), (26, 0xe8c040), (28, 0x4c7c94)] {
                im.rect(x, 25, 2, 1, rgb(c))
            }
        }
        "clocks" => {
            im = Img::new(32, 27);
            for (i, (x, y, r, c)) in [
                (5.0f32, 8.0f32, 4.4f32, 0xb08848u32),
                (16.0, 6.0, 3.6, 0x8a5c3c),
                (26.0, 9.0, 5.0, 0x6c9088),
                (10.0, 19.0, 3.8, 0xa85c48),
                (20.0, 19.0, 4.4, 0xb08848),
            ]
            .into_iter()
            .enumerate()
            {
                im.ell(x, y, r, r, rgb(c));
                im.ell(x - 0.3, y - 0.3, r - 0.8, r - 0.8, tone(rgb(c), 0.7));
                im.ell(x, y, r - 1.3, r - 1.3, rgb(0xf4ecd8));
                let a = i as f32 * 1.3;
                im.line(x as i32, y as i32, (x + a.sin() * (r - 2.0)) as i32, (y - a.cos() * (r - 2.0)) as i32, rgb(0x3a2828));
                im.set(x as i32 + 1, y as i32, rgb(0x3a2828))
            }
        }
        "oilcans" => {
            im = Img::new(22, 25);
            for (x, y, c) in [(1, 7, 0xb87848u32), (11, 10, 0x6c8c84)] {
                let r = ramp(c);
                im.rect(x, y + 4, 9, 12, r[2]);
                im.rect(x, y + 4, 2, 12, r[4]);
                im.rect(x + 7, y + 4, 2, 12, r[1]);
                im.poly(&[(x as f32, y as f32 + 4.0), (x as f32 + 4.5, y as f32), (x as f32 + 9.0, y as f32 + 4.0)], r[3]);
                im.line(x + 6, y + 1, x + 10, y - 4, r[1]);
                im.rect(x + 2, y + 8, 5, 4, rgb(0xf0e4c8))
            }
        }
        "lute" => {
            im = Img::new(18, 38);
            im.rect(1, 33, 16, 3, ramp(DARK)[2]);
            im.rect(8, 2, 3, 18, ramp(DARK)[2]);
            im.rect(8, 2, 1, 18, ramp(DARK)[4]);
            im.rect(6, 0, 6, 4, ramp(DARK)[1]);
            im.ell(9.0, 25.0, 6.8, 8.4, ramp(OAK)[1]);
            im.ell(8.4, 24.6, 5.8, 7.4, rgb(0xd8a860));
            im.ell(9.0, 23.0, 2.0, 2.0, rgb(0x4a3024));
            im.rect(6, 28, 6, 1, ramp(DARK)[1]);
            for x in [8, 10] {
                im.rect(x, 5, 1, 23, rgb(0xb89468))
            }
            im.rect(9, 5, 1, 14, ramp(DARK)[3]);
        }
        "cookbooks" => {
            im = Img::new(18, 34);
            bx(&mut im, 0, 12, 18, 5, 15, OAK);
            im.rect(2, 19, 14, 11, rgb(0x3e2a24));
            books(&mut im, 3, 30, 12, 21);
            for (k, c) in [0xb86850u32, 0x5c8a58, 0xe4d8c0].into_iter().enumerate() {
                im.rect(2, 12 - k as i32 * 3, 8, 3, rgb(c));
                im.rect(2, 12 - k as i32 * 3, 8, 1, tone(rgb(c), 1.0))
            }
            im.poly(&[(11.0, 14.0), (11.0, 7.0), (17.0, 14.0)], rgb(0xf4f0e8));
            im.rect(12, 5, 3, 3, rgb(0xf4f0e8))
        }
        // Pim's frogs, who are not pets but colleagues
        "frogtank" => {
            im = Img::new(20, 32);
            bx(&mut im, 0, 19, 20, 4, 8, OAK);
            im.rect(1, 4, 18, 17, rgb(0x9cc0bc));
            im.rect(1, 13, 18, 8, rgb(0x6c9c98));
            im.rect(1, 18, 18, 3, rgb(0xb09c70));
            im.ell(13.0, 15.0, 4.0, 1.6, rgb(0x5c8a50));
            im.ell(13.0, 12.6, 2.6, 2.0, rgb(0x7cb054));
            im.set(12, 11, rgb(0x2a2428));
            im.set(14, 11, rgb(0x2a2428));
            im.ell(6.0, 16.6 - (f as f32 % 2.0), 2.0, 1.5, rgb(0x8ab860));
            im.line(3, 18, 3, 9, rgb(0x4c7c48));
            im.rect(1, 3, 18, 1, rgb(0xe8f4f4));
            im.line(16, 5, 16, 11, rgb(0xd8ecec));
            im.line(17, 5, 17, 9, rgb(0xd8ecec))
        }
        // ---- flat on the floor ----
        "mat" => {
            im = Img::new(32, 13);
            let r = ramp(if style == "clinic" { 0x8aa8a4 } else { 0xb09468 });
            im.rect(1, 1, 30, 11, r[1]);
            im.rect(1, 1, 30, 10, r[2]);
            for y in 2..10 {
                for x in 3..29 {
                    if (x + y) % 3 == 0 {
                        im.set(x, y, r[3])
                    }
                }
            }
            im.rect(3, 3, 26, 1, r[1]);
            im.rect(3, 8, 26, 1, r[1]);
            for y in 1..12 {
                if y % 2 == 0 {
                    im.set(0, y, r[3]);
                    im.set(31, y, r[3])
                }
            }
            return Some(im);
        }
        "sill" => {
            im = Img::new(16, 16);
            let r = ramp(DARK);
            for x in 0..16 {
                let l = if x == 0 {
                    r[1]
                } else if x == 15 {
                    r[0]
                } else if x % 5 == 0 {
                    r[1]
                } else if x % 5 == 1 {
                    r[3]
                } else {
                    r[2]
                };
                im.rect(x, 0, 1, 16, l)
            }
            return Some(im);
        }
        // a doorway you look at from the front: posts and a lintel, `var` tiles of it open
        "doorway" => {
            let ww = var as i32 * 16 + 6;
            im = Img::new(ww, 36);
            let c = match style {
                "stone" => 0x7a5a40,
                "clinic" => 0xb8c4c0,
                _ => DARK,
            };
            bx(&mut im, 0, 1, ww, 2, 4, c);
            im.rect(3, 7, ww - 6, 3, 0x7820_1418);
            im.rect(3, 10, ww - 6, 2, 0x4020_1418);
            for x in [0, ww - 3] {
                post(&mut im, x, 5, 3, 31, c)
            }
            return Some(im);
        }
        _ => return None,
    }
    Some(edged(im))
}
